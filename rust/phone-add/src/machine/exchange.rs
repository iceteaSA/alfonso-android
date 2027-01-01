use add_computer_page as page;
use cortexkit_add_computer::{Error, NotStoredReason, Receipt, run_of};

use super::{Adder, Exchange, Exchanging, Wait, replies};
use crate::{CallError, Messages, Network, NotSent, RunOutcome, RunStart, Taken, Work, signing};

pub(super) enum PollWait {
    Ready,
    AgainAt { at: u64, service_delay: bool },
    Slot,
}

impl Adder {
    pub(super) fn take(&mut self, number: u64, find: page::Find) {
        if self.identity.is_none() {
            self.page_event(page::Event::Found(
                number,
                page::Found::Refused(page::Refusal::SignedOut),
            ));
            return;
        }
        if self.row.is_some() {
            self.page_event(page::Event::Found(
                number,
                page::Found::Refused(page::Refusal::Busy),
            ));
            return;
        }
        self.end_exchange();
        self.drop_proof();
        self.shown = None;
        self.phone_connected = false;
        self.cancel_needs_challenge = false;
        self.challenge = None;
        self.press_at = None;
        self.declining = None;
        let id = self.order(
            Work::Take { find },
            Some(Wait::Take {
                page: number,
                declined: None,
            }),
        );
        self.latest_take = Some(id);
    }

    pub(super) fn taken(
        &mut self,
        id: u64,
        number: u64,
        declined: Option<u64>,
        result: Result<Taken, CallError>,
    ) {
        let current = self.latest_take == Some(id);
        if current {
            self.latest_take = None;
        }
        if let Some(decline) = declined {
            match result {
                Ok(taken) if crate::record::request_id(&taken.request) => {
                    self.service_decline(decline, taken.request);
                }
                Ok(_) | Err(_) => {
                    self.page_event(page::Event::Declined(decline, page::Sent::Arrived))
                }
            }
            return;
        }
        if !current {
            return;
        }
        let result = match result {
            Ok(taken) if crate::record::request_id(&taken.request) => {
                let ends_in_ms = taken
                    .expires_at_ms
                    .saturating_sub(self.now.wall)
                    .min(600_000);
                self.exchange = Some(Exchange {
                    request: taken.request.clone(),
                    m0: taken.m0,
                    ends: self.now.steady.saturating_add(ends_in_ms),
                    m2_until: self.now.steady.saturating_add(ends_in_ms.min(60_000)),
                    page: 0,
                    run: None,
                    state: Exchanging::Taken,
                    poll_wait: PollWait::Ready,
                    computer: None,
                });
                page::Found::Taken {
                    request: taken.request,
                    ends_in_ms,
                }
            }
            Err(CallError::Refused(crate::Refusal::ClientTooOld, _)) => {
                page::Found::TooOld(page::TooOld::Here)
            }
            Err(error) => replies::refused(error, self.now)
                .map_or(page::Found::NoAnswer, page::Found::Refused),
            _ => page::Found::NoAnswer,
        };
        self.page_event(page::Event::Found(number, result));
    }

    pub(super) fn begin(&mut self, number: u64, code: page::Code) {
        let Some(exchange) = self
            .exchange
            .as_mut()
            .filter(|x| matches!(x.state, Exchanging::Taken))
        else {
            self.page_event(page::Event::Exchanged(number, page::Exchanged::NoAnswer));
            return;
        };
        exchange.page = number;
        let run = match run_of(exchange.m0.expose()) {
            Ok(run) => run,
            Err(error) => return self.fail_exchange(number, exchange_error(error)),
        };
        let scanned = code.is_scanned();
        let code = code.into_exchange();
        let entered = if scanned {
            super::Entered::scanned(&code)
        } else {
            super::Entered::typed(&code)
        };
        let Ok(entered) = entered else {
            return self.fail_exchange(number, page::Exchanged::NoMatch);
        };
        if self.now.steady >= exchange.m2_until {
            return self.fail_exchange(number, page::Exchanged::NoAnswer);
        }
        // The kind must not distinguish the same run in the durable deduplication index.
        let digest = signing::digest(&run);
        exchange.run = Some(digest);
        exchange.state = Exchanging::Starting(entered);
        self.order(
            Work::BeginRun {
                digest,
                wall_ms: self.now.wall,
            },
            Some(Wait::Begin {
                page: number,
                digest,
            }),
        );
    }

    pub(super) fn run_started(&mut self, number: u64, digest: [u8; 32], result: RunStart) {
        let Some(exchange) = self
            .exchange
            .as_mut()
            .filter(|x| x.page == number && matches!(x.state, Exchanging::Starting(_)))
        else {
            if result == RunStart::Started {
                self.finished_run(digest, RunOutcome::WithoutResult);
            }
            return;
        };
        let Exchanging::Starting(entered) =
            std::mem::replace(&mut exchange.state, Exchanging::Ended)
        else {
            return;
        };
        let refusal = match result {
            RunStart::Started if self.now.steady >= exchange.m2_until => {
                Some(page::Exchanged::NoAnswer)
            }
            RunStart::Started => None,
            RunStart::AlreadyTried => Some(page::Exchanged::NoMatch),
            RunStart::Limited(wait) => Some(page::Exchanged::TooManyWrong {
                until: replies::wall(self.now.wall.saturating_add(wait)),
            }),
            RunStart::Failed => Some(page::Exchanged::NoAnswer),
        };
        if let Some(refusal) = refusal {
            if result != RunStart::Started {
                exchange.run = None;
            }
            return self.fail_exchange(number, refusal);
        }
        let (approver, m1) =
            match super::Approver::begin(entered, &exchange.request, exchange.m0.expose()) {
                Ok(message) => message,
                Err(error) => return self.fail_exchange(number, exchange_error(error)),
            };
        let Some(body) = signing::message(1, m1) else {
            return self.fail_exchange(number, page::Exchanged::NoAnswer);
        };
        exchange.state = Exchanging::WaitingForTwo(approver);
        let request = exchange.request.clone();
        self.order(
            Work::SendMessage { request, body },
            Some(Wait::First { page: number }),
        );
        self.poll();
    }

    pub(super) fn first_sent(&mut self, number: u64, result: Result<(), CallError>) {
        if self
            .exchange
            .as_ref()
            .is_some_and(|x| x.page == number && matches!(x.state, Exchanging::WaitingForTwo(_)))
        {
            match result {
                Err(CallError::NotSent(_)) => self.fail_exchange(number, page::Exchanged::NoAnswer),
                Err(error @ (CallError::Refused(..) | CallError::TranscriptMismatch)) => {
                    let refusal =
                        replies::refused(error, self.now).unwrap_or(page::Refusal::Mistake);
                    self.fail_exchange(number, page::Exchanged::Refused(refusal));
                }
                Ok(()) | Err(CallError::Unknown(_)) => {}
            }
        }
    }

    pub(super) fn poll(&mut self) {
        let Some(exchange) = &self.exchange else {
            return;
        };
        let Some((after, until)) = self.poll_limit() else {
            return;
        };
        if self.now.steady >= until
            || match exchange.poll_wait {
                PollWait::Ready => false,
                PollWait::AgainAt { at, .. } => self.now.steady < at,
                PollWait::Slot => true,
            }
        {
            return;
        }
        let page = exchange.page;
        if self
            .pending
            .values()
            .any(|w| matches!(w, Wait::Poll { page: p, after: a } if *p == page && *a == after))
        {
            return;
        }
        let wait_s = (until.saturating_sub(self.now.steady) / 1000).min(25) as u8;
        let request = exchange.request.clone();
        self.set_poll_wait(PollWait::Ready);
        self.order(
            Work::ReadMessages {
                request,
                after,
                wait_s,
            },
            Some(Wait::Poll { page, after }),
        );
    }

    fn poll_limit(&self) -> Option<(u8, u64)> {
        let exchange = self.exchange.as_ref()?;
        match exchange.state {
            Exchanging::WaitingForTwo(_) => Some((1, exchange.m2_until)),
            Exchanging::WaitingForFour(_) if self.receipt.is_some() => {
                Some((3, self.deciding()?.sent_at.saturating_add(60_000)))
            }
            _ => None,
        }
    }

    pub(super) fn poll_wake(&self) -> Option<u64> {
        let (_, until) = self.poll_limit()?;
        match self.exchange.as_ref()?.poll_wait {
            PollWait::AgainAt { at, .. } if at < until => Some(at),
            _ => None,
        }
    }

    pub(super) fn poll_online(&mut self) {
        if self.exchange.as_ref().is_some_and(|exchange| {
            matches!(
                exchange.poll_wait,
                PollWait::AgainAt {
                    service_delay: false,
                    ..
                }
            )
        }) {
            self.set_poll_wait(PollWait::Ready);
        }
        self.poll();
    }

    pub(super) fn poll_slot_freed(&mut self) {
        if self
            .exchange
            .as_ref()
            .is_some_and(|exchange| matches!(exchange.poll_wait, PollWait::Slot))
        {
            self.set_poll_wait(PollWait::Ready);
            self.poll();
        }
    }

    fn set_poll_wait(&mut self, wait: PollWait) {
        if let Some(exchange) = &mut self.exchange {
            exchange.poll_wait = wait;
        }
    }

    fn wait_to_poll(&mut self, retry_after_ms: Option<u64>) {
        // A service or transport can answer immediately. Pause even an empty poll so a string
        // of immediate replies cannot keep the phone busy while no new message can be read.
        self.set_poll_wait(PollWait::AgainAt {
            at: self
                .now
                .steady
                .saturating_add(retry_after_ms.unwrap_or(1_000).max(1)),
            service_delay: retry_after_ms.is_some(),
        });
    }

    pub(super) fn messages(&mut self, number: u64, after: u8, result: Result<Messages, CallError>) {
        let Some(exchange) = &self.exchange else {
            return;
        };
        if exchange.page != number
            || !matches!(
                (&exchange.state, after),
                (Exchanging::WaitingForTwo(_), 1) | (Exchanging::WaitingForFour(_), 3)
            )
        {
            return;
        }
        let messages = match result {
            Ok(messages) => messages,
            Err(CallError::NotSent(NotSent::AlreadyReading)) => {
                return self.set_poll_wait(PollWait::Slot);
            }
            Err(CallError::Unknown(_) | CallError::NotSent(NotSent::Unavailable)) => {
                return self.wait_to_poll(None);
            }
            Err(CallError::Refused(_, Some(wait))) => return self.wait_to_poll(Some(wait)),
            Err(error) if after == 1 => {
                let refusal = replies::refused(error, self.now)
                    .map_or(page::Exchanged::NoAnswer, page::Exchanged::Refused);
                return self.fail_exchange(number, refusal);
            }
            Err(_) => return self.receive(page::Receipt::Expired),
        };
        if messages.request != exchange.request || messages.state != crate::ExchangeState::Taken {
            return if after == 1 {
                self.fail_exchange(number, page::Exchanged::NoMatch)
            } else {
                self.receive(page::Receipt::Expired)
            };
        }
        if after == 1
            && (self.now.steady >= exchange.m2_until || self.now.wall >= messages.expires_at_ms)
        {
            return self.fail_exchange(number, page::Exchanged::NoAnswer);
        }
        if after == 3
            && !self
                .deciding()
                .is_some_and(|decision| decision.in_time(self.now))
        {
            return self.receive(page::Receipt::Expired);
        }
        let Some((_, body)) = messages.messages.into_iter().find(|(n, _)| *n == after + 1) else {
            return self.wait_to_poll(None);
        };
        if after == 1 {
            self.read_two(number, body, messages.network);
        } else {
            self.read_four(body);
        }
    }

    fn read_two(&mut self, number: u64, body: super::Bytes, network: Option<Network>) {
        let Some(exchange) = self.exchange.as_mut() else {
            return;
        };
        let Exchanging::WaitingForTwo(approver) =
            std::mem::replace(&mut exchange.state, Exchanging::Ended)
        else {
            return;
        };
        let (await_person, computer) = match approver.read(body.expose()) {
            Ok(answer) => answer,
            Err(error) => return self.fail_exchange(number, exchange_error(error)),
        };
        let member = if let Some(member) = &computer.member {
            if self
                .identity
                .as_ref()
                .is_some_and(|identity| identity.account.id == member.account)
            {
                page::Member::Here
            } else {
                page::Member::Elsewhere
            }
        } else {
            page::Member::New
        };
        let name = page::TheirName::from(computer.name.clone());
        exchange.computer = Some(computer);
        exchange.state = Exchanging::WaitingForPerson(await_person);
        if let Some(run) = exchange.run.take() {
            self.finished_run(run, RunOutcome::Good);
        }
        self.paired();
        self.page_event(page::Event::Exchanged(
            number,
            page::Exchanged::Met {
                name,
                member,
                network,
            },
        ));
    }

    fn read_four(&mut self, body: super::Bytes) {
        let Some(exchange) = self.exchange.as_mut() else {
            return;
        };
        let Exchanging::WaitingForFour(await_receipt) =
            std::mem::replace(&mut exchange.state, Exchanging::Ended)
        else {
            return;
        };
        let result = match await_receipt.read(body.expose()) {
            Ok(Receipt::Stored(stored)) => {
                let prepared = self.prepared_statement.take();
                let Some(decision) = self.deciding() else {
                    return;
                };
                let statement = match (prepared, decision.statement.as_ref()) {
                    (Some(prepared), Some(signed)) => {
                        match signing::delivery(prepared, &stored, signed) {
                            Some(delivery) => Some(delivery),
                            None => return self.receive(page::Receipt::Expired),
                        }
                    }
                    (None, None) => None,
                    _ => return self.receive(page::Receipt::Expired),
                };
                self.ready = Some(crate::record::Ready { statement });
                page::Receipt::Stored
            }
            Ok(Receipt::NotStored(NotStoredReason::AccountNotAccepted)) => {
                page::Receipt::AccountNotAccepted
            }
            Ok(Receipt::NotStored(NotStoredReason::Storage)) => page::Receipt::Storage,
            Ok(Receipt::NotStored(NotStoredReason::Expired)) | Err(_) => page::Receipt::Expired,
        };
        self.receive(result);
    }

    pub(super) fn await_receipt(&mut self, number: u64, request: &str) {
        self.receipt = Some(number);
        if self.exchange.as_ref().is_some_and(|x| {
            x.request == request && matches!(x.state, Exchanging::WaitingForFour(_))
        }) && self
            .deciding()
            .is_some_and(|decision| decision.in_time(self.now))
        {
            self.poll();
        } else {
            self.receive(page::Receipt::Expired);
        }
    }

    pub(super) fn receive(&mut self, receipt: page::Receipt) {
        if let Some(number) = self.receipt.take() {
            self.page_event(page::Event::Receipt(number, receipt));
        }
    }

    pub(super) fn network(&mut self, request: &str, network: Network) {
        if let Some(number) = self
            .exchange
            .as_ref()
            .filter(|x| x.request == request)
            .map(|x| x.page)
        {
            if matches!(network, Network::Other(_))
                && self.checking.as_ref().is_some_and(|c| !c.facts.far)
            {
                self.abandon_check();
            }
            self.page_event(page::Event::Network(number, network));
        }
    }

    pub(super) fn end_exchange(&mut self) {
        if let Some(mut exchange) = self.exchange.take()
            && !matches!(exchange.state, Exchanging::Starting(_))
            && let Some(run) = exchange.run.take()
        {
            self.finished_run(run, RunOutcome::WithoutResult);
        }
        self.abandon_check();
        self.pending.retain(|_, wait| {
            !matches!(
                wait,
                Wait::Prepare { .. } | Wait::Poll { .. } | Wait::First { .. }
            )
        });
        self.signed = None;
        self.prepared_statement = None;
        self.receipt = None;
        self.ready = None;
    }

    fn fail_exchange(&mut self, number: u64, result: page::Exchanged) {
        if let Some(exchange) = self.exchange.as_mut() {
            exchange.state = Exchanging::Ended;
            if let Some(run) = exchange.run.take() {
                self.finished_run(run, RunOutcome::WithoutResult);
            }
        }
        self.page_event(page::Event::Exchanged(number, result));
    }

    fn finished_run(&mut self, digest: [u8; 32], outcome: RunOutcome) {
        self.order(Work::FinishRun { digest, outcome }, None);
    }
}

fn exchange_error(error: Error) -> page::Exchanged {
    match error {
        Error::Version => page::Exchanged::TooOld(page::TooOld::Here),
        Error::WrongCode => page::Exchanged::NoMatch,
        Error::Malformed | Error::NotAllowed | Error::Signature => {
            page::Exchanged::Refused(page::Refusal::Mistake)
        }
    }
}
