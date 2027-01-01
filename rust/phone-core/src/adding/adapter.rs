use std::{
    collections::VecDeque,
    fmt,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use phone_add::{self as add, Adder, ButtonKey, Event, Heard, Work as AddWork};
use phone_devices::Private;
use phone_devices::account_removal::CameFrom;
use phone_join::Secret;
use phone_views::ComputerKey;
use phone_views::Millis;

use super::noticing::Noticing;
use super::said::PendingAddRemoval;
use super::{
    AddingButton, AddingFacts, AddingMark, AddingPage, AddingPrompt, BeforeAdding, Country,
    OnAdding, StoreOrder, StoreReport,
};
use crate::clock::Time;
use crate::doing::Ids;
use crate::driver::Order;
use crate::joining::AskedFor;
use crate::kotlin::{AddingDestination, Answer, Ask, CommandId, End, Prompt, Refused};
use crate::storing::Job;
use crate::work::Work;

/// A batch of adding work belongs to this account and one instance of the adapter.
#[derive(Clone)]
pub struct AddingScope {
    /// The account authorized to carry out the work.
    pub account: String,
    /// A unique number for this instance within the core.
    pub life: u64,
    current: Arc<AtomicBool>,
}

impl AddingScope {
    pub(super) fn new(account: String, life: u64) -> Self {
        Self {
            account,
            life,
            current: Arc::new(AtomicBool::new(true)),
        }
    }

    /// Simulates an enabled core's inspection order in tests of the network driver.
    #[cfg(feature = "fakes")]
    pub fn for_test(account: String, life: u64) -> Self {
        Self::new(account, life)
    }

    /// False once this life was replaced or the account stopped authorizing it.
    pub fn is_current(&self) -> bool {
        self.current.load(Ordering::Acquire)
    }

    pub(super) fn end(&self) {
        self.current.store(false, Ordering::Release);
    }
}

impl PartialEq for AddingScope {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.current, &other.current)
    }
}

impl Eq for AddingScope {}

impl fmt::Debug for AddingScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AddingScope")
            .field("life", &self.life)
            .finish_non_exhaustive()
    }
}

/// The instance and its numbered order, both required on every reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddingTicket {
    /// The instance that issued it.
    pub life: u64,
    /// The order within that instance.
    pub number: u64,
}

/// Work for the driver, never for a different account or instance.
#[derive(Clone, Debug, PartialEq)]
pub enum AddingOrder {
    /// Read the verified identity and ask whether the service offers adding.
    Inspect(AddingScope),
    /// Say who this phone is in its account, and carry out what follows under this scope, whether or not the phone can add computers.
    Watch(AddingScope),
    /// Ask about the current pairings, including whether they take this phone's approval.
    Bindings(AddingScope),
    /// Move the verified offer to a fresh machine for the same account.
    Next(u64, AddingScope),
    /// Carry out this network or proof order.
    Do(AddingScope, AddingOnce<add::Order>),
    /// Stop the named poll or direct delivery.
    Stop(AddingTicket),
    /// End all network and prompt work owned by this scope.
    End(u64),
}

/// Answers from the driver, with no private fields in debug output.
#[derive(Clone, Debug, PartialEq)]
pub enum AddingReport {
    /// What the service and the local identity say, for the matching inspection.
    Inspected {
        /// The scope that asked.
        life: u64,
        /// Only an explicit offer authorizes starting an addition.
        offered: Option<bool>,
        /// The verified account, this phone and its registered approval key.
        identity: Option<Box<add::Identity>>,
    },
    /// What the signed account list establishes about computers that can vouch for a new one.
    Roster(Private<String>, AddingRoster),
    /// The current local pairings as seen by the driver.
    Bindings(u64, Vec<add::Binding>),
    /// A reply to a machine operation.
    Answer(AddingTicket, AddingOnce<add::Answer>),
    /// A long poll has freed the driver's slot.
    PollSlotFreed(u64),
    /// An authenticated session for a pin made by this addition has connected.
    Connected(u64, ComputerKey, add::Bytes, i64),
    /// Computers that joined the account through an addition here and have not yet connected to this phone.
    WaitingForContinue(u64, Vec<ComputerKey>),
    /// Who this phone is, for [`AddingOrder::Watch`].
    Watching(u64, Box<add::Own>),
    /// The account's list of additions is another one by now. With a number, the service has said so, and the storage has so many such marks.
    ListHasChanged(Option<u64>),
}

/// A driver message that can be shared by its envelope but used only once.
pub struct AddingOnce<T>(Arc<Mutex<Option<T>>>);

impl<T> AddingOnce<T> {
    /// Give an envelope its only copy of this work or reply.
    pub fn new(value: T) -> Self {
        Self(Arc::new(Mutex::new(Some(value))))
    }

    /// Take the work, or nothing if another copy of the envelope already took it.
    pub fn take(self) -> Option<T> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
    }
}

impl<T> Clone for AddingOnce<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> PartialEq for AddingOnce<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> fmt::Debug for AddingOnce<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddingOnce(..)")
    }
}

/// Both the Android and service offers are required, even when the code is valid.
const ADD_COMPUTERS: bool = false;
const OTHER_NUMBERS: u64 = 0x6164_645f_7063_7301;

/// What the account's signed list establishes about computers that can vouch for a new one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AddingRoster {
    /// No complete roster has been read yet.
    #[default]
    Unknown,
    /// There is no computer yet, so the first needs no voucher.
    NoComputer,
    /// The account has computers, but none can vouch for a new one.
    OnlyOlderComputers,
    /// At least one computer can vouch for a new one.
    HasVoucher,
}

/// Whether to ask the service for the offer and allow entry if it says yes.
pub fn can_add_computers_by_code(enabled: bool, roster: AddingRoster) -> bool {
    // Otherwise the computer could join the account without getting its shared list.
    enabled && matches!(roster, AddingRoster::NoComputer | AddingRoster::HasVoucher)
}

#[cfg(test)]
#[test]
fn adding_by_code_needs_the_switch_and_an_eligible_roster() {
    use AddingRoster::{HasVoucher, NoComputer, OnlyOlderComputers, Unknown};

    for (roster, eligible) in [
        (Unknown, false),
        (NoComputer, true),
        (OnlyOlderComputers, false),
        (HasVoucher, true),
    ] {
        assert_eq!(
            can_add_computers_by_code(true, roster),
            eligible,
            "{roster:?}"
        );
        assert!(!can_add_computers_by_code(false, roster), "{roster:?}");
    }
}

pub(crate) struct Adding {
    pub(super) enabled: bool,
    test_zone: bool,
    boot: u64,
    ids: Ids,
    scope: Option<AddingScope>,
    offered: bool,
    roster: AddingRoster,
    identity: Option<Box<add::Identity>>,
    read: bool,
    after_read: bool,
    active: Option<Active>,
    bindings: Vec<add::Binding>,
    paired_refresh: bool,
    reading_pairs: bool,
    press_continue: Vec<ComputerKey>,
    reopened_removal: bool,
    pub(super) noticing: Noticing,
}

struct Active {
    rules: Adder,
    on: add::On,
    visible: bool,
    todo: VecDeque<add::Order>,
    barrier: Option<u64>,
    poll: Option<u64>,
    prompt: Option<u64>,
    sign_when_drawn: Option<add::Order>,
    drawn: bool,
    removal_covered: bool,
    opening_removal: bool,
    controls: Vec<(ButtonKey, u64)>,
    input: Option<Event>,
    countries: Vec<Country>,
}

impl Active {
    fn shows_consent(&self, number: u64, prompt: &add::ConsentPrompt) -> bool {
        if !self.visible || !self.rules.waits_for(number) {
            return false;
        }
        let page = self.rules.page();
        let title = if prompt.only_connects {
            add::Title::Connect
        } else {
            add::Title::Add
        };
        page.title == title && page.name.as_ref() == Some(&prompt.name)
    }

    fn waits_for_removal_check(&self, number: u64) -> bool {
        self.rules.waits_for(number) && self.rules.page().title == add::Title::Removing
    }

    fn hide(&mut self) {
        self.visible = false;
        self.drawn = false;
        self.removal_covered = false;
        self.opening_removal = false;
        self.controls.clear();
        self.countries.clear();
    }
}

impl Adding {
    pub(crate) fn new(seed: u64, boot: i32, now: Time) -> Self {
        Self {
            enabled: ADD_COMPUTERS,
            test_zone: false,
            boot: u64::try_from(boot).unwrap_or_default(),
            ids: Ids::new(seed ^ OTHER_NUMBERS, now.now()),
            scope: None,
            offered: false,
            roster: AddingRoster::Unknown,
            identity: None,
            read: false,
            after_read: false,
            active: None,
            bindings: Vec::new(),
            paired_refresh: false,
            reading_pairs: false,
            press_continue: Vec::new(),
            reopened_removal: false,
            noticing: Noticing::new(),
        }
    }

    pub(super) fn next_id(&mut self) -> u64 {
        self.ids.next()
    }

    /// The sheet for an addition of this phone stands there.
    pub(super) fn has_a_sheet(&self) -> bool {
        self.active.as_ref().is_some_and(|active| active.visible)
    }

    fn offers_entry(&self) -> bool {
        can_add_computers_by_code(self.enabled, self.roster) && self.offered
    }

    pub(super) fn time(&self, now: Time) -> add::Now {
        add::Now {
            boot: self.boot,
            steady: u64::try_from(now.steady).unwrap_or_default(),
            wall: u64::try_from(now.real).unwrap_or_default(),
        }
    }

    fn is_current(&self, life: u64) -> bool {
        self.scope.as_ref().is_some_and(|scope| scope.life == life)
    }

    pub(crate) fn enable_for_test(&mut self) {
        self.enabled = true;
        self.test_zone = true;
    }
}

impl Drop for Adding {
    fn drop(&mut self) {
        if let Some(scope) = &self.scope {
            scope.end();
        }
    }
}

impl Work {
    pub(crate) fn look_at_adding(&mut self, now: Time) {
        self.look_at_notices(now);
        if !self.adding.enabled || self.is_a_demo() || self.is_leaving() {
            return self.show_adding(now);
        }
        let account =
            if self.membership.signed_in && self.entrance.has_joined() && self.has_driver() {
                self.approval_account().map(str::to_owned)
            } else {
                None
            };
        if self.adding.scope.as_ref().map(|scope| &scope.account) != account.as_ref() {
            self.adding_account_gone(now);
            if let Some(account) = account {
                self.adding_scope(account);
            }
        }
        if let Some(scope) = &self.adding.scope
            && self.adding.active.is_some()
            && !self.adding.reading_pairs
            && std::mem::take(&mut self.adding.paired_refresh)
        {
            self.adding.reading_pairs = true;
            self.order(Order::Adding(AddingOrder::Bindings(scope.clone())));
        }
        self.show_adding(now);
    }

    fn adding_scope(&mut self, account: String) {
        let scope = AddingScope::new(account, self.adding.ids.next());
        self.adding.scope = Some(scope.clone());
        self.order(Order::Adding(AddingOrder::Inspect(scope)));
    }

    pub(crate) fn adding_account_gone(&mut self, now: Time) {
        let time = self.adding.time(now);
        if let Some(mut active) = self.adding.active.take() {
            active.rules.handle(time, Event::AccountGone);
        }
        if let Some(scope) = self.adding.scope.take() {
            scope.end();
            self.shared.adding_place(scope.life, None);
            self.take_back_all(|asked| matches!(asked, crate::joining::AskedFor::Adding(ticket) if ticket.life == scope.life));
            self.order(Order::Adding(AddingOrder::End(scope.life)));
        }
        self.adding.identity = None;
        self.adding.offered = false;
        self.adding.roster = AddingRoster::Unknown;
        self.adding.read = false;
        self.adding.after_read = false;
        self.adding.bindings.clear();
        self.adding.paired_refresh = false;
        self.adding.reading_pairs = false;
        self.adding.press_continue.clear();
        self.page.change().adding = AddingFacts::default();
    }

    pub(crate) fn adding_pairs_changed(&mut self) {
        self.adding.paired_refresh |= self.adding.active.is_some();
    }

    /// The phone was locked, and whoever unlocks it may be somebody else.
    pub(crate) fn adding_was_locked(&mut self, now: Time) {
        self.notices_go_back(true, now);
        self.adding_cancels_prompt(now);
    }

    fn adding_cancels_prompt(&mut self, now: Time) {
        let Some((scope, active)) = self.adding.scope.as_ref().zip(self.adding.active.as_mut())
        else {
            return;
        };
        let Some(number) = active.prompt.take() else {
            return;
        };
        let ticket = AddingTicket {
            life: scope.life,
            number,
        };
        self.take_back_all(|asked| *asked == AskedFor::Adding(ticket));
        self.adding_answer(ticket, add::Answer::Checked(add::Checked::Interrupted), now);
    }

    pub(crate) fn adding_front(&mut self, now: Time) {
        self.adding.reopened_removal = false;
        self.notices_online(now);
        self.adding_online(now);
    }

    pub(crate) fn adding_back(&mut self, now: Time) {
        self.notices_go_back(false, now);
        if let Some(active) = &mut self.adding.active {
            active.drawn = false;
        }
        self.adding_dismisses_undrawn_check(now);
    }

    fn adding_dismisses_undrawn_check(&mut self, now: Time) {
        if let Some((scope, active)) = self.adding.scope.as_ref().zip(self.adding.active.as_mut())
            && let Some(order) = active.sign_when_drawn.take()
        {
            let ticket = AddingTicket {
                life: scope.life,
                number: order.number,
            };
            self.adding_answer(ticket, add::Answer::Checked(add::Checked::Interrupted), now);
        }
    }

    pub(crate) fn adding_online(&mut self, now: Time) {
        if let Some(scope) = self.adding.scope.clone() {
            self.order(Order::Adding(AddingOrder::Inspect(scope)));
        }
        self.tell_adding(Event::Online, now);
    }

    pub(crate) fn adding_wake_at(&self) -> Option<Millis> {
        self.sheet_wake_at()
            .into_iter()
            .chain(self.notices_wake_at())
            .min()
    }

    fn sheet_wake_at(&self) -> Option<Millis> {
        let active = self.adding.active.as_ref()?;
        active
            .rules
            .wakes_at()
            .and_then(|at| Millis::try_from(at).ok())
    }

    pub(crate) fn adding_tick(&mut self, now: Time) {
        if self.sheet_wake_at().is_some_and(|at| at <= now.steady) {
            self.tell_adding(Event::Woke, now);
        }
        if self.notices_wake_at().is_some_and(|at| at <= now.steady) {
            self.notices_hear(Heard::Woke, now);
        }
    }

    pub(crate) fn hears_of_adding(&mut self, report: AddingReport, now: Time) {
        match report {
            AddingReport::Roster(Private(account), roster)
                if self
                    .adding
                    .scope
                    .as_ref()
                    .is_some_and(|scope| scope.account == account) =>
            {
                self.adding.roster = roster;
                if !can_add_computers_by_code(self.adding.enabled, roster) {
                    // A later eligible roster needs a fresh offer. A sheet already open keeps going.
                    self.adding.offered = false;
                }
            }
            AddingReport::Inspected {
                life,
                offered,
                identity,
            } if self.adding.is_current(life) => {
                let Some(scope) = self.adding.scope.clone() else {
                    return;
                };
                let identity = identity.filter(|its| its.account.id == scope.account);
                if self.adding.active.is_some()
                    && identity.is_some()
                    && self.adding.identity != identity
                {
                    self.adding_account_gone(now);
                    return;
                }
                if identity.is_some() || self.adding.active.is_none() {
                    self.adding.identity = identity;
                }
                if let Some(offered) = offered {
                    self.adding.offered = offered
                        && can_add_computers_by_code(self.adding.enabled, self.adding.roster);
                }
                if !self.adding.read && self.adding.identity.is_some() {
                    self.adding.read = true;
                    let ticket = AddingTicket { life, number: 0 };
                    self.job(Job::Adding(scope, ticket, StoreOrder::Recover));
                }
            }
            AddingReport::Bindings(life, bindings) if self.adding.is_current(life) => {
                self.adding.reading_pairs = false;
                if self.adding.bindings != bindings {
                    self.adding.bindings.clone_from(&bindings);
                    self.tell_adding(Event::Paired(bindings), now);
                }
                if !self.adding.paired_refresh
                    && let Some(input) = self
                        .adding
                        .active
                        .as_mut()
                        .and_then(|active| active.input.take())
                {
                    self.tell_adding(input, now);
                }
            }
            AddingReport::Answer(ticket, answer) => {
                let answer = answer.take();
                let answer = answer.and_then(|its| self.answers_notices(ticket, its, now));
                if let Some(answer) = answer {
                    self.adding_answer(ticket, answer, now);
                }
            }
            AddingReport::PollSlotFreed(life) if self.adding.is_current(life) => {
                self.tell_adding(Event::PollSlotFreed, now)
            }
            AddingReport::Connected(life, computer, request, local_pairing)
                if self.adding.is_current(life) =>
            {
                self.adding.press_continue.retain(|key| *key != computer);
                if let Ok(request) = std::str::from_utf8(request.expose()) {
                    self.tell_adding(
                        Event::Connected {
                            request: request.to_owned(),
                            recipient: None,
                            local_pairing,
                        },
                        now,
                    );
                }
            }
            AddingReport::WaitingForContinue(life, computers) if self.adding.is_current(life) => {
                self.adding.press_continue = computers;
            }
            AddingReport::Watching(life, own) => self.watching_as(life, *own, now),
            AddingReport::ListHasChanged(marks) => {
                let heard = marks.map_or(Heard::AlertCame, Heard::Marked);
                self.notices_hear(heard, now);
            }
            _ => {}
        }
    }

    pub(crate) fn adding_stored(&mut self, ticket: AddingTicket, report: StoreReport, now: Time) {
        let Some(report) = self.notices_stored(ticket, report, now) else {
            return;
        };
        if !self.adding.is_current(ticket.life) {
            return;
        }
        match report {
            StoreReport::Record(record, retired) if ticket.number == 0 => {
                if retired {
                    self.job(Job::KeysToDelete);
                }
                self.adding.after_read = record.is_ok();
                self.adding.read = record.is_ok();
                if let Ok(Some(record)) = record {
                    self.starts_adding(self.adding_on(true), Some(record), false, now);
                }
            }
            StoreReport::Record(Ok(record), _) => {
                self.adding_answer(ticket, add::Answer::ReadRecord(record), now)
            }
            StoreReport::Record(Err(_), _) => {
                // A failed read cannot establish that the earlier row was deleted.
                // Keep the entry closed until a later authenticated refresh can read it.
                self.adding_account_gone(now);
            }
            StoreReport::Answer(answer) => self.adding_answer(ticket, *answer, now),
            StoreReport::Finished => self.after_adding_write(ticket, now),
            StoreReport::Noticed(_) => {}
        }
    }

    pub(super) fn adding_on(&self, camera: bool) -> add::On {
        add::On {
            camera,
            device: add::Device::Phone,
            system: add::System::Android,
            check: crate::doing::check_by(self.phone_speech),
        }
    }

    fn starts_adding(
        &mut self,
        on: add::On,
        record: Option<add::Record>,
        visible: bool,
        now: Time,
    ) {
        let Some(identity) = self.adding.identity.as_deref().cloned() else {
            return;
        };
        self.adding.active = Some(Active {
            rules: match record {
                Some(record) => Adder::kept(on, record),
                None => Adder::new(on),
            },
            on,
            visible,
            todo: VecDeque::new(),
            barrier: None,
            poll: None,
            prompt: None,
            sign_when_drawn: None,
            drawn: false,
            removal_covered: false,
            opening_removal: false,
            controls: Vec::new(),
            input: None,
            countries: Vec::new(),
        });
        self.tell_adding(Event::Paired(self.adding.bindings.clone()), now);
        self.tell_adding(Event::Identity(identity), now);
        self.adding_pairs_changed();
    }

    fn can_start_adding(&self) -> bool {
        self.adding.offers_entry()
            && self.adding.after_read
            && self.adding.identity.is_some()
            && !self.phone_sheet_is_open()
            && !self.is_leaving()
            && !self.removing.has_a_sheet()
            && !self.is_checking()
            && !self.adding.noticing.has_a_card()
            && self.counts_as_front()
    }

    fn open_adding(
        &mut self,
        camera: bool,
        countries: Vec<Country>,
        now: Time,
    ) -> Result<(), Refused> {
        if self.adding.offers_entry() && self.adding.identity.is_none() && self.can_ask_for_adding()
        {
            self.on_account(crate::OnAccount::SetUp, now);
            return Ok(());
        }
        if !self.can_start_adding() {
            return Err(Refused::NotNow);
        }
        if let Some(active) = &mut self.adding.active {
            active.visible = true;
            self.adding.paired_refresh = true;
        } else if let Some(scope) = self.adding.scope.clone() {
            // A new instance can start at order 1 again, but cannot take the old instance's answers.
            self.shared.adding_place(scope.life, None);
            scope.end();
            let next = AddingScope::new(scope.account, self.adding.ids.next());
            self.adding.scope = Some(next.clone());
            self.order(Order::Adding(AddingOrder::Next(scope.life, next)));
            self.starts_adding(self.adding_on(camera), None, true, now);
        }
        if let Some(active) = &mut self.adding.active {
            active.countries = countries
                .into_iter()
                .take(300)
                .filter(|country| {
                    country.code.len() == 2
                        && country.code.bytes().all(|byte| byte.is_ascii_uppercase())
                        && !country.name.is_empty()
                        && country.name.len() <= 256
                        && !country.name.eq_ignore_ascii_case(&country.code)
                })
                .collect();
        }
        Ok(())
    }

    pub(crate) fn scan_for_adding(&mut self, text: &Secret, now: Time) -> bool {
        if !self.adding.enabled || !add::is_add_scan(text.expose()) {
            return false;
        }
        if self.open_adding(true, Vec::new(), now).is_ok() {
            self.adding_input(Event::Scanned(text.expose().into()), now);
        }
        true
    }

    pub(crate) fn on_adding(&mut self, id: CommandId, input: OnAdding, now: Time) {
        let result = self.does_for_adding(input, now);
        self.reply(id, result.map_or_else(End::Refused, |()| End::Done));
    }

    fn does_for_adding(&mut self, input: OnAdding, now: Time) -> Result<(), Refused> {
        if let OnAdding::Open { camera, countries } = input {
            return self.open_adding(camera, countries, now);
        }
        let life = match &input {
            OnAdding::Open { .. } => return Err(Refused::Changed),
            OnAdding::OpenPending { life }
            | OnAdding::Shown { life, .. }
            | OnAdding::Close { life }
            | OnAdding::Press { life, .. }
            | OnAdding::Scanned { life, .. }
            | OnAdding::Typed { life, .. }
            | OnAdding::Camera { life, .. } => *life,
        };
        if let Some(done) = self.does_for_a_card(life, &input, now) {
            return done;
        }
        if let OnAdding::OpenPending { .. } = input {
            if !self.adding.is_current(life) || !self.can_ask_for_adding() || self.has_a_call() {
                return Err(Refused::NotNow);
            }
            let active = self
                .adding
                .active
                .as_mut()
                .filter(|active| {
                    !active.rules.is_over()
                        && matches!(
                            active.rules.page().title,
                            add::Title::Remove | add::Title::Removing
                        )
                })
                .ok_or(Refused::Changed)?;
            active.visible = true;
            return Ok(());
        }
        if let OnAdding::Shown { removal_drawn, .. } = input {
            let active = self
                .adding
                .active
                .as_mut()
                .filter(|active| {
                    active.visible
                        && active.rules.page().title == add::Title::Removing
                        && self
                            .adding
                            .scope
                            .as_ref()
                            .is_some_and(|scope| scope.life == life)
                })
                .ok_or(Refused::Changed)?;
            if !removal_drawn {
                active.drawn = false;
                active.removal_covered = true;
                if active.opening_removal {
                    active.hide();
                }
                self.adding_dismisses_undrawn_check(now);
                return Ok(());
            }
            active.drawn = true;
            active.removal_covered = false;
            if std::mem::take(&mut active.opening_removal) {
                self.adding.reopened_removal = true;
            }
            if let Some(order) = active.sign_when_drawn.take() {
                active.todo.push_front(order);
                self.adding_orders(now);
            }
            return Ok(());
        }
        let Some(active) = self
            .adding
            .active
            .as_ref()
            .filter(|its| its.visible && self.adding.is_current(life))
        else {
            return Err(Refused::Changed);
        };
        let event = match input {
            OnAdding::Open { .. } | OnAdding::OpenPending { .. } | OnAdding::Shown { .. } => {
                return Err(Refused::Changed);
            }
            OnAdding::Close { .. } => Event::Closed,
            OnAdding::Press { button, .. } => {
                let (key, _) = active
                    .controls
                    .iter()
                    .find(|(_, number)| *number == button)
                    .ok_or(Refused::Changed)?;
                Event::Pressed(*key)
            }
            OnAdding::Camera { allowed: true, .. } => Event::CameraAllowed,
            OnAdding::Camera { allowed: false, .. } => Event::CameraForbidden,
            OnAdding::Typed { text, .. } => Event::Typed(text.expose().into()),
            OnAdding::Scanned { text, .. } => Event::Scanned(text.expose().into()),
        };
        self.adding_input(event, now);
        Ok(())
    }

    fn adding_input(&mut self, event: Event, now: Time) {
        let closed = matches!(event, Event::Closed);
        if let Some(active) = &mut self.adding.active {
            match event {
                Event::Closed => {
                    active.input = None;
                    active.hide();
                    if let Some(scope) = &self.adding.scope {
                        self.shared.adding_place(scope.life, None);
                    }
                }
                Event::Typed(_) | Event::Scanned(_)
                    if self.adding.paired_refresh || self.adding.reading_pairs =>
                {
                    if active.input.is_none() {
                        active.input = Some(event);
                    }
                    return;
                }
                _ => {}
            }
        }
        self.tell_adding(event, now);
        if closed {
            self.adding_dismisses_undrawn_check(now);
            self.adding_cancels_prompt(now);
        }
    }

    pub(super) fn tell_adding(&mut self, event: Event, now: Time) {
        let time = self.adding.time(now);
        let Some((scope, active)) = self.adding.scope.as_ref().zip(self.adding.active.as_mut())
        else {
            return;
        };
        active.todo.extend(active.rules.handle(time, event));
        if active.rules.page().title != add::Title::Removing {
            active.drawn = false;
        }
        if active
            .sign_when_drawn
            .as_ref()
            .is_some_and(|order| !active.rules.waits_for(order.number))
        {
            active.sign_when_drawn = None;
        }
        if let Some(number) = active
            .prompt
            .filter(|number| !active.rules.waits_for(*number))
        {
            let ticket = AddingTicket {
                life: scope.life,
                number,
            };
            active.prompt = None;
            self.take_back_all(|asked| *asked == AskedFor::Adding(ticket));
        }
        if let Some(active) = &mut self.adding.active
            && let Some(number) = active
                .poll
                .filter(|number| !active.rules.waits_for(*number))
        {
            let life = self.adding.scope.as_ref().map_or(0, |scope| scope.life);
            active.poll = None;
            self.order(Order::Adding(AddingOrder::Stop(AddingTicket {
                life,
                number,
            })));
        }
        self.adding_orders(now);
    }

    fn adding_orders(&mut self, now: Time) {
        loop {
            let can_check = self.can_ask_for_adding();
            let can_check_removal = can_check && !self.has_a_call();
            let Some((scope, active)) = self.adding.scope.clone().zip(self.adding.active.as_mut())
            else {
                break;
            };
            if active.barrier.is_some() {
                break;
            }
            let Some(add::Order { number, work }) = active.todo.pop_front() else {
                break;
            };
            let ticket = AddingTicket {
                life: scope.life,
                number,
            };
            match work {
                AddWork::BeginRun { digest, wall_ms } => {
                    active.barrier = Some(number);
                    self.job(Job::Adding(
                        scope,
                        ticket,
                        StoreOrder::Begin { digest, wall_ms },
                    ));
                }
                AddWork::FinishRun { digest, outcome } => {
                    active.barrier = Some(number);
                    self.job(Job::Adding(
                        scope,
                        ticket,
                        StoreOrder::Finish { digest, outcome },
                    ));
                }
                AddWork::Write(write) => {
                    active.barrier = Some(number);
                    self.job(Job::Adding(scope, ticket, StoreOrder::Write(write)));
                }
                AddWork::ReadRecord => {
                    active.barrier = Some(number);
                    self.job(Job::Adding(scope, ticket, StoreOrder::Read));
                }
                work @ AddWork::Sign {
                    prompt: add::SignFor::Cancel,
                    ..
                } if !can_check_removal || !active.drawn => {
                    if can_check_removal
                        && active.waits_for_removal_check(number)
                        && !active.removal_covered
                        && (active.visible || !self.adding.reopened_removal)
                    {
                        if !active.visible {
                            active.visible = true;
                            active.opening_removal = true;
                        }
                        active.sign_when_drawn = Some(add::Order { number, work });
                    } else {
                        self.adding_answer(
                            ticket,
                            add::Answer::Checked(add::Checked::Interrupted),
                            now,
                        );
                    }
                }
                AddWork::Sign {
                    key_id,
                    text,
                    prompt,
                } => {
                    let same_question = match &prompt {
                        add::SignFor::Consent(prompt) => active.shows_consent(number, prompt),
                        add::SignFor::Cancel => {
                            can_check_removal
                                && active.visible
                                && active.drawn
                                && active.waits_for_removal_check(number)
                        }
                    };
                    let request = match prompt {
                        add::SignFor::Consent(prompt) => {
                            Prompt::Adding(adding_prompt(self.app_language, active.on, prompt))
                        }
                        add::SignFor::Cancel => {
                            Prompt::Account(phone_devices::PromptFor::RemoveComputer)
                        }
                    };
                    let key = self.approval_key();
                    if let Some(key) = key.filter(|_| {
                        can_check
                            && same_question
                            && self
                                .adding
                                .identity
                                .as_ref()
                                .is_some_and(|identity| identity.key_id == key_id)
                    }) {
                        if let Some(active) = &mut self.adding.active {
                            active.prompt = Some(number);
                        }
                        self.ask_for(
                            AskedFor::Adding(ticket),
                            Ask::SignApproval {
                                key,
                                what: request,
                                words: None,
                                message: text.expose().to_vec(),
                            },
                        );
                    } else {
                        self.adding_answer(
                            ticket,
                            add::Answer::Checked(add::Checked::Interrupted),
                            now,
                        );
                    }
                }
                AddWork::CheckPerson(prompt) => {
                    let on = active.on;
                    if can_check && active.shows_consent(number, &prompt) {
                        if let Some(active) = &mut self.adding.active {
                            active.prompt = Some(number);
                        }
                        let words = adding_prompt(self.app_language, on, prompt);
                        self.ask_for(AskedFor::Adding(ticket), Ask::CheckAdding(words));
                    } else {
                        self.adding_answer(
                            ticket,
                            add::Answer::Checked(add::Checked::Interrupted),
                            now,
                        );
                    }
                }
                AddWork::ReadMessages { .. } => {
                    active.poll = Some(number);
                    self.order(Order::Adding(AddingOrder::Do(
                        scope,
                        AddingOnce::new(add::Order { number, work }),
                    )));
                }
                AddWork::StopDelivery { number } => {
                    self.order(Order::Adding(AddingOrder::Stop(AddingTicket {
                        life: ticket.life,
                        number,
                    })))
                }
                AddWork::Close => {
                    active.hide();
                    self.adding_dismisses_undrawn_check(now);
                    self.adding_cancels_prompt(now);
                }
                AddWork::OpenSettings => self
                    .shared
                    .adding_place(scope.life, Some(AddingDestination::AndroidSettings)),
                AddWork::OpenComputers => self
                    .shared
                    .adding_place(scope.life, Some(AddingDestination::Computers)),
                AddWork::OpenComputer { device_id } => {
                    let destination = self
                        .membership
                        .computers
                        .iter()
                        .find(|row| row.key.as_str() == device_id)
                        .filter(|row| {
                            matches!(self.pairing_with(&row.key), crate::joining::Pairing::Is(_))
                        })
                        .map_or(AddingDestination::Computers, |row| {
                            AddingDestination::Computer(row.key.clone())
                        });
                    self.shared.adding_place(scope.life, Some(destination));
                }
                AddWork::OpenRemoval { device_id, .. } => {
                    if self.opens_removal_for_addition(&device_id, CameFrom::ThePerson, now)
                        && let Some(active) = &mut self.adding.active
                    {
                        active.hide();
                    }
                }
                AddWork::SignIn => {
                    active.hide();
                }
                AddWork::PairInstead(code) => {
                    active.hide();
                    self.shared.adding_place(scope.life, None);
                    let code = phone_join::Secret::new(code.into_pairing().as_str());
                    self.tell_joining(phone_join::Event::Scanned(code), now);
                }
                work => self.order(Order::Adding(AddingOrder::Do(
                    scope,
                    AddingOnce::new(add::Order { number, work }),
                ))),
            }
        }
        if let Some(active) = &mut self.adding.active
            && active.barrier.is_none()
            && active.todo.is_empty()
        {
            if let Some(record) = active.rules.take_reloaded_record() {
                let (on, visible) = (active.on, active.visible);
                if let Some(old) = self.adding.scope.clone() {
                    self.shared.adding_place(old.life, None);
                    old.end();
                    let next = AddingScope::new(old.account, self.adding.ids.next());
                    self.adding.scope = Some(next.clone());
                    self.adding.reading_pairs = false;
                    self.order(Order::Adding(AddingOrder::Next(old.life, next)));
                }
                self.starts_adding(on, Some(record), visible, now);
            } else if active.rules.is_over() && !active.visible {
                self.adding.active = None;
            }
        }
    }

    fn after_adding_write(&mut self, ticket: AddingTicket, now: Time) {
        if let Some(active) = &mut self.adding.active
            && active.barrier == Some(ticket.number)
        {
            active.barrier = None;
            self.adding_orders(now);
        }
    }

    fn can_ask_for_adding(&self) -> bool {
        self.is_in_front()
            && !self.is_locked
            && !self.is_checking()
            && !self.is_leaving()
            && !self.phone_sheet_is_open()
            && !self.removing.has_a_sheet()
            && !self.adding.noticing.has_a_card()
    }

    fn adding_answer(&mut self, ticket: AddingTicket, mut answer: add::Answer, now: Time) {
        if !self.adding.is_current(ticket.life) {
            return;
        }
        let Some(active) = &mut self.adding.active else {
            return;
        };
        if active.barrier == Some(ticket.number) {
            active.barrier = None;
        }
        if active.prompt == Some(ticket.number) {
            active.prompt = None;
        }
        if active.poll == Some(ticket.number) {
            active.poll = None;
        }
        if let add::Answer::Messages(Ok(messages)) = &mut answer
            && let Some(add::Network::Other(place)) = &mut messages.network
        {
            place.country = place
                .country
                .as_ref()
                .and_then(|code| {
                    active
                        .countries
                        .iter()
                        .find(|country| country.code.eq_ignore_ascii_case(code.as_str()))
                })
                .map(|country| country.name.clone().into());
        }
        self.tell_adding(
            Event::Answer {
                number: ticket.number,
                answer,
            },
            now,
        );
    }

    pub(crate) fn adding_was_checked(&mut self, ticket: AddingTicket, answer: Answer, now: Time) {
        let checked = match answer {
            Answer::Signed(signature) => add::Checked::Passed(Some(add::Bytes::new(signature))),
            Answer::Checked(phone_approval::Checked::Verified) => add::Checked::Passed(None),
            Answer::Checked(phone_approval::Checked::NotPossible(
                phone_approval::NoCheck::NoScreenLock,
            )) => add::Checked::NoScreenLock,
            Answer::Cancelled | Answer::Checked(phone_approval::Checked::Cancelled) => {
                add::Checked::Cancelled
            }
            _ => add::Checked::Interrupted,
        };
        let answer = add::Answer::Checked(checked);
        if let Some(answer) = self.answers_notices(ticket, answer, now) {
            self.adding_answer(ticket, answer, now);
        }
    }

    fn show_adding(&mut self, now: Time) {
        let card = self.card_page(now);
        let wanted_removals = self.wanted_removals(now);
        let language = self.app_language;
        let adding = &mut self.adding;
        let shown = adding.scope.as_ref().map(|scope| scope.life).zip(
            adding
                .active
                .as_mut()
                .filter(|active| active.visible)
                .map(|active| (active.rules.page(), std::mem::take(&mut active.controls))),
        );
        let page = shown.map(|(life, (page, mut controls))| {
            let shown = page_of(adding, language, (life, &page), &mut controls, now);
            if let Some(active) = &mut adding.active {
                active.controls = controls;
            }
            shown
        });
        let page = page.or(card);
        let offered = adding.offers_entry() && (adding.after_read || adding.identity.is_none());
        let pending_removal =
            adding
                .scope
                .as_ref()
                .zip(adding.active.as_ref())
                .and_then(|(scope, active)| {
                    if active.visible || active.rules.is_over() {
                        return None;
                    }
                    let page = active.rules.page();
                    let needs_person = match page.title {
                        add::Title::Remove => true,
                        add::Title::Removing => false,
                        _ => return None,
                    };
                    let name = page.name.as_ref()?.as_str().to_owned();
                    let words = add::words::page(
                        self.app_language,
                        &page,
                        &add::words::Clock {
                            now: now.real,
                            zone: &chrono::Utc,
                        },
                    );
                    Some(PendingAddRemoval {
                        life: scope.life,
                        computer: active.rules.computer_key()?.to_owned().into(),
                        name,
                        words: if needs_person {
                            words.texts.into_iter().next()?
                        } else {
                            words.title
                        },
                        reopen_on_entry: needs_person && !adding.reopened_removal,
                    })
                });
        let press_continue: Vec<_> = adding
            .press_continue
            .iter()
            .filter(|key| {
                self.membership
                    .computers
                    .iter()
                    .any(|computer| computer.key == **key)
            })
            .cloned()
            .collect();
        let next = AddingFacts {
            offered,
            page,
            pending_removal,
            wanted_removals,
            press_continue_words: (!press_continue.is_empty())
                .then(|| add::words::press_continue_there(self.app_language)),
            press_continue,
            before: offered.then(|| {
                let words = add::words::before(self.app_language);
                let [computers, add_phone] = words.names;
                BeforeAdding {
                    text: words.text,
                    computers,
                    add_phone,
                    button: words.button,
                }
            }),
        };
        if self.page.facts().adding != next {
            self.page.change().adding = next;
        }
    }
}

/// The clock of the phone for the words, in this zone.
pub(super) fn clock<Zone>(now: Time, zone: &Zone) -> add::words::Clock<'_, Zone> {
    add::words::Clock {
        now: now.real,
        zone,
    }
}

/// The sheet for a page of the shared rules. Each button keeps its number as long as it's the same one.
pub(super) fn page_of(
    adding: &mut Adding,
    language: sentences::Language,
    (life, page): (u64, &add::Page),
    controls: &mut Vec<(ButtonKey, u64)>,
    now: Time,
) -> AddingPage {
    let mut keys = std::mem::take(controls);
    let mut button = |button: &add::Button| {
        let key = button.key;
        let number = keys
            .iter()
            .position(|(existing, _)| *existing == key)
            .map_or_else(|| adding.ids.next(), |i| keys.swap_remove(i).1);
        controls.push((key, number));
        AddingButton {
            number,
            press: button.press,
            look: button.look,
            works: button.works,
            checks: button.checks,
        }
    };
    let main = page.main.as_ref().map(&mut button);
    let second = page.second.as_ref().map(&mut button);
    let (words, later) = if adding.test_zone {
        adding_words(language, page, &clock(now, &chrono::Utc))
    } else {
        adding_words(language, page, &clock(now, &chrono::Local))
    };
    AddingPage {
        life,
        kind: page.title,
        ground: page.ground,
        field: page.field,
        words,
        later,
        marks: page
            .rows
            .iter()
            .map(|row| AddingMark {
                key: row.key.clone(),
                status: row.says,
            })
            .collect(),
        main,
        second,
        waits_to_be_drawn: page.title == add::Title::Removing,
    }
}

fn adding_words<Zone: chrono::TimeZone>(
    language: sentences::Language,
    page: &add::Page,
    clock: &add::words::Clock<'_, Zone>,
) -> (add::words::PageWords, Option<add::words::PageWords>) {
    let words = add::words::page(language, page, clock);
    let later = match page.title {
        add::Title::Add | add::Title::Connect
            if page.main.as_ref().is_some_and(|main| main.works) =>
        {
            let mut later = page.clone();
            later.title = if page.title == add::Title::Add {
                add::Title::Added
            } else {
                add::Title::CanConnect
            };
            // On a phone, the question has rows only if another computer is included.
            later.texts = vec![
                if page.ground == add::Ground::Warning || page.rows.is_empty() {
                    add::Text::PressContinueOnly
                } else {
                    add::Text::PressContinue
                },
            ];
            if let Some(main) = &mut later.main {
                main.press = match main.press {
                    add::Press::AddAnyway => add::Press::PressAgainToAdd,
                    add::Press::ConnectAnyway => add::Press::PressAgainToConnect,
                    press => press,
                };
            }
            Some(add::words::page(language, &later, clock))
        }
        _ => None,
    };
    (words, later)
}

fn adding_prompt(
    language: sentences::Language,
    on: add::On,
    prompt: add::ConsentPrompt,
) -> AddingPrompt {
    let page = add::Page {
        device: on.device,
        system: on.system,
        check: on.check,
        name: Some(prompt.name),
        ground: add::Ground::Usual,
        title: if prompt.only_connects {
            add::Title::Connect
        } else {
            add::Title::Add
        },
        strong: None,
        texts: if prompt.from_other_network {
            vec![add::Text::OtherNetwork]
        } else {
            vec![]
        },
        field: None,
        rows: vec![],
        below: vec![],
        note: None,
        main: None,
        second: None,
    };
    let mut words = add::words::page(
        language,
        &page,
        &add::words::Clock {
            now: 0,
            zone: &chrono::Utc,
        },
    );
    AddingPrompt {
        title: words.title,
        line: words.texts.pop(),
    }
}
