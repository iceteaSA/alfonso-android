//! Whether this phone may sign for a card, and with whose clock.
//!
//! A yes to a signed card counts only where the phone's approval key is known. So in each session that has proved the app, the
//! phone looks at the computer whether it has the key, gives it the key if it hasn't, and then tells the computer's vault. Both
//! come last: they wait until the computer has said what it makes of the app, and everything that the person looks at was asked
//! for before that.
//!
//! | Step | Call | Leads to |
//! |---|---|---|
//! | the computer has accepted the app's proof in this session | | the look |
//! | the look | `callosum.consent_key_status` | it has our key: the vault. It has none, or another: the registration |
//! | the registration | `callosum.consent_key_register`, with the key's certificates | it has it now: the vault |
//! | the vault | `secret.phone_keys_register` | this phone may sign for its cards |
//!
//! **What was said in a session is over with it.** The three facts that a signature for a change of settings names, the word of
//! the computer and that of its vault are asked for anew in the next one: the person may have paired the phone once more, or
//! somebody may have taken its proof back. A session is known by a number of its own here, so an answer that comes late counts
//! for nothing.
//!
//! The clock of a computer is the exception. It goes on without a session, so what is known of it stays until the app ends. It's
//! never written down: nobody knows how long the phone was off.
//!
//! This part asks nobody by itself. It says what is to be done, see [`Does`], and hears what came of it. `doing/signing` joins it
//! to everything else.

use std::collections::{BTreeMap, BTreeSet};

use phone_approval::phone_signed::{Pairing, PublicKey, Session};
use phone_approval::{NotHere, Signer, SigningHere};
use phone_changes::Answer;
use phone_views::{ComputerKey, Millis};
use phone_wire::services::{CALLOSUM, CLAUSTRUM};
use phone_wire::{
    CONSENT_KEY_REGISTER, CONSENT_KEY_STATUS, ConsentKey, ConsentKeyRefusal, ConsentKeyState,
    PHONE_KEYS_REGISTER, RefusalClass, VaultCode, VaultRefusal, VaultReply, consent_key,
    phone_keys, read_consent_key, read_phone_keys_registered, read_refused_key,
};

use crate::calls::Call;
use crate::doing::Number;
use crate::driver::{ChangeEnd, NotRun};
use second::{AtComputer, Second};

/// A computer that hasn't said for so long what it makes of the app's proof doesn't know that question. Then it takes no key of
/// this phone either. If its word still comes, it counts.
const PROOF: Millis = 20_000;

/// After so many tries in a row without an answer the phone stops, until something has changed or a card needs it.
const TRIES: u32 = 3;

/// The first pause between two tries. It doubles each time.
const PAUSE: Millis = 1_000;

/// While a card that needs it is open, it's tried again after this pause.
const PAUSE_WITH_A_CARD: Millis = 30_000;

/// The approval key as Android has it.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct OwnKey {
    pub public: PublicKey,
    /// The same as its 65 bytes.
    pub bytes: [u8; 65],
    /// Its certificates, its own first. They prove to a computer that the key lies in secure hardware and asks for the person.
    pub chain: Vec<Vec<u8>>,
}

/// What Android says about the key.
pub(crate) enum KeySaid {
    There(Box<OwnKey>),
    NoScreenLock,
    NoFinger,
    NoSensor,
    /// It couldn't be made, or Android has said something else.
    Failed,
}

enum Key {
    /// Nobody has asked yet, or the last one is gone.
    NotKnown,
    There(Box<OwnKey>),
    NoScreenLock,
    NoFinger,
    NoSensor,
    Failed,
}

/// Where a key is registered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Where {
    /// At the computer itself, which checks the signatures of permissions and of settings.
    Computer,
    /// At its vault, which checks those of saved keys.
    Vault,
    /// At the computer itself, but it's the second key. See `signing/second.rs`.
    TheSecond,
}

/// Names one session here. An answer to a question of an earlier one, or about an earlier key, finds nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run(u64);

/// What is to be done.
#[derive(Debug, PartialEq)]
pub(crate) enum Does {
    /// Have Android make the approval key if there's none yet, and say what there is.
    AskAndroid,
    /// Say the public half of the phone's key for deposits.
    ReadDepositKey,
    /// Look with this call.
    Look(Number, Run, Call),
    /// Change something with this call.
    Change(Number, Run, Where, Call),
    /// The registration at this computer's vault for which a yes has waited is over, in whatever way.
    Registered(Number),
    /// The one for which a page of a feature has waited is over: the vault knows the keys, or this is the code with which it has refused
    /// them. `Err(None)` when there was no answer.
    RegisteredForAFeature(Number, Result<(), Option<String>>),
    /// Look with this call whether a computer has the second key.
    LookForTheSecond(Number, Run, Call),
    /// Write down that Android may have a second key, and then have it make one.
    MakeTheSecond,
    /// Have the new second key sign this, its statement. Nobody is asked, and no card needs to be on the screen.
    SignTheStatement(Vec<u8>),
    /// Write this down. The first key has just introduced it.
    KeepTheSecond(Box<phone_store::TapKey>),
    /// Forget what was written down, and have Android delete the second key.
    DeleteTheSecond,
    /// Android doesn't have it any more. Forget what was written down.
    ForgetTheSecond,
    /// For the app's record: a computer or its vault doesn't take the key, with its code, and a word for the reason.
    Refused(Number, Where, String, Option<String>),
}

/// When something is tried again that has come to nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Again {
    /// Not in this session.
    Never,
    /// Once more, with the next card that needs it, or when the computer offers other operations.
    Once,
    /// With each card that needs it, or when the computer offers other operations.
    WithACard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// It's asked for at this moment, or as soon as it's possible.
    Due(Millis),
    /// The answer is on its way.
    Out,
    /// The key is known there.
    Done,
    Stopped(Again),
}

/// How far it is at a computer, or at its vault.
#[derive(Debug)]
struct Part {
    step: Step,
    /// How often in a row there was no answer.
    vain: u32,
    /// Why the phone can't sign, as it was said last. While it's tried again, that stays.
    why: Option<NotHere>,
}

impl Part {
    fn new(step: Step) -> Self {
        Self {
            step,
            vain: 0,
            why: None,
        }
    }

    fn is_done(&self) -> bool {
        self.step == Step::Done
    }

    fn stopped_after_last_try(&self) -> bool {
        self.step == Step::Stopped(Again::WithACard) && self.vain >= TRIES
    }

    fn begins_again(&mut self, now: Millis) {
        self.step = Step::Due(now);
        self.vain = 0;
    }

    fn stops(&mut self, why: NotHere, again: Again) {
        self.step = Step::Stopped(again);
        self.vain = 0;
        self.why = Some(why);
    }

    fn is_known(&mut self) {
        *self = Self::new(Step::Done);
    }
}

/// The three facts that a computer says of a session.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Facts {
    session: Session,
    pairing: Pairing,
}

#[derive(Debug)]
struct InSession {
    run: Run,
    computer: ComputerKey,
    /// Whether the computer has accepted the app's proof, once it has said so.
    is_proven: Option<bool>,
    /// Its word has to be there before this moment.
    proof_until: Millis,
    at_computer: Part,
    facts: Option<Facts>,
    /// It has asked for a second look by now, because its vault didn't find the key there.
    has_looked_twice: bool,
    has_tried_once_more: bool,
    at_vault: Part,
    tap: AtComputer,
    /// A yes waits for the registration at the vault.
    is_waited_for: bool,
    /// A page of a feature does, too.
    a_feature_waits: bool,
}

impl InSession {
    /// Everything begins anew, with the same session or another key.
    fn begins_anew(&mut self, run: Run, now: Millis) {
        self.run = run;
        self.at_computer = Part::new(Step::Due(now));
        self.facts = None;
        self.has_looked_twice = false;
        self.has_tried_once_more = false;
        self.at_vault = Part::new(Step::Due(now));
        self.tap = AtComputer::new(now);
    }

    /// Nobody knows any more whether the registration that a feature waits for will come, so it ends for it.
    fn ends_for_a_feature(&mut self, number: Number) -> Option<Does> {
        let waits = std::mem::take(&mut self.a_feature_waits);
        waits.then_some(Does::RegisteredForAFeature(number, Err(None)))
    }

    /// Nobody can say for this session that the phone may sign, for this reason.
    fn at_the_computer(&self) -> Result<&Facts, NotHere> {
        match (&self.facts, self.at_computer.is_done()) {
            (Some(facts), true) => Ok(facts),
            _ => Err(self.at_computer.why.clone().unwrap_or(NotHere::Preparing)),
        }
    }

    fn at_the_vault(&self) -> Result<(), NotHere> {
        match self.at_vault.is_done() {
            true => Ok(()),
            false => Err(self.at_vault.why.clone().unwrap_or(NotHere::Preparing)),
        }
    }
}

/// What is known of a computer's clock: how far it is ahead of the steady one, between these two.
///
/// The computer has said its time after it was asked and before the answer was here. That gives both ends. A notice comes by
/// itself, so it has no earlier end, and the other one stays open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Clock {
    least: Millis,
    most: Option<Millis>,
}

impl Clock {
    fn heard(served: Millis, asked: Option<Millis>, now: Millis) -> Self {
        Self {
            least: served.saturating_sub(now),
            most: asked.map(|asked| served.saturating_sub(asked.min(now))),
        }
    }

    /// Takes what is new. Both are right if they can be, and otherwise somebody has set the clock, and the newer one is.
    fn with(self, new: Self) -> Self {
        let least = self.least.max(new.least);
        let most = match (self.most, new.most) {
            (Some(one), Some(other)) => Some(one.min(other)),
            (one, other) => one.or(other),
        };
        if most.is_some_and(|most| most < least) {
            return new;
        }
        Self { least, most }
    }

    /// The middle, so that a slow way in one direction costs only half of it.
    fn ahead(self) -> Millis {
        match self.most {
            Some(most) => self.least + (most - self.least) / 2,
            None => self.least,
        }
    }
}

/// Where the vault of a card is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VaultAt {
    /// The yes goes to no vault.
    Nowhere,
    /// The phone isn't paired with its computer.
    Elsewhere,
    Computer {
        number: Number,
        /// The phone is still trying to reach it. Until then nobody says that it can't be reached.
        is_connecting: bool,
    },
}

/// See the head of this module.
pub(crate) struct Signers {
    key: Key,
    /// Android is asked for the key.
    is_asked: bool,
    /// The key may be needed: the phone belongs to an account and is paired.
    is_wanted: bool,
    /// The public half of the key for deposits.
    deposit: Option<[u8; 32]>,
    has_asked_for_deposit: bool,
    /// The fingerprint of this phone, by which computers name it.
    own_device: Option<String>,
    sessions: BTreeMap<Number, InSession>,
    clocks: BTreeMap<Number, Clock>,
    /// The computers that have to know the key for the open card.
    needed: BTreeSet<Number>,
    second: Second,
    /// The computer whose open card has something on it for which a tap would be enough.
    tap_at: Option<Number>,
    last: u64,
    does: Vec<Does>,
}

impl Signers {
    pub fn new() -> Self {
        Self {
            key: Key::NotKnown,
            is_asked: false,
            is_wanted: false,
            deposit: None,
            has_asked_for_deposit: false,
            own_device: None,
            sessions: BTreeMap::new(),
            clocks: BTreeMap::new(),
            needed: BTreeSet::new(),
            second: Second::None,
            tap_at: None,
            last: 0,
            does: Vec::new(),
        }
    }

    // The keys

    /// Whether the phone belongs to an account and has a computer. Before that, nobody needs a key.
    pub fn is_wanted(&mut self, is_wanted: bool) {
        self.is_wanted = is_wanted;
    }

    pub fn is_called(&mut self, own_device: Option<String>) {
        self.own_device = own_device;
        // It's made together with the phone's own keys, so it may be there by now.
        self.has_asked_for_deposit &= self.deposit.is_some();
    }

    pub fn own_device(&self) -> Option<&str> {
        self.own_device.as_deref()
    }

    pub fn own_key(&self) -> Option<&OwnKey> {
        match &self.key {
            Key::There(key) => Some(key),
            _ => None,
        }
    }

    pub fn status_needs_fallback(&self, number: Number, is_absent: bool) -> bool {
        match self.key {
            Key::NotKnown => false,
            Key::There(_) => {
                is_absent
                    || self
                        .sessions
                        .get(&number)
                        .is_some_and(|its| its.at_computer.stopped_after_last_try())
            }
            Key::NoScreenLock | Key::NoFinger | Key::NoSensor | Key::Failed => true,
        }
    }

    pub fn deposit_key(&mut self, key: Option<[u8; 32]>) {
        self.deposit = key;
    }

    /// Android has said something about the key. Another one than before has to be registered everywhere.
    pub fn key_is(&mut self, said: KeySaid, now: Millis) {
        self.is_asked = false;
        let new = match said {
            KeySaid::There(key) => Key::There(key),
            KeySaid::NoScreenLock => Key::NoScreenLock,
            KeySaid::NoFinger => Key::NoFinger,
            KeySaid::NoSensor => Key::NoSensor,
            KeySaid::Failed => Key::Failed,
        };
        let is_same = match (&self.key, &new) {
            (Key::There(old), Key::There(new)) => old.public == new.public,
            _ => false,
        };
        self.key = new;
        if !is_same {
            self.all_begin_anew(now);
        }
        match self.key {
            // Removing the screen lock invalidates the approval key. A missing biometric check is not evidence that the tap key was invalidated.
            Key::NoScreenLock => self.second_goes(),
            _ => self.is_second_of_this_first(),
        }
    }

    /// Android doesn't have the key any more, or it can't be used. Another one is made at once.
    pub fn key_is_gone(&mut self, now: Millis) {
        self.key = Key::NotKnown;
        self.all_begin_anew(now);
        self.second_goes();
    }

    /// Android is asked once more, because the person may have changed something about the phone's lock.
    pub fn looks_at_the_key(&mut self) {
        if !matches!(self.key, Key::There(_)) {
            self.key = Key::NotKnown;
        }
    }

    fn all_begin_anew(&mut self, now: Millis) {
        for (number, session) in &mut self.sessions {
            self.last += 1;
            session.begins_anew(Run(self.last), now);
            self.does.extend(session.ends_for_a_feature(*number));
        }
    }

    // The sessions

    pub fn session_up(&mut self, number: Number, computer: ComputerKey, now: Millis) {
        self.last += 1;
        let session = InSession {
            run: Run(self.last),
            computer,
            is_proven: None,
            proof_until: now.saturating_add(PROOF),
            at_computer: Part::new(Step::Due(now)),
            facts: None,
            has_looked_twice: false,
            has_tried_once_more: false,
            at_vault: Part::new(Step::Due(now)),
            tap: AtComputer::new(now),
            is_waited_for: false,
            a_feature_waits: false,
        };
        self.sessions.insert(number, session);
    }

    /// Whoever waits for a registration there hears of the end of the session, too.
    pub fn session_down(&mut self, number: Number) {
        self.sessions.remove(&number);
    }

    pub fn unpaired(&mut self, number: Number) {
        self.sessions.remove(&number);
        self.clocks.remove(&number);
        self.needed.remove(&number);
    }

    /// The computer has said what it makes of the app's proof. It forgets the key when it takes its word back, so what was known
    /// before counts for nothing then.
    pub fn proof(&mut self, number: Number, is_proven: bool, now: Millis) {
        let Some(session) = self.sessions.get_mut(&number) else {
            return;
        };
        if session.is_proven.replace(is_proven) == Some(is_proven) {
            return;
        }
        self.last += 1;
        session.begins_anew(Run(self.last), now);
        self.does.extend(session.ends_for_a_feature(number));
        if !is_proven {
            let why = Some(NotHere::NotAccepted);
            session.at_computer.why = why;
        }
    }

    /// The computer offers other operations than before. Something may be possible now that wasn't.
    pub fn offers_others(&mut self, number: Number, now: Millis) {
        if let Some(session) = self.sessions.get_mut(&number) {
            for part in [&mut session.at_computer, &mut session.at_vault] {
                if matches!(part.step, Step::Stopped(Again::Once | Again::WithACard)) {
                    part.begins_again(now);
                }
            }
            session.tap.offers_others(now);
        }
    }

    /// A card is open whose yes needs these computers, or none is.
    pub fn is_needed_at(&mut self, needed: BTreeSet<Number>) {
        self.needed = needed;
    }

    /// Such a card was opened just now. What has come to nothing is tried once more for it.
    pub fn a_card_was_opened(&mut self, now: Millis) {
        if matches!(self.key, Key::Failed) {
            self.key = Key::NotKnown;
        }
        self.second_is_tried_again();
        for number in &self.needed {
            let Some(session) = self.sessions.get_mut(number) else {
                continue;
            };
            match session.at_computer.step {
                Step::Stopped(Again::Once) if !session.has_tried_once_more => {
                    session.has_tried_once_more = true;
                    session.at_computer.begins_again(now);
                }
                Step::Stopped(Again::WithACard) => session.at_computer.begins_again(now),
                _ => {}
            }
            if matches!(
                session.at_vault.step,
                Step::Stopped(Again::Once | Again::WithACard)
            ) {
                session.at_vault.begins_again(now);
            }
        }
    }

    /// The vault of this computer has just said that it doesn't know the phone, and a yes waits for it.
    pub fn registers_for_a_yes(&mut self, number: Number, now: Millis) {
        match self.registers_once_more(number, now) {
            Some(session) => session.is_waited_for = true,
            None => self.does.push(Does::Registered(number)),
        }
    }

    /// The same for a page of a feature. When the session ends, whoever waits hears of that end, as with a yes.
    pub fn registers_for_a_feature(&mut self, number: Number, now: Millis) {
        match self.registers_once_more(number, now) {
            Some(session) => session.a_feature_waits = true,
            None => (self.does).push(Does::RegisteredForAFeature(number, Err(None))),
        }
    }

    /// Repeat vault registration without making any other operation wait for its result.
    pub fn repeats_vault_registration(&mut self, number: Number, now: Millis) {
        self.registers_once_more(number, now);
    }

    /// `None` when the phone can't register anything there.
    fn registers_once_more(&mut self, number: Number, now: Millis) -> Option<&mut InSession> {
        let has_keys = matches!(self.key, Key::There(_)) && self.deposit.is_some();
        let session = self.sessions.get_mut(&number)?;
        if !has_keys || !session.at_computer.is_done() {
            return None;
        }
        if session.at_vault.step != Step::Out {
            session.at_vault.begins_again(now);
        }
        Some(session)
    }

    // What came of it

    /// The answer to a look, or that there is none.
    pub fn looked(&mut self, number: Number, run: Run, said: Option<ConsentKey>, now: Millis) {
        let (Some(session), Key::There(key)) = (self.sessions.get_mut(&number), &self.key) else {
            return;
        };
        if session.run != run {
            return;
        }
        let Some(said) = said else {
            is_in_vain(&mut session.at_computer, NotHere::NotAccepted, now);
            return;
        };
        let Some(facts) = facts_of(&said, &session.computer, self.own_device.as_deref()) else {
            // It speaks of another computer or another phone. A signature with such facts would be worth nothing.
            return session
                .at_computer
                .stops(NotHere::NotAccepted, Again::WithACard);
        };
        if has_it(&said, key) {
            session.facts = Some(facts);
            session.at_computer.is_known();
            session.at_vault.begins_again(now);
            return;
        }
        match consent_key(&key.bytes, &key.chain) {
            Some(params) => {
                let call = Call {
                    service: CALLOSUM,
                    operation: CONSENT_KEY_REGISTER,
                    params,
                };
                session.at_computer.step = Step::Out;
                let change = Does::Change(number, run, Where::Computer, call);
                self.does.push(change);
            }
            // No computer would take the certificates that Android has given.
            None => {
                let part = &mut session.at_computer;
                part.stops(NotHere::NotAccepted, Again::Never);
                let why = "no certificates".to_owned();
                (self.does).push(Does::Refused(number, Where::Computer, why, None));
            }
        }
    }

    /// The end of a registration.
    pub fn registered(
        &mut self,
        number: Number,
        run: Run,
        at: Where,
        end: &ChangeEnd,
        now: Millis,
    ) {
        let (Some(session), Key::There(key)) = (self.sessions.get_mut(&number), &self.key) else {
            return;
        };
        if session.run != run {
            return;
        }
        if at == Where::TheSecond {
            return self.second_was_registered(number, end, now);
        }
        let refused = match at {
            Where::Computer => {
                let own_device = self.own_device.as_deref();
                at_the_computer(session, key, own_device, end, now)
            }
            _ => at_the_vault(session, end, now),
        };
        if at == Where::Vault && std::mem::take(&mut session.a_feature_waits) {
            let code = refused.as_ref().map(|(code, _)| code.clone());
            let end = match session.at_vault.is_done() {
                true => Ok(()),
                false => Err(code),
            };
            self.does.push(Does::RegisteredForAFeature(number, end));
        }
        if let Some((code, reason)) = refused {
            self.does.push(Does::Refused(number, at, code, reason));
        }
        if at == Where::Vault && std::mem::take(&mut session.is_waited_for) {
            self.does.push(Does::Registered(number));
        }
    }

    // What is due

    /// What is to be done now. A second call at the same moment finds nothing.
    pub fn go_on(&mut self, now: Millis) -> Vec<Does> {
        if self.is_wanted && !self.is_asked && matches!(self.key, Key::NotKnown) {
            self.is_asked = true;
            self.does.push(Does::AskAndroid);
        }
        let is_there = matches!(self.key, Key::There(_));
        if is_there && self.deposit.is_none() && !self.has_asked_for_deposit {
            self.has_asked_for_deposit = true;
            self.does.push(Does::ReadDepositKey);
        }
        let Self {
            key,
            deposit,
            sessions,
            does,
            ..
        } = self;
        for (number, session) in sessions {
            if session.is_proven.is_none() && now >= session.proof_until {
                let why = &mut session.at_computer.why;
                why.get_or_insert(NotHere::NotAccepted);
            }
            let (Some(true), Key::There(key)) = (session.is_proven, &*key) else {
                continue;
            };
            let is_due = |part: &Part| matches!(part.step, Step::Due(at) if at <= now);
            if is_due(&session.at_computer) {
                session.at_computer.step = Step::Out;
                let call = Call {
                    service: CALLOSUM,
                    operation: CONSENT_KEY_STATUS,
                    params: "{}".to_owned(),
                };
                does.push(Does::Look(*number, session.run, call));
            }
            if session.at_computer.is_done()
                && is_due(&session.at_vault)
                && let Some(deposit) = deposit
            {
                session.at_vault.step = Step::Out;
                let call = Call {
                    service: CLAUSTRUM,
                    operation: PHONE_KEYS_REGISTER,
                    params: phone_keys(deposit, &key.bytes),
                };
                does.push(Does::Change(*number, session.run, Where::Vault, call));
            }
        }
        self.tries_for_the_open_card(now);
        self.second_goes_on(now);
        std::mem::take(&mut self.does)
    }

    /// Without an answer nothing is known, and somebody looks at the page of a card that needs it. Everywhere else it can wait
    /// for the next session.
    fn tries_for_the_open_card(&mut self, now: Millis) {
        for number in &self.needed {
            let Some(session) = self.sessions.get_mut(number) else {
                continue;
            };
            for part in [&mut session.at_computer, &mut session.at_vault] {
                if part.stopped_after_last_try() {
                    part.step = Step::Due(now.saturating_add(PAUSE_WITH_A_CARD));
                }
            }
        }
    }

    /// When [`go_on`](Self::go_on) has something to do, unless something else happens before.
    pub fn wake_at(&self) -> Option<Millis> {
        let has_key = matches!(self.key, Key::There(_));
        let times = self.sessions.iter().flat_map(|(number, session)| {
            let silent = session.is_proven.is_none() && session.at_computer.why.is_none();
            let can_look = has_key && session.is_proven == Some(true);
            let can_register = can_look && session.at_computer.is_done() && self.deposit.is_some();
            let due = |part: &Part| match part.step {
                Step::Due(at) => Some(at),
                _ => None,
            };
            [
                silent.then_some(session.proof_until),
                can_look.then(|| due(&session.at_computer)).flatten(),
                can_register.then(|| due(&session.at_vault)).flatten(),
                can_look
                    .then(|| self.second_is_due(*number, session))
                    .flatten(),
            ]
        });
        times.flatten().min()
    }

    // What it says

    /// Whether this phone may sign for a card of this computer. `card_checks_too` is that of
    /// [`SignsFor`](phone_approval::SignsFor).
    pub fn here(&self, card: Number, vault: VaultAt, card_checks_too: bool) -> SigningHere {
        match self.signer(card, vault, card_checks_too) {
            Ok(signer) => SigningHere::Ready(Box::new(signer)),
            Err(why) => SigningHere::Not(why),
        }
    }

    fn signer(
        &self,
        card: Number,
        vault: VaultAt,
        card_checks_too: bool,
    ) -> Result<Signer, NotHere> {
        let checks = match vault {
            VaultAt::Nowhere => card,
            VaultAt::Elsewhere => return Err(NotHere::VaultIsElsewhere),
            VaultAt::Computer { number, .. } => number,
        };
        let key = match &self.key {
            Key::There(key) => Some(key),
            Key::NoScreenLock => return Err(NotHere::NoScreenLock),
            Key::NoFinger => return Err(NotHere::NoFinger),
            Key::NoSensor => return Err(NotHere::NoSensor),
            Key::NotKnown | Key::Failed => None,
        };
        let session = self.sessions.get(&checks).ok_or(match vault {
            VaultAt::Computer {
                is_connecting: false,
                ..
            } => NotHere::VaultIsAway,
            _ => NotHere::Preparing,
        })?;
        let key = key.ok_or(match self.key {
            Key::Failed => NotHere::NotAccepted,
            _ => NotHere::Preparing,
        })?;
        let facts = session.at_the_computer().map_err(|why| match why {
            NotHere::NotAccepted if checks != card => NotHere::NotAcceptedAtTheVault,
            why => why,
        })?;
        let goes_first = vault != VaultAt::Nowhere;
        if goes_first {
            session.at_the_vault()?;
        }
        if card_checks_too && checks != card {
            let its = self.sessions.get(&card).ok_or(NotHere::Preparing)?;
            its.at_the_computer()?;
        }
        // Only what the signature can name. Whatever else changed would end a signing for nothing.
        Ok(Signer {
            key: key.public.clone(),
            pairing: goes_first.then(|| facts.pairing.clone()),
            session: (!goes_first).then(|| facts.session.clone()),
        })
    }

    // The clocks

    /// A computer has said its time. `asked` is when it was asked for that, if it was.
    pub fn time_is(&mut self, number: Number, served: Millis, asked: Option<Millis>, now: Millis) {
        let new = Clock::heard(served, asked, now);
        let known = self.clocks.get(&number).map(|known| known.with(new));
        self.clocks.insert(number, known.unwrap_or(new));
    }

    /// How far the clock of this computer is ahead of the steady one.
    pub fn clock(&self, number: Number) -> Option<Millis> {
        self.clocks.get(&number).map(|clock| clock.ahead())
    }
}

pub(crate) fn read_status(answer: Option<Answer>) -> Option<ConsentKey> {
    match answer {
        Some(Answer::Body(body)) => read_consent_key(&body).ok(),
        Some(Answer::Refused { .. }) | None => None,
    }
}

/// There was no answer that says anything. It's tried a few times, and then this is why.
fn is_in_vain(part: &mut Part, why: NotHere, now: Millis) {
    part.vain += 1;
    if part.vain < TRIES {
        let pause = PAUSE << (part.vain - 1);
        part.step = Step::Due(now.saturating_add(pause));
    } else {
        part.step = Step::Stopped(Again::WithACard);
        part.why.get_or_insert(why);
    }
}

/// The facts of a session, if they are about this computer and this phone.
fn facts_of(said: &ConsentKey, computer: &ComputerKey, own: Option<&str>) -> Option<Facts> {
    let is_ours = own.is_none_or(|own| own == said.device_fingerprint);
    if said.computer != computer.as_str() || !is_ours {
        return None;
    }
    let pairing = Pairing::new(&said.device_fingerprint)?;
    Some(Facts {
        session: Session::new(&said.computer, pairing.clone(), &said.pairing_id)?,
        pairing,
    })
}

fn has_it(said: &ConsentKey, key: &OwnKey) -> bool {
    let its = said.fingerprint.as_deref();
    said.state != ConsentKeyState::NoKey && its == Some(key.public.fingerprint().as_str())
}

/// A code, and a word for the reason, for the record.
type Refused = Option<(String, Option<String>)>;

fn at_the_computer(
    session: &mut InSession,
    key: &OwnKey,
    own_device: Option<&str>,
    end: &ChangeEnd,
    now: Millis,
) -> Refused {
    let part = &mut session.at_computer;
    match end {
        ChangeEnd::Ran(Answer::Body(body)) => {
            let said = read_consent_key(body).ok().filter(|said| has_it(said, key));
            let facts = said.and_then(|said| facts_of(&said, &session.computer, own_device));
            match facts {
                Some(facts) => {
                    session.facts = Some(facts);
                    part.is_known();
                    session.at_vault.begins_again(now);
                }
                None => part.stops(NotHere::NotAccepted, Again::Once),
            }
            None
        }
        ChangeEnd::Ran(Answer::Refused { code, detail, .. }) => {
            match ConsentKeyRefusal::from(code.clone()) {
                // It passes by itself, but nobody knows when. So it's no reason to say no, and none to go on asking.
                ConsentKeyRefusal::Unavailable => part.step = Step::Stopped(Again::WithACard),
                ConsentKeyRefusal::Refused => part.stops(NotHere::NotAccepted, Again::Never),
                _ => part.stops(NotHere::NotAccepted, Again::Once),
            }
            let reason = detail.as_deref().and_then(read_refused_key);
            Some((code.clone(), reason))
        }
        ChangeEnd::DidNotRun(NotRun::NotOffered | NotRun::TooLarge) => {
            part.stops(NotHere::NotAccepted, Again::Once);
            None
        }
        // It's looked at first. If the key is there by then, nothing more is needed.
        ChangeEnd::DidNotRun(_) | ChangeEnd::Unknown(_) => {
            is_in_vain(part, NotHere::NotAccepted, now);
            None
        }
    }
}

/// Codes with which a computer says that it couldn't pass the call on to the vault at the moment.
const NOT_PASSED_ON: [&str; 5] = [
    "provider_unavailable",
    "module_warming",
    "module_reloading",
    "module_timeout",
    "target_unavailable",
];

fn at_the_vault(session: &mut InSession, end: &ChangeEnd, now: Millis) -> Refused {
    let part = &mut session.at_vault;
    let (code, class) = match end {
        ChangeEnd::Ran(Answer::Body(body)) => match read_phone_keys_registered(body) {
            Ok(VaultReply::Done(_)) => {
                part.is_known();
                return None;
            }
            Ok(VaultReply::Refused(VaultRefusal { code, class, .. })) => (code, class),
            Err(_) => {
                part.stops(NotHere::VaultRefusesThisPhone, Again::WithACard);
                return Some(("unreadable".to_owned(), None));
            }
        },
        ChangeEnd::Ran(Answer::Refused { code, .. }) => {
            let passes = NOT_PASSED_ON.contains(&code.as_str());
            let class = passes.then_some(RefusalClass::Transient);
            (VaultCode::from(code.clone()), class)
        }
        ChangeEnd::DidNotRun(NotRun::NotOffered) => {
            // Nothing in this app is paired from another computer, see `not_offered`.
            part.stops(
                not_offered(IS_CONFIRMED_ELSEWHERE, session.facts.as_ref()),
                Again::WithACard,
            );
            return None;
        }
        // The same keys once more change nothing, whatever became of the first time.
        ChangeEnd::DidNotRun(_) | ChangeEnd::Unknown(_) => {
            is_in_vain(part, NotHere::VaultIsAway, now);
            return None;
        }
    };
    match &code {
        _ if class == Some(RefusalClass::Transient) => {
            is_in_vain(part, NotHere::VaultIsAway, now);
        }
        VaultCode::StoreError | VaultCode::PairingUnavailable => {
            is_in_vain(part, NotHere::VaultIsAway, now);
        }
        // The vault asks the computer for the key and hasn't found it. So the computer has lost it since the look.
        VaultCode::ApprovalKeyUnproven if !session.has_looked_twice => {
            session.has_looked_twice = true;
            part.step = Step::Due(now);
            session.at_computer = Part::new(Step::Due(now));
            session.facts = None;
        }
        VaultCode::NotFound | VaultCode::PhoneAccessOff | VaultCode::UnknownMethod => {
            part.stops(NotHere::VaultTakesNoPhones, Again::WithACard);
        }
        _ => part.stops(NotHere::VaultRefusesThisPhone, Again::WithACard),
    }
    Some((code.as_str().to_owned(), None))
}

/// The phone can be paired only by somebody who confirms it at the computer itself. Pairing over another computer is something
/// that neither the app nor its store knows.
const IS_CONFIRMED_ELSEWHERE: bool = false;

/// A computer doesn't offer its vault to this phone. After a pairing that was confirmed from another computer, somebody has to
/// say a word there first. After any other one, nobody can do anything about it on the phone.
fn not_offered(is_confirmed_elsewhere: bool, facts: Option<&Facts>) -> NotHere {
    match facts.filter(|_| is_confirmed_elsewhere) {
        Some(facts) => NotHere::VaultWantsAWord {
            phone: facts.pairing.as_str().to_owned(),
        },
        None => NotHere::VaultRefusesThisPhone,
    }
}

mod second;

#[cfg(test)]
mod tests;
