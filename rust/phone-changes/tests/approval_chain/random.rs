//! Everything at once: two computers with their cards, other devices, the app and an impatient person, all of them
//! unreliable, with a clock.
//!
//! The world knows what is really recorded and what was really on the screen. After every single event the rules of
//! [`World::check`] are looked at. In the end the world is well, and the page has to say what is true.
//!
//! Some cards have a text to read first, and the world knows which of them was on the screen to its end. Another device opens it,
//! too, openings are lost and come late, the app goes to the back at any moment, and Approvals starts again and forgets every text.
//!
//! There are four such worlds. In the second one most cards are answered with a signature. It has prompts that are cancelled or
//! never answered, a key that goes, sessions that end, the app's end at any moment, and behind the real chain of
//! `phone-changes` a vault for each computer that looks at every envelope by the rules of its owner.
//!
//! The third one is like the second, but most cards are about changed settings, and their asker changes them again at any moment, once
//! or several times. Then the old card is withdrawn, and a new one stands for it.
//!
//! In the fourth one the ordinary cards have choices that count on several computers. The person ticks while the computer is asked what
//! the ticks allow, and its answers come late, twice or not at all.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use phone_approval::{
    Action, Age, Allow, AnswerId, Answered, Approval, AtVault, By, Came, Check, CheckId, Checked,
    End, Ending, Event, Line, Listed, Millis, NoCheck, NoYes, NotHere, Opening, Page, Place,
    Reading, Sign, SignEnd, SignId, SignedLine, Signer, Signing, SigningHere, SignsFor, State, Tap,
    TextEnd, TextId, TextIs, ToTheVault, Version,
};
use phone_changes::{Call, ChangeId, ComputerId, Outcome, WhyNot};
use phone_signed::Facts;
use serde_json::{Value, json};

mod lasting;
mod taps;

use lasting::{Choices, Meant};
use taps::Taps;

use crate::signed_support::{
    Key, access_card, access_request, all_names, canonical, connection, decode, digest, digests_in,
    fleet_request, install, list_text, pairing, permission, request, request_at_home, session,
    settings, uses,
};
use crate::signed_world::{
    Chain, REFUSES, TROUBLES, VAULTS, Vault, Wants, is_for_good, place_of, ran,
};
use crate::support::{
    MINUTE, OTHER, OWN, Phone, Random, SECOND, bytes, cases, from_the_vault, json_of, with,
};

const COMPUTERS: [&str; 2] = ["computer-studio", "computer-attic"];
const IDS: [&str; 3] = ["el_1", "el_2", "el_3"];

/// A vault that this phone knows nothing of.
const STRANGER: &str = "fed-computer:99999999999999999999999999999999";

type CardKey = (String, String);

/// What most cards of a world are like.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cards {
    /// Their yes is a tap or a check.
    Ordinary,
    /// Their yes is a signature.
    Signed,
    /// They are about changed settings, which change again and again.
    Settings,
    /// They are ordinary, with choices that count on several computers.
    Lasting,
}

/// Who has answered a card.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Who {
    Us,
    Another,
}

/// A card as it really is.
#[derive(Clone, Debug)]
struct Truth {
    card: Value,
    /// Answered with a yes or a no, and by whom.
    answer: Option<(bool, Who)>,
    /// What it's signed for, if its yes is a signature.
    signed: Option<Filed>,
    /// What it was about before it asked for something else under the same id. A yes to that can still be on its way.
    earlier: Vec<Filed>,
    /// The text that has to be read before a yes.
    text: Option<String>,
    /// What stands behind the choices of an ordinary card.
    choices: Choices,
}

/// A text that this device has opened.
#[derive(Clone, Debug)]
struct Opened {
    key: CardKey,
    text: String,
    challenge: String,
}

/// What a signed card is about.
#[derive(Clone, Debug)]
struct Filed {
    /// The computer whose vault has filed the requests.
    vault: usize,
    /// The yes goes to that vault first.
    is_for_the_vault: bool,
    /// All or nothing.
    is_whole: bool,
    /// The ids of the requests.
    requests: Vec<String>,
    /// The permissions beside them, each with its id and the digest of its record.
    permissions: Vec<(String, String)>,
    /// Somebody has taken over the card's computer, and it files a request of the other one's vault.
    is_stolen: bool,
}

impl Filed {
    /// How many things a yes signs. All requests are in one envelope.
    fn things(&self) -> usize {
        self.permissions.len() + usize::from(self.is_for_the_vault)
    }

    /// Whether the permissions of this card are signed in the one way that is right for so many things.
    fn is_signed_by(&self, params: &Value) -> bool {
        let alone = params.get("grantSignatures").and_then(Value::as_array);
        let ids: Vec<&str> = (alone.into_iter().flatten())
            .map(|one| one["grant_id"].as_str().expect("an id"))
            .collect();
        let its_ids = self.permissions.iter().map(|(id, _)| id.as_str());
        let Some(list) = params.get("grantListSignature") else {
            let is_right = self.permissions.is_empty() || self.things() == 1;
            return is_right && its_ids.eq(ids);
        };
        let digests = digests_in(list);
        let is_in = |(_, digest): &(String, String)| digests.contains(digest);
        ids.is_empty()
            && !self.permissions.is_empty()
            && digests.len() == self.things()
            && self.permissions.iter().all(is_in)
    }
}

/// A yes from its tap to the signature.
#[derive(Debug)]
struct Ceremony {
    /// The page as it was at the tap.
    page: Page,
    /// The prompt that is open, and whether the right key signs.
    prompt: SignId,
    is_right: bool,
    bytes: Vec<u8>,
    tapped: Millis,
    /// Which key signs.
    by: u8,
    /// The finger is for the statement that introduces the second key.
    introduces: bool,
    /// When a finger was given for that, and the yes still waits.
    finger: Option<Millis>,
    /// The second key signs.
    is_tapped: bool,
    /// The time by the clock of each computer at the tap, and the phone's own.
    clocks: [i64; 2],
    real: i64,
    /// The phone knew the clock of the computer that checks it.
    knew_the_clock: bool,
}

/// Something on its way through the network.
#[derive(Clone, Debug)]
enum Way {
    /// A reading reaches the computer.
    Asks(phone_approval::ReadId, CardKey, Millis),
    /// The question what these ticks allow reaches the computer.
    AsksForTicks(phone_approval::ReadId, CardKey, Value, Millis),
    /// The list is asked for.
    Lists(String, Millis),
    /// The opening of a card's text reaches the computer.
    Opens(TextId, CardKey),
    /// An answer reaches the computer. With the number of the app's run that has sent it.
    Brings(AnswerId, CardKey, Value, Millis, u64),
    /// Whoever sends looks what became of an answer.
    Looks(AnswerId, CardKey, u64),
    /// Something of the chain reaches a computer.
    Sent(ChangeId, usize, Call, u64),
    /// Something reaches the chain.
    ForTheChain(phone_changes::Event),
    /// The second key reaches the computer of the card that waits for it. With the app's run.
    Introduces(SignId, usize, u8, u64),
    /// The chain's storage does the next thing.
    Writes,
    /// Something arrives at the phone.
    Arrives(Event),
    /// Android's check ends.
    Checked(CheckId, Checked),
    /// Android's prompt for a signature ends, or the second key has signed.
    Signed(SignId, SignEnd),
    /// A notice arrives. Its age counts from now.
    Notice(String, Value),
}

/// An answer that has gone out.
#[derive(Debug)]
struct Out {
    key: CardKey,
    round: u64,
    has_ended: bool,
    /// The second key has signed it.
    is_tapped: bool,
}

struct World {
    phone: Phone,
    random: Random,
    truths: BTreeMap<CardKey, Truth>,
    /// How each round of the settings has ended.
    rounds: BTreeMap<(CardKey, u64), (bool, Who)>,
    /// The cards that aren't kept any more.
    pruned: BTreeMap<CardKey, Truth>,
    ways: Vec<(Millis, Way)>,
    /// The next notice of a computer never overtakes the last one.
    notices: BTreeMap<String, Millis>,
    /// The clock of each computer runs ahead of the phone's by so much.
    ahead: [Millis; 2],
    has_clock: bool,
    /// The key of the open page.
    open: Option<CardKey>,
    /// The pages that the person has seen, with the time since when.
    seen: Vec<(Millis, Page)>,
    since: BTreeMap<Version, (Millis, String)>,
    /// The checks that are open, with the page on which each was asked for.
    checks: BTreeMap<CheckId, (Page, String)>,
    /// The checks that were ever used for an answer.
    used: BTreeSet<CheckId>,
    out: BTreeMap<AnswerId, Out>,
    counter: u64,
    is_well: bool,

    /// The app isn't in front.
    is_in_back: bool,
    /// The text of each card that the computer takes a yes for, as this device has opened it last.
    opened: BTreeMap<CardKey, Opened>,
    /// The same for the person's other device. Its challenge is good only there.
    opened_elsewhere: BTreeMap<CardKey, String>,
    /// What each opening has brought.
    brought: BTreeMap<TextId, Opened>,
    /// The texts that were handed out to the screen, and those whose end was on it.
    shown: BTreeSet<TextId>,
    read: BTreeSet<TextId>,
    /// The challenges of all texts whose end was ever on the screen. A yes can still be on its way when the app starts again.
    read_ever: BTreeSet<String>,
    /// What has happened with texts, recorded for later assertions.
    reached: BTreeSet<&'static str>,

    /// Most cards are answered with a signature.
    signs: bool,
    /// The ordinary cards have choices that count on several computers.
    lasts: bool,
    /// What each record stands for, by its digest.
    meant: BTreeMap<String, Meant>,
    /// The signatures for choices that have left, each with its card and option.
    given: Vec<(CardKey, String, Value)>,
    /// The rows whose end was on the screen.
    rows_read: BTreeSet<phone_approval::RowsId>,
    /// Most cards are about changed settings.
    changes_settings: bool,
    /// For each card about settings that stands for others: which ones.
    stands_for: BTreeMap<CardKey, Vec<String>>,
    /// The cards that another one stands for. They never wait again.
    replaced: BTreeSet<CardKey>,
    /// The cards that stand for others and that have come since the page was opened, each as it came last.
    heard: BTreeMap<CardKey, Value>,
    vaults: [Vault; 2],
    chain: Chain,
    /// Whether each computer has a session, and which one it is.
    sessions: [Option<u32>; 2],
    session_count: u32,
    /// The computers whose clock the phone knows.
    knows_clock: [bool; 2],
    /// Which key the phone has.
    key: u8,
    /// Why it can't sign at the moment.
    cannot: Option<NotHere>,
    /// What the page was told last about signing.
    told: Option<Signing>,
    ceremony: Option<Ceremony>,
    taps: Taps,
    /// Each statement that was ever filed, by its digest.
    statements: BTreeMap<String, Value>,
    /// The yeses that are with the chain, by card, without an end that allows another one. With their number, if they are
    /// from this run of the app.
    at_the_vault: BTreeMap<CardKey, Option<AnswerId>>,
    /// The cards of which a vault had allowed something before the app was started the last time. If the chain says nothing
    /// about one, nobody but its computer knows of it any more.
    allowed_before: BTreeSet<CardKey>,
    /// Goes up with each start of the app.
    run: u64,
    log: Vec<String>,
}

/// Whether the text on the card says that it's for every computer. The title says it, too, so that the page can be judged by
/// what is on it.
///
/// A signed card's title doesn't get here, and none is for every computer.
fn is_everywhere(page: &Page) -> bool {
    let what = page.what.as_ref().expect("the card is shown");
    what.title
        .as_ref()
        .is_some_and(|title| title.text.contains("everywhere"))
}

impl World {
    fn new(case: u64, cards: Cards) -> Self {
        let signs = cards != Cards::Ordinary;
        let mut random = Random::new(case);
        let clocks = [0, 0, 3 * MINUTE, -3 * MINUTE, 90 * MINUTE];
        let mut ahead = [clocks[random.below(5) as usize]; 2];
        if signs && random.one_in(2) {
            // The vault's computer can have another clock than the card's.
            ahead[1] = clocks[random.below(5) as usize];
        }
        let mut phone = Phone::new();
        phone.has_a_small_screen = true;
        let (chain, wants) = Chain::new(phone.now);
        assert!(wants.is_empty());
        let vaults = [(); 2].map(|()| Vault::new(random.one_in(2)));
        let taps = if cards == Cards::Lasting {
            Taps::new(true, &mut random)
        } else {
            Taps::new(false, &mut Random::new(0))
        };
        let mut world = Self {
            signs,
            lasts: cards == Cards::Lasting,
            meant: BTreeMap::new(),
            given: Vec::new(),
            rows_read: BTreeSet::new(),
            changes_settings: cards == Cards::Settings,
            stands_for: BTreeMap::new(),
            replaced: BTreeSet::new(),
            heard: BTreeMap::new(),
            vaults,
            chain,
            sessions: [None; 2],
            session_count: 0,
            knows_clock: [true; 2],
            key: 7,
            cannot: None,
            told: None,
            ceremony: None,
            taps,
            statements: BTreeMap::new(),
            at_the_vault: BTreeMap::new(),
            allowed_before: BTreeSet::new(),
            run: 0,
            rounds: BTreeMap::new(),
            phone,
            has_clock: random.one_in(2),
            random,
            truths: BTreeMap::new(),
            pruned: BTreeMap::new(),
            ways: Vec::new(),
            notices: BTreeMap::new(),
            ahead,
            open: None,
            seen: Vec::new(),
            since: BTreeMap::new(),
            checks: BTreeMap::new(),
            used: BTreeSet::new(),
            out: BTreeMap::new(),
            counter: 0,
            is_well: false,
            is_in_back: false,
            opened: BTreeMap::new(),
            opened_elsewhere: BTreeMap::new(),
            brought: BTreeMap::new(),
            shown: BTreeSet::new(),
            read: BTreeSet::new(),
            read_ever: BTreeSet::new(),
            reached: BTreeSet::new(),
            log: Vec::new(),
        };
        for computer in COMPUTERS {
            for id in &IDS[..2] {
                world.files(computer, id);
            }
        }
        for computer in 0..2 {
            world.session_begins(computer);
        }
        world
    }

    fn now(&self) -> Millis {
        self.phone.now.steady
    }

    /// The time by the clock of a computer.
    fn clock(&self, computer: &str) -> i64 {
        self.phone.now.real + self.ahead[place_of(computer)]
    }

    fn count(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    // ---- The computers ----

    fn files(&mut self, computer: &str, id: &str) {
        if self.signs && !self.lasts && !self.random.one_in(4) {
            return self.files_signed(computer, id);
        }
        let count = self.count();
        let clock = self.clock(computer);
        let is_everywhere = self.random.one_in(3);
        let title = if is_everywhere { "everywhere" } else { "here" };
        let mut card = json!({
            "elicitationId": id, "kind": "consent", "state": "pending", "createdAtMs": clock,
            "title": format!("Request {count} {title}"), "prompt": format!("May I do {count}?"),
            "facts": [{"label": "Number", "value": count.to_string()}],
            "requesterLabel": "reserved:example", "requesterName": "Garden Helper", "dedupKey": format!("key of {computer}"),
            "subject": {"agentId": "agent-lark", "label": "Lark"},
            "default": "no",
            "options": [
                {"id": "yes", "label": "Allow", "effect": "grant"},
                {"id": "no", "label": "Don't allow", "effect": "decline"},
                {"id": "danger", "label": "Allow everything", "effect": "grant", "group": "danger"},
            ],
        });
        if is_everywhere {
            card["appliesTo"] = json!("every_computer");
        }
        if self.random.one_in(3) {
            card["requirePresence"] = json!(true);
        } else if self.random.one_in(4) {
            card["options"][2]["require_presence"] = json!(true);
        }
        if !self.random.one_in(4) {
            card["expiresAtMs"] = json!(
                clock + [20 * SECOND, 2 * MINUTE, 10 * MINUTE][self.random.below(3) as usize]
            );
        }
        match self.random.below(4) {
            0 => card["kind"] = json!("tool_permission"),
            1 | 2 => self.chooses(&mut card),
            _ => {}
        }
        let mut text = None;
        let mut choices = Choices::default();
        if self.lasts && card["kind"] == "consent" {
            choices = self.has_choices(&mut card, clock);
        }
        // The world with signatures has rare ends of its own to reach, so texts stay out of it.
        if !self.signs && card["kind"] == "consent" && self.random.one_in(2) {
            text = Some(self.writes_a_text(&mut card));
            if self.random.one_in(2) {
                card["transientPreview"]["complete"] = json!(true);
                card["options"][2]["once"] = json!(true);
            }
        }
        let truth = Truth {
            card,
            answer: None,
            signed: None,
            earlier: Vec::new(),
            text,
            choices,
        };
        self.truths
            .insert((computer.to_owned(), id.to_owned()), truth);
    }

    /// Gives the card a new text. Most are as long as the last one, so that the card alone doesn't show that it's another.
    fn writes_a_text(&mut self, card: &mut Value) -> String {
        let text = format!("Letter {:6}\n\tHi Zoë \u{202e}", self.count());
        card["transientPreview"]["label"] = json!("Letter");
        card["transientPreview"]["bytes"] = json!(text.len());
        text
    }

    /// A card whose yes is a signature.
    fn files_signed(&mut self, computer: &str, id: &str) {
        let is_settings = self.changes_settings && !self.random.one_in(4);
        let sort = if is_settings { 0 } else { self.random.below(7) };
        let truth = self.signed_card(computer, id, sort);
        self.truths
            .insert((computer.to_owned(), id.to_owned()), truth);
    }

    fn signed_card(&mut self, computer: &str, id: &str, sort: u64) -> Truth {
        let here = place_of(computer);
        let clock = self.clock(computer);
        let mut filed = Filed {
            vault: here,
            is_for_the_vault: false,
            is_whole: false,
            requests: Vec::new(),
            permissions: Vec::new(),
            is_stolen: sort != 0 && sort != 3 && self.random.one_in(6),
        };
        if filed.is_stolen {
            filed.vault = 1 - here;
        }
        let how_many = 1 + self.random.below(3);
        let mut card = match sort {
            0 => with(settings(0), |card| {
                let digest = json!(format!("sha256:{}", self.count()));
                card["configPlan"]["plan_digest"] = digest;
            }),
            1 | 2 => {
                let is_elsewhere = sort == 2 && self.random.one_in(2);
                filed.vault = if is_elsewhere || filed.is_stolen {
                    1 - here
                } else {
                    here
                };
                filed.is_for_the_vault = sort == 2;
                let asks: Vec<Value> = (0..how_many)
                    .map(|_| self.request(&mut filed, here, sort == 1))
                    .collect();
                uses(&asks)
            }
            3 => {
                let all: Vec<Value> = (0..1 + self.random.below(4))
                    .map(|_| self.permission(&mut filed, clock))
                    .collect();
                filed.is_whole = true;
                install(&all, &[])
            }
            4 | 5 => {
                let is_fleet = sort == 5;
                let permissions: Vec<Value> = (0..if is_fleet { self.random.below(3) } else { 0 })
                    .map(|_| self.permission(&mut filed, clock))
                    .collect();
                filed.is_for_the_vault = true;
                filed.is_whole = true;
                let asks: Vec<Value> = (0..how_many)
                    .map(|_| {
                        let says = connection(self.count() as u32, is_fleet);
                        self.asks_the_vault(&mut filed, says)
                    })
                    .collect();
                install(&permissions, &asks)
            }
            _ => {
                filed.is_for_the_vault = true;
                filed.is_whole = true;
                let count = self.count();
                let says = with(access_request(clock), |says| {
                    says["request_id"] = json!(format!("{count:064x}"));
                });
                access_card(&self.asks_the_vault(&mut filed, says))
            }
        };
        card["elicitationId"] = json!(id);
        card["createdAtMs"] = json!(clock);
        let ends = [MINUTE, 10 * MINUTE, 20 * MINUTE];
        card["expiresAtMs"] = json!(clock + self.random.of(&ends));
        card["dedupKey"] = json!(format!("key of {computer}"));
        Truth {
            card,
            answer: None,
            signed: Some(filed),
            earlier: Vec::new(),
            text: None,
            choices: Choices::default(),
        }
    }

    /// What a Fonso asks for, on a new computer or on an older one.
    fn request(&mut self, filed: &mut Filed, here: usize, is_fleet: bool) -> Value {
        let number = self.count() as u32;
        let mut says = if is_fleet {
            fleet_request(number)
        } else if filed.vault != here && !(filed.is_stolen && self.random.one_in(2)) {
            with(request_at_home(number), |says| {
                // A stolen one was forwarded to somebody else.
                let asked_from = if filed.is_stolen {
                    STRANGER
                } else {
                    VAULTS[here]
                };
                says["asking_member_id"] = json!(asked_from);
            })
        } else {
            request(number)
        };
        if !is_fleet {
            match self.random.below(6) {
                0 => {
                    says["coverage"] = json!("agent_and_workers");
                    says["durations"] = json!(["permanent"]);
                }
                1 => says["durations"] = json!(["once"]),
                2 => says["durations"] = json!(["hour", "session"]),
                _ => {}
            }
        }
        self.asks_the_vault(filed, says)
    }

    /// Files a statement with its vault, with an end of its own.
    fn asks_the_vault(&mut self, filed: &mut Filed, mut says: Value) -> Value {
        let vault = filed.vault;
        let clock = self.clock(COMPUTERS[vault]);
        let is_access = says["v"] == "ck-vault-access-statement/v1";
        let member = if is_access { "computer" } else { "member_id" };
        says[member] = json!(VAULTS[vault]);
        if !is_access {
            let ends = [MINUTE, 3 * MINUTE, 10 * MINUTE, 10 * MINUTE];
            says["request_expires_at_ms"] = json!(clock + self.random.of(&ends));
        }
        let refuses = self.random.one_in(6).then(|| *self.random.of(&REFUSES));
        self.vaults[vault].is_asked(&says, refuses);
        let id = says["request_id"].as_str().expect("an id").to_owned();
        filed.requests.push(id);
        self.statements
            .insert(digest(&canonical(&says)), says.clone());
        says
    }

    fn permission(&mut self, filed: &mut Filed, clock: i64) -> Value {
        let number = self.count() as u32;
        let permission = permission(number, clock);
        let record = digest(&decode(&permission["grant"]["record_b64url"]));
        filed.permissions.push((format!("{number:032x}"), record));
        permission
    }

    /// The same card asks for something else, under the same id.
    fn asks_for_something_else(&mut self, key: &CardKey, truth: &mut Truth) {
        let kind = truth.card["kind"].as_str().expect("a word");
        if kind == "config_plan" {
            let count = self.count();
            truth.card["configPlan"]["base_revision"] = json!(count.to_string());
            return;
        }
        let sort = match kind {
            "secret_use" => 1 + self.random.below(2),
            "flow_install" => 3 + self.random.below(3),
            _ => 6,
        };
        let new = self.signed_card(&key.0, &key.1, sort);
        // What this phone has been allowed for the old one stays allowed.
        let old = truth.signed.as_ref().expect("it's a signed one");
        if self.is_granted(old) || self.at_the_vault.contains_key(key) {
            return;
        }
        let mut earlier = std::mem::take(&mut truth.earlier);
        earlier.extend(truth.signed.take());
        *truth = Truth {
            card: with(new.card, |card| {
                card["expiresAtMs"] = truth.card["expiresAtMs"].clone();
            }),
            earlier,
            ..new
        };
    }

    /// Everything that a card was ever about.
    fn filings(&self, key: &CardKey) -> impl Iterator<Item = &Filed> {
        let truth = self.truths.get(key).or_else(|| self.pruned.get(key));
        (truth.into_iter()).flat_map(|truth| truth.signed.iter().chain(&truth.earlier))
    }

    /// A vault has allowed something of this card because of a yes of this phone.
    fn is_granted(&self, filed: &Filed) -> bool {
        let requests = &self.vaults[filed.vault].requests;
        filed.requests.iter().any(|id| requests[id].is_ours())
    }

    /// A yes of this phone has counted: something of it is allowed, or for an automation all of it at once. A part of that
    /// alone counts for nothing, and the one who asked takes it back.
    fn has_granted(&self, key: &CardKey) -> bool {
        self.filings(key).any(|filed| self.is_allowed(filed))
    }

    fn is_allowed(&self, filed: &Filed) -> bool {
        if !filed.is_for_the_vault {
            return false;
        }
        let requests = &self.vaults[filed.vault].requests;
        let mut by = filed.requests.iter().map(|id| &requests[id]);
        if filed.is_whole {
            let first = requests[&filed.requests[0]].decided_by.clone();
            by.all(|request| request.is_ours() && request.decided_by == first)
        } else {
            by.any(crate::signed_world::Request::is_ours)
        }
    }

    /// Gives the card new things to choose, and a new digest, which the label names, too.
    fn chooses(&mut self, card: &mut Value) {
        let count = self.count();
        let things: Vec<Value> = (0..4)
            .filter(|_| !self.random.one_in(3))
            .map(|thing| json!({"id": format!("thing-{thing}"), "label": format!("Thing {thing}")}))
            .collect();
        if things.is_empty() {
            return;
        }
        card["picksDigest"] = json!(format!("digest {count}"));
        card["cardPicks"] = json!({"sections": [
            {"key": "things", "kind": "thing", "label": format!("digest {count}"), "min": 1, "max": things.len(), "options": things},
        ]});
    }

    /// The card as the computer gives it out now.
    fn served(&self, computer: &str, card: &Value) -> Value {
        with(card.clone(), |card| {
            forgets_the_text(card);
            self.says_which_key(computer, card);
            if self.has_clock {
                card["servedAtMs"] = json!(self.clock(computer));
            }
        })
    }

    /// What has run out by the computer's clock.
    fn sweeps(&mut self) {
        let real = self.phone.now.real;
        let mut over = Vec::new();
        for (key, truth) in &mut self.truths {
            let clock = real + self.ahead[place_of(&key.0)];
            let is_over = truth.card["expiresAtMs"]
                .as_i64()
                .is_some_and(|end| end <= clock);
            if truth.card["state"] == "pending" && is_over {
                truth.card["state"] = json!("expired");
                over.push(key.clone());
            }
        }
        for key in over {
            self.tells(&key);
        }
    }

    /// A notice about a card goes out, or is lost with its watch.
    fn tells(&mut self, key: &CardKey) {
        if self.random.one_in(4) {
            return;
        }
        let Some(truth) = self.truths.get(key) else {
            return;
        };
        let card = self.served(&key.0, &truth.card);
        let last = self.notices.get(&key.0).copied().unwrap_or(0);
        let at = last.max(self.now() + self.delay());
        self.notices.insert(key.0.clone(), at);
        self.ways.push((at, Way::Notice(key.0.clone(), card)));
    }

    /// The settings of a computer change again while a card about them waits, once or several times in a row. Each time that card is
    /// withdrawn, and a new one stands for it and for all before it.
    fn settings_change(&mut self) {
        let waits = |(_, truth): &(&CardKey, &Truth)| {
            truth.card["state"] == "pending" && truth.card["kind"] == "config_plan"
        };
        let all = self.truths.iter().filter(waits);
        let all: Vec<CardKey> = all.map(|(key, _)| key.clone()).collect();
        if all.is_empty() {
            return;
        }
        let mut key = self.random.of(&all).clone();
        for _ in 0..1 + self.random.below(3) {
            let old = self.truths.get_mut(&key).expect("it waits");
            old.card["state"] = json!("withdrawn");
            self.tells(&key);
            let before = self.stands_for.get(&key).cloned().unwrap_or_default();
            let mut names = vec![key.1.clone()];
            names.extend(before);
            names.truncate(16);

            let id = format!("el_{}", 100 + self.count());
            let mut new = self.signed_card(&key.0, &id, 0);
            new.card["replaces"] = json!(names);
            if self.random.one_in(2) {
                let card = new.card.as_object_mut().expect("a card");
                card.remove("expiresAtMs");
            }
            self.replaced.insert(key.clone());
            key.1 = id;
            self.stands_for.insert(key.clone(), names);
            self.truths.insert(key.clone(), new);
            self.tells(&key);
        }
    }

    /// Whether one card stands for another, also over cards between them.
    fn is_newer(&self, new: &CardKey, old: &CardKey) -> bool {
        let names = self.stands_for.get(new).into_iter().flatten();
        let mut names = names.map(|id| (new.0.clone(), id.clone()));
        names.any(|name| name == *old || self.is_newer(&name, old))
    }

    /// Any card, also one that has ended or isn't kept any more.
    fn any_card(&mut self) -> CardKey {
        let keys = self.truths.keys().chain(self.pruned.keys());
        let keys: Vec<CardKey> = keys.cloned().collect();
        self.random.of(&keys).clone()
    }

    /// Something happens to a card without this phone.
    fn changes(&mut self) {
        if self.changes_settings && self.random.one_in(3) {
            return self.settings_change();
        }
        let mut key = (
            self.random.of(&COMPUTERS).to_string(),
            self.random.of(&IDS).to_string(),
        );
        if self.changes_settings && self.random.one_in(2) {
            key = self.any_card();
        }
        let (computer, id) = (&*key.0.clone(), &*key.1.clone());
        let clock = self.clock(computer);
        let Some(mut truth) = self.truths.remove(&key) else {
            // An id is never given twice.
            if self.pruned.contains_key(&key) {
                return;
            }
            if self.random.one_in(4) {
                self.files(computer, id);
                self.tells(&key);
            }
            return;
        };
        if truth.card["state"] == "pending" {
            match self.random.below(10) {
                0 => self.answers_elsewhere(&key, &mut truth, clock),
                1 => truth.card["state"] = json!("withdrawn"),
                // The asker renews its wait. That's no change.
                2 | 3 => truth.card["blockUntilMs"] = json!(clock + 30 * SECOND),
                // This isn't allowed under the same id either.
                4 | 9 if truth.text.is_some() => {
                    truth.text = Some(self.writes_a_text(&mut truth.card));
                    self.opened.remove(&key);
                }
                4 | 5 if self.lasts && truth.card["kind"] == "consent" => {
                    let card = truth.card.as_object_mut().expect("a card");
                    for name in ["cardPicks", "picksDigest", "signatureList"] {
                        card.remove(name);
                    }
                    let options = truth.card["options"].as_array_mut().expect("a list");
                    options.retain(|option| option["id"] != "always");
                    truth.choices = self.has_choices(&mut truth.card, clock);
                }
                // Its computer is updated, or goes back to an older version.
                9 if self.lasts => truth.card["signatureList"] = json!(self.random.one_in(2)),
                4 if truth.card["cardPicks"].is_object() => self.chooses(&mut truth.card),
                // This isn't allowed under the same id. The page has to notice it all the same.
                4 if truth.signed.is_some() => self.asks_for_something_else(&key, &mut truth),
                5 => truth.card["prompt"] = json!(format!("May I do {}?", self.count())),
                6 => truth.card["requirePresence"] = json!(self.random.one_in(2)),
                7 if truth.card["expiresAtMs"].is_number() => {
                    truth.card["expiresAtMs"] = json!(clock + 5 * MINUTE)
                }
                8 => truth.card["noAnswer"] = json!("Nothing happens."),
                _ => {}
            }
        } else if truth.card["kind"] == "config_plan"
            && !self.replaced.contains(&key)
            && self.random.one_in(2)
        {
            // The last approval couldn't be checked, or the settings were filed again for another reason.
            let round = truth.card["round"].as_u64().unwrap_or(0) + 1;
            let mut card = with(settings(round), |card| {
                card["elicitationId"] = json!(id);
                card["configPlan"] = truth.card["configPlan"].clone();
                card["createdAtMs"] = json!(clock);
                card["expiresAtMs"] = json!(clock + 5 * MINUTE);
            });
            if let Some(names) = truth.card.get("replaces") {
                card["replaces"] = names.clone();
            }
            if self.random.one_in(2) {
                card["unverified"] = json!({"code": "signature", "reported_at_ms": clock});
            }
            truth.card = card;
            truth.answer = None;
        } else if truth.card["state"] == "answered" && self.random.one_in(3) {
            truth.card["execution"] = json!("executed");
        } else if self.random.one_in(12) {
            // It isn't kept any more.
            self.pruned.insert(key, truth);
            return;
        }
        self.truths.insert(key.clone(), truth);
        self.tells(&key);
    }

    /// The person answers on another device.
    fn answers_elsewhere(&mut self, key: &CardKey, truth: &mut Truth, clock: i64) {
        let is_yes = self.random.one_in(2);
        let mut option = if is_yes { "yes" } else { "no" };
        if let Some(filed) = &truth.signed {
            option = match truth.card["kind"].as_str() {
                _ if !is_yes => "decline",
                Some("config_plan") => "approve",
                _ => "allow",
            };
            if is_yes && filed.is_for_the_vault {
                let requests = &mut self.vaults[filed.vault].requests;
                let is_free = |id: &String| requests[id].decided_by.is_none();
                if !filed.requests.iter().all(is_free) {
                    // The vault has heard this phone's yes before.
                    return;
                }
                for id in &filed.requests {
                    let request = requests.get_mut(id).expect("it was filed");
                    request.decided_by = Some("another".to_owned());
                    request.is_granted = true;
                }
            }
        }
        record(&mut truth.card, option, Some(OTHER), clock);
        truth.answer = Some((is_yes, Who::Another));
        self.notes(key, truth);
    }

    /// Remembers how this round has ended. A page can still be about it when the next one waits.
    fn notes(&mut self, key: &CardKey, truth: &Truth) {
        if let Some(answer) = truth.answer {
            let round = round_of(&truth.card);
            self.rounds.insert((key.clone(), round), answer);
        }
    }

    /// The computer answers a reading.
    fn reads(&self, key: &CardKey, age: Age) -> Reading {
        match self.truths.get(key) {
            Some(truth) => {
                let card = self.served(&key.0, &truth.card);
                Reading::Answered(bytes(&json!({ "result": card })), age)
            }
            None => Reading::Refused("elicitation_not_found".to_owned(), age),
        }
    }

    /// The computer takes an answer, by the rules of the real one.
    fn takes(&mut self, key: &CardKey, params: &Value) -> Value {
        if (self.truths.get(key)).is_some_and(|truth| truth.signed.is_some()) {
            return self.takes_signed(key, params);
        }
        let clock = self.clock(&key.0);
        if !self.truths.contains_key(key) {
            return json!({"ok": false, "code": "not_found"});
        }
        let is_signed = lasting::signature_of(params).is_some();
        let tapped = self.tapped_with(params);
        let is_same = self.is_the_same_signature(key, params);
        // Only a choice that is out of date has a wrong one, and then the ticks or the option were for another card.
        let wrong_signature = (self.lasts && params["choiceId"] != "no")
            .then(|| self.refuses_the_signature(key, params))
            .flatten();
        let asks = {
            let card = &self.truths[key].card;
            let mut own = card["options"].as_array().into_iter().flatten();
            let own = own.find(|one| one["id"] == params["choiceId"]);
            card["requirePresence"] == true
                || own.is_some_and(|own| own["require_presence"] == true)
        };
        let is_a_bad_tap = tapped.is_some_and(|signer| !self.takes_a_tap(&key.0, &signer, asks));
        let truth = self.truths.get_mut(key).expect("it's there");
        let card = &mut truth.card;
        let option = params["choiceId"]
            .as_str()
            .expect("an answer names an option");
        let code = if card["state"] != "pending" {
            if card["answeredChoiceId"] == option && card["kind"] != "tool_permission" && is_same {
                return json!({"ok": true, "alreadyAnswered": true, "elicitation": told(card)});
            }
            "conflict"
        } else if self.random.one_in(20) {
            *self.random.of(&[
                "access_wrong_leg",
                "elicitation_choice_not_offered",
                "elicitation_operator_required",
                "elicitation_presence_required",
                "cancelled",
                "consent_unavailable",
                "someday",
            ])
        } else {
            let is_yes = option != "no";
            let word = params.get("previewChallenge").and_then(Value::as_str);
            assert!(is_yes || word.is_none(), "a no carries nothing");
            let opened = self.opened.get(key);
            let elsewhere = self.opened_elsewhere.get(key).map(String::as_str);
            assert!(
                word.is_none() || word != elsewhere,
                "it's the other device's"
            );
            if is_yes && truth.text.is_some() && word.is_none() {
                "elicitation_preview_required"
            } else if is_yes && word != opened.map(|its| its.challenge.as_str()) {
                self.reached.insert("a yes with an old text");
                "elicitation_card_changed"
            } else if is_yes && is_signed && asks && self.random.one_in(5) {
                // The computer doesn't know the key, or not any more.
                "elicitation_presence_required"
            } else if is_yes && params.get("picksDigest") != card.get("picksDigest") {
                "elicitation_card_changed"
            } else if is_yes && wrong_signature.is_some() {
                self.reached.insert("a signature for another card");
                "elicitation_invalid_answer"
            } else if is_yes
                && (is_a_bad_tap || asks && params["userPresence"] != "verified" && !is_signed)
            {
                "elicitation_presence_required"
            } else {
                let device = (card["kind"] != "tool_permission").then_some(OWN);
                record(card, option, device, clock);
                if let Some(opened) = opened.filter(|_| is_yes) {
                    // This is what all of it is for.
                    assert_eq!(Some(&opened.text), truth.text.as_ref());
                    let was_read = self.read_ever.contains(&opened.challenge);
                    assert!(was_read, "nobody has read {opened:?}");
                    self.reached.insert("a yes with its text");
                }
                if is_yes && let Some(selections) = params.get("selections") {
                    card["selections"] = selections.clone();
                }
                truth.answer = Some((is_yes, Who::Us));
                let card = told(&truth.card);
                let reply = json!({"ok": true, "alreadyAnswered": false, "elicitation": card});
                self.takes_the_signature(key, params);
                self.tells(key);
                return reply;
            }
        };
        json!({"ok": false, "code": code, "elicitation": told(card)})
    }

    /// The computer opens a text for this device.
    fn opens_a_text(&mut self, number: TextId, key: &CardKey) -> TextEnd {
        let refused = |code: &str| TextEnd::Refused(code.to_owned());
        let Some(truth) = self.truths.get(key) else {
            return refused("elicitation_not_found");
        };
        let Some(text) = &truth.text else {
            return refused("elicitation_invalid_request");
        };
        if truth.card["state"] != "pending" {
            return refused("elicitation_not_pending");
        }
        let text = text.clone();
        if self.is_lost(25) {
            return refused("elicitation_operator_required");
        }
        let challenge = format!("challenge {}", self.count());
        let result = json!({"label": "Letter", "text": text, "challenge": challenge});
        let key = key.clone();
        let opened = Opened {
            key: key.clone(),
            text,
            challenge,
        };
        // Whatever this device has opened before counts no more.
        self.opened.insert(key, opened.clone());
        self.brought.insert(number, opened);
        TextEnd::Answered(bytes(&json!({ "result": result })))
    }

    /// The person has the card open on another device, too. What this phone has opened stays as good as it was.
    fn another_device_opens_a_text(&mut self) {
        let is_there = |(_, truth): &(&CardKey, &Truth)| {
            truth.card["state"] == "pending" && truth.text.is_some()
        };
        let keys: Vec<CardKey> = (self.truths.iter())
            .filter(is_there)
            .map(|(key, _)| key.clone())
            .collect();
        if !keys.is_empty() {
            let key = self.random.of(&keys).clone();
            let challenge = format!("challenge {}", self.count());
            self.opened_elsewhere.insert(key, challenge);
            self.reached.insert("a text on two devices");
        }
    }

    /// Approvals starts again. It has kept no text, so every card that has one is over.
    fn approvals_start_again(&mut self) {
        let computer = *self.random.of(&COMPUTERS);
        self.opened.retain(|key, _| key.0 != computer);
        self.opened_elsewhere.retain(|key, _| key.0 != computer);
        let mut over = Vec::new();
        for (key, truth) in &mut self.truths {
            let waits = truth.card["state"] == "pending" && truth.text.is_some();
            if key.0 == computer && waits {
                truth.card["state"] = json!("withdrawn");
                over.push(key.clone());
            }
        }
        for key in over {
            self.tells(&key);
        }
    }

    /// The same for a card whose yes is a signature. It comes from the page, or from the chain when a vault has allowed it.
    fn takes_signed(&mut self, key: &CardKey, params: &Value) -> Value {
        let clock = self.clock(&key.0);
        let Some(mut truth) = self.truths.remove(key) else {
            return json!({"ok": false, "code": "not_found"});
        };
        let reply = self.takes_a_signature(params, &mut truth, clock);
        if reply["alreadyAnswered"] == false {
            self.notes(key, &truth);
        }
        self.truths.insert(key.clone(), truth);
        if reply["alreadyAnswered"] == false {
            self.tells(key);
        }
        reply
    }

    fn takes_a_signature(&mut self, params: &Value, truth: &mut Truth, clock: i64) -> Value {
        let filed = truth.signed.clone().expect("it's a signed one");
        let card = &mut truth.card;
        let option = params["choiceId"].as_str().expect("a word");
        let is_settings = card["kind"] == "config_plan";
        if is_settings {
            // The round goes with both answers.
            assert!(params["expectedRound"].is_u64(), "{params}");
            if params["expectedRound"] != json!(round_of(card)) {
                return json!({"ok": false, "code": "round_changed"});
            }
        }
        if card["state"] != "pending" {
            if card["answeredChoiceId"] == option {
                return json!({"ok": true, "alreadyAnswered": true, "elicitation": card});
            }
            return json!({"ok": false, "code": "conflict", "elicitation": card});
        }
        let is_yes = option != "decline";
        if !is_yes {
            for name in [
                "envelope_b64url",
                "signature_b64url",
                "grantSignatures",
                "grantListSignature",
            ] {
                assert_eq!(params.get(name), None, "a no has no signature");
            }
        } else {
            // It may be a yes to what the card was about before. The computer compares.
            let is_about = |filed: &Filed| {
                let is_right = !filed.is_for_the_vault || self.is_allowed(filed);
                is_right && filed.is_signed_by(params)
            };
            let is_old = truth.earlier.iter().any(is_about);
            assert!(
                is_about(&filed) || is_old,
                "the vault hasn't allowed it, or not each permission is signed\n{}",
                self.story()
            );
            if !is_about(&filed) {
                return json!({"ok": false, "code": "elicitation_invalid_choice"});
            }
            if !filed.is_for_the_vault && self.random.one_in(10) {
                let code = *self
                    .random
                    .of(&["statement_reused", "someday", "cancelled"]);
                return json!({"ok": false, "code": code});
            }
        }
        record(card, option, Some(OWN), clock);
        truth.answer = Some((is_yes, Who::Us));
        json!({"ok": true, "alreadyAnswered": false, "elicitation": truth.card})
    }

    // ---- The chain, the vaults and what the phone signs with ----

    fn session_begins(&mut self, computer: usize) {
        self.session_count += 1;
        self.sessions[computer] = Some(self.session_count);
        self.hears_of_the_second_key(computer);
        self.chain_hears(phone_changes::Event::SessionUp(ComputerId(computer as u32)));
    }

    fn session_ends(&mut self, computer: usize) {
        self.sessions[computer] = None;
        self.chain_hears(phone_changes::Event::SessionDown(ComputerId(
            computer as u32,
        )));
    }

    fn chain_hears(&mut self, event: phone_changes::Event) {
        self.log.push(format!("{} chain {event:?}", self.now()));
        let wants = self.chain.hears(event, self.phone.now);
        self.chain_wants(wants);
    }

    fn chain_wants(&mut self, wants: Vec<Wants>) {
        for want in wants {
            self.log.push(format!("    chain -> {want:?}"));
            match want {
                Wants::Tells(news) => {
                    use phone_approval::VaultStage as Stage;
                    let key = (news.computer.clone(), news.id.clone());
                    self.allowed_before.remove(&key);
                    match news.stage {
                        Stage::Asking | Stage::Unsure | Stage::Telling | Stage::MayBeAllowed => {
                            self.at_the_vault.entry(key).or_insert(None);
                        }
                        _ => {
                            self.at_the_vault.remove(&key);
                        }
                    }
                    self.happens(Event::Vault(news));
                }
                Wants::Hands(number, end) => {
                    if end == phone_approval::Handed::NotSent {
                        self.at_the_vault.retain(|_, at| *at != Some(number));
                    }
                    self.happens(Event::Handed(number, end));
                }
                Wants::Sends(change, computer, call) => {
                    self.sends(Way::Sent(change, computer, call, self.run));
                }
                Wants::Registers(computer) => {
                    self.vaults[computer].knows_the_phone = true;
                    let id = ComputerId(computer as u32);
                    self.sends(Way::ForTheChain(phone_changes::Event::Registered(id)));
                }
                Wants::Writes => {
                    // The storage does one thing after the other.
                    let at = self.now() + self.random.below(300) as Millis;
                    self.ways.push((at, Way::Writes));
                }
            }
        }
    }

    /// Something of the chain gets to a computer, or doesn't.
    fn reaches(&mut self, change: ChangeId, computer: usize, call: &Call, run: u64) {
        let is_away = self.sessions[computer].is_none();
        let outcome = if is_away || self.is_lost(8) {
            if is_away || self.random.one_in(2) {
                Outcome::DidNotRun(WhyNot::NotReady)
            } else {
                Outcome::Unknown
            }
        } else {
            let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
            let reply = match (call.service, call.operation) {
                ("claustrum", operation) => {
                    let clock = self.clock(COMPUTERS[computer]);
                    let key = Key::new(self.key);
                    let is_access = operation == "access.approve";
                    self.vaults[computer].approve(is_access, &params, &key, clock)
                }
                ("cingulate", "consent.answer") => {
                    let id = params["elicitationId"].as_str().expect("an id").to_owned();
                    let key = (COMPUTERS[computer].to_owned(), id);
                    self.takes(&key, &params)
                }
                other => panic!("{other:?}"),
            };
            if self.is_lost(4) {
                Outcome::Unknown
            } else {
                ran(&reply)
            }
        };
        if run == self.run {
            let ended = phone_changes::Event::Ended(change, outcome);
            self.sends(Way::ForTheChain(ended));
        }
    }

    /// Tells the page whether this phone may sign, as the core will do it: whenever that or the question changes.
    fn tells_who_signs(&mut self) {
        self.makes_a_second_key();
        let about = self.phone.approval.signs_for();
        let signing = about.map(|about| self.signing(about));
        if signing.is_none() {
            self.told = None;
        }
        // Now and then it takes until the next event. Only that the second key is introduced now is always told at once, as the core does it.
        // Otherwise the page would ask for a finger to introduce the same key again.
        let can_wait = !self.is_well && !self.still_thinks_the_second_key_is_new();
        if signing == self.told || (can_wait && self.random.one_in(4)) {
            return;
        }
        self.told.clone_from(&signing);
        if let Some(signing) = signing {
            self.happens(Event::Signing(signing));
        }
    }

    fn signing(&self, about: SignsFor) -> Signing {
        let card = place_of(&about.computer);
        let vault = about.vault.as_ref().map(|first| {
            let id = first.vault.as_ref().expect("each names one");
            VAULTS.iter().position(|vault| vault == id).expect("known")
        });
        let checks = vault.unwrap_or(card);
        let here = if let Some(why) = &self.cannot {
            SigningHere::Not(why.clone())
        } else if self.sessions[card].is_none() {
            SigningHere::Not(NotHere::Preparing)
        } else if vault.is_some() && self.sessions[checks].is_none() {
            SigningHere::Not(NotHere::VaultIsAway)
        } else {
            SigningHere::Ready(Box::new(Signer {
                key: Key::new(self.key).public(),
                pairing: Some(pairing()),
                session: self.sessions[card].map(session),
            }))
        };
        let ahead = self.phone.now.real - self.phone.now.steady + self.ahead[checks];
        Signing {
            about,
            here,
            clock: self.knows_clock[checks].then_some(ahead),
            second: self.second_key(card),
        }
    }

    /// The app ends and is started again.
    fn starts_again(&mut self) {
        self.log
            .push(format!("{} THE APP STARTS AGAIN", self.now()));
        self.run += 1;
        let is_left = |way: &Way| {
            matches!(
                way,
                Way::Brings(..) | Way::Notice(..) | Way::Sent(_, _, _, _)
            )
        };
        self.ways.retain(|(_, way)| is_left(way));
        self.phone.approval = Approval::new(self.phone.now);
        self.open = None;
        self.seen.clear();
        self.since.clear();
        self.checks.clear();
        self.used.clear();
        self.out.clear();
        self.is_in_back = false;
        self.brought.clear();
        self.shown.clear();
        self.read.clear();
        self.rows_read.clear();
        self.told = None;
        self.ceremony = None;
        self.app_forgets_refused_taps();
        self.at_the_vault.clear();
        let keys = self.truths.keys().chain(self.pruned.keys()).cloned();
        let allowed = keys.filter(|key| self.has_granted(key));
        self.allowed_before = allowed.collect();
        self.sessions = [None; 2];
        let wants = self.chain.starts(self.phone.now);
        self.chain_wants(wants);
        for computer in 0..2 {
            self.session_begins(computer);
        }
    }

    /// Something happens to what the phone signs with, or to a vault.
    fn sets_up(&mut self) {
        let computer = self.random.below(2) as usize;
        match self.random.below(8) {
            0 | 1 => self.session_ends(computer),
            2 | 3 => {
                if self.sessions[computer].is_none() {
                    self.session_begins(computer);
                }
            }
            4 => self.knows_clock[computer] = !self.knows_clock[computer],
            5 => {
                let reasons = [
                    NotHere::Preparing,
                    NotHere::NoScreenLock,
                    NotHere::NotAccepted,
                    NotHere::VaultRefusesThisPhone,
                ];
                self.cannot = (self.random.one_in(4)).then(|| self.random.of(&reasons).clone());
            }
            6 => self.vaults[computer].knows_the_phone = false,
            _ => {
                let trouble = self.random.one_in(3).then(|| *self.random.of(&TROUBLES));
                self.vaults[computer].trouble = trouble;
            }
        }
        self.tells_who_signs();
    }

    // ---- The network and Android ----

    fn delay(&mut self) -> Millis {
        if self.is_well {
            return 100;
        }
        [0, 10, 300, 2 * SECOND, 25 * SECOND][self.random.below(5) as usize]
    }

    fn sends(&mut self, way: Way) {
        let at = self.now() + self.delay();
        self.ways.push((at, way));
    }

    fn is_lost(&mut self, one_in: u64) -> bool {
        !self.is_well && self.random.one_in(one_in)
    }

    fn age(&self, asked: Millis) -> Age {
        Age {
            asked,
            clock_ahead: None,
        }
    }

    /// Something on its way gets there.
    fn arrives(&mut self, way: Way) {
        match way {
            Way::Asks(number, key, asked) => {
                let end = if self.is_lost(6) {
                    Reading::Failed
                } else {
                    self.reads(&key, self.age(asked))
                };
                self.sends(Way::Arrives(Event::Read(number, end)));
            }
            Way::AsksForTicks(number, key, params, asked) => {
                self.says_what_ticks_allow(number, &key, &params, asked);
            }
            Way::Opens(number, key) => {
                let mut end = TextEnd::Failed;
                if !self.is_lost(6) {
                    end = self.opens_a_text(number, &key);
                    if self.is_lost(8) {
                        // The computer has done it, and its answer is lost.
                        end = TextEnd::Failed;
                    }
                }
                self.sends(Way::Arrives(Event::TextCame(number, end)));
            }
            Way::Lists(computer, asked) => {
                let cards = (self.truths.iter())
                    .filter(|(key, truth)| key.0 == computer && truth.card["state"] == "pending")
                    .map(|(_, truth)| json_of(&self.served(&computer, &truth.card)))
                    .collect();
                let age = self.age(asked);
                self.sends(Way::Arrives(Event::Listed(Listed {
                    computer,
                    cards,
                    age,
                })));
            }
            Way::Brings(number, key, params, sent, run) => {
                if self.is_lost(8) {
                    // It never got there, and whoever sends may know that or not.
                    if run != self.run {
                        // Nobody waits for it any more.
                    } else if self.random.one_in(2) {
                        self.sends(Way::Arrives(Event::Answered(number, Answered::NotSent)));
                    } else {
                        self.sends(Way::Looks(number, key, run));
                    }
                    return;
                }
                let mut reply = self.takes(&key, &params);
                if reply["elicitation"].is_object() {
                    self.says_which_key(&key.0, &mut reply["elicitation"]);
                }
                if run != self.run {
                    return;
                }
                let end = if self.is_lost(5) {
                    self.sends(Way::Looks(number, key, run));
                    return;
                } else if reply["ok"] == false
                    && self.random.one_in(4)
                    && reply["code"] != "conflict"
                {
                    Answered::Refused {
                        code: reply["code"].as_str().expect("a code").to_owned(),
                        message: String::new(),
                    }
                } else {
                    Answered::Answered(bytes(&json!({"result": reply})), self.age(sent))
                };
                self.sends(Way::Arrives(Event::Answered(number, end)));
            }
            Way::Sent(change, computer, call, run) => self.reaches(change, computer, &call, run),
            Way::ForTheChain(event) => self.chain_hears(event),
            Way::Introduces(id, place, seed, run) => {
                if run == self.run {
                    self.is_introduced_there(id, place, seed);
                }
            }
            Way::Writes => {
                let is_full = self.is_lost(12);
                let wants = self.chain.writes(is_full, self.phone.now);
                self.chain_wants(wants);
            }
            Way::Looks(number, key, run) => {
                if run != self.run {
                    return;
                }
                let card = (!self.random.one_in(3))
                    .then(|| self.truths.get(&key))
                    .flatten();
                let came = card.map(|truth| Came {
                    computer: key.0.clone(),
                    card: json_of(&self.served(&key.0, &truth.card)),
                    age: self.age(self.now()),
                });
                self.sends(Way::Arrives(Event::Answered(
                    number,
                    Answered::NotKnown(came),
                )));
            }
            Way::Checked(number, end) => {
                let at = self.now();
                let event = Event::Checked(number, end, at);
                if self.random.one_in(10) {
                    // Android stops the app right after its check, and the event comes when the app goes on.
                    self.sends(Way::Arrives(event));
                } else {
                    self.happens(event);
                }
            }
            Way::Signed(id, end) => {
                let event = Event::Signed(id, end, self.now());
                if self.random.one_in(10) {
                    self.sends(Way::Arrives(event));
                } else {
                    self.happens(event);
                }
            }
            Way::Arrives(event) => {
                // Some things come twice.
                if self.random.one_in(10) {
                    self.happens(event.clone());
                }
                self.happens(event);
            }
            Way::Notice(computer, card) => {
                let age = self.age(self.now());
                self.happens(Event::Came(Came {
                    computer,
                    card: json_of(&card),
                    age,
                }));
            }
        }
    }

    fn acts(&mut self, action: Action, event: &Event, before: Option<&Page>) {
        match action {
            Action::Read(number, call) => {
                let key = self.open.clone().expect("a page is open");
                let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
                assert_eq!(
                    (&call.computer, &params["elicitationId"]),
                    (&key.0, &json!(key.1))
                );
                assert_eq!(
                    params["clientFeatures"],
                    json!(phone_approval::CLIENT_FEATURES)
                );
                // It may stay without any end.
                if self.is_lost(15) {
                    return;
                }
                let way = match call.operation {
                    "consent.get" => Way::Asks(number, key, self.now()),
                    "consent.picked_grants" => Way::AsksForTicks(number, key, params, self.now()),
                    other => panic!("{other}"),
                };
                self.sends(way);
            }
            Action::OpenText(number, call) => {
                let key = self.open.clone().expect("a page is open");
                let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
                assert_eq!(
                    (&call.computer, &params["elicitationId"]),
                    (&key.0, &json!(key.1))
                );
                assert!(!self.is_in_back, "nobody is there to read it");
                if !self.is_lost(15) {
                    self.sends(Way::Opens(number, key));
                }
            }
            Action::ShowText(text) => {
                assert_eq!(Some(&self.brought[&text.number].key), self.open.as_ref());
                assert!(self.shown.insert(text.number), "it's handed out once");
            }
            Action::Check(Check { number, option, .. }) => {
                let page = before.expect("a page was there").clone();
                self.checks.insert(number, (page, option.text));
                let end = match self.random.below(6) {
                    0 => Checked::Cancelled,
                    1 => Checked::NotPossible(NoCheck::KeyGone),
                    _ => Checked::Verified,
                };
                if self.is_well || !self.random.one_in(10) {
                    self.sends(Way::Checked(number, end));
                }
            }
            Action::Sign(sign) => self.asks_to_sign(*sign, event, before),
            Action::SignByTap(sign) => {
                self.signs_by_tap(&sign, event, before.expect("a page was there"));
            }
            Action::Introduce(its) => self.introduces(&its, event),
            Action::EndSign(id) => {
                let ceremony = self.ceremony.take().expect("a tap was before it");
                assert_eq!(ceremony.prompt, id);
                self.judge_the_end_of(&ceremony, event);
            }
            Action::ToTheVault(yes) => {
                let before = before.expect("a page was there");
                self.judge_the_moment(event, self.now());
                self.judge_signed(event, before);
                self.judge_for_the_vault(&yes);
                let key = (yes.computer.clone(), yes.id.clone());
                assert!(
                    self.at_the_vault.insert(key, Some(yes.number)).is_none(),
                    "a second one\n{}",
                    self.story()
                );
                let named = (yes.vault.as_ref())
                    .and_then(|vault| VAULTS.iter().position(|its| its == vault));
                let vault = named.unwrap_or_else(|| place_of(&yes.computer));
                if !self.is_well && self.random.one_in(6) {
                    // Just now the vault takes nothing from any phone.
                    self.vaults[vault].trouble = Some(*self.random.of(&TROUBLES));
                }
                if !self.is_well && self.sessions[vault].is_some() && self.random.one_in(10) {
                    // The connection has ended while the person was asked for the finger. By the time it's back, the yes can be too old.
                    self.session_ends(vault);
                }
                let wants = self.chain.takes(&yes, self.phone.now);
                self.chain_wants(wants);
            }
            // The person's finger can be given to the wrong key here, and that is noted.
            Action::Note(note) => {
                assert!(
                    matches!(note, phone_approval::Note::WrongSignature(_)),
                    "{note:?}"
                );
            }
            // Its end may be under way all the same.
            Action::Seal(_) => panic!("this world does not submit a field"),
            Action::EndCheck(number) => assert!(self.checks.contains_key(&number)),
            Action::Answer {
                number,
                call,
                until,
                ..
            } => {
                let key = self.open.clone().expect("a page is open");
                let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
                let before = before.expect("a page was there");
                self.judge_the_moment(event, until);
                if before.signed.is_none() && matches!(event, Event::Signed(..)) {
                    let ceremony = self.ceremony.take().expect("a tap was before it");
                    self.judge_the_signed_choice(&ceremony, &params, before);
                    self.judge_that_it_is_the_only_one(&key, before);
                    assert!(!matches!(before.end, End::At(end) if until > end));
                } else if let Event::Tap(tap) = event
                    && lasting::signature_of(&params).is_some()
                {
                    self.judge_the_same_again(tap, &params, before);
                } else if let Event::Signed(..) = event {
                    self.judge_signed(event, before);
                    self.judge_the_answer(&key, &params, before);
                    assert!(!matches!(before.end, End::At(end) if until > end));
                } else {
                    self.judge(&key, &params, until, event, before);
                    if self.lasts {
                        self.judge_that_nothing_is_to_sign(&params, before);
                    }
                }
                assert_eq!(
                    (&call.computer, &params["elicitationId"]),
                    (&key.0, &json!(key.1))
                );
                self.out.insert(
                    number,
                    Out {
                        key: key.clone(),
                        round: shown_round(before),
                        has_ended: false,
                        is_tapped: false,
                    },
                );
                let is_signed = lasting::signature_of(&params).is_some();
                if self.tapped_with(&params).is_some()
                    && let Some(out) = self.out.get_mut(&number)
                {
                    out.is_tapped = true;
                }
                self.sends(Way::Brings(
                    number,
                    key.clone(),
                    params,
                    self.now(),
                    self.run,
                ));
                if is_signed && self.random.one_in(8) {
                    self.asks_for_another_permission(&key);
                }
            }
        }
    }

    // ---- The rules ----

    fn story(&self) -> String {
        self.log[self.log.len().saturating_sub(30)..].join("\n")
    }

    /// An answer goes out. `before` is the page as it was on the screen when it happened.
    fn judge(
        &mut self,
        key: &CardKey,
        params: &Value,
        until: Millis,
        event: &Event,
        before: &Page,
    ) {
        let option = params["choiceId"]
            .as_str()
            .expect("an answer names an option");
        // The page on which the person tapped, and whether Android has checked the person since.
        let (page, is_checked) = match event {
            Event::Tap(tap) => {
                // What comes for the ticks under the finger is no reason to overhear a no, which names none of them. Every yes is about
                // the newest ones.
                let signs = |its: &phone_approval::Choosing| its.section.signs_grants;
                let is_no_beside_ticks = option == "no" && before.sections.iter().any(signs);
                assert_eq!(tap.version, before.version, "{}", self.story());
                assert!(
                    tap.choices == before.choices || is_no_beside_ticks,
                    "{}",
                    self.story()
                );
                if is_no_beside_ticks {
                    assert_eq!(params.get("selections"), None, "{}", self.story());
                }
                assert_eq!(tap.option, option);
                (before.clone(), false)
            }
            Event::Checked(number, Checked::Verified, at) => {
                assert!(
                    self.now() < at + 10_000 && until <= at + 10_000,
                    "the check is too old\n{}",
                    self.story()
                );
                assert!(
                    self.used.insert(*number),
                    "one check, one answer\n{}",
                    self.story()
                );
                let (page, label) = self.checks[number].clone();
                // Nothing that the person agreed to is another by now.
                assert_eq!(
                    (&page.what, &page.sections),
                    (&before.what, &before.sections),
                    "{}",
                    self.story()
                );
                assert_eq!((&page.place, &page.text), (&before.place, &before.text));
                assert!(
                    page.options
                        .iter()
                        .any(|offer| offer.id == option && offer.label.text == label)
                );
                (page, true)
            }
            other => panic!(
                "only a tap or a check sends an answer, not {other:?}\n{}",
                self.story()
            ),
        };
        assert_eq!(page.state, State::Open { without: None });
        assert_eq!(page.id, key.1);
        let (since, _) = self.since[&page.version];
        assert!(
            self.now() - since >= 700,
            "nobody can have read it\n{}",
            self.story()
        );
        let offer = page
            .options
            .iter()
            .find(|offer| offer.id == option)
            .expect("it was offered");
        assert!(offer.is_ready);
        assert!(
            !offer.takes_two_taps || offer.is_armed,
            "a first tap is no yes\n{}",
            self.story()
        );
        // The yes names the text that was on the screen to its end, and nothing else ever names one.
        let word = page.text.as_ref().filter(|_| offer.allows).map(|text| {
            let TextIs::Here { text, was_read } = text.is else {
                panic!("a yes without the text\n{}", self.story())
            };
            let is_read = was_read && self.read.contains(&text);
            assert!(is_read, "nobody has read it\n{}", self.story());
            json!(self.brought[&text].challenge)
        });
        assert_eq!(params.get("previewChallenge"), word.as_ref());
        if offer.is_dangerous && !offer.takes_two_taps {
            assert!(word.is_some(), "it needs a second tap");
        }
        assert!(
            !offer.needs_check || is_checked,
            "nobody has checked the person\n{}",
            self.story()
        );
        // The end can have moved later during the check. What counts is the end that the page showed last.
        if let End::At(end) = before.end {
            // The end of a signed card's page can be that of one request, and a no to the card is still true after it.
            let is_in_time = self.now() < end && until <= end;
            assert!(
                is_in_time || page.signed.is_some(),
                "it's over\n{}",
                self.story()
            );
        }
        self.judge_that_it_is_the_only_one(key, before);

        if offer.allows && !page.sections.is_empty() {
            let [section] = &page.sections[..] else {
                panic!("one section")
            };
            assert_eq!(
                params["picksDigest"],
                json!(section.section.label.text),
                "{}",
                self.story()
            );
            assert_eq!(params["selections"], json!({"things": section.chosen}));
            assert!(!section.chosen.is_empty() || section.section.min == 0);
        } else {
            assert_eq!(
                (params.get("picksDigest"), params.get("selections")),
                (None, None)
            );
        }
        if params.get("userPresence").is_some() {
            assert!(is_checked && offer.allows);
        }
    }

    /// The options come back only after the last answer has an end, or with the next round.
    fn judge_that_it_is_the_only_one(&self, key: &CardKey, page: &Page) {
        let is_its = |out: &&Out| out.key == *key && out.round == shown_round(page);
        assert!(
            (self.out.values()).filter(is_its).all(|out| out.has_ended),
            "a second one\n{}",
            self.story()
        );
        assert!(
            !self.at_the_vault.contains_key(key),
            "an answer beside a yes at the vault\n{}",
            self.story()
        );
    }

    // ---- The rules of a signature ----

    /// Android is asked for the signature after a tap.
    fn asks_to_sign(&mut self, sign: Sign, event: &Event, before: Option<&Page>) {
        let page = before.expect("a page was there").clone();
        let key = self.open.clone().expect("a page is open");
        let is_stolen =
            |filed: &&Filed| filed.is_stolen && filed.requests.iter().any(|id| is_named(&page, id));
        assert!(
            !self.filings(&key).any(|filed| is_stolen(&filed)),
            "a signature for another vault\n{}",
            self.story()
        );
        match event {
            Event::Allow(allow) => self.judge_the_tap(allow, &page),
            Event::Tap(tap) => self.asks_to_sign_a_choice(&sign, tap, &page),
            // The second key couldn't, and nobody has given a finger for this yes yet. So the same press asks for one.
            Event::Signed(..) if self.ceremony.as_ref().is_some_and(|it| it.is_tapped) => {
                let last = self.ceremony.take().expect("it was just there");
                assert_eq!(last.finger, None, "a second finger\n{}", self.story());
                let State::Signing { length } = &page.state else {
                    panic!("{:?}", page.state)
                };
                self.judge_what_is_signed(&sign.bytes, length, &last.page);
                self.reached.insert("a finger in place of a tap");
            }
            _ => panic!("only a tap asks for one, not {event:?}"),
        }
        // The key can be another one by the time that the finger comes, and Android doesn't always notice.
        let (end, is_right) = match self.random.below(14) {
            _ if self.is_well => (None, true),
            0 => (Some(SignEnd::Cancelled), false),
            1 => (Some(SignEnd::NotPossible(NoCheck::Other)), false),
            2 => (Some(SignEnd::KeyGone), false),
            3 => (
                Some(SignEnd::Signature(Key::new(99).sign(&sign.bytes))),
                false,
            ),
            _ => (None, true),
        };
        self.ceremony = Some(Ceremony {
            is_right,
            introduces: self.lasts && self.is_an_introduction(&sign.bytes),
            bytes: sign.bytes.clone(),
            ..self.ceremony_for(sign.id, page)
        });
        let end = end.unwrap_or_else(|| SignEnd::Signature(Key::new(self.key).sign(&sign.bytes)));
        if self.is_well || !self.random.one_in(12) {
            self.sends(Way::Signed(sign.id, end));
        }
    }

    /// A yes that begins now, by the first key.
    fn ceremony_for(&self, prompt: SignId, page: Page) -> Ceremony {
        Ceremony {
            page,
            prompt,
            is_right: true,
            bytes: Vec::new(),
            tapped: self.now(),
            by: self.key,
            introduces: false,
            finger: None,
            is_tapped: false,
            clocks: COMPUTERS.map(|computer| self.clock(computer)),
            real: self.phone.now.real,
            knew_the_clock: (self.told.as_ref()).is_some_and(|told| told.clock.is_some()),
        }
    }

    /// What the person has tapped is what stood on the screen, for long enough, and with a second tap where it takes one.
    fn judge_the_tap(&self, allow: &Allow, page: &Page) {
        assert_eq!(page.state, State::Open { without: None });
        assert_eq!(allow.version, page.version, "{}", self.story());
        let yes = shown_yes(page);
        assert_eq!(allow.length, yes.choice.id, "{}", self.story());
        let named: BTreeSet<&String> = allow.things.iter().collect();
        assert_eq!(named, yes.things.iter().collect(), "{}", self.story());
        assert!(
            yes.is_armed || !yes.choice.reaches_far,
            "a first tap is no yes"
        );
        let (since, _) = self.since[&page.version];
        assert!(
            self.now() - since >= 700,
            "nobody can have read it\n{}",
            self.story()
        );
        // The length alone can have changed since, and the button says it.
        let same = |old: &&(Millis, Page)| {
            let there = old.1.signed.as_ref().and_then(|signed| signed.yes.as_ref());
            there.is_some_and(|there| there.choice == yes.choice)
        };
        let since = (self.seen.iter().rev()).take_while(same).last();
        let since = since.map_or(0, |(since, _)| *since);
        assert!(
            self.now() - since >= 700,
            "its words are new\n{}",
            self.story()
        );
        self.judge_that_it_is_the_only_one(self.open.as_ref().expect("a page"), page);
    }

    /// A finger counts for ten seconds, and what it has allowed can't leave later either. The second key asks for none.
    fn judge_the_moment(&self, event: &Event, until: Millis) {
        if let Event::Signed(_, _, at) = event
            && !self.ceremony.as_ref().is_some_and(|it| it.is_tapped)
        {
            assert!(
                self.now() < at + 10_000 && until <= at + 10_000,
                "the finger is too old\n{}",
                self.story()
            );
        }
    }

    /// Something signed leaves: with a signature by the right hand, and nothing has changed since the tap.
    fn judge_signed(&mut self, event: &Event, before: &Page) {
        let Event::Signed(id, SignEnd::Signature(_), _) = event else {
            panic!("only a signature sends a signed yes, not {event:?}")
        };
        let ceremony = self.ceremony.take().expect("a tap was before it");
        assert_eq!(ceremony.prompt, *id);
        let page = &ceremony.page;
        let yes = shown_yes(page);
        assert!(ceremony.is_right, "a wrong one");
        assert!(self.now() - ceremony.tapped < 3 * MINUTE);
        // What was signed is what was on the screen at the tap, and what is on it now.
        let (then, now) = (
            page.signed.as_ref().unwrap(),
            before.signed.as_ref().unwrap(),
        );
        assert_eq!(then.facts, now.facts, "{}", self.story());
        assert_eq!(then.things, now.things, "{}", self.story());
        assert_eq!(then.length, now.length);
        assert_eq!(page.place, before.place);
        assert!(matches!(before.state, State::Signing { .. }));
        if let End::At(end) = before.end {
            assert!(self.now() < end, "it's over\n{}", self.story());
        }
        let facts = then.facts.as_deref().expect("it can be read");
        self.judge_the_bytes(&ceremony.bytes, facts, yes);
        if let Facts::Settings(_) = facts {
            let says: Value = serde_json::from_slice(&ceremony.bytes).expect("it's JSON");
            assert_eq!(says["elicitation_id"], json!(page.id));
            self.judge_that_the_list_was_there(page, ceremony.tapped);
        }
        self.judge_that_it_is_the_only_one(self.open.as_ref().expect("a page"), before);
        self.ceremony = Some(ceremony);
    }

    /// No yes leaves for a list that wasn't on the screen for the whole wait of the buttons before the press. This looks at the
    /// pages themselves and at no version of them.
    fn judge_that_the_list_was_there(&self, tapped: &Page, at: Millis) {
        let from = at - 700;
        let ends = self.seen.iter().skip(1).map(|(since, _)| *since);
        let ends = ends.chain([Millis::MAX]);
        let shown = (self.seen.iter().zip(ends))
            .filter(|((since, _), end)| *since <= at && *end > from)
            .map(|(seen, _)| seen);
        let mut begins = None;
        for (since, page) in shown {
            begins.get_or_insert(*since);
            let facts = |page: &Page| page.signed.as_ref().and_then(|it| it.facts.clone());
            assert_eq!(
                (&page.id, facts(page)),
                (&tapped.id, facts(tapped)),
                "another list was there\n{}",
                self.story()
            );
        }
        assert!(
            begins.is_some_and(|since| since <= from),
            "{}",
            self.story()
        );
    }

    /// The bytes say what the page said. They are read here with nothing of the crate that made them.
    fn judge_the_bytes(&self, signed: &[u8], facts: &Facts, yes: &phone_approval::Yes) {
        let first = serde_json::from_slice::<Value>(signed).unwrap_or_default();
        let digests = |envelope: &Value| -> Vec<Value> {
            let items = envelope["items"].as_array().expect("a list").iter();
            items.map(|item| item["statement_sha256"].clone()).collect()
        };
        let statement = |digest: &Value| &self.statements[digest.as_str().expect("a text")];
        match facts {
            Facts::Settings(settings) => {
                assert_eq!(first["plan_digest"], json!(settings.plan_digest));
                assert_eq!(first["round"], json!(settings.round.to_string()));
                assert_eq!(first["base_revision"], json!(settings.base_revision));
            }
            Facts::SecretUse(asked) => {
                assert_eq!(first["duration"], json!(yes.choice.id));
                let on = asked.requests.iter().filter(|one| {
                    let id = one.id.as_ref().expect("each has one");
                    yes.things.contains(id)
                });
                let on: Vec<_> = on.map(|one| one.says.as_ref().expect("readable")).collect();
                let digests = digests(&first);
                assert_eq!(digests.len(), on.len());
                for (digest, says) in digests.iter().zip(on) {
                    let filed = statement(digest);
                    let phone_signed::Wants::Secret { name, .. } = &says.wants else {
                        panic!("a saved key")
                    };
                    assert_eq!(filed["secret"]["name"], json!(name));
                    assert_eq!(filed["member_id"], json!(says.vault.id));
                    let workers = filed["coverage"] == "agent_and_workers";
                    assert_eq!(workers, says.workers);
                }
            }
            Facts::Install(install) => {
                let has_envelope = !install.requests.is_empty();
                let count = usize::from(has_envelope) + install.permissions.len();
                if count > 1 {
                    // What the digests stand for is judged when it goes out.
                    assert_eq!(first["kind"], "signature-list/v1");
                    assert_eq!(digests_in(&first).len(), count);
                } else if has_envelope {
                    let named: Vec<Value> = (digests(&first).iter())
                        .map(|digest| statement(digest)["request_id"].clone())
                        .collect();
                    let shown: Vec<Value> =
                        install.requests.iter().map(|one| json!(one.id)).collect();
                    assert_eq!(named, shown);
                    assert_eq!(first["duration"], "version");
                }
            }
            Facts::VaultAccess(access) => {
                assert_eq!(first["request_id"], json!(access.request_id));
                let filed = statement(&first["statement_sha256"]);
                assert_eq!(filed["request_id"], json!(access.request_id));
            }
            Facts::RecoveryTransfer(transfer) => {
                let digest = transfer
                    .statement_sha256
                    .as_deref()
                    .expect("a checked statement");
                assert_eq!(first["statement_sha256"], digest);
                let (start, end) = transfer.window.expect("the signed validity window");
                let issued = first["issued_at_ms"].as_i64().expect("an envelope time");
                assert!((start..end).contains(&issued));
            }
            Facts::Permission(_) | Facts::Permissions(_) => panic!("nobody files one here"),
        }
    }

    /// What goes to the card's computer holds the very bytes that were signed.
    fn judge_the_answer(&mut self, key: &CardKey, params: &Value, before: &Page) {
        let ceremony = self.ceremony.take().expect("it was just judged");
        assert_eq!(before.id, key.1);
        if let Some(text) = params.get("envelope_b64url").or(params.get("statement")) {
            judge_the_time(&ceremony, &ceremony.bytes, place_of(&key.0));
            assert_eq!(decode(text), ceremony.bytes);
            let signature = decode(&params["signature_b64url"]);
            assert!(Key::new(self.key).fits(&ceremony.bytes, &signature));
        }
        if let Some(list) = params.get("grantListSignature") {
            self.judge_the_list(&ceremony, list);
        }
        assert!(
            self.filings(key).any(|filed| !filed.is_for_the_vault),
            "it has to go to the vault first\n{}",
            self.story()
        );
    }

    /// A list goes out as it was signed, and with that signature.
    fn judge_the_list(&self, ceremony: &Ceremony, list: &Value) {
        let key = Key::new(self.key);
        let text = list_text(&digests_in(list), key.public().fingerprint().as_str());
        assert_eq!(text, ceremony.bytes);
        assert!(key.fits(&text, &decode(&list["signature_b64url"])));
    }

    fn judge_for_the_vault(&mut self, yes: &ToTheVault) {
        let ceremony = self.ceremony.take().expect("it was just judged");
        let params: Value = serde_json::from_str(&yes.params).expect("it's JSON");
        let envelope = decode(&params["envelope_b64url"]);
        let answer: Value = serde_json::from_str(&yes.answer).expect("it's JSON");
        if params.get("digests").is_some() {
            self.judge_the_list(&ceremony, &params);
            self.judge_the_list(&ceremony, &answer["grantListSignature"]);
            assert!(digests_in(&params).contains(&digest(&envelope)));
        } else {
            assert_eq!(envelope, ceremony.bytes);
            assert_eq!(answer.get("grantListSignature"), None);
        }
        assert_eq!(yes.tapped, ceremony.tapped);
        let vault = VAULTS
            .iter()
            .position(|id| Some(*id) == yes.vault.as_deref());
        judge_the_time(&ceremony, &envelope, vault.expect("each names one"));
        let key = (yes.computer.clone(), yes.id.clone());
        assert!(
            !self.has_granted(&key),
            "it's allowed already\n{}",
            self.story()
        );
    }

    /// The rules that hold after every event.
    fn check(&mut self) {
        let Some(page) = self.phone.approval.page() else {
            return;
        };
        let key = self.open.clone().expect("a page is open");
        assert_eq!(page.id, key.1);

        if page.what.is_some() {
            let is_said = matches!(page.place, Place::EveryComputer { .. });
            assert_eq!(is_said, is_everywhere(&page), "{}", self.story());
        }
        self.check_signed(&key, &page);
        if self.lasts {
            self.check_the_choices(&page);
        }
        self.check_the_text(&key, &page);
        self.check_what_is_newer(&key, &page);
        if let State::Settled(settled) = &page.state {
            let round = shown_round(&page);
            let answer = self.truths.get(&key).map(|truth| {
                // Of settings the page can still be about a round before the last one.
                let is_last = round_of(&truth.card) == round;
                let earlier = self.rounds.get(&(key.clone(), round)).copied();
                if is_last { truth.answer } else { earlier }
            });
            match (&settled.how, answer) {
                // It isn't kept any more, and the page still says what it knew.
                (_, None) => {}
                // The vault has allowed it, whatever the card says.
                (Ending::Allowed(_), _) if self.has_granted(&key) => {
                    assert_ne!(settled.by, By::Nobody);
                    return self.check_the_rest(page);
                }
                (Ending::Allowed(_), answer) => {
                    assert!(
                        matches!(answer, Some(Some((true, _)))),
                        "it wasn't allowed\n{}",
                        self.story()
                    );
                }
                (Ending::Declined(_), answer) => {
                    assert!(
                        matches!(answer, Some(Some((false, _)))),
                        "it wasn't declined\n{}",
                        self.story()
                    );
                }
                (_, answer) => assert_eq!(answer, Some(None), "{}", self.story()),
            }
            if let Some(Some((_, who))) = answer {
                let is_right = match settled.by {
                    By::ThisPhone => who == Who::Us,
                    By::AnotherDevice => who == Who::Another,
                    By::Somebody => true,
                    By::Fonso | By::Nobody => false,
                };
                assert!(
                    is_right,
                    "{who:?} and not {:?}\n{}",
                    settled.by,
                    self.story()
                );
            }
        }
        self.check_the_rest(page);
    }

    /// The page is never over while a card that stands for the open one waits, or was answered, and the phone has heard of it.
    ///
    /// Only the page of an answered card may stay until the computer was asked once more. In the end it can't, either.
    fn check_what_is_newer(&self, key: &CardKey, page: &Page) {
        let is_over = match &page.state {
            State::Settled(settled) => {
                matches!(settled.how, Ending::Withdrawn | Ending::Expired)
            }
            State::Gone(_) | State::Unreadable => true,
            _ => false,
        };
        let is_known = |(newer, heard): (&CardKey, &Value)| {
            let is_named = self.stands_for[newer].contains(&key.1);
            newer.0 == key.0 && is_named && heard["state"] != "withdrawn"
                // What was heard still holds.
                && (self.truths.get(newer)).is_some_and(|truth| {
                    truth.card["state"] == heard["state"]
                        && round_of(&truth.card) == round_of(heard)
                })
        };
        assert!(
            !is_over || !self.heard.iter().any(is_known),
            "it's over although a newer one is there\n{}",
            self.story()
        );
    }

    /// Remembers what the phone hears of cards that stand for others.
    fn hears_of_newer_ones(&mut self, event: &Event) {
        let (computer, cards) = match event {
            Event::Open(_) => return self.heard.clear(),
            Event::Came(came) => (&came.computer, std::slice::from_ref(&came.card)),
            Event::Listed(listed) => (&listed.computer, &listed.cards[..]),
            _ => return,
        };
        for card in cards {
            let card: Value = serde_json::from_str(card.get()).expect("it's JSON");
            let id = card["elicitationId"].as_str().expect("an id").to_owned();
            let key = (computer.clone(), id);
            if self.stands_for.contains_key(&key) {
                self.heard.insert(key, card);
            }
        }
    }

    /// The page can be about another card after any event.
    fn follows_the_page(&mut self, event: &Event, before: Option<&Page>) {
        let Some((old, page)) = self.open.clone().zip(self.phone.approval.page()) else {
            return;
        };
        if page.id == old.1 {
            return;
        }
        let new = (old.0.clone(), page.id.clone());
        assert!(
            self.is_newer(&new, &old),
            "{old:?}, {new:?}\n{}",
            self.story()
        );
        assert!(!matches!(event, Event::Tap(_) | Event::Allow(_)));
        self.reached.insert(match before.map(|page| &page.state) {
            Some(State::Open { .. }) => "over from Open",
            Some(State::GivesWay) => "over from GivesWay",
            Some(State::Signing { .. }) => "over from Signing",
            Some(State::Sending { .. }) => "over from Sending",
            Some(State::Settled(_)) => "over from Settled",
            Some(State::Unsure | State::NotKnown) => "over from a doubt",
            Some(State::Looking) if before.is_some_and(|page| page.what.is_none()) => {
                "over from an old alert"
            }
            _ => "over from elsewhere",
        });
        if self.stands_for[&new].first() != Some(&old.1) {
            self.reached.insert("over several at once");
        }
        self.open = Some(new);
    }

    /// The rules for a card with a text to read first.
    fn check_the_text(&self, key: &CardKey, page: &Page) {
        let Some(text) = &page.text else {
            return;
        };
        let is_checking = matches!(page.state, State::Checking { .. });
        let mut is_read = false;
        if let TextIs::Here { text, was_read } = text.is {
            assert_eq!(self.brought[&text].key, *key, "it's of another card");
            assert!(self.shown.contains(&text), "the screen doesn't have it");
            assert!(!self.is_in_back || is_checking, "{}", self.story());
            assert_eq!(was_read, self.read.contains(&text), "{}", self.story());
            is_read = was_read;
        }
        if !matches!(page.state, State::Open { .. }) {
            return;
        }
        assert!(
            page.options
                .iter()
                .any(|offer| !offer.allows && offer.is_ready)
        );
        let is_ready = |offer: &&phone_approval::Offer| offer.allows && offer.is_ready;
        let has_a_yes = page.options.iter().any(|offer| is_ready(&offer));
        assert!(!has_a_yes || is_read, "{}", self.story());
        let waits = text.is == TextIs::Opening && !self.is_in_back;
        assert!(!waits || self.phone.approval.wake_at().is_some());
    }

    /// The rules for a card whose yes is a signature.
    fn check_signed(&self, key: &CardKey, page: &Page) {
        let Some(signed) = &page.signed else {
            return;
        };
        let text = format!("{page:?}");
        assert!(!text.contains("UNSIGNED"), "{text}");
        let is_open = matches!(page.state, State::Open { .. });
        // A computer gets a signature for its own vault, or for what another one has forwarded to it, and for nothing else.
        for filed in self.filings(key) {
            if !filed.requests.iter().any(|id| is_named(page, id)) {
                continue;
            }
            let is_refused = signed.only_no.contains(&phone_signed::OnlyNo::OtherVault);
            if filed.is_stolen {
                assert!(!signed.only_no.is_empty(), "{}", self.story());
                assert_eq!(signed.yes, None);
                assert!(!self.is_granted(filed), "{}", self.story());
            } else {
                assert!(!is_refused, "an honest one\n{}", self.story());
            }
        }
        // The no is there whenever the card waits and nothing is at the vault, whatever the phone can sign.
        if is_open {
            assert_eq!(page.options.len(), 1, "{}", self.story());
            assert_ne!(signed.yes.is_some(), signed.no_yes.is_some());
        }
        if let Some(NoYes::NotHere(_)) = &signed.no_yes {
            assert_eq!(signed.yes, None);
        }
        if let State::AtTheVault(stage) = &page.state {
            assert_eq!((page.options.len(), &signed.yes), (0, &None));
            if matches!(stage, AtVault::Telling | AtVault::NotHeard) {
                assert!(self.has_granted(key), "{}", self.story());
            }
        }
        let left_out = signed
            .things
            .iter()
            .filter(|thing| thing.left_out.is_some());
        for id in left_out.filter_map(|thing| thing.id.as_ref()) {
            let its = (self.vaults.iter()).find_map(|vault| vault.requests.get(id));
            assert!(
                its.is_some_and(|request| !request.is_ours()),
                "{id} is allowed"
            );
        }
        // "Nothing was allowed" only when nothing was.
        let sounds_like_a_no = match (&page.state, &page.line) {
            (State::Settled(settled), _) => !matches!(settled.how, Ending::Allowed(_)),
            (_, Some(Line::Signed(line))) => match line {
                SignedLine::VaultNotAllowed { granted, .. } => granted.is_empty(),
                SignedLine::VaultRefused(_) | SignedLine::VaultNotReached => true,
                _ => false,
            },
            (
                _,
                Some(
                    Line::NotSent
                    | Line::NotAnswered
                    | Line::NothingApproved
                    | Line::ConfirmationNowNeeded,
                ),
            ) => true,
            _ => false,
        };
        assert!(
            !sounds_like_a_no || !self.has_granted(key) || self.allowed_before.contains(key),
            "something was allowed\n{}",
            self.story()
        );
    }

    /// The rules that hold for every page.
    fn check_the_rest(&mut self, page: Page) {
        // A page that was opened while its answer was on its way has no card yet.
        let has_options = matches!(
            page.state,
            State::Open { without: None }
                | State::Checking { .. }
                | State::Signing { .. }
                | State::Sending { .. }
                | State::GivesWay
        );
        assert_eq!(
            !page.options.is_empty(),
            has_options && page.what.is_some(),
            "{:?}",
            page.state
        );

        // What has one version always looks the same.
        let mut face = page.clone();
        face.choices = phone_approval::ChoicesVersion(0);
        face.end = End::Never;
        face.continue_until = None;
        face.silence = phone_approval::Silence::NotSaid;
        face.line = None;
        for section in &mut face.sections {
            section.chosen.clear();
            section.rows.clear();
            section.fits = true;
        }
        for offer in &mut face.options {
            offer.is_ready = true;
            offer.needs_check = false;
            offer.then_a_tap_is_enough = false;
        }
        if self.lasts {
            lasting::without_what_changes(&mut face);
        }
        if let Some(signed) = &mut face.signed {
            // What the person has chosen, and what follows from it.
            for thing in &mut signed.things {
                thing.is_on = false;
            }
            signed.lengths.clear();
            signed.length = None;
            let is_armed = signed.yes.take().is_some_and(|yes| yes.is_armed);
            signed
                .things
                .truncate(if is_armed { 0 } else { usize::MAX });
            if let Some(NoYes::NothingOn(_)) = signed.no_yes {
                signed.no_yes = None;
            }
        }
        let face = format!("{face:?}");
        let now = self.now();
        let (_, known) = self
            .since
            .entry(page.version)
            .or_insert_with(|| (now, face.clone()));
        let is_known = *known == face;
        assert!(is_known, "{:?}\n{}", page.version, self.story());

        // Nothing waits without a moment at which it ends, except for the person, Android and the computer's return.
        let waits = matches!(
            page.state,
            State::Looking
                | State::Unsure
                | State::Sending { .. }
                | State::Signing { .. }
                | State::GivesWay
        );
        assert!(
            !waits || self.phone.approval.wake_at().is_some(),
            "{:?} for ever\n{}",
            page.state,
            self.story()
        );

        if self.seen.last().is_none_or(|(_, seen)| *seen != page) {
            self.seen.push((now, page));
        }
    }

    fn happens(&mut self, event: Event) {
        // The first end of an answer counts for the world as for the page.
        if let Event::Answered(number, _) = &event
            && let Some(out) = self.out.get_mut(number)
        {
            let is_first = !std::mem::replace(&mut out.has_ended, true);
            if is_first && out.is_tapped {
                let key = out.key.clone();
                if let Event::Answered(_, end) = &event {
                    self.notes_a_refused_tap(key, end);
                }
            }
        }
        let before = self.phone.approval.page();
        let asks = |page: &Page| page.ticks_allow == Some(phone_approval::TicksAllow::Reading);
        if matches!(event, Event::Pick { .. }) && before.as_ref().is_some_and(asks) {
            self.reached.insert("a tick during the question");
        }
        match &event {
            Event::Open(opening) => {
                self.open = Some((opening.computer.clone(), opening.id.clone()))
            }
            Event::Close => self.open = None,
            _ => {}
        }
        let state = before.as_ref().map(|page| (&page.state, page.version));
        self.log.push(format!("{} {state:?} {event:?}", self.now()));
        self.hears_of_newer_ones(&event);
        let actions = self.phone.does(event.clone());
        self.follows_the_page(&event, before.as_ref());
        if let Event::Signed(id, end, at) = &event
            && self.ceremony.as_ref().is_some_and(|it| it.prompt == *id)
        {
            let is_tapped = self.ceremony.as_ref().is_some_and(|it| it.is_tapped);
            if !is_tapped && matches!(end, SignEnd::Signature(_)) && self.now() >= at + 10_000 {
                self.reached.insert("a finger too late");
            }
            if matches!(end, SignEnd::KeyGone) && is_tapped {
                self.second_key_is_gone();
            } else if matches!(end, SignEnd::KeyGone) {
                // The person sets the phone up again, with another key.
                self.key = self.key % 50 + 1;
                self.first_key_is_gone();
            }
        }
        // Whatever still waits for a finger or a key, the page is in one state.
        let goes_on = |action: &Action| {
            matches!(
                action,
                Action::Sign(_)
                    | Action::SignByTap(_)
                    | Action::Introduce(_)
                    | Action::Answer { .. }
                    | Action::ToTheVault(_)
                    | Action::EndSign(_)
            )
        };
        let is_signing = (self.phone.approval.page())
            .is_some_and(|page| matches!(page.state, State::Signing { .. }));
        if !is_signing
            && !actions.iter().any(goes_on)
            && let Some(ceremony) = self.ceremony.take()
        {
            self.judge_the_end_of(&ceremony, &event);
        }
        let is_reaction = matches!(
            event,
            Event::Tap(_) | Event::Checked(..) | Event::Signed(..)
        );
        for action in &actions {
            self.log.push(format!("    -> {action:?}"));
            // An answer never comes out of anything but a tap or the check that follows one.
            let leaves = matches!(action, Action::Answer { .. } | Action::ToTheVault(_));
            assert!(is_reaction || !leaves, "{}", self.story());
        }
        assert!(
            actions
                .iter()
                .filter(|action| matches!(action, Action::Answer { .. }))
                .count()
                <= 1
        );
        for action in actions {
            self.acts(action, &event, before.as_ref());
        }
        self.check();
        self.tells_who_signs();
    }

    // ---- The person ----

    fn opens(&mut self) {
        let mut computer = self.random.of(&COMPUTERS).to_string();
        let mut id = self.random.of(&IDS).to_string();
        if self.changes_settings && self.random.one_in(2) {
            // From an alert that can be old by now.
            (computer, id) = self.any_card();
        }
        let row = self.truths.get(&(computer.clone(), id.clone()));
        let row = row
            .filter(|truth| truth.card["state"] == "pending")
            .map(|truth| Came {
                computer: computer.clone(),
                card: json_of(&self.served(&computer, &truth.card)),
                age: self.age(self.now()),
            });
        let card = row.filter(|_| !self.random.one_in(3));
        let own_device = (!self.random.one_in(6)).then(|| OWN.to_owned());
        let names = lasting::knows_some(from_the_vault(all_names(), VAULTS[place_of(&computer)]));
        self.happens(Event::Open(Opening {
            computer,
            id,
            card,
            names,
            own_device,
        }));
    }

    fn person(&mut self) {
        let Some(page) = self.phone.approval.page() else {
            return self.opens();
        };
        if page.signed.is_some() && self.random.one_in(2) {
            return self.person_signs(&page);
        }
        if self.lasts && self.random.one_in(3) && self.person_reads_the_rows(&page) {
            return;
        }
        if self.lasts && self.random.one_in(2) && self.person_taps_the_same_again(&page) {
            return;
        }
        if !self.signs && self.random.one_in(15) {
            self.is_in_back = !self.is_in_back;
            return self.happens(Event::InFront(!self.is_in_back));
        }
        if let Some(text) = &page.text
            && !self.is_in_back
            && self.random.one_in(2)
        {
            return self.person_reads(text.is);
        }
        match self.random.below(24) {
            0 => self.happens(Event::Close),
            1 => self.opens(),
            2 => self.happens(Event::LookAgain),
            3..=7 => {
                let Some(section) = page.sections.first() else {
                    return;
                };
                let thing = self.random.of(&section.section.options).id.clone();
                let on = !self.random.one_in(4);
                self.happens(Event::Pick {
                    version: page.version,
                    section: "things".to_owned(),
                    thing,
                    on,
                });
            }
            // A tap on a page that the person saw a while ago.
            8 | 9 => {
                let (_, old) = self.random.of(&self.seen).clone();
                self.taps(&old);
            }
            _ => {
                self.taps(&page);
                if self.random.one_in(3) {
                    self.taps(&page);
                }
            }
        }
    }

    /// The person scrolls to the end of the text, if it's there. Sometimes the screen says it of one that isn't there any more.
    fn person_reads(&mut self, text: TextIs) {
        let number = match text {
            TextIs::Here { text, .. } => {
                self.read.insert(text);
                self.read_ever.insert(self.brought[&text].challenge.clone());
                text
            }
            _ => match self.shown.last() {
                Some(last) => *last,
                None => return,
            },
        };
        self.happens(Event::TextWasRead(number));
        if self.random.one_in(2) {
            return;
        }
        if self.random.one_in(8) {
            // Under the finger, the computer gets another text. Only its refusal can say so.
            let key = self.open.clone().expect("a page is open");
            let truth = self.truths.remove(&key).map(|mut truth| {
                if truth.text.is_some() && truth.card["state"] == "pending" {
                    truth.text = Some(self.writes_a_text(&mut truth.card));
                    self.opened.remove(&key);
                }
                truth
            });
            self.truths.extend(truth.map(|truth| (key, truth)));
        }
        self.passes(750);
        if let Some(page) = self.phone.approval.page() {
            self.taps(&page);
        }
    }

    /// The person does something on a signed card.
    fn person_signs(&mut self, page: &Page) {
        let signed = page.signed.as_ref().expect("it's one");
        let version = page.version;
        match self.random.below(10) {
            0 | 1 if !signed.things.is_empty() => {
                let thing = self.random.of(&signed.things).id.clone();
                let on = !self.random.one_in(3);
                if let Some(thing) = thing {
                    self.happens(Event::Switch { version, thing, on });
                }
            }
            2 | 3 if !signed.lengths.is_empty() => {
                let length = self.random.of(&signed.lengths).id.clone();
                self.happens(Event::Length { version, length });
            }
            _ => {
                self.taps(page);
                self.passes(750);
                if let Some(page) = self.phone.approval.page() {
                    self.taps(&page);
                }
            }
        }
    }

    fn taps(&mut self, page: &Page) {
        if let Some(signed) = &page.signed {
            if self.random.one_in(12) {
                return self.happens(Event::Tap(Tap {
                    version: page.version,
                    choices: page.choices,
                    option: "decline".to_owned(),
                }));
            }
            let Some(yes) = &signed.yes else {
                return;
            };
            return self.happens(Event::Allow(Allow {
                version: page.version,
                length: yes.choice.id.clone(),
                things: yes.things.clone(),
            }));
        }
        let mut options = vec!["yes", "yes", "no", "danger", "danger"];
        if self.lasts {
            options.extend(["yes", "always", "always", "always", "always"]);
        }
        let option = (*self.random.of(&options)).to_owned();
        if (page.options.iter()).any(|its| its.id == option && its.waits_for_the_end) {
            self.reached.insert("a press before the end");
        }
        self.happens(Event::Tap(Tap {
            version: page.version,
            choices: page.choices,
            option,
        }));
    }

    // ---- The time ----

    /// Lets the time pass, with everything that happens meanwhile.
    fn passes(&mut self, span: Millis) {
        let end = self.now() + span;
        loop {
            let next = self
                .ways
                .iter()
                .enumerate()
                .min_by_key(|(_, (at, _))| *at)
                .map(|(place, (at, _))| (*at, place));
            let page_wake = self.phone.approval.wake_at().unwrap_or(Millis::MAX);
            let chain_wake = self.chain.wake_at().unwrap_or(Millis::MAX);
            let wake = page_wake.min(chain_wake);
            let at = next.map_or(wake, |(at, _)| at.min(wake)).max(self.now());
            if at > end {
                break;
            }
            self.phone.passes(at - self.now());
            self.sweeps();
            match next {
                Some((way_at, place)) if way_at <= at => {
                    let (_, way) = self.ways.remove(place);
                    self.arrives(way);
                }
                _ if chain_wake <= at => {
                    self.chain_hears(phone_changes::Event::Tick);
                    let wake = self.chain.wake_at();
                    assert!(wake.is_none_or(|wake| wake > at), "{}", self.story());
                }
                _ => {
                    self.happens(Event::Tick);
                    let wake = self.phone.approval.wake_at();
                    assert!(
                        wake.is_none_or(|wake| wake > at),
                        "it wakes for ever\n{}",
                        self.story()
                    );
                }
            }
        }
        self.phone.passes(end - self.now());
        self.sweeps();
    }

    fn lives(&mut self) {
        self.opens();
        for _ in 0..80 {
            match self.random.below(10) {
                0..=4 => self.person(),
                5 | 6 => self.changes(),
                7 => {
                    let computer = self.random.of(&COMPUTERS).to_string();
                    self.sends(Way::Lists(computer, self.now()));
                }
                _ => {}
            }
            if self.random.one_in(40) {
                // Somebody sets the phone's clock. The computers' clocks go on as before.
                let jump = *self.random.of(&[-7 * MINUTE, 30 * SECOND, 7 * MINUTE]);
                self.phone.now.real += jump;
                self.ahead = self.ahead.map(|ahead| ahead - jump);
            }
            if !self.signs && self.random.one_in(40) {
                self.approvals_start_again();
            }
            if !self.signs && self.random.one_in(8) {
                self.another_device_opens_a_text();
            }
            if !self.signs && self.random.one_in(40) {
                self.happens(Event::ConnectionEnded);
            }
            if self.signs && self.random.one_in(5) {
                self.sets_up();
            }
            if self.lasts && self.random.one_in(6) {
                self.taps_change();
            }
            if self.signs && self.random.one_in(80) {
                self.starts_again();
            }
            let spans = [0, 50, 700, SECOND, 5 * SECOND, 40 * SECOND];
            let span = *self.random.of(&spans);
            if self.random.one_in(60) {
                // Android stops the app, and nobody wakes the machine.
                self.phone.passes(span);
            } else {
                self.passes(span);
            }
        }
        self.gets_well();
    }

    /// Everything works again, and the page says what is true.
    fn gets_well(&mut self) {
        self.is_well = true;
        self.is_in_back = false;
        self.happens(Event::InFront(true));
        self.cannot = None;
        self.knows_clock = [true; 2];
        for computer in 0..2 {
            self.vaults[computer].trouble = None;
            if self.sessions[computer].is_none() {
                self.session_begins(computer);
            }
        }
        self.passes(5 * MINUTE);
        if self.open.is_none() {
            self.opens();
        }
        let key = self.open.clone().expect("a page is open");
        // Whoever sends has given every answer its end.
        assert!(
            self.out.values().all(|out| out.has_ended),
            "{}",
            self.story()
        );
        // Android's page never stays for ever.
        for number in self.checks.keys().copied().collect::<Vec<_>>() {
            self.happens(Event::Checked(number, Checked::Cancelled, self.now()));
        }
        if let Some(ceremony) = &self.ceremony {
            let ended = Event::Signed(ceremony.prompt, SignEnd::Cancelled, self.now());
            self.happens(ended);
        }
        self.sends(Way::Lists(key.0.clone(), self.now()));
        self.passes(SECOND);
        self.happens(Event::LookAgain);
        self.passes(10 * SECOND);
        // The page may have gone over to a newer card, and none is left to go to.
        let key = self.open.clone().expect("a page is open");
        let is_newer = |(newer, truth): (&CardKey, &Truth)| {
            truth.card["state"] == "pending"
                && newer.0 == key.0
                && (self.stands_for.get(newer)).is_some_and(|names| names.contains(&key.1))
        };
        assert!(!self.truths.iter().any(is_newer), "{}", self.story());
        if self.lasts && self.random.one_in(2) {
            // A last change, while whatever was ticked stands on the page.
            self.changes_the_switch(place_of(&key.0));
            self.passes(SECOND);
        }
        // Every change is told now. What the page says has to fit this last word.
        let mut truth = self.truths.get(&key).cloned();
        if let Some(told) = &truth {
            let came = Came {
                computer: key.0.clone(),
                card: json_of(&self.served(&key.0, &told.card)),
                age: self.age(self.now()),
            };
            self.happens(Event::Came(came));
            self.passes(SECOND);
            // Its time can have run out in this second.
            truth = self.truths.get(&key).cloned();
        }
        if let Some(truth) = &truth {
            let page = self.phone.page();
            if truth.text.is_some() && page.state == (State::Open { without: None }) {
                let text = page.text.expect("the card has one").is;
                assert!(matches!(text, TextIs::Here { .. }), "{}", self.story());
            }
            // By its clock the phone can think that it's over, and then it asks.
            let is_asking = self.phone.state() == State::Over;
            if is_asking && truth.card["state"] == "pending" {
                self.passes(5 * SECOND);
                let state = self.phone.state();
                let is_told = matches!(state, State::Open { without: None } | State::Settled(_));
                assert!(is_told, "{state:?}\n{}", self.story());
                return;
            }
        }
        let state = self.phone.state();
        if let State::AtTheVault(stage) = &state {
            // The doubt stays until the requests are over, and longer: nobody has said anything better. And a card that asks
            // for something else by now doesn't take the yes to the last thing.
            let is_an_end = match stage {
                AtVault::MayBeAllowed => true,
                AtVault::NotHeard => self.has_granted(&key),
                AtVault::Asking | AtVault::Unsure | AtVault::Telling => false,
            };
            assert!(is_an_end, "{stage:?}\n{}", self.story());
            return;
        }
        if self.has_granted(&key) && !self.allowed_before.contains(&key) {
            let State::Settled(settled) = &state else {
                panic!("it's allowed, and not {state:?}\n{}", self.story())
            };
            assert!(
                matches!(settled.how, Ending::Allowed(_)),
                "{}",
                self.story()
            );
            return;
        }
        let page = self.phone.page();
        if let Some(signed) = &page.signed
            && signed.only_no.contains(&phone_signed::OnlyNo::OtherVault)
        {
            self.reached.insert("a request of another vault");
        }
        if let Some(signed) = &page.signed
            && state == (State::Open { without: None })
        {
            // Everything is set up, so there's a yes, or a reason that no phone can do anything about.
            let is_right = match &signed.no_yes {
                None | Some(NoYes::NothingOn(_) | NoYes::RequestOver) => true,
                // A check of the person that this page has no way for.
                Some(NoYes::OnlyNo) => !signed.only_no.is_empty(),
                Some(NoYes::VaultRefused(code)) => is_for_good(code),
                _ => false,
            };
            assert!(is_right, "{:?}\n{}", signed.no_yes, self.story());
        }
        if self.lasts && state == (State::Open { without: None }) {
            self.check_that_choices_are_well(&page);
        }
        let truth = truth.map(|truth| truth.card["state"].as_str().expect("a word").to_owned());
        let is_true = match truth.as_deref() {
            Some("pending") => matches!(state, State::Open { without: None }),
            Some(_) => matches!(state, State::Settled(_)),
            // The page may still know how it ended.
            None => matches!(state, State::Gone(_) | State::Settled(_) | State::NotKnown),
        };
        assert!(is_true, "{truth:?} and not {state:?}\n{}", self.story());
    }
}

/// The round of a card.
fn round_of(card: &Value) -> u64 {
    card["round"].as_u64().unwrap_or(0)
}

/// The round that a page is about. Only settings have one.
fn shown_round(page: &Page) -> u64 {
    let facts = page
        .signed
        .as_ref()
        .and_then(|signed| signed.facts.as_deref());
    match facts {
        Some(Facts::Settings(settings)) => settings.round,
        _ => 0,
    }
}

/// The time in the bytes is that of the tap by the clock of the computer which checks them, if the phone knows it, and else its
/// own. A clock that is a little behind the first moment that a vault takes signs with that moment.
fn judge_the_time(ceremony: &Ceremony, signed: &[u8], checks: usize) {
    let says: Value = serde_json::from_slice(signed).expect("it's JSON");
    let time = &says["issued_at_ms"];
    let time = time.as_i64().or_else(|| time.as_str()?.parse().ok());
    let expected = if ceremony.knew_the_clock {
        ceremony.clocks[checks]
    } else {
        ceremony.real
    };
    let ahead = time.expect("a time") - expected;
    assert!((0..=5 * MINUTE).contains(&ahead), "{ahead}");
}

/// Whether what stands on the page is this request.
fn is_named(page: &Page, id: &str) -> bool {
    use phone_signed::Facts;
    let facts = (page.signed.as_ref()).and_then(|signed| signed.facts.as_deref());
    match facts {
        Some(Facts::SecretUse(asked)) => {
            (asked.requests.iter()).any(|one| one.id.as_deref() == Some(id))
        }
        Some(Facts::Install(install)) => install.requests.iter().any(|one| one.id == id),
        Some(Facts::VaultAccess(access)) => access.request_id == id,
        _ => false,
    }
}

fn shown_yes(page: &Page) -> &phone_approval::Yes {
    let signed = page.signed.as_ref().expect("a signed card");
    signed.yes.as_ref().expect("it was offered")
}

/// A card that has ended has no text any more, and nothing that is about it.
fn forgets_the_text(card: &mut Value) {
    if card["state"] != "pending" {
        let members = card.as_object_mut().expect("a card");
        members.remove("transientPreview");
        for option in card["options"].as_array_mut().into_iter().flatten() {
            option.as_object_mut().expect("an option").remove("once");
        }
    }
}

/// The card inside a reply.
fn told(card: &Value) -> Value {
    with(card.clone(), forgets_the_text)
}

fn record(card: &mut Value, option: &str, device: Option<&str>, clock: i64) {
    card["state"] = json!("answered");
    card["answeredChoiceId"] = json!(option);
    card["answeredAtMs"] = json!(clock);
    if card["kind"] == "tool_permission" {
        card["answeredBy"] = json!("user");
    } else if let Some(device) = device {
        card["answeredDevice"] = json!(device);
    }
}

/// Runs many worlds and gives the names of everything that has happened in them.
fn worlds(test: &str, count: u64, sort: Cards) -> BTreeSet<String> {
    let reached = Mutex::new(BTreeSet::new());
    cases(test, count, |case| {
        let mut world = World::new(case, sort);
        world.lives();
        let states = world.seen.iter().map(|(_, page)| {
            // The first word of the state, and for an end how and by whom.
            let state = format!("{:?}", page.state);
            let state = state
                .split([' ', '(', '{'])
                .next()
                .unwrap_or_default()
                .to_owned();
            match &page.state {
                State::Settled(settled) => {
                    let how = format!("{:?}", settled.how);
                    let how = how.split('(').next().unwrap_or_default().to_owned();
                    format!("{state} {how} {:?}", settled.by)
                }
                State::AtTheVault(stage) => format!("{state} {stage:?}"),
                _ => state,
            }
        });
        let lines = world
            .seen
            .iter()
            .filter_map(|(_, page)| Some(format!("{:?}", page.line.as_ref()?)));
        let reasons = (world.seen.iter()).filter_map(|(_, page)| {
            let why = page.signed.as_ref()?.no_yes.as_ref()?;
            Some(format!("{why:?}"))
        });
        let pale = (world.seen.iter()).flat_map(|(_, page)| {
            let pale = page.options.iter().filter_map(|its| its.pale.as_ref());
            pale.map(|why| format!("pale {why:?}")).collect::<Vec<_>>()
        });
        let ticks = (world.seen.iter()).filter_map(|(_, page)| {
            let ticks = format!("{:?}", page.ticks_allow.as_ref()?);
            Some(format!("ticks {}", ticks.split('(').next()?))
        });
        let texts = world.seen.iter().filter_map(|(_, page)| {
            Some(match page.text.as_ref()?.is {
                TextIs::Here { was_read: true, .. } => "text read".to_owned(),
                TextIs::Here { .. } => "text there".to_owned(),
                other => format!("text {other:?}"),
            })
        });
        let texts = texts.chain(world.reached.iter().map(|&what| what.to_owned()));
        let sent = format!("{} answers", world.out.len().min(3));
        reached.lock().unwrap().extend(
            states
                .chain(lines)
                .chain(reasons)
                .chain(texts)
                .chain(pale)
                .chain(ticks)
                .chain([sent]),
        );
    });
    reached.into_inner().unwrap()
}

/// A world in which one of these never happened would prove nothing about it.
fn has_happened(reached: &BTreeSet<String>, all: &[&str]) {
    if std::env::var("PHONE_APPROVAL_CASE").is_ok() {
        return;
    }
    for one in all {
        let is_there = reached.iter().any(|it| it.starts_with(one));
        assert!(is_there, "{one} never happened: {reached:?}");
    }
}

#[test]
fn a_random_world() {
    let reached = worlds("a_random_world", 1_000, Cards::Ordinary);
    let all = [
        "Looking",
        "Away",
        "Open",
        "Checking",
        "Sending",
        "Unsure",
        "NotKnown",
        "Over",
        "Gone",
        "Settled Allowed ThisPhone",
        "Settled Allowed AnotherDevice",
        "Settled Allowed Somebody",
        "Settled Declined ThisPhone",
        "Settled Expired Nobody",
        "Settled Withdrawn Nobody",
        "Changed",
        "NothingApproved",
        "NoCheck(KeyGone)",
        "NotOffered",
        "PhoneNotAccepted",
        "NotAnswered",
        "NotSent",
        "3 answers",
        "text Opening",
        "text there",
        "text read",
        "text Failed",
        "text NotOnThisPhone",
        "TextChanged",
        "a yes with its text",
        "a yes with an old text",
        "a text on two devices",
    ];
    has_happened(&reached, &all);
}

#[test]
fn a_random_world_with_signatures() {
    let reached = worlds("a_random_world_with_signatures", 2_000, Cards::Signed);
    let all = [
        "a request of another vault",
        "a finger too late",
        "Signing",
        "Sending",
        "Unsure",
        "AtTheVault Asking",
        "AtTheVault Unsure",
        "AtTheVault Telling",
        "AtTheVault MayBeAllowed",
        "Settled Allowed ThisPhone",
        "Settled Allowed AnotherDevice",
        "Settled Declined ThisPhone",
        "Settled Expired Nobody",
        "Changed",
        "NothingApproved",
        "NoCheck(KeyGone)",
        "NotSent",
        "Signed(ChangedMeanwhile)",
        "Signed(WrongSignature)",
        "Signed(Time(",
        "Signed(NotVerified)",
        "Signed(VaultNotAllowed",
        "Signed(VaultRefused",
        "Signed(VaultNotReached)",
        "NotHere(Preparing)",
        "NotHere(NoScreenLock)",
        "NotHere(VaultIsAway)",
        "NothingOn(NoneOn)",
        "NothingOn(NoLengthInCommon)",
        "RequestOver",
        "NotReadYet",
        "VaultRefused(PhoneAccessOff)",
    ];
    has_happened(&reached, &all);
}

#[test]
fn a_random_world_with_lasting_choices() {
    let reached = worlds("a_random_world_with_lasting_choices", 2_000, Cards::Lasting);
    let all = [
        "Signing",
        "Sending",
        "Unsure",
        "Settled Allowed ThisPhone",
        "Settled Allowed AnotherDevice",
        "Changed",
        "NothingApproved",
        "NoCheck(KeyGone)",
        "NotAnswered",
        "NotSent",
        "Signed(ChangedMeanwhile)",
        "Signed(WrongSignature)",
        "Signed(NotVerified)",
        "ticks Reading",
        "ticks These",
        "ticks NotRead",
        "pale ComputerTooOld",
        "pale NotHere(Preparing)",
        "pale NotHere(NotAccepted)",
        "a tick during the question",
        "a sheet read",
        "rows on the page read",
        "a press before the end",
        "one signed choice",
        "a choice and ticks",
        "the same signature again",
        "a computer with false names",
        "a signature for another card",
        "a second key introduced",
        "a yes right behind the introduction",
        "a yes without a finger",
        "a finger in place of a tap",
        "a finger for nothing",
        "a tap refused",
        "Signed(TapNotSetUp)",
    ];
    has_happened(&reached, &all);
}

#[test]
fn a_random_world_of_changing_settings() {
    let reached = worlds(
        "a_random_world_of_changing_settings",
        // A newer card that comes while nobody knows what became of an answer is there about once in 800 worlds.
        4_000,
        Cards::Settings,
    );
    let all = [
        "GivesWay",
        "Replaced",
        "Settled Allowed ThisPhone",
        "Settled Allowed AnotherDevice",
        "Settled Declined ThisPhone",
        "Settled Withdrawn Nobody",
        "Signed(NotVerified)",
        "over from Open",
        "over from GivesWay",
        "over from Signing",
        "over from Sending",
        "over from Settled",
        "over from a doubt",
        "over from an old alert",
        "over several at once",
    ];
    has_happened(&reached, &all);
}
