//! Everything at once: an account with its cards, other devices that answer them, Android, a bad network, a wrong clock and an
//! impatient person. The app may end at any point.
//!
//! The world knows what the account really has, which code each device really shows, and what the person has typed. After every
//! single event the rules of [`World::check`] are looked at. In the end the world is well, and the phone has to say what is
//! true.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

use cortexkit_fed_client::approvals::{
    Answer, ApprovalError, Card, CardNow, Outcome, PendingCards, PhoneRegistration, SignerError,
};
use phone_devices::{
    Action, Arrival, Button, CallId, CardId, Check, Ended, Entry, Event, Key, KeyLook, Kind,
    Member, Millis, NoKey, Page, Private, ReadId, Row, State, Tap, Typed, Version, Yes,
};
use serde_json::json;

use crate::notices::over;
use crate::support::{
    HOUR, MINUTE, OWN, P256, Phone, Random, SECOND, START, cases, decided, device_id, joins, key,
    link_id, linked, listed, pair_joins, refused, registration, removal, removal_id, rotation,
    version, with,
};

const VERSIONS: usize = 5;
/// Each version of a card, once as it is and once held by the account, which is no other request.
const VARIANTS: usize = 2;

type Deck = BTreeMap<CardId, Vec<[Card; VARIANTS]>>;

/// The whole life of every card, read once. In some versions the device has other keys, so another code, and the first removal
/// is about the device that also wants to join.
fn deck() -> &'static Deck {
    static DECK: OnceLock<Deck> = OnceLock::new();
    DECK.get_or_init(|| {
        let mut rows = Vec::new();
        let mut ids = Vec::new();
        for (id, number) in [
            (device_id(1), 1),
            (device_id(2), 2),
            (device_id(3), 3),
            (removal_id(4), 1),
            (removal_id(5), 5),
            (link_id(6), 6),
        ] {
            for at in 0..VERSIONS {
                let keys = number + if at >= 3 { 10 } else { 0 };
                let own = match id.kind {
                    Kind::Device if number == 2 => pair_joins(2, keys),
                    Kind::Device => joins(number, keys),
                    Kind::Link => linked(6),
                    Kind::Deletion => unreachable!("it's no card"),
                    _ if number == 1 => removal(4, keys),
                    _ => rotation(5, keys),
                };
                let own = with(version(own, at as u64 + 1), |row| {
                    let time = if id.kind == Kind::Device {
                        "activate_after_ms"
                    } else {
                        "execute_after_ms"
                    };
                    row[time] = json!((START + (number as i64) * 20 * MINUTE).to_string());
                });
                let held = with(own.clone(), |row| {
                    row["automatic_hold"] = json!("coverage_incomplete");
                });
                rows.extend([own, held]);
            }
            ids.push(id);
        }
        // Each list keeps its order, and they come in this one.
        let mut cards = listed(&rows).cards.into_iter();
        assert_eq!(cards.len(), rows.len());
        ids.into_iter()
            .map(|id| {
                let versions = (0..VERSIONS)
                    .map(|_| [cards.next().unwrap(), cards.next().unwrap()])
                    .collect();
                (id, versions)
            })
            .collect()
    })
}

/// How a request really stands.
#[derive(Clone, Debug, PartialEq)]
enum Truth {
    NotThere,
    Waits { version: usize, variant: usize },
    Ended { version: usize, state: &'static str },
}

/// Something on its way.
#[derive(Clone, Debug)]
enum Way {
    /// A reading reaches the account.
    Asks(ReadId),
    /// The library asks what has to be signed.
    Challenge(CallId),
    /// The challenge ends before anybody has signed.
    ChallengeEnds(CallId),
    /// A signed answer reaches the account, and its reply finds the way back or doesn't.
    Brings(CallId),
    /// A signed registration reaches the account.
    Registers(CallId),
    /// Something arrives at the phone.
    Arrives(Event),
}

struct Out {
    id: CardId,
    card: Card,
    answer: Answer,
}

struct World {
    phone: Phone,
    random: Random,
    truths: BTreeMap<CardId, Truth>,
    /// Every answer of this phone that the account has taken, with the state it led to.
    taken: BTreeMap<CardId, &'static str>,
    ways: Vec<(Millis, Way)>,
    calls: HashMap<CallId, Out>,
    /// The answers without an end.
    active: BTreeSet<CallId>,
    prompts: BTreeSet<CallId>,
    /// The calls whose signature was handed over, and those that were dropped.
    given: BTreeSet<CallId>,
    signed: BTreeSet<CallId>,
    dropped: BTreeSet<CallId>,
    /// What was typed last into the field that is open.
    typed: Option<String>,
    /// The confirmed ends that have reached the phone.
    confirmed: BTreeSet<CardId>,
    /// How the last reading ended: whether it was empty, or that it failed.
    last_list: Option<bool>,
    /// The codes of the devices that want to join, as far as it's certain which ones the phone knows.
    joining: Option<Vec<String>>,
    readings: BTreeSet<ReadId>,
    arrival: Option<Arrival>,
    /// What the store has.
    stored: Option<PhoneRegistration>,
    /// An answer has ended since the reading under way began.
    has_ended_meanwhile: bool,
    is_key_lost: bool,
    notice: u64,
    is_well: bool,
    /// How often the account has taken a yes and a no, and how often an answer was taken back.
    count: (u32, u32, u32),
    log: Vec<String>,
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random::new(case);
        let mut phone = Phone::new();
        phone.now.real += *random.of(&[0, 0, -3 * HOUR, 5 * HOUR, 25 * MINUTE]);
        let mut world = Self {
            phone,
            truths: deck()
                .keys()
                .map(|id| (id.clone(), Truth::NotThere))
                .collect(),
            stored: (!random.one_in(4)).then(registration),
            random,
            taken: BTreeMap::new(),
            ways: Vec::new(),
            calls: HashMap::new(),
            active: BTreeSet::new(),
            prompts: BTreeSet::new(),
            given: BTreeSet::new(),
            signed: BTreeSet::new(),
            dropped: BTreeSet::new(),
            typed: None,
            confirmed: BTreeSet::new(),
            last_list: None,
            joining: None,
            readings: BTreeSet::new(),
            arrival: None,
            is_key_lost: false,
            has_ended_meanwhile: false,
            notice: 10,
            is_well: false,
            count: (0, 0, 0),
            log: Vec::new(),
        };
        world.starts();
        world
    }

    fn starts(&mut self) {
        self.does(Event::SignedIn(Member {
            own_device: OWN.to_owned(),
            registration: self.stored.clone(),
            seen: Vec::new(),
            deletion: None,
        }));
        self.does(Event::Front);
    }

    /// The app is gone with everything that it had in memory. What was signed may still arrive.
    fn app_ends(&mut self) {
        self.log.push("the app ends".to_owned());
        self.phone.devices = phone_devices::Devices::new(self.phone.now);
        self.ways.retain(|(_, way)| matches!(way, Way::Brings(_)));
        // A new life counts its calls anew, and what arrives of an old one must not be taken for one of them.
        let brings = std::mem::take(&mut self.ways);
        for (_, way) in brings {
            if let Way::Brings(call) = way
                && self.random.one_in(2)
            {
                self.takes(call);
            }
        }
        self.calls.clear();
        self.active.clear();
        self.prompts.clear();
        self.given.clear();
        self.signed.clear();
        self.dropped.clear();
        self.readings.clear();
        self.confirmed.clear();
        self.typed = None;
        self.last_list = None;
        self.joining = None;
        self.starts();
    }

    fn later(&mut self, way: Way) {
        let delay = if self.is_well {
            100
        } else {
            *self.random.of(&[50, 200, 900, 4 * SECOND, 25 * SECOND])
        };
        self.ways.push((self.phone.now.steady + delay, way));
    }

    fn is_lost(&mut self) -> bool {
        !self.is_well && self.random.one_in(4)
    }

    // ---- The account ----

    fn waiting(&self) -> Vec<Card> {
        (self.truths.iter())
            .filter_map(|(id, truth)| match truth {
                Truth::Waits { version, variant } => Some(deck()[id][*version][*variant].clone()),
                _ => None,
            })
            .collect()
    }

    fn lists(&self) -> PendingCards {
        PendingCards {
            cards: self.waiting(),
            unreadable: Vec::new(),
        }
    }

    /// What the library finds when it looks at the card again.
    fn now(&mut self, id: &CardId) -> CardNow {
        if self.is_lost() {
            return CardNow::Unknown(ApprovalError::Transport);
        }
        match &self.truths[id] {
            Truth::NotThere => CardNow::NotWaiting { state: None },
            Truth::Ended { state, .. } => CardNow::NotWaiting {
                // A device just leaves its list, whatever was decided.
                state: (id.kind != Kind::Device).then(|| (*state).to_owned()),
            },
            Truth::Waits { version, variant } => {
                CardNow::Waiting(Box::new(deck()[id][*version][*variant].clone()))
            }
        }
    }

    /// Whether the account still has the request as it is on this card.
    fn is_current(&self, id: &CardId, card: &Card) -> Option<usize> {
        match &self.truths[id] {
            Truth::Waits { version, .. } if deck()[id][*version].contains(card) => Some(*version),
            _ => None,
        }
    }

    /// A signed answer arrives. The account takes it if the card is still the same.
    fn takes(&mut self, call: CallId) -> Option<&'static str> {
        let out = &self.calls[&call];
        let version = self.is_current(&out.id, &out.card)?;
        let state = match (out.id.kind, out.answer) {
            (_, Answer::Cancel) => "cancelled",
            (Kind::Device, Answer::Approve) => "active",
            (_, Answer::Approve) => "retiring",
        };
        let id = out.id.clone();
        self.truths
            .insert(id.clone(), Truth::Ended { version, state });
        self.taken.insert(id, state);
        match state {
            "cancelled" => self.count.1 += 1,
            _ => self.count.0 += 1,
        }
        Some(state)
    }

    /// Something happens in the account without this phone.
    fn account_moves(&mut self) {
        let ids: Vec<CardId> = self.truths.keys().cloned().collect();
        let id = self.random.of(&ids).clone();
        let next = match self.truths[&id].clone() {
            Truth::NotThere => Truth::Waits {
                version: 0,
                variant: self.random.below(2) as usize,
            },
            Truth::Waits { version, variant } => match self.random.below(4) {
                0 => Truth::Waits {
                    version,
                    variant: 1 - variant,
                },
                1 if version + 1 < VERSIONS => Truth::Waits {
                    version: version + 1,
                    variant,
                },
                2 => Truth::Ended {
                    version,
                    state: "cancelled",
                },
                _ => Truth::Ended {
                    version,
                    state: match id.kind {
                        Kind::Device => "active",
                        Kind::Removal => "removed",
                        Kind::Link => "merged",
                        Kind::Deletion => unreachable!("it's no card"),
                    },
                },
            },
            // It comes back as a newer request.
            Truth::Ended { version, .. } if version + 2 < VERSIONS && self.random.one_in(3) => {
                self.taken.remove(&id);
                Truth::Waits {
                    version: version + 2,
                    variant: 0,
                }
            }
            Truth::Ended { .. } => return,
        };
        self.log.push(format!("{id:?} is {next:?}"));
        self.truths.insert(id.clone(), next.clone());
        self.notice += 1;
        if self.random.one_in(2)
            && let Truth::Ended { version, state } = next
        {
            let notice = over(self.notice, &id, state, version as u64 + 2);
            self.later(Way::Arrives(Event::Notice(notice)));
        }
    }

    // ---- What arrives ----

    fn goes(&mut self, way: Way) {
        match way {
            Way::Asks(number) => {
                let end = if self.is_lost() {
                    Err(match self.random.below(4) {
                        0 => ApprovalError::RenewToken,
                        1 => ApprovalError::InvalidReply,
                        _ => ApprovalError::Transport,
                    })
                } else {
                    Ok(self.lists())
                };
                self.later(Way::Arrives(Event::Read(
                    number,
                    Private(end),
                    Box::new(Ok(None)),
                )));
            }
            Way::Challenge(call) if self.calls.contains_key(&call) => {
                let (id, card) = (self.calls[&call].id.clone(), self.calls[&call].card.clone());
                if self.is_lost() {
                    self.ends(call, Err(ApprovalError::Transport));
                } else if self.is_current(&id, &card).is_none() {
                    let now = self.now(&id);
                    let end = match now {
                        CardNow::Unknown(_) => Err(refused("invalid_request")),
                        now => Ok(Outcome::Changed { now }),
                    };
                    self.ends(call, end);
                } else {
                    if !self.is_well {
                        self.later(Way::ChallengeEnds(call));
                    }
                    self.does(Event::AskedToSign(call));
                }
            }
            // The registration.
            Way::Challenge(call) => {
                self.does(Event::AskedToSign(call));
            }
            Way::ChallengeEnds(call) => {
                let is_open =
                    !self.is_well && !self.given.contains(&call) && !self.dropped.contains(&call);
                if is_open && self.random.one_in(4) {
                    self.does(Event::SigningOver(call));
                    // The library doesn't wait for a signature any more, so none may be given to it from now on.
                    self.dropped.insert(call);
                    let id = self.calls[&call].id.clone();
                    let now = self.now(&id);
                    self.ends(call, Ok(Outcome::Changed { now }));
                } else if is_open {
                    self.later(Way::ChallengeEnds(call));
                }
            }
            Way::Brings(call) => {
                let (id, card) = (self.calls[&call].id.clone(), self.calls[&call].card.clone());
                // Both sendings may be lost on the way there, or both replies on the way back.
                let arrives = !self.is_lost();
                let state = if arrives { self.takes(call) } else { None };
                let is_heard = arrives && !self.is_lost();
                let end = match state {
                    Some(state) if is_heard => {
                        self.confirmed.insert(id);
                        Ok(decided(&card, state))
                    }
                    None if is_heard => {
                        let now = self.now(&id);
                        Ok(Outcome::Changed { now })
                    }
                    _ => {
                        let now = self.now(&id);
                        let cause = ApprovalError::Transport;
                        Ok(Outcome::Unconfirmed { now, cause })
                    }
                };
                self.ends(call, end);
            }
            Way::Registers(call) => {
                let end = if self.is_lost() {
                    Err(ApprovalError::RegistrationUnconfirmed)
                } else {
                    Ok(Box::new(registration()))
                };
                self.later(Way::Arrives(Event::Registered(call, end)));
            }
            Way::Arrives(event) => {
                if let Event::Read(number, Private(end), _) = &event
                    && self.readings.remove(number)
                {
                    self.last_list = end.as_ref().ok().map(|lists| lists.cards.is_empty());
                    self.joining = None;
                    if let Ok(lists) = end
                        && !self.has_ended_meanwhile
                    {
                        let joins = lists
                            .cards
                            .iter()
                            .filter(|card| matches!(card, Card::Device(_)));
                        self.joining =
                            Some(joins.map(|card| card.code().unwrap().to_owned()).collect());
                    }
                }
                if let Event::Answered(call, _) = &event {
                    self.active.remove(call);
                    // It can bring a newer card, or take one away.
                    self.joining = None;
                    self.has_ended_meanwhile = true;
                }
                self.does(event);
            }
        }
    }

    fn ends(&mut self, call: CallId, end: Result<Outcome, ApprovalError>) {
        self.later(Way::Arrives(Event::Answered(call, Private(Box::new(end)))));
    }

    // ---- The phone ----

    fn does(&mut self, event: Event) {
        let before = self.phone.devices.page();
        let name = format!("{event:?}");
        self.log.push(format!("{} {name}", self.phone.now.steady));
        if let Event::Signed(call, _) = &event {
            self.prompts.remove(call);
        }
        let actions = self.phone.does(event.clone());
        for action in actions {
            self.log.push(format!("    {action:?}"));
            self.acts(action, &event, before.as_ref());
        }
        self.check();
    }

    fn acts(&mut self, action: Action, event: &Event, before: Option<&Page>) {
        match action {
            Action::Read(number) => {
                self.readings.insert(number);
                self.has_ended_meanwhile = false;
                assert_eq!(self.readings.len(), 1, "one reading at a time");
                self.later(Way::Asks(number));
            }
            Action::Renew => {
                let is_new = !self.is_lost();
                self.later(Way::Arrives(Event::Renewed(is_new)));
            }
            Action::LookAtKey => {
                let look = if self.is_key_lost {
                    KeyLook::Gone
                } else {
                    KeyLook::There(key(P256))
                };
                self.later(Way::Arrives(Event::KeyLooked(look)));
            }
            Action::MakeKey(call) => {
                assert!(self.stored.is_none(), "never in place of a registered one");
                let end = if self.is_lost() {
                    Err(NoKey::Failed)
                } else {
                    Ok(key(P256))
                };
                self.later(Way::Arrives(Event::KeyMade(call, end)));
            }
            Action::Register(call, _) => self.later(Way::Challenge(call)),
            Action::KeepRegistration(registration) => self.stored = Some(*registration),
            Action::ForgetRegistration | Action::ForgetKey => self.stored = None,
            Action::Answer(answer) => {
                let page = before.expect("an answer comes from a page");
                let card = answer.card.0;
                match (event, answer.answer) {
                    (Event::Confirm(at), Answer::Approve) => {
                        assert_eq!(page.state, State::Typing(Entry::Right));
                        // The heart of it: the code of exactly this card was typed, on exactly this page.
                        let typed = self.typed.as_ref().expect("a code was typed");
                        assert_eq!(*at, page.version);
                        assert_eq!(typed, card.code().unwrap(), "a yes without its code");
                        assert_ne!(page.yes, Yes::SameDeviceJoins);
                        assert_ne!(page.id.kind, Kind::Link, "nobody can allow one");
                    }
                    (Event::Tap(tap), Answer::Cancel) => {
                        assert_eq!((tap.version, tap.button), (page.version, Button::No));
                    }
                    other => panic!("an answer by itself: {other:?}"),
                }
                let is_doubled = self
                    .active
                    .iter()
                    .any(|call| self.calls[call].id == page.id);
                assert!(!is_doubled, "two answers to one card");
                self.active.insert(answer.call);
                let out = Out {
                    id: page.id.clone(),
                    card,
                    answer: answer.answer,
                };
                self.calls.insert(answer.call, out);
                self.later(Way::Challenge(answer.call));
            }
            Action::OpenPrompt(call, _) => {
                assert!(self.prompts.is_empty(), "two prompts");
                assert!(!self.dropped.contains(&call));
                self.prompts.insert(call);
            }
            Action::ClosePrompt(call) => {
                assert!(self.prompts.remove(&call), "it wasn't open");
            }
            Action::GiveSignature(call, Private(end)) => {
                assert!(!self.dropped.contains(&call), "a signature after its end");
                assert!(self.given.insert(call), "two signatures");
                if end.is_ok() {
                    self.signed.insert(call);
                }
                match (end, self.calls.contains_key(&call)) {
                    (Ok(_), true) => self.later(Way::Brings(call)),
                    (Ok(_), false) => self.later(Way::Registers(call)),
                    (Err(error), true) => self.ends(call, Err(ApprovalError::Signer(error))),
                    (Err(error), false) => {
                        let end = Err(ApprovalError::Signer(error));
                        self.later(Way::Arrives(Event::Registered(call, end)));
                    }
                }
            }
            Action::Abandon(call) => {
                assert!(!self.signed.contains(&call), "too late to take it back");
                self.count.2 += 1;
                self.is_dropped(call);
            }
            Action::Show(place) => {
                if let phone_devices::Place::Page(id) = place {
                    assert_eq!(self.phone.page().id, id);
                }
            }
            Action::ClearAlerts => {
                assert_eq!(self.last_list, Some(true));
                assert!(self.phone.devices.section().rows.is_empty());
            }
            Action::Confirm(_) => {}
            Action::CancelDeletion(_) | Action::KeepDeletion(_) => panic!("nobody deletes it"),
            Action::AccountEnded(_) => panic!("nobody has ended it"),
            Action::RemovalKeyed(..) => panic!("nobody requested key setup for a removal"),
        }
    }

    /// The driver has dropped the library's call.
    fn is_dropped(&mut self, call: CallId) {
        self.dropped.insert(call);
        self.active.remove(&call);
        self.ways.retain(|(_, way)| {
            !matches!(way,
                Way::Challenge(of) | Way::ChallengeEnds(of) | Way::Arrives(Event::Answered(of, _) | Event::KeyMade(of, _))
                if *of == call)
        });
    }

    /// The rules above all others, after every event.
    fn check(&mut self) {
        let section = self.phone.devices.section();
        if section.nothing_waits {
            assert_eq!(
                self.last_list,
                Some(true),
                "nobody has said that nothing waits"
            );
            assert_eq!(section.check, Check::Checked);
            assert!(self.readings.is_empty() && section.rows.is_empty());
        }
        let arrival = self.phone.devices.arrival();
        if arrival == Some(Arrival::NothingWaits) && self.arrival != arrival {
            assert!(self.last_list.is_some() && self.readings.is_empty());
        }
        self.arrival = arrival;
        assert_eq!(section.count as usize, section.rows.len());
        let page = self.phone.devices.page();
        let has_field = page
            .as_ref()
            .is_some_and(|page| matches!(page.state, State::Typing(_) | State::Answering { .. }));
        if !has_field {
            // Whatever was typed is forgotten with its field. A new one begins empty.
            self.typed = None;
        }
        let Some(page) = page else {
            return;
        };
        if let State::Ended(Ended::ByThisPhone(_)) = page.state {
            assert!(
                self.confirmed.contains(&page.id),
                "the account hasn't said so"
            );
        }
        // The code on a removal's page is never one that a join has to be told.
        if let Some(code) = &page.code {
            assert_eq!(page.id.kind, Kind::Removal);
            if let Some(joining) = &self.joining {
                assert!(!joining.iter().any(|join| join == code.as_str()));
            }
        }
        if matches!(page.state, State::Waiting) {
            assert!(!matches!(page.yes, Yes::Over));
        }
    }

    // ---- The person ----

    fn person(&mut self) {
        let page = self.phone.devices.page();
        let code_of = |id: &CardId, truths: &BTreeMap<CardId, Truth>| match truths[id] {
            // What the device shows, or for a removal what the page shows.
            Truth::Waits { version, .. } | Truth::Ended { version, .. } => {
                // Nobody asks for one of a link.
                let code = deck()[id][version][0].code();
                code.unwrap_or("0000-0000-0000").to_owned()
            }
            Truth::NotThere => "0000-0000-0000".to_owned(),
        };
        if let Some(call) = self.prompts.first().copied()
            && self.random.one_in(2)
        {
            let end = match self.random.below(8) {
                0 => Err(SignerError::Cancelled),
                1 if self.random.one_in(6) => {
                    self.is_key_lost = true;
                    Err(SignerError::KeyLost)
                }
                2 => Err(SignerError::Failed),
                _ => Ok(vec![1, 2, 3]),
            };
            return self.does(Event::Signed(call, Private(end)));
        }
        let Some(page) = page else {
            let rows = self.phone.devices.section().rows;
            let event = match self.random.below(8) {
                0 => Event::AlertTapped,
                1 => Event::BellOpened,
                2 => Event::SetUp,
                3 => Event::LeaveSetUp,
                4 => Event::Close,
                _ if rows.is_empty() => Event::LookAgain,
                _ => match self.random.of(&rows) {
                    Row::Card(row) => Event::Open(row.id.clone()),
                    Row::Unreadable { .. } | Row::Deletion | Row::Addition(_) => return,
                },
            };
            return self.does(event);
        };
        let version = if self.random.one_in(20) {
            Version(page.version.0.saturating_sub(1))
        } else {
            page.version
        };
        if let State::Typing(entry) = page.state
            && !self.random.one_in(4)
        {
            if entry == Entry::Right && self.random.one_in(2) {
                return self.does(Event::Confirm(version));
            }
            let ids: Vec<CardId> = deck().keys().cloned().collect();
            let right = code_of(&page.id, &self.truths);
            let text = match self.random.below(8) {
                0 => right[..right.len() - 1].to_owned(),
                1 => format!("{right}1"),
                2 => code_of(&self.random.of(&ids).clone(), &self.truths),
                _ => right,
            };
            self.does(Event::Typed(version, Typed::new(text.clone())));
            if version == page.version && !matches!(self.phone.state(), State::Typing(_)) {
                panic!("the field is open");
            }
            if version == page.version {
                self.typed = Some(text);
            }
            return;
        }
        let event = match self.random.below(14) {
            0 => Event::Close,
            1 => Event::LookAgain,
            2 => Event::CloseField,
            3 => Event::SetUp,
            4 => Event::Confirm(version),
            5 | 6 => Event::Tap(Tap {
                version,
                button: Button::No,
            }),
            7 => Event::AlertTapped,
            _ => Event::Tap(Tap {
                version,
                button: Button::Yes,
            }),
        };
        self.does(event);
    }

    // ---- The time ----

    /// Lets everything happen until then, in its order, with a `Tick` whenever the phone wants one.
    fn passes(&mut self, span: Millis) {
        let end = self.phone.now.steady + span;
        let mut turns = 0;
        loop {
            turns += 1;
            assert!(turns < 10_000, "it runs in a circle");
            let wake = self.phone.devices.wake_at().filter(|at| *at <= end);
            let way = (self.ways.iter().enumerate())
                .min_by_key(|(place, (at, _))| (*at, *place))
                .map(|(place, (at, _))| (*at, place))
                .filter(|(at, _)| *at <= end);
            match (way, wake) {
                (Some((at, place)), wake) if wake.is_none_or(|wake| at <= wake) => {
                    self.phone.waits((at - self.phone.now.steady).max(0));
                    let (_, way) = self.ways.remove(place);
                    self.goes(way);
                }
                (_, Some(at)) => {
                    self.phone.waits((at - self.phone.now.steady).max(0));
                    self.does(Event::Tick);
                }
                (_, None) => break,
            }
        }
        self.phone.waits(end - self.phone.now.steady);
    }

    fn step(&mut self) {
        match self.random.below(20) {
            0..=2 => self.account_moves(),
            3 => {
                let event = self
                    .random
                    .of(&[Event::Connected, Event::AlertCame])
                    .clone();
                self.does(event);
            }
            4 if self.prompts.is_empty() => {
                self.does(Event::Back);
                let span = *self.random.of(&[SECOND, MINUTE, HOUR]);
                self.passes(span);
                self.does(Event::Front);
            }
            5 if self.random.one_in(4) => self.app_ends(),
            7 if self.random.one_in(6) => {
                self.phone.now.real += *self.random.of(&[-HOUR, HOUR, 20 * MINUTE]);
            }
            _ => {
                for _ in 0..self.random.below(8) {
                    self.person();
                    self.passes(800);
                }
            }
        }
        let span = *self
            .random
            .of(&[10, 300, 800, 800, 2 * SECOND, 12 * SECOND, MINUTE]);
        self.passes(span);
    }

    /// The network is good, everything that was on its way has ended, and the person looks again.
    fn gets_well(&mut self) {
        self.log.push("it gets well".to_owned());
        self.is_well = true;
        if let Some(call) = self.prompts.first().copied() {
            self.does(Event::Signed(call, Private(Err(SignerError::Cancelled))));
        }
        self.passes(5 * MINUTE);
        self.does(Event::LookAgain);
        self.passes(MINUTE);

        let section = self.phone.devices.section();
        let mut rows: Vec<CardId> = (section.rows.iter())
            .map(|row| match row {
                Row::Card(row) => row.id.clone(),
                other => panic!("{other:?}"),
            })
            .collect();
        let mut real: Vec<CardId> = (self.truths.iter())
            .filter(|(_, truth)| matches!(truth, Truth::Waits { .. }))
            .map(|(id, _)| id.clone())
            .collect();
        rows.sort();
        real.sort();
        assert_eq!(rows, real, "the bell shows what waits");
        assert_eq!(section.nothing_waits, section.rows.is_empty());

        // Every card that waits can still be answered: nothing has got stuck.
        self.does(Event::Close);
        self.does(Event::LeaveSetUp);
        for id in real {
            if self.phone.devices.approvals().key != Key::Ready {
                break;
            }
            self.does(Event::Open(id.clone()));
            self.passes(SECOND);
            let page = self.phone.page();
            assert_eq!(page.state, State::Waiting, "{id:?}");
            assert!(page.no);
            let (version, button) = (page.version, Button::No);
            self.does(Event::Tap(Tap { version, button }));
            self.passes(SECOND);
            let call = *self.prompts.first().expect("the person is asked");
            self.does(Event::Signed(call, Private(Ok(vec![1]))));
            self.passes(20 * SECOND);
            assert!(matches!(
                self.phone.state(),
                State::Ended(Ended::ByThisPhone(_))
            ));
            assert_eq!(self.taken[&id], "cancelled");
        }
        self.does(Event::Close);
        self.passes(MINUTE);
        // At rest nothing happens but at the cards' own times.
        self.ways.clear();
        assert!(self.readings.is_empty());
    }
}

impl Drop for World {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let from = self.log.len().saturating_sub(60);
            eprintln!("{}", self.log[from..].join("\n"));
        }
    }
}

#[test]
fn a_random_world() {
    deck();
    cases("random::a_random_world", 500, |case| {
        let mut world = World::new(case);
        for _ in 0..80 {
            world.step();
        }
        world.gets_well();
    });
}

/// The world of the test above must really reach what it is about. Otherwise its rules hold because nothing happens.
#[test]
fn the_random_world_is_lively() {
    let (mut yes, mut no, mut taken_back) = (0, 0, 0);
    for case in 0..100 {
        let mut world = World::new(case);
        for _ in 0..80 {
            world.step();
            // An end of the app forgets them, so they're counted as they come.
            yes += world.count.0;
            no += world.count.1;
            taken_back += world.count.2;
            world.count = (0, 0, 0);
        }
    }
    let counts = format!("{yes} times yes, {no} times no, {taken_back} taken back");
    assert!(yes > 50 && no > 50 && taken_back > 50, "{counts}");
}
