//! The object that holds everything: the last list of each computer, its prices, the open page and sheet, and what becomes
//! of each change.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, Millis};
use phone_wire::services::{CLAUSTRUM, FUSIFORM};
use serde_json::json;

use crate::{
    change::ChangeKind,
    held::{Held, read_list},
    join::{Entry, arrange, names},
    json::Unexpected,
    limits,
    prices::{Book, NO_PLANS, WITHDRAWN, read_prices},
    rows::{ComputerName, Home, Place},
    sheets::OpenSheet,
    taps::{KeptAlone, Tap, TapKey},
    words::is_member,
    work::{Counter, Work},
};

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
    /// The id of its vault, `fed-computer:` and 32 digits, with which the vaults speak about each other. It follows from the
    /// computer's public key. `None` if the caller doesn't know it, and then the vault's own word counts.
    pub vault: Option<Arc<str>>,
    /// What it offers. `None` while that isn't known: then it's asked for its list, and nothing can be changed.
    pub offers: Option<Offers>,
}

/// The operations of a computer that this crate uses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// It has a list of sign-ins and keys.
    pub list: bool,
    /// It has a list of plans and prices.
    pub prices: bool,
    /// The changes that it lets a phone make.
    pub changes: Vec<ChangeKind>,
}

impl Offers {
    /// All that this crate needs out of the names of a computer's operations.
    pub fn of<'a>(operations: impl IntoIterator<Item = &'a str>) -> Self {
        let mut offers = Self::default();
        for name in operations {
            offers.list |= name == Asked::List.operation();
            offers.prices |= name == Asked::Prices.operation();
            let kinds = ChangeKind::ALL.into_iter();
            let its = kinds.filter(|kind| kind.operation() == name);
            offers.changes.extend(its);
        }
        offers
    }
}

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Which change an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// What is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Asked {
    /// The sign-ins and keys.
    List,
    /// The plans of a provider.
    Prices,
}

impl Asked {
    /// The service on the computer.
    pub fn service(self) -> &'static str {
        match self {
            Self::List => CLAUSTRUM,
            Self::Prices => FUSIFORM,
        }
    }

    /// Its operation.
    pub fn operation(self) -> &'static str {
        match self {
            Self::List => "connectors.list",
            Self::Prices => "plan.prices",
        }
    }
}

/// A question to a computer. Each has to come back in [`SignIns::heard`], once.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "the computer has to be asked"]
pub struct Ask {
    /// For [`SignIns::heard`].
    pub id: AskId,
    /// The computer to ask.
    pub computer: ComputerKey,
    /// What is asked.
    pub what: Asked,
    /// The parameters, as JSON.
    pub params: String,
}

/// A change to be sent, once, to this computer and no other. Each has to come back in [`SignIns::ended`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "nothing is changed before this is sent"]
pub struct Call {
    /// For [`SignIns::ended`].
    pub id: CallId,
    /// The computer that has to do it.
    pub computer: ComputerKey,
    /// Which change. It knows its operation, and how long the answer may take.
    pub kind: ChangeKind,
    /// The parameters, as JSON.
    pub params: String,
}

/// What has to be done now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[must_use = "the computers have to hear of it"]
pub struct Orders {
    /// Questions, in any order.
    pub asks: Vec<Ask>,
    /// Changes.
    pub calls: Vec<Call>,
}

/// How a reading has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer. It may be a refusal of the service.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str),
    /// There was no answer.
    NoAnswer,
}

/// What follows from an answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// What has to be done now.
    pub orders: Orders,
    /// Why the answer couldn't be read, for the record. It quotes nothing.
    pub unexpected: Option<Unexpected>,
}

/// Why the last reading of a computer has brought no list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    NoAnswer,
    CantRead,
    AccessOff,
}

/// A row of a computer's last list.
#[derive(Debug)]
pub(crate) struct ListedRow {
    pub held: Arc<Held>,
    /// It's another one as soon as anything on the row is.
    pub revision: u64,
    pub nth: u16,
    /// The list has its id more than once, and a change couldn't say which one it means.
    pub is_doubled: bool,
}

/// One paired computer and what is known of it.
#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    pub name: Arc<ComputerName>,
    /// `None` until there is a list.
    rows: Option<Vec<ListedRow>>,
    /// How many rows of it can't be read.
    pub unreadable: u32,
    /// How the vault calls itself.
    own_vault: Option<Arc<str>>,
    pub checked_at: Option<ReadAt>,
    pub trouble: Option<Trouble>,
    /// The newest reading of the list that has ended.
    heard: u64,
    /// The readings of the list that are under way.
    open: Vec<AskId>,
    pub book: Book,
    /// It asks on this phone who is there, and waits for that.
    pub asks_person: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ReadAt {
    pub steady: Millis,
    pub real: Millis,
}

/// A reading of prices that is under way.
#[derive(Debug)]
pub(crate) struct PriceAsk {
    id: AskId,
    computer: ComputerKey,
    provider: Arc<str>,
}

/// The sign-ins and keys of all computers of a person, and the changes to them.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct SignIns {
    pub(crate) account_members: phone_merge::AccountMembers,
    pub(crate) lanes: Vec<Lane>,
    pub(crate) entries: Vec<Entry>,
    pub(crate) taps: HashMap<TapKey, Tap>,
    /// The keys that the person has kept on one computer.
    pub(crate) kept: Vec<KeptAlone>,
    pub(crate) sheet: Option<OpenSheet>,
    price_asks: Vec<PriceAsk>,
    /// The person is looking at one of these pages.
    pub(crate) is_open: bool,
    /// The page of one sign-in that is open.
    pub(crate) visited: Option<Place>,
    /// The last number that was given to a reading, a call, a sheet or a row.
    pub(crate) number: u64,
    pub(crate) work: Counter,
}

impl SignIns {
    /// Names for move destinations that no current pairing can name.
    pub fn set_account_members(&mut self, members: phone_merge::AccountMembers) {
        self.account_members = members;
    }

    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// The paired computers, in the order of pairing. One that is gone takes everything with it: its rows, its sheet, and
    /// what became of its changes.
    ///
    /// To be called at the start and whenever a computer, its name or what it offers changes.
    pub fn set_computers(&mut self, computers: Vec<Computer>) -> Orders {
        let mut orders = Orders::default();
        if self.lanes.iter().map(|lane| &lane.computer).eq(&computers) {
            return orders;
        }
        let names = names(computers.iter().map(|one| (&one.key, &one.name)));
        let mut old = std::mem::take(&mut self.lanes);
        let mut unread = Vec::new();
        for (computer, name) in computers.into_iter().zip(names) {
            let known = old
                .iter()
                .position(|lane| lane.computer.key == computer.key);
            let lane = match known {
                Some(at) => {
                    let mut lane = old.remove(at);
                    // While it didn't offer its list, nobody could read it, whatever was wanted meanwhile. So the one that is here can be
                    // old, and a change can still wait for a newer one.
                    let could_not_be_read = !lane.has_a_list();
                    let is_old = could_not_be_read || !lane.is_fresh();
                    if lane.computer.offers != computer.offers && is_old {
                        unread.push(computer.key.clone());
                    }
                    lane.computer = computer;
                    lane.name = name;
                    lane
                }
                None => {
                    unread.push(computer.key.clone());
                    Lane::new(computer, name)
                }
            };
            self.lanes.push(lane);
        }
        let paired: HashSet<&ComputerKey> =
            self.lanes.iter().map(|lane| &lane.computer.key).collect();
        self.taps.retain(|key, _| paired.contains(key.computer()));
        self.kept.retain(|one| paired.contains(&one.place.computer));
        self.price_asks.retain(|ask| paired.contains(&ask.computer));
        self.arrange();
        self.look_at_sheet();
        for computer in unread {
            self.read_if_open(&computer, &mut orders);
        }
        orders.asks.extend(self.missing_prices());
        orders
    }

    /// The page with all sign-ins and keys opens.
    pub fn open(&mut self) -> Orders {
        self.is_open = true;
        self.read_all()
    }

    /// The app comes to the front again. If a page is open, it's read anew.
    pub fn comes_back(&mut self) -> Orders {
        if !self.is_open {
            return Orders::default();
        }
        let mut orders = self.read_all();
        orders.asks.extend(self.ask_visited_prices());
        orders
    }

    /// This computer can be reached again. If a page is open and it hasn't answered so far, it's asked. The same for the plans on the
    /// open page of a sign-in there: without them no other one can be chosen, and the page couldn't say why.
    pub fn connected(&mut self, computer: &ComputerKey) -> Orders {
        let mut orders = Orders::default();
        if self.lane(computer).is_some_and(|lane| !lane.is_fresh()) {
            self.read_if_open(computer, &mut orders);
        }
        if (self.visited.as_ref()).is_some_and(|place| place.computer == *computer) {
            orders.asks.extend(self.missing_prices());
        }
        orders
    }

    /// The caller has given this reading up, because nobody looks any more. **That says nothing about the computer,** unlike
    /// [`Came::NoAnswer`]: without this, a page that is closed and opened again would call a computer silent that was never waited for.
    ///
    /// Returns `false` for the plans that are read once more before a chosen one is saved. The choice goes on when the page is closed,
    /// so this reading has to come back in [`heard`](Self::heard) like any other.
    pub fn forgets(&mut self, id: AskId) -> bool {
        if self.taps.values().any(|tap| tap.waits_for(id)) {
            return false;
        }
        for lane in &mut self.lanes {
            lane.open.retain(|open| *open != id);
        }
        self.price_asks.retain(|ask| ask.id != id);
        true
    }

    /// The page is closed, and those behind it. What only its reader had to know goes with it. A change that is under way
    /// goes on, and is still there when the page opens again.
    pub fn close(&mut self) {
        self.is_open = false;
        self.visited = None;
        self.sheet = None;
        self.taps.retain(|_, tap| tap.is_busy());
    }

    /// The page of one sign-in or key on one computer opens. Its prices are read, because they say whether another plan
    /// can be chosen, and what its provider is called.
    ///
    /// It can be the first page that opens, and then the lists are read, too.
    pub fn visit(&mut self, place: &Place) -> Orders {
        self.leave();
        let mut orders = if self.is_open {
            Orders::default()
        } else {
            self.open()
        };
        self.visited = Some(place.clone());
        orders.asks.extend(self.ask_visited_prices());
        orders
    }

    /// Finds an id in the paired vaults' settled lists, preferring the computer that named it.
    pub fn place_for_id(&self, preferred: &ComputerKey, id: &str) -> Option<Place> {
        let place = |lane: &Lane| {
            if !lane.has_a_list() || !lane.is_fresh() || lane.is_reading() {
                return None;
            }
            let row = lane.rows().iter().find(|row| row.held.id.as_ref() == id)?;
            Some(Place::new(lane.computer.key.clone(), row.held.id.clone()))
        };
        self.lane(preferred)
            .and_then(place)
            .or_else(|| self.lanes.iter().find_map(place))
    }

    /// That page is closed. The person has read why something wasn't done there.
    pub fn leave(&mut self) {
        self.sheet = None;
        if let Some(place) = self.visited.take() {
            self.taps
                .retain(|_, tap| tap.is_busy() || tap.place != place);
        }
    }

    /// The computer asks on this phone who is there, for something that this phone wants, or has stopped asking.
    pub fn asks_person(&mut self, computer: &ComputerKey, is_asking: bool) {
        if let Some(lane) = self.lane_mut(computer) {
            lane.asks_person = is_asking;
        }
    }

    /// How a reading has ended when the caller uses one clock for both elapsed time and dates.
    pub fn heard(&mut self, id: AskId, came: Came<'_>, now: Millis) -> Heard {
        self.heard_at(id, came, now, now)
    }

    /// How a reading has ended. Freshness uses the steady clock; calendar dates use Unix milliseconds.
    pub fn heard_at(&mut self, id: AskId, came: Came<'_>, steady: Millis, real: Millis) -> Heard {
        if let Some(index) = self.lanes.iter().position(|lane| lane.open.contains(&id)) {
            return self.heard_list(index, id, came, ReadAt { steady, real });
        }
        let Some(at) = self.price_asks.iter().position(|ask| ask.id == id) else {
            return Heard::default();
        };
        let ask = self.price_asks.remove(at);
        self.heard_prices(&ask, came)
    }

    fn heard_list(&mut self, index: usize, id: AskId, came: Came<'_>, now: ReadAt) -> Heard {
        let mut heard = Heard::default();
        let lane = &mut self.lanes[index];
        lane.open.retain(|open| *open != id);
        if id.0 < lane.heard {
            // Something newer is known already.
            return heard;
        }
        lane.heard = id.0;
        let is_other = match came {
            Came::NoAnswer => {
                lane.trouble = Some(Trouble::NoAnswer);
                false
            }
            Came::Refused(code) => lane.is_refused(code),
            Came::Answer(body) => match read_list(body) {
                Err(unexpected) => {
                    heard.unexpected = Some(unexpected);
                    lane.trouble = Some(Trouble::CantRead);
                    false
                }
                Ok(Err(code)) => lane.is_refused(&code),
                Ok(Ok(sent)) => {
                    lane.checked_at = Some(now);
                    lane.trouble = None;
                    lane.unreadable = sent.unreadable;
                    let is_renamed = lane.own_vault != sent.vault;
                    lane.own_vault = sent.vault;
                    let is_other = lane.take(sent.rows, &mut self.number);
                    self.settle(index, id);
                    is_renamed || is_other
                }
            },
        };
        if is_other {
            self.arrange();
        }
        self.look_at_sheet();
        heard.orders.asks.extend(self.missing_prices());
        heard
    }

    fn heard_prices(&mut self, ask: &PriceAsk, came: Came<'_>) -> Heard {
        let mut heard = Heard::default();
        let last = self.number;
        let Some(lane) = self.lane_mut(&ask.computer) else {
            return heard;
        };
        let read = match came {
            Came::NoAnswer => None,
            Came::Refused(code) => Some(Err(code.to_owned())),
            Came::Answer(body) => match read_prices(body, &ask.provider) {
                Ok(read) => Some(read),
                Err(unexpected) => {
                    heard.unexpected = Some(unexpected);
                    None
                }
            },
        };
        match read {
            Some(Ok(prices)) => lane.book.accept(prices, &ask.provider, ask.id.0),
            Some(Err(code)) if code == WITHDRAWN => lane.book.withdraw(ask.id.0, last),
            Some(Err(code)) if code == NO_PLANS => lane.book.has_none(&ask.provider, ask.id.0),
            // The catalog can't answer now, and what is known of it stays right.
            Some(Err(_)) | None => {}
        }
        self.look_at_sheet();
        heard.orders.calls.extend(self.prices_were_checked(ask.id));
        heard
    }

    pub(crate) fn lane(&self, computer: &ComputerKey) -> Option<&Lane> {
        (self.lanes.iter()).find(|lane| lane.computer.key == *computer)
    }

    fn lane_mut(&mut self, computer: &ComputerKey) -> Option<&mut Lane> {
        (self.lanes.iter_mut()).find(|lane| lane.computer.key == *computer)
    }

    pub(crate) fn next_number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    /// The row that stands there now.
    pub(crate) fn find(&self, place: &Place) -> Option<(&Lane, &ListedRow)> {
        let lane = self.lane(&place.computer)?;
        let is_it = |row: &&ListedRow| row.held.id == place.id && row.nth == place.nth;
        Some((lane, lane.rows().iter().find(is_it)?))
    }

    /// The computer that keeps a sign-in, as somebody else speaks about it.
    pub(crate) fn home(&self, member: Option<&str>, id: &Arc<str>, from: &ComputerKey) -> Home {
        let is_it = |lane: &&Lane| member.is_some() && lane.vault() == member;
        let lane = self.lanes.iter().find(is_it);
        Home {
            computer: lane.map(|lane| lane.name.clone()),
            place: lane
                .filter(|lane| lane.computer.key != *from)
                .map(|lane| Place::new(lane.computer.key.clone(), id.clone())),
        }
    }

    fn arrange(&mut self) {
        self.entries = arrange(&self.lanes, &self.work);
    }

    fn read_all(&mut self) -> Orders {
        let all: Vec<ComputerKey> = (self.lanes.iter())
            .map(|lane| lane.computer.key.clone())
            .collect();
        let asks = all.iter().filter_map(|computer| self.ask_list(computer));
        Orders {
            asks: asks.collect(),
            calls: Vec::new(),
        }
    }

    /// Reads the list anew, if somebody is looking. If not, everything is read when the page opens.
    pub(crate) fn read_if_open(&mut self, computer: &ComputerKey, orders: &mut Orders) {
        if self.is_open {
            orders.asks.extend(self.ask_list(computer));
        }
    }

    fn ask_list(&mut self, computer: &ComputerKey) -> Option<Ask> {
        let id = AskId(self.number + 1);
        let lane = self.lane_mut(computer)?;
        if !lane.has_a_list() {
            return None;
        }
        if lane.open.len() == limits::OPEN_ASKS {
            lane.open.remove(0);
        }
        lane.open.push(id);
        self.number = id.0;
        Some(Ask {
            id,
            computer: computer.clone(),
            what: Asked::List,
            params: "{}".into(),
        })
    }

    /// The provider of a row whose prices this computer can say. A copy has no plan of its own.
    pub(crate) fn provider(&self, place: &Place) -> Option<Arc<str>> {
        let (lane, row) = self.find(place)?;
        let has_prices = lane.computer.offers.as_ref().is_some_and(|its| its.prices);
        let provider = row.held.provider.as_ref();
        provider
            .filter(|_| has_prices && row.held.copy.is_none() && row.held.moving.is_none())
            .cloned()
    }

    pub(crate) fn ask_prices(&mut self, computer: &ComputerKey, provider: Arc<str>) -> Ask {
        let id = AskId(self.next_number());
        let params = json!({"provider_id": &*provider}).to_string();
        self.price_asks.push(PriceAsk {
            id,
            computer: computer.clone(),
            provider,
        });
        Ask {
            id,
            computer: computer.clone(),
            what: Asked::Prices,
            params,
        }
    }

    fn ask_visited_prices(&mut self) -> Option<Ask> {
        let place = self.visited.clone()?;
        let provider = self.provider(&place)?;
        Some(self.ask_prices(&place.computer, provider))
    }

    /// The row of the open page can come after the page. Then its prices weren't asked for yet.
    fn missing_prices(&mut self) -> Option<Ask> {
        let place = self.visited.clone()?;
        let provider = self.provider(&place)?;
        let lane = self.lane(&place.computer)?;
        let is_asked = (self.price_asks.iter())
            .any(|ask| ask.computer == place.computer && ask.provider == provider);
        if is_asked || lane.book.is_known(&provider) || lane.book.withdrawn {
            return None;
        }
        Some(self.ask_prices(&place.computer, provider))
    }

    #[doc(hidden)]
    pub fn work(&self) -> Work {
        self.work.total()
    }
}

impl Lane {
    fn new(computer: Computer, name: Arc<ComputerName>) -> Self {
        Self {
            computer,
            name,
            rows: None,
            unreadable: 0,
            own_vault: None,
            checked_at: None,
            trouble: None,
            heard: 0,
            open: Vec::new(),
            book: Book::default(),
            asks_person: false,
        }
    }

    pub(crate) fn rows(&self) -> &[ListedRow] {
        self.rows.as_deref().unwrap_or_default()
    }

    /// The id of its vault. The caller knows it from the pairing, and nobody else can claim it then.
    pub(crate) fn vault(&self) -> Option<&str> {
        let paired = self.computer.vault.as_deref().filter(|id| is_member(id));
        paired.or(self.own_vault.as_deref())
    }

    /// Whether it may have a list. While nobody knows what it offers, it's asked.
    pub(crate) fn has_a_list(&self) -> bool {
        self.computer
            .offers
            .as_ref()
            .is_none_or(|offers| offers.list)
    }

    /// Whether its last reading has brought a list.
    pub(crate) fn is_fresh(&self) -> bool {
        self.rows.is_some() && self.trouble.is_none()
    }

    pub(crate) fn is_reading(&self) -> bool {
        !self.open.is_empty()
    }

    pub(crate) fn lets_change(&self, kind: ChangeKind) -> bool {
        (self.computer.offers.as_ref()).is_some_and(|offers| offers.changes.contains(&kind))
    }

    /// Whether the last list can prove that a row isn't there.
    pub(crate) fn is_proof(&self) -> bool {
        self.rows.is_some() && self.unreadable == 0
    }

    /// Returns whether the rows are others now.
    fn is_refused(&mut self, code: &str) -> bool {
        if code != "phone_access_off" {
            self.trouble = Some(Trouble::CantRead);
            return false;
        }
        // Somebody has decided at the computer that no phone may see them.
        self.trouble = Some(Trouble::AccessOff);
        self.unreadable = 0;
        self.checked_at = None;
        self.rows.take().is_some_and(|rows| !rows.is_empty())
    }

    /// Puts a new list in the place of the old one. A row that says the same as before stays the same. Returns whether
    /// anything is different.
    fn take(&mut self, sent: Vec<Held>, number: &mut u64) -> bool {
        let old = self.rows.take().unwrap_or_default();
        let known: HashMap<(&str, u16), &ListedRow> = old
            .iter()
            .map(|row| ((&*row.held.id, row.nth), row))
            .collect();
        let mut times: HashMap<Arc<str>, u16> = HashMap::new();
        let mut rows = Vec::with_capacity(sent.len());
        let mut is_other = old.len() != sent.len();
        for (at, held) in sent.into_iter().enumerate() {
            let time = times.entry(held.id.clone()).or_default();
            let nth = *time;
            *time = time.saturating_add(1);
            let same = known.get(&(&*held.id, nth)).filter(|old| *old.held == held);
            is_other |= same.is_none() || old.get(at).is_none_or(|old| old.held.id != held.id);
            rows.push(match same {
                Some(same) => ListedRow {
                    held: same.held.clone(),
                    revision: same.revision,
                    nth,
                    is_doubled: false,
                },
                None => {
                    *number += 1;
                    ListedRow {
                        held: Arc::new(held),
                        revision: *number,
                        nth,
                        is_doubled: false,
                    }
                }
            });
        }
        for row in &mut rows {
            row.is_doubled = times[&row.held.id] > 1;
        }
        self.rows = Some(rows);
        is_other
    }
}
