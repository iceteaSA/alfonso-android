//! The third part of the work loop, beside [`Meeting`](crate::meeting::Meeting) and [`Doing`](crate::doing::Doing): signing in, joining
//! the account, pairing, removing a computer, signing out, and the keys with which the phone proves that it runs the genuine app.
//!
//! `phone_join` decides about signing in and pairing. It's there from the driver's first word until the end of the core. In a phone
//! that has been signed in for a year it's [`Done`](Page::Done) and costs nothing.
//!
//! # Who gets which action
//!
//! [`do_next`](Entrance::do_next) is the only place that says so, and it names all of them.
//!
//! | Action of `phone_join` | Goes to |
//! |---|---|
//! | `Keep`, `Forget` | the storage. **Whatever stands behind it waits until it's written:** as soon as the browser opens, Android may end the app. When it can't be written, the others go on all the same, and the page says that the storage is full |
//! | `NoteUsed` | the storage, and nobody waits |
//! | `Ask` | Android, as a question |
//! | `KeepAddress` | the storage, and nobody waits. The page shows it when the phone belongs to that account |
//! | `KeepName` | the storage, and nobody waits; and the driver, as [`Order::Named`] |
//! | `ConnectAnew` | the keeper, by way of `Meeting` |
//! | all others | the driver, as [`Order::Joining`] |
//!
//! # What is on the storage before what
//!
//! | Before | is there |
//! |---|---|
//! | the browser opens, or the person looks for the mail | the open sign-in, sealed |
//! | the yes to a pairing reaches the driver | that it was given |
//! | Android makes a key | its name (the driver's matter) |
//! | anything of the old account is deleted | the new, empty `sent.db` |
//!
//! `leaving` has removing and signing out, `keys` the keys of the proof, `said` the types for the screens.

mod keys;
mod leaving;
mod said;

use std::collections::VecDeque;

use chat_outbox::FileId;
use phone_commands::PressId;
use phone_devices::CallId;
use phone_devices::account_removal::Correlation;
use phone_join::{
    Account, Action, AskId, ConfirmResult, Event, Found, Joining, Looked, Page, PairingId,
    PairingResult, Record,
};
use phone_merge::AccountMembers;
use phone_views::{ComputerKey, Millis, names_among};
use phone_wire::{ProofState, read_own_proof};

use crate::app::{AccountComputers, AccountRow};
use crate::clock::Time;
use crate::doing::SignFor;
use crate::driver::{AccountComputer, AccountTrouble, Order, ProofNumber, SessionId};
use crate::kotlin::{Answer, Ask};
use crate::storing::Job;
use crate::work::Work;

pub(crate) use leaving::{Ending, LeavingNow, Pairing, StillOpen, signed_out};
pub use said::{
    Beginning, Leaves, LeavingFacts, LeavingStep, LostAnswer, LostChange, LostDraft, LostMessage,
    LostNotes, LostPost, OnJoining, OnLeaving, SignedOut, WhySignedOut, WouldBeLost,
};

/// An open sign-in is kept for so long at most. The record says itself when it's over; this only sees that none stays for ever.
const RECORD_IS_KEPT: Millis = 3_600_000;

/// `phone_join` with everything around it.
#[derive(Default)]
pub(crate) struct Entrance {
    /// `None` until the driver has said how the phone stands with its account.
    machine: Option<Joining>,
    /// What the last core has kept, for the start of the machine.
    record: Option<Record>,
    /// What the machine wants done, in its order.
    todo: VecDeque<Action>,
    /// A record is on its way to the storage, and everything else waits.
    is_writing: bool,
    /// The computer of the last pairing.
    newcomer: Option<Newcomer>,
    /// Android doesn't let the app connect to devices in the network at home.
    is_kept_from_home: bool,
    /// The computers of the account that aren't paired. `None` until the account has sent its list.
    account: Option<Vec<AccountComputer>>,
    pub(crate) account_members: AccountMembers,
    /// The whole fingerprint by which the computers name this phone.
    fingerprint: Option<String>,
    /// The computers of the account, the fingerprint or the paired computers have changed since the page got its rows.
    account_is_new: bool,
}

/// The computer of a pairing. The phone waits for its first session, because only there it says what it makes of the phone's proof.
struct Newcomer {
    pairing: PairingId,
    computer: ComputerKey,
    /// The pairing has succeeded.
    is_paired: bool,
    /// What is said in this session doesn't count: it began before the pairing, or without the proof.
    ignored: Option<SessionId>,
    /// There was a second connection already. It's made once for each pairing.
    has_reconnected: bool,
}

/// Who gets an action.
enum Next {
    Store(Job),
    /// The same, and whatever comes behind it waits until it's written.
    StoreFirst(Job),
    Android(AskId, phone_join::Ask),
    Keeper(PairingId),
    /// The phone is called this now.
    Name(String),
    Driver(Action),
}

fn of_joining(now: Time) -> phone_join::Now {
    phone_join::Now {
        steady: now.steady,
        real: now.real,
    }
}

impl Entrance {
    pub fn found(&mut self, record: Option<Record>) {
        self.record = record;
    }

    pub fn is_there(&self) -> bool {
        self.machine.is_some()
    }

    pub fn has_joined(&self) -> bool {
        self.machine.as_ref().is_some_and(Joining::has_joined)
    }

    pub fn can_leave(&self) -> bool {
        self.machine.as_ref().is_some_and(Joining::can_leave)
    }

    pub fn is_known_as(&mut self, fingerprint: Option<&str>) {
        self.fingerprint = fingerprint.map(str::to_owned);
        self.account_is_new = true;
    }

    /// The account has these computers that aren't paired.
    pub fn has_in_its_account(&mut self, computers: Vec<AccountComputer>) {
        let members = computers.iter().filter_map(|its| {
            Some((
                crate::doing::vault_of(&its.key)?.into(),
                its.name.as_str().into(),
            ))
        });
        let mut members: Vec<_> = members.collect();
        members.sort_unstable();
        if members.as_slice() != self.account_members.as_ref() {
            self.account_members = members.into();
        }
        self.account = Some(computers);
        self.account_is_new = true;
    }

    /// What the account's list calls a computer that isn't paired.
    pub fn name_of(&self, computer: &ComputerKey) -> Option<String> {
        let mut listed = self.account.iter().flatten();
        let its = listed.find(|its| its.key == *computer)?;
        Some(its.name.clone())
    }

    /// The same list as the page shows it. `paired` are the computers that this phone is paired with.
    fn account_computers(&self, paired: &[(ComputerKey, String)]) -> Option<AccountComputers> {
        // The driver leaves out the paired ones, and it may have heard of the last one a moment later than the page.
        let is_new = |its: &&AccountComputer| paired.iter().all(|(key, _)| *key != its.key);
        let new: Vec<_> = self.account.as_ref()?.iter().filter(is_new).collect();
        let named = new.iter().map(|its| (its.key.clone(), its.name.clone()));
        let all: Vec<_> = named.chain(paired.iter().cloned()).collect();
        let row = |(its, name): (&AccountComputer, _)| AccountRow {
            key: its.key.clone(),
            name,
            is_online: its.is_online,
            command: (self.fingerprint.as_ref()).map(|phone| command_for(&its.fingerprint, phone)),
        };
        Some(AccountComputers {
            rows: (new.into_iter().zip(names_among(&all))).map(row).collect(),
            can_confirm: all.len() > 1,
        })
    }

    /// A pairing runs, up to the first session with the computer, or several at once.
    pub fn is_pairing(&self) -> bool {
        self.machine.as_ref().is_some_and(Joining::is_pairing)
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.machine.as_ref().and_then(Joining::wake_at)
    }

    /// What the page shows. `None` while there's nothing to show.
    fn page(&self) -> Option<Page> {
        let page = self.machine.as_ref()?.page();
        Some(page).filter(|page| *page != Page::Done)
    }

    /// The next action, for whoever has to do it.
    fn do_next(&mut self, now: Time) -> Option<Next> {
        if self.is_writing {
            return None;
        }
        Some(match self.todo.pop_front()? {
            Action::Keep(record) => {
                let good_until = now.real.saturating_add(RECORD_IS_KEPT);
                Next::StoreFirst(Job::KeepSignIn(record, good_until))
            }
            Action::Forget => Next::StoreFirst(Job::ForgetSignIn),
            Action::KeepAddress {
                account_id,
                address,
            } => Next::Store(Job::KeepAddress(account_id, address)),
            Action::NoteUsed(digest) => Next::Store(Job::UseCode(digest.0, now.real)),
            Action::Ask(number, ask) => Next::Android(number, ask),
            Action::ConnectAnew(pairing) => Next::Keeper(pairing),
            Action::KeepName(name) => Next::Name(name),
            action @ (Action::Send(_)
            | Action::Join { .. }
            | Action::AskAgain { .. }
            | Action::Withdraw(_)
            | Action::LookAt(..)
            | Action::Pair { .. }
            | Action::Confirm { .. }
            | Action::LookAgain(..)
            | Action::ListenForOffers(_)
            | Action::AnswerOffer(..)
            | Action::DropOffer(_)
            | Action::CancelPairing(_)
            | Action::AnswerPairing(..)) => Next::Driver(action),
        })
    }
}

impl Work {
    pub(crate) fn joining_uses_language(&mut self) {
        if let Some(machine) = &mut self.entrance.machine {
            machine.set_language(Some(self.app_language));
        }
    }
    /// The driver has said how the phone stands. From here on the person can sign in and pair.
    pub(crate) fn joining_begins(&mut self, account: Account, now: Time) {
        let found = Found {
            record: self.entrance.record.take(),
            account,
            phone_name: self.phone_name.clone(),
        };
        let (mut machine, actions) = Joining::start(found, of_joining(now));
        machine.set_language(Some(self.app_language));
        self.entrance.machine = Some(machine);
        self.entrance.todo.extend(actions);
        self.do_what_joining_wants(now);
        if self.is_in_front() {
            self.tell_joining(Event::Front, now);
        }
        // What the person has done meanwhile, and the return from the browser that has started the app.
        for (command, given) in std::mem::take(&mut self.waiting) {
            self.command(command, given, now);
        }
    }

    /// An event for `phone_join`, whoever it comes from.
    pub(crate) fn tell_joining(&mut self, event: Event, now: Time) {
        if let Some(machine) = &mut self.entrance.machine {
            machine.set_language(Some(self.app_language));
            let actions = machine.handle(event, of_joining(now));
            self.entrance.todo.extend(actions);
            self.do_what_joining_wants(now);
        }
    }

    fn do_what_joining_wants(&mut self, now: Time) {
        while let Some(next) = self.entrance.do_next(now) {
            match next {
                Next::Store(job) => self.job(job),
                Next::StoreFirst(job) => {
                    self.entrance.is_writing = true;
                    self.job(job);
                }
                Next::Android(number, ask) => {
                    self.ask_for(AskedFor::SignIn(number), Ask::SignIn(ask));
                }
                Next::Keeper(pairing) => self.connects_anew(pairing, now),
                Next::Name(name) => {
                    self.phone_name.clone_from(&name);
                    self.job(Job::KeepPreferredPhoneName(name.clone()));
                    // Before whatever the person does next, so the account gets what stands on the page.
                    self.order(Order::Named(name));
                }
                Next::Driver(action) => {
                    if matches!(action, Action::Join { .. }) {
                        self.uncertain_leave = false;
                    }
                    self.order(Order::Joining(action));
                }
            }
        }
    }

    /// The storage has kept the open sign-in, or has failed. What waited behind it goes on in any case: a sign-in that would be
    /// lost with the app is better than none.
    pub(crate) fn sign_in_was_kept(&mut self, now: Time) {
        self.entrance.is_writing = false;
        self.do_what_joining_wants(now);
    }

    // What the driver tells

    pub(crate) fn hears_of_joining(&mut self, event: Event, now: Time) {
        let has_joined = matches!(event, Event::Joined(_));
        let event = match event {
            // The driver can't know whether Android keeps the app from the network at home.
            Event::PairingEnded(
                pairing,
                PairingResult::NoNetworkPath {
                    account_reached, ..
                },
            ) => {
                let result = PairingResult::NoNetworkPath {
                    local_network_allowed: !self.entrance.is_kept_from_home,
                    account_reached,
                };
                Event::PairingEnded(pairing, result)
            }
            Event::PairingEnded(pairing, PairingResult::Paired | PairingResult::Proved)
            | Event::ConfirmingEnded(pairing, ConfirmResult::Paired)
            | Event::LookedAgain(pairing, Looked::Paired) => {
                self.has_paired(pairing);
                event
            }
            Event::ListThere => {
                // This list was signed with the right key.
                let trouble = &mut self.page.change().account_trouble;
                *trouble = trouble.filter(|its| *its != AccountTrouble::OtherKey);
                event
            }
            event => event,
        };
        self.tell_joining(event, now);
        if has_joined {
            if self.page.change().own_name.is_none() {
                self.knows_own_name(self.phone_name.clone());
            }
            // The phone has keys of its own by now, and computers name it by them.
            self.job(Job::OwnDevice);
        }
    }

    /// Keeps the phone's name for app restarts before the service sends its device list again.
    pub(crate) fn knows_own_name(&mut self, name: String) {
        if self.page.change().own_name.as_ref() != Some(&name) {
            self.page.change().own_name = Some(name.clone());
            self.job(Job::KeepPhoneName(name));
        }
    }

    /// The account or the paired computers are others now, and not because of what `phone_join` itself has told.
    pub(crate) fn joining_hears_of_the_membership(&mut self, now: Time) {
        let any = !self.membership.computers.is_empty();
        if !self.membership.signed_in && self.entrance.has_joined() {
            self.tell_joining(Event::SignedOut(None), now);
        }
        self.tell_joining(Event::Computers { any }, now);
        self.entrance.account_is_new = true;
        // While the pairing still runs, it isn't among them yet.
        let computers = &self.membership.computers;
        self.entrance.newcomer.take_if(|its| {
            its.is_paired
                && computers
                    .iter()
                    .all(|computer| computer.key != its.computer)
        });
    }

    pub(crate) fn may_use_the_home_network(&mut self, may: bool) {
        self.entrance.is_kept_from_home = !may;
    }

    // The first session after a pairing

    pub(crate) fn pairs_with(&mut self, pairing: PairingId, computer: ComputerKey) {
        self.entrance.newcomer = Some(Newcomer {
            pairing,
            computer,
            is_paired: false,
            ignored: None,
            has_reconnected: false,
        });
    }

    /// Only sessions that begin from now on say something about this pairing.
    fn has_paired(&mut self, pairing: PairingId) {
        if let Some(newcomer) = &mut self.entrance.newcomer
            && newcomer.pairing == pairing
        {
            newcomer.is_paired = true;
            let meeting = self.meeting.as_ref();
            newcomer.ignored = meeting.and_then(|its| its.session_with(&newcomer.computer));
        }
    }

    fn connects_anew(&mut self, pairing: PairingId, now: Time) {
        if let Some(newcomer) = &self.entrance.newcomer
            && newcomer.pairing == pairing
            && let Some(meeting) = &mut self.meeting
        {
            meeting.connect_anew(&newcomer.computer, now.now());
        }
    }

    /// Computers have said what they make of the phone's proof. It's read once in each session anyway.
    pub(crate) fn hears_of_the_proof(&mut self, now: Time) {
        let meeting = self.meeting.as_mut();
        for said in meeting.map(|its| its.take_own_proofs()).unwrap_or_default() {
            let Ok(proof) = read_own_proof(&said.body) else {
                continue;
            };
            let meaning = meaning_of(&proof);
            self.proofs.insert(said.computer.clone(), meaning);
            let Some(newcomer) = &mut self.entrance.newcomer else {
                continue;
            };
            let counts = newcomer.is_paired && newcomer.ignored != Some(said.session);
            if !counts || newcomer.computer != said.computer {
                continue;
            }
            let pairing = newcomer.pairing;
            // The computer trusts the phone, but this session began without a valid signature, and an approval in it would be
            // refused. A new connection puts that right.
            let is_unproven =
                proof.state == ProofState::Accepted && proof.session_proven == Some(false);
            if is_unproven && !std::mem::replace(&mut newcomer.has_reconnected, true) {
                newcomer.ignored = Some(said.session);
                self.connects_anew(pairing, now);
                continue;
            }
            self.tell_joining(Event::ProofRead(pairing, meaning), now);
        }
    }

    // After each message

    /// Brings everything else in line with what `phone_join` says now.
    pub(crate) fn look_at_joining(&mut self, now: Time) {
        let page = self.entrance.page();
        if self.page.change().joining != page {
            self.page.change().joining = page;
        }
        if std::mem::take(&mut self.entrance.account_is_new) {
            let paired = self.membership.computers.iter();
            let paired: Vec<_> = paired
                .map(|its| (its.key.clone(), its.name.clone()))
                .collect();
            let facts = self.page.change();
            facts.account_computers = self.entrance.account_computers(&paired);
            facts.own_device.clone_from(&self.entrance.fingerprint);
        }
        let machine = self.entrance.machine.as_ref();
        let facts = self.page.change();
        facts.offer = machine.and_then(Joining::offer);
        let unfinished = machine.map(Joining::unfinished).unwrap_or_default();
        if facts.unfinished != unfinished {
            facts.unfinished = unfinished.to_vec();
        }
        let has_joined = self.entrance.has_joined();
        if let Some(meeting) = &mut self.meeting {
            meeting.has_joined(has_joined, now.now());
        }
        let machine = self.entrance.machine.as_ref();
        let open = machine.and_then(Joining::open_ask);
        self.take_back_all(|asked| match asked {
            AskedFor::SignIn(number) => Some(*number) != open,
            _ => false,
        });
    }
}

/// What a person runs on another computer, so that it adds this phone to the first one.
///
/// **No name stands in it.** A name is only the word of the account's service, and bash, fish and PowerShell each read quotation marks in
/// their own way, so a part of it could run as a command. The other computer says both names before it shows a code.
fn command_for(computer: &str, phone: &str) -> String {
    format!("ck callosum remote-pair add {computer} {phone}")
}

fn meaning_of(proof: &phone_wire::OwnProof) -> phone_join::Proof {
    use phone_join::{Proof, ProofReason};
    let reason = proof.reason.as_ref().map(|reason| reason.as_str());
    match &proof.state {
        ProofState::Accepted => Proof::Accepted,
        // It has a proof and tries again by itself. There is only one thing that it can lack.
        ProofState::Waiting => Proof::NotAccepted(ProofReason::ListTooOld),
        ProofState::Withdrawn | ProofState::Refused => {
            Proof::NotAccepted(ProofReason::from_words(proof.state.as_str(), reason))
        }
        // Pairing once more helps here as it does when the proof doesn't fit, and that's what this reason says.
        ProofState::NoProof => Proof::NotAccepted(ProofReason::Invalid),
        ProofState::Other(_) => Proof::NotAccepted(ProofReason::Other),
    }
}

/// Android's answer to a step of signing in. Any other answer means that it can't do it.
pub(crate) fn step_of(answer: Answer) -> phone_join::AndroidAnswer {
    match answer {
        Answer::SignIn(answer) => answer,
        _ => phone_join::AndroidAnswer::NotAvailable,
    }
}

/// What an open question to Android is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AskedFor {
    /// The key of the store.
    Keys,
    /// A new key for the file with what alerts need, to be wrapped.
    AlertsKey,
    /// The present key of that file, to be opened.
    AlertsKeyToOpen,
    /// A check of the person, for an approval.
    Check,
    /// The same, for a run of a command.
    CheckToRun(PressId),
    /// A step of signing in.
    SignIn(AskId),
    /// The same, once more, to ask for the deletion of the account. Its number has nothing to do with those of the first one.
    SignInToDelete(AskId),
    /// A signature, for the driver.
    Signature(ProofNumber),
    /// A new key with this name, for the driver.
    NewKey(ProofNumber, String),
    /// The end of this key.
    KeyToDelete(String),
    /// A smaller one of this photo.
    Smaller(FileId),
    /// Whether the approval key is there.
    LookAtApprovalKey,
    /// The approval key, for this setting up.
    ApprovalKey(CallId),
    /// The same key, for the cards whose yes is a signature.
    KeyForCards,
    /// The person's word and a signature, for the yes to a card or to what the page of the permissions shows.
    YesSignature(SignFor),
    /// The second key for approvals, to be made.
    TapKey,
    /// Its signature of its own statement.
    TapKeyStatement,
    /// The end of that one.
    TapKeyToDelete,
    /// A signature of it, for the yes to a card.
    SignatureByTap(phone_approval::SignId),
    /// The person's word and a signature, for something of a feature.
    FeatureSignature(u64),
    /// A signature by the second key, for one feature's permission in this session.
    FeatureTapSignature(u64, phone_feature::ComputerId, phone_feature::Session),
    /// A check of the person, for something of a feature.
    FeatureCheck(u64),
    /// One of Android's own pages, for a feature.
    FeaturePage(u64),
    /// Such a page that has to close. How it has ended is still told.
    ClosingPage(u64),
    /// The person's word and a signature, for this call about new devices.
    Approval(CallId),
    /// The same, so that the account lets the phone go.
    LeavingSignature(u64),
    /// The same, so that the account lets another computer go.
    RemovalSignature(Correlation),
    Adding(crate::AddingTicket),
}

impl AskedFor {
    /// Whether Android checks the person for it. The end of such a prompt counts only for a few seconds.
    pub(crate) const fn is_the_persons_word(&self) -> bool {
        matches!(
            self,
            Self::Check
                | Self::CheckToRun(_)
                | Self::YesSignature(_)
                | Self::FeatureSignature(_)
                | Self::FeatureCheck(_)
                | Self::Approval(_)
                | Self::LeavingSignature(_)
                | Self::RemovalSignature(_)
                | Self::Adding(_)
        )
    }
}

impl Work {
    /// Android has answered a step of signing in.
    pub(crate) fn sign_in_was_answered(&mut self, number: AskId, answer: Answer, now: Time) {
        self.tell_joining(Event::Android(number, step_of(answer)), now);
    }
}
