//! Each paired computer owns its review. Only `automation_review::Review` can turn a press into a change.

use super::{BASAL, Ordered, Orders};
use automation_review::{Causes, Choice, End, Event, Notice, Offered, Review, Status};
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, Facts, Failure, Lane, Number, Numbers, Offer,
    Order, Session, Tap, TapEnd,
};
use std::collections::BTreeMap;

impl super::Automations {
    pub(super) fn review_answer(&mut self, number: Number, answer: Answer, out: &mut Orders) {
        if let Some(key) = self.reviews.answer(number, answer, &mut self.numbers, out) {
            self.rules.refresh_overview(&key);
        }
    }
}

/// A choice or a read on one computer's restore card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewAction {
    /// Ask for current status without making a choice.
    Refresh,
    /// Read the receipt of a choice that may have arrived.
    Check,
    /// Show which automations could start running again.
    CanGoOn,
    /// Read reminders from the beginning.
    Reminders,
    /// Read the next page of reminders.
    MoreReminders,
    /// Allow the eligible automations to run from now on.
    SwitchBackOn,
    /// Leave everything off. Also used for Done when none can resume.
    KeepOff,
}

#[derive(Debug, Default)]
pub(super) struct Reviews {
    pub(super) by_computer: BTreeMap<ComputerKey, One>,
    /// A computer has gone with its review.
    has_lost_one: bool,
}

impl Reviews {
    /// The computers whose review has a card on the page.
    pub(super) fn with_card(&self) -> Vec<ComputerKey> {
        let is_there = |one: &One| matches!(one.rules.page().status, Status::Pending(_));
        (self.by_computer.iter())
            .filter(|(_, one)| is_there(one))
            .map(|(key, _)| key.clone())
            .collect()
    }
}

#[derive(Debug)]
pub(super) struct One {
    computer: ComputerId,
    link: Option<(Session, Offered)>,
    open: bool,
    read: Option<Number>,
    change: Option<Number>,
    /// The app-wide request number that supplied the displayed key, never reused on re-pairing.
    pub(super) seen: Option<Number>,
    pub(super) rules: Review,
    /// Its state may have changed since the last [`Reviews::take_changed`].
    has_changed: bool,
}

impl One {
    fn new(computer: ComputerId) -> Self {
        Self {
            computer,
            link: None,
            open: false,
            read: None,
            change: None,
            seen: None,
            rules: Review::default(),
            has_changed: false,
        }
    }

    /// Whether a page of the review would open now, by the same facts that let the shared rules open one.
    pub(super) fn may_open(&self) -> bool {
        let is_undecided = matches!(
            self.rules.page().notice,
            Some(Notice::Waiting | Notice::Unknown { .. })
        );
        self.link.is_some_and(|(_, offered)| offered.status) && !is_undecided && !self.is_reading()
    }

    /// Whether an answer about the review is on its way.
    pub(super) fn is_reading(&self) -> bool {
        self.read.is_some()
    }

    fn forget_read(&mut self, numbers: &mut Numbers<Ordered>, out: &mut Orders) {
        if let Some(number) = self.read.take() {
            numbers.take(number);
            out.push(Order::Forget(number));
        }
    }

    fn sync(
        &mut self,
        computer: &Computer,
        open: bool,
        numbers: &mut Numbers<Ordered>,
        out: &mut Orders,
    ) {
        let link = computer.session.map(|session| {
            let offers = |op| computer.offers.of(BASAL, op) == Offer::Yes;
            (
                session,
                Offered {
                    status: offers(automation_review::STATUS),
                    resume: offers(automation_review::RESUME),
                },
            )
        });
        if self.open && !open {
            self.open = false;
            self.seen = None;
            self.forget_read(numbers, out);
            self.event(&computer.key, Event::Close, numbers, out);
        }
        if self.link != link {
            self.forget_read(numbers, out);
            self.link = link;
            let event = link.map_or(Event::Disconnected, |(_, offered)| {
                Event::Connected(offered)
            });
            self.event(&computer.key, event, numbers, out);
        }
        if open && !self.open {
            self.open = true;
            self.event(&computer.key, Event::Open, numbers, out);
        }
    }

    pub(super) fn press(
        &mut self,
        computer: &ComputerKey,
        seen: u64,
        action: ReviewAction,
        numbers: &mut Numbers<Ordered>,
        out: &mut Orders,
    ) {
        if !self.open || self.seen != Some(Number(seen)) {
            return;
        }
        let current = || match &self.rules.page().status {
            Status::Pending(card) => Some(card.key.clone()),
            _ => None,
        };
        let event = || {
            Some(match action {
                ReviewAction::Refresh => Event::Refresh,
                ReviewAction::Check => Event::Check,
                ReviewAction::CanGoOn => Event::OpenCanGoOn(current()?),
                ReviewAction::Reminders => Event::OpenReminders(current()?),
                ReviewAction::MoreReminders => Event::NextReminders(current()?),
                ReviewAction::SwitchBackOn => Event::Choose {
                    key: current()?,
                    choice: Choice::SwitchBackOn,
                },
                ReviewAction::KeepOff => Event::Choose {
                    key: current()?,
                    choice: Choice::KeepAllOff,
                },
            })
        };
        if let Some(event) = event() {
            self.event(computer, event, numbers, out);
        }
    }

    pub(super) fn event(
        &mut self,
        key: &ComputerKey,
        event: Event,
        numbers: &mut Numbers<Ordered>,
        out: &mut Orders,
    ) {
        self.has_changed = true;
        for request in self.rules.event(event) {
            let Some((session, _)) = self.link else {
                continue;
            };
            self.forget_read(numbers, out);
            let number = numbers.give(Ordered::Review(key.clone(), request.number));
            let call = Call {
                service: BASAL,
                operation: request.operation,
                params: request.params.to_string(),
            };
            if request.needs_resume_check() {
                self.change = Some(number);
                out.push(Order::Tap(Tap {
                    computer: self.computer,
                    number,
                    change: Change::Call {
                        expects: &[],
                        call,
                        lane: Lane::InTurn("restore-review".into()),
                        check: None,
                    },
                    until: None,
                }));
            } else {
                self.read = Some(number);
                out.push(Order::Ask {
                    number,
                    session,
                    call,
                    patience: 20_000,
                });
            }
        }
    }
}

impl Reviews {
    /// Whether the state of any review may have changed since the last call.
    pub(super) fn take_changed(&mut self) -> bool {
        let mut has_changed = std::mem::take(&mut self.has_lost_one);
        for one in self.by_computer.values_mut() {
            has_changed |= std::mem::take(&mut one.has_changed);
        }
        has_changed
    }

    pub(super) fn sync(
        &mut self,
        facts: &Facts,
        open: bool,
        numbers: &mut Numbers<Ordered>,
        out: &mut Orders,
    ) {
        self.by_computer.retain(|key, one| {
            if facts
                .computer_with_key(key)
                .is_some_and(|computer| computer.id == one.computer)
            {
                return true;
            }
            one.forget_read(numbers, out);
            self.has_lost_one = true;
            false
        });
        for computer in facts.computers.iter() {
            let one = self
                .by_computer
                .entry(computer.key.clone())
                .or_insert_with(|| One::new(computer.id));
            one.sync(computer, open, numbers, out);
        }
    }

    /// Local operation numbers start over on a new pairing. Check the global number as well.
    pub(super) fn may_dispatch(&self, key: &ComputerKey, number: Number, local: u64) -> bool {
        self.by_computer
            .get(key)
            .is_some_and(|one| one.change == Some(number) && one.rules.may_dispatch(local))
    }

    /// Return the computer whose overview needs a new reading after a confirmed choice.
    pub(super) fn answer(
        &mut self,
        number: Number,
        answer: Answer,
        numbers: &mut Numbers<Ordered>,
        out: &mut Orders,
    ) -> Option<ComputerKey> {
        let Ordered::Review(key, local) = numbers.get(number)? else {
            return None;
        };
        let key = key.clone();
        let local = *local;
        let Some(one) = self.by_computer.get_mut(&key) else {
            numbers.take(number);
            return None;
        };
        let slot = match &answer {
            Answer::Query(_) => &mut one.read,
            Answer::Change(_) => &mut one.change,
        };
        if *slot != Some(number) {
            if one.read != Some(number) && one.change != Some(number) {
                numbers.take(number);
            }
            return None;
        }
        *slot = None;
        numbers.take(number);
        let confirmed = |one: &One| matches!(one.rules.page().notice, Some(Notice::Confirmed(_)));
        let was_confirmed = confirmed(one);
        let displayed = |one: &One| match &one.rules.page().status {
            Status::Pending(card) => Some(card.key.clone()),
            _ => None,
        };
        let before = displayed(one);
        one.event(
            &key,
            Event::Answer {
                number: local,
                end: answer.end(),
            },
            numbers,
            out,
        );
        if one.seen.is_none() || before != displayed(one) {
            one.seen = Some(number);
        }
        (!was_confirmed && confirmed(one)).then_some(key)
    }
}

pub(super) enum Answer {
    Query(Result<Vec<u8>, Failure>),
    Change(TapEnd),
}

#[cfg(test)]
#[path = "../../tests/unit/reviews.rs"]
mod tests;

impl Answer {
    fn end(self) -> End {
        match self {
            Self::Query(Ok(body)) | Self::Change(TapEnd::Done(body)) => End::Answer(body),
            Self::Query(Err(Failure::Refused { code, detail, .. }))
            | Self::Change(TapEnd::Refused { code, detail, .. }) => End::Refused {
                code,
                causes: detail.as_deref().and_then(Causes::of_detail),
            },
            Self::Query(Err(_)) | Self::Change(TapEnd::NotSent | TapEnd::NotStored { .. }) => {
                End::NotSent(None)
            }
            Self::Change(TapEnd::MayHaveRun) => End::MayHaveRun,
        }
    }
}
