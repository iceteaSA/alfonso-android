use std::collections::BTreeMap;

use add_computer_page as page;

use super::{Adder, Wait, keeping::Commit, replies};
use crate::record::{Decision, Ready, Reply};
use crate::{
    AddState, AddView, Approver, CallError, Challenge, Checked, Destination, Link, Listing, Phase,
    Work, taking_back,
};

#[derive(Default)]
pub(super) struct Deliveries {
    attempts: BTreeMap<String, Attempt>,
    changes: Vec<LinkChange>,
}

struct LinkChange {
    destination: Destination,
    link: Link,
    answered: bool,
}

struct Attempt {
    number: Option<u64>,
    at: u64,
    failures: usize,
}

impl Deliveries {
    pub(super) fn wakes_at(&self) -> Option<u64> {
        self.attempts.values().map(|one| one.at).min()
    }
}

impl Adder {
    fn release(&self, request: &str) -> Option<(&Decision, &Ready)> {
        let (phase, row) = self.row.as_ref()?;
        if *phase == Phase::Deciding
            || row.request != request
            || self.declining.as_deref() == Some(request)
        {
            return None;
        }
        Some((row.decision.as_ref()?, row.ready.as_ref()?))
    }

    fn direct_ready(&self, decision: &Decision) -> bool {
        // The account can refuse an approval after taking the statement. A peer must not get
        // that statement until the account has accepted the decision and the phone has kept it.
        decision.approval.is_none()
            || self.row.as_ref().is_some_and(|(phase, row)| {
                *phase == Phase::Added
                    && row.approved.as_ref().is_some_and(|view| {
                        matches!(
                            view.state,
                            AddState::Waiting | AddState::Ready | AddState::Joined
                        ) && matches_decision(view, decision)
                    })
            })
    }

    fn all_direct(&self, decision: &Decision) -> bool {
        self.direct_ready(decision)
            && decision
                .recipients
                .iter()
                .all(|recipient| recipient.answered)
    }

    pub(super) fn approve(&mut self, number: u64, request: &str) {
        let body = self
            .row
            .as_ref()
            .filter(|(phase, _)| matches!(phase, Phase::Approving | Phase::Added))
            .and_then(|_| self.release(request))
            .and_then(|(decision, _)| decision.approval.clone());
        self.pending
            .retain(|_, wait| !matches!(wait, Wait::Approve { .. }));
        if let Some(body) = body {
            self.order(
                Work::Approve {
                    request: request.to_owned(),
                    body,
                },
                Some(Wait::Approve {
                    page: number,
                    request: request.to_owned(),
                }),
            );
        } else {
            self.page_event(page::Event::Approved(number, page::Approved::NotSent));
        }
    }

    pub(super) fn approved(
        &mut self,
        number: u64,
        request: &str,
        result: Result<AddView, CallError>,
    ) {
        let Some((decision, _)) = self.release(request) else {
            return;
        };
        let approval = match result {
            Ok(view) if matches_decision(&view, decision) => match view.state {
                AddState::Cancelled => page::Approved::TakenBack,
                AddState::Expired => page::Approved::Expired,
                AddState::Waiting | AddState::Ready | AddState::Joined => {
                    let Some(works_at) = replies::wall(view.works_at_ms) else {
                        return self
                            .page_event(page::Event::Approved(number, page::Approved::NoAnswer));
                    };
                    // A replay still carries the original approval time. Use the remaining wait,
                    // but only the service can say the wait has actually ended. The phone's clock
                    // can be wrong: one that is behind must not make the wait longer than it is,
                    // and one that is ahead must not ask the service again every moment.
                    let works_in_ms = if view.state == AddState::Waiting {
                        let left = view.works_at_ms.saturating_sub(self.now.wall);
                        left.min(decision.facts.wait_ms).max(10_000)
                    } else {
                        0
                    };
                    self.selected = Some(view);
                    page::Approved::Added {
                        works_at,
                        works_in_ms,
                    }
                }
            },
            Ok(_) | Err(CallError::Unknown(_)) | Err(CallError::TranscriptMismatch) => {
                page::Approved::NoAnswer
            }
            Err(CallError::NotSent(_)) => page::Approved::NotSent,
            Err(CallError::Refused(crate::Refusal::EnrollmentCancelled, _)) => {
                page::Approved::TakenBack
            }
            Err(error) => replies::refused(error, self.now)
                .map_or(page::Approved::NoAnswer, page::Approved::Refused),
        };
        self.page_event(page::Event::Approved(number, approval));
    }

    pub(super) fn hand_out(&mut self, number: u64, request: &str) {
        if self
            .row
            .as_ref()
            .is_some_and(|(phase, _)| *phase == Phase::Removing)
        {
            return self.page_event(page::Event::HandedOut(number, page::Sent::NoAnswer));
        }
        let Some((decision, ready)) = self.release(request) else {
            return self.page_event(page::Event::HandedOut(number, page::Sent::NoAnswer));
        };
        let Some(statement) = &ready.statement else {
            return self.page_event(page::Event::HandedOut(number, page::Sent::Arrived));
        };
        if self.all_direct(decision) {
            return self.page_event(page::Event::HandedOut(number, page::Sent::Arrived));
        }
        let body = statement.body.clone();
        self.pending
            .retain(|_, wait| !matches!(wait, Wait::Leave { .. }));
        self.order(
            Work::LeaveStatement {
                request: request.to_owned(),
                body,
            },
            Some(Wait::Leave {
                page: number,
                request: request.to_owned(),
            }),
        );
    }

    pub(super) fn left(&mut self, number: u64, request: &str, sent: page::Sent) {
        let Some((decision, _)) = self.release(request) else {
            return;
        };
        let answer = if self.all_direct(decision) {
            page::Sent::Arrived
        } else {
            sent
        };
        self.page_event(page::Event::HandedOut(number, answer));
    }

    pub(super) fn list(&mut self, number: u64, request: String) {
        let Some(identity) = &self.identity else {
            return self.page_event(page::Event::Standing(
                number,
                page::Standing::Refused(page::Refusal::SignedOut),
            ));
        };
        self.order(
            Work::ListAdds {
                account: identity.account.id.clone(),
            },
            Some(Wait::List {
                page: number,
                request,
            }),
        );
    }

    pub(super) fn listed(
        &mut self,
        number: u64,
        request: &str,
        result: Result<Listing, CallError>,
    ) {
        let account = self
            .identity
            .as_ref()
            .map(|identity| identity.account.id.as_str());
        let standing = match result {
            Ok(listing) => account.map_or(page::Standing::NotListed, |account| {
                crate::standing_for(account, request, None, &listing.rows)
            }),
            Err(error) => replies::refused(error, self.now)
                .map_or(page::Standing::NoAnswer, page::Standing::Refused),
        };
        self.page_event(page::Event::Standing(number, standing));
    }

    pub(super) fn take_back(&mut self, number: u64, request: &str) {
        let Some((Phase::Removing, row)) =
            self.row.as_ref().filter(|(_, row)| row.request == request)
        else {
            // The Store order can have failed and will be tried again. Nothing may be
            // sent before the Removing phase is durable.
            return self.cancel_not_sent(number);
        };
        let selected = row.approved.clone();
        let facts = row.decision.as_ref().map(|decision| decision.facts.clone());
        let already_signed = row.cancel.is_some();
        self.stop_deliveries();
        if already_signed && !self.cancel_needs_challenge {
            return self.send_cancel(number);
        }
        let (Some(selected), Some(facts)) = (selected, facts) else {
            return self.cancel_not_sent(number);
        };
        let work = Work::CancelChallenge {
            selected,
            approver: Approver {
                device_id: facts.device_id.clone(),
                key_id: facts.key_id.clone(),
            },
            facts: Some(Box::new(facts)),
        };
        self.order(
            work,
            Some(Wait::CancelChallenge {
                page: number,
                request: request.to_owned(),
            }),
        );
    }

    pub(super) fn cancel_challenge(
        &mut self,
        number: u64,
        request: String,
        result: Result<Challenge, CallError>,
    ) {
        let Some((Phase::Removing, row)) =
            self.row.as_ref().filter(|(_, row)| row.request == request)
        else {
            return self.cancel_not_sent(number);
        };
        let (Some(decision), Some(identity)) = (&row.decision, &self.identity) else {
            return self.cancel_not_sent(number);
        };
        let Some(selected) = &row.approved else {
            return self.cancel_not_sent(number);
        };
        let about = (selected, Some(&decision.facts.m0));
        match taking_back::asks(result, about, identity, self.now) {
            Ok((work, challenge)) => {
                let wait = Wait::CancelSign {
                    page: number,
                    request,
                    challenge,
                };
                self.order(work, Some(wait));
            }
            Err(answer) => self.page_event(page::Event::TakenBack(number, answer)),
        }
    }

    pub(super) fn cancel_checked(
        &mut self,
        number: u64,
        request: &str,
        challenge: Challenge,
        answer: Checked,
    ) {
        let Some((Phase::Removing, row)) =
            self.row.as_ref().filter(|(_, row)| row.request == request)
        else {
            return self.cancel_not_sent(number);
        };
        let signed = taking_back::signed(&challenge, answer, self.identity.as_ref(), self.now);
        let body = match signed {
            Ok(body) => body,
            Err(answer) => return self.page_event(page::Event::TakenBack(number, answer)),
        };
        let mut row = row.clone();
        row.cancel = Some(body);
        self.write(Some((Phase::Removing, row)), Commit::Cancel(number));
    }

    pub(super) fn send_cancel(&mut self, number: u64) {
        if let Some((Phase::Removing, row)) = &self.row
            && let Some(body) = row.cancel.clone()
        {
            self.cancel_needs_challenge = false;
            let request = row.request.clone();
            self.order(
                Work::Cancel {
                    request: request.clone(),
                    body,
                },
                Some(Wait::Cancel {
                    page: number,
                    request,
                }),
            );
        } else {
            self.cancel_not_sent(number);
        }
    }

    fn cancel_not_sent(&mut self, number: u64) {
        self.page_event(page::Event::TakenBack(number, page::TakenBack::NotSent));
    }

    pub(super) fn closes_checks(&mut self) {
        self.abandon_check();
        self.challenge = None;
        let mut removals = Vec::new();
        self.pending.retain(|_, wait| match wait {
            Wait::Prepare { .. } => false,
            Wait::CancelChallenge { page, .. } | Wait::CancelSign { page, .. } => {
                removals.push(*page);
                false
            }
            _ => true,
        });
        // A new retry may ask again, but an answer to a closed question must not reopen it.
        for number in removals {
            self.cancel_not_sent(number);
        }
    }

    pub(super) fn cancelled(
        &mut self,
        number: u64,
        request: &str,
        result: Result<AddView, CallError>,
    ) {
        let Some((decision, _)) = self.release(request) else {
            return;
        };
        // Keep the old bytes until a replacement is committed. A restart can replay them and learn again that the service needs a fresh
        // challenge.
        let needs_challenge = result
            .as_ref()
            .is_err_and(taking_back::needs_another_question);
        let answer =
            taking_back::answered(result, |view| matches_decision(view, decision), self.now);
        self.cancel_needs_challenge |= needs_challenge;
        self.page_event(page::Event::TakenBack(number, answer));
    }

    pub(super) fn deliver_due(&mut self) {
        self.apply_links();
        if self.writing {
            return;
        }
        let Some((Phase::Approving | Phase::Added, row)) = &self.row else {
            return;
        };
        let Some((decision, ready)) = self.release(&row.request) else {
            return;
        };
        let Some(statement) = &ready.statement else {
            return;
        };
        if !self.direct_ready(decision) {
            return;
        }
        if decision
            .recipients
            .iter()
            .all(|recipient| recipient.answered)
        {
            let leave = self.pending.iter().find_map(|(&number, wait)| match wait {
                Wait::Leave { page, request } if *request == row.request => Some((number, *page)),
                _ => None,
            });
            self.stop_deliveries();
            if let Some((number, page)) = leave {
                self.pending.remove(&number);
                self.page_event(page::Event::HandedOut(page, page::Sent::Arrived));
            }
            return;
        }
        let connected: Vec<_> = decision
            .recipients
            .iter()
            .filter(|recipient| !recipient.answered)
            .filter(|recipient| {
                self.bindings.iter().any(|binding| {
                    binding.connected
                        && binding.computer.device_key == recipient.destination.device_key
                        && binding.pairing_id == recipient.destination.pairing_id
                        && binding.local_pairing == recipient.destination.local_pairing
                        && binding.approval_key.as_deref() == Some(&decision.facts.key_id)
                })
            })
            .map(|recipient| recipient.destination.clone())
            .collect();
        let array = statement.array.clone();
        let mut stopped = Vec::new();
        self.delivery.attempts.retain(|key, attempt| {
            let still_connected = connected
                .iter()
                .any(|destination| destination.device_key == *key);
            if !still_connected && let Some(number) = attempt.number {
                stopped.push(number);
            }
            still_connected
        });
        for number in stopped {
            self.stop_delivery(number);
        }
        for destination in connected {
            let key = destination.device_key.clone();
            let attempt = self
                .delivery
                .attempts
                .entry(key.clone())
                .or_insert(Attempt {
                    number: None,
                    at: self.now.steady,
                    failures: 0,
                });
            if self.now.steady < attempt.at {
                continue;
            }
            if let Some(number) = attempt.number.take() {
                attempt.failed(self.now.steady);
                self.stop_delivery(number);
                continue;
            }
            let number = self.order(
                Work::Deliver {
                    destination: destination.clone(),
                    array: array.clone(),
                },
                Some(Wait::Deliver(destination)),
            );
            if let Some(attempt) = self.delivery.attempts.get_mut(&key) {
                attempt.number = Some(number);
                attempt.at = self.now.steady.saturating_add(30_000);
            }
        }
    }

    fn stop_delivery(&mut self, number: u64) {
        if self.pending.remove(&number).is_some() {
            self.order(Work::StopDelivery { number }, None);
        }
    }

    pub(super) fn stop_deliveries(&mut self) {
        let old = std::mem::take(&mut self.delivery);
        for number in old
            .attempts
            .into_values()
            .filter_map(|attempt| attempt.number)
        {
            self.stop_delivery(number);
        }
    }

    pub(super) fn delivered(
        &mut self,
        number: u64,
        destination: Destination,
        result: Option<Link>,
    ) {
        let Some(attempt) = self
            .delivery
            .attempts
            .get_mut(&destination.device_key)
            .filter(|attempt| attempt.number == Some(number))
        else {
            return;
        };
        if let Some(link) = result.filter(|link| *link != Link::Connected) {
            self.delivery.attempts.remove(&destination.device_key);
            self.delivery.changes.push(LinkChange {
                destination,
                link,
                answered: true,
            });
        } else {
            attempt.failed(self.now.steady);
        }
    }

    pub(super) fn connected(
        &mut self,
        request: &str,
        destination: Option<Destination>,
        local_pairing: i64,
    ) {
        if let Some(destination) = destination {
            let Some((decision, _)) = self.release(request) else {
                return;
            };
            if !decision
                .recipients
                .iter()
                .any(|recipient| recipient.destination == destination)
            {
                return;
            }
            self.delivery.changes.push(LinkChange {
                destination,
                link: Link::Connected,
                answered: false,
            });
        } else if self.release(request).is_some_and(|(decision, _)| {
            // Even a delayed report of the old session must not say that somebody
            // has pressed Continue on the new computer.
            decision.prior_pairing.is_none_or(|old| local_pairing > old)
        }) {
            self.phone_connected = true;
            self.links();
            self.page_event(page::Event::Continued {
                request: request.to_owned(),
            });
        }
    }

    fn apply_links(&mut self) {
        if self.delivery.changes.is_empty() {
            return;
        }
        let changes = std::mem::take(&mut self.delivery.changes);
        let Some((phase, row)) = self
            .row
            .as_ref()
            .filter(|(phase, row)| *phase != Phase::Deciding && row.ready.is_some())
        else {
            return;
        };
        let mut row = row.clone();
        let Some(decision) = row.decision.as_mut() else {
            return;
        };
        for LinkChange {
            destination,
            link,
            answered,
        } in changes
        {
            if let Some(recipient) = decision
                .recipients
                .iter_mut()
                .find(|recipient| recipient.destination == destination)
            {
                recipient.answered |= answered;
                if !matches!(recipient.reply, Some(Reply::Connected)) {
                    recipient.reply = Some(Reply::from(link));
                }
            }
        }
        self.write(Some((*phase, row)), Commit::Link);
    }

    pub(super) fn links(&mut self) {
        let Some((_, row)) = &self.row else { return };
        let Some(decision) = &row.decision else {
            return;
        };
        let links = decision
            .recipients
            .iter()
            .filter_map(|recipient| {
                Some((
                    Some(recipient.destination.device_key.clone()),
                    Link::from(recipient.reply?),
                ))
            })
            .chain(self.phone_connected.then_some((None, Link::Connected)))
            .collect();
        self.page_event(page::Event::Links {
            request: row.request.clone(),
            links,
        });
    }
}

impl Attempt {
    fn failed(&mut self, now: u64) {
        const PAUSES: [u64; 5] = [1_000, 2_000, 5_000, 15_000, 60_000];
        self.number = None;
        self.at = now.saturating_add(PAUSES.get(self.failures).copied().unwrap_or(60_000));
        self.failures = self.failures.saturating_add(1);
    }
}

fn matches_decision(view: &AddView, decision: &Decision) -> bool {
    let facts = &decision.facts;
    view.request == facts.request
        && view.account == facts.account
        && view.device_id == facts.computer.device_key
        && view.name == facts.computer.name
        && view.platform == facts.computer.platform
        && view.far == facts.far
        && view.approver_device_id == facts.device_id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ListedAdd;

    #[test]
    fn read_adds_treats_an_unreadable_row_as_not_listed_not_gone() {
        assert_eq!(
            crate::standing_for(
                "account",
                "request",
                None,
                &[ListedAdd::Unreadable(Some("request".into()))]
            ),
            page::Standing::NotListed
        );
    }
}
