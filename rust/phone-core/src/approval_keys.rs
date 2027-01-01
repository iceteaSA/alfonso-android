//! Connects the approval-key rules to the current account, pairing and session.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use approval_standing::{
    Action, AskEnd, Event, Front, Number, PhoneKey, REGISTER, STANDING, Session, Standing, View,
};
use phone_changes::Answer;
use phone_feature::Offer;
use phone_views::ComputerKey;
use phone_wire::services::CALLOSUM;
use phone_wire::{ConsentKeyState, consent_key, read_consent_key};

use crate::calls::Call;
use crate::clock::Time;
use crate::doing::Doing;
use crate::driver::{ChangeEnd, ChangeNumber, LookNumber, Order, SessionId};
use crate::kotlin::View as Page;
use crate::work::Work;

const PATIENCE: i64 = 20_000;

type FrontPage = (ComputerKey, Front);

#[derive(Default)]
pub(crate) struct ApprovalKeys {
    keys: BTreeMap<ComputerKey, PhoneKey>,
    front: Option<FrontPage>,
    views: Arc<BTreeMap<ComputerKey, View>>,
    reads: BTreeMap<LookNumber, InFlight>,
    registrations: BTreeMap<ChangeNumber, InFlight>,
    ended: VecDeque<(InFlight, Event)>,
    actions: VecDeque<(ComputerKey, Action)>,
}

struct InFlight {
    computer: ComputerKey,
    session: SessionId,
    number: Number,
}

impl ApprovalKeys {
    pub(crate) fn views(&self) -> Arc<BTreeMap<ComputerKey, View>> {
        self.views.clone()
    }

    pub(crate) fn is_reading(&self, look: LookNumber) -> bool {
        self.reads.contains_key(&look)
    }

    pub(crate) fn is_registering(&self, change: ChangeNumber) -> bool {
        self.registrations.contains_key(&change)
    }

    pub(crate) fn answered(&mut self, look: LookNumber, answer: Option<Answer>) {
        if let Some(read) = self.reads.remove(&look) {
            let reply = match answer {
                Some(Answer::Body(body)) => Some(body),
                _ => None,
            };
            let event = Event::Answered {
                number: read.number,
                reply,
            };
            self.ended.push_back((read, event));
        }
    }

    pub(crate) fn registered(&mut self, change: ChangeNumber, end: ChangeEnd) {
        if let Some(register) = self.registrations.remove(&change) {
            let end = match end {
                ChangeEnd::Ran(Answer::Body(body)) => match read_consent_key(&body) {
                    Ok(said)
                        if matches!(
                            said.state,
                            ConsentKeyState::Registered | ConsentKeyState::AlreadyRegistered
                        ) =>
                    {
                        AskEnd::Sent
                    }
                    _ => AskEnd::Unknown,
                },
                ChangeEnd::Ran(Answer::Refused { .. }) | ChangeEnd::DidNotRun(_) => AskEnd::Refused,
                ChangeEnd::Unknown(_) => AskEnd::Unknown,
            };
            self.finish_registration(register, end);
        }
    }

    fn finish_registration(&mut self, register: InFlight, end: AskEnd) {
        let event = Event::Asked {
            number: register.number,
            end,
        };
        self.ended.push_back((register, event));
    }

    fn tell(&mut self, computer: &ComputerKey, event: Event) {
        if let Some(key) = self.keys.get_mut(computer) {
            self.actions.extend(
                key.handle(event)
                    .into_iter()
                    .map(|action| (computer.clone(), action)),
            );
        }
    }

    fn sync(
        &mut self,
        sessions: &BTreeMap<ComputerKey, Option<Session>>,
        front: Option<FrontPage>,
    ) {
        let front = front.filter(|(computer, _)| sessions.contains_key(computer));
        let changed_front = self.front != front;
        if changed_front && let Some((computer, _)) = self.front.take() {
            self.tell(&computer, Event::Front(None));
        }
        self.keys.retain(|computer, key| {
            if !sessions.contains_key(computer) {
                key.handle(Event::Session(None));
                false
            } else {
                true
            }
        });
        for (computer, session) in sessions {
            self.keys.entry(computer.clone()).or_default();
            self.tell(computer, Event::Session(session.clone()));
        }
        if changed_front && let Some((computer, page)) = &front {
            self.tell(computer, Event::Front(Some(page.clone())));
        }
        self.front = front;

        // A late answer can have the same request number as a new pairing's first read.
        while let Some((end, event)) = self.ended.pop_front() {
            if is_session(sessions, &end.computer, end.session) {
                self.tell(&end.computer, event);
            }
        }
    }

    fn publish(&mut self) -> Vec<(ComputerKey, Standing)> {
        let mut next = BTreeMap::new();
        let mut changed = Vec::new();
        for (computer, key) in &self.keys {
            let view = key.view();
            let before = self.views.get(computer).copied().unwrap_or_default();
            if before.standing != view.standing {
                changed.push((computer.clone(), view.standing));
            }
            if view != View::default() {
                next.insert(computer.clone(), view);
            }
        }
        for (computer, before) in self.views.iter() {
            if !self.keys.contains_key(computer) && before.standing != Standing::NotKnown {
                changed.push((computer.clone(), Standing::NotKnown));
            }
        }
        if next != *self.views {
            self.views = Arc::new(next);
        }
        changed
    }
}

fn is_session(
    sessions: &BTreeMap<ComputerKey, Option<Session>>,
    computer: &ComputerKey,
    session: SessionId,
) -> bool {
    sessions
        .get(computer)
        .and_then(Option::as_ref)
        .is_some_and(|its| its.id == session.0)
}

impl Work {
    fn approval_sessions(&self) -> BTreeMap<ComputerKey, Option<Session>> {
        let Some(meeting) = self
            .meeting
            .as_ref()
            .filter(|_| self.ending.is_none() && self.membership.signed_in)
        else {
            return BTreeMap::new();
        };
        let account = self.approval_account();
        let key = self
            .doing
            .as_ref()
            .and_then(|doing| doing.signers().own_key())
            .map(|key| key.public.fingerprint());
        meeting
            .approval_key_sessions()
            .map(|(computer, link)| {
                let session = link.zip(account).map(|((session, pairing), account)| {
                    let offers = self.features.offered_in(Some(session.0)).offers;
                    Session {
                        id: session.0,
                        pairing: pairing.to_string(),
                        account: account.to_owned(),
                        key: key.as_ref().map(|key| key.as_str().to_owned()),
                        offers_standing: offers.of(CALLOSUM, STANDING) == Offer::Yes,
                        offers_register: offers.of(CALLOSUM, REGISTER) == Offer::Yes,
                    }
                });
                (computer.clone(), session)
            })
            .collect()
    }

    fn approval_front(&self) -> Option<FrontPage> {
        if !self.counts_as_front() || self.is_leaving() || self.ending.is_some() {
            return None;
        }
        self.features.approval_key_front().or_else(|| {
            self.review_view_is_in_front(&Page::Approval)
                .then(|| self.doing.as_ref().and_then(Doing::settings_standing_front))
                .flatten()
        })
    }

    pub(crate) fn look_at_approval_keys(&mut self, now: Time) {
        self.update_approval_keys(None, now);
    }

    pub(crate) fn ask_approval_key_again(&mut self, computer: ComputerKey, now: Time) {
        self.update_approval_keys(Some(computer), now);
    }

    fn update_approval_keys(&mut self, tap: Option<ComputerKey>, now: Time) {
        let front = self.approval_front();
        let sessions = self.approval_sessions();
        self.approval_keys.sync(&sessions, front);
        if let Some(computer) = tap
            && self
                .approval_keys
                .front
                .as_ref()
                .is_some_and(|(key, page)| *key == computer && *page == Front::Computer)
        {
            self.approval_keys.tell(&computer, Event::AskAgain);
        }
        while let Some((computer, action)) = self.approval_keys.actions.pop_front() {
            self.send_approval_key_action(&sessions, computer, action);
        }
        for (computer, standing) in self.approval_keys.publish() {
            self.doing(|doing| doing.approval_standing(&computer, standing, now.now()));
        }
    }

    fn send_approval_key_action(
        &mut self,
        sessions: &BTreeMap<ComputerKey, Option<Session>>,
        computer: ComputerKey,
        action: Action,
    ) {
        let (number, session) = match &action {
            Action::Read { number, session }
            | Action::Register {
                number, session, ..
            } => (*number, SessionId(*session)),
        };
        let Some(machine) = self.approval_keys.keys.get(&computer) else {
            return;
        };
        if !is_session(sessions, &computer, session) || !machine.may_leave(number) {
            return;
        }
        let (Some(doing), Some(meeting)) = (&mut self.doing, &mut self.meeting) else {
            return;
        };
        let flight = InFlight {
            computer: computer.clone(),
            session,
            number,
        };
        match action {
            Action::Read { .. } => {
                let look = doing.next_look();
                let call = Call {
                    service: CALLOSUM,
                    operation: STANDING,
                    params: "{}".to_owned(),
                };
                if meeting.hand_on(Order::LookInSession {
                    look,
                    computer,
                    session,
                    call,
                    time: PATIENCE,
                }) {
                    self.approval_keys.reads.insert(look, flight);
                } else {
                    self.approval_keys.tell(
                        &flight.computer,
                        Event::Answered {
                            number,
                            reply: None,
                        },
                    );
                }
            }
            Action::Register { key, .. } => {
                let params = doing
                    .signers()
                    .own_key()
                    .filter(|own| own.public.fingerprint().as_str() == key)
                    .and_then(|own| consent_key(&own.bytes, &own.chain));
                let sent = params.is_some_and(|params| {
                    let change = doing.next_change();
                    let call = Call {
                        service: CALLOSUM,
                        operation: REGISTER,
                        params,
                    };
                    if meeting.hand_on(Order::Change {
                        report_handoff: false,
                        session: Some(session),
                        change,
                        computer: computer.clone(),
                        sequence: phone_changes::Order::Now,
                        call,
                        piece: None,
                        time: PATIENCE,
                    }) {
                        self.approval_keys.registrations.insert(change, flight);
                        true
                    } else {
                        false
                    }
                });
                if !sent {
                    self.approval_keys.tell(
                        &computer,
                        Event::Asked {
                            number,
                            end: AskEnd::Refused,
                        },
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
