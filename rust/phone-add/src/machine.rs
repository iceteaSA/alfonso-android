use std::collections::{BTreeMap, VecDeque};

use add_computer_page as page;
use cortexkit_add_computer::{Approver, AwaitPerson, AwaitReceipt, Entered, PreparedStatement};

use crate::record::{self, Row, UnsignedDelivery};
use crate::{
    Answer, Binding, Bytes, Challenge, Event, Facts, Identity, Now, On, Order, Page, Phase, Record,
    Work,
};

mod consent;
mod exchange;
mod keeping;
mod publishing;
pub(crate) mod replies;

use replies::Wait;

/// Drives the shared page. The only paths to publication run through a committed positive receipt.
pub struct Adder {
    page: page::Adding,
    now: Now,
    identity: Option<Identity>,
    bindings: Vec<Binding>,
    shown: Option<Vec<Binding>>,
    phone_connected: bool,
    cancel_needs_challenge: bool,
    exchange: Option<Exchange>,
    challenge: Option<(Facts, Challenge)>,
    checking: Option<consent::Consent>,
    signed: Option<consent::Signed>,
    prepared_statement: Option<PreparedStatement>,
    proof: Option<crate::MadeProof>,
    proof_asked: bool,
    press_at: Option<u64>,
    receipt: Option<u64>,
    ready: Option<record::Ready>,
    revision: Option<i64>,
    row: Option<(Phase, Row)>,
    selected: Option<crate::AddView>,
    recovery: Option<Record>,
    reloaded: Option<Record>,
    had_conflict: bool,
    stopped: bool,
    writing: bool,
    declining: Option<String>,
    latest_take: Option<u64>,
    pairing_wait: bool,
    removal: Option<(String, Option<String>)>,
    delivery: publishing::Deliveries,
    number: u64,
    pending: BTreeMap<u64, Wait>,
    todo: VecDeque<page::Do>,
    orders: Vec<Order>,
}

struct Exchange {
    request: String,
    m0: Bytes,
    ends: u64,
    m2_until: u64,
    page: u64,
    run: Option<[u8; 32]>,
    state: Exchanging,
    poll_wait: exchange::PollWait,
    computer: Option<cortexkit_add_computer::AboutNewComputer>,
}

enum Exchanging {
    Taken,
    Starting(Entered),
    WaitingForTwo(Approver),
    WaitingForPerson(AwaitPerson),
    WaitingForFour(AwaitReceipt),
    Ended,
}

impl Adder {
    /// Opens the page. Supply `Identity` and the phone's `Paired` snapshot before using it.
    pub fn new(on: On) -> Self {
        Self {
            page: page::Adding::new(on),
            now: Now::default(),
            identity: None,
            bindings: Vec::new(),
            shown: None,
            phone_connected: false,
            cancel_needs_challenge: false,
            exchange: None,
            challenge: None,
            checking: None,
            signed: None,
            prepared_statement: None,
            proof: None,
            proof_asked: false,
            press_at: None,
            receipt: None,
            ready: None,
            revision: None,
            row: None,
            selected: None,
            recovery: None,
            reloaded: None,
            had_conflict: false,
            stopped: false,
            writing: false,
            declining: None,
            latest_take: None,
            pairing_wait: false,
            removal: None,
            delivery: publishing::Deliveries::default(),
            number: 0,
            pending: BTreeMap::new(),
            todo: VecDeque::new(),
            orders: Vec::new(),
        }
    }

    /// Opens the page for a row from the signed-in account. No orders leave before `Identity`.
    pub fn kept(on: On, record: Record) -> Self {
        let kept = record::Row::open(&record)
            .map_or_else(|| page::Kept::from_text(""), |(_, _, kept)| kept);
        Self {
            page: page::Adding::kept(on, kept),
            recovery: Some(record),
            ..Self::new(on)
        }
    }

    /// What stands on the page, without adding any new words to the shared page's rules.
    pub fn page(&self) -> Page {
        self.page.page()
    }

    /// The new computer's key, while it can be identified from the kept addition.
    pub fn computer_key(&self) -> Option<&str> {
        Some(
            &self
                .row
                .as_ref()?
                .1
                .decision
                .as_ref()?
                .pairing
                .computer
                .device_key,
        )
    }

    /// The next steady time that calls for a `Woke` event.
    pub fn wakes_at(&self) -> Option<u64> {
        if self.stopped || self.recovery.is_some() && self.identity.is_none() {
            return None;
        }
        let receipt = self
            .receipt
            .and_then(|_| self.deciding())
            .map(|r| r.sent_at.saturating_add(60_001));
        [
            self.page.wakes_at(),
            receipt,
            self.delivery.wakes_at(),
            self.poll_wake(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// Whether there is no more work or time to keep this machine for.
    pub fn is_over(&self) -> bool {
        if self.stopped {
            return !self
                .pending
                .values()
                .any(|wait| matches!(wait, Wait::ReadRecord));
        }
        self.recovery.is_none()
            && !self.writing
            && !self.pairing_wait
            && self.page.is_over()
            && self.wakes_at().is_none()
            && self.todo.is_empty()
    }

    /// After a competing or uncertain write, takes the row re-read by the stopped machine.
    /// A caller may open a fresh machine for it, but must not replay orders from this one.
    pub fn take_reloaded_record(&mut self) -> Option<Record> {
        self.reloaded.take()
    }

    /// Whether a poll or check still belongs to the current step. The adapter can
    /// cancel work whose outcome the page can no longer use.
    pub fn waits_for(&self, number: u64) -> bool {
        self.pending.contains_key(&number)
    }

    /// Handles one event using only the supplied time. Perform the returned orders in order.
    pub fn handle(&mut self, now: Now, event: Event) -> Vec<Order> {
        if matches!(event, Event::AccountGone) {
            self.stop();
            self.reloaded = None;
            return Vec::new();
        }
        if self.stopped {
            if let Event::Answer {
                number,
                answer: Answer::ReadRecord(record),
            } = event
                && matches!(self.pending.remove(&number), Some(Wait::ReadRecord))
            {
                self.reloaded = record;
            }
            return Vec::new();
        }
        if self.now.boot != now.boot && (self.identity.is_some() || self.exchange.is_some()) {
            self.stop();
            self.reread();
            return std::mem::take(&mut self.orders);
        }
        self.now = Now {
            steady: self.now.steady.max(now.steady),
            ..now
        };
        if let Event::Identity(identity) = event {
            if self.identity.as_ref().is_some_and(|old| *old != identity) {
                self.stop();
                return Vec::new();
            }
            self.identity = Some(identity);
            self.restore();
            self.drain();
            if !self.stopped && !self.writing {
                self.deliver_due();
                self.drain();
            }
            return std::mem::take(&mut self.orders);
        }
        if self.recovery.is_some() {
            return Vec::new();
        }

        // A receipt isn't eligible just because the OS received a reply while the phone slept.
        if let Some(receipt) = self.receipt
            && self
                .deciding()
                .is_some_and(|decision| !decision.in_time(self.now))
        {
            self.receipt = None;
            self.page_event(page::Event::Receipt(receipt, page::Receipt::Expired));
            self.drain();
        }

        match event {
            Event::Woke => {
                self.page_event(page::Event::Woke);
                self.drain();
                self.poll();
            }
            Event::Online => {
                self.page_event(page::Event::Online);
                self.poll_online();
            }
            Event::PollSlotFreed => self.poll_slot_freed(),
            Event::Scanned(secret) => self.page_event(page::Event::Scanned(secret)),
            Event::Typed(secret) => self.page_event(page::Event::Typed(secret)),
            Event::CameraForbidden => self.page_event(page::Event::CameraForbidden),
            Event::CameraAllowed => self.page_event(page::Event::CameraAllowed),
            Event::Pressed(key) => {
                let question = self.is_question();
                let count = self.todo.len();
                self.page_event(page::Event::Pressed(key));
                if question
                    && self.todo.iter().skip(count).any(|order| {
                        matches!(order, page::Do::Prepare { .. } | page::Do::Check { .. })
                    })
                {
                    self.press_at = Some(self.now.wall);
                }
            }
            Event::Closed => {
                self.page_event(page::Event::Closed);
                self.closes_checks();
            }
            Event::Paired(bindings) => {
                self.bindings = bindings;
                self.paired();
            }
            Event::Network { request, network } => self.network(&request, network),
            Event::Connected {
                request,
                recipient,
                local_pairing,
            } => self.connected(&request, recipient, local_pairing),
            Event::RemovedElsewhere { request, device_id } => {
                self.removal = Some((request.clone(), device_id));
                self.page_event(page::Event::RemovedElsewhere { request });
            }
            Event::Answer { number, answer } => self.answer(number, answer),
            Event::Identity(_) | Event::AccountGone => {}
        }
        self.drain();
        if !self.stopped && !self.writing {
            self.deliver_due();
            self.drain();
        }
        std::mem::take(&mut self.orders)
    }

    fn stop(&mut self) {
        self.stopped = true;
        self.identity = None;
        self.exchange = None;
        self.checking = None;
        self.challenge = None;
        self.signed = None;
        self.prepared_statement = None;
        self.proof = None;
        self.ready = None;
        self.row = None;
        self.selected = None;
        self.recovery = None;
        self.pending.clear();
        self.todo.clear();
        self.orders.clear();
    }

    fn order(&mut self, work: Work, wait: Option<Wait>) -> u64 {
        let Some(number) = self.number.checked_add(1) else {
            self.stop();
            return 0;
        };
        self.number = number;
        if let Some(wait) = wait {
            self.pending.insert(number, wait);
        }
        self.orders.push(Order { number, work });
        number
    }

    fn page_event(&mut self, event: page::Event) {
        self.todo.extend(self.page.handle(self.now.steady, event));
        if self.shown.is_none() && self.is_question() {
            self.shown = Some(self.bindings.clone());
        }
    }

    fn is_question(&self) -> bool {
        matches!(
            self.page.page().title,
            page::Title::Add | page::Title::Connect
        )
    }

    fn drain(&mut self) {
        while !self.writing && !self.pairing_wait && !self.stopped {
            let Some(work) = self.todo.pop_front() else {
                break;
            };
            self.do_page(work);
        }
        if self.page.is_over() && !self.writing && self.row.is_none() && self.exchange.is_some() {
            self.end_exchange();
            self.drop_proof();
        }
    }

    fn do_page(&mut self, work: page::Do) {
        use page::Do;
        let ui = match work {
            Do::LookUp { number, find } => return self.take(number, find),
            Do::Exchange { number, code } => return self.begin(number, code),
            Do::Prepare {
                number,
                request,
                from_other_network,
            } => return self.prepare(number, &request, from_other_network),
            Do::Check { number, decision } => return self.check(number, decision),
            Do::Store { number, kept } => return self.store(number, kept),
            Do::Send { number, decision } => return self.send(number, &decision.request),
            Do::AwaitReceipt { number, request } => return self.await_receipt(number, &request),
            Do::Approve { number, request } => return self.approve(number, &request),
            Do::HandOut { number, request } => return self.hand_out(number, &request),
            Do::TakeBack { number, request } => return self.take_back(number, &request),
            Do::ReadAdds { number, request } => return self.list(number, request),
            Do::Decline { number, request } => return self.decline(number, request),
            Do::TakeIn { request } => return self.take_in(&request),
            Do::TakeOut { request } => return self.take_out(&request),
            Do::Forget { request } => return self.forget(&request),
            Do::Close => {
                self.closes_checks();
                Work::Close
            }
            Do::OpenSettings => Work::OpenSettings,
            Do::OpenComputers => Work::OpenComputers,
            Do::OpenComputer { request } => self
                .added_device(&request)
                .map_or(Work::OpenComputers, |device_id| Work::OpenComputer {
                    device_id,
                }),
            Do::OpenRemoval { request } => {
                let Some(device_id) = self.added_device(&request) else {
                    return;
                };
                Work::OpenRemoval {
                    device_id,
                    by: None,
                }
            }
            Do::SignIn => Work::SignIn,
            Do::PairInstead(code) => Work::PairInstead(code),
        };
        self.order(ui, None);
    }

    fn added_device(&self, request: &str) -> Option<String> {
        if let Some(selected) = self
            .selected
            .as_ref()
            .filter(|selected| selected.request == request)
        {
            return Some(selected.device_id.clone());
        }
        let (_, row) = self
            .row
            .as_ref()
            .filter(|(_, row)| row.request == request)?;
        Some(row.decision.as_ref()?.pairing.computer.device_key.clone())
    }
}
