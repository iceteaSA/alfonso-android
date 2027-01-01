//! The recovery file and the 24 words in the toy world: vaults that take a request as their contract says, a password manager, files, and an
//! app that ends at any moment.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD_NO_PAD, URL_SAFE_NO_PAD};
use cortexkit_recovery_file::{
    PasskeyFile, PrfOutput, RecoveryKey, encode_words, recovery_key_id, seal_passkey_file,
};
use phone_all::{CardNow, OnRecovery, OpenRecovery, Recovery, RecoveryPage};
use phone_approval::Signer;
use phone_approval::phone_signed::Pairing;
use phone_feature::world::{Dice, Said, Toy, computer, run};
use phone_feature::{
    AndroidEnd, AskAndroid, AskPasskey, Call, Change, ComputerKey, Event, Facts, Failure, Feature,
    Found, Key, Millis, Now, Number, Order, PasskeyGave, Place, Random, SignEnd, SigningHere,
    TapEnd, Waits, Which, WipedBytes,
};
use phone_recovery::opening::{NotOpened, Page as Opening, Trouble};
use phone_recovery::{End, FEATURE, LARGEST_FILE, Line, Make, NoMake, SEAL, Stage, Touch};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::by_hand::{NOW, PAGE, facts, key};
use crate::recovery_vaults::{
    MINUTE, PHONE, Passkey, Vault, hex, key as approval_key, output, public, request, signature,
    unb64,
};

macro_rules! recorded {
    ($name:literal) => {
        include_str!(concat!(
            "../../../phone-recovery/fixtures/vault-recovery-passkey-served-v1/",
            $name,
            ".json"
        ))
    };
}

const CARD: &str = recorded!("phone-get-reply");
const DECLINED: &str = recorded!("answer-phone-decline-reply");
const TOO_LATE: &str = recorded!("answer-after-withdrawn-decline-reply");

const LASTS: Millis = 10 * MINUTE;

/// Something that was chosen by mistake and is nobody's business.
const DIARY: &[u8] = b"Dear diary, nobody but me may ever read what stands in here.";

// What must never be seen

/// A secret, in every form in which it could stand somewhere by accident.
struct Secret {
    raw: Vec<u8>,
    texts: Vec<String>,
}

impl Secret {
    fn new(bytes: &[u8]) -> Self {
        let mut texts = vec![hex(&bytes[..12]), hex(&bytes[..12]).to_uppercase()];
        let list: Vec<String> = bytes[..6].iter().map(u8::to_string).collect();
        texts.extend([list.join(", "), list.join(",")]);
        for start in 0..3 {
            // Whatever stands before it, one of the three begins at a full group of four letters.
            let part = &bytes[start..start + 15];
            texts.extend([URL_SAFE_NO_PAD.encode(part), STANDARD_NO_PAD.encode(part)]);
        }
        let raw = bytes[..12].to_vec();
        Self { raw, texts }
    }

    /// The recovery key of a vault, with its words.
    fn key(vault: &Vault) -> Self {
        let mut its = Self::new(vault.recovery.expose());
        let words = words(vault);
        its.texts.extend([
            words[..2].join(" "),
            words[..2].join(","),
            format!("{:?}, {:?}", words[0], words[1]),
        ]);
        its
    }

    fn is_in(&self, text: &str) -> bool {
        self.texts.iter().any(|one| text.contains(one))
    }
}

fn words(vault: &Vault) -> Vec<String> {
    let all = encode_words(&vault.recovery);
    all.expose().split(' ').map(str::to_owned).collect()
}

/// What goes in and out of the page in a whole life, over all starts of the app.
#[derive(Default)]
struct Seen {
    secrets: Vec<Secret>,
    /// The first promise that was broken.
    wrong: Option<String>,
    /// The requests under which the person has put a signature.
    signed: BTreeSet<String>,
    /// Those with a line in the storage: from there on a signature counts. One that comes when the time for it is over is dropped, and
    /// the person may give another one.
    approved: BTreeSet<String>,
    /// What was sent for each request.
    sent: BTreeMap<String, String>,
    /// What a passkey has given to this phone.
    given: BTreeSet<Vec<u8>>,
    /// The file that each vault has made for a request.
    made: BTreeMap<String, Vec<u8>>,
    /// The rows of the bell: the word, the computer and the card.
    rows: BTreeSet<(&'static str, String, String)>,
    /// The person has begun to make a file on the open page, and mostly doesn't go elsewhere in the middle of that.
    is_begun: bool,
    /// The app is in front, and nothing of Android's lies over it.
    is_free: bool,
    counts: BTreeMap<&'static str, usize>,
}

impl Seen {
    fn counts(&mut self, what: &'static str) {
        *self.counts.entry(what).or_default() += 1;
    }

    fn is_wrong(&mut self, why: String) {
        self.wrong.get_or_insert(why);
    }

    fn looks_for_secrets(&mut self, text: &str, what: &str) {
        if self.secrets.iter().any(|secret| secret.is_in(text)) {
            self.is_wrong(format!("a secret stands in {what}"));
        }
    }

    /// The same where it could also stand as it is.
    fn looks_in_bytes(&mut self, bytes: &[u8], what: &str) {
        let is_there = |secret: &Secret| {
            let mut places = bytes.windows(secret.raw.len());
            places.any(|part| part == secret.raw)
        };
        if self.secrets.iter().any(is_there) {
            self.is_wrong(format!("a secret stands in {what}"));
        }
        self.looks_for_secrets(&String::from_utf8_lossy(bytes), what);
    }
}

/// The request that a signed envelope is about.
fn request_in(envelope: &[u8]) -> String {
    let envelope: Value = serde_json::from_slice(envelope).expect("JSON");
    envelope["request_id"].as_str().expect("an id").to_owned()
}

fn request_of_call(call: &Call) -> String {
    let params: Value = serde_json::from_str(&call.params).expect("JSON");
    request_in(&unb64(&params["envelope_b64url"]))
}

/// Each card of these tests has the number of its request.
fn request_of_card(card: &str) -> String {
    let number = card.strip_prefix("el_").and_then(|its| its.parse().ok());
    request(number.expect("a number"))
}

type Orders = Vec<Order<OpenRecovery, RecoveryPage>>;

/// The page with somebody beside it who reads everything that it hears and orders.
struct Watched {
    feature: Recovery,
    seen: Arc<Mutex<Seen>>,
    /// Which request will have been signed with this number.
    signing: BTreeMap<Number, String>,
    /// What was looked for and isn't found yet. Until then the page knows of no line.
    finds: Option<usize>,
}

impl Watched {
    fn new(feature: Recovery, seen: Arc<Mutex<Seen>>) -> Self {
        Self {
            feature,
            seen,
            signing: BTreeMap::new(),
            finds: None,
        }
    }

    fn hears_of(&mut self, event: &Event<OpenRecovery, OnRecovery>, seen: &mut Seen) {
        match event {
            Event::Signed(number, SignEnd::Signature(_)) => {
                if let Some(request) = self.signing.remove(number) {
                    seen.signed.insert(request);
                    seen.counts("signed");
                }
            }
            Event::Android(_, end) => {
                seen.looks_for_secrets(&format!("{end:?}"), "an end of Android's");
                if let AndroidEnd::Passkey {
                    gave: PasskeyGave::Value(value),
                    ..
                } = end
                {
                    seen.given.insert(value.bytes().to_vec());
                }
            }
            Event::Found(key, found) => {
                self.finds = self.finds.map(|finds| finds - 1);
                if *found == Found::Unreadable {
                    // What stood in it is lost with it, and so is its row.
                    seen.rows
                        .retain(|(_, computer, card)| *key != line(computer, card));
                    seen.counts("unreadable");
                }
            }
            _ => {}
        }
    }

    fn orders(&mut self, orders: &Orders, seen: &mut Seen) {
        for (at, order) in orders.iter().enumerate() {
            match order {
                Order::Find(_) => self.finds = Some(self.finds.unwrap_or_default() + 1),
                Order::Keep { key, value, .. } => {
                    let value = value.as_deref().unwrap_or_default();
                    seen.looks_in_bytes(value, "a line");
                    let request = key.name.rsplit(' ').next().unwrap_or_default();
                    seen.approved.insert(request.to_owned());
                }
                Order::Ask { call, .. } => {
                    seen.looks_for_secrets(&call.params, "a question");
                }
                Order::Sign { number, bytes, .. } => {
                    seen.looks_in_bytes(bytes, "what is signed");
                    let request = request_in(bytes);
                    if seen.approved.contains(&request) {
                        seen.is_wrong(format!("a second signature for {request}"));
                    }
                    self.signing.insert(*number, request);
                }
                Order::Tap(tap) => {
                    let Change::Call { call, .. } = &tap.change else {
                        panic!("a tap that nobody here makes");
                    };
                    seen.looks_for_secrets(&call.params, "a tap");
                    if call.operation == SEAL {
                        self.seals(call, &orders[..at], seen);
                    }
                }
                Order::Android { what, .. } => {
                    seen.looks_for_secrets(&format!("{what:?}"), "what Android is asked");
                    if let AskAndroid::SaveFile { bytes, .. } = what {
                        seen.looks_in_bytes(bytes.bytes(), "a file");
                        may_be_saved(bytes.bytes(), seen);
                    }
                }
                order => {
                    seen.looks_for_secrets(&format!("{order:?}"), "an order");
                }
            }
        }
    }

    /// What leaves for a request is written down in front of it, and it's always the same.
    fn seals(&self, call: &Call, before: &[Order<OpenRecovery, RecoveryPage>], seen: &mut Seen) {
        let request = request_of_call(call);
        let its = serde_json::to_string(&call.params).expect("a text");
        let is_it = |order: &Order<_, _>| match order {
            Order::Keep { key, value, .. } => {
                let value = value.as_deref().unwrap_or_default();
                key.place == Place::Sealed && String::from_utf8_lossy(value).contains(&its)
            }
            _ => false,
        };
        if !before.iter().any(is_it) {
            seen.is_wrong(format!("{request} leaves and isn't written down"));
        }
        if !seen.signed.contains(&request) {
            seen.is_wrong(format!("nobody has signed {request}"));
        }
        let old = seen.sent.insert(request.clone(), call.params.clone());
        if old.is_some_and(|old| old != call.params) {
            seen.is_wrong(format!("other bytes for {request}"));
        }
    }

    /// Nothing leaves the bell but what was saved or given up.
    fn looks_at_the_bell(
        &self,
        event: &Event<OpenRecovery, OnRecovery>,
        facts: &Facts,
        seen: &mut Seen,
    ) {
        if self.finds != Some(0) {
            return;
        }
        let row = |its: &Waits<OpenRecovery>| match &its.opens {
            OpenRecovery::Card { computer, card } => {
                (its.code, computer.as_str().to_owned(), card.to_string())
            }
            OpenRecovery::File => panic!("a row leads to its card"),
        };
        let rows: BTreeSet<_> = self.feature.waits().iter().map(row).collect();
        let may_go = matches!(
            event,
            Event::Android(_, AndroidEnd::Saved)
                | Event::Input(_, OnRecovery::Touch(_, Touch::Leave))
        );
        for (code, computer, card) in &seen.rows {
            let is_there = rows.iter().any(|its| (&its.1, &its.2) == (computer, card));
            let is_paired = facts.computer_with_key(&computer.as_str().into()).is_some();
            if *code == "file-unsaved" && !is_there && !may_go && is_paired {
                let why = format!("{card} isn't saved and has left the bell after {event:?}");
                seen.wrong.get_or_insert(why);
            }
        }
        if matches!(event, Event::Found(..)) && rows.iter().any(|its| its.0 == "file-unsaved") {
            seen.counts("unsaved over a start");
        }
        seen.rows = rows;
    }
}

/// Only a file that a vault has made, and that this phone can have opened with what a passkey has given it.
fn may_be_saved(bytes: &[u8], seen: &mut Seen) {
    if !seen.made.values().any(|its| its == bytes) {
        return seen.is_wrong("nobody has made this file".to_owned());
    }
    let file = PasskeyFile::from_bytes(bytes.to_vec()).expect("a file");
    let mut given = seen.given.iter();
    if !given.any(|value| file.open(&output(value)).is_ok()) {
        seen.is_wrong("this phone can't have opened the file".to_owned());
    }
}

fn line(computer: &str, card: &str) -> Key {
    Key::sealed(format!("file {computer} {}", request_of_card(card)))
}

impl Feature for Watched {
    const NAME: &'static str = Recovery::NAME;
    const CHANGES: &'static [(&'static str, &'static str)] = Recovery::CHANGES;
    const KEEPS: usize = Recovery::KEEPS;
    const LASTS: usize = Recovery::LASTS;
    type Open = OpenRecovery;
    type Input = OnRecovery;
    type Page = RecoveryPage;

    fn new(random: Random) -> Self {
        Self::new(Recovery::new(random), Arc::default())
    }

    fn hears(
        &mut self,
        event: Event<OpenRecovery, OnRecovery>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let seen = self.seen.clone();
        let mut seen = seen.lock().expect("nobody panics with it");
        self.hears_of(&event, &mut seen);
        let orders = self.feature.hears(event.clone(), facts, now);
        self.orders(&orders, &mut seen);
        self.looks_at_the_bell(&event, facts, &mut seen);
        orders
    }

    fn waits(&self) -> Arc<[Waits<OpenRecovery>]> {
        self.feature.waits()
    }

    fn wake_at(&self) -> Option<Millis> {
        self.feature.wake_at()
    }
}

// The computers

struct Card {
    computer: ComputerKey,
    id: String,
    /// Made when somebody reads the card for the first time: its one-time key costs more than the rest of a life.
    statement: Option<String>,
    asked: Millis,
    state: &'static str,
}

impl Card {
    fn is_pending(&self) -> bool {
        self.state == "pending"
    }

    /// Puts this card in the place of the recorded one.
    fn fill(&self, card: &mut Value) {
        card["elicitationId"] = json!(self.id);
        card["createdAtMs"] = json!(self.asked);
        card["expiresAtMs"] = json!(self.asked + LASTS);
        card["vaultRecoveryPasskey"]["statement_b64url"] = json!(self.statement);
        let choice = self.state.strip_prefix("answered:");
        card["state"] = json!(choice.map_or(self.state, |_| "answered"));
        match choice {
            Some(choice) => card["answeredChoiceId"] = json!(choice),
            None => {
                card.as_object_mut()
                    .expect("a card")
                    .remove("answeredChoiceId");
            }
        }
    }

    fn served(&self) -> Value {
        let mut reply: Value = serde_json::from_str(CARD).expect("JSON");
        self.fill(&mut reply["result"]);
        reply
    }
}

fn said(reply: &Value) -> Said {
    Said::Body(reply.to_string().into_bytes())
}

struct Computers {
    now: Millis,
    vaults: BTreeMap<ComputerKey, Vault>,
    cards: Vec<Card>,
    passkeys: Vec<Passkey>,
    /// What was saved on this phone, or comes from another one.
    files: Vec<Vec<u8>>,
    saved: BTreeSet<Vec<u8>>,
    seen: Arc<Mutex<Seen>>,
}

/// The vault of a computer of the toy world: its name is made from the second half of the key.
fn vault(computer: &ComputerKey, number: u8) -> Vault {
    let mut vault = Vault::new(&computer.as_str()[32..], number);
    // Bytes that are all the same look like those of a passkey's id in base64, and would be found where nothing is wrong.
    vault.recovery = RecoveryKey::new(Sha256::digest([number]).into());
    vault
}

/// A file from another phone, with the passkey that opens it.
fn file_from_elsewhere(vault: &Vault) -> (Passkey, Vec<u8>) {
    let passkey = Passkey::new(9);
    let input = [5; 32];
    let value = PrfOutput::new(passkey.value(&input).try_into().expect("32 bytes"));
    let file = seal_passkey_file(&vault.recovery, &passkey.id, &input, &value);
    (passkey, file.expect("right"))
}

/// Made once: that costs more than the rest of a life.
fn signs() -> SigningHere {
    static SIGNS: LazyLock<SigningHere> = LazyLock::new(|| {
        SigningHere::Ready(Box::new(Signer {
            key: public(&approval_key(7)),
            pairing: Some(Pairing::new(PHONE).expect("a fingerprint")),
            session: None,
        }))
    });
    SIGNS.clone()
}

impl Computers {
    fn new(dice: &mut Dice) -> Self {
        let vaults = (1..=3).map(|at| (key(at), vault(&key(at), 0x41 + at as u8)));
        let vaults: BTreeMap<_, _> = vaults.collect();
        let mut seen = Seen::default();
        seen.secrets.extend(vaults.values().map(Secret::key));
        seen.secrets.push(Secret::new(DIARY));
        let (passkey, file) = file_from_elsewhere(&vaults[&key(1)]);
        // Its beginning is that of every such file.
        seen.secrets.push(Secret::new(&file[file.len() - 40..]));
        Self {
            now: 0,
            vaults,
            cards: Vec::new(),
            // Without one, the phone has to make its first.
            passkeys: Vec::from_iter(dice.once_in(2).then_some(passkey)),
            files: vec![file],
            saved: BTreeSet::new(),
            seen: Arc::new(Mutex::new(seen)),
        }
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().expect("nobody panics with it")
    }

    fn card(&self, computer: &ComputerKey, id: &str) -> Option<&Card> {
        let mut cards = self.cards.iter();
        cards.find(|its| its.computer == *computer && its.id == id)
    }

    fn asks(&mut self, computer: &ComputerKey) {
        let number = self.cards.len() + 1;
        self.cards.push(Card {
            computer: computer.clone(),
            id: format!("el_{number}"),
            statement: None,
            asked: self.now,
            state: "pending",
        });
    }

    fn seals(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let request = request_of_call(call);
        let number = u64::from_str_radix(&request, 16).expect("a number");
        let now = self.now;
        let is_it =
            |its: &&mut Card| its.computer == *computer && request_of_card(&its.id) == request;
        let card = self.cards.iter_mut().find(is_it).expect("its card");
        let vault = self.vaults.get_mut(computer).expect("a vault");
        let was_made = vault.requests[&request].is_taken();
        // A request that has ended without the vault is forgotten, and one that it has taken ten minutes after its time.
        let is_known = match was_made {
            true => now < card.asked + 2 * LASTS,
            false => card.is_pending(),
        };
        let reply = match is_known || vault.knows.is_none() {
            true => vault.seals(&call.params, now),
            false => crate::recovery_vaults::refusal("request_unknown"),
        };
        let file = &reply["result"]["file_b64url"];
        let mut seen = self.seen.lock().expect("nobody panics with it");
        if file.is_string() {
            seen.counts(if was_made { "sealed again" } else { "sealed" });
            seen.made.insert(request, unb64(file));
            if card.is_pending() {
                card.state = "withdrawn";
            }
            // The computer has given up waiting for its vault, which has made the file all the same. The same bytes bring it.
            if !was_made && number.is_multiple_of(3) {
                return Said::Refused("module_timeout");
            }
        }
        said(&reply)
    }

    fn declines(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let is_right =
            params["clientFeatures"] == json!([FEATURE]) && params["choiceId"] == "decline";
        let is_it =
            |its: &&mut Card| its.computer == *computer && params["elicitationId"] == *its.id;
        let Some(card) = self.cards.iter_mut().find(is_it).filter(|_| is_right) else {
            return Said::Refused("elicitation_not_found");
        };
        if card.state == "expired" {
            return Said::Refused("elicitation_expired");
        }
        let recorded = if card.is_pending() {
            card.state = "answered:decline";
            (self.seen.lock().expect("nobody panics with it")).counts("declined");
            DECLINED
        } else {
            TOO_LATE
        };
        let mut reply: Value = serde_json::from_str(recorded).expect("JSON");
        card.fill(&mut reply["result"]["elicitation"]);
        said(&reply)
    }

    /// Whether the page of this card says what is true, as far as that's known at every moment.
    fn is_true(&self, computer: &ComputerKey, id: &str, stage: &Stage) -> bool {
        let request = request_of_card(id);
        let seen = self.seen();
        let made = seen.made.get(&request);
        let state = self.card(computer, id).map(|card| card.state);
        match stage {
            Stage::Unsaved { .. } | Stage::Saving { .. } => made.is_some(),
            Stage::Saved { .. } => made.is_some_and(|file| self.saved.contains(file)),
            Stage::Sealing | Stage::Again => seen.signed.contains(&request),
            Stage::NeedsPasskey => made.is_some(),
            Stage::Over(End::Declined) => state == Some("answered:decline"),
            Stage::Over(End::AnsweredElsewhere) => {
                state.is_some_and(|state| state.starts_with("answered:"))
            }
            Stage::Over(End::Withdrawn) => state == Some("withdrawn"),
            Stage::Over(End::Expired) => state == Some("expired"),
            Stage::Over(End::NoLongerOpen) => state != Some("pending"),
            Stage::Over(End::Refused(_) | End::NoAnswer | End::WasApproved) => {
                seen.signed.contains(&request)
            }
            // It closes, and a vault of this world never sends another file.
            Stage::Over(End::Left | End::WrongFile) => false,
            Stage::Asked
            | Stage::Passkey
            | Stage::CannotLock
            | Stage::Approval
            | Stage::Declining => true,
        }
    }

    fn has_right_words(&self, page: &Opening) -> bool {
        let Opening::Words {
            words: its,
            short_key,
        } = page
        else {
            return true;
        };
        self.vaults.values().any(|vault| {
            let id = recovery_key_id(&vault.recovery);
            *short_key == format!("{} {}", &id[..4], &id[4..8]) && its.list().eq(words(vault))
        })
    }
}

impl Toy for Computers {
    type Feature = Watched;

    fn begins(&self, random: Random) -> Watched {
        Watched::new(Recovery::new(random), self.seen.clone())
    }

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
        for card in self.cards.iter_mut().filter(|card| card.is_pending()) {
            if card.asked + LASTS <= now.real {
                card.state = "expired";
            }
        }
        for at in 1..=3 {
            let mut its = self
                .cards
                .iter()
                .rev()
                .filter(|card| card.computer == key(at));
            let last = its.next();
            if last.is_none_or(|card| !card.is_pending() && card.asked + 2 * MINUTE < now.real) {
                self.asks(&key(at));
            }
        }
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenRecovery> {
        if self.seen().is_begun && !dice.once_in(10) {
            return None;
        }
        if dice.once_in(6) {
            return Some(OpenRecovery::File);
        }
        let all: Vec<&Card> = self.cards.iter().collect();
        // Mostly one that can be read and answered, or hardly anybody would ever get to the end.
        let is_good = |card: &&Card| {
            let its = facts.computer_with_key(&card.computer);
            card.is_pending() && its.is_some_and(|its| its.session.is_some())
        };
        let good: Vec<&Card> = self.cards.iter().filter(is_good).collect();
        let is_any = good.is_empty() || dice.once_in(8);
        let card = dice.one_of(if is_any { &all } else { &good })?;
        Some(OpenRecovery::Card {
            computer: card.computer.clone(),
            card: match dice.once_in(40) {
                true => "el_0".into(),
                false => card.id.as_str().into(),
            },
        })
    }

    fn does(&mut self, page: &RecoveryPage, dice: &mut Dice) -> Option<OnRecovery> {
        // Nobody touches a page that they don't see, but for a touch that was on its way.
        if !self.seen().is_free && !dice.once_in(10) {
            return None;
        }
        let page = match page {
            RecoveryPage::File(page) => {
                return match &page.opening {
                    Opening::Start { is_busy: false, .. } => Some(OnRecovery::Choose),
                    Opening::Words { .. } if dice.once_in(3) => Some(OnRecovery::Back),
                    _ => None,
                };
            }
            RecoveryPage::Card(page) => match &page.now {
                CardNow::Is(its) => &its.page,
                _ => return None,
            },
        };
        let often = !dice.once_in(10);
        let touch = match &page.stage {
            _ if page.asks_to_leave && often => Touch::Stay,
            _ if page.asks_to_leave => Touch::Leave,
            Stage::Asked if often => match page.make {
                Make::Works => Touch::Make,
                // It becomes ready by itself.
                Make::Not(NoMake::NotHere(_)) => return None,
                _ => Touch::Close,
            },
            Stage::CannotLock if often => Touch::AnotherManager,
            Stage::Asked | Stage::CannotLock | Stage::Over(_) if page.declines && !often => {
                Touch::Decline
            }
            Stage::Again | Stage::NeedsPasskey if often => Touch::TryAgain,
            Stage::Unsaved { .. } if often => Touch::Save,
            // Android's pages take long, and whoever left each of them in the middle would never have a file.
            Stage::Passkey | Stage::Approval | Stage::Sealing | Stage::Saving { .. }
                if !dice.once_in(40) =>
            {
                return None;
            }
            _ => Touch::Close,
        };
        Some(OnRecovery::Touch(page.id, touch))
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        // Without this one word the service says that there's no such card.
        let is_right = params["clientFeatures"] == json!([FEATURE]);
        let id = params["elicitationId"].as_str().expect("a card");
        let mut cards = self.cards.iter_mut();
        let card = cards.find(|its| its.computer == *computer && its.id == id && is_right);
        let Some(card) = card else {
            return Said::Refused("elicitation_not_found");
        };
        let vault = self.vaults.get_mut(computer).expect("a vault");
        (card.statement).get_or_insert_with(|| vault.asks(&request_of_card(id), card.asked));
        said(&card.served())
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        match call.operation {
            SEAL => self.seals(computer, call),
            _ => self.declines(computer, call),
        }
    }

    fn may_go_again(&self, call: &Call) -> bool {
        call.operation == SEAL
    }

    fn waiting(&self) -> Vec<(ComputerKey, Arc<str>)> {
        let pending = self.cards.iter().filter(|card| card.is_pending());
        let its = pending.map(|card| (card.computer.clone(), card.id.as_str().into()));
        its.collect()
    }

    fn may_sign_at_vault(&self, _: &ComputerKey) -> SigningHere {
        signs()
    }

    fn registers(&mut self, computer: &ComputerKey) -> Result<(), &'static str> {
        let vault = self.vaults.get_mut(computer).expect("a vault");
        vault.knows = Some(public(&approval_key(7)));
        self.seen().counts("registered");
        Ok(())
    }

    fn signs(&mut self, bytes: &[u8]) -> Vec<u8> {
        signature(&approval_key(7), bytes)
    }

    fn has_a_passkey(&mut self, ask: &AskPasskey) -> Option<(Vec<u8>, Vec<u8>)> {
        let passkey = match &ask.which {
            Which::AnyHere => self.passkeys.last()?.clone(),
            Which::This { credential, .. } => {
                let mut its = self.passkeys.iter();
                its.find(|its| its.id == *credential)?.clone()
            }
            Which::New { .. } => {
                let mut new = Passkey::new(1);
                new.id = vec![20 + self.passkeys.len() as u8; 16];
                self.passkeys.push(new.clone());
                self.seen().counts("a new passkey");
                new
            }
        };
        let value = passkey.value(&ask.input);
        self.seen().secrets.push(Secret::new(&value));
        Some((passkey.id, value))
    }

    fn saves_a_file(&mut self, name: &str, bytes: &[u8]) {
        let is_named = name.starts_with("cortexkit-recovery-") && name.ends_with(".ckrec");
        self.files.push(bytes.to_vec());
        self.saved.insert(bytes.to_vec());
        let mut seen = self.seen();
        seen.counts("saved");
        if !is_named {
            seen.is_wrong(format!("a file is called {name}"));
        }
    }

    fn chooses_a_file(&mut self, dice: &mut Dice) -> Option<Vec<u8>> {
        match dice.below(8) {
            0 => None,
            1 => Some(DIARY.to_vec()),
            2 => Some(DIARY.repeat(100)),
            _ => dice.one_of(&self.files).cloned(),
        }
    }

    fn moves(&mut self, dice: &mut Dice) {
        let computer = key(1 + dice.below(3) as u32);
        if dice.once_in(3) {
            let vault = self.vaults.get_mut(&computer).expect("a vault");
            vault.knows = None;
            return;
        }
        let states = ["withdrawn", "answered:allow", "answered:decline"];
        let state = dice.one_of(&states).copied().unwrap_or("withdrawn");
        let mut cards = self.cards.iter_mut();
        if let Some(card) = cards.find(|its| its.computer == computer && its.is_pending()) {
            card.state = state;
        }
    }

    fn holds(&self, page: Option<&RecoveryPage>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.seen().wrong {
            return Err(wrong.clone());
        }
        self.seen().is_begun = false;
        self.seen().is_free = facts.in_front && !facts.is_asked_elsewhere;
        match page {
            Some(RecoveryPage::File(page)) => {
                if !self.has_right_words(&page.opening) {
                    return Err("these aren't the words of any vault".to_owned());
                }
                if matches!(page.opening, Opening::Words { .. }) {
                    self.seen().counts("words");
                }
            }
            Some(RecoveryPage::Card(page)) => {
                let its = facts.computer_with_key(&page.computer);
                if page.name.as_ref() != its.map(|its| &its.name) {
                    return Err("it names another computer".to_owned());
                }
                let CardNow::Is(its) = &page.now else {
                    return Ok(());
                };
                let vault = &self.vaults[&page.computer];
                let asked = self.card(&page.computer, &page.card).map(|its| its.asked);
                let shown = its.page.facts.as_ref();
                let is_its = shown.is_none_or(|facts| {
                    facts.key == vault.key_id() && Some(facts.asked_at_ms) == asked
                });
                if !is_its || *its.page.card != *page.card {
                    return Err("it shows another card".to_owned());
                }
                // A computer can have changed its card a moment ago. Only what this phone has done itself has to be true at once.
                let stage = &its.page.stage;
                let is_open = matches!(stage, Stage::Asked | Stage::CannotLock | Stage::Over(_));
                self.seen().is_begun = !is_open && !matches!(stage, Stage::Saved { .. });
                let is_own = !matches!(stage, Stage::Over(End::NoLongerOpen));
                if is_own && !self.is_true(&page.computer, &page.card, stage) {
                    return Err(format!("{stage:?} isn't true"));
                }
            }
            None => {}
        }
        Ok(())
    }

    fn is_right(
        &self,
        what: &OpenRecovery,
        page: &RecoveryPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let page = match (what, page) {
            (OpenRecovery::File, RecoveryPage::File(page)) => {
                let mut seen = self.seen();
                let shown = page.unfinished.iter().map(|its| {
                    let code = if its.has_file {
                        "file-unsaved"
                    } else {
                        "file-unfinished"
                    };
                    (code, its.computer.as_str().to_owned(), its.card.to_string())
                });
                if shown.collect::<BTreeSet<_>>() != seen.rows {
                    return Err("it doesn't show what the bell has".to_owned());
                }
                let is_busy = matches!(page.opening, Opening::Start { is_busy: true, .. });
                seen.counts("the file's page was right");
                return if is_busy {
                    Err("it's busy".to_owned())
                } else {
                    Ok(())
                };
            }
            (OpenRecovery::Card { computer, card }, RecoveryPage::Card(page))
                if (computer, card) == (&page.computer, &page.card) =>
            {
                page
            }
            _ => return Err("it's another page".to_owned()),
        };
        let card = self.card(&page.computer, &page.card);
        let is_paired = facts.computer_with_key(&page.computer).is_some();
        let its = match &page.now {
            CardNow::Is(its) => &its.page,
            CardNow::NoLongerOpen if !is_paired || card.is_none() => {
                self.seen().counts("a card that nobody has");
                return Ok(());
            }
            other => {
                return Err(format!(
                    "{other:?}, and the computer has {:?}",
                    card.map(|its| its.state)
                ));
            }
        };
        // By now the time of every card is over that was open when everything was still going wrong. The core tells of a card that has
        // ended only when something else is new, and until then the page says by itself that it's too late.
        let is_late = matches!(its.make, Make::Not(NoMake::Over(_))) && !its.declines;
        let rests = match its.stage {
            Stage::Again
            | Stage::NeedsPasskey
            | Stage::Unsaved { .. }
            | Stage::Saved { .. }
            | Stage::Over(_) => true,
            Stage::Asked | Stage::CannotLock => {
                is_late && card.is_some_and(|card| card.state == "expired")
            }
            _ => false,
        };
        if !rests {
            let state = card.map(|card| card.state);
            return Err(format!("{:?}, and the card is {state:?}", its.stage));
        }
        if !self.is_true(&page.computer, &page.card, &its.stage) {
            return Err(format!("{:?} isn't true", its.stage));
        }
        self.seen().counts("a card's page was right");
        Ok(())
    }
}

fn lives(seeds: std::ops::Range<u64>) -> BTreeMap<&'static str, usize> {
    let all: Mutex<Vec<Arc<Mutex<Seen>>>> = Mutex::default();
    run(
        |dice| {
            let computers = Computers::new(dice);
            let mut all = all.lock().expect("nobody panics with it");
            if let Some(before) = all.last() {
                // Only its counts are still needed.
                let mut before = before.lock().expect("nobody panics with it");
                *before = Seen {
                    counts: std::mem::take(&mut before.counts),
                    ..Seen::default()
                };
            }
            all.push(computers.seen.clone());
            computers
        },
        seeds,
    );
    let mut counts = BTreeMap::new();
    for seen in all.into_inner().expect("nobody panics with it") {
        for (what, count) in &seen.lock().expect("nobody panics with it").counts {
            *counts.entry(*what).or_default() += count;
        }
    }
    counts
}

#[test]
fn it_keeps_every_promise() {
    let counts = lives(0..1_000);
    // About half of what they reach. Android's pages take so long in the toy world that few lives get to the end of all four.
    for (what, least) in [
        ("signed", 35),
        ("sealed", 25),
        ("sealed again", 5),
        ("saved", 10),
        ("unsaved over a start", 2),
        ("declined", 30),
        ("words", 100),
        ("a new passkey", 40),
        ("registered", 8),
        ("unreadable", 1),
        ("a card's page was right", 300),
        ("a card that nobody has", 20),
        ("the file's page was right", 80),
    ] {
        let count = counts.get(what).copied().unwrap_or_default();
        assert!(count >= least, "{what}: {count} of {counts:?}");
    }
}

/// The same for much longer. It has nothing that the other one lacks but luck.
#[test]
#[ignore = "it takes minutes"]
fn it_keeps_every_promise_for_a_long_time() {
    println!("{:?}", lives(0..20_000));
}

// One thing after the other

/// A phone with one computer, whose vault asks for a file, and with a storage.
struct Phone {
    feature: Recovery,
    facts: Arc<Facts>,
    now: Now,
    shown: Option<RecoveryPage>,
    store: BTreeMap<Key, Vec<u8>>,
    vault: Vault,
    card: Card,
    passkey: Passkey,
}

impl Phone {
    fn new() -> Self {
        let studio = phone_feature::Computer {
            session_proven: false,
            tap_key: None,
            signs_at_vault: signs(),
            clock_ahead: Some(NOW.real - NOW.steady),
            ..computer(1, "studio", Some(5))
        };
        let mut vault = vault(&studio.key, 0x42);
        let card = Card {
            computer: studio.key.clone(),
            id: "el_1".to_owned(),
            statement: Some(vault.asks(&request(1), NOW.real)),
            asked: NOW.real,
            state: "pending",
        };
        let mut phone = Self {
            feature: Recovery::new(Random::system()),
            facts: Arc::new(facts(&[studio])),
            now: NOW,
            shown: None,
            store: BTreeMap::new(),
            vault,
            card,
            passkey: Passkey::new(3),
        };
        phone.hears(Event::Facts);
        phone
    }

    /// What it orders, without the page, and with the storage at work.
    fn hears(&mut self, event: Event<OpenRecovery, OnRecovery>) -> Orders {
        let mut others = Vec::new();
        for order in self.feature.hears(event, &self.facts, self.now) {
            match order {
                Order::Shows(PAGE, page) => self.shown = Some(page),
                Order::Find(key) => {
                    let found = self.store.get(&key).cloned().into();
                    others.extend(self.hears(Event::Found(key, found)));
                }
                Order::Keep { key, value, .. } => {
                    match value.clone() {
                        Some(value) => self.store.insert(key.clone(), value),
                        None => self.store.remove(&key),
                    };
                    others.push(Order::Keep {
                        key,
                        about: None,
                        value,
                    });
                }
                other => others.push(other),
            }
        }
        others
    }

    fn starts_anew(&mut self) {
        self.feature = Recovery::new(Random::system());
        self.shown = None;
        self.hears(Event::Facts);
    }

    fn passes(&mut self, span: Millis) -> Orders {
        self.now.steady += span;
        self.now.real += span;
        let mut orders = Vec::new();
        while (self.feature.wake_at()).is_some_and(|at| at <= self.now.steady) {
            orders.extend(self.hears(Event::Wakes));
        }
        orders
    }

    fn opens_the_card(&mut self) -> Orders {
        let open = OpenRecovery::Card {
            computer: self.card.computer.clone(),
            card: self.card.id.as_str().into(),
        };
        let orders = self.hears(Event::Opened(PAGE, open));
        let ask = orders.iter().find_map(|order| match order {
            Order::Ask { number, .. } => Some(*number),
            _ => None,
        });
        let mut rest = orders;
        if let Some(number) = ask {
            let body = self.card.served().to_string().into_bytes();
            rest.extend(self.hears(Event::Answered(number, Ok(body))));
        }
        rest
    }

    fn making(&self) -> &phone_all::MakingNow {
        match &self.shown {
            Some(RecoveryPage::Card(page)) => match &page.now {
                CardNow::Is(its) => its,
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    fn touches(&mut self, touch: Touch) -> Orders {
        self.passes(2_000);
        let page = self.making().page.id;
        self.hears(Event::Input(PAGE, OnRecovery::Touch(page, touch)))
    }

    fn has_a_passkey(&mut self, orders: &Orders) -> Orders {
        let (number, what) = androids(orders);
        let AskAndroid::Passkey(ask) = what else {
            panic!("{what:?}");
        };
        let end = AndroidEnd::Passkey {
            credential: self.passkey.id.clone(),
            gave: PasskeyGave::Value(WipedBytes::new(self.passkey.value(&ask.input))),
        };
        self.hears(Event::Android(number, end))
    }

    /// Up to the request that goes out.
    fn approves(&mut self) -> Orders {
        self.opens_the_card();
        let orders = self.touches(Touch::Make);
        let orders = self.has_a_passkey(&orders);
        let [Order::Sign { number, bytes, .. }] = &orders[..] else {
            panic!("{orders:?}");
        };
        let its = SignEnd::Signature(signature(&approval_key(7), bytes));
        self.hears(Event::Signed(*number, its))
    }

    /// The vault makes the file, and its answer arrives.
    fn is_sealed(&mut self, orders: &Orders) -> Orders {
        let (number, params) = sealing(orders);
        let reply = self.vault.seals(&params, self.now.real);
        self.hears(Event::Tapped(
            number,
            TapEnd::Done(reply.to_string().into_bytes()),
        ))
    }

    fn opening(&self) -> &Opening {
        match &self.shown {
            Some(RecoveryPage::File(page)) => &page.opening,
            other => panic!("{other:?}"),
        }
    }

    /// Up to the question for the passkey of this file.
    fn chooses(&mut self, file: &[u8]) -> Orders {
        self.hears(Event::Opened(PAGE, OpenRecovery::File));
        let orders = self.hears(Event::Input(PAGE, OnRecovery::Choose));
        let (number, what) = androids(&orders);
        assert_eq!(what, AskAndroid::OpenFile { most: LARGEST_FILE });
        let bytes = WipedBytes::new(file.to_vec());
        self.hears(Event::Android(number, AndroidEnd::Opened(bytes)))
    }
}

fn androids(orders: &Orders) -> (Number, AskAndroid) {
    let mut its = orders.iter().filter_map(|order| match order {
        Order::Android { number, what } => Some((*number, what.clone())),
        _ => None,
    });
    its.next().expect("a page of Android's")
}

fn sealing(orders: &Orders) -> (Number, String) {
    let mut its = orders.iter().filter_map(|order| match order {
        Order::Tap(tap) => match &tap.change {
            Change::Call { call, .. } if call.operation == SEAL => {
                Some((tap.number, call.params.clone()))
            }
            _ => None,
        },
        _ => None,
    });
    its.next().expect("a request")
}

/// Its names, then the line, then the tap: when one of the first two can't be written, the core doesn't let the tap leave.
#[test]
fn a_request_is_written_down_in_front_of_each_time_that_it_leaves() {
    let mut phone = Phone::new();
    let first = phone.approves();
    let is_right = |orders: &Orders| {
        let [
            Order::Keep { key: names, .. },
            Order::Keep { key: line, .. },
            Order::Tap(tap),
        ] = &orders[..]
        else {
            panic!("{orders:?}");
        };
        assert_eq!((names.place, line.place), (Place::Lasting, Place::Sealed));
        assert!(tap.until.is_some_and(|until| until <= phone_until()));
    };
    is_right(&first);
    let (number, params) = sealing(&first);
    phone.hears(Event::Tapped(number, TapEnd::MayHaveRun));
    let again = phone.passes(1_000);
    is_right(&again);
    assert_eq!(sealing(&again).1, params, "the same bytes");
}

/// The latest moment at which a request of these tests may leave.
fn phone_until() -> Millis {
    NOW.steady + 30_000
}

#[test]
fn a_full_storage_is_named_and_the_next_touch_writes_again() {
    let mut phone = Phone::new();
    let orders = phone.approves();
    let (number, params) = sealing(&orders);
    let end = TapEnd::NotStored { is_full: true };
    assert!(phone.hears(Event::Tapped(number, end)).is_empty());
    let page = &phone.making().page;
    let shown = (page.stage.clone(), page.line.clone());
    assert_eq!(shown, (Stage::Again, Some(Line::NotStored)));
    let orders = phone.touches(Touch::TryAgain);
    assert_eq!(sealing(&orders).1, params);
    phone.is_sealed(&orders);
    assert!(matches!(phone.making().page.stage, Stage::Unsaved { .. }));
}

/// The person believes that they have a file, so only Android's word that it's written ends this.
#[test]
fn an_unsaved_file_stays_in_the_bell_over_a_start_and_without_its_computer() {
    let mut phone = Phone::new();
    let orders = phone.approves();
    let row = |phone: &Phone| {
        let rows = phone.feature.waits();
        rows.iter().map(|row| row.code).collect::<Vec<_>>()
    };
    assert_eq!(row(&phone), ["file-unfinished"]);
    phone.is_sealed(&orders);
    assert_eq!(row(&phone), ["file-unsaved"]);
    let orders = phone.touches(Touch::Save);
    let (number, _) = androids(&orders);
    phone.hears(Event::Android(number, AndroidEnd::Cancelled));
    phone.facts = Arc::new(facts(&[computer(2, "attic", None)]));
    phone.hears(Event::Facts);
    assert_eq!(row(&phone), ["file-unsaved"]);

    phone.starts_anew();
    assert_eq!(row(&phone), ["file-unsaved"]);
    let opens = phone.feature.waits()[0].opens.clone();
    phone.hears(Event::Opened(PAGE, opens));
    let orders = phone.touches(Touch::Save);
    let (number, _) = androids(&orders);
    phone.hears(Event::Android(number, AndroidEnd::Saved));
    assert!(matches!(phone.making().page.stage, Stage::Saved { .. }));
    assert!(row(&phone).is_empty());
}

/// It says that a signature was given, and nothing else is known.
#[test]
fn a_line_that_cant_be_opened_keeps_its_card_from_a_second_signature() {
    let mut phone = Phone::new();
    phone.approves();
    phone.feature = Recovery::new(Random::system());
    let orders = (phone.feature).hears(Event::Facts, &phone.facts, phone.now);
    let [Order::Find(names)] = &orders[..] else {
        panic!("{orders:?}");
    };
    let found = Found::Value(phone.store[names].clone());
    let orders = (phone.feature).hears(Event::Found(names.clone(), found), &phone.facts, phone.now);
    let [Order::Find(line)] = &orders[..] else {
        panic!("{orders:?}");
    };
    phone.hears(Event::Found(line.clone(), Found::Unreadable));
    phone.opens_the_card();
    let page = &phone.making().page;
    assert_eq!(page.stage, Stage::Over(End::WasApproved));
    assert_eq!(page.make, Make::Past);
}

#[test]
fn a_locked_phone_shows_no_words_and_a_late_passkey_brings_none() {
    let mut phone = Phone::new();
    let (passkey, file) = file_from_elsewhere(&phone.vault);
    phone.passkey = passkey;
    let orders = phone.chooses(&file);
    phone.has_a_passkey(&orders);
    assert!(matches!(phone.opening(), Opening::Words { .. }));
    phone.hears(Event::Locked);
    assert!(matches!(phone.opening(), Opening::Start { .. }));

    let orders = phone.chooses(&file);
    let asked = androids(&orders).0;
    assert_eq!(phone.hears(Event::Locked), [Order::Forget(asked)]);
    phone.has_a_passkey(&orders);
    let is_empty = matches!(
        phone.opening(),
        Opening::Start {
            trouble: None,
            is_busy: false
        }
    );
    assert!(is_empty, "{:?}", phone.opening());
}

/// The screen has the last copy of the words, and they are wiped with it.
#[test]
fn nobody_holds_the_words_after_their_page() {
    let mut phone = Phone::new();
    let (passkey, file) = file_from_elsewhere(&phone.vault);
    phone.passkey = passkey;
    let orders = phone.chooses(&file);
    phone.has_a_passkey(&orders);
    let Opening::Words { words, .. } = phone.opening() else {
        panic!("{:?}", phone.opening());
    };
    let last = Arc::downgrade(words);
    phone.hears(Event::Input(PAGE, OnRecovery::Back));
    assert!(last.upgrade().is_none());
}

#[test]
fn what_isnt_a_recovery_file_is_named_and_no_passkey_is_asked_for() {
    let mut phone = Phone::new();
    let (_, file) = file_from_elsewhere(&phone.vault);
    let long = [&file[..], &[0; LARGEST_FILE]].concat();
    for file in [DIARY, &long[..=LARGEST_FILE], &file[..file.len() - 1]] {
        assert!(phone.chooses(file).is_empty());
        let Opening::Start { trouble, .. } = phone.opening() else {
            panic!("{:?}", phone.opening());
        };
        assert_eq!(*trouble, Some(Trouble::NotAFile));
        phone.hears(Event::Closed(PAGE));
    }
    let orders = phone.chooses(&file);
    let (number, _) = androids(&orders);
    phone.hears(Event::Android(number, AndroidEnd::NoneThere));
    let Opening::Start { trouble, .. } = phone.opening() else {
        panic!("{:?}", phone.opening());
    };
    assert_eq!(*trouble, Some(Trouble::NotOpened(NotOpened::NoPasskey)));
}

/// The vault names the other computer by what its vault is called, and only this phone knows what the person calls it.
#[test]
fn a_vault_that_is_kept_elsewhere_names_its_computer() {
    let mut phone = Phone::new();
    let orders = phone.approves();
    let attic = computer(2, "attic", None);
    let studio = phone.facts.computers[0].clone();
    phone.facts = Arc::new(facts(&[studio, attic.clone()]));
    let reply = json!({"result": {"error": {"class": "permanent", "code": "secret_home_elsewhere",
        "remedy_member": attic.vault.as_deref()}}});
    let end = TapEnd::Done(reply.to_string().into_bytes());
    phone.hears(Event::Tapped(sealing(&orders).0, end));
    let its = phone.making();
    assert!(matches!(its.page.stage, Stage::Over(End::Refused(_))));
    assert_eq!(its.remedy, Some(attic.name));
    let key = phone.vault.key_id();
    assert_eq!(its.short_key, Some(format!("{} {}", &key[..4], &key[4..8])));
    let passkey = format!("CortexKit recovery {}", &key[..8]);
    assert_eq!(its.passkey, Some(passkey));
}

/// The way from a card in the list to this page.
#[test]
fn a_card_of_this_kind_opens_its_page() {
    let studio = key(1);
    let recorded: Value = serde_json::from_str(CARD).expect("JSON");
    let kind = recorded["result"]["kind"].as_str().expect("a kind");
    let opens = Recovery::of_a_card(kind, &studio, "el_1");
    let page = OpenRecovery::Card {
        computer: studio.clone(),
        card: "el_1".into(),
    };
    assert_eq!(opens, Some(page));
    assert_eq!(Recovery::of_a_card("grant", &studio, "el_1"), None);
}

/// Nobody is there any more to say so, and the end of the question that was out isn't an answer.
#[test]
fn a_card_of_an_unpaired_computer_is_over_also_when_it_was_the_only_one() {
    let mut phone = Phone::new();
    let open = OpenRecovery::Card {
        computer: phone.card.computer.clone(),
        card: phone.card.id.as_str().into(),
    };
    let orders = phone.hears(Event::Opened(PAGE, open));
    let [Order::Ask { number, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    phone.facts = Arc::new(facts(&[]));
    phone.hears(Event::Facts);
    phone.hears(Event::Answered(*number, Err(Failure::Lost)));
    phone.passes(MINUTE);
    let Some(RecoveryPage::Card(page)) = &phone.shown else {
        panic!("{:?}", phone.shown);
    };
    assert_eq!(page.now, CardNow::NoLongerOpen);
}
