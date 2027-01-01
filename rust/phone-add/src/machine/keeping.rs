use add_computer_page as page;
use cortexkit_add_computer::run_of;

use super::{Adder, Exchanging, Wait};
use crate::record::{self, Decision, Recipient, Row};
use crate::{Pairing, Phase, Work, Write, Written, signing};

pub(super) enum Commit {
    Page(u64),
    Wipe(Option<String>),
    Delete(Option<String>),
    BadRow(Option<String>),
    Cancel(u64),
    Link,
}

impl Adder {
    pub(super) fn restore(&mut self) {
        let Some(record) = self.recovery.take() else {
            return;
        };
        self.revision = Some(record.revision);
        if let Some((row, phase, _)) = Row::open(&record) {
            if self
                .identity
                .as_ref()
                .is_none_or(|identity| identity.account.id != row.account)
            {
                self.stop();
                return;
            }
            self.selected = row.approved.clone();
            self.row = Some((phase, row));
            self.links();
            self.page_event(page::Event::Woke);
        } else {
            // Even unreadable bytes may hold a signature. Remove them before asking the service to end it.
            self.write(None, Commit::BadRow(record::read_request(&record)));
        }
    }

    pub(super) fn deciding(&self) -> Option<&Decision> {
        let (phase, row) = self.row.as_ref()?;
        (*phase == Phase::Deciding)
            .then_some(row.decision.as_ref())
            .flatten()
    }

    pub(super) fn store(&mut self, number: u64, kept: page::Kept) {
        let (Some(phase), Some(request)) = (record::phase(&kept), kept.request()) else {
            return self.page_event(page::Event::Stored(number, false));
        };
        match phase {
            Phase::Deciding if self.signed.is_some() && self.row.is_none() => {
                let Some(row) = self.seal_decision(request, &kept) else {
                    return self.page_event(page::Event::Stored(number, false));
                };
                self.write(Some((phase, row)), Commit::Page(number));
            }
            Phase::Deciding => {
                self.abandon_check();
                self.signed = None;
                self.prepared_statement = None;
                self.ready = None;
                self.receipt = None;
                self.stop_deliveries();
                self.wipe_row(request, Some(&kept));
            }
            Phase::Approving => {
                let (Some((Phase::Deciding, deciding)), Some(ready)) =
                    (&self.row, self.ready.take())
                else {
                    return self.page_event(page::Event::Stored(number, false));
                };
                if deciding.request != request
                    || deciding.decision.is_none()
                    || self.declining.as_deref() == Some(request)
                {
                    return self.page_event(page::Event::Stored(number, false));
                }
                let mut row = deciding.with_page(&kept);
                if let Some(decision) = row.decision.as_mut() {
                    decision.statement = None;
                }
                row.ready = Some(ready);
                self.write(Some((phase, row)), Commit::Page(number));
            }
            Phase::Added | Phase::Removing => {
                let Some((prior, row)) = self
                    .row
                    .as_ref()
                    .filter(|(_, row)| row.request == request && row.ready.is_some())
                else {
                    return self.page_event(page::Event::Stored(number, false));
                };
                if *prior == Phase::Deciding {
                    return self.page_event(page::Event::Stored(number, false));
                }
                let mut row = row.with_page(&kept);
                if let Some(selected) = &self.selected {
                    row.approved = Some(selected.clone());
                }
                self.write(Some((phase, row)), Commit::Page(number));
            }
        }
    }

    fn seal_decision(&mut self, request: &str, kept: &page::Kept) -> Option<Row> {
        let signed = self.signed.take()?;
        let exchange = self.exchange.as_mut()?;
        if signed.decision.request != request
            || exchange.request != request
            || self.now.steady >= exchange.ends
        {
            return None;
        }
        let Exchanging::WaitingForPerson(await_person) =
            std::mem::replace(&mut exchange.state, Exchanging::Ended)
        else {
            return None;
        };
        let run = run_of(exchange.m0.expose()).ok()?;
        let (receipt, m3) = await_person.approve(&signed.approval).ok()?;
        let message = signing::message(3, m3)?;
        let pairing = Pairing {
            request: request.to_owned(),
            run,
            computer: signed.facts.computer.clone(),
            approval: signed.approval,
            proof_key: self.proof.as_ref().map(|proof| proof.key.clone()),
        };
        let recipients = signed
            .recipients
            .into_iter()
            .map(|destination| Recipient {
                destination,
                reply: None,
                answered: false,
            })
            .collect();
        let mut row = Row::new(signed.facts.account.clone(), request.to_owned(), kept);
        let prior_pairing = self.bindings.iter().find_map(|binding| {
            (binding.computer.device_key == pairing.computer.device_key)
                .then_some(binding.local_pairing)
        });
        row.decision = Some(Decision {
            facts: signed.facts,
            pairing,
            message,
            approval: signed.approval_body,
            statement: signed.statement_signed,
            recipients,
            prior_pairing,
            // A restart from this provisional timestamp can only decline. The live deadline
            // starts when the store acknowledges this write and lets the message leave.
            sent_at: self.now.steady,
            boot: self.now.boot,
        });
        self.prepared_statement = signed.statement;
        exchange.state = Exchanging::WaitingForFour(receipt);
        Some(row)
    }

    fn wipe_row(&mut self, request: &str, kept: Option<&page::Kept>) {
        if let Some((_, row)) = self.row.as_ref().filter(|(_, row)| {
            row.request == request && (row.decision.is_some() || row.ready.is_some())
        }) {
            let key = row
                .decision
                .as_ref()
                .and_then(|decision| decision.pairing.proof_key.clone());
            if let Some(kept) = kept {
                let mut safe = row.with_page(kept);
                safe.wiped();
                self.write(Some((Phase::Deciding, safe)), Commit::Wipe(key));
            } else if self
                .row
                .as_ref()
                .is_some_and(|(phase, _)| *phase == Phase::Deciding)
            {
                let mut safe = row.clone();
                safe.wiped();
                self.write(Some((Phase::Deciding, safe)), Commit::Wipe(key));
            } else {
                // A restart after a delete has no way to release old bytes. A deciding tombstone
                // cannot carry the page text of an approving row.
                self.write(None, Commit::Wipe(key));
            }
        }
    }

    pub(super) fn write(&mut self, value: Option<(Phase, Row)>, goal: Commit) {
        let encoded = match &value {
            Some((phase, row)) => match row.encode() {
                Some(encoded) => Some((*phase, encoded)),
                None => return self.written(value, goal, Written::Failed),
            },
            None => None,
        };
        self.writing = true;
        self.order(
            Work::Write(Write {
                expected: self.revision,
                value: encoded,
            }),
            Some(Wait::Write {
                value: value.map(Box::new),
                goal,
            }),
        );
    }

    pub(super) fn written(
        &mut self,
        mut value: Option<(Phase, Row)>,
        goal: Commit,
        result: Written,
    ) {
        self.writing = false;
        match result {
            Written::Row(revision) if value.is_some() && revision > self.revision.unwrap_or(0) => {
                if matches!(goal, Commit::Page(_))
                    && let Some((Phase::Deciding, row)) = value.as_mut()
                    && let Some(decision) = row.decision.as_mut()
                {
                    decision.sent_at = self.now.steady;
                }
                self.revision = Some(revision);
                self.row = value;
            }
            Written::Deleted if value.is_none() => {
                self.revision = None;
                self.row = None;
                self.selected = None;
            }
            Written::Failed => {
                match goal {
                    Commit::Page(number) => {
                        self.page_event(page::Event::Stored(number, false));
                    }
                    Commit::Cancel(number) => {
                        self.page_event(page::Event::TakenBack(number, page::TakenBack::NotSent))
                    }
                    Commit::Link => {}
                    _ => self.stop(),
                }
                return;
            }
            _ => {
                self.stop();
                self.reread();
                return;
            }
        }
        match goal {
            Commit::Page(number) => self.page_event(page::Event::Stored(number, true)),
            Commit::Cancel(number) => self.send_cancel(number),
            Commit::Delete(key) | Commit::Wipe(key) => {
                if key.is_some() && self.proof.as_ref().map(|proof| &proof.key) == key.as_ref() {
                    self.proof = None;
                }
                if let Some(key) = key {
                    self.order(Work::DropUnusedProof { key }, None);
                }
            }
            Commit::BadRow(request) => {
                if let Some(request) = request {
                    self.order(Work::Decline { request }, None);
                }
            }
            Commit::Link => self.links(),
        }
    }

    pub(super) fn reread(&mut self) {
        if !self.had_conflict {
            self.had_conflict = true;
            self.order(Work::ReadRecord, Some(Wait::ReadRecord));
        }
    }

    pub(super) fn send(&mut self, number: u64, request: &str) {
        let body = self
            .deciding()
            .filter(|decision| decision.facts.request == request && decision.in_time(self.now))
            .map(|d| d.message.clone());
        if let Some(body) = body {
            self.order(
                Work::SendMessage {
                    request: request.to_owned(),
                    body,
                },
                Some(Wait::Send { page: number }),
            );
        } else {
            self.page_event(page::Event::Sent(
                number,
                page::Sent::Refused(page::Refusal::NoRequest),
            ));
        }
    }

    pub(super) fn decline(&mut self, number: u64, request: Option<String>) {
        let Some(request) = request else {
            if let Some(Wait::Take { declined, .. }) =
                self.latest_take.and_then(|id| self.pending.get_mut(&id))
            {
                *declined = Some(number);
            } else {
                self.page_event(page::Event::Declined(number, page::Sent::Arrived));
            }
            return;
        };
        if self
            .row
            .as_ref()
            .is_some_and(|(_, row)| row.request == request && row.decision.is_some())
        {
            self.todo.push_front(page::Do::Decline {
                number,
                request: Some(request.clone()),
            });
            self.wipe_row(&request, None);
            return;
        }
        if self
            .exchange
            .as_ref()
            .is_some_and(|exchange| exchange.request == request)
        {
            let no = self.exchange.as_mut().and_then(|exchange| {
                match std::mem::replace(&mut exchange.state, Exchanging::Ended) {
                    Exchanging::WaitingForPerson(await_person) => {
                        signing::message(3, await_person.decline())
                    }
                    other => {
                        exchange.state = other;
                        None
                    }
                }
            });
            self.end_exchange();
            self.drop_proof();
            if let Some(body) = no {
                self.order(
                    Work::SendMessage {
                        request: request.clone(),
                        body,
                    },
                    None,
                );
            }
        }
        self.service_decline(number, request);
    }

    pub(super) fn service_decline(&mut self, number: u64, request: String) {
        if self
            .row
            .as_ref()
            .is_some_and(|(_, row)| row.request == request)
        {
            self.declining = Some(request.clone());
        }
        self.order(
            Work::Decline { request },
            Some(Wait::Decline { page: number }),
        );
    }

    pub(super) fn take_in(&mut self, request: &str) {
        let pairing = self.row.as_ref().and_then(|(phase, row)| {
            if !matches!(phase, Phase::Added | Phase::Removing)
                || row.request != request
                || row.ready.is_none()
            {
                return None;
            }
            row.decision
                .as_ref()
                .map(|decision| decision.pairing.clone())
        });
        if let Some(pairing) = pairing {
            self.pairing_wait = true;
            self.order(Work::StorePairing(Box::new(pairing)), Some(Wait::Pairing));
        }
    }

    pub(super) fn take_out(&mut self, request: &str) {
        self.stop_deliveries();
        let device_id = self
            .row
            .as_ref()
            .filter(|(_, row)| row.request == request)
            .and_then(|(_, row)| row.decision.as_ref())
            .map(|decision| decision.pairing.computer.device_key.clone())
            .or_else(|| {
                self.removal
                    .take()
                    .filter(|(id, _)| id == request)
                    .and_then(|(_, device_id)| device_id)
            });
        self.order(
            Work::EndPairing {
                request: request.to_owned(),
                device_id,
            },
            None,
        );
    }

    pub(super) fn forget(&mut self, request: &str) {
        let Some((_, row)) = self.row.as_ref().filter(|(_, row)| row.request == request) else {
            return;
        };
        let key = row
            .decision
            .as_ref()
            .and_then(|decision| decision.pairing.proof_key.clone());
        self.end_exchange();
        self.stop_deliveries();
        self.write(None, Commit::Delete(key));
    }
}
