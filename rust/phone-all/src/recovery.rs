//! Joins [`phone_recovery`] to the core: a computer asks for a file that holds its recovery key, and a file is opened to see the 24 words.
//!
//! **Three things stay in the one place in memory that they were given in:** what a passkey has given, the words of an opened file, and the
//! bytes of a chosen one. They pass through here in types that wipe themselves, and nothing of them is kept, noted or printed.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use phone_feature::causes::{KnownNames, Reasons, Trouble};
use phone_feature::{
    AndroidEnd, AskAndroid, Call, Change, ComputerId, ComputerKey, ComputerName, Event, Facts,
    Failure, Feature, Found, Key, Lane, Millis, Now, Number, Numbers, Order, PageNumber,
    PasskeyGave, Random, Sentence, Session, SignEnd, SigningHere, Tap, TapEnd, Waits, WipedBytes,
};
use phone_recovery::opening::{self, ChooseEnd, FileId, Opening};
use phone_recovery::phone_approval::{self, Kind, NotHere};
use phone_recovery::{
    Action, Body, End, Event as Its, FEATURE, Found as Line, Gave, LARGEST_FILE, Line as LastLine,
    LockingValue, Making, Page as Shown, PageId, PasskeyEnd, PasskeyId, Refusal, SEAL, SaveEnd,
    SaveId, SendEnd, SendId, Served, SignId, Signs, Stage, Touch, may_be_a_file,
};
use phone_wire::Json;
use phone_wire::services::{CINGULATE, CLAUSTRUM};
use serde_json::json;
use serde_json::value::RawValue;

const READ: &str = "consent.get";
const DECLINE: &str = "consent.answer";

/// So long a computer may take for its card, and so long one without a session is waited for before the page says so.
const PATIENCE: Millis = 30_000;

/// The pause after a reading in vain, and after twice as long each further time, up to the longest.
const FIRST_PAUSE: Millis = 3_000;
const LONGEST_PAUSE: Millis = 60_000;

/// Room for the lines, names included. One takes some 4 KB. When there are this many, the next request isn't sent, and the page says why.
const ROOM: usize = 64 * 1_024;

/// What a line may take whose seal can't be opened any more, because nobody can say it.
const UNKNOWN_LINE: usize = 8 * 1_024;

/// The rows of the bell: a file that only has to be saved, and a request whose file isn't there yet.
const UNSAVED: &str = "file-unsaved";
const UNFINISHED: &str = "file-unfinished";

type Orders = Vec<Order<OpenRecovery, RecoveryPage>>;

/// A request at the vault of a computer: the computer's public key, and what its vault calls the request. It names a line.
type Place = (String, String);

/// What the page is opened for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenRecovery {
    /// A computer asks for a recovery file, or has asked, and the file isn't saved yet.
    Card {
        /// The computer.
        computer: ComputerKey,
        /// Its card there.
        card: Arc<str>,
    },
    /// "Vault recovery" in Settings: what isn't saved yet, and opening a file.
    File,
}

/// What the person does on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnRecovery {
    /// A touch on the page of a card, which has this number. **Also the cross and going back are such a touch:** the page may have to ask
    /// first, and it ends by itself when it's over.
    Touch(PageId, Touch),
    /// "Open a recovery file", or "Open another file".
    Choose,
    /// "Done", or going back from the words. The page before them is there again.
    Back,
}

/// All that the page shows.
#[derive(Clone, Debug, PartialEq)]
pub enum RecoveryPage {
    /// The page of a card.
    Card(CardPage),
    /// "Vault recovery", or the words.
    File(FilePage),
}

/// The page of a card.
#[derive(Clone, Debug, PartialEq)]
pub struct CardPage {
    /// The computer that asks.
    pub computer: ComputerKey,
    /// What the person calls it. `None` when it isn't paired any more.
    pub name: Option<Arc<ComputerName>>,
    /// Its card there.
    pub card: Arc<str>,
    /// How it stands.
    pub now: CardNow,
}

/// How a card stands.
#[derive(Clone, Debug, PartialEq)]
pub enum CardNow {
    /// It's being read.
    Reading,
    /// It couldn't be read, or its computer isn't there. It's tried again by itself.
    NotRead,
    /// The computer doesn't have it any more, or isn't paired any more.
    NoLongerOpen,
    /// It's here.
    Is(Arc<MakingNow>),
}

/// Making the file, with what the screen would otherwise have to work out.
#[derive(Clone, Debug, PartialEq)]
pub struct MakingNow {
    /// How far it is.
    pub page: Shown,
    /// "3f9c a1d2", the recovery key as the computer shows it. `None` when the card can't be read.
    pub short_key: Option<String>,
    /// "CortexKit recovery 3f9ca1d2", what the password manager calls a passkey for this key.
    pub passkey: Option<String>,
    /// The vault has refused and named another computer that can do something about it, and that one is paired.
    pub remedy: Option<Arc<ComputerName>>,
    /// Why the file couldn't be made, when the vault sent a known cause in place of a general refusal.
    pub explanation: Option<Trouble>,
}

/// "Vault recovery".
#[derive(Clone, Debug)]
pub struct FilePage {
    /// Opening a file, up to the words. **The screen lets go of the words with the next page.**
    pub opening: opening::Page,
    /// What isn't saved yet. Each one leads to its card's page.
    pub unfinished: Arc<[UnfinishedFile]>,
}

/// The words are the same only when they are the same piece of memory: nobody compares them one by one.
impl PartialEq for FilePage {
    fn eq(&self, other: &Self) -> bool {
        use opening::Page::{Start, Words};
        let is_same = match (&self.opening, &other.opening) {
            (
                Start { trouble, is_busy },
                Start {
                    trouble: its,
                    is_busy: its_is,
                },
            ) => (trouble, is_busy) == (its, its_is),
            (Words { words, .. }, Words { words: its, .. }) => Arc::ptr_eq(words, its),
            _ => false,
        };
        is_same && self.unfinished == other.unfinished
    }
}

/// A file that isn't saved yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnfinishedFile {
    /// The computer that has asked for it.
    pub computer: ComputerKey,
    /// What the person calls it. `None` when it isn't paired any more.
    pub name: Option<Arc<ComputerName>>,
    /// Its card there.
    pub card: Arc<str>,
    /// When it was asked, as the time of day by that computer's clock.
    pub since: Millis,
    /// The file is on this phone, and only has to be saved. Otherwise the vault hasn't given it yet.
    pub has_file: bool,
    /// "3f9c a1d2".
    pub short_key: Option<String>,
}

/// What a number of ours stands for. The ids are those of the two machines, and each machine counts its questions for a passkey by itself.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Card,
    Passkey(PasskeyId),
    Signature(SignId),
    Sending(SendId),
    Register(String),
    Save(SaveId),
    File(FileId),
    PasskeyOfAFile(PasskeyId),
}

/// The card of the open page, as far as it's read.
#[derive(Default)]
struct Reading {
    /// The question that is out.
    asked: Option<Number>,
    /// It has to be read, or once more.
    is_due: bool,
    /// Not before this moment, because the last time was in vain.
    again_at: Option<Millis>,
    pause: Millis,
    /// When nothing is there by then, the page says so.
    gives_up_at: Option<Millis>,
    /// The computer has said that it waits for the person.
    waits: bool,
    stands: Stands,
}

/// What the page says while the rules have nothing for it.
#[derive(Clone, Copy, Default, PartialEq)]
enum Stands {
    #[default]
    Reading,
    NotRead,
    Gone,
}

/// A computer as the rules know it.
struct Known {
    id: ComputerId,
    session: Option<Session>,
    /// `None` when they have to hear it once more, whatever it is.
    signs: Option<Signs>,
}

/// The rules, and what they needn't know. It has no `Debug`, so that nothing of a passkey can get into a record.
pub struct Recovery {
    /// `None` until every line is read. **Before that no card is shown,** or one could be approved twice.
    making: Option<Making>,
    opening: Opening,
    numbers: Numbers<Ordered>,
    has_asked: bool,
    /// The lines that are still looked for at the start. `None` as long as their names aren't known.
    missing: Option<BTreeSet<Place>>,
    /// Every line as it's written down. `None` for one whose seal can't be opened any more.
    lines: BTreeMap<Place, Option<String>>,
    /// Lines from before the start can be about a computer that isn't paired any more, and nobody has looked yet.
    has_compared: bool,
    computers: BTreeMap<ComputerKey, Known>,
    in_front: Option<bool>,
    page: Option<(PageNumber, OpenRecovery)>,
    shown: Option<RecoveryPage>,
    reading: Reading,
    unfinished: Arc<[UnfinishedFile]>,
    waits: Arc<[Waits<OpenRecovery>]>,
}

/// The names of all lines. A name can't be found out from the store, and a line whose seal is broken has to be known all the same.
fn names() -> Key {
    Key::lasting("files")
}

/// A key stays readable, so it has nothing but the two ids.
fn line((computer, request): &Place) -> Key {
    Key::sealed(format!("file {computer} {request}"))
}

/// The same two clocks, in the type of the approvals.
fn clocks(now: Now) -> phone_approval::Now {
    phone_approval::Now {
        steady: now.steady,
        real: now.real,
    }
}

fn signs_of(computer: &phone_feature::Computer) -> Signs {
    use phone_recovery::SigningHere::{Not, Ready};
    Signs {
        here: match (&computer.signs_at_vault, computer.session) {
            (SigningHere::Not(why), _) => Not(why.clone()),
            (SigningHere::Ready(_), None) => Not(NotHere::VaultIsAway),
            (SigningHere::Ready(signer), Some(_)) => match &signer.pairing {
                Some(phone) => Ready {
                    key: signer.key.clone(),
                    phone: phone.clone(),
                },
                None => Not(NotHere::Preparing),
            },
        },
        clock: computer.clock_ahead,
    }
}

fn passkey_end(end: AndroidEnd) -> PasskeyEnd {
    match end {
        AndroidEnd::Passkey { credential, gave } => PasskeyEnd::Passkey {
            credential,
            gave: match gave {
                // This copy wipes itself, too.
                PasskeyGave::Value(value) => Gave::Value(LockingValue::new(value.bytes().to_vec())),
                PasskeyGave::Nothing => Gave::Nothing,
                PasskeyGave::CannotLock => Gave::CannotLock,
            },
        },
        AndroidEnd::NoneThere => PasskeyEnd::NoneThere,
        AndroidEnd::NotOnThisPhone => PasskeyEnd::NotOnThisPhone,
        AndroidEnd::Cancelled => PasskeyEnd::Cancelled,
        AndroidEnd::Saved | AndroidEnd::Opened(_) | AndroidEnd::Failed => PasskeyEnd::Failed,
    }
}

fn save_end(end: &AndroidEnd) -> SaveEnd {
    match end {
        AndroidEnd::Saved => SaveEnd::Written,
        AndroidEnd::Cancelled => SaveEnd::Closed,
        _ => SaveEnd::Failed,
    }
}

fn choose_end(end: &AndroidEnd) -> ChooseEnd {
    match end {
        AndroidEnd::Opened(bytes) if may_be_a_file(bytes.bytes()) => {
            ChooseEnd::File(bytes.bytes().to_vec())
        }
        AndroidEnd::Cancelled => ChooseEnd::Closed,
        _ => ChooseEnd::NotRead,
    }
}

fn send_end(end: TapEnd) -> SendEnd {
    match end {
        TapEnd::Done(body) => SendEnd::Replied(Body(body)),
        TapEnd::Refused { code, detail, .. } => {
            SendEnd::Refused(code, detail.as_deref().and_then(Reasons::of))
        }
        TapEnd::NotSent => SendEnd::NotSent,
        TapEnd::NotStored { .. } => SendEnd::NotStored,
        TapEnd::MayHaveRun => SendEnd::NotKnown,
    }
}

/// The card in an answer, exactly as it came. `None` when it isn't this one.
fn card_in(body: &[u8], card: &str) -> Option<Json> {
    type Members = BTreeMap<String, Box<RawValue>>;
    let mut reply: Members = serde_json::from_slice(body).ok()?;
    let its = reply.remove("result")?;
    let members: Members = serde_json::from_str(its.get()).ok()?;
    let id: String = serde_json::from_str(members.get("elicitationId")?.get()).ok()?;
    (id == card).then(|| Json::from(its))
}

fn name(computer: &str, facts: &Facts) -> Option<Arc<ComputerName>> {
    let its = facts.computer_with_key(&computer.into())?;
    Some(its.name.clone())
}

impl Reading {
    fn begins(now: Now) -> Self {
        Self {
            is_due: true,
            gives_up_at: Some(now.steady.saturating_add(PATIENCE)),
            ..Self::default()
        }
    }

    /// Something has changed there, so whatever was waited for doesn't count any more.
    fn is_due_at_once(&mut self) {
        (self.is_due, self.again_at, self.pause) = (true, None, 0);
    }

    fn was_in_vain(&mut self, now: Now) {
        self.pause = (self.pause * 2).clamp(FIRST_PAUSE, LONGEST_PAUSE);
        (self.is_due, self.again_at) = (true, Some(now.steady.saturating_add(self.pause)));
        self.stands = Stands::NotRead;
    }
}

impl Recovery {
    // The rules

    /// Gives an event to the rules, and does what they want.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now, orders: &mut Orders) {
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            let Some(making) = &mut self.making else {
                return;
            };
            for action in making.handle(event, clocks(now)) {
                events.extend(self.does(action, facts, orders));
            }
        }
    }

    /// Puts one action into orders of the core. Gives its end when that is known already.
    fn does(&mut self, action: Action, facts: &Facts, orders: &mut Orders) -> Option<Its> {
        match action {
            Action::AskPasskey(ask) => orders.push(Order::Android {
                number: self.numbers.give(Ordered::Passkey(ask.id)),
                what: AskAndroid::Passkey(ask),
            }),
            // Its end still comes, and may say that a passkey was made.
            Action::EndPasskey(id) => {
                let number = self.numbers.number_of(&Ordered::Passkey(id));
                orders.extend(number.map(Order::Forget));
            }
            Action::Sign(sign) => orders.push(Order::Sign {
                number: self.numbers.give(Ordered::Signature(sign.id)),
                bytes: sign.bytes,
                sentence: Sentence::MakesRecoveryFile,
            }),
            Action::EndSign(id) => {
                let number = self.numbers.take_its(&Ordered::Signature(id));
                orders.extend(number.map(Order::Forget));
            }
            Action::Keep(id, kept) => {
                let place = (kept.computer, kept.request);
                let has_room = self.has_room_for(&place, &kept.content);
                if has_room {
                    self.lines.insert(place.clone(), Some(kept.content));
                    self.keeps(&place, orders);
                } else {
                    orders.push(Order::Note("no room for another recovery file".to_owned()));
                }
                // Nobody says whether it's written. When it isn't, the tap behind it doesn't leave, and its end says so.
                return Some(Its::Stored(id, has_room));
            }
            Action::Forget { computer, request } => {
                let place = (computer, request);
                self.lines.remove(&place);
                // In this order: a name without its line does no harm, and a line without its name would stay for ever.
                orders.push(Order::Keep {
                    key: line(&place),
                    about: None,
                    value: None,
                });
                orders.push(self.keeps_the_names());
            }
            Action::Register(computer) => {
                let its = facts.computer_with_key(&computer.as_str().into());
                let Some(its) = its else {
                    return Some(Its::Registered(computer, false));
                };
                orders.push(Order::Register {
                    number: self.numbers.give(Ordered::Register(computer)),
                    computer: its.id,
                });
            }
            Action::Send { id, call, until } => {
                return self.sends(id, call, until, facts, orders);
            }
            Action::Save { id, name, file } => orders.push(Order::Android {
                number: self.numbers.give(Ordered::Save(id)),
                what: AskAndroid::SaveFile {
                    name,
                    bytes: WipedBytes::new(file.bytes().to_vec()),
                },
            }),
        }
        None
    }

    fn sends(
        &mut self,
        id: SendId,
        call: phone_recovery::Call,
        until: Millis,
        facts: &Facts,
        orders: &mut Orders,
    ) -> Option<Its> {
        let its = facts.computer_with_key(&call.computer.as_str().into());
        let Some(computer) = its.map(|its| its.id) else {
            return Some(Its::Sent(id, SendEnd::NotSent));
        };
        let lane = if call.operation == SEAL {
            let Some(place) = self.line_with(&call) else {
                return Some(Its::Sent(id, SendEnd::NotStored));
            };
            // Also when it goes once more: if the line couldn't be written the first time, a new start would know nothing of the
            // signature, and the person would be asked for a second one.
            self.keeps(&place, orders);
            Lane::InTurn(place.1)
        } else {
            // The rules let one no out at a time for a card, and none beside a yes.
            Lane::Free
        };
        orders.push(Order::Tap(Tap {
            number: self.numbers.give(Ordered::Sending(id)),
            computer,
            change: Change::Call {
                expects: &[],
                call: Call {
                    service: call.service,
                    operation: call.operation,
                    params: call.params,
                },
                lane,
                check: None,
            },
            until: Some(until),
        }));
        None
    }

    /// Gives an event to the machine that opens files. None of what it wants goes to a computer.
    fn opens_a_file(&mut self, event: opening::Event, now: Now, orders: &mut Orders) {
        use opening::Action as Wants;
        for action in self.opening.handle(event, clocks(now)) {
            match action {
                Wants::ChooseFile(id) => orders.push(Order::Android {
                    number: self.numbers.give(Ordered::File(id)),
                    what: AskAndroid::OpenFile { most: LARGEST_FILE },
                }),
                Wants::AskPasskey(ask) => orders.push(Order::Android {
                    number: self.numbers.give(Ordered::PasskeyOfAFile(ask.id)),
                    what: AskAndroid::Passkey(ask),
                }),
                Wants::EndPasskey(id) => {
                    let number = self.numbers.number_of(&Ordered::PasskeyOfAFile(id));
                    orders.extend(number.map(Order::Forget));
                }
            }
        }
    }

    // The lines

    /// The line that has these very parameters. As a part of its content they are written the same way as here.
    fn line_with(&self, call: &phone_recovery::Call) -> Option<Place> {
        let params = serde_json::to_string(&call.params).ok()?;
        let mut lines = self.lines.iter();
        let its = lines.find(|((computer, _), content)| {
            *computer == call.computer
                && content
                    .as_ref()
                    .is_some_and(|content| content.contains(&params))
        });
        its.map(|(place, _)| place.clone())
    }

    /// Writes the names, and then this line, unless this answer does it already.
    ///
    /// It isn't said to be `about` its computer: what is about one goes when that is unpaired, and a file that waits to be saved needs no
    /// computer any more. The rules hear of the end of a pairing and leave nothing else in the line.
    fn keeps(&self, place: &Place, orders: &mut Orders) {
        let key = line(place);
        let Some(Some(content)) = self.lines.get(place) else {
            return;
        };
        let mut before = orders.iter().rev().filter_map(|order| match order {
            Order::Keep {
                key: its, value, ..
            } if *its == key => Some(value.as_deref()),
            _ => None,
        });
        if before.next() == Some(Some(content.as_bytes())) {
            return;
        }
        orders.push(self.keeps_the_names());
        orders.push(Order::Keep {
            key,
            about: None,
            value: Some(content.clone().into_bytes()),
        });
    }

    fn written_names(&self) -> Vec<u8> {
        serde_json::to_vec(&self.lines.keys().collect::<Vec<_>>()).unwrap_or_default()
    }

    fn keeps_the_names(&self) -> Order<OpenRecovery, RecoveryPage> {
        Order::Keep {
            key: names(),
            about: None,
            value: (!self.lines.is_empty()).then(|| self.written_names()),
        }
    }

    fn has_room_for(&self, place: &Place, content: &str) -> bool {
        let others = self.lines.iter().filter(|(its, _)| *its != place);
        let others = others.map(|(its, content)| {
            line(its).name.len() + content.as_ref().map_or(UNKNOWN_LINE, String::len)
        });
        // The new name can stand in the list, too, with its signs around it.
        let name = line(place).name.len();
        let list = names().name.len() + self.written_names().len() + name + 8;
        others.sum::<usize>() + name + content.len() + list <= ROOM
    }

    /// Something that was kept is found, or isn't there.
    fn finds(&mut self, key: &Key, found: Found, facts: &Facts, now: Now, orders: &mut Orders) {
        if self.making.is_some() {
            return;
        }
        if *key == names() && self.missing.is_none() {
            let places = match found {
                Found::Value(places) => serde_json::from_slice(&places).unwrap_or_else(|_| {
                    orders.push(Order::Note("the names can't be read".to_owned()));
                    BTreeSet::new()
                }),
                Found::Nothing | Found::Unreadable => BTreeSet::new(),
            };
            orders.extend(places.iter().map(|place| Order::Find(line(place))));
            self.missing = Some(places);
        } else if let Some(missing) = &mut self.missing
            && let Some(place) = missing.iter().find(|its| line(its) == *key).cloned()
        {
            missing.remove(&place);
            let content = match found {
                // Its name was written, and the app has ended before the line was. Then nothing of it has left.
                Found::Nothing => None,
                Found::Value(content) => Some(String::from_utf8(content).ok()),
                // It says all the same that a signature was given.
                Found::Unreadable => Some(None),
            };
            self.lines.extend(content.map(|content| (place, content)));
        }
        if self.missing.as_ref().is_some_and(BTreeSet::is_empty) {
            self.begins(facts, now, orders);
        }
    }

    fn begins(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let found = self
            .lines
            .iter()
            .map(|((computer, request), content)| Line {
                computer: computer.clone(),
                request: request.clone(),
                content: content.clone(),
            });
        let found: Vec<Line> = found.collect();
        self.making = Some(Making::new(&found, clocks(now), facts.lasting(now)));
        self.looks_at(facts, now, orders);
        self.goes_on(facts, now, orders);
    }

    // The facts

    /// Tells the rules what is new in the facts.
    fn looks_at(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if self.in_front != Some(facts.in_front) {
            self.in_front = Some(facts.in_front);
            self.opens_a_file(opening::Event::InFront(facts.in_front), now, orders);
        }
        if self.making.is_none() {
            return;
        }
        let is_gone = |key: &ComputerKey, id: Option<ComputerId>| {
            let its = facts.computer_with_key(key);
            its.is_none_or(|its| id.is_some_and(|id| id != its.id))
        };
        let known = self.computers.iter();
        let known = known.filter(|(key, known)| is_gone(key, Some(known.id)));
        let mut gone: BTreeSet<ComputerKey> = known.map(|(key, _)| key.clone()).collect();
        // At the start of the app the computers can be known later than the lines.
        if !facts.computers.is_empty() && !std::mem::replace(&mut self.has_compared, true) {
            let of_lines = self.lines.keys().map(|(computer, _)| computer.as_str());
            let of_lines = of_lines.map(ComputerKey::from);
            gone.extend(of_lines.filter(|key| is_gone(key, None)));
        }
        for key in gone {
            self.computers.remove(&key);
            self.tells(Its::Unpaired(key.as_str().to_owned()), facts, now, orders);
            if matches!(&self.page, Some((_, OpenRecovery::Card { computer, .. })) if *computer == key)
            {
                // The question that is out ends with the session, and that end says nothing about the card any more.
                if let Some(number) = self.reading.asked.take() {
                    self.numbers.take(number);
                }
                (self.reading.is_due, self.reading.again_at) = (false, None);
                self.reading.stands = Stands::Gone;
            }
        }
        for computer in facts.computers.iter() {
            self.looks_at_one(computer, facts, now, orders);
        }
        if let Some((_, OpenRecovery::Card { computer, card })) = &self.page {
            let waits = facts.waits(computer, card);
            if self.reading.waits != waits {
                self.reading.waits = waits;
                self.reading.is_due_at_once();
            }
        }
    }

    fn looks_at_one(
        &mut self,
        computer: &phone_feature::Computer,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let signs = signs_of(computer);
        let known = self.computers.get(&computer.key);
        let has_begun = computer.session.is_some()
            && known.is_none_or(|known| known.session != computer.session);
        let has_ended =
            known.is_some_and(|known| known.session.is_some() && known.session != computer.session);
        let is_new = known.is_none_or(|known| known.signs.as_ref() != Some(&signs));
        let its = Known {
            id: computer.id,
            session: computer.session,
            signs: Some(signs.clone()),
        };
        self.computers.insert(computer.key.clone(), its);
        let is_shown = matches!(&self.page, Some((_, OpenRecovery::Card { computer: its, .. })) if *its == computer.key);
        if is_shown && has_ended {
            // Whatever was asked in it has ended with it.
            if let Some(number) = self.reading.asked.take() {
                self.numbers.take(number);
            }
        }
        if is_shown && (has_begun || has_ended) {
            self.reading.is_due_at_once();
        }
        let key = || computer.key.as_str().to_owned();
        if is_new {
            self.tells(Its::Signs(key(), signs), facts, now, orders);
        }
        if has_begun {
            self.tells(Its::Connected(key()), facts, now, orders);
        }
    }

    // The card

    /// The page of a card was opened, or the lines are there now. What was approved here goes on without its card, and also without its
    /// computer.
    fn goes_on(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let (Some(making), Some((_, OpenRecovery::Card { computer, card }))) =
            (&self.making, &self.page)
        else {
            return;
        };
        let (computer, card) = (computer.as_str().to_owned(), card.to_string());
        let is_it = |its: &phone_recovery::Unfinished| its.computer == computer && its.card == card;
        if making.unfinished().iter().any(is_it) {
            self.tells(Its::GoOn { computer, card }, facts, now, orders);
        }
    }

    /// Asks for the card of the open page when that is due.
    fn reads(&mut self, facts: &Facts, orders: &mut Orders) {
        let Some((_, OpenRecovery::Card { computer, card })) = &self.page else {
            return;
        };
        let its = &mut self.reading;
        let may = its.is_due && its.asked.is_none() && its.again_at.is_none();
        if !may || self.making.is_none() {
            return;
        }
        let Some(session) = facts
            .computer_with_key(computer)
            .and_then(|its| its.session)
        else {
            return;
        };
        let number = self.numbers.give(Ordered::Card);
        (its.is_due, its.asked) = (false, Some(number));
        // With this one feature the service shows only a card of this kind.
        let params = json!({ "clientFeatures": [FEATURE], "elicitationId": &**card });
        orders.push(Order::Ask {
            number,
            session,
            call: Call {
                service: CINGULATE,
                operation: READ,
                params: params.to_string(),
            },
            patience: PATIENCE,
        });
    }

    fn was_read(
        &mut self,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        self.reading.asked = None;
        let Some((_, OpenRecovery::Card { computer, card })) = &self.page else {
            return;
        };
        let body = match result {
            Ok(body) => body,
            Err(Failure::Refused { code, .. })
                if matches!(&*code, "elicitation_not_found" | "not_found") =>
            {
                self.reading.stands = Stands::Gone;
                return;
            }
            Err(_) => return self.reading.was_in_vain(now),
        };
        let Some(its) = card_in(&body, card) else {
            return self.reading.was_in_vain(now);
        };
        let served = Served {
            computer: computer.as_str().to_owned(),
            // Worked out from the pairing. The card could name another computer's.
            vault: (facts.computer_with_key(computer))
                .and_then(|its| its.vault.as_deref())
                .map(str::to_owned),
            card: its,
        };
        let is_open = self.making.as_ref().is_some_and(|its| its.page().is_some());
        let event = match is_open {
            true => Its::Came(served),
            false => Its::Open(served),
        };
        self.tells(event, facts, now, orders);
        if self.making.as_ref().is_none_or(|its| its.page().is_none()) {
            // It isn't a card of this kind.
            return self.reading.was_in_vain(now);
        }
        self.reading.pause = 0;
    }

    // The page

    fn opens(
        &mut self,
        page: PageNumber,
        open: OpenRecovery,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        (self.page, self.shown) = (Some((page, open.clone())), None);
        if let OpenRecovery::Card { computer, card } = &open {
            self.reading = Reading::begins(now);
            self.reading.waits = facts.waits(computer, card);
            // The person may have set something up meanwhile, and nobody else would say it.
            self.tells(Its::HasPasskeys(true), facts, now, orders);
            self.goes_on(facts, now, orders);
        }
    }

    /// The page is gone. What waits to be saved still does.
    fn closes(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        (self.page, self.shown) = (None, None);
        let asked = std::mem::take(&mut self.reading).asked;
        if let Some(number) = asked {
            self.numbers.take(number);
            orders.push(Order::Forget(number));
        }
        self.tells(Its::Closed, facts, now, orders);
        self.opens_a_file(opening::Event::Closed, now, orders);
    }

    fn ends(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if let Some((number, _)) = self.page {
            self.closes(facts, now, orders);
            orders.push(Order::Ends(number, None));
        }
    }

    fn does_what_the_person_wants(
        &mut self,
        input: OnRecovery,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        match input {
            OnRecovery::Touch(page, touch) => {
                let is_open =
                    |its: &Self| its.making.as_ref().is_some_and(|its| its.page().is_some());
                let was_open = is_open(self);
                self.tells(Its::Tap(page, touch), facts, now, orders);
                if was_open && !is_open(self) {
                    self.ends(facts, now, orders);
                }
            }
            OnRecovery::Choose if matches!(self.page, Some((_, OpenRecovery::File))) => {
                self.opens_a_file(opening::Event::Choose, now, orders);
            }
            OnRecovery::Choose => {}
            OnRecovery::Back => self.opens_a_file(opening::Event::Back, now, orders),
        }
    }

    fn androids_page_ended(
        &mut self,
        number: Number,
        end: AndroidEnd,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        match self.numbers.take(number) {
            Some(Ordered::Passkey(id)) => {
                self.tells(Its::Passkey(id, passkey_end(end)), facts, now, orders);
            }
            Some(Ordered::Save(id)) => {
                self.tells(Its::Saved(id, save_end(&end)), facts, now, orders);
            }
            Some(Ordered::File(id)) => {
                self.opens_a_file(opening::Event::Chosen(id, choose_end(&end)), now, orders);
            }
            Some(Ordered::PasskeyOfAFile(id)) => {
                self.opens_a_file(opening::Event::Passkey(id, passkey_end(end)), now, orders);
            }
            _ => {}
        }
    }

    fn wakes(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let its = &mut self.reading;
        its.again_at.take_if(|at| *at <= now.steady);
        if its.gives_up_at.take_if(|at| *at <= now.steady).is_some()
            && its.stands == Stands::Reading
        {
            its.stands = Stands::NotRead;
        }
        self.tells(Its::Tick, facts, now, orders);
        self.opens_a_file(opening::Event::Tick, now, orders);
    }

    // What the screens show

    fn notes_what_is_unfinished(&mut self, facts: &Facts) {
        let all = self.making.as_ref().map(Making::unfinished);
        let all = all.unwrap_or_default().into_iter().map(|its| {
            let facts_of_it = its.facts.as_ref();
            UnfinishedFile {
                name: name(&its.computer, facts),
                computer: its.computer.as_str().into(),
                card: its.card.as_str().into(),
                since: facts_of_it.map_or(0, |its| its.asked_at_ms),
                has_file: its.has_file,
                short_key: facts_of_it.map(phone_recovery::Facts::short_key),
            }
        });
        let all: Vec<UnfinishedFile> = all.collect();
        if *self.unfinished == *all {
            return;
        }
        self.unfinished = all.into();
        let mut rows: Vec<Waits<OpenRecovery>> = Vec::new();
        for its in self.unfinished.iter() {
            let mut row = Waits {
                code: if its.has_file { UNSAVED } else { UNFINISHED },
                computer: its.computer.clone(),
                since: its.since,
                opens: OpenRecovery::Card {
                    computer: its.computer.clone(),
                    card: its.card.clone(),
                },
            };
            // A computer can ask twice in one millisecond, and two rows mustn't have the same name.
            let is_there = |row: &Waits<OpenRecovery>| {
                let same = |its: &Waits<OpenRecovery>| {
                    (its.code, &its.computer, its.since) == (row.code, &row.computer, row.since)
                };
                rows.iter().any(same)
            };
            while is_there(&row) {
                row.since += 1;
            }
            rows.push(row);
        }
        self.waits = rows.into();
    }

    fn page_of(&self, open: &OpenRecovery, facts: &Facts) -> RecoveryPage {
        match open {
            OpenRecovery::File => RecoveryPage::File(FilePage {
                opening: self.opening.page(),
                unfinished: self.unfinished.clone(),
            }),
            OpenRecovery::Card { computer, card } => {
                let page = self.making.as_ref().and_then(|making| {
                    let page = making.page()?;
                    let names = KnownNames::new(facts, computer);
                    let mut view = names.view(CLAUSTRUM);
                    view.changes = true;
                    Some(making_now(page, facts, making.explanation(&view)))
                });
                let is_paired = facts.computer_with_key(computer).is_some();
                let now = match (page, self.reading.stands) {
                    (Some(page), _) => CardNow::Is(Arc::new(page)),
                    (None, _) if !is_paired && !facts.computers.is_empty() => CardNow::NoLongerOpen,
                    (None, Stands::Reading) => CardNow::Reading,
                    (None, Stands::NotRead) => CardNow::NotRead,
                    (None, Stands::Gone) => CardNow::NoLongerOpen,
                };
                RecoveryPage::Card(CardPage {
                    computer: computer.clone(),
                    name: name(computer.as_str(), facts),
                    card: card.clone(),
                    now,
                })
            }
        }
    }

    /// The page behind everything else, when it's another one.
    fn shows(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let Some((number, open)) = &self.page else {
            return;
        };
        let page = self.page_of(open, facts);
        if let RecoveryPage::Card(CardPage {
            now: CardNow::Is(its),
            ..
        }) = &page
            && its.page.stage == Stage::Over(End::Left)
        {
            // It was given up after a day, and there's nothing to say about it.
            return self.ends(facts, now, orders);
        }
        if self.shown.as_ref() != Some(&page) {
            orders.push(Order::Shows(*number, page.clone()));
            self.shown = Some(page);
        }
    }
}

fn making_now(page: Shown, facts: &Facts, explanation: Option<Trouble>) -> MakingNow {
    let refusal: Option<&Refusal> = match (&page.stage, &page.line) {
        (Stage::Over(End::Refused(refusal)), _) => Some(refusal),
        (_, Some(LastLine::NoFileYet(refusal))) => refusal.as_ref(),
        _ => None,
    };
    let vault = refusal.and_then(|its| its.remedy.as_deref());
    let mut computers = facts.computers.iter();
    let remedy = vault.and_then(|vault| computers.find(|its| its.vault.as_deref() == Some(vault)));
    MakingNow {
        remedy: remedy.map(|its| its.name.clone()),
        short_key: page.facts.as_ref().map(|its| its.short_key()),
        passkey: page.facts.as_ref().map(|its| its.passkey()),
        explanation,
        page,
    }
}

impl Feature for Recovery {
    const NAME: &'static str = "recovery-file";
    const CHANGES: &'static [(&'static str, &'static str)] =
        &[(CLAUSTRUM, SEAL), (CINGULATE, DECLINE)];
    const KEEPS: usize = 0;
    // The signed requests and the locked files that nobody has saved yet, sealed, and their names.
    const LASTS: usize = ROOM;
    type Open = OpenRecovery;
    type Input = OnRecovery;
    type Page = RecoveryPage;

    // What has to be random here, the vault's own library takes from the system by itself.
    fn new(_: Random) -> Self {
        let beginning = phone_approval::Now { steady: 0, real: 0 };
        Self {
            making: None,
            opening: Opening::new(beginning),
            numbers: Numbers::default(),
            has_asked: false,
            missing: None,
            lines: BTreeMap::new(),
            has_compared: false,
            computers: BTreeMap::new(),
            in_front: None,
            page: None,
            shown: None,
            reading: Reading::default(),
            unfinished: Arc::default(),
            waits: Arc::default(),
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenRecovery, OnRecovery>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        if !std::mem::replace(&mut self.has_asked, true) {
            orders.push(Order::Find(names()));
        }
        // The facts can be newer than the last word about them. So the rules always hear of them first.
        self.looks_at(facts, now, &mut orders);
        let is_open = |its: &Self, page| its.page.as_ref().is_some_and(|its| its.0 == page);
        match event {
            Event::Opened(page, open) => self.opens(page, open, facts, now, &mut orders),
            Event::Closed(page) if is_open(self, page) => self.closes(facts, now, &mut orders),
            Event::Input(page, input) if is_open(self, page) => {
                self.does_what_the_person_wants(input, facts, now, &mut orders);
            }
            Event::Answered(number, result) => {
                if self.numbers.take(number) == Some(Ordered::Card) {
                    self.was_read(result, facts, now, &mut orders);
                }
            }
            Event::Tapped(number, end) => {
                if let Some(Ordered::Sending(id)) = self.numbers.take(number) {
                    if end == TapEnd::MayHaveRun {
                        // How the card stands says whether a no has counted.
                        self.reading.is_due = true;
                    }
                    self.tells(Its::Sent(id, send_end(end)), facts, now, &mut orders);
                }
            }
            Event::Signed(number, end) => {
                if let Some(Ordered::Signature(id)) = self.numbers.take(number) {
                    if end == SignEnd::KeyGone {
                        // The rules sign nothing now until they hear of a key again.
                        for its in self.computers.values_mut() {
                            its.signs = None;
                        }
                    }
                    self.tells(Its::Signed(id, end), facts, now, &mut orders);
                }
            }
            Event::Registered(number, end) => {
                if let Some(Ordered::Register(computer)) = self.numbers.take(number) {
                    let its = Its::Registered(computer, end.is_ok());
                    self.tells(its, facts, now, &mut orders);
                }
            }
            Event::Android(number, end) => {
                self.androids_page_ended(number, end, facts, now, &mut orders);
            }
            Event::Found(key, found) => self.finds(&key, found, facts, now, &mut orders),
            // Whoever opens the lock may be somebody else. So the words go, and a passkey that is still asked for opens nothing any more. An
            // approved request stays: it's signed for this one file, and what comes back opens only with the person's passkey.
            Event::Locked => self.opens_a_file(opening::Event::Closed, now, &mut orders),
            Event::Wakes => self.wakes(facts, now, &mut orders),
            // Nothing here is watched, checked, fetched or sealed with the phone's own key.
            Event::Facts
            | Event::Closed(_)
            | Event::Input(..)
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Checked(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..) => {}
        }
        self.reads(facts, &mut orders);
        self.notes_what_is_unfinished(facts);
        self.shows(facts, now, &mut orders);
        orders
    }

    fn waits(&self) -> Arc<[Waits<OpenRecovery>]> {
        self.waits.clone()
    }

    fn of_a_card(kind: &str, computer: &ComputerKey, card: &str) -> Option<OpenRecovery> {
        (Kind::RecoveryFile.own_page() == Some(kind)).then(|| OpenRecovery::Card {
            computer: computer.clone(),
            card: card.into(),
        })
    }

    fn wake_at(&self) -> Option<Millis> {
        let making = self.making.as_ref().and_then(Making::wake_at);
        let reading = [self.reading.again_at, self.reading.gives_up_at];
        let moments = reading.into_iter().flatten();
        moments.chain(making).chain(self.opening.wake_at()).min()
    }
}
