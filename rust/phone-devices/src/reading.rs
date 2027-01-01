//! When the lists are read, and what they change.

use cortexkit_fed_client::account_deletion::{DeletionError, DeletionView};
use cortexkit_fed_client::approvals::{ApprovalError, PendingCards};

use crate::calls::account_ended;
use crate::cards;
use crate::events::{Action, Millis, ReadId};
use crate::facts::{CardId, Check, Ended, Line};
use crate::limits::{AFTER_ITS_TIME, BETWEEN, READING, RENEWING};
use crate::machine::{Devices, Held, Known, Unsure};
use crate::turn::Turn;

/// The readings of one membership. One is under way at a time, and at most one waits.
#[derive(Debug, Default)]
pub(crate) struct Reads {
    under_way: Option<UnderWay>,
    /// Somebody wants a reading that begins from now on. It's `true` if it doesn't wait for the ten seconds.
    wished: Option<bool>,
    /// When the last one began.
    last: Option<Millis>,
    /// Until when the token is waited for.
    renewing: Option<Millis>,
    /// The token was just renewed. If it's refused again, that's a failure and not another reason to renew it.
    is_renewed: bool,
    /// How the last one ended: whether it has brought the lists.
    ended: Option<bool>,
}

#[derive(Clone, Copy, Debug)]
struct UnderWay {
    number: ReadId,
    /// The event at which it began.
    begun: u64,
    /// The time of day then.
    real: Millis,
    until: Millis,
    is_with_new_token: bool,
}

impl Reads {
    pub fn want(&mut self, is_urgent: bool) {
        self.wished = Some(is_urgent || self.wished == Some(true));
    }

    /// Whether the lists were read well and only just.
    pub fn is_fresh(&self, turn: &Turn) -> bool {
        let is_new = |last: Millis| turn.now.steady < last.saturating_add(BETWEEN);
        self.ended == Some(true) && self.last.is_some_and(is_new)
    }

    /// Whether another reading follows, because this one may not have everything.
    pub fn is_wished(&self) -> bool {
        self.wished.is_some()
    }

    pub fn renew(&mut self, turn: &mut Turn) {
        if self.renewing.is_none() {
            self.renewing = Some(turn.after(RENEWING));
            turn.act(Action::Renew);
        }
    }

    pub fn is_reading_overdue(&self, turn: &mut Turn) -> bool {
        (self.under_way).is_some_and(|under_way| turn.is_overdue(under_way.until))
    }

    pub fn is_renewal_overdue(&self, turn: &mut Turn) -> bool {
        self.renewing.is_some_and(|until| turn.is_overdue(until))
    }

    pub fn check(&self) -> Check {
        if self.under_way.is_some() || self.wished.is_some() {
            return Check::Checking;
        }
        match self.ended {
            None => Check::NotYet,
            Some(true) => Check::Checked,
            Some(false) => Check::Failed,
        }
    }

    fn begin(&mut self, turn: &mut Turn) {
        let Some(is_urgent) = self.wished else {
            return;
        };
        if self.under_way.is_some() || self.renewing.is_some() {
            return;
        }
        if !is_urgent
            && let Some(last) = self.last
            && !turn.has_come(last.saturating_add(BETWEEN))
        {
            return;
        }
        let number = ReadId(turn.number());
        turn.act(Action::Read(number));
        self.under_way = Some(UnderWay {
            number,
            begun: turn.count,
            real: turn.now.real,
            until: turn.after(READING),
            is_with_new_token: std::mem::take(&mut self.is_renewed),
        });
        // The guard's moment has to be known to the caller at once.
        turn.has_come(turn.after(READING));
        self.wished = None;
        self.last = Some(turn.now.steady);
    }
}

impl Devices {
    pub(crate) fn begin_reading(&mut self) {
        if self.is_front
            && let Some(known) = &mut self.member
        {
            known.reads.begin(&mut self.turn);
        }
    }

    pub(crate) fn was_read(
        &mut self,
        number: ReadId,
        end: Result<PendingCards, ApprovalError>,
        deletion: Result<Option<DeletionView>, DeletionError>,
    ) {
        let Some(known) = &mut self.member else {
            return;
        };
        let is_it = |under_way: &mut UnderWay| under_way.number == number;
        let Some(under_way) = known.reads.under_way.take_if(is_it) else {
            return;
        };
        // Each half counts for itself. The deletion comes first, because the lists look whether anything is left that waits.
        let deletion = deletion
            .map(|view| known.deletion_was_read(view, under_way.begun, &self.turn))
            .map_err(|error| match error {
                DeletionError::Refused { status: 401 } => ApprovalError::RenewToken,
                DeletionError::Terminal(reason) => ApprovalError::Terminal(reason),
                // There's nothing more to say about any other one than that it has failed.
                _ => ApprovalError::Transport,
            });
        known.reads.ended = Some(end.is_ok() && deletion.is_ok());
        let lists = end.map(|pending| known.take_lists(pending, under_way, &mut self.turn));
        // One half is enough for whoever has tapped an alert, as soon as it has something.
        let has_something = lists.is_ok() && known.has_cards()
            || deletion.is_ok() && known.deletions.waits().is_some();
        let errors: Vec<_> = [lists.err(), deletion.err()]
            .into_iter()
            .flatten()
            .collect();
        if errors.is_empty() {
            if self
                .setup_since
                .is_some_and(|since| under_way.begun >= since)
            {
                self.setup_since = None;
            }
            return self.arrive(under_way.begun);
        }
        if errors.contains(&ApprovalError::RenewToken) && !under_way.is_with_new_token {
            known.reads.renew(&mut self.turn);
            known.reads.want(true);
            return;
        }
        let ended = |error| match error {
            ApprovalError::Terminal(reason) => Some(reason),
            _ => None,
        };
        // Once is enough, also when both say it.
        if let Some(reason) = errors.into_iter().find_map(ended) {
            account_ended(reason, &mut self.turn);
        }
        // A setup alert needs both halves: a pending deletion prevents a request from opening.
        let is_for_all =
            (self.target.as_ref()).is_some_and(|target| target.card.is_none() && !target.for_setup);
        if has_something && is_for_all {
            self.arrive(under_way.begun);
        }
        self.failed_to_read();
    }

    pub(crate) fn reading_failed(&mut self) {
        if let Some(known) = &mut self.member {
            known.reads.under_way = None;
            self.failed_to_read();
        }
    }

    /// **The last list stays as it is.** That the phone couldn't ask says nothing about what waits.
    fn failed_to_read(&mut self) {
        if let Some(known) = &mut self.member {
            known.reads.ended = Some(false);
            known.deletion_wasnt_read();
            if known.reads.wished.is_none() {
                self.could_not_arrive();
            }
        }
    }

    pub(crate) fn renewed(&mut self, is_new: bool) {
        let Some(known) = &mut self.member else {
            return;
        };
        known.deletion_token_renewed(is_new, &mut self.turn);
        let reads = &mut known.reads;
        if reads.renewing.take().is_none() || reads.wished.is_none() {
            return;
        }
        if is_new {
            reads.is_renewed = true;
        } else {
            // With the old token it would only be refused again.
            reads.wished = None;
            self.failed_to_read();
        }
    }
}

impl Known {
    /// Takes in the lists.
    ///
    /// They're as old as the moment at which they were asked for. What is known since then stays: an answer that was confirmed
    /// meanwhile must not bring its card back because a slow list still has it.
    fn take_lists(&mut self, pending: PendingCards, under_way: UnderWay, turn: &mut Turn) {
        let begun = under_way.begun;
        let had_doubt = (self.open.as_ref())
            .and_then(|open| self.held(&open.id))
            .is_some_and(|held| held.doubt.is_some());
        let mut before = std::mem::take(&mut self.held);
        let mut held: Vec<Held> = Vec::new();
        let mut unreadable = Vec::new();
        let mut listed: Vec<CardId> = Vec::new();
        let mut doubts = Vec::new();
        for card in pending.cards {
            let id = cards::id(&card);
            if listed.contains(&id) {
                // Two different requests under one id can't be told apart by the person. The first counts, as in the library.
                unreadable.push((id.kind, Some(id.id)));
                continue;
            }
            listed.push(id.clone());
            let is_over = self
                .ends
                .get(&id)
                .is_some_and(|end| begun < end.as_of || cards::version(&card) < end.version);
            if is_over {
                continue;
            }
            let old = (before.iter().position(|held| held.id == id))
                .map(|place| before.swap_remove(place));
            let (doubt, was_read_for) = match old {
                Some(old) if old.as_of > begun => {
                    held.push(old);
                    continue;
                }
                Some(old) => (old.doubt, old.was_read_for),
                None => (None, None),
            };
            if let Some((unsure, _)) = doubt {
                doubts.push((id.clone(), unsure));
            }
            let at = cards::at(&card);
            let is_after_it = under_way.real >= at.saturating_add(AFTER_ITS_TIME);
            held.push(Held {
                id,
                card,
                as_of: begun,
                doubt: None,
                was_read_for: if is_after_it { Some(at) } else { was_read_for },
            });
        }
        // What this list doesn't have is gone, unless something newer says that it waits.
        held.extend(before.into_iter().filter(|held| held.as_of > begun));
        for card in pending.unreadable {
            let kind = cards::kind(card.kind);
            let is_known = card.id.as_ref().is_some_and(|id| {
                let id = CardId {
                    kind,
                    id: id.clone(),
                };
                held.iter().any(|held| held.id == id)
                    || self.ends.get(&id).is_some_and(|end| begun < end.as_of)
            });
            if !is_known {
                unreadable.push((kind, card.id));
            }
        }
        unreadable.sort();
        self.held = held;
        self.unreadable = unreadable;
        self.sort();
        // An end is needed only as long as an older list may be on its way, or this one still has the card.
        let open = self.open.as_ref().map(|open| open.id.clone());
        self.ends
            .retain(|id, end| end.as_of > begun || listed.contains(id));
        let is_near = |id: &CardId, held: &[Held]| {
            held.iter().any(|held| held.id == *id) || open.as_ref() == Some(id)
        };
        let held = &self.held;
        self.said.retain(|id, _| is_near(id, held));

        self.show_lists(had_doubt, &doubts, turn);
        if self.count_rows() == 0
            && self.reads.ended == Some(true)
            && !self.reads.is_wished()
            && let Some(since) = self.alerts_since
            && since <= begun
        {
            self.alerts_since = None;
            turn.act(Action::ClearAlerts);
        }
    }

    /// Brings the open page in line with the lists.
    fn show_lists(&mut self, had_doubt: bool, doubts: &[(CardId, Unsure)], turn: &mut Turn) {
        let Some(open) = &mut self.open else {
            return;
        };
        let id = open.id.clone();
        if let Some(held) = self.held.iter().find(|held| held.id == id) {
            if let Some((_, unsure)) = doubts.iter().find(|(of, _)| *of == id) {
                open.line = Some(match unsure {
                    Unsure::MayHaveArrived => Line::NotArrived,
                    Unsure::IsStored => Line::RemovalNotFinished,
                    Unsure::TookTooLong => Line::TookTooLong,
                });
            }
            let card = held.card.clone();
            self.show_newest(&card, turn);
            return;
        }
        if open.ended.is_some() {
            return;
        }
        let is_unreadable = (self.unreadable.iter())
            .any(|(kind, of)| *kind == id.kind && of.as_ref() == Some(&id.id));
        self.withdraw(&id, turn);
        if self.calls.iter().any(|call| call.id == id) {
            // An answer is on its way. Its end says more than a card that is missing.
            return;
        }
        if is_unreadable {
            if let Some(open) = &mut self.open {
                open.is_unreadable = true;
                open.field = None;
                open.line = None;
            }
        } else if had_doubt {
            // Perhaps it was this phone after all, and nobody has said so.
            let about = self.open.as_ref().map(|open| cards::about(&open.card));
            self.end_page(Ended::Over(about.and_then(|about| self.how(&id, about))));
        } else {
            self.is_gone(turn);
        }
    }

    /// Puts the cards into the order in which they're shown.
    pub fn sort(&mut self) {
        self.held.sort_by(|one, other| {
            let key = |held: &Held| (held.id.kind, cards::asked(&held.card));
            key(one)
                .cmp(&key(other))
                .then_with(|| one.id.cmp(&other.id))
        });
    }
}
