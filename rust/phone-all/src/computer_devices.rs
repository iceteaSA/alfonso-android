//! Connects the shared device rules to one open Computer page and to the core's session-bound effects.

use std::sync::Arc;

use ::computer_devices::{self as rules, Action, ActionKey, Effect, Machine, Method, Ticket};
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, Event, Facts, Feature, LONGEST_CHECK, Lane,
    Millis, Now, Number, Offer, Order, PageNumber, Random, Reach, Sentence, Session, SignEnd,
    SigningHere, Tap, TapEnd,
};
use phone_wire::services::CALLOSUM;

pub mod view;
use view::{DevicesConfirmation, DevicesOutcome, DevicesSection, DevicesStatus};

const PATIENCE: Millis = 20_000;
type Orders = Vec<Order<OpenComputerDevices, ComputerDevicesPage>>;
type Request = (Ticket, Number);

/// Open Devices alongside this computer's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenComputerDevices {
    /// Whose computer page is open.
    pub computer: ComputerKey,
}

/// A choice on the current Devices section. The handles are local to the feature, not service ids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnComputerDevices {
    /// Save a new account name with the visible Rename button's handle.
    Save {
        /// The Rename button as shown when editing started.
        handle: u64,
        /// The edited account name.
        name: String,
    },
    /// Ask about unpairing the device whose button was pressed.
    Unpair {
        /// The visible device's Unpair button.
        handle: u64,
    },
    /// Accept the displayed unpairing question.
    Confirm {
        /// The question being accepted, not the button that opened it.
        handle: u64,
    },
    /// Dismiss the displayed unpairing question.
    Cancel {
        /// The question being dismissed.
        handle: u64,
    },
    /// Ask the computer to pair the displayed computers.
    PairThem {
        /// The button for the missing link as shown.
        handle: u64,
    },
    /// Read the page again without sending a change.
    Refresh,
    /// The computer page moved to or from the front of the screen.
    Visible {
        /// Whether this computer's page is the one the person is looking at.
        visible: bool,
    },
    /// Ask this computer to accept approvals from this phone again.
    AskAgain,
}

/// The Devices section on the paired computer's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerDevicesPage {
    /// The local computer whose page is open.
    pub computer: ComputerKey,
    /// Whether a current reading is available.
    pub status: DevicesStatus,
    /// The translated section, absent for a computer without the read operation.
    pub section: Option<Arc<DevicesSection>>,
    /// The approval-key card, independent of whether the computer has a list of devices.
    pub approval_key: Option<Arc<ApprovalKeyCard>>,
    /// Whether a change is pending or the person is being asked to confirm or sign one.
    pub busy: bool,
    /// The exact unpairing question, if still current.
    pub confirmation: Option<DevicesConfirmation>,
    /// What came of the last action, if any.
    pub outcome: Option<DevicesOutcome>,
}

/// What the computer's page says about approvals from this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalKeyCard {
    /// Whether a tap can start a registration.
    pub can_press: bool,
    /// A registration or its confirmation read is under way.
    pub is_under_way: bool,
    /// The card's note, button and last outcome.
    pub words: approval_words::standing::AskAgainWords,
}

/// Hosts the shared computer devices state machine.
#[derive(Default)]
pub struct ComputerDevices {
    open: Option<Opened>,
    closed: Vec<Engine>,
    pending: Option<Pending>,
    sequence: Sequence,
}

#[derive(Default)]
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .checked_add(1)
            .expect("device request numbers exhausted");
        self.0
    }
}

#[derive(Clone, PartialEq, Eq)]
struct LocalPairing {
    computer: ComputerId,
    identity: rules::Identity,
}

struct Engine {
    // The engine can outlive or be reopened under a different page id. This id never changes.
    serial: u64,
    page_id: rules::PageId,
    pairing: LocalPairing,
    session: Option<rules::Session>,
    machine: Machine,
    outcome: Option<Recorded>,
}

struct Opened {
    number: PageNumber,
    computer: ComputerKey,
    engine: Option<Engine>,
    reading: Option<Request>,
    watch: Option<Request>,
    sign: Option<Request>,
    confirmation: Option<Confirmation>,
    actions: Vec<Visible>,
    in_front: bool,
    waiting: rules::Blocked,
    shown: Option<ComputerDevicesPage>,
}

struct Confirmation {
    handle: u64,
    ticket: Ticket,
    computer: rules::Peer,
    action: Action,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Rename,
    Unpair,
    Introduce,
}

impl Kind {
    fn of(action: &Action) -> Self {
        match action {
            Action::Rename => Self::Rename,
            Action::Unpair { .. } => Self::Unpair,
            Action::Introduce { .. } => Self::Introduce,
        }
    }
}

struct Visible {
    handle: u64,
    key: ActionKey,
    kind: Kind,
}

struct Recorded {
    computer: rules::Peer,
    action: Action,
    name: Option<String>,
    outcome: rules::Outcome,
}

struct Pending {
    serial: u64,
    number: Number,
    queued: rules::Call,
    attempted: bool,
    issued: bool,
    ended: Option<Recorded>,
}

fn clock(now: Now) -> rules::Clock {
    // Changing the origin of the signed steady counter preserves elapsed time and ordering.
    // A feature lives for one core, so no reading survives a change of epoch.
    rules::Clock {
        epoch: 1,
        steady_ms: now.steady.cast_unsigned() ^ (1 << 63),
    }
}

fn pairing(computer: &Computer, facts: &Facts) -> Option<LocalPairing> {
    Some(LocalPairing {
        computer: computer.id,
        identity: rules::Identity::new(fingerprint(computer)?, facts.own_device.as_deref()?)?,
    })
}

fn fingerprint(computer: &Computer) -> Option<&str> {
    computer.vault.as_deref()?.strip_prefix("fed-computer:")
}

fn connection(computer: &Computer, pairing: &LocalPairing) -> Option<rules::Session> {
    let session = computer.session?;
    let offered = |method: Method| computer.offers.of(CALLOSUM, method.as_str()) == Offer::Yes;
    let approval_key = match &computer.signing {
        SigningHere::Ready(signer) => Some(signer.key.clone()),
        _ => None,
    };
    Some(rules::Session {
        id: rules::SessionId(session.into()),
        authenticated: pairing.identity.clone(),
        production_phone: computer.session_proven,
        operations: rules::Operations {
            read: computer.reach == Reach::Answering && offered(Method::Read),
            watch: offered(Method::Watch),
            rename: offered(Method::Rename),
            unpair: offered(Method::Unpair),
            introduce: offered(Method::Introduce),
        },
        approval_key,
    })
}

fn session_of(ticket: Ticket) -> Session {
    Session::try_from(ticket.session().0).expect("session allocated by the core")
}

fn wire(call: &rules::Call) -> Call {
    Call {
        service: CALLOSUM,
        operation: call.method.as_str(),
        params: call.params.to_string(),
    }
}

impl Engine {
    fn allows(&self, ticket: Ticket, method: Method) -> bool {
        self.session.as_ref().is_some_and(|session| {
            session.id == ticket.session()
                && session.production_phone
                && session.operations.read
                && match method {
                    Method::Read => true,
                    Method::Watch => session.operations.watch,
                    Method::Rename => session.operations.rename,
                    Method::Unpair => session.operations.unpair,
                    Method::Introduce => session.operations.introduce,
                }
        })
    }

    fn in_same_session(&self, computer: &Computer, facts: &Facts) -> bool {
        self.session.as_ref().is_some_and(|session| {
            computer.session.map(u128::from) == Some(session.id.0)
                && pairing(computer, facts).as_ref() == Some(&self.pairing)
        })
    }
}

impl Opened {
    fn new(number: PageNumber, computer: ComputerKey) -> Self {
        Self {
            number,
            computer,
            engine: None,
            reading: None,
            watch: None,
            sign: None,
            confirmation: None,
            actions: Vec::new(),
            in_front: false,
            waiting: rules::Blocked::Offline,
            shown: None,
        }
    }

    fn cancel(&mut self, pending: Option<&Pending>) -> Vec<Effect> {
        let Some(engine) = &mut self.engine else {
            return Vec::new();
        };
        let ticket = self
            .confirmation
            .as_ref()
            .map(|question| question.ticket)
            .or_else(|| self.sign.map(|(ticket, _)| ticket))
            .or_else(|| {
                pending
                    .filter(|p| p.serial == engine.serial && !p.issued)
                    .map(|p| p.queued.ticket)
            });
        ticket.map_or_else(Vec::new, |ticket| engine.machine.cancel_action(&ticket))
    }
}

fn forget(request: &mut Option<Request>, out: &mut Orders) {
    if let Some((_, number)) = request.take() {
        out.push(Order::Forget(number));
    }
}

impl ComputerDevices {
    fn sync(&mut self, page: &mut Opened, facts: &Facts, now: Now, out: &mut Orders) {
        page.in_front = facts.in_front;
        let computer = facts.computer_with_key(&page.computer);
        let local = computer.and_then(|c| pairing(c, facts));
        if page
            .engine
            .as_ref()
            .is_some_and(|engine| Some(&engine.pairing) != local.as_ref())
        {
            self.retire(page, now, out);
            page.actions.clear();
        }
        let (Some(computer), Some(local)) = (computer, local) else {
            page.waiting = if computer.is_some_and(|c| c.session.is_some()) {
                rules::Blocked::Identity
            } else {
                rules::Blocked::Offline
            };
            return;
        };
        if self.closed.iter().any(|engine| {
            engine
                .session
                .as_ref()
                .is_some_and(|session| computer.session.map(u128::from) == Some(session.id.0))
                && engine.pairing != local
        }) {
            page.waiting = rules::Blocked::Identity;
            return;
        }

        // A live session can still be finding its services. Only a settled absence proves
        // that the Devices section is unsupported.
        page.waiting = if computer.reach != Reach::Answering {
            rules::Blocked::Offline
        } else {
            match computer.offers.of(CALLOSUM, Method::Read.as_str()) {
                Offer::No => rules::Blocked::MissingOperation,
                _ => rules::Blocked::NoReading,
            }
        };

        let mut effects = Vec::new();
        let engine = page.engine.get_or_insert_with(|| {
            let id = self.sequence.next();
            let page_id = rules::PageId(id.into());
            if let Some(index) = self
                .closed
                .iter()
                .position(|engine| engine.in_same_session(computer, facts))
            {
                let mut engine = self.closed.swap_remove(index);
                engine.page_id = page_id;
                effects = engine.machine.reopen(page_id);
                return engine;
            }
            Engine {
                serial: id,
                page_id,
                machine: Machine::new(page_id, local.identity.clone()),
                pairing: local,
                session: None,
                outcome: None,
            }
        });
        engine.session = connection(computer, &engine.pairing);
        effects.extend(engine.machine.set_session(engine.session.clone()));
        if page
            .reading
            .is_some_and(|(ticket, _)| !engine.allows(ticket, Method::Read))
        {
            forget(&mut page.reading, out);
        }
        self.effects(page, effects, now, out);
        if !page.in_front {
            let effects = page.cancel(self.pending.as_ref());
            self.effects(page, effects, now, out);
        }
    }

    fn retire(&mut self, page: &mut Opened, now: Now, out: &mut Orders) {
        if let Some(engine) = page.engine.as_mut() {
            let effects = engine.machine.close();
            self.effects(page, effects, now, out);
        }
        forget(&mut page.reading, out);
        forget(&mut page.watch, out);
        forget(&mut page.sign, out);
        page.confirmation = None;
        if let Some(mut engine) = page.engine.take() {
            // A prior success on a closed page isn't a result on its replacement.
            engine.outcome = engine
                .outcome
                .filter(|result| result.outcome == rules::Outcome::Unknown);
            self.closed.push(engine);
        }
    }

    fn effects(&mut self, page: &mut Opened, effects: Vec<Effect>, now: Now, out: &mut Orders) {
        for effect in effects {
            let Some(engine) = &mut page.engine else {
                return;
            };
            match effect {
                Effect::Read(call) if engine.allows(call.ticket, Method::Read) => {
                    forget(&mut page.reading, out);
                    let number = Number(self.sequence.next());
                    page.reading = Some((call.ticket, number));
                    out.push(Order::Ask {
                        number,
                        session: session_of(call.ticket),
                        call: wire(&call),
                        patience: PATIENCE,
                    });
                }
                Effect::Watch(call) if engine.allows(call.ticket, Method::Watch) => {
                    forget(&mut page.watch, out);
                    let number = Number(self.sequence.next());
                    page.watch = Some((call.ticket, number));
                    out.push(Order::Watch {
                        number,
                        session: session_of(call.ticket),
                        call: wire(&call),
                    });
                }
                Effect::StopWatch(ticket) => {
                    if page.watch.is_some_and(|(its, _)| its == ticket) {
                        forget(&mut page.watch, out);
                    }
                }
                Effect::Confirm {
                    ticket,
                    computer,
                    action,
                } => {
                    page.confirmation = Some(Confirmation {
                        handle: self.sequence.next(),
                        ticket,
                        computer,
                        action,
                    });
                }
                Effect::CancelConfirm(ticket) => {
                    if page
                        .confirmation
                        .as_ref()
                        .is_some_and(|question| question.ticket == ticket)
                    {
                        page.confirmation = None;
                    }
                }
                Effect::Sign {
                    ticket,
                    key,
                    statement,
                } => {
                    let key_is_current = engine
                        .session
                        .as_ref()
                        .is_some_and(|session| session.approval_key.as_ref() == Some(&key));
                    if page.in_front
                        && key_is_current
                        && engine.machine.may_sign(&ticket, clock(now))
                    {
                        let number = Number(self.sequence.next());
                        page.sign = Some((ticket, number));
                        out.push(Order::Sign {
                            number,
                            bytes: statement,
                            sentence: Sentence::ItsYou,
                        });
                    } else {
                        let effects =
                            engine
                                .machine
                                .signed(&ticket, rules::SignReply::Failed, clock(now));
                        self.effects(page, effects, now, out);
                    }
                }
                Effect::CancelSign(ticket) => {
                    if page.sign.is_some_and(|(its, _)| its == ticket) {
                        forget(&mut page.sign, out);
                    }
                }
                Effect::Mutation(queued) => {
                    if self.pending.is_some() || !engine.allows(queued.ticket, queued.method) {
                        let effects = engine.machine.mutation_not_sent(&queued.ticket);
                        self.effects(page, effects, now, out);
                        continue;
                    }
                    let number = Number(self.sequence.next());
                    out.push(Order::Tap(Tap {
                        number,
                        computer: engine.pairing.computer,
                        change: Change::Call {
                            expects: &[],
                            call: wire(&queued),
                            lane: Lane::Free,
                            check: (queued.method == Method::Introduce).then_some(LONGEST_CHECK),
                        },
                        until: None,
                    }));
                    self.pending = Some(Pending {
                        serial: engine.serial,
                        number,
                        queued,
                        attempted: false,
                        issued: false,
                        ended: None,
                    });
                }
                Effect::Outcome {
                    ticket,
                    computer,
                    action,
                    name,
                    outcome,
                } => {
                    let result = Recorded {
                        computer,
                        action,
                        name,
                        outcome,
                    };
                    if let Some(pending) = self
                        .pending
                        .as_mut()
                        .filter(|p| p.serial == engine.serial && p.queued.ticket == ticket)
                    {
                        // The core still owns this tap until it reports the terminal event.
                        pending.ended = Some(result);
                    } else {
                        engine.outcome = Some(result);
                    }
                }
                Effect::Read(_) | Effect::Watch(_) => {}
            }
        }
    }
}

impl ComputerDevices {
    fn input(&mut self, page: &mut Opened, input: OnComputerDevices, now: Now, out: &mut Orders) {
        match input {
            OnComputerDevices::Visible { visible } => {
                let front =
                    visible.then(|| (page.computer.clone(), approval_standing::Front::Computer));
                out.push(Order::ApprovalKeyFront(page.number, front));
                return;
            }
            OnComputerDevices::AskAgain => {
                out.push(Order::AskApprovalKeyAgain(
                    page.number,
                    page.computer.clone(),
                ));
                return;
            }
            _ => {}
        }
        let Some(engine) = &mut page.engine else {
            return;
        };
        if matches!(input, OnComputerDevices::Refresh) {
            let effects = engine.machine.refresh();
            self.effects(page, effects, now, out);
            return;
        }
        if !page.in_front || self.pending.is_some() {
            return;
        }
        let (handle, kind, name) = match input {
            OnComputerDevices::Save { handle, name } => (handle, Kind::Rename, Some(name)),
            OnComputerDevices::Unpair { handle } => (handle, Kind::Unpair, None),
            OnComputerDevices::PairThem { handle } => (handle, Kind::Introduce, None),
            OnComputerDevices::Confirm { handle } | OnComputerDevices::Cancel { handle } => {
                if page
                    .confirmation
                    .as_ref()
                    .is_some_and(|question| question.handle == handle)
                    && let Some(question) = page.confirmation.take()
                {
                    let yes = matches!(input, OnComputerDevices::Confirm { .. });
                    let effects = engine.machine.confirm(&question.ticket, yes, clock(now));
                    self.effects(page, effects, now, out);
                }
                return;
            }
            OnComputerDevices::Refresh
            | OnComputerDevices::Visible { .. }
            | OnComputerDevices::AskAgain => return,
        };
        if let Some(visible) = page
            .actions
            .iter()
            .find(|action| action.handle == handle && action.kind == kind)
        {
            let effects = engine.machine.press(&visible.key, name.as_deref());
            self.effects(page, effects, now, out);
        }
    }

    fn answer(
        &mut self,
        page: &mut Opened,
        event: Event<OpenComputerDevices, OnComputerDevices>,
        now: Now,
        out: &mut Orders,
    ) {
        let Some(engine) = &mut page.engine else {
            return;
        };
        let effects = match event {
            Event::Answered(number, result)
                if page.reading.is_some_and(|(_, its)| its == number) =>
            {
                let (ticket, _) = page.reading.take().expect("matching read");
                match result {
                    Ok(body) => engine.machine.page_reply(
                        &ticket,
                        std::str::from_utf8(&body).unwrap_or_default(),
                        clock(now),
                    ),
                    Err(_) => {
                        engine.machine.read_ended(&ticket);
                        return;
                    }
                }
            }
            Event::Frame(number, body) if page.watch.is_some_and(|(_, its)| its == number) => {
                let (ticket, _) = page.watch.expect("matching watch");
                forget(&mut page.reading, out);
                engine.machine.watch_notice(
                    &ticket,
                    std::str::from_utf8(&body).unwrap_or_default(),
                    clock(now),
                )
            }
            Event::WatchEnded(number, _) if page.watch.is_some_and(|(_, its)| its == number) => {
                let (ticket, _) = page.watch.take().expect("matching watch");
                engine.machine.watch_ended(&ticket)
            }
            Event::Signed(number, result) if page.sign.is_some_and(|(_, its)| its == number) => {
                let (ticket, _) = page.sign.take().expect("matching signature");
                let reply = match result {
                    SignEnd::Signature(bytes) => rules::SignReply::Signature(bytes),
                    SignEnd::Cancelled => rules::SignReply::Cancelled,
                    SignEnd::KeyGone | SignEnd::NotPossible(_) => rules::SignReply::Failed,
                };
                engine.machine.signed(&ticket, reply, clock(now))
            }
            _ => return,
        };
        self.effects(page, effects, now, out);
    }

    fn tapped(
        &mut self,
        page: Option<&mut Opened>,
        number: Number,
        end: &TapEnd,
        now: Now,
        out: &mut Orders,
    ) {
        if self
            .pending
            .as_ref()
            .is_none_or(|pending| pending.number != number)
        {
            return;
        }
        let pending = self.pending.take().expect("matching tap");
        if let Some(page) = page
            && let Some(engine) = page
                .engine
                .as_mut()
                .filter(|engine| engine.serial == pending.serial)
        {
            let effects = finish(engine, pending, end, true);
            self.effects(page, effects, now, out);
        } else if let Some(engine) = self
            .closed
            .iter_mut()
            .find(|engine| engine.serial == pending.serial)
        {
            finish(engine, pending, end, false);
        }
    }
}

fn recorded(effect: Effect, original: Ticket) -> Option<Recorded> {
    match effect {
        Effect::Outcome {
            ticket,
            computer,
            action,
            name,
            outcome,
        } if ticket == original => Some(Recorded {
            computer,
            action,
            name,
            outcome,
        }),
        _ => None,
    }
}

fn finish(engine: &mut Engine, pending: Pending, end: &TapEnd, open: bool) -> Vec<Effect> {
    let ticket = pending.queued.ticket;
    let same_page = open && engine.page_id == ticket.page();
    let effects = if pending.ended.is_some() {
        Vec::new()
    } else if !pending.issued {
        engine.machine.mutation_not_sent(&ticket)
    } else {
        let reply = match end {
            TapEnd::Done(body) => std::str::from_utf8(body)
                .map_or(rules::MutationReply::Unknown, rules::MutationReply::Reply),
            TapEnd::Refused { code, .. } => rules::MutationReply::ErrorCode(code),
            TapEnd::NotSent | TapEnd::NotStored { .. } => rules::MutationReply::NotSent,
            TapEnd::MayHaveRun => rules::MutationReply::Unknown,
        };
        engine.machine.mutation_reply(&ticket, reply)
    };
    let mut follow = Vec::new();
    for effect in effects {
        if matches!(effect, Effect::Outcome { .. }) {
            if let Some(result) = recorded(effect, ticket)
                .filter(|r| same_page || r.outcome == rules::Outcome::Unknown)
            {
                engine.outcome = Some(result);
            }
        } else if open {
            follow.push(effect);
        }
    }
    if same_page && let Some(result) = pending.ended {
        engine.outcome = Some(result);
    }
    follow
}

impl Feature for ComputerDevices {
    const NAME: &'static str = "computer-devices";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (CALLOSUM, "callosum.phone_rename"),
        (CALLOSUM, "callosum.phone_unpair"),
        (CALLOSUM, "callosum.phone_introduce"),
    ];
    const KEEPS: usize = 0;
    type Open = OpenComputerDevices;
    type Input = OnComputerDevices;
    type Page = ComputerDevicesPage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<Self::Open, Self::Input>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut out = Vec::new();
        let mut open = self.open.take();
        match &event {
            Event::Opened(number, what) => {
                if let Some(mut page) = open.take() {
                    self.retire(&mut page, now, &mut out);
                }
                open = Some(Opened::new(*number, what.computer.clone()));
            }
            Event::Closed(number) if open.as_ref().is_some_and(|page| page.number == *number) => {
                if let Some(mut page) = open.take() {
                    self.retire(&mut page, now, &mut out);
                }
            }
            _ => {}
        }
        if let Some(page) = &mut open {
            self.sync(page, facts, now, &mut out);
        }
        match event {
            Event::Tapped(number, end) => self.tapped(open.as_mut(), number, &end, now, &mut out),
            event => {
                if let Some(page) = &mut open {
                    match event {
                        Event::Input(number, input) if page.number == number => {
                            self.input(page, input, now, &mut out)
                        }
                        Event::Locked => {
                            let effects = page.cancel(self.pending.as_ref());
                            self.effects(page, effects, now, &mut out);
                        }
                        event => self.answer(page, event, now, &mut out),
                    }
                }
            }
        }
        if let Some(page) = &mut open {
            view::show(
                page,
                self.pending.is_some(),
                &mut self.sequence,
                facts,
                &mut out,
            );
        }
        self.open = open;
        self.closed.retain(|engine| {
            self.pending
                .as_ref()
                .is_some_and(|pending| pending.serial == engine.serial)
                || engine.session.as_ref().is_some_and(|session| {
                    facts
                        .computers
                        .iter()
                        .any(|c| c.session.map(u128::from) == Some(session.id.0))
                })
        });
        out
    }

    fn begin_dispatch(&mut self, number: Number, now: Now) -> phone_feature::Dispatch {
        let Some(pending) = self
            .pending
            .as_mut()
            .filter(|p| p.number == number && !p.attempted)
        else {
            return phone_feature::Dispatch::Refuse;
        };
        pending.attempted = true;
        let Some(engine) = self
            .open
            .as_mut()
            .filter(|page| page.in_front)
            .and_then(|page| page.engine.as_mut())
        else {
            return phone_feature::Dispatch::Refuse;
        };
        let ticket = pending.queued.ticket;
        if engine.serial != pending.serial
            || engine.page_id != ticket.page()
            || pending.ended.is_some()
            || !engine.allows(ticket, pending.queued.method)
        {
            return phone_feature::Dispatch::Refuse;
        }
        match engine.machine.dispatch(&ticket, clock(now)) {
            Ok(call) => {
                pending.issued = true;
                if call == pending.queued {
                    phone_feature::Dispatch::Only(session_of(ticket))
                } else {
                    phone_feature::Dispatch::Refuse
                }
            }
            Err(effects) => {
                pending.ended = effects
                    .into_iter()
                    .find_map(|effect| recorded(effect, ticket));
                phone_feature::Dispatch::Refuse
            }
        }
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}

#[cfg(test)]
mod tests;
