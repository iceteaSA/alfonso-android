//! A yes that is a signature: whether this phone may give one for the open card or for what the page of the permissions shows, and
//! Android's prompt.
//!
//! `phone_approval` makes the bytes at the tap and checks every signature before anything leaves. [`Signers`] knows at which
//! computers the key counts. Here the two meet the computers, Android and the storage.
//!
//! | From | To | Rule |
//! |---|---|---|
//! | the open card's question | [`Signers`] | which computers it needs. A card that was opened just now is a reason to try once more |
//! | [`Signers`]' answer | the open card | whenever the question or the answer has changed. It names the question, so an answer for another card or computer counts for nothing |
//! | [`Signers`]' look | driver, as a look | |
//! | [`Signers`]' registrations | `phone_changes`, as tickets | in a lane of their own, so no answer and no message waits for one |
//! | every time that a computer says | [`Signers`] | with the number of the computer that has said it, as it was when it was asked |
//! | what is to be signed on the page of the permissions, and [`Signers`]' answer | the same as for a card | only its computer has to know the key |
//! | the page's `Sign` | Android | while the prompt is open, the app counts as in front |
//! | the page's `Introduce` | the storage, and then its computer | the page hears once what has come of it. Until then the sessions stay |
//! | the page's `SignByTap` | Android | without a prompt |
//! | the statement of a new second key | Android | without a prompt, and without a page |
//! | whether the app is in front | the open card | while a yes waits for the second key, always at once, because that key signs only what is on the screen |
//!
//! **When the phone is locked, a prompt that is open is taken back,** together with the signatures that were given before it.
//! Whoever unlocks the phone may be somebody else.

use std::collections::{BTreeMap, BTreeSet};

use phone_approval::phone_signed::{Facts, OwnName, Place, PublicKey, ThisComputer};
use phone_approval::{
    Event, Introduce, Introduced, Names, NoCheck, NotHere, Sign, SignByTap, SignEnd, SignId,
    SignWords, Signing as Said, SigningHere, VaultName,
};
use phone_changes::{Answer, ComputerId, Order as Sequence, Ticket};
use phone_views::{ComputerKey, Millis, Now, Reach};
use phone_wire::read_served_time;
use sha2::{Digest as _, Sha256};

use super::{Do, Doing, Number};
use crate::calls::Call;
use crate::driver::{ChangeEnd, ChangeNumber, NotRun};
use crate::kotlin::{CardPrompt, Note, Prompt, SigningNote};
use crate::meeting::{Meeting, StatusSource};
use crate::pages::PageNumber;
use crate::signing::{Does, KeySaid, OwnKey, Run, Signers, VaultAt, Where, read_status};
use crate::storing::Job;

/// The library gives a registration up after this time.
const REGISTRATION: Millis = 20_000;

/// The answer to a look isn't waited for any longer.
pub(super) const LOOK: Millis = 15_000;

/// A registration that waits for its turn, or is out.
struct Registration {
    number: Number,
    run: Run,
    at: Where,
    call: Call,
}

/// What a signature with the approval key is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SignFor {
    Card(SignId),
    /// Something on the page of the permissions.
    Permission(phone_permissions::SigningId),
}

/// Whether this phone may sign what the page of the permissions shows.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct PermissionsSigner {
    /// The key that signs, or why it can't.
    pub key: Result<PublicKey, NotHere>,
    /// How far the clock of the computer is ahead of the steady one, once it has said its time.
    pub clock: Option<Millis>,
}

pub(super) struct Signing {
    signers: Signers,
    /// What the open card was told last.
    told: Option<Said>,
    /// The opening and the question for which the last try was made.
    tried_for: Option<(PageNumber, phone_approval::SignsFor)>,
    /// Android's prompt is open for this.
    prompt: Option<SignFor>,
    /// The finger was given for the introduction of the second key. This is the yes that it was for, until the second key is asked to sign
    /// it, or it's over.
    introduced: Option<SignId>,
    /// That yes waits for the word of this computer. `None` if the key can't be brought to any.
    waits: Option<(SignId, Option<Number>)>,
    /// The second key signs this.
    tap: Option<SignId>,
    /// The open card was told that the app isn't in front, only because a yes waits.
    is_off_the_screen: bool,
    /// The computer that has prepared what the page of the permissions shows.
    sheet: Option<ComputerKey>,
    /// It has just come up.
    is_new_sheet: bool,
    /// What that page was told last.
    told_the_sheet: Option<PermissionsSigner>,
    registrations: BTreeMap<Ticket, Registration>,
    /// The changes to approvals that are out, each with its computer and when it left. Their answers say the time.
    asked: BTreeMap<ChangeNumber, (Number, Millis)>,
    /// By which name each paired computer's vault is known.
    vaults: BTreeMap<ComputerKey, String>,
}

impl Signing {
    pub fn new() -> Self {
        Self {
            signers: Signers::new(),
            told: None,
            tried_for: None,
            prompt: None,
            introduced: None,
            waits: None,
            tap: None,
            is_off_the_screen: false,
            sheet: None,
            is_new_sheet: false,
            told_the_sheet: None,
            registrations: BTreeMap::new(),
            asked: BTreeMap::new(),
            vaults: BTreeMap::new(),
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.signers.wake_at()
    }

    /// Whether a yes is under way that needs its sessions, also while Android's page hides the app.
    pub fn is_asking(&self) -> bool {
        self.prompt.is_some() || self.introduced.is_some() || self.tap.is_some()
    }
}

/// The name of a computer's vault in a statement: the first half of the SHA-256 of the computer's public key.
pub(crate) fn vault_of(computer: &ComputerKey) -> Option<String> {
    let digits = computer.as_str().as_bytes();
    let digit = |sign: u8| u8::try_from(char::from(sign).to_digit(16)?).ok();
    if digits.len() != 64 {
        return None;
    }
    let bytes = (digits.as_chunks::<2>().0.iter())
        .map(|[high, low]| Some(digit(*high)? << 4 | digit(*low)?));
    let bytes: Vec<u8> = bytes.collect::<Option<_>>()?;
    let hash = Sha256::digest(&bytes);
    let half: String = hash[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Some(format!("fed-computer:{half}"))
}

/// A card needs its own complete prompt. Android's generic fallback is for other operations.
fn prompt_for(
    words: &SignWords,
    app: &approval_words::App<'_>,
) -> Option<(Prompt, approval_words::CheckWords)> {
    let text = approval_words::sign(words, app)?;
    let about = match words.facts.as_deref() {
        Some(Facts::Settings(_)) => CardPrompt::Settings,
        Some(Facts::Install(_)) => CardPrompt::Automation,
        Some(Facts::SecretUse(_)) => CardPrompt::SavedKey,
        Some(Facts::VaultAccess(_)) => CardPrompt::VaultAccess,
        // This build cannot yet recover an outstanding transfer after a restart.
        Some(Facts::RecoveryTransfer(_)) => return None,
        // The page signs nothing that it can't show, so there are always facts.
        Some(Facts::Permission(_) | Facts::Permissions(_)) | None => CardPrompt::Permission,
    };
    Some((Prompt::Card(about), text))
}

#[cfg(test)]
#[test]
fn a_recovery_transfer_cannot_use_an_ordinary_permission_prompt() {
    use phone_approval::phone_signed::{
        Choice, Reach, RecoveryTransfer, TransferNames, TransferState,
    };
    use std::sync::Arc;

    let bench = super::tests::Bench::new();
    for (receiver, readable) in [("Lake Desk", true), ("Hidden  gap", false)] {
        let names = TransferNames {
            sender: "Oak".into(),
            sender_id: "44aabbcc".into(),
            receiver: receiver.into(),
            receiver_id: "11ddeeff".into(),
        };
        let words = SignWords {
            facts: Some(Arc::new(Facts::RecoveryTransfer(RecoveryTransfer {
                state: TransferState::Pending,
                names: Some(names),
                statement_sha256: Some("12".repeat(32)),
                window: None,
                end: None,
                listable: true,
            }))),
            who: None,
            place: phone_approval::Place::On("Oak".into()),
            vault: None,
            choice: Choice {
                id: "allow".into(),
                reach: Reach::OnlyVault {
                    vault: "Oak".into(),
                },
                lasts: None,
                workers: None,
                reaches_far: false,
                grant_id: None,
            },
        };
        bench.doing.with_approval_words(|app| {
            assert_eq!(approval_words::sign(&words, app).is_some(), readable);
            assert!(prompt_for(&words, app).is_none());
        });
    }
}

impl Doing {
    pub(crate) fn signers(&self) -> &Signers {
        &self.signing.signers
    }

    // The keys

    /// Android has said what there is of the approval key.
    pub fn approval_key_is(&mut self, said: KeySaid, now: Now) {
        self.signing.signers.key_is(said, now.steady);
    }

    /// Android can't sign with it any more.
    pub fn approval_key_is_gone(&mut self, now: Now) {
        self.signing.signers.key_is_gone(now.steady);
    }

    /// Failure of the second key says nothing about the first one.
    pub fn second_key_is_gone(&mut self) {
        self.signing.signers.second_is_gone();
    }

    /// The person may have set up a screen lock meanwhile.
    pub fn looks_at_the_approval_key(&mut self) {
        self.signing.signers.looks_at_the_key();
    }

    pub fn deposit_key_is(&mut self, key: Option<[u8; 32]>) {
        self.signing.signers.deposit_key(key);
    }

    pub(super) fn signs_as(&mut self, own_device: Option<String>) {
        self.signing.signers.is_called(own_device);
    }

    // The computers

    pub(super) fn vaults_are_known(&mut self) {
        let computers = self.computers.iter();
        let vaults = computers.filter_map(|(_, key)| Some((key.clone(), vault_of(key)?)));
        self.signing.vaults = vaults.collect();
    }

    /// The number of the paired computer whose vault has this name.
    pub(super) fn computer_of_the_vault(&self, vault: &str) -> Option<Number> {
        let mut all = self.signing.vaults.iter();
        let (computer, _) = all.find(|(_, its)| *its == vault)?;
        self.number_of(computer)
    }

    pub(super) fn signs_in_a_session_with(&mut self, number: Number, now: Now) {
        if let Some(key) = self.key_of(number) {
            self.signing.signers.session_up(number, key, now.steady);
        }
    }

    pub(super) fn signs_no_more_with(&mut self, number: Number) {
        self.signing.signers.session_down(number);
    }

    pub(super) fn signs_nothing_for(&mut self, number: Number) {
        self.signing.signers.unpaired(number);
    }

    /// The computer has said in its present session what it makes of the app's proof.
    pub(super) fn proof_is(&mut self, number: Number, is_proven: bool, now: Now) {
        let signers = &mut self.signing.signers;
        signers.proof(number, is_proven, now.steady);
    }

    pub(super) fn offers_others(&mut self, number: Number, now: Now) {
        self.signing.signers.offers_others(number, now.steady);
    }

    /// A computer has said its time. `number` is the one that was asked, and not the one whose page is open by now.
    pub(super) fn time_is(
        &mut self,
        number: Number,
        served: Millis,
        asked: Option<Millis>,
        now: Now,
    ) {
        let signers = &mut self.signing.signers;
        signers.time_is(number, served, asked, now.steady);
    }

    /// The same for the body of an answer about approvals.
    pub(super) fn answer_says_the_time(
        &mut self,
        number: Number,
        answer: Option<&Answer>,
        asked: Millis,
        now: Now,
    ) {
        if let Some(Answer::Body(body)) = answer
            && let Some(served) = read_served_time(body)
        {
            self.time_is(number, served, Some(asked), now);
        }
    }

    /// Something about an approval goes out.
    pub(super) fn is_asked_for_the_time(&mut self, change: ChangeNumber, to: Number, now: Now) {
        self.signing.asked.insert(change, (to, now.steady));
    }

    pub(super) fn change_says_the_time(
        &mut self,
        change: ChangeNumber,
        end: Option<&ChangeEnd>,
        now: Now,
    ) {
        if let Some((number, asked)) = self.signing.asked.remove(&change)
            && let Some(ChangeEnd::Ran(answer)) = end
        {
            self.answer_says_the_time(number, Some(answer), asked, now);
        }
    }

    // After each message

    /// Asks for what is due, and tells the open card whether this phone may sign for it. `has_a_name` says whether the approval
    /// key has a name yet: before the phone belongs to an account it has none. `is_in_front` is what Android says, without regard to a
    /// check that has taken the app out of the front.
    pub fn look_at_signing(&mut self, has_a_name: bool, is_in_front: bool, now: Now) {
        self.tells_whether_the_card_is_there(is_in_front, now);
        let is_wanted = has_a_name && !self.computers.is_empty();
        self.signing.signers.is_wanted(is_wanted);
        let about = self.approvals.signs_for();
        let question = about.as_ref().and_then(|about| self.asks_about(about));
        let mut needed: BTreeSet<Number> = match question {
            Some((card, vault)) => {
                let checks = match vault {
                    VaultAt::Computer { number, .. } => Some(number),
                    VaultAt::Nowhere => Some(card),
                    VaultAt::Elsewhere => None,
                };
                let is_both = about.as_ref().is_some_and(|about| about.card_checks_too);
                checks.into_iter().chain(is_both.then_some(card)).collect()
            }
            None => BTreeSet::new(),
        };
        let sheet = (self.signing.sheet.as_ref()).and_then(|computer| self.number_of(computer));
        needed.extend(sheet);
        self.signing.signers.is_needed_at(needed);
        let could = question.filter(|_| self.approvals.could_take_a_tap());
        (self.signing.signers).a_tap_would_do_at(could.map(|(card, _)| card));
        if std::mem::take(&mut self.signing.is_new_sheet) {
            self.signing.signers.a_card_was_opened(now.steady);
        }
        let tried_for = self.approvals.number().zip(about.clone());
        if tried_for != self.signing.tried_for {
            if tried_for.is_some() {
                self.signing.signers.a_card_was_opened(now.steady);
            }
            self.signing.tried_for = tried_for;
        }
        for does in self.signing.signers.go_on(now.steady) {
            self.does_for_signing(does, now);
        }
        self.tell_the_sheet(sheet);
        let said = about.zip(question).map(|(about, (card, vault))| {
            let signers = &self.signing.signers;
            let checks = match vault {
                VaultAt::Computer { number, .. } => Some(number),
                VaultAt::Nowhere => Some(card),
                // The phone has never heard of that computer, and another one's clock would only look right.
                VaultAt::Elsewhere => None,
            };
            Said {
                here: signers.here(card, vault, about.card_checks_too),
                clock: checks.and_then(|number| signers.clock(number)),
                second: signers.second(card),
                about,
            }
        });
        // Another card can be open since, or the same one asked once more. Then its page has to be told, also when the answer is the same.
        if said != self.signing.told || !self.approvals.knows_who_signs() {
            self.signing.told.clone_from(&said);
            if let Some(said) = said {
                self.tell_approval(Event::Signing(said), now);
            }
        }
        self.tells_what_came_of_the_introduction(now);
        // That can have ended the yes. Then nothing holds the sessions any more, and in the back no other message may come soon.
        self.tells_whether_the_card_is_there(is_in_front, now);
    }

    /// The page of the permissions shows something of this computer that is to be signed, or nothing.
    pub(super) fn shows_a_sheet_of(&mut self, computer: Option<ComputerKey>) {
        self.signing.is_new_sheet = computer.is_some();
        self.signing.sheet = computer;
        self.signing.told_the_sheet = None;
    }

    fn tell_the_sheet(&mut self, sheet: Option<Number>) {
        let signers = &self.signing.signers;
        let signer = sheet.map(|number| PermissionsSigner {
            key: match signers.here(number, VaultAt::Nowhere, false) {
                SigningHere::Ready(signer) => Ok(signer.key),
                SigningHere::Not(why) => Err(why),
            },
            clock: signers.clock(number),
        });
        if signer != self.signing.told_the_sheet {
            self.signing.told_the_sheet.clone_from(&signer);
            self.act(Do::PermissionsSigner(signer));
        }
    }

    /// How far the clock of this computer is ahead of the steady one.
    pub fn clock_of(&self, number: Number) -> Option<Millis> {
        self.signing.signers.clock(number)
    }

    /// The numbers behind the names in the question. `None` if the card's computer isn't paired any more.
    fn asks_about(&self, about: &phone_approval::SignsFor) -> Option<(Number, VaultAt)> {
        let card = self.number_of(&about.computer.as_str().into())?;
        let Some(first) = &about.vault else {
            return Some((card, VaultAt::Nowhere));
        };
        let number = match &first.vault {
            None => Some(card),
            Some(vault) => self.computer_of_the_vault(vault),
        };
        let vault = number.map_or(VaultAt::Elsewhere, |number| {
            let key = self.key_of(number);
            let mut seen = self.seen.computers.iter();
            let its = seen.find(|its| Some(&its.key) == key.as_ref());
            // What the pages show isn't there yet in the first moment. Then nobody has tried to reach it either.
            let is_connecting = its.is_none_or(|its| {
                matches!(
                    its.reach,
                    Reach::Connecting { .. } | Reach::Answering | Reach::Updating
                )
            });
            VaultAt::Computer {
                number,
                is_connecting,
            }
        });
        Some((card, vault))
    }

    fn does_for_signing(&mut self, does: Does, now: Now) {
        match does {
            Does::AskAndroid => self.act(Do::AskForTheApprovalKey),
            Does::ReadDepositKey => self.act(Do::Job(Job::DepositKey)),
            Does::Look(number, run, call) => {
                if let Some(computer) = self.key_of(number) {
                    self.look_for_the_key(number, run, computer, call, LOOK);
                }
            }
            Does::Change(number, run, at, call) => {
                let ticket = self.posts.next_ticket();
                let registration = Registration {
                    number,
                    run,
                    at,
                    call,
                };
                self.signing.registrations.insert(ticket, registration);
                let event = phone_changes::Event::Queue {
                    ticket,
                    computer: ComputerId(number),
                };
                self.tell_changes(event, None, now);
            }
            Does::LookForTheSecond(number, run, call) => {
                if let Some(computer) = self.key_of(number) {
                    self.look_for_the_second_key(number, run, computer, call, LOOK);
                }
            }
            Does::MakeTheSecond => self.act(Do::Job(Job::MayHaveATapKey)),
            Does::SignTheStatement(statement) => self.act(Do::SignTheStatement(statement)),
            Does::KeepTheSecond(key) => self.act(Do::Job(Job::KeepTapKey(key))),
            Does::DeleteTheSecond => self.act(Do::DeleteTheSecondKey),
            Does::ForgetTheSecond => self.act(Do::Job(Job::ForgetTapKey)),
            Does::Registered(number) => {
                let event = phone_changes::Event::Registered(ComputerId(number));
                self.tell_changes(event, None, now);
            }
            Does::RegisteredForAFeature(number, end) => {
                self.act(Do::FeatureRegistered(number, end));
            }
            Does::Refused(number, at, code, reason) => {
                if let Some(computer) = self.key_of(number) {
                    (self.record)(Note::Signing(match at {
                        Where::TheSecond => SigningNote::SecondKeyRefused {
                            computer,
                            code,
                            reason,
                        },
                        _ => SigningNote::KeyRefused {
                            computer,
                            by_the_vault: at == Where::Vault,
                            code,
                            reason,
                        },
                    }));
                }
            }
        }
    }

    // The registrations

    pub(super) fn key_was_looked_for(
        &mut self,
        number: Number,
        run: Run,
        answer: Option<Answer>,
        capture: Option<(&mut Meeting, StatusSource)>,
        now: Now,
    ) {
        let said = read_status(answer);
        let signers = &mut self.signing.signers;
        // Pairing evidence is about the session, not the approval key or the signing run that asked.
        let binding = capture
            .zip(said.as_ref())
            .and_then(|((meeting, from), said)| {
                meeting.capture_key_status(from, said, signers.own_device())
            });
        signers.looked(number, run, said, now.steady);
        if let Some((pairing, remote_id)) = binding {
            self.act(Do::Job(Job::KeepPairingBinding(pairing, remote_id)));
        }
    }

    /// The turn of this ticket has come. `false` if it isn't one of these.
    pub(super) fn registration_goes(&mut self, ticket: Ticket, now: Now) -> bool {
        let Some(its) = self.signing.registrations.get(&ticket) else {
            return false;
        };
        let (number, call) = (its.number, its.call.clone());
        match self.key_of(number) {
            Some(computer) => {
                let order = Sequence::APPROVAL_KEY;
                self.sends_a_ticket(ticket, computer, order, call, None, REGISTRATION);
            }
            None => {
                self.registration_did_not_go(ticket, now);
            }
        }
        true
    }

    pub(super) fn registration_did_not_go(&mut self, ticket: Ticket, now: Now) -> bool {
        let its = self.signing.registrations.remove(&ticket);
        let is_ours = its.is_some();
        if let Some(its) = its {
            let end = ChangeEnd::DidNotRun(NotRun::NoConnection);
            let signers = &mut self.signing.signers;
            signers.registered(its.number, its.run, its.at, &end, now.steady);
        }
        is_ours
    }

    /// Hands back the end if the ticket isn't one of these.
    pub(super) fn registration_ended(
        &mut self,
        ticket: Ticket,
        end: ChangeEnd,
        now: Now,
    ) -> Option<ChangeEnd> {
        let Some(its) = self.signing.registrations.remove(&ticket) else {
            return Some(end);
        };
        let signers = &mut self.signing.signers;
        signers.registered(its.number, its.run, its.at, &end, now.steady);
        None
    }

    pub(super) fn registers_at_the_vault_of(&mut self, number: Number, now: Now) {
        let signers = &mut self.signing.signers;
        signers.registers_for_a_yes(number, now.steady);
    }

    /// The same for a page of a feature. It ends with [`Do::FeatureRegistered`].
    pub fn registers_for_a_feature(&mut self, number: Number, now: Now) {
        let signers = &mut self.signing.signers;
        signers.registers_for_a_feature(number, now.steady);
    }

    /// Tell the vault the phone's keys again before the removal sheet retries a CHECK.
    pub fn repeats_vault_registration(&mut self, vault: &ComputerKey, now: Now) {
        if let Some(number) = self.number_of(vault) {
            self.signing
                .signers
                .repeats_vault_registration(number, now.steady);
        }
    }

    // The prompt

    pub(super) fn asks_for_the_yes(&mut self, sign: Sign, now: Now) {
        let Some((prompt, words)) = self.with_approval_words(|app| prompt_for(&sign.words, app))
        else {
            // No pending Android prompt exists, so signed() would ignore this result.
            let end = SignEnd::NotPossible(NoCheck::Other);
            self.tell_approval(Event::Signed(sign.id, end, now.steady), now);
            return;
        };
        self.asks_for_a_signature(
            SignFor::Card(sign.id),
            prompt,
            Some(Box::new(words)),
            sign.bytes,
        );
    }

    pub(super) fn asks_for_a_signature(
        &mut self,
        number: SignFor,
        what: Prompt,
        words: Option<Box<approval_words::CheckWords>>,
        message: Vec<u8>,
    ) {
        self.signing.prompt = Some(number);
        self.act(Do::Sign {
            number,
            what,
            words,
            message,
        });
    }

    pub(super) fn needs_no_signature(&mut self, number: SignFor) {
        if self.signing.prompt.take_if(|its| *its == number).is_some() {
            self.act(Do::EndSign(number));
        }
        if let SignFor::Card(number) = number {
            self.signing.introduced.take_if(|its| *its == number);
            self.signing.waits.take_if(|(its, _)| *its == number);
            if self.signing.tap.take_if(|its| *its == number).is_some() {
                self.act(Do::EndSignByTap(number));
            }
        }
    }

    /// Android's prompt has ended, at the moment `at`. The end of one that was taken back changes nothing.
    pub fn signed(&mut self, number: SignFor, end: SignEnd, at: Millis, now: Now) {
        if self.signing.prompt.take_if(|its| *its == number).is_none() {
            return;
        }
        if end == SignEnd::KeyGone {
            // The page forgets the key with this, so it has to hear of it again in any case.
            self.signing.told = None;
            self.approval_key_is_gone(now);
        }
        match number {
            SignFor::Card(number) => {
                let is_signed = matches!(end, SignEnd::Signature(_));
                self.tell_approval_after(Event::Signed(number, end, at), is_signed, now);
            }
            SignFor::Permission(number) => self.act(Do::PermissionsSigned(number, end)),
        }
    }

    /// The phone was locked. A prompt that is open ends here, and with it every signature that was given before it.
    pub(super) fn signs_nothing_when_locked(&mut self, now: Now) {
        if let Some(number) = self.signing.prompt {
            self.act(Do::EndSign(number));
            self.signed(number, SignEnd::Cancelled, now.steady, now);
        }
        self.signing.waits = None;
        let introduced = self.signing.introduced.take();
        let taps = self.signing.tap.take();
        if let Some(number) = taps {
            self.act(Do::EndSignByTap(number));
        }
        if let Some(number) = introduced.or(taps) {
            let ended = Event::Signed(number, SignEnd::Cancelled, now.steady);
            self.tell_approval(ended, now);
        }
    }

    // The second key

    /// What was found of it at the start.
    pub fn second_key_was_found(&mut self, found: Option<phone_store::TapKey>) {
        self.signing.signers.second_was_found(found);
    }

    /// Whether it's still wanted that Android makes it. The first key can have gone while the storage was writing.
    pub fn second_key_is_wanted(&self) -> bool {
        self.signing.signers.second_is_wanted()
    }

    /// Android has made it, or couldn't.
    pub fn second_key_was_made(&mut self, made: Option<OwnKey>) {
        self.signing.signers.second_was_made(made);
    }

    /// It has signed its statement, or couldn't.
    pub fn second_key_has_signed(&mut self, signature: Option<&[u8]>) {
        self.signing.signers.second_has_signed(signature);
    }

    pub fn second_key_was_kept(&mut self, is_kept: bool, now: Now) {
        self.signing.signers.second_was_kept(is_kept, now.steady);
    }

    /// The phone lets the first key go, and the second one goes with it.
    pub fn second_key_goes(&mut self) {
        self.signing.signers.second_goes();
    }

    pub fn second_key_was_deleted(&mut self) {
        self.signing.signers.second_was_deleted();
    }

    pub(super) fn second_key_was_looked_for(
        &mut self,
        number: Number,
        run: Run,
        answer: Option<Answer>,
        now: Now,
    ) {
        let signers = &mut self.signing.signers;
        signers.second_was_looked_for(number, run, answer, now.steady);
    }

    /// The finger was given, and the first key has introduced the second one. It's for every computer, but the yes waits only for that
    /// of the open card.
    pub(super) fn introduces_the_second_key(&mut self, its: Introduce) {
        let computer = self.approvals.signs_for();
        let computer = computer.and_then(|about| self.number_of(&about.computer.as_str().into()));
        let id = its.id;
        let is_of_use = self.signing.signers.second_is_introduced(its);
        self.signing.introduced = Some(id);
        self.signing.waits = Some((id, computer.filter(|_| is_of_use)));
    }

    /// Tells the open card once what its computer makes of the second key. It has heard by then with which key it can be signed.
    fn tells_what_came_of_the_introduction(&mut self, now: Now) {
        let Some((id, computer)) = self.signing.waits else {
            return;
        };
        let end = match computer {
            Some(number) => self.signing.signers.second_at(number),
            None => Some(Introduced::NotTaken),
        };
        if let Some(end) = end {
            self.signing.waits = None;
            // While the app isn't in front, the page keeps this for itself, and its wait has an end there.
            self.tell_approval(Event::Introduced(id, end), now);
        }
    }

    /// Android's prompt hides the app, and that isn't the back: the sessions stay, and the page doesn't hear of it. But the second key signs
    /// only what is on the screen. So as long as a yes waits for that key, its page hears at once whether the app is there.
    fn tells_whether_the_card_is_there(&mut self, is_in_front: bool, now: Now) {
        if !self.approvals.is_signing() {
            self.signing.introduced = None;
        }
        let is_off = !is_in_front && self.signing.introduced.is_some();
        if is_off != self.signing.is_off_the_screen {
            self.signing.is_off_the_screen = is_off;
            // When the app has really left, the page has heard of that itself, and hears of the return in the same way.
            self.tell_approval(Event::InFront(!is_off), now);
        }
    }

    pub(super) fn signs_by_tap(&mut self, sign: SignByTap) {
        self.signing.introduced = None;
        self.signing.tap = Some(sign.id);
        self.act(Do::SignByTap(sign.id, sign.bytes));
    }

    /// The second key has signed, or couldn't. The end of one that was taken back changes nothing.
    pub fn signed_by_tap(&mut self, number: SignId, end: SignEnd, now: Now) {
        if self.signing.tap.take_if(|its| *its == number).is_none() {
            return;
        }
        if end == SignEnd::KeyGone {
            self.second_key_is_gone();
        }
        let is_signed = matches!(end, SignEnd::Signature(_));
        // Nobody was checked for this one, so no moment before now says anything.
        self.tell_approval_after(Event::Signed(number, end, now.steady), is_signed, now);
    }

    // The names

    /// Adds to the names of a card's page those by which signed things call the paired computers.
    pub(super) fn names_what_is_signed(&self, computer: &ComputerKey, names: &mut Names) {
        let all = || self.seen.computers.iter();
        let vaults = all().filter_map(|its| {
            Some(VaultName {
                id: self.signing.vaults.get(&its.key)?.clone(),
                name: super::approvals::name_of(its),
            })
        });
        names.vaults = vaults.collect();
        let machine = |its: &super::SeenComputer| its.machine.clone();
        let own_names = all().filter_map(|its| {
            Some(OwnName {
                machine_id: machine(its)?,
                name: super::approvals::name_of(its),
            })
        });
        let this = all().find(|its| its.key == *computer).and_then(machine);
        names.computers = Place {
            this_computer: this.map_or(ThisComputer::NotKnown, ThisComputer::Known),
            // From the key of the pairing, never from anything that the computer says.
            this_vault: self.signing.vaults.get(computer).cloned(),
            own_names: own_names.collect(),
            own_fonsos: self.seen.fonsos.clone(),
        };
    }
}
