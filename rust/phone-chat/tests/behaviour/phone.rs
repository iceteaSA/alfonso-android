//! The phone around the chats: the loop, the store and the screen, as far as a test needs them.

use std::collections::{BTreeMap, BTreeSet};

use alfonso_chat::chat_levels::Level;
use phone_chat::{
    Address, Aim, Batch, Chats, ComputerId, Edge, Event, Facts, Kept, Life, Now, Opens, Order, Row,
    SearchAct, ToColor, Unknown, Window, Zone, apply,
};
use phone_words::{Ink, Style, Styled};

use crate::drawn::{Heights, Shelf, hides_nothing};
use crate::over::Over;
use crate::sender::Sender;
use phone_chat::fakes::BEGAN;

/// The chats that are kept, by harness and session.
pub type Disk = BTreeMap<(String, String), (Option<ComputerId>, Vec<u8>)>;

/// What the screen has of a page, made only from its batches.
#[derive(Default)]
pub struct Screen {
    pub rows: Vec<Row>,
    pub facts: Facts,
    /// Where it was told to go, each time.
    pub opened: Vec<Opens>,
    /// How many batches it has got, and what was in each.
    pub batches: Vec<Batch>,
    revision: u64,
}

pub struct Phone {
    pub chats: Chats,
    pub now: Now,
    pub screen: Screen,
    /// What lies over the chat's page.
    pub over: Over,
    /// What is kept on the disk, with the computer that it's from.
    pub kept: Disk,
    pub signs: Vec<Life>,
    pub unknown: Vec<Unknown>,
    /// Kept chats come at once. Without that they have to be handed in by [`Phone::load`].
    pub loads: bool,
    pub waiting: Vec<Order>,
    /// Words that were on the page and went, by their numbers. None may come back.
    gone: BTreeSet<u64>,
    shown: Vec<u64>,
    /// How often the page was told to go somewhere.
    opened: usize,
    /// The stretches of work that the page had then, and whether each was open.
    stretches: Vec<bool>,
    /// Words that the computer has deleted.
    pub deleted: BTreeSet<u64>,
    /// A slow screen: asked after everything that happens how many batches it takes, or `None` for all of them.
    pub is_slow: Option<Box<dyn FnMut() -> Option<usize>>>,
    /// The page isn't compared with the one made from the top, for a chat that is too long to do that each time.
    pub is_unchecked: bool,
    /// How many events were handed in.
    pub events: usize,
    /// The outbox.
    pub sender: Sender,
    /// What the store has of cards.
    pub shelf: Shelf,
    /// How high the rows on the screen are.
    pub heights: Heights,
    /// Words of the person that have been on the page. They stay on it.
    own: BTreeSet<u64>,
    is_ada_shown: bool,
    /// The code whose colors somebody is working out.
    coloring: Option<ToColor>,
}

/// The colors that every piece of code gets here: one part over its first letter.
pub fn inks(text: &str) -> Vec<Styled> {
    let first = text.chars().next().map_or(0, char::len_utf16);
    vec![Styled {
        letters: 0..first as u32,
        style: Style::Ink(Ink::Keyword),
    }]
}

pub const PAGE: &str = "ada";
pub const STUDIO: ComputerId = ComputerId(1);
pub const WORKSHOP: ComputerId = ComputerId(2);

pub fn everything() -> Level {
    Level::Everything
}

pub fn address(computer: ComputerId, key: &(String, String)) -> Address {
    Address {
        computer: Some(computer),
        harness: key.0.clone(),
        session: key.1.clone(),
    }
}

impl Phone {
    pub fn new() -> Self {
        Self {
            chats: Chats::new(Zone::Utc, sentences::Language::English),
            now: Now {
                display: 1_000,
                // The phone has slept before.
                steady: 7_000_000,
                real: BEGAN + 3_600_000,
            },
            screen: Screen::default(),
            over: Over::default(),
            kept: BTreeMap::new(),
            signs: Vec::new(),
            unknown: Vec::new(),
            loads: true,
            waiting: Vec::new(),
            events: 0,
            gone: BTreeSet::new(),
            shown: Vec::new(),
            opened: 0,
            stretches: Vec::new(),
            deleted: BTreeSet::new(),
            is_slow: None,
            is_unchecked: false,
            sender: Sender::new(BTreeMap::new(), 1_000, BEGAN + 3_600_000),
            shelf: Shelf::default(),
            heights: Heights::default(),
            own: BTreeSet::new(),
            is_ada_shown: false,
            coloring: None,
        }
    }

    pub fn wait(&mut self, ms: i64) {
        self.now.display += ms;
        self.now.steady += ms;
        self.now.real += ms;
    }

    /// Hands in an event, does what the store has to do, and gives what is for the network.
    pub fn give(&mut self, event: Event) -> Vec<Order> {
        self.events += 1;
        let display = self.now.display;
        loud(|| match &event {
            Event::Notice { number, body } => format!(
                "{display} <- notice {number:?} {}",
                String::from_utf8_lossy(body)
            ),
            Event::Answer {
                number,
                result: Ok(body),
            } => format!(
                "{display} <- answer {number:?} {}",
                String::from_utf8_lossy(body)
            ),
            event => format!("{display} <- {event:?}"),
        });
        if matches!(event, Event::Open { .. } | Event::Lost(_) | Event::Left) {
            // The screen begins a page anew.
            self.screen = Screen::default();
        }
        if matches!(event, Event::Open { .. } | Event::Left) {
            self.over = Over::default();
        }
        if matches!(event, Event::Search(SearchAct::Closed)) {
            self.over.search = None;
        }
        if matches!(
            event,
            Event::Open { .. }
                | Event::Lost(_)
                | Event::Left
                | Event::Shows { .. }
                | Event::Folds { .. }
                // The page shows another part of the chat.
                | Event::LookFor { .. }
                | Event::ToEnd(_)
        ) {
            (self.gone, self.shown) = (BTreeSet::new(), Vec::new());
            self.own.clear();
            self.heights = Heights::default();
        }
        if let Event::Sees { window, .. } = &event {
            self.heights.sees(window, &self.screen.rows);
        }
        match &event {
            Event::Open { page, .. } => self.is_ada_shown = &**page == PAGE,
            Event::Left => self.is_ada_shown = false,
            _ => {}
        }
        let out = self.chats.handle(event, self.now);
        self.signs.extend(out.signs);
        self.unknown
            .extend(out.unknown.into_iter().map(|(_, unknown)| unknown));
        let mut orders = Vec::new();
        for (at, is_offered) in out.gives_back {
            let chat = crate::sender::address(at.computer.unwrap(), &(at.harness, at.session));
            let says = chat_outbox::Event::ChatTakesBack { chat, is_offered };
            orders.extend(self.tell(says));
        }
        for shown in out.shown {
            orders.extend(self.tell(chat_outbox::Event::ChatShows(crate::sender::shows(shown))));
        }
        for order in out.orders {
            match order {
                Order::Load { .. } if self.loads => orders.extend(self.load(order)),
                Order::Load { .. } => self.waiting.push(order),
                Order::Keep(kept) => self.keep(kept),
                Order::Cards(job) => {
                    if let Some(read) = self.shelf.does(job) {
                        orders.extend(self.give(Event::CardsRead(Box::new(read))));
                    }
                }
                order => orders.push(order),
            }
        }
        orders
    }

    /// Tells the outbox something, and the page what it has then.
    pub fn tell(&mut self, event: chat_outbox::Event) -> Vec<Order> {
        if is_loud() {
            eprintln!("{} outbox <- {event:?}", self.now.display);
        }
        let changed = self.sender.tell(event, self.now);
        let pairs = self
            .sender
            .outbox
            .retry_pairs()
            .map(|(chat, id, new)| {
                (
                    Address {
                        computer: Some(crate::sender::number(&chat.computer)),
                        harness: chat.harness.clone(),
                        session: chat.session.clone(),
                    },
                    id.clone(),
                    new.clone(),
                )
            })
            .collect();
        if !changed {
            return self.give(Event::RetryPairs(pairs));
        }
        let mut orders = self.give(Event::Settled(self.sender.settled()));
        let messages = self.sender.messages(PAGE);
        orders.extend(self.give(Event::Own {
            page: PAGE.into(),
            messages,
        }));
        orders.extend(self.give(Event::RetryPairs(pairs)));
        orders
    }

    fn keep(&mut self, kept: Kept) {
        let key = (kept.at.harness, kept.at.session);
        match kept.bytes {
            Some(bytes) => self.kept.insert(key, (kept.at.computer, bytes)),
            None => self.kept.remove(&key),
        };
    }

    /// Reads what is kept of a chat.
    pub fn load(&mut self, order: Order) -> Vec<Order> {
        let Order::Load { number, recipe } = order else {
            panic!("not a chat to load");
        };
        let key = (recipe.at.harness.clone(), recipe.at.session.clone());
        let kept = self.kept.get(&key);
        let ready = kept.and_then(|(_, bytes)| recipe.read(bytes));
        self.give(Event::Loaded {
            number,
            ready: ready.map(Box::new),
        })
    }

    pub fn open(&mut self, at: Address, aim: Aim) -> Vec<Order> {
        self.give(Event::Open {
            page: PAGE.into(),
            at: Some(at),
            level: everything(),
            aim,
        })
    }

    /// The screen fetches one batch. Checks what holds for every batch.
    pub fn fetch_one(&mut self) -> Option<Batch> {
        let batch = self.chats.batch()?;
        let rows =
            |change: &&phone_chat::Change| !matches!(change, phone_chat::Change::Remove { .. });
        assert!(
            batch.changes.iter().filter(rows).count() <= 200,
            "too many rows in a batch"
        );
        let letters: usize = batch.changes.iter().map(weight).sum();
        let is_alone = batch.changes.iter().filter(rows).count() == 1;
        assert!(
            letters <= 256 * 1024 || is_alone,
            "{letters} bytes in a batch"
        );
        assert!(batch.revision > self.screen.revision);
        self.screen.revision = batch.revision;
        if batch.is_new {
            self.screen.rows.clear();
        }
        apply(&mut self.screen.rows, &batch.changes)
            .expect("a batch leads on from what the screen has");
        self.screen.facts = batch.facts.clone();
        self.heights.stay(&self.screen.rows, batch.has_more);
        hides_nothing(&self.screen.rows);
        self.screen.opened.extend(batch.opens.clone());
        self.screen.batches.push(batch.clone());
        Some(batch)
    }

    /// The screen fetches what it has time for.
    pub fn look(&mut self) {
        match self.is_slow.as_mut().and_then(|is_slow| is_slow()) {
            Some(batches) => {
                for _ in 0..batches {
                    self.fetch_one();
                }
            }
            None => self.fetch(),
        }
    }

    /// No word that went comes back. Only the newest are looked at, because older messages are let go and read again.
    fn check_flicker(&mut self) {
        if self.screen.opened.len() != std::mem::replace(&mut self.opened, self.screen.opened.len())
        {
            // The page has gone somewhere, and shows what stands there.
            (self.gone, self.shown) = (BTreeSet::new(), Vec::new());
        }
        let words = self.screen.rows.iter().map(written);
        let words: Vec<String> = words.collect();
        let words = words
            .iter()
            .flat_map(|text| text.split(|sign: char| !sign.is_ascii_alphanumeric()));
        let words: Vec<u64> = words
            .filter_map(|word| word.strip_prefix('w')?.parse().ok())
            .collect();
        let now: BTreeSet<u64> = words.iter().copied().collect();
        let stretches = self.screen.rows.iter().filter_map(|row| match &row.says {
            phone_chat::Says::Stretch(stretch) => Some(stretch.open),
            _ => None,
        });
        let stretches: Vec<bool> = stretches.collect();
        let open = |stretches: &[bool]| stretches.iter().filter(|open| **open).count();
        let before = std::mem::replace(&mut self.stretches, stretches);
        if before.len() > self.stretches.len() || open(&self.stretches) > open(&before) {
            // A reply that was lost has gone, and its work with it. The stretch before it is the newest one again, and that
            // one stands open on some levels. It also closes while the computer is away, because nothing is being done then, and
            // opens again after that.
            self.gone.retain(|word| !now.contains(word));
        }
        // After a long time without a watch the newest stretch begins further down. What stood above it hasn't flickered: it's
        // among the older messages now, and comes when the reader gets near.
        let stays = self.shown.iter().position(|word| now.contains(word));
        let begins = stays.filter(|_| self.screen.facts.above != Edge::Whole);
        let (above, shown) = self.shown.split_at(begins.unwrap_or(0));
        // The same holds for the lower edge of a stretch from further back.
        let ends = shown.iter().rposition(|word| now.contains(word));
        let ends = ends.filter(|_| self.screen.facts.below == Edge::More);
        let shown = &shown[..ends.map_or(shown.len(), |last| last + 1)];
        // And another part of the chat can have nothing in common with what stood there.
        let edges = [self.screen.facts.above, self.screen.facts.below];
        let is_elsewhere = stays.is_none() && edges.contains(&Edge::More);
        let shown = if is_elsewhere { &[] } else { shown };
        self.own.retain(|word| !above.contains(word));
        let newest = shown.iter().rev().take(15).copied();
        self.gone.extend(newest.filter(|word| !now.contains(word)));
        if let Some(word) = self
            .gone
            .intersection(&now)
            .find(|word| !self.deleted.contains(word))
        {
            panic!("w{word} was there, went and came back: {:#?}", self.text());
        }
        // Once the screen has everything, each message of the person's that the outbox has is on the page, and so is each
        // that has been there before.
        // They stand at the chat's end, so a page that shows another part of the chat doesn't have them.
        let is_at_end = self.screen.facts.below != Edge::More;
        if !is_at_end {
            self.own.clear();
        }
        if self.is_ada_shown
            && is_at_end
            && self.screen.revision > 0
            && self.chats.has_news().is_none()
        {
            self.own.extend(self.sender.words(PAGE));
            let mut missing = self.own.difference(&now);
            if let Some(word) = missing.find(|word| !self.deleted.contains(word)) {
                panic!("w{word} of the person has gone: {:#?}", self.text());
            }
        }
        self.shown = words;
    }

    /// Works out the colors of one more piece of code. Its answer comes the next time, when the text can be another one already.
    fn color(&mut self) {
        if let Some(code) = self.coloring.take() {
            self.chats.colored(code.number, inks(&code.text));
        }
        // Every other row counts as near, so that some have no colors.
        let rows = self.screen.rows.iter().enumerate();
        let near = rows.filter(|(nth, _)| nth % 2 == self.events % 2);
        let near: Vec<_> = near.map(|(_, row)| row.key.clone()).collect();
        self.chats.near(&near, &[]);
        self.coloring = self.chats.take_code();
        assert!(self.chats.take_code().is_none(), "one at a time");
    }

    /// The screen fetches everything. Then its page has to be the one that is made from the same chat from the top.
    pub fn fetch(&mut self) {
        self.fetch_and_compare(false);
    }

    /// After the computer and screen have come to rest, even the dates must agree with the whole list.
    pub fn fetch_after_rest(&mut self) {
        self.fetch_and_compare(true);
    }

    fn fetch_and_compare(&mut self, at_rest: bool) {
        if !self.is_unchecked {
            self.color();
        }
        self.over.fetch(&mut self.chats, self.now);
        while let Some(batch) = self.fetch_one() {
            assert_eq!(
                batch.has_more,
                self.chats.has_news().is_some() && batch.has_more
            );
        }
        // Before its first batch a page can wait for a slow storage.
        let waits = self.shelf.is_slow && self.screen.batches.is_empty();
        if at_rest {
            assert!(!waits && !self.is_unchecked && self.chats.has_news().is_none());
        }
        if self.is_unchecked || waits {
            return;
        }
        let screen = settled(&self.screen.rows);
        let mut steps = settled(&self.chats.rows());
        same(&screen, &steps, "the screen and the list");
        let whole = self.chats.rows_from_the_top();
        if at_rest {
            assert!(
                whole.as_ref().is_some_and(|(_, current)| *current),
                "the page hasn't drawn the latest dates after coming to rest"
            );
        }
        if let Some((whole, current)) = whole {
            let mut whole = settled(&whole);
            if !current {
                for row in steps.iter_mut().chain(&mut whole) {
                    row.at = None;
                }
            }
            same(
                &steps,
                &whole,
                "the small steps and the page made from the top",
            );
        }
        let mut keys = BTreeSet::new();
        for row in &screen {
            assert!(keys.insert(row.key.clone()), "two rows {}", row.key);
        }
        if is_loud() {
            let text = self.text();
            let from = text.len().saturating_sub(8);
            eprintln!("{} page {:?}", self.now.display, &text[from..]);
        }
        self.check_flicker();
    }

    pub fn sees(&mut self, first: usize, last: usize, is_at_end: bool) -> Vec<Order> {
        let key = |at: usize| self.screen.rows[at].key.clone();
        let window = Window {
            first: key(first),
            offset: 7,
            last: key(last),
            is_at_end,
            by_hand: true,
        };
        self.give(Event::Sees {
            page: PAGE.into(),
            window,
        })
    }

    /// Everything that is written on the screen, one line for each row.
    pub fn text(&self) -> Vec<String> {
        self.screen.rows.iter().map(line).collect()
    }
}

/// Tells what happens, when somebody wants to find out why one world went wrong.
pub fn loud(what: impl FnOnce() -> String) {
    if is_loud() {
        let most = std::env::var("LOUD").ok().and_then(|n| n.parse().ok());
        let what: String = what().chars().take(most.unwrap_or(300)).collect();
        eprintln!("{what}");
    }
}

/// Whether everything that happens is to be told.
pub fn is_loud() -> bool {
    std::env::var_os("LOUD").is_some()
}

pub fn weight(change: &phone_chat::Change) -> usize {
    use phone_chat::Change;
    match change {
        Change::Put { row, .. } | Change::Replace { row } | Change::Beside { row } => {
            text(row).len()
        }
        Change::Remove { key } => key.len(),
        Change::Words { changes, .. } => changes.iter().map(|its| its.letters()).sum(),
        Change::Typed { text, .. } => text.len(),
    }
}

/// Rows without what is only news for the screen that has just got them, and with the numbers that their blocks would have if all of
/// them had come at once.
pub fn settled(rows: &[Row]) -> Vec<Row> {
    use phone_chat::Says;
    let settle = |row: &Row| {
        let mut row = row.clone();
        let (words, flow) = match &mut row.says {
            Says::Words(phone_chat::Words { words, flow, .. })
            | Says::Aside { words, flow }
            | Says::Thinking { words, flow, .. } => (words, flow),
            _ => return row,
        };
        flow.fresh = None;
        for (nth, its) in words.blocks.iter_mut().enumerate() {
            its.number = nth as u32;
        }
        row
    };
    rows.iter().map(settle).collect()
}

fn same(a: &[Row], b: &[Row], what: &str) {
    if a != b {
        let different = a
            .iter()
            .zip(b)
            .position(|(a, b)| a != b)
            .unwrap_or(a.len().min(b.len()));
        panic!(
            "{what} differ at row {different} of {} and {}:\n{:#?}\n{:#?}",
            a.len(),
            b.len(),
            a.get(different),
            b.get(different)
        );
    }
}

/// The long text of a row, as a person would copy it.
pub fn text(row: &Row) -> String {
    match (row.words(), row.typed()) {
        (Some(words), _) => words_of(words),
        (None, typed) => typed.unwrap_or_default().to_owned(),
    }
}

pub fn words_of(words: &phone_words::Written) -> String {
    phone_words::plain(words.blocks.iter().map(|its| &its.block))
}

/// The words of a row that somebody has written, also those in a letter of another Fonso.
pub fn written(row: &Row) -> String {
    match &row.says {
        phone_chat::Says::Arrivals { rows, .. } => rows
            .iter()
            .map(|letter| format!("{} ", words_of(&letter.words)))
            .collect(),
        phone_chat::Says::BetweenFonsos(letter) => words_of(&letter.words),
        phone_chat::Says::Notice(notice) => words_of(&notice.letter.words),
        phone_chat::Says::Note(_) => String::new(),
        _ => text(row),
    }
}

/// A row in one line, as a person would tell it.
pub fn line(row: &Row) -> String {
    use phone_chat::{CallState, Says};
    let grows = |flow: &phone_chat::Flow| if flow.grows { " …" } else { "" };
    // A text that grows has the blank behind its last word, and nobody sees that one.
    let text = |row: &Row| text(row).trim_end().to_owned();
    match &row.says {
        Says::Person(person) => match person.stands {
            phone_chat::Stands::Sent => format!("person: {}", person.text),
            _ if person.is_taken_back => format!("person: {} (being taken back)", person.text),
            stands => match person.stays {
                Some(stays) => format!("person: {} ({stands:?}, {stays:?})", person.text),
                None => format!("person: {} ({stands:?})", person.text),
            },
        },
        Says::Own(own) if own.taking_back.is_some() => {
            format!("own: {} (being taken back)", own.text)
        }
        Says::Own(own) => {
            use phone_causes::outbox::MessageLook;
            let stands = match own.standing.stands {
                MessageLook::OnItsWay => " …",
                MessageLook::Waiting => " (waits)",
                MessageLook::Taken => " (taken)",
                MessageLook::Stopped => " (not sent)",
            };
            format!("own: {}{}", own.text, stands)
        }
        Says::Words(words) if words.bubble => {
            format!("said: {}{}", text(row), grows(&words.flow))
        }
        Says::Words(words) => format!("words: {}{}", text(row), grows(&words.flow)),
        Says::Aside { flow, .. } => format!("aside: {}{}", text(row), grows(flow)),
        Says::Stretch(stretch) => {
            let open = if stretch.open { " (open)" } else { "" };
            format!("did: {}{open}", stretch.done.join(", "))
        }
        Says::Call(call) => {
            let state = match &call.state {
                CallState::Over => String::new(),
                CallState::Runs => " runs".into(),
                CallState::RunsBehind => " runs behind".into(),
                CallState::Changed { added, removed } => format!(" +{added} -{removed}"),
                CallState::Ended(remark) => format!(" {}", remark.text),
            };
            format!("call: {} {}{state}", call.title, call.detail).replace("  ", " ")
        }
        Says::Thinking { flow, .. } => format!("thinks: {}{}", text(row), grows(flow)),
        Says::Note(note) => format!("note: {}", note.text),
        Says::Arrivals { rows, .. } => format!("arrived: {}", rows.len()),
        Says::Notice(notice) => format!("arrived: {}", words_of(&notice.letter.words)),
        Says::VoiceCall(call) => format!("voice call: {}, {}", call.title, call.under),
        Says::BetweenFonsos(letter) => format!("letter: {}", words_of(&letter.words)),
        Says::Question(question) => format!("asks: {} ({})", question.question, question.stands),
        Says::Answer(answer) => {
            let words = answer.words.as_ref().map(words_of);
            format!("added: {}", words.unwrap_or_default())
        }
        Says::Changes(changes) => format!("changes: {}", changes.change),
        Says::Pictures(pictures) => format!("pictures: {}", pictures.len()),
        Says::Now { doing } => format!("now {}", doing.clone().unwrap_or_default()),
    }
}
