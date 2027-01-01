//! Removing a lost computer from the account, joined to the work loop.
//!
//! [`AccountRemoval`] decides. **Here nothing about a removal is decided:** its inputs are brought to it, and what it wants is carried
//! out. It's beside [`devices`](crate::devices), whose one place for Android's prompt it shares, and beside `joining/leaving`, whose
//! look at what would be lost it uses. Removing a computer only from this phone is that other part's matter, and the two never have a
//! sheet at the same time.
//!
//! # Who gets which wish of the rules
//!
//! | [`Effect`] | Goes to |
//! |---|---|
//! | `Driver` | the driver, as [`Order::Removing`]. `ClosePrompt` also closes Android's prompt |
//! | `MakeKey`, `CancelMakeKey` | the shared setup for this phone's approval key |
//! | `CheckLoss`, `CheckCleanup` | the storage, for what would be lost now |
//! | `Cleanup` | the storage: the pairing goes in one step, if it's still the one that the person has read about. **The computer hears nothing of it:** somebody else has it |
//! | `ChecklistScope`, `VaultCheck`, `VaultNames` | the vault that stays, in one session of one pairing, see `vault` |
//! | `RegisterVaultKeys` | the signers that already tell the vault this phone's keys |
//! | `ReadChecklist`, `SaveChecklist` | the storage, in this order |
//! | `CloseAndRefresh` | the driver, for the account's list. The sheet is closed already |
//! | `ServiceWithdrawn` | nobody. The sheet and all offers are gone |
//!
//! **The list of keys comes only from computers with Connected Devices 0.1.16 or later:** older ones refuse a phone `secret.copies_check` and
//! `secret.copies`. Without them a computer can be removed all the same, and the page says that nobody can tell which keys it had.
//!
//! # What the rules hear, and when
//!
//! - **`AccountChanged`** with a new number for each sign-in, once the storage has said who the phone is.
//! - **`Registry`** with a revision that only grows. The first list of a sign-in is also the occasion to ask the service whether it
//!   offers this at all. It's asked again when a page with the line is opened, and never by a clock.
//! - **`Foreground`** by what the person means, as in `devices`. From the prompt until the signature is handed over the app counts as
//!   being in front: Android's own page has hidden it.
//! - **`LocalFactsChanged`** when the words, messages or changes for the computer are others, or its pairing is. What makes the storage
//!   look is a write or a message, so nothing is read while nobody does anything.
//!
//! # A tap
//!
//! It names what was on the screen, and the rules look whether that's still there. Nothing waits here for later: a tap that comes
//! before everything is open, or that an earlier core has got already, does nothing.

mod said;
mod vault;

use std::collections::{BTreeMap, VecDeque};

use phone_devices::account_removal::{
    Account, AccountLifetime, AccountRemoval, ApprovalKey, CameFrom, ConfirmGate, Correlation,
    DecisionResult, DeviceRecordRead, DeviceRecordReadId, Dismissal, DisplayedActions,
    DriverRequest, Effect, ElapsedMillis, Event, GateRequest, Input, KeyStatus, LocalFacts,
    LocalPairing, LocalRead, LocalReadResult, LossRead, LossRevision, OpenSheet, Page,
    PairingGeneration, PrepareResult, Press, RegistrationRevision, RegistryReading, ReviewedTarget,
    Sheet, SheetId, Tap,
};
use phone_devices::checklist::{
    CloseSaved, EditSaved, OpenSaved, ReadReply, ReadState, SaveResult, SaveState, SaveTicket,
};
use phone_devices::{
    CallId, Key, PhoneRegistration, Private, PromptFor, RosterDevice, SignerError,
};
use phone_store::{Error, ExactPairing, LossMark};
use phone_views::ComputerKey;
use remove_computer::{Keyed, Offer, offer};
use sentences::Language;

use crate::clock::Time;
use crate::devices::{Standing, signed};
use crate::doing::{Doing, Ids};
use crate::driver::{LookNumber, Order, RemovingOrder, RemovingReport};
use crate::joining::{AskedFor, Leaves, Pairing, WouldBeLost};
use crate::kotlin::{Answer, Ask, CommandId, End, Prompt, Refused};
use crate::storing::{Job, Rest, Unpaired};
use crate::work::Work;

pub use said::{KeysReminder, KeysToChange, OnRemoval, RemovalFacts, RemovalOffer};
use vault::{Asked, Vault};

/// So that the numbers here aren't those of the other parts.
const OTHER_NUMBERS: u64 = 0x6C6F_7374_5F70_6373;

fn elapsed(now: Time) -> ElapsedMillis {
    ElapsedMillis(now.steady)
}

/// The rules with everything around them.
pub(crate) struct Removing {
    is_on: bool,
    rules: AccountRemoval,
    /// What the rules hear next. What follows from one event is carried out before the next one is told.
    events: VecDeque<Event>,
    is_telling: bool,
    /// The numbers of sheets, offers and controls. No core gives one that an earlier one has given, so a tap on something of that one
    /// finds nothing.
    ids: Ids,

    account: Option<Account>,
    last_lifetime: u64,
    /// The registration of the approval key as it stands on the storage, where the driver reads it.
    registration: Option<PhoneRegistration>,
    revision: u64,
    /// Those that are on their way to the storage.
    to_keep: VecDeque<PhoneRegistration>,
    /// What the driver works with.
    started: Option<(AccountLifetime, RegistrationRevision)>,
    key: Option<ApprovalKey>,
    making_key: Option<MakingKey>,
    is_front: bool,
    last_registry: u64,
    /// The account's list has come since the sign-in.
    has_list: bool,
    last_record_read: u64,

    /// The sheet that the person has asked for, until the storage has said what would be lost.
    /// The sheet that opens once the storage has answered, and what brought the person there.
    opening: Option<(u64, CameFrom)>,
    sheet: Option<OpenedSheet>,
    /// What is known of the pairing with the computer of the sheet, with the number of this state.
    known: Option<Known>,
    last_loss: u64,
    looks: BTreeMap<u64, Look>,
    last_look: u64,
    /// The storage has written something since the last look.
    has_written: bool,
    /// What only the memory knows of what would be lost, at the last look.
    in_memory: Option<InMemory>,

    vault: Option<Vault>,
    /// Questions to a vault. They outlive their sheet, because the rules may still wait for the end.
    asked: BTreeMap<LookNumber, Asked>,

    page: Option<Page>,
    /// [`RemovalFacts`] may differ from those that the page has, so they are made anew.
    has_changed: bool,
    seen: Seen,
    offers: Vec<(u64, ReviewedTarget)>,
    lists: Vec<(u64, OnList)>,
}

/// The open sheet, as far as anybody outside of the rules has to know it.
struct OpenedSheet {
    sheet: Sheet,
    target: ReviewedTarget,
    /// The account's service has promised that nothing of the computer stays.
    is_whole: bool,
}

struct MakingKey {
    correlation: Correlation,
    end: Option<Keyed>,
    /// Keep Android's setup prompt marked as covering the app until it comes back to the front.
    returning_from: Option<CallId>,
}

/// The state of a pairing at one moment.
#[derive(Clone, PartialEq)]
enum Found {
    NotPaired,
    /// There's something, and nobody can say what.
    Unreadable,
    Paired(Box<Paired>),
}

#[derive(Clone, PartialEq)]
struct Paired {
    pairing: ExactPairing,
    lost: WouldBeLost,
    mark: LossMark,
    fonsos: Vec<String>,
}

struct Known {
    target: ReviewedTarget,
    found: Found,
    revision: LossRevision,
}

/// Why the storage looks what would be lost.
struct Look {
    why: Why,
    target: ReviewedTarget,
    pairing: ExactPairing,
}

#[derive(Clone, Copy, PartialEq)]
enum Why {
    /// To open the sheet with this number.
    ToOpen(u64),
    /// Something may be new. For the sheet that was open then.
    MayDiffer(Sheet),
    Loss(LocalRead),
    Cleanup(LocalRead),
}

#[derive(PartialEq)]
struct InMemory {
    pairing: Option<Option<ExactPairing>>,
    lost: WouldBeLost,
}

/// What the lines on the pages depend on, beside the rules.
#[derive(Clone, Default, PartialEq)]
struct Seen {
    paired: Vec<ComputerKey>,
    others: Vec<ComputerKey>,
    language: Language,
}

/// A control of a list of keys.
#[derive(Clone, PartialEq)]
enum OnList {
    Open(OpenSaved),
    Edit(EditSaved),
    Close(CloseSaved),
}

impl Removing {
    pub fn new(is_on: bool, seed: u64, now: Time) -> Self {
        Self {
            is_on,
            rules: AccountRemoval::new(),
            events: VecDeque::new(),
            is_telling: false,
            ids: Ids::new(seed ^ OTHER_NUMBERS, now.now()),
            account: None,
            last_lifetime: 0,
            registration: None,
            revision: 0,
            to_keep: VecDeque::new(),
            started: None,
            key: None,
            making_key: None,
            is_front: false,
            last_registry: 0,
            has_list: false,
            last_record_read: 0,
            opening: None,
            sheet: None,
            known: None,
            last_loss: 0,
            looks: BTreeMap::new(),
            last_look: 0,
            has_written: false,
            in_memory: None,
            vault: None,
            asked: BTreeMap::new(),
            page: None,
            has_changed: false,
            seen: Seen::default(),
            offers: Vec::new(),
            lists: Vec::new(),
        }
    }

    /// A sheet about removing a computer from the account is open, or will be in a moment.
    pub fn has_a_sheet(&self) -> bool {
        self.sheet.is_some() || self.opening.is_some()
    }

    /// The registration that stands on the storage now, or none.
    fn has_registration(&mut self, registration: Option<PhoneRegistration>) {
        if registration != self.registration {
            self.revision += 1;
        }
        self.registration = registration;
    }

    /// This one is being written.
    pub fn keeps_registration(&mut self, registration: &PhoneRegistration) {
        self.to_keep.push_back(registration.clone());
    }

    pub fn registration_was_kept(&mut self, is_kept: bool) {
        let registration = self.to_keep.pop_front();
        if is_kept {
            self.has_registration(registration);
        } else if let Some(key) = &mut self.making_key
            && key.end == Some(Keyed::Made)
        {
            key.end = Some(Keyed::Unreached);
        }
    }

    pub fn registration_is_gone(&mut self) {
        self.has_registration(None);
    }

    /// What the storage has said about this phone at the start of a sign-in.
    pub fn found_registration(&mut self, registration: Option<&PhoneRegistration>) {
        self.has_registration(registration.cloned());
    }

    fn wake_at(&self) -> Option<phone_views::Millis> {
        self.rules.vault_check_deadline().map(|at| at.0)
    }

    /// The number of this control. It stays the same as long as the control does.
    fn number_of(&mut self, control: OnList, before: &[(u64, OnList)]) -> u64 {
        let known = before.iter().find(|(_, its)| *its == control);
        let number = known.map_or_else(|| self.ids.next(), |(number, _)| *number);
        self.lists.push((number, control));
        number
    }

    fn facts(&mut self) -> RemovalFacts {
        let language = self.seen.language;
        let before = std::mem::take(&mut self.offers);
        let mut offers = Vec::new();
        for row in self.rules.offers() {
            let computer = ComputerKey::from(row.identity.x25519_pubkey_hex());
            let is_paired = self.seen.paired.contains(&computer);
            // An app's own entry has no page of a computer. It's shown beside a computer that was removed.
            if !is_paired && !self.seen.others.contains(&computer) {
                continue;
            }
            let target = ReviewedTarget::from(row);
            let known = before.iter().find(|(_, its)| *its == target);
            let open = known.map_or_else(|| self.ids.next(), |(number, _)| *number);
            let (text, label) = match is_paired {
                true => (Offer::Text, Offer::Button),
                false => (Offer::Unpaired, Offer::UnpairedLink),
            };
            offers.push(RemovalOffer {
                computer,
                text: offer(text, language),
                label: offer(label, language),
                open,
            });
            self.offers.push((open, target));
        }
        let before = std::mem::take(&mut self.lists);
        let mut reminders = Vec::new();
        for reminder in self.rules.saved_checklist_reminders(language) {
            reminders.push(KeysReminder {
                words: reminder.display.0,
                open: self.number_of(OnList::Open(reminder.open), &before),
            });
        }
        let list = self.rules.saved_checklist_page(language).map(|page| {
            let mut rows = Vec::new();
            let mut delete = None;
            if let Some(edits) = page.edits {
                for row in edits.rows {
                    rows.push(self.number_of(OnList::Edit(row), &before));
                }
                delete = Some(self.number_of(OnList::Edit(edits.delete), &before));
            }
            KeysToChange {
                words: page.display.0,
                rows,
                delete,
                close: (page.close).map(|close| self.number_of(OnList::Close(close), &before)),
            }
        });
        let known = self.known.as_ref().filter(|_| self.page.is_some());
        RemovalFacts {
            page: self.page.clone(),
            lost: match known.map(|its| &its.found) {
                Some(Found::Paired(its)) => its.lost.clone(),
                _ => WouldBeLost::default(),
            },
            offers,
            reminders,
            list,
        }
    }
}

/// Whether the rules drop their reading of the account's list when this ends a sheet: what the person has read isn't so any more. The
/// next sheet needs the list once more, and the driver tells it by itself only when something in it is different.
fn is_about_what_was_read(event: &Event) -> bool {
    matches!(
        event,
        Event::Registry(_)
            | Event::LocalFactsChanged(..)
            | Event::LossChecked(..)
            | Event::Decided(_)
    )
}

impl Work {
    /// Something for the rules, whoever it comes from.
    pub(crate) fn tell_removal(&mut self, event: Event, now: Time) {
        if !self.removing.is_on {
            return;
        }
        self.removing.events.push_back(event);
        if std::mem::replace(&mut self.removing.is_telling, true) {
            // Whoever is further up tells it as soon as everything before it is carried out.
            return;
        }
        while let Some(event) = self.removing.events.pop_front() {
            let needs_the_list = is_about_what_was_read(&event);
            let is_the_end = matches!(event, Event::AccountChanged(_));
            let opening = match &event {
                Event::Open(open) => Some((open.sheet, open.local.target.clone())),
                _ => None,
            };
            let effects = self.removing.rules.apply(Input {
                now: elapsed(now),
                event,
            });
            self.removing.has_changed = true;
            let mut refreshes = false;
            for effect in effects {
                refreshes |= matches!(effect, Effect::CloseAndRefresh(_));
                self.does_for_removal(effect, now);
            }
            self.removing.page = self.removing.rules.page();
            if self.removing.sheet.is_none()
                && let Some((sheet, target)) = opening
                && self
                    .removing
                    .page
                    .as_ref()
                    .is_some_and(|page| page.actions.sheet == sheet)
            {
                self.has_another_sheet(sheet, target, now);
            }
            if self.removing.sheet.is_some() && self.removing.page.is_none() {
                self.sheet_is_over();
                refreshes |= needs_the_list && !is_the_end;
            }
            if refreshes {
                self.removing_order(RemovingOrder::TellRegistry);
            }
        }
        self.removing.is_telling = false;
    }

    fn sheet_is_over(&mut self) {
        let its = &mut self.removing;
        its.sheet = None;
        its.known = None;
        its.in_memory = None;
        its.vault = None;
    }

    fn removing_order(&mut self, order: RemovingOrder) {
        self.order(Order::Removing(order));
    }

    // What the rules want done

    fn does_for_removal(&mut self, effect: Effect, now: Time) {
        match effect {
            Effect::Driver(request) => self.hands_to_the_driver(request, now),
            Effect::MakeKey {
                correlation,
                refused_registration,
            } => {
                self.removing.making_key = Some(MakingKey {
                    correlation,
                    end: None,
                    returning_from: None,
                });
                let register_again = !self.is_setting_up()
                    && (self.removing.registration.is_none()
                        || refused_registration
                            == Some(RegistrationRevision(self.removing.revision)));
                self.tell_devices(
                    phone_devices::Event::SetUpForRemoval(correlation, register_again),
                    now,
                );
            }
            Effect::CancelMakeKey(correlation) => {
                if let Some(key) = self
                    .removing
                    .making_key
                    .take_if(|key| key.correlation == correlation)
                    && let Some(call) = key.returning_from
                {
                    self.devices.is_free_of(Standing::Call(call));
                }
                self.tell_devices(phone_devices::Event::LeaveRemovalSetup(correlation), now);
            }
            Effect::ChecklistScope(scope) => self.looks_for_the_vault(scope, now),
            Effect::VaultCheck(check) => self.asks_what_it_had(check, now),
            Effect::RegisterVaultKeys(home) => self.retells_the_vault_our_keys(&home, now),
            Effect::VaultNames(names) => self.asks_for_the_names(names, now),
            Effect::ReadChecklist(request) => self.job(Job::ReadChecklists(request)),
            Effect::SaveChecklist(request) => self.job(Job::SaveChecklists(request)),
            Effect::CheckLoss(check) => {
                self.looks_what_is_lost(Why::Loss(check.read), check.reviewed.target, now)
            }
            Effect::CheckCleanup(check) => {
                self.looks_what_is_lost(Why::Cleanup(check.read), check.reviewed.target, now)
            }
            Effect::Cleanup(instruction) => {
                let reviewed = instruction.reviewed;
                let known = self.removing.known.as_ref();
                let known = known.filter(|its| {
                    its.target == reviewed.target && its.revision == reviewed.revision
                });
                if let Some(Known {
                    found: Found::Paired(its),
                    ..
                }) = known
                    && generation(&its.pairing) == reviewed.generation
                {
                    let goes = Leaves::Computer(key_of(&reviewed.target));
                    let job = Job::UnpairReviewed(
                        its.pairing.clone(),
                        self.whereabouts_without(&goes),
                        its.mark.clone(),
                    );
                    self.job(job);
                }
            }
            // The page says it by being gone.
            Effect::ServiceWithdrawn(_) | Effect::CloseAndRefresh(_) => {}
        }
    }

    fn hands_to_the_driver(&mut self, request: DriverRequest, now: Time) {
        match &request {
            DriverRequest::Prepare {
                correlation,
                target,
                ..
            } => {
                let is_new =
                    (self.removing.sheet.as_ref()).is_none_or(|its| its.sheet != correlation.sheet);
                if is_new {
                    self.has_another_sheet(correlation.sheet, target.clone(), now);
                }
            }
            DriverRequest::ClosePrompt(correlation) => {
                let correlation = *correlation;
                self.devices.is_free_of(Standing::Removal(correlation));
                self.take_back_all(|asked| *asked == AskedFor::RemovalSignature(correlation));
            }
            // Whether or not it may be handed over: nobody needs the app to count as being in front for it any more.
            DriverRequest::Gate {
                request:
                    GateRequest {
                        correlation,
                        gate: ConfirmGate::BeforeSignature,
                    },
                ..
            } => self.devices.is_free_of(Standing::Removal(*correlation)),
            _ => {}
        }
        self.removing_order(RemovingOrder::Do(request));
    }

    /// The rules have another sheet now. One that was opened from a row of the last one doesn't know yet what would be lost.
    fn has_another_sheet(&mut self, sheet: Sheet, target: ReviewedTarget, now: Time) {
        let is_known = (self.removing.known.as_ref()).is_some_and(|its| its.target == target);
        let known = self.removing.known.take().filter(|_| is_known);
        self.sheet_is_over();
        self.removing.known = known;
        self.removing.sheet = Some(OpenedSheet {
            sheet,
            target: target.clone(),
            is_whole: false,
        });
        if self.removing.known.is_none() {
            self.looks_what_is_lost(Why::MayDiffer(sheet), target, now);
        }
    }

    // What the driver tells

    pub(crate) fn hears_of_removal(&mut self, report: RemovingReport, now: Time) {
        match report {
            RemovingReport::OfferObserved(Private(account), offer) => {
                if let Some(account) = self
                    .removing
                    .account
                    .as_ref()
                    .filter(|active| active.id.0 == account)
                    && self.removing.started.is_some()
                    && self.removing.has_list
                {
                    self.removing.last_record_read += 1;
                    let read = DeviceRecordRead {
                        account: account.lifetime,
                        id: DeviceRecordReadId(self.removing.last_record_read),
                    };
                    self.tell_removal(Event::DeviceRecordStarted(read), now);
                    self.tell_removal(Event::DeviceRecordAnswered(read, offer), now);
                }
            }
            RemovingReport::Offered(read, offer) => {
                self.tell_removal(Event::DeviceRecordAnswered(read, offer), now);
            }
            RemovingReport::Registry(id, rows) => self.has_the_accounts_list(id, rows, now),
            RemovingReport::Prepared(end) => {
                if let PrepareResult::Preview(preview) = &end.result
                    && let Some(sheet) = &mut self.removing.sheet
                    && sheet.sheet == end.correlation.sheet
                {
                    sheet.is_whole = preview.value.0.whole;
                }
                self.tell_removal(Event::Prepared(end), now);
            }
            RemovingReport::Gate(request) => self.tell_removal(Event::Gate(request), now),
            RemovingReport::ToSign(correlation, message) => {
                self.removal_is_to_be_signed(correlation, message);
            }
            RemovingReport::Decided(end) => {
                let correlation = end.correlation;
                self.devices.is_free_of(Standing::Removal(correlation));
                self.take_back_all(|asked| *asked == AskedFor::RemovalSignature(correlation));
                let has_counted = matches!(end.result, DecisionResult::Confirmed(_));
                self.tell_removal(Event::Decided(end), now);
                if has_counted && self.removing.account.is_some() {
                    // The other connections of the account are shown now, and the phone may not have heard of the removal yet.
                    if self.counts_as_front() {
                        self.order(Order::CheckAccount);
                    }
                    self.removing_order(RemovingOrder::TellRegistry);
                }
            }
        }
    }

    fn has_the_accounts_list(
        &mut self,
        id: Private<String>,
        rows: Private<Vec<RosterDevice>>,
        now: Time,
    ) {
        let Some(account) = &self.removing.account else {
            return;
        };
        let lifetime = account.lifetime;
        self.removing.last_registry += 1;
        let reading = RegistryReading {
            account: Account { lifetime, id },
            revision: self.removing.last_registry,
            rows,
        };
        self.tell_removal(Event::Registry(reading), now);
        if !std::mem::replace(&mut self.removing.has_list, true) {
            self.asks_for_the_offer(now);
        }
    }

    /// Whether the account's service lets a phone remove a computer now.
    fn asks_for_the_offer(&mut self, now: Time) {
        let lifetime = self.removing.account.as_ref().map(|its| its.lifetime);
        if let Some(account) = lifetime.filter(|_| self.removing.started.is_some()) {
            self.removing.last_record_read += 1;
            let read = DeviceRecordRead {
                account,
                id: DeviceRecordReadId(self.removing.last_record_read),
            };
            self.tell_removal(Event::DeviceRecordStarted(read), now);
            self.removing_order(RemovingOrder::ReadOffer(read));
        }
    }

    /// The connection to the account's service is a new one. What the list said over the last one may be old.
    pub(crate) fn removal_hears_of_a_connection(&mut self, now: Time) {
        if let Some(account) = &self.removing.account {
            let lifetime = account.lifetime;
            self.tell_removal(Event::Reconnect(lifetime), now);
        }
    }

    // The signature

    pub(crate) fn waits_for_setup_return(
        &mut self,
        correlation: Correlation,
        call: CallId,
    ) -> bool {
        if let Some(making) = self
            .removing
            .making_key
            .as_mut()
            .filter(|key| key.correlation == correlation)
        {
            making.returning_from = Some(call);
            true
        } else {
            false
        }
    }

    pub(crate) fn removal_keyed(&mut self, correlation: Correlation, end: Keyed) {
        if let Some(key) = self
            .removing
            .making_key
            .as_mut()
            .filter(|key| key.correlation == correlation)
        {
            key.end = Some(end);
        }
    }

    fn removal_is_to_be_signed(
        &mut self,
        correlation: Correlation,
        Private(message): Private<Vec<u8>>,
    ) {
        let sheet = (self.removing.sheet.as_ref()).filter(|its| its.sheet == correlation.sheet);
        let page = self.removing.page.as_ref();
        let waits = page.is_some_and(|page| page.dismissal == Dismissal::Busy);
        let is_free = !self.devices.is_asking()
            && !self.has_asked_for(AskedFor::is_the_persons_word)
            && !self.phone_sheet_is_open();
        let what = sheet.map(|its| match its.is_whole {
            true => PromptFor::RemoveComputer,
            false => PromptFor::RemoveEntry,
        });
        let Some((what, key)) = what.filter(|_| waits && is_free).zip(self.approval_key()) else {
            // An answer is owed all the same, or the driver would wait for it.
            return self.signs_the_removal(correlation, Err(SignerError::Cancelled));
        };
        self.devices.stands(Standing::Removal(correlation));
        let ask = Ask::SignApproval {
            key,
            what: Prompt::Account(what),
            words: None,
            message,
        };
        self.ask_for(AskedFor::RemovalSignature(correlation), ask);
    }

    fn signs_the_removal(&mut self, of: Correlation, end: Result<Vec<u8>, SignerError>) {
        self.removing_order(RemovingOrder::Sign(of, Private(end)));
    }

    /// Android has answered. If its own page still hides the app, the prompt keeps its place until the driver has asked for the last time
    /// whether the page is there: the person hasn't left it. If they do so from here on, nothing is handed over.
    pub(crate) fn removal_was_signed(&mut self, of: Correlation, answer: Answer, now: Time) {
        if answer == Answer::Gone {
            self.doing(|doing| doing.approval_key_is_gone(now.now()));
        }
        if self.is_in_front() {
            self.devices.is_free_of(Standing::Removal(of));
        }
        self.signs_the_removal(of, signed(answer));
    }

    /// The person signs out, and that goes first: its sheet lies over this one, and so does its prompt.
    pub(crate) fn removal_gives_way(&mut self, now: Time) {
        self.removing.opening = None;
        if let Some(of) = self.devices.standing_removal()
            && self.has_asked_for(|asked| *asked == AskedFor::RemovalSignature(of))
        {
            self.take_back_all(|asked| *asked == AskedFor::RemovalSignature(of));
            self.devices.is_free_of(Standing::Removal(of));
            self.signs_the_removal(of, Err(SignerError::Cancelled));
        }
        if let Some(sheet) = self.removing.sheet.as_ref().map(|its| its.sheet) {
            self.tell_removal(Event::Tap(Tap::Dismiss(sheet)), now);
        }
    }

    // What would be lost

    /// Looks what the phone keeps for this computer only. For one that isn't paired that's nothing, and nobody has to look.
    fn looks_what_is_lost(&mut self, why: Why, target: ReviewedTarget, now: Time) {
        if !matches!(why, Why::MayDiffer(_)) {
            self.flushes_leaving_notes(now);
        }
        match self.pairing_with(&key_of(&target)) {
            Pairing::None => self.has_looked(why, target, Ok(Found::NotPaired), now),
            Pairing::Unclear => self.has_looked(why, target, Ok(Found::Unreadable), now),
            Pairing::Is(pairing) => {
                self.removing.last_look += 1;
                let look = Look {
                    why,
                    target,
                    pairing: pairing.clone(),
                };
                self.removing.looks.insert(self.removing.last_look, look);
                let answers =
                    (self.doing.as_ref()).map_or_else(Vec::new, Doing::answers_on_their_way);
                self.job(Job::LookAtLosses(self.removing.last_look, pairing, answers));
            }
        }
    }

    /// The storage has said what isn't finished.
    pub(crate) fn losses_were_read(
        &mut self,
        number: u64,
        losses: Result<(Rest, LossMark), Error>,
        now: Time,
    ) {
        let Some(Look {
            why,
            target,
            pairing,
        }) = self.removing.looks.remove(&number)
        else {
            return;
        };
        let computer = key_of(&target);
        if self.pairing_with(&computer) != Pairing::Is(pairing.clone()) {
            // It's about a pairing that is over.
            return self.looks_what_is_lost(why, target, now);
        }
        let found = losses.map(|(rest, mark)| {
            let goes = Leaves::Computer(computer.clone());
            let whereabouts = self.whereabouts_without(&goes);
            let meeting = self.meeting.as_ref();
            Found::Paired(Box::new(Paired {
                pairing,
                lost: self.would_be_lost(&goes, rest, &whereabouts),
                mark,
                fonsos: meeting.map_or_else(Vec::new, |its| its.fonso_names_on(&computer)),
            }))
        });
        if let Err(error) = &found {
            self.look_at(error);
        }
        self.has_looked(why, target, found, now);
    }

    fn has_looked(
        &mut self,
        why: Why,
        target: ReviewedTarget,
        found: Result<Found, Error>,
        now: Time,
    ) {
        match (why, found) {
            (Why::ToOpen(sheet), found) => {
                let Some((_, from)) = self.removing.opening.take_if(|its| its.0 == sheet) else {
                    return;
                };
                let Some(account) = &self.removing.account else {
                    return;
                };
                let sheet = Sheet {
                    account: account.lifetime,
                    id: SheetId(sheet),
                };
                let identity = target.identity.clone();
                // That it can't be read stands on the page, and it isn't the same as nothing.
                let local = self.are_the_facts(target, found.unwrap_or(Found::Unreadable));
                let Some(local) = local else { return };
                let open = OpenSheet {
                    sheet,
                    target: identity,
                    local,
                    language: self.app_language,
                    from,
                };
                self.tell_removal(Event::Open(open), now);
            }
            (Why::MayDiffer(sheet), Ok(found)) => {
                let is_open = (self.removing.sheet.as_ref())
                    .is_some_and(|its| its.sheet == sheet && its.target == target);
                let is_news = (self.removing.known.as_ref())
                    .is_none_or(|its| its.found != found || its.target != target);
                if is_open
                    && is_news
                    && let Some(facts) = self.are_the_facts(target, found)
                {
                    self.tell_removal(Event::LocalFactsChanged(sheet, facts), now);
                }
            }
            // What was read last stays. A press looks once more in any case.
            (Why::MayDiffer(_), Err(_)) => {}
            (Why::Loss(read), found) => {
                let result = self.result_of(target, found);
                self.tell_removal(Event::LossChecked(read, result), now);
            }
            (Why::Cleanup(read), found) => {
                let result = self.result_of(target, found);
                self.tell_removal(Event::CleanupChecked(read, result), now);
            }
        }
    }

    fn result_of(
        &mut self,
        target: ReviewedTarget,
        found: Result<Found, Error>,
    ) -> LocalReadResult {
        let facts = found
            .ok()
            .and_then(|found| self.are_the_facts(target, found));
        facts.map_or(LocalReadResult::Unavailable, LocalReadResult::Facts)
    }

    /// What the rules hear of it. The same state has the same number, and each other one a new one.
    fn are_the_facts(&mut self, target: ReviewedTarget, found: Found) -> Option<LocalFacts> {
        let account = self.removing.account.clone()?;
        let its = &mut self.removing;
        let same =
            (its.known.as_ref()).filter(|known| known.target == target && known.found == found);
        let revision = match same {
            Some(known) => known.revision,
            None => {
                its.last_loss += 1;
                LossRevision(its.last_loss)
            }
        };
        let pairing = match &found {
            Found::NotPaired => LocalPairing::None,
            Found::Unreadable => LocalPairing::Unreadable,
            Found::Paired(paired) => LocalPairing::Paired {
                generation: generation(&paired.pairing),
                fonsos: Private(paired.fonsos.clone()),
                loss: match paired.lost == WouldBeLost::default() {
                    true => LossRead::NothingToLose,
                    false => LossRead::WouldLoseWork,
                },
            },
        };
        its.known = Some(Known {
            target: target.clone(),
            found,
            revision,
        });
        Some(LocalFacts {
            account,
            target,
            revision,
            pairing,
        })
    }

    /// The storage has written something of the person's. Only an open sheet makes anybody look for it.
    pub(crate) fn removal_hears_of_a_write(&mut self) {
        self.removing.has_written |= self.removing.sheet.is_some();
    }

    /// While a sheet is open: whether something has joined or gone since the last look.
    fn looks_for_new_losses(&mut self, now: Time) {
        let Some((sheet, target)) =
            (self.removing.sheet.as_ref()).map(|its| (its.sheet, its.target.clone()))
        else {
            return;
        };
        let computer = key_of(&target);
        let pairing = match self.pairing_with(&computer) {
            Pairing::None => Some(None),
            Pairing::Unclear => None,
            Pairing::Is(pairing) => Some(Some(pairing)),
        };
        // With nothing from the storage, what only the memory knows is left.
        let goes = Leaves::Computer(computer);
        let whereabouts = phone_views::Whereabouts::default();
        let in_memory = InMemory {
            pairing,
            lost: self.would_be_lost(&goes, Rest::default(), &whereabouts),
        };
        let is_first = self.removing.in_memory.is_none();
        let differs = self.removing.in_memory.as_ref() != Some(&in_memory);
        self.removing.in_memory = Some(in_memory);
        let has_written = std::mem::take(&mut self.removing.has_written);
        let is_looking =
            (self.removing.looks.values()).any(|look| look.why == Why::MayDiffer(sheet));
        if !has_written && (is_first || !differs) {
            return;
        }
        if is_looking {
            // Its answer may be older than this. The next turn after it looks once more.
            self.removing.has_written = true;
            return;
        }
        self.looks_what_is_lost(Why::MayDiffer(sheet), target, now);
    }

    /// The pairing is gone from the storage, or it isn't the one that the person has read about and nothing has happened to it.
    pub(crate) fn was_unpaired_after_removal(
        &mut self,
        pairing: &ExactPairing,
        unpaired: Result<Unpaired, Error>,
        now: Time,
    ) {
        match unpaired {
            Ok(Unpaired {
                membership, alerts, ..
            }) => {
                self.alerts_are_over(alerts);
                if let Some(meeting) = &mut self.meeting {
                    meeting.pairing_ended(pairing);
                }
                self.closes_leaving_of(&phone_store::computer_key(pairing.computer));
                if self.has_driver() {
                    self.order(Order::MembersChanged);
                } else {
                    self.join(membership, now);
                }
            }
            Err(Error::OldEdition) => self.order(Order::MembersChanged),
            // The computer stays on the phone, where it can be removed as always.
            Err(error) => self.look_at(&error),
        }
    }

    // The list of keys on the storage

    pub(crate) fn checklists_were_read(&mut self, reply: ReadReply, now: Time) {
        self.tell_removal(Event::ChecklistRead(reply), now);
    }

    pub(crate) fn checklists_were_saved(
        &mut self,
        ticket: SaveTicket,
        saved: Result<(), Error>,
        now: Time,
    ) {
        self.has_written(&saved);
        let result = match saved {
            Ok(()) => SaveResult::Committed,
            Err(_) => SaveResult::Failed,
        };
        self.tell_removal(Event::ChecklistSaved(ticket, result), now);
    }

    // What the person does

    pub(crate) fn on_removal(&mut self, id: CommandId, input: OnRemoval, now: Time) {
        let end = match self.does_on_removal(input, now) {
            Ok(()) => End::Done,
            Err(why) => End::Refused(why),
        };
        self.reply(id, end);
    }

    fn does_on_removal(&mut self, input: OnRemoval, now: Time) -> Result<(), Refused> {
        let press = |press, actions| Event::Tap(Tap::Press(actions, press));
        let event = match input {
            OnRemoval::SeesTheLine => {
                self.asks_for_the_offer(now);
                return Ok(());
            }
            OnRemoval::Open(number) => return self.opens_removal(number, CameFrom::ThePerson, now),
            OnRemoval::Dismiss(sheet) => {
                self.is_open_sheet(sheet)?;
                Event::Tap(Tap::Dismiss(sheet))
            }
            OnRemoval::Remove(actions) => press(Press::Remove, self.are_shown(actions)?),
            OnRemoval::TryAgain(actions) => press(Press::TryAgain, self.are_shown(actions)?),
            OnRemoval::Done(actions) => press(Press::Done, self.are_shown(actions)?),
            OnRemoval::OpenTheList(actions) => {
                press(Press::OpenChecklist, self.are_shown(actions)?)
            }
            OnRemoval::OtherConnection(actions, row_handle) => {
                let next_sheet = SheetId(self.removing.ids.next());
                let press_row = Press::OtherConnection {
                    row_handle,
                    next_sheet,
                };
                press(press_row, self.are_shown(actions)?)
            }
            OnRemoval::List(number) => {
                let known = self.removing.lists.iter().find(|(its, _)| *its == number);
                match known.map(|(_, control)| control.clone()) {
                    Some(OnList::Open(open)) => Event::OpenSavedChecklist(open),
                    Some(OnList::Edit(edit)) => Event::EditSavedChecklist(edit),
                    Some(OnList::Close(close)) => Event::CloseSavedChecklist(close),
                    None => return Err(Refused::Changed),
                }
            }
        };
        self.tell_removal(event, now);
        Ok(())
    }

    fn is_open_sheet(&self, sheet: Sheet) -> Result<(), Refused> {
        let open = self.removing.sheet.as_ref();
        (open.is_some_and(|its| its.sheet == sheet))
            .then_some(())
            .ok_or(Refused::Changed)
    }

    /// The rules look themselves whether these are the present ones. This is only so that the screen hears it.
    fn are_shown(&self, actions: DisplayedActions) -> Result<DisplayedActions, Refused> {
        let page = self.removing.page.as_ref();
        (page.is_some_and(|page| page.actions == actions))
            .then_some(actions)
            .ok_or(Refused::Changed)
    }

    fn opens_removal(&mut self, number: u64, from: CameFrom, now: Time) -> Result<(), Refused> {
        if self.leaving.is_some() || self.is_leaving() || self.removing.has_a_sheet() {
            return Err(Refused::NotNow);
        }
        let offers = &self.removing.offers;
        let target = offers.iter().find(|(its, _)| *its == number);
        let target = target.ok_or(Refused::Changed)?.1.clone();
        let sheet = self.removing.ids.next();
        self.removing.opening = Some((sheet, from));
        self.looks_what_is_lost(Why::ToOpen(sheet), target, now);
        Ok(())
    }

    pub(crate) fn opens_removal_for_addition(
        &mut self,
        device_id: &str,
        from: CameFrom,
        now: Time,
    ) -> bool {
        if let Some((number, _)) = self
            .removing
            .offers
            .iter()
            .find(|(_, target)| key_of(target).as_str() == device_id)
        {
            self.opens_removal(*number, from, now).is_ok()
        } else {
            false
        }
    }

    // After each message

    pub(crate) fn removal_wake_at(&self) -> Option<phone_views::Millis> {
        self.removing.wake_at()
    }

    pub(crate) fn removal_tick(&mut self, now: Time) {
        if self.removing.wake_at().is_some_and(|at| at <= now.steady) {
            self.tell_removal(Event::ChecklistWake, now);
        }
    }

    /// The phone leaves its account, and this core ends.
    pub(crate) fn removal_is_over(&mut self, now: Time) {
        self.removing.opening = None;
        self.removing.account = None;
        self.tell_removal(Event::AccountChanged(None), now);
        self.removing.is_on = false;
        self.page.change().removal = RemovalFacts::default();
    }

    /// Brings the rules in line with everything else, and the page with the rules.
    pub(crate) fn look_at_removal(&mut self, now: Time) {
        if !self.removing.is_on || self.ending.is_some() {
            return;
        }
        self.removal_follows_the_account(now);
        self.removal_follows_the_key(now);
        if (self.is_in_front() || !self.counts_as_front())
            && let Some(call) = self
                .removing
                .making_key
                .as_mut()
                .and_then(|key| key.returning_from.take())
        {
            self.devices.is_free_of(Standing::Call(call));
        }
        let is_front = self.counts_as_front() || self.devices.is_asking();
        if self.removing.is_front != is_front {
            self.removing.is_front = is_front;
            self.tell_removal(Event::Foreground(is_front), now);
            if is_front {
                self.tries_the_lists_again(now);
            } else {
                self.removing.opening = None;
            }
        }
        if self.phone_sheet_is_open() && self.removing.has_a_sheet() {
            // It couldn't be closed when the person began to sign out.
            self.removal_gives_way(now);
        }
        self.removal_follows_setup(now);
        self.looks_for_new_losses(now);
        self.look_at_the_vault(now);
        self.shows_the_removal();
    }

    fn removal_follows_the_account(&mut self, now: Time) {
        let is_in = self.membership.signed_in && self.entrance.has_joined();
        let id = self.approval_account().filter(|_| is_in);
        if self.removing.account.as_ref().map(|its| its.id.0.as_str()) == id {
            return;
        }
        let id = id.map(str::to_owned);
        let its = &mut self.removing;
        its.has_list = false;
        its.key = None;
        its.opening = None;
        its.account = id.map(|id| {
            its.last_lifetime += 1;
            Account {
                lifetime: AccountLifetime(its.last_lifetime),
                id: Private(id),
            }
        });
        let account = its.account.clone();
        if its.started.take().is_some() {
            self.removing_order(RemovingOrder::End);
        }
        self.tell_removal(Event::AccountChanged(account.clone()), now);
        if let Some(account) = account {
            self.tell_removal(Event::ReadChecklist(account.lifetime), now);
        }
    }

    /// The driver has its client for one registration, and the rules hear whether its key can sign.
    fn removal_follows_the_key(&mut self, now: Time) {
        let Some(account) = self.removing.account.clone() else {
            return;
        };
        let registration = RegistrationRevision(self.removing.revision);
        let is_registered = self.removing.registration.is_some();
        if self.has_driver() {
            let start = (account.lifetime, registration);
            if self.removing.started != Some(start) {
                self.removing.started = Some(start);
                let account = account.clone();
                self.removing_order(RemovingOrder::Start {
                    registration,
                    account,
                });
            }
        } else {
            self.removing.started = None;
        }
        let status = match self.devices.key_stands() {
            Key::NotLooked => KeyStatus::NotLooked,
            // Another one is just being written.
            Key::Ready if self.registrations_to_keep != 0 => KeyStatus::TemporarilyUnavailable,
            Key::Elsewhere => KeyStatus::ReplacedOrGone,
            _ if !is_registered => KeyStatus::Missing,
            Key::Ready => KeyStatus::Usable,
            Key::ToSetUp => KeyStatus::ReplacedOrGone,
            Key::NoScreenLock | Key::NoFinger | Key::NoSensor => KeyStatus::TemporarilyUnavailable,
        };
        let key = ApprovalKey {
            account: account.lifetime,
            registration,
            status,
        };
        if self.removing.key != Some(key) {
            self.removing.key = Some(key);
            self.tell_removal(Event::ApprovalKey(key), now);
        }
    }

    fn removal_follows_setup(&mut self, now: Time) {
        let Some(key) = &self.removing.making_key else {
            return;
        };
        let Some(end) = key.end else { return };
        if key.returning_from.is_some() || (end == Keyed::Made && self.registrations_to_keep != 0) {
            return;
        }
        let correlation = key.correlation;
        self.removing.making_key = None;
        self.tell_removal(Event::KeyMade(correlation, end), now);
    }

    /// The person is back, and the storage may have room again.
    fn tries_the_lists_again(&mut self, now: Time) {
        let Some(account) = self.removing.account.as_ref().map(|its| its.lifetime) else {
            return;
        };
        if self.removing.rules.checklist_read_state() == Some(ReadState::Failed) {
            self.tell_removal(Event::ReadChecklist(account), now);
        }
        if self.removing.rules.checklist_save_state() == Some(SaveState::Failed) {
            self.tell_removal(Event::RetryChecklistSave(account), now);
        }
    }

    fn shows_the_removal(&mut self) {
        let paired = self.membership.computers.iter();
        let paired = paired.map(|its| &its.key);
        let others = self.page.change().account_computers.iter();
        let others = others.flat_map(|its| &its.rows).map(|row| row.key.clone());
        let others: Vec<_> = others.collect();
        let seen = &self.removing.seen;
        if seen.language != self.app_language
            || seen.others != others
            || !paired.clone().eq(&seen.paired)
        {
            self.removing.seen = Seen {
                paired: paired.cloned().collect(),
                others,
                language: self.app_language,
            };
            self.removing.has_changed = true;
        }
        if std::mem::take(&mut self.removing.has_changed) {
            let facts = self.removing.facts();
            let page = self.page.change();
            if page.removal != facts {
                page.removal = facts;
            }
        }
    }
}

fn key_of(target: &ReviewedTarget) -> ComputerKey {
    target.identity.0.x25519_pubkey_hex().into()
}

fn generation(pairing: &ExactPairing) -> PairingGeneration {
    PairingGeneration(pairing.number.cast_unsigned())
}
