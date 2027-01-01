//! New devices, removals and the deletion of the account, joined to the work loop.
//!
//! `phone_devices` decides. It knows no computer, and nothing of [`Meeting`](crate::meeting::Meeting) or
//! [`Doing`](crate::doing::Doing) knows of it: these requests come from the account's service.
//!
//! # Who gets which action
//!
//! [`does_for_devices`](Work::does_for_devices) is the only place that says so, and it names all of them.
//!
//! | Action of `phone_devices` | Goes to |
//! |---|---|
//! | `Read`, `Renew`, `Register`, `Answer`, `GiveSignature`, `Abandon`, `Confirm`, `CancelDeletion` | the driver, as [`Order::Devices`]. It writes the marks of the notices itself |
//! | `LookAtKey`, `MakeKey`, `OpenPrompt` | Android, as a question |
//! | `ClosePrompt` | Android: the question is taken back |
//! | `KeepRegistration`, `ForgetRegistration`, `KeepDeletion` | the storage |
//! | `ForgetKey` | the storage and Android, and the second key goes with it |
//! | `Show` | Kotlin, once |
//! | `ClearAlerts` | the storage, which knows which alerts are the account's, and then Kotlin |
//! | `AccountEnded` | the same way as [`Report::AccountEnded`](crate::Report::AccountEnded) |
//!
//! # What the rules hear, and when
//!
//! - **`SignedIn`** when the driver has said that the phone belongs to an account and the storage has said what it kept for it. What
//!   the driver tells in between waits until then: it tells the names of the devices only when they change, and a notice that
//!   nobody answers holds up its connection.
//! - **`Front` and `Back`** by what the person means. While Android's prompt is open, the app counts as being in front, although
//!   Android says that it isn't. The same holds as long as the computers don't hear of it either. Otherwise the prompt would take
//!   itself back.
//! - **`Tick`** only when no other message waits, as everything else that ends a wait.
//!
//! # A signature
//!
//! The driver hands over what has to be signed together with its question. It's kept here for the one event that follows, and goes to
//! Android only when the rules say `OpenPrompt`. What Android gives goes back through the rules, and only their `GiveSignature`
//! leads to the driver.

use std::collections::BTreeSet;

use phone_add::Heard;
use phone_approval::phone_signed::PublicKey;
use phone_approval::{NoCheck, SignEnd, SignId};
use phone_deletion::Page as Asking;
use phone_devices::account_removal::Correlation;
use phone_devices::{
    Action, Approvals, Arrival, CallId, CardId, Deletion, DeletionStands, Devices, Event, Key,
    KeyLook, Kind, NoKey, P256PublicKey, Page, Place, Private, PromptFor, Row, Section,
    SignerError, TerminalReason,
};
use phone_views::{Input, Millis, OfTheAccount};
use sha2::{Digest as _, Sha256};

use crate::asking::Asker;
use crate::clock::Time;
use crate::doing::{Doing, Ids, SignFor};
use crate::driver::{AccountEnd, Order};
use crate::joining::AskedFor;
use crate::kotlin::{Answer, ApprovalKeyIs, Ask, Batch, Content, Note, Prompt, View};
use crate::pages::{OnAccount, OnCard, PageNumber};
use crate::signing::{KeySaid, OwnKey};
use crate::storing::{Job, Own};
use crate::work::Work;

/// So that the numbers of these openings aren't those of the questions and approvals.
const OTHER_NUMBERS: u64 = 0x6E65_775F_6465_7669;

/// A public key on the curve P-256 as Android encodes it (X.509 `SubjectPublicKeyInfo`) begins with these bytes. The point follows.
const P256_IN_X509: [u8; 26] = [
    0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01, 0x06, 0x08, 0x2A,
    0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
];

/// The content of [`View::Account`]: everything about new devices, removals and the deletion of the account. Always whole.
///
/// The 12 digits of a device that wants to join are nowhere in it. Whether what was typed is right is all that anybody hears.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountFacts {
    /// The section "Account" of the bell. Its rows stand above the approvals of the computers.
    pub section: Section,
    /// The page of one card, with the number that each [`OnCard`] on it gives back. `None` when none is open.
    pub card: Option<(PageNumber, Page)>,
    /// The deletion of the account that somebody has asked for, here or on another device: for its row in the bell, for its own page,
    /// and for the pages of a phone without a computer. It's there as long as it waits. After its end it says how it has ended until
    /// the person goes to another page than this one and the bell. "Cancel deletion" is [`OnAccount::CancelDeletion`].
    pub deletion: Option<Deletion>,
    /// The page on which the person asks for the deletion themselves. `None` when it isn't open. Its inputs are [`OnAccount::Delete`].
    pub asking: Option<Asking>,
    /// The row "Delete account" stands in the settings. **Not in this version of the app,** and never while a deletion waits.
    pub offers_deletion: bool,
    /// What is shown after a tapped alert, until there's a place to go to. That comes as [`Given::Show`](crate::Given::Show).
    pub arrival: Option<Arrival>,
    /// How this phone stands with its approval key, for the settings.
    pub approvals: Approvals,
    /// The oldest new-device request not yet opened on setup on this visit.
    pub setup_request: Option<SetupRequest>,
    /// Which return to setup the request is for; `None` on the first visit.
    pub setup_visit: Option<PageNumber>,
}

/// A request that can open over setup. The handle is only valid for this offer from the core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupRequest {
    /// The request whose page will be shown.
    pub card: CardId,
    /// The handle identifies this offer, so a command from an earlier account can't open it.
    pub handle: PageNumber,
}

/// The name of the phone's approval key in Android's Keystore.
///
/// **It isn't a constant: it changes with the membership,** because a phone that joins an account anew has another device id. So a
/// new membership never finds the key of an earlier one, and the name is known also for a key that was made and never registered.
pub(crate) fn approval_key_of(own_device: &str) -> String {
    format!("approval-{}", own_device.get(..16).unwrap_or(own_device))
}

/// The name of the phone's second key for approvals, which signs without asking the person. It changes with the membership as the first
/// one's does.
pub(crate) fn tap_key_of(own_device: &str) -> String {
    format!("tap-{}", own_device.get(..16).unwrap_or(own_device))
}

/// What stands in the certificate of the approval key, so that a computer can see that it was made for this phone. It's the same for
/// every computer, because there's one key for all of them.
///
/// Android writes it into the certificate only when it makes the key. A key that was made without it could never be proved.
pub(crate) fn approval_challenge_of(own_device: &str) -> Option<[u8; 32]> {
    challenge_of(b"ckapprove-attest-v1", own_device)
}

/// The same for the second key. It's another one, so that no computer takes one of the two for the other.
fn tap_challenge_of(own_device: &str) -> Option<[u8; 32]> {
    challenge_of(b"cktap-attest-v1", own_device)
}

fn challenge_of(what: &[u8], own_device: &str) -> Option<[u8; 32]> {
    let digits = own_device.as_bytes();
    let digit = |place: usize| char::from(digits[place]).to_digit(16);
    if digits.len() != 64 {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(what);
    for place in (0..64).step_by(2) {
        let byte = digit(place)? << 4 | digit(place + 1)?;
        hash.update([u8::try_from(byte).ok()?]);
    }
    Some(hash.finalize().into())
}

/// How Android's prompt has ended.
pub(crate) fn signed(answer: Answer) -> Result<Vec<u8>, SignerError> {
    match answer {
        Answer::Signed(signature) => Ok(signature),
        Answer::Cancelled => Err(SignerError::Cancelled),
        Answer::Gone => Err(SignerError::KeyLost),
        _ => Err(SignerError::Failed),
    }
}

/// Android's word about a public key, if it is one.
fn public_key(encoded: &[u8]) -> Option<P256PublicKey> {
    P256PublicKey::from_sec1(encoded.strip_prefix(&P256_IN_X509)?).ok()
}

/// The public key in Android's answer, with its certificates, for signing approvals. Nothing if it's no point on the curve.
fn own_key(encoded: &[u8], chain: &[Vec<u8>]) -> Option<OwnKey> {
    let bytes: [u8; 65] = encoded.strip_prefix(&P256_IN_X509)?.try_into().ok()?;
    Some(OwnKey {
        public: PublicKey::new(&bytes)?,
        bytes,
        chain: chain.to_vec(),
    })
}

/// Whose prompt of Android's is open. **There's one place for all that the account asks for,** so two never stand at the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    /// A call of the rules here.
    Call(CallId),
    /// The removal of another computer. It keeps its place until the driver has asked whether the signature may be handed over.
    Removal(Correlation),
}

/// `phone_devices` with everything around it.
pub(crate) struct NewDevices {
    rules: Devices,
    /// The account that supplied the approval key's name.
    account: Option<String>,
    /// The name of this membership's approval key. `None` while the rules know of no account.
    key: Option<String>,
    /// What stands in its certificate.
    challenge: [u8; 32],
    /// The name of the second key, and what stands in its certificate.
    tap: Option<(String, [u8; 32])>,
    /// What the storage has kept for the rules, until the driver has spoken, too.
    own: Option<Own>,
    /// Asking for the deletion of the account.
    pub asker: Asker,
    /// The storage was asked for it. After a failure it isn't asked again before the next return to the front.
    is_asked: bool,
    /// What came before the rules knew the account, one of each kind.
    early: Vec<Event>,
    /// What the rules think about where the app is.
    is_front: bool,
    /// When the lists were asked for last.
    asked_at: Millis,
    /// What the driver wants signed, while the rules hear of it.
    message: Option<(CallId, Private<Vec<u8>>)>,
    /// Android's prompt is open for this.
    prompt: Option<Standing>,
    ids: Ids,
    /// The page that the person looks at shows the deletion.
    shows_deletion: bool,
    /// The card whose page is open, and the number of this opening.
    opening: Option<(CardId, PageNumber)>,
    /// New-device requests already opened on this visit to setup.
    setup_opened: BTreeSet<String>,
    setup_visit: Option<PageNumber>,
    /// An alert resolved to a request over setup; the page may arrive after pairing finishes.
    setup_alert: Option<CardId>,
    facts: AccountFacts,
    /// The page as the screen has it.
    taken: Option<AccountFacts>,
    revision: u64,
    /// What the bell has heard.
    told: Option<OfTheAccount>,
    /// The rows about computers that other devices have added. The rules here know nothing of them.
    additions: Vec<Row>,
    /// The service has said that there may be another one, and nobody has looked yet.
    additions_are_unread: bool,
}

fn of_devices(now: Time) -> phone_devices::Now {
    phone_devices::Now {
        steady: now.steady,
        real: now.real,
    }
}

impl NewDevices {
    pub fn new(seed: u64, now: Time) -> Self {
        let rules = Devices::new(of_devices(now));
        Self {
            facts: AccountFacts {
                section: rules.section(),
                card: None,
                deletion: None,
                asking: None,
                offers_deletion: false,
                arrival: None,
                approvals: rules.approvals(),
                setup_request: None,
                setup_visit: None,
            },
            rules,
            account: None,
            key: None,
            challenge: [0; 32],
            tap: None,
            own: None,
            asker: Asker::default(),
            is_asked: false,
            early: Vec::new(),
            is_front: false,
            asked_at: now.steady,
            message: None,
            prompt: None,
            ids: Ids::new(seed ^ OTHER_NUMBERS, now.now()),
            shows_deletion: false,
            opening: None,
            setup_opened: BTreeSet::new(),
            setup_visit: None,
            setup_alert: None,
            taken: None,
            revision: 0,
            told: None,
            additions: Vec::new(),
            additions_are_unread: false,
        }
    }

    /// Takes over these rows, and says whether they're others than before.
    pub fn additions_are(&mut self, rows: Vec<Row>, is_unread: bool) -> bool {
        if self.additions == rows && self.additions_are_unread == is_unread {
            return false;
        }
        (self.additions, self.additions_are_unread) = (rows, is_unread);
        self.look();
        true
    }

    fn section(&self) -> Section {
        let mut section = self.rules.section();
        let count = u32::try_from(self.additions.len()).unwrap_or(u32::MAX);
        section.rows.extend(self.additions.iter().cloned());
        section.count = section.count.saturating_add(count);
        section.nothing_waits &= self.additions.is_empty() && !self.additions_are_unread;
        section
    }

    /// Android's prompt is open, and it may have taken the app out of the front.
    pub fn is_asking(&self) -> bool {
        self.prompt.is_some()
    }

    /// The prompt is open for this from now on.
    pub fn stands(&mut self, what: Standing) {
        self.prompt = Some(what);
    }

    /// It isn't open for this any more. One for something else stays.
    pub fn is_free_of(&mut self, what: Standing) {
        self.prompt.take_if(|its| *its == what);
    }

    pub fn standing_removal(&self) -> Option<Correlation> {
        match self.prompt? {
            Standing::Removal(of) => Some(of),
            Standing::Call(_) => None,
        }
    }

    pub fn key_stands(&self) -> Key {
        self.facts.approvals.key
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let asker = self.asker.wake_at();
        self.rules.wake_at().into_iter().chain(asker).min()
    }

    /// Whether the phone belongs to an account by what these rules know, so that its approval key has a name.
    pub fn has_a_key_name(&self) -> bool {
        self.key.is_some()
    }

    /// The question that makes the approval key if there's none.
    fn ask_for_the_key(&self) -> Option<Ask> {
        Some(Ask::ApprovalKey {
            key: self.key.clone()?,
            challenge: self.challenge,
        })
    }

    /// What the storage has kept. `None` when it couldn't be read, or there was no account.
    pub fn found(&mut self, own: Option<Own>) {
        self.is_asked |= own.is_some();
        self.own = own;
    }

    /// The app is in front again, so what has failed is tried once more.
    pub fn tries_again(&mut self) {
        if self.key.is_none() && self.own.is_none() {
            self.is_asked = false;
        }
    }

    /// Keeps something for the moment in which the rules know the account. The newest of each kind is enough: a list of names
    /// replaces the last one, the driver has only one notice at a time, and only one page can be open.
    fn keeps(&mut self, event: Event) {
        let kind = std::mem::discriminant(&event);
        self.early
            .retain(|early| std::mem::discriminant(early) != kind);
        self.early.push(event);
    }

    /// Whether there's a page that the person can leave.
    fn has_a_page(&self) -> bool {
        let is_open = |event: &Event| matches!(event, Event::Open(_));
        self.facts.card.is_some() || self.facts.arrival.is_some() || self.early.iter().any(is_open)
    }

    /// Looks what the rules say now.
    pub fn look(&mut self) {
        let card = self.rules.page().map(|page| {
            let is_it = |(id, _): &(CardId, PageNumber)| *id == page.id;
            let number = match self.opening.take().filter(is_it) {
                Some((_, number)) => number,
                None => self.ids.next(),
            };
            self.opening = Some((page.id.clone(), number));
            (number, page)
        });
        if card.is_none() {
            self.opening = None;
        }
        let setup_request = self
            .rules
            .setup_request(|id| self.setup_opened.contains(&id.id))
            .map(|card| {
                let handle = self
                    .facts
                    .setup_request
                    .as_ref()
                    .filter(|old| old.card == *card)
                    .map_or_else(|| self.ids.next(), |old| old.handle);
                SetupRequest {
                    card: card.clone(),
                    handle,
                }
            });
        self.facts = AccountFacts {
            section: self.section(),
            card,
            deletion: self.rules.deletion(),
            asking: self.asker.page(),
            offers_deletion: self.asker.is_offered(),
            arrival: self.rules.arrival(),
            approvals: self.rules.approvals(),
            setup_request,
            setup_visit: self.setup_visit,
        };
    }

    /// Whether a deletion of the account waits.
    pub fn has_a_deletion(&self) -> bool {
        let deletion = self.facts.deletion.as_ref();
        deletion.is_some_and(|its| !matches!(its.stands, DeletionStands::Cancelled(_)))
    }

    pub fn has_news(&self) -> bool {
        // Before the rules know an account, there's nothing to say, except that somebody waits for them.
        let has_something = self.key.is_some() || self.facts.arrival.is_some();
        (has_something || self.taken.is_some()) && self.taken.as_ref() != Some(&self.facts)
    }

    pub fn take(&mut self) -> Batch {
        self.taken = Some(self.facts.clone());
        self.revision += 1;
        Batch {
            view: View::Account,
            revision: self.revision,
            content: Content::Account(Box::new(self.facts.clone())),
        }
    }

    pub fn start_over(&mut self) {
        self.taken = None;
    }

    pub fn forget_account(&mut self, seed: u64, now: Time) {
        let mut cleared = Self::new(seed, now);
        // A command already in flight must not name an opening in the next account.
        std::mem::swap(&mut self.ids, &mut cleared.ids);
        *self = cleared;
    }
}

impl Work {
    // What comes in

    /// Something for the rules, whoever it comes from.
    pub(crate) fn tell_devices(&mut self, event: Event, now: Time) {
        let needs_the_account = matches!(
            event,
            Event::Notice(_)
                | Event::Names(_)
                | Event::Connected
                | Event::Open(_)
                | Event::SetupReturned
        );
        if self.devices.key.is_none() && needs_the_account {
            self.devices.keeps(event);
            return;
        }
        let actions = self.devices.rules.handle(event, of_devices(now));
        for action in actions {
            if self.ending.is_some() {
                return;
            }
            self.does_for_devices(action, now);
        }
        self.devices.look();
    }

    /// The library wants something signed. Whether Android is asked is a matter of the rules.
    pub(crate) fn approval_is_wanted(
        &mut self,
        call: CallId,
        message: Private<Vec<u8>>,
        now: Time,
    ) {
        self.devices.message = Some((call, message));
        self.tell_devices(Event::AskedToSign(call), now);
        // The prompt has it by now, or nobody needs it.
        self.devices.message = None;
    }

    /// Close unsigned card answers only once the checked removal is being handed off.
    pub(crate) fn drops_what_isnt_signed(&mut self, now: Time) {
        self.tell_devices(Event::Close, now);
    }

    pub(crate) fn is_setting_up(&self) -> bool {
        self.devices.facts.approvals.is_setting_up || self.registrations_to_keep != 0
    }

    pub(crate) fn registration_was_kept(&mut self, result: Result<(), phone_store::Error>) {
        self.registrations_to_keep -= 1;
        self.removing.registration_was_kept(result.is_ok());
        if result.is_ok() {
            self.notices_online(self.ran);
            self.adding_online(self.ran);
        }
        if let Err(error) = result {
            self.look_at(&error);
        }
    }

    /// The name of this phone's approval key, whether or not there is one.
    pub(crate) fn approval_key(&self) -> Option<String> {
        self.devices.key.clone()
    }

    pub(crate) fn approval_account(&self) -> Option<&str> {
        self.devices.account.as_deref()
    }

    pub(crate) fn tap_key_name(&self) -> Option<&str> {
        self.devices.tap.as_ref().map(|(key, _)| key.as_str())
    }

    /// What the person does with it outside of the page of a card.
    pub(crate) fn on_account(&mut self, input: OnAccount, now: Time) {
        let event = match input {
            OnAccount::AlertTapped | OnAccount::SetupAlertTapped | OnAccount::AdditionTapped
                if self.is_leaving() =>
            {
                return;
            }
            OnAccount::AdditionTapped => return self.notices_hear(Heard::AlertTapped, now),
            OnAccount::AlertTapped => Event::AlertTapped,
            OnAccount::SetupAlertTapped => Event::SetupAlertTapped,
            OnAccount::SetupReturned { visit } => {
                if self.is_leaving()
                    || !self.membership.signed_in
                    || !self.membership.computers.is_empty()
                    || self.devices.setup_visit == Some(visit)
                {
                    return;
                }
                self.devices.setup_visit = Some(visit);
                // A request left on screen is still open on this visit.
                self.devices.setup_opened.retain(|id| {
                    self.devices
                        .opening
                        .as_ref()
                        .is_some_and(|(card, _)| card.id == *id)
                });
                Event::SetupReturned
            }
            OnAccount::LookAgain => Event::LookAgain,
            // It would be registered just when the account lets the phone go.
            OnAccount::SetUp if self.is_leaving() || self.phone_sheet_is_open() => return,
            OnAccount::SetUp => Event::SetUp,
            OnAccount::LeaveSetUp => Event::LeaveSetUp,
            OnAccount::CancelDeletion(id) => Event::CancelDeletion(id),
            OnAccount::Delete(input) => return self.on_deleting(input, now),
        };
        if matches!(event, Event::AlertTapped | Event::SetupAlertTapped) {
            // What was to be opened before it is passed by now.
            self.devices.setup_alert = None;
            self.devices
                .early
                .retain(|it| !matches!(it, Event::Open(_)));
        }
        self.tell_devices(event, now);
    }

    pub(crate) fn setup_card(&self, handle: PageNumber) -> Option<CardId> {
        let request = self.devices.facts.setup_request.as_ref()?;
        (request.handle == handle && !self.is_leaving() && self.membership.signed_in)
            .then(|| request.card.clone())
    }

    /// Count only a request that navigation actually opened, not one offered behind a prompt.
    pub(crate) fn remember_setup_card(&mut self, card: &CardId, from_setup: bool) {
        if card.kind != Kind::Device
            || self
                .devices
                .opening
                .as_ref()
                .is_none_or(|(id, _)| id != card)
        {
            return;
        }
        let from_alert = self
            .devices
            .setup_alert
            .take_if(|id| *id == *card)
            .is_some();
        if (from_setup || from_alert) && self.devices.setup_opened.insert(card.id.clone()) {
            self.devices.look();
        }
    }

    /// What the person does on the page of a card. An input for another opening than the present one was made on what the screen
    /// still showed, and does nothing.
    pub(crate) fn on_card(&mut self, page: PageNumber, input: OnCard, now: Time) {
        let opening = self.devices.opening.as_ref();
        if opening.is_none_or(|(_, number)| *number != page) {
            return;
        }
        let event = match input {
            OnCard::Tap(tap) => Event::Tap(tap),
            OnCard::CloseField => Event::CloseField,
            OnCard::Typed(version, text) => Event::Typed(version, text),
            OnCard::Confirm(version) => Event::Confirm(version),
        };
        self.tell_devices(event, now);
    }

    /// The person looks at another page now.
    pub(crate) fn devices_see_the_view(&mut self, view: &View, now: Time) {
        if *view != View::Account {
            self.devices.setup_alert = None;
        }
        if *view != View::Account && self.devices.has_a_page() {
            self.devices
                .early
                .retain(|it| !matches!(it, Event::Open(_)));
            self.tell_devices(Event::Close, now);
        }
        if *view != View::Account && self.devices.facts.asking.is_some() {
            self.tell_asking(phone_deletion::Event::Leave, now);
        }
        self.deletion_sees_the_view(now);
        if *view == View::Bell {
            self.tell_devices(Event::BellOpened, now);
        }
    }

    pub(crate) fn deletion_sees_the_view(&mut self, now: Time) {
        // The setup page takes the bell's place before the first pairing.
        let shows = matches!(self.view, View::Bell | View::Account)
            || (self.view == View::Home
                && self.membership.signed_in
                && self.membership.computers.is_empty());
        let was_shown = std::mem::replace(&mut self.devices.shows_deletion, shows);
        let deletion = self.devices.facts.deletion.as_ref();
        let is_over =
            deletion.is_some_and(|its| matches!(its.stands, DeletionStands::Cancelled(_)));
        // From the bell to the page and back, the person goes on reading how it has ended.
        if is_over && !(shows && was_shown) {
            self.tell_devices(Event::DeletionSeen, now);
        }
    }

    // What the rules want done

    fn does_for_devices(&mut self, action: Action, now: Time) {
        if let Action::Read(_) = action {
            self.devices.asked_at = now.steady;
        }
        match action {
            action @ (Action::Read(_)
            | Action::Renew
            | Action::Register(..)
            | Action::Answer(_)
            | Action::GiveSignature(..)
            | Action::CancelDeletion(_)
            | Action::Confirm(_)) => self.order(Order::Devices(action)),
            Action::Abandon(call) => {
                self.take_back_all(|asked| *asked == AskedFor::ApprovalKey(call));
                self.order(Order::Devices(action));
            }
            Action::LookAtKey => {
                if let Some(key) = self.devices.key.clone() {
                    self.ask_for(AskedFor::LookAtApprovalKey, Ask::LookAtApprovalKey(key));
                }
            }
            Action::MakeKey(call) => {
                if let Some(ask) = self.devices.ask_for_the_key() {
                    self.ask_for(AskedFor::ApprovalKey(call), ask);
                }
            }
            Action::OpenPrompt(call, what) => self.opens_the_prompt(call, what, now),
            Action::ClosePrompt(call) => {
                self.devices.is_free_of(Standing::Call(call));
                self.take_back_all(|asked| *asked == AskedFor::Approval(call));
            }
            Action::KeepRegistration(registration) => {
                self.registrations_to_keep += 1;
                self.removing.keeps_registration(&registration);
                self.job(Job::KeepRegistration(registration));
            }
            Action::RemovalKeyed(correlation, end) => self.removal_keyed(correlation, end),
            Action::ForgetRegistration => {
                self.removing.registration_is_gone();
                self.job(Job::ForgetRegistration);
            }
            Action::KeepDeletion(kept) => self.job(Job::KeepDeletion(kept)),
            Action::ForgetKey => {
                self.removing.registration_is_gone();
                self.job(Job::ForgetRegistration);
                if let Some(key) = self.devices.key.clone() {
                    self.ask_for(AskedFor::KeyToDelete(key.clone()), Ask::DeleteKey(key));
                }
                self.doing(Doing::second_key_goes);
            }
            Action::Show(place) => {
                if let Place::SetupRequest(id) = &place {
                    self.devices.setup_alert = Some(id.clone());
                }
                self.shared.show_place(place);
            }
            // An alert that has come since the lists were asked for may be about something that they don't have yet.
            Action::ClearAlerts => self.job(Job::FindAlertsOfTheAccount(self.devices.asked_at)),
            Action::AccountEnded(reason) => match reason {
                TerminalReason::DeviceRemoved => {
                    self.account_has_ended(AccountEnd::DeviceRemoved, now);
                }
                TerminalReason::AccountDeleted => {
                    self.account_has_ended(AccountEnd::AccountDeleted, now);
                }
                // The phone still belongs to its account. What the person has to do comes from the driver, as `AccountTrouble`.
                _ => self.note(Note::AccountRefuses),
            },
        }
    }

    fn opens_the_prompt(&mut self, call: CallId, what: PromptFor, now: Time) {
        let message = self.devices.message.take_if(|(its, _)| *its == call);
        let Some(((_, Private(message)), key)) = message.zip(self.devices.key.clone()) else {
            // It can't be: the rules open one only when they hear that the library asks. Nobody may wait for it for ever.
            return self.prompt_has_ended(call, Err(SignerError::Failed), now);
        };
        if self.devices.is_asking() {
            // The person has just been asked for something else, and this one can be pressed again.
            return self.prompt_has_ended(call, Err(SignerError::Cancelled), now);
        }
        self.devices.stands(Standing::Call(call));
        let what = Prompt::Account(what);
        let ask = Ask::SignApproval {
            key,
            what,
            words: None,
            message,
        };
        self.ask_for(AskedFor::Approval(call), ask);
    }

    fn prompt_has_ended(&mut self, call: CallId, end: Result<Vec<u8>, SignerError>, now: Time) {
        let awaiting_return = end.is_ok()
            && !self.is_in_front()
            && self
                .devices
                .rules
                .removal_waiting_for(call)
                .is_some_and(|visit| self.waits_for_setup_return(visit, call));
        if !awaiting_return {
            self.devices.is_free_of(Standing::Call(call));
        }
        self.tell_devices(Event::Signed(call, Private(end)), now);
    }

    // What Android answers

    pub(crate) fn prompt_was_answered(&mut self, call: CallId, answer: Answer, now: Time) {
        if answer == Answer::Gone {
            self.doing(|doing| doing.approval_key_is_gone(now.now()));
        }
        self.prompt_has_ended(call, signed(answer), now);
    }

    /// The page of a card or that of the permissions wants these bytes signed.
    pub(crate) fn has_a_yes_signed(
        &mut self,
        number: SignFor,
        what: Prompt,
        words: Option<Box<approval_words::CheckWords>>,
        message: Vec<u8>,
        now: Time,
    ) {
        match self.devices.key.clone() {
            Some(key) => {
                let ask = Ask::SignApproval {
                    key,
                    what,
                    words,
                    message,
                };
                self.ask_for(AskedFor::YesSignature(number), ask);
            }
            // The phone has just left its account, and the page mustn't wait for ever.
            None => {
                let end = SignEnd::NotPossible(NoCheck::Other);
                let now = now.now();
                self.doing(|doing| doing.signed(number, end, now.steady, now));
            }
        }
    }

    /// Android says what there is of the key that signs approvals.
    pub(crate) fn approval_key_is(&mut self, answer: &Answer, now: Time) {
        let said = match answer {
            Answer::ApprovalKey(ApprovalKeyIs::There { key, chain }) => {
                let key = own_key(key, chain).map(Box::new);
                key.map_or(KeySaid::Failed, KeySaid::There)
            }
            Answer::ApprovalKey(ApprovalKeyIs::NoScreenLock) => KeySaid::NoScreenLock,
            Answer::ApprovalKey(ApprovalKeyIs::NoFinger) => KeySaid::NoFinger,
            Answer::ApprovalKey(ApprovalKeyIs::NoSensor) => KeySaid::NoSensor,
            _ => KeySaid::Failed,
        };
        self.doing(|doing| doing.approval_key_is(said, now.now()));
    }

    /// The part that signs approvals needs the key. The question is the one with which it's set up for new devices, because there's
    /// only one key.
    pub(crate) fn asks_for_the_approval_key(&mut self, now: Time) {
        match self.devices.ask_for_the_key() {
            Some(ask) => self.ask_for(AskedFor::KeyForCards, ask),
            None => self.doing(|doing| doing.approval_key_is(KeySaid::Failed, now.now())),
        }
    }

    // The second key, which asks nobody

    /// It's written down that Android may have one from now on, or it couldn't be. Then none is made: nobody would ever delete it.
    pub(crate) fn makes_the_second_key(&mut self, is_noted: bool) {
        let is_wanted = (self.doing.as_ref()).is_some_and(Doing::second_key_is_wanted);
        if !is_wanted {
            return;
        }
        match self.devices.tap.clone().filter(|_| is_noted) {
            Some((key, challenge)) => {
                self.ask_for(AskedFor::TapKey, Ask::TapKey { key, challenge });
            }
            None => self.doing(|doing| doing.second_key_was_made(None)),
        }
    }

    pub(crate) fn second_key_was_made(&mut self, answer: &Answer) {
        let made = match answer {
            Answer::ApprovalKey(ApprovalKeyIs::There { key, chain }) => own_key(key, chain),
            _ => None,
        };
        self.doing(|doing| doing.second_key_was_made(made));
    }

    /// The new key shows with this that the phone has it. No card is on the screen for it, and the person has pressed nothing.
    pub(crate) fn signs_the_statement(&mut self, message: Vec<u8>) {
        match self.devices.tap.clone() {
            Some((key, _)) => {
                self.ask_for(AskedFor::TapKeyStatement, Ask::SignByTap { key, message });
            }
            None => self.doing(|doing| doing.second_key_has_signed(None)),
        }
    }

    /// Nobody may use what the first key has signed for it any more, so that goes before Android is asked.
    pub(crate) fn deletes_the_second_key(&mut self) {
        self.job(Job::MayHaveATapKey);
        match self.devices.tap.clone() {
            Some((key, _)) => self.ask_for(AskedFor::TapKeyToDelete, Ask::DeleteKey(key)),
            None => self.doing(Doing::second_key_was_deleted),
        }
    }

    /// When it's still there, its line stays, and so the key goes when the phone leaves its account, or gives way to the next one.
    pub(crate) fn second_key_was_deleted(&mut self, answer: &Answer) {
        if matches!(answer, Answer::Deleted | Answer::Gone) {
            self.job(Job::ForgetTapKey);
        }
        self.doing(Doing::second_key_was_deleted);
    }

    /// The page of a card wants a single everyday permission signed.
    pub(crate) fn signs_by_tap(&mut self, number: SignId, message: Vec<u8>, now: Time) {
        match self.devices.tap.clone() {
            Some((key, _)) => {
                self.ask_for(
                    AskedFor::SignatureByTap(number),
                    Ask::SignByTap { key, message },
                );
            }
            None => {
                let end = SignEnd::NotPossible(NoCheck::Other);
                self.doing(|doing| doing.signed_by_tap(number, end, now.now()));
            }
        }
    }

    pub(crate) fn approval_key_was_looked_at(&mut self, answer: &Answer, now: Time) {
        let look = match answer {
            // A key that can't be read says nothing about whether it's there.
            Answer::ApprovalKey(ApprovalKeyIs::There { key, .. }) => {
                public_key(key).map_or(KeyLook::NotKnown, KeyLook::There)
            }
            Answer::ApprovalKey(ApprovalKeyIs::Missing) | Answer::Gone => KeyLook::Gone,
            Answer::ApprovalKey(ApprovalKeyIs::NoScreenLock) => KeyLook::NoScreenLock,
            Answer::ApprovalKey(ApprovalKeyIs::NoFinger) => KeyLook::NoFinger,
            Answer::ApprovalKey(ApprovalKeyIs::NoSensor) => KeyLook::NoSensor,
            _ => KeyLook::NotKnown,
        };
        self.tell_devices(Event::KeyLooked(look), now);
    }

    pub(crate) fn approval_key_was_made(&mut self, call: CallId, answer: &Answer, now: Time) {
        let made = match answer {
            Answer::ApprovalKey(ApprovalKeyIs::There { key, .. }) => {
                public_key(key).ok_or(NoKey::Failed)
            }
            Answer::ApprovalKey(ApprovalKeyIs::NoScreenLock) => Err(NoKey::NoScreenLock),
            Answer::ApprovalKey(ApprovalKeyIs::NoFinger) => Err(NoKey::NoFinger),
            Answer::ApprovalKey(ApprovalKeyIs::NoSensor) => Err(NoKey::NoSensor),
            Answer::Cancelled => Err(NoKey::Stopped),
            _ => Err(NoKey::Failed),
        };
        self.tell_devices(Event::KeyMade(call, made), now);
    }

    // After each message

    /// Brings the rules in line with everything else, and the bell with the rules. Says whether the pages have something new.
    pub(crate) fn look_at_devices(&mut self, has_joined: bool, now: Time) -> bool {
        if self.ending.is_some() {
            return false;
        }
        if has_joined && self.devices.key.is_none() {
            if let Some(own) = self.devices.own.take() {
                let member = own.member;
                self.devices.account.clone_from(&own.account);
                self.removing
                    .found_registration(member.registration.as_ref());
                if let Some(account) = own.account {
                    self.asking_begins(account, own.asking, now);
                }
                self.devices.key = Some(approval_key_of(&member.own_device));
                let challenge = approval_challenge_of(&member.own_device);
                self.devices.challenge = challenge.unwrap_or_default();
                let tap = tap_challenge_of(&member.own_device);
                self.devices.tap = tap.map(|its| (tap_key_of(&member.own_device), its));
                self.tell_devices(Event::SignedIn(member), now);
                for event in std::mem::take(&mut self.devices.early) {
                    self.tell_devices(event, now);
                }
            } else if !std::mem::replace(&mut self.devices.is_asked, true) {
                self.job(Job::Member);
            }
        } else if !has_joined && self.devices.key.is_some() {
            self.devices.setup_opened.clear();
            self.devices.setup_visit = None;
            self.devices.setup_alert = None;
            self.tell_devices(Event::SignedOut, now);
            self.devices.account = None;
            self.devices.key = None;
            self.devices.tap = None;
            self.devices.is_asked = false;
            self.devices.asker = Asker::default();
            self.devices.look();
        }
        self.look_at_asking(now);
        let is_front = self.counts_as_front() || self.devices.is_asking();
        if self.devices.is_front != is_front {
            self.devices.is_front = is_front;
            let event = if is_front { Event::Front } else { Event::Back };
            self.tell_devices(event, now);
        }
        if self.meeting.is_none() {
            return false;
        }
        let section = &self.devices.facts.section;
        let account = OfTheAccount {
            waiting: section.count,
            nothing_waits: section.nothing_waits,
        };
        let is_news = self.devices.told != Some(account);
        if is_news {
            self.devices.told = Some(account);
            self.input(Input::Account(account), now);
        }
        is_news
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::{approval_challenge_of, tap_challenge_of};

    /// A computer compares the challenge in the key's certificate with its own. The recording has the right one.
    #[test]
    fn the_challenge_is_the_recorded_one() {
        let recorded = include_str!("../../phone-wire/fixtures/android-approval-key-v1/cases.json");
        let recorded: Value = serde_json::from_str(recorded).unwrap();
        let key = recorded["phone_static_key_hex"].as_str().unwrap();
        let challenge = approval_challenge_of(key).unwrap();
        let digits: String = challenge.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(recorded["challenge"], digits);
        // The second key's stands in the recording of its own calls.
        let recorded = phone_signed_fakes::sample("tap-key-v1/cases.json");
        let key = recorded["phone_static_key_hex"].as_str().unwrap();
        let challenge = tap_challenge_of(key).unwrap();
        let digits: String = challenge.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(recorded["challenge"], digits);
        assert_eq!(approval_challenge_of("ab"), None);
        assert_eq!(approval_challenge_of(&"x".repeat(64)), None);
    }
}
