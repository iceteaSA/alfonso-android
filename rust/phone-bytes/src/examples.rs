//! Values of every type that crosses, each as bytes and as a text of the same value.
//!
//! The tests of `bridge/` read the bytes with Kotlin and compare the `toString` of what they get with the text. What goes up is
//! read by Kotlin, too, then written by Kotlin and read here. Nothing is recorded, so nothing can be out of date.

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::Arc;

use phone_approval::{OpenedText, ToRead};
use phone_core::{
    Batch, Change, Command, Content, DocumentNews, FonsoNews, Given, HomeRow, Keyed, LaneRow,
    ListChange, NeedsRow, Next, NoteRow, NotesNews, SearchNews, StepNews, TextLines, TextRows,
    View,
};

use crate::down::Bytes;
use crate::features::{OfFeature, Sent};
use crate::generated::{examples as made, write, write_up};
use crate::phone::Down;
use crate::pieces::To;

pub mod cards;
pub mod catalog;
pub mod removal;
pub mod worded;

/// Random numbers that are the same in every run (SplitMix64), and what can be made of them.
pub struct Random {
    state: u64,
    /// How often each type with variants was asked for.
    asked: BTreeMap<&'static str, usize>,
}

/// The words that [`Random::text`] makes, but for the empty one and those with signs that a record writes in another way.
pub fn plain_words() -> impl Iterator<Item = &'static str> {
    let is_plain = |text: &&str| !text.is_empty() && text.escape_debug().eq(text.chars());
    TEXTS.into_iter().filter(is_plain)
}

/// What a text can hold that is easy to get wrong between two languages. All of it is invented.
const TEXTS: [&str; 14] = [
    "",
    "Quill",
    " a space at both ends ",
    "Grüße, 東京, привет",
    // Two halves each in UTF-16, and one that is made of several signs.
    "🦊",
    "👩🏽‍🚀 and 🇯🇵",
    // What is left when somebody has cut a name in the middle of such a sign.
    "Fox \u{fffd}",
    // From the right to the left, with the marks that turn the direction.
    "שלום עולם",
    "\u{202e}abc\u{202c}",
    "two\nlines\tand \"marks\" \\ back",
    "\0 a zero inside",
    "\u{1}\u{7f}\u{80}\u{2028}",
    "\u{ffff}\u{10ffff}",
    "a longer one that doesn't fit into the first few bytes, and so is copied in another way than the short ones are",
];

/// A run of so many steps, made by its own rules out of what a computer says. Nobody else can make its picture.
fn run(random: &mut Random, steps: usize) -> Arc<phone_run::Shown> {
    use phone_run::{Event, Order, Run};
    let states = ["running", "done", "paused", "failed", "a new word"];
    let kinds = ["gather", "seat", "slice", "verify", "another one"];
    let step = |random: &mut Random, at: usize| {
        let parents: Vec<_> = (0..random.below(3).min(at))
            .map(|_| format!("s{}", random.below(at)))
            .collect();
        serde_json::json!({
            "id": format!("s{at}"),
            "kind": kinds[random.below(kinds.len())],
            "label": format!("{} {at}", ["Quill", "東京 🦊", "Read the notes"][random.below(3)]),
            "state": states[random.below(states.len())],
            "parents": parents,
        })
    };
    let nodes: Vec<_> = (0..steps).map(|at| step(random, at)).collect();
    let body = serde_json::json!({
        "frame": "snapshot", "digest": "d1",
        "body": {
            "id": "ct_1", "kind": "consult", "title": "Is it safe?", "state": "running", "version": "v1", "nodes": nodes,
        },
    });
    let mut run = Run::new("ct_1");
    run.handle(Event::SessionUp, 0);
    let orders = run.handle(Event::InFront(true), 10);
    let watch = orders.iter().find_map(|order| match order {
        Order::Watch { number, .. } => Some(*number),
        _ => None,
    });
    let number = watch.expect("a page that is seen watches its run");
    let body = body.to_string().into_bytes();
    run.handle(Event::Notice { number, body }, 90);
    run.page().shown.expect("the computer has said it")
}

/// The picture of a small run.
pub(crate) fn picture(random: &mut Random) -> phone_run::Picture {
    let steps = 1 + random.below(6);
    run(random, steps).picture.clone()
}

impl Random {
    /// The same number gives the same values.
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_mul(0xD6E8_FEB8_6659_FD93),
            asked: BTreeMap::new(),
        }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// A number below `end`.
    pub fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    /// The place of a variant. The first ones come one after the other, so that each is there after a few values.
    pub(crate) fn variant(&mut self, name: &'static str, count: usize) -> usize {
        let asked = self.asked.entry(name).or_default();
        *asked += 1;
        let place = *asked - 1;
        if place < count {
            place
        } else {
            self.below(count)
        }
    }

    pub(crate) fn yes(&mut self) -> bool {
        self.below(2) == 0
    }

    /// Any number, often one at the edge.
    pub(crate) fn number(&mut self) -> i64 {
        match self.below(8) {
            0 => 0,
            1 => -1,
            2 => i64::MIN,
            3 => i64::MAX,
            4 => i64::from(i32::MIN) - 1,
            _ => self.next() as i64,
        }
    }

    pub(crate) fn count(&mut self) -> u32 {
        match self.below(6) {
            0 => 0,
            1 => u32::MAX,
            2 => i32::MAX as u32 + 1,
            _ => self.next() as u32,
        }
    }

    pub(crate) fn text<T: for<'a> From<&'a str>>(&mut self) -> T {
        TEXTS[self.below(TEXTS.len())].into()
    }

    pub(crate) fn id<T: From<String>>(&mut self) -> T {
        format!("id-{:x}", self.next()).into()
    }

    pub(crate) fn maybe<T>(&mut self, make: impl FnOnce(&mut Self) -> T) -> Option<T> {
        self.yes().then(|| make(self))
    }

    pub(crate) fn some<T, L: From<Vec<T>>>(&mut self, make: impl Fn(&mut Self) -> T) -> L {
        let count = self.below(4);
        (0..count).map(|_| make(self)).collect::<Vec<T>>().into()
    }

    /// A number that both languages write in the same way.
    pub(crate) fn fraction(&mut self) -> f64 {
        (self.below(2_000) as f64 - 1_000.0) / 8.0
    }

    pub(crate) fn exactly<const N: usize>(&mut self) -> [u8; N] {
        std::array::from_fn(|_| self.next() as u8)
    }

    pub(crate) fn ip(&mut self) -> IpAddr {
        if self.yes() {
            self.exactly::<4>().into()
        } else {
            self.exactly::<16>().into()
        }
    }

    /// Steps that need not lead anywhere. See [`Pages`] for those that do.
    pub(crate) fn rows<R: Keyed>(
        &mut self,
        row: impl Fn(&mut Self) -> R,
        key: impl Fn(&mut Self) -> R::Key,
    ) -> ListChange<R> {
        if self.yes() {
            return ListChange::Fresh(self.some(row));
        }
        ListChange::Changes(self.some(|random| match random.below(3) {
            0 => Change::Remove(key(random)),
            1 => Change::Replace(row(random)),
            _ => Change::Put {
                after: random.maybe(&key),
                row: row(random),
            },
        }))
    }

    pub(crate) fn bytes(&mut self) -> Vec<u8> {
        let count = self.below(40);
        (0..count).map(|_| self.next() as u8).collect()
    }
}

/// Some JSON, as a computer could have sent it.
pub(crate) fn some_json(random: &mut Random) -> phone_wire::Json {
    let text = format!("{{\"number\": {}}}", random.number());
    let raw = serde_json::value::RawValue::from_string(text);
    raw.expect("it's JSON").into()
}

/// What somebody else has written, which only its own crate can make, or a computer.
pub(crate) fn their_words(text: &str) -> phone_permissions::TheirWords {
    let text = serde_json::Value::from(text).to_string();
    serde_json::from_str(&text).expect("a text is all that it is")
}

/// The text of one that was made with [`Random::text`]. Nobody can read it, but it can be compared.
pub(crate) fn typed(typed: &phone_devices::Typed) -> &'static str {
    let is_it = |text: &&&str| phone_devices::Typed::new(**text) == *typed;
    TEXTS.iter().find(is_it).copied().unwrap_or("another text")
}

thread_local! {
    static TYPED: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What was put into a sealed field last. Only its page can take it out again, so this is how a test sees what has arrived. No app has
/// this code.
pub(crate) fn remember(typed: &[u8]) {
    TYPED.set(typed.to_vec());
}

/// The one that was made last on this thread.
pub(crate) fn typed_secret(_: &phone_feature::Typed) -> crate::TypedSecret {
    crate::TypedSecret(phone_core::Zeroizing::new(TYPED.with_borrow(Clone::clone)))
}

/// A few words for the page of the 24 ones.
pub(crate) fn recovery_words(random: &mut Random) -> std::sync::Arc<phone_recovery::Words> {
    let words: Vec<_> = (0..random.below(4))
        .map(|_| random.id::<String>())
        .collect();
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    phone_recovery::Words::for_tests(&words).into()
}

/// Writes a list as Kotlin does.
pub(crate) fn list<T>(
    out: &mut String,
    items: impl Iterator<Item = T>,
    write: impl Fn(&mut String, T),
) {
    out.push('[');
    for (place, item) in items.enumerate() {
        if place > 0 {
            out.push_str(", ");
        }
        write(out, item);
    }
    out.push(']');
}

/// Writes a map as Kotlin does.
pub(crate) fn map<K, V>(
    out: &mut String,
    entries: impl Iterator<Item = (K, V)>,
    key: impl Fn(&mut String, K),
    value: impl Fn(&mut String, V),
) {
    out.push('{');
    for (place, (its_key, its_value)) in entries.enumerate() {
        if place > 0 {
            out.push_str(", ");
        }
        key(out, its_key);
        out.push('=');
        value(out, its_value);
    }
    out.push('}');
}

/// Writes rows or steps as Kotlin does.
pub(crate) fn rows<R: Keyed>(
    out: &mut String,
    rows: &ListChange<R>,
    row: impl Fn(&mut String, &R),
    key: impl Fn(&mut String, &R::Key),
) {
    match rows {
        ListChange::Fresh(rows) => {
            out.push_str("Fresh(rows=");
            list(out, rows.iter(), row);
        }
        ListChange::Changes(steps) => {
            out.push_str("Changes(steps=");
            list(out, steps.iter(), |out, step| {
                match step {
                    Change::Remove(gone) => {
                        out.push_str("Remove(key=");
                        key(out, gone);
                    }
                    Change::Put { after, row: new } => {
                        out.push_str("Put(after=");
                        match after {
                            Some(after) => key(out, after),
                            None => out.push_str("null"),
                        }
                        out.push_str(", row=");
                        row(out, new);
                    }
                    Change::Replace(new) => {
                        out.push_str("Replace(row=");
                        row(out, new);
                    }
                }
                out.push(')');
            });
        }
    }
    out.push(')');
}

// ---- Down ----

/// A value as bytes, and the text of it.
#[derive(Debug)]
pub struct Example {
    /// What crosses.
    pub bytes: Bytes,
    /// What the other side has to find in it.
    pub text: String,
    /// What Rust itself would write into a record about the same value.
    pub record: String,
}

/// One thing for the app.
pub fn next(random: &mut Random) -> Example {
    let mut down = made::make_down(random);
    if let Some(OfFeature::Page { follows, .. }) = &mut down.feature {
        // Pages that follow each other come from [`FeaturePages`].
        *follows = None;
    }
    let mut text = String::new();
    made::text_down(&mut text, &down);
    Example {
        bytes: crate::down(&down),
        text,
        record: format!("{:?} {:?}", down.next, down.feature),
    }
}

/// What to do about an alert.
pub fn alert_says(random: &mut Random) -> Example {
    let says = made::make_alert_says(random);
    let mut text = String::new();
    made::text_alert_says(&mut text, &says);
    Example {
        bytes: crate::alert_says(&says),
        text,
        record: format!("{says:?}"),
    }
}

/// What a tapped alert opens.
pub fn target(random: &mut Random) -> Example {
    let target = made::make_in_alerts_target(random);
    let mut text = String::new();
    made::text_in_alerts_target(&mut text, &target);
    Example {
        bytes: crate::target(&target),
        text,
        record: format!("{target:?}"),
    }
}

/// The pages of the app with random changes, and the batches that lead from one state to the next.
///
/// A batch may gather several changes, as when Kotlin is slow, and now and then a page begins anew.
#[derive(Default)]
pub struct Pages {
    home: Vec<HomeRow>,
    bell: Vec<NeedsRow>,
    needs: Vec<NeedsRow>,
    lanes: Vec<LaneRow>,
    chat: Vec<phone_chat::Row>,
    /// What makes the words of its rows, as long as they grow.
    writing: Writing,
    notes: Vec<NoteRow>,
    /// The number of the text, and all rows of it that have come.
    document: (u64, Vec<TextRows>),
    /// The small pictures of the chat's rows, in the order in which the rows were named first.
    pictures: Vec<phone_core::RowPictures>,
    /// What the links of its rows open, in the order in which they were named first, and in which chat.
    links: Vec<(phone_words::Target, phone_documents::Opens)>,
    links_in: Option<phone_documents::Chat>,
    room: Vec<phone_views::RoomPageRow>,
    /// What the links of its posts open, in the order in which the posts were named first.
    room_links: Vec<phone_core::PostLinks>,
    approval: Option<OpenedText>,
    hits: Vec<Arc<phone_chat::Hit>>,
    /// The texts of the step, by their numbers, and the lines of each in their order.
    step: BTreeMap<u64, BTreeMap<u64, phone_shells::StepLine>>,
    revision: u64,
}

impl Pages {
    /// The next batch, and the text of all lists of its page as they are after it, one below the other.
    pub fn change(&mut self, random: &mut Random) -> Example {
        self.revision += 1;
        let begins = random.below(10) == 0 || self.revision <= KINDS;
        let mut text = String::new();
        let (view, content) = match self.revision % KINDS {
            0 => {
                let rows = turn(random, &mut self.home, begins, made::make_home_row);
                list(&mut text, self.home.iter(), made::text_home_row);
                let facts = made::make_home_facts(random);
                (View::Home, Content::Home(rows, facts))
            }
            1 => {
                let rows = turn(random, &mut self.bell, begins, made::make_needs_row);
                list(&mut text, self.bell.iter(), made::text_needs_row);
                let facts = made::make_bell_facts(random);
                (View::Bell, Content::Bell(rows, facts))
            }
            2 => {
                if begins {
                    self.chat.clear();
                    self.writing.clear();
                    self.pictures.clear();
                    self.links.clear();
                    self.links_in = None;
                }
                let before: Vec<_> = self.chat.iter().map(|row| row.key.clone()).collect();
                let changes = turn_chat(random, &mut self.chat, &mut self.writing);
                // A row that has gone, or has another key now, has no pictures any more.
                let is_there = |key: &phone_chat::Key| self.chat.iter().any(|row| row.key == *key);
                self.pictures
                    .retain(|its| is_there(&its.row) || !before.contains(&its.row));
                list(&mut text, self.chat.iter(), made::text_in_chat_row);
                let batch = phone_chat::Batch {
                    page: "a page".into(),
                    revision: self.revision,
                    is_new: begins,
                    changes,
                    facts: made::make_in_chat_facts(random),
                    opens: random.maybe(made::make_in_chat_opens),
                    has_more: random.yes(),
                };
                (View::Chat, Content::Chat(1, batch.into()))
            }
            3 => {
                let news = turn_notes(random, &mut self.notes, begins);
                list(&mut text, self.notes.iter(), made::text_note_row);
                (View::Notes, Content::Notes(news.into()))
            }
            4 => {
                let news = turn_document(random, &mut self.document, begins);
                list(&mut text, self.document.1.iter(), made::text_text_rows);
                (View::Document, Content::Document(news.into()))
            }
            5 => {
                let rows = self.turn_pictures(random);
                list(&mut text, self.pictures.iter(), made::text_row_pictures);
                (View::Chat, Content::ChatPictures(1, rows))
            }
            6 => {
                let content = self.turn_approval(random, begins);
                list(
                    &mut text,
                    self.approval.iter(),
                    made::text_in_approval_opened_text,
                );
                (View::Approval, content)
            }
            7 => {
                let hits: Vec<Arc<_>> = random.some(|random| made::make_in_chat_hit(random).into());
                if begins {
                    self.hits.clear();
                }
                self.hits.extend(hits.iter().cloned());
                list(&mut text, self.hits.iter(), |text, hit| {
                    made::text_in_chat_hit(text, hit);
                });
                let news = SearchNews {
                    number: 1,
                    is_whole: begins,
                    hits,
                    ..made::make_search_news(random)
                };
                (View::Search, Content::Search(news.into()))
            }
            8 => {
                let news = self.turn_step(random, begins);
                for (at, lines) in self.step.values().enumerate() {
                    if at > 0 {
                        text.push('\n');
                    }
                    list(&mut text, lines.values(), made::text_in_shells_step_line);
                }
                (View::Step, Content::Step(news.into()))
            }
            10 => {
                let mut faces: Vec<(phone_views::FonsoId, _)> =
                    random.some(|random| (random.id(), made::make_face(random)));
                faces.dedup_by(|one, other| one.0 == other.0);
                list(&mut text, faces.iter(), |out, (fonso, face)| {
                    out.push('(');
                    made::text_fonso_id(out, fonso);
                    out.push_str(", ");
                    made::text_face(out, face);
                    out.push(')');
                });
                (View::Chat, Content::ChatFaces(1, faces))
            }
            11 => {
                let news = self.turn_links(random);
                list(&mut text, self.links.iter(), |out, (target, opens)| {
                    out.push('(');
                    made::text_in_words_target(out, target);
                    out.push_str(", ");
                    made::text_in_documents_opens(out, opens);
                    out.push(')');
                });
                text.push('\n');
                let chat = self.links_in.iter();
                list(&mut text, chat, made::text_in_documents_chat);
                (View::Chat, Content::ChatLinks(1, news))
            }
            12 => {
                let mut news = made::make_room_news(random);
                let rows = turn(random, &mut self.room, begins, made::make_room_page_row);
                // After a whole page, nothing counts any more that was said of the links before.
                if matches!(rows, ListChange::Fresh(_)) {
                    self.room_links.clear();
                }
                list(&mut text, self.room.iter(), made::text_room_page_row);
                news.rows = rows;
                (View::Room("one".into()), Content::Room(news.into()))
            }
            13 => {
                let links = self.turn_room_links(random);
                list(&mut text, self.room_links.iter(), made::text_post_links);
                (View::Room("one".into()), Content::RoomLinks(links.into()))
            }
            _ => {
                let needs = turn(random, &mut self.needs, begins, made::make_needs_row);
                let lanes = turn(random, &mut self.lanes, begins, made::make_lane_row);
                list(&mut text, self.needs.iter(), made::text_needs_row);
                text.push('\n');
                list(&mut text, self.lanes.iter(), made::text_lane_row);
                let facts = made::make_fonso_facts(random);
                let news = FonsoNews {
                    needs,
                    lanes,
                    facts,
                };
                (View::Fonso("one".into()), Content::Fonso(news.into()))
            }
        };
        let batch = Batch {
            view,
            revision: self.revision,
            content,
        };
        let given = Given::Batch(batch);
        let next = Next { given, loop_ran: 0 };
        let record = format!("{next:?}");
        Example {
            record,
            bytes: crate::down(&Down::new(next, 0)),
            text,
        }
    }
}

/// The page of a feature as it changes: each time another one, in which some pieces are the same as in the last one. Those aren't in the
/// bytes.
#[derive(Default)]
pub struct FeaturePages {
    sent: Sent,
    page: Option<phone_all::Page>,
    revision: u64,
    number: u64,
}

impl FeaturePages {
    /// The next page, and the text of all that is in it.
    pub fn change(&mut self, random: &mut Random) -> Example {
        self.revision += 1;
        let mut page = made::make_in_features_page(random);
        match &self.page {
            // Now and then the person opens another one.
            Some(last) if random.below(8) > 0 => {
                if std::mem::discriminant(last) != std::mem::discriminant(&page) {
                    page = last.clone();
                } else {
                    made::keep_in_features_page(random, &mut page, last);
                }
            }
            _ => self.number += 1,
        }
        if random.below(10) == 0 {
            // Whichever it is, the names of all features stand for it.
            for name in phone_all::NAMES {
                self.sent.is_lost(&View::Feature(name));
            }
        }
        self.page = Some(page.clone());
        let mut text = String::new();
        made::text_in_features_page(&mut text, &page);
        let content = Content::Feature {
            number: self.number,
            page: None,
            is_over: false,
        };
        let batch = Batch {
            // Its name only has to be the same each time.
            view: View::Feature(phone_all::NAMES[page_variant(&page)]),
            revision: self.revision,
            content,
        };
        let next = Next {
            given: Given::Batch(batch),
            loop_ran: 0,
        };
        let record = format!("{page:?}");
        let page = OfFeature::Page {
            follows: None,
            page: Box::new(page),
        };
        let bytes = self.sent.writes(Down {
            next,
            ahead: 0,
            feature: Some(page),
        });
        Example {
            bytes,
            text,
            record,
        }
    }
}

/// The place of its feature in the list, by the name of its variant, which its `Debug` begins with.
fn page_variant(page: &phone_all::Page) -> usize {
    let written = format!("{page:?}");
    let name = written.split('(').next().unwrap_or_default().to_lowercase();
    let is_it = |its: &&str| its.replace('-', "") == name;
    phone_all::NAMES.iter().position(is_it).unwrap_or_default()
}

impl Pages {
    fn turn_pictures(&mut self, random: &mut Random) -> Vec<phone_core::RowPictures> {
        let mut rows: Vec<phone_core::RowPictures> = Vec::new();
        for _ in 0..random.below(3) {
            let Some(row) = self.chat.get(random.below(self.chat.len() + 1)) else {
                continue;
            };
            let new = phone_core::RowPictures {
                row: row.key.clone(),
                ..made::make_row_pictures(random)
            };
            rows.retain(|its| its.row != new.row);
            rows.push(new);
        }
        for new in &rows {
            match self.pictures.iter_mut().find(|its| its.row == new.row) {
                Some(its) => *its = new.clone(),
                None => self.pictures.push(new.clone()),
            }
        }
        rows
    }

    /// The links of some posts open something else now.
    fn turn_room_links(&mut self, random: &mut Random) -> phone_core::RoomLinks {
        let mut posts: Vec<phone_core::PostLinks> = Vec::new();
        for _ in 0..random.below(4) {
            let mut new = made::make_post_links(random);
            let known = self
                .room_links
                .get(random.below(2 * self.room_links.len() + 1));
            if let Some(known) = known {
                new.row = known.row.clone();
            }
            posts.retain(|its| its.row != new.row);
            posts.push(new);
        }
        for new in &posts {
            match self.room_links.iter_mut().find(|its| its.row == new.row) {
                Some(its) => *its = new.clone(),
                None => self.room_links.push(new.clone()),
            }
        }
        phone_core::RoomLinks { posts }
    }

    /// Some links open something else now. Now and then the chat has moved, and then only these count.
    fn turn_links(&mut self, random: &mut Random) -> phone_core::ChatLinks {
        let mut links: Vec<(phone_words::Target, phone_documents::Opens)> = Vec::new();
        for _ in 0..random.below(4) {
            let known = self.links.get(random.below(2 * self.links.len() + 1));
            let target = known.map(|(target, _)| target.clone());
            let target = target.unwrap_or_else(|| made::make_in_words_target(random));
            links.retain(|(its, _)| *its != target);
            links.push((target, made::make_in_documents_opens(random)));
        }
        let stays = self.links_in.clone().filter(|_| random.below(4) > 0);
        let chat = stays.unwrap_or_else(|| made::make_in_documents_chat(random));
        if self.links_in.as_ref() != Some(&chat) {
            self.links.clear();
            self.links_in = Some(chat.clone());
        }
        for (target, opens) in &links {
            match self.links.iter_mut().find(|(its, _)| its == target) {
                Some(its) => its.1 = opens.clone(),
                None => self.links.push((target.clone(), opens.clone())),
            }
        }
        phone_core::ChatLinks { chat, links }
    }

    /// The text comes once and stays as long as the page names its number.
    fn turn_approval(&mut self, random: &mut Random, begins: bool) -> Content {
        let mut page = made::make_in_approval_page(random);
        let mut comes = None;
        let names = |text| ToRead {
            label: made::make_in_approval_card_text(&mut Random::new(1)),
            is: phone_approval::TextIs::Here {
                text,
                was_read: false,
            },
        };
        page.text = match random.below(4) {
            0 => None,
            1 => {
                let text = OpenedText {
                    number: phone_approval::TextId(self.revision),
                    ..made::make_in_approval_opened_text(random)
                };
                comes = Some(text.clone());
                self.approval = Some(text);
                self.approval.as_ref().map(|text| names(text.number))
            }
            _ => self.approval.as_ref().map(|text| names(text.number)),
        };
        if page.text.is_none() {
            self.approval = None;
        }
        // The first page of an opening has the text, also after the screen has lost it.
        if begins {
            comes.clone_from(&self.approval);
        }
        Content::Approval {
            number: 1,
            opened: made::make_approval_key(random),
            words: Box::new(made::make_in_approvalwords_shown(random)),
            vault_hold: Some(approval_words::standing::vault(
                "studio",
                "ab",
                approval_words::Device::AndroidPhone,
                Default::default(),
            )),
            page: page.into(),
            face: made::make_face(random),
            text: comes.map(Arc::new),
            computer_refuses_phone: random.yes(),
        }
    }

    fn turn_step(&mut self, random: &mut Random, begins: bool) -> StepNews {
        let mut news = made::make_step_news(random);
        (news.number, news.is_whole, news.copied) = (1, begins, None);
        if begins {
            self.step.clear();
        }
        // The arguments stay the same text. The output is another one now and then, and loses its oldest lines.
        let mut arguments = made::make_in_shells_text(random);
        (arguments.number, arguments.first) = (1, 1);
        news.step.first = phone_chat::First::Arguments(arguments);
        let last = self
            .step
            .keys()
            .last()
            .copied()
            .filter(|number| *number > 1);
        let number = match last {
            Some(number) if random.below(10) > 0 => number,
            _ => self.revision + 1,
        };
        let first = random.below(4) as u64 + 1;
        if let Some(output) = &mut news.step.output {
            (output.text.number, output.text.first) = (number, first);
        }
        let output = news.step.output.is_some();
        self.step
            .retain(|its, _| *its == 1 || output && *its == number);
        self.step.entry(1).or_default();
        news.lines = Vec::new();
        for text in [1, number] {
            if text == number && !output {
                continue;
            }
            let there = self.step.entry(text).or_default();
            let from = if text == number { first } else { 1 };
            let mut lines: Vec<phone_shells::StepLine> =
                random.some(made::make_in_shells_step_line);
            for (more, line) in lines.iter_mut().enumerate() {
                line.number = from + more as u64 + random.below(2) as u64 * 5;
            }
            lines.sort_by_key(|line| line.number);
            lines.dedup_by_key(|line| line.number);
            there.extend(lines.iter().map(|line| (line.number, line.clone())));
            there.retain(|line, _| *line >= from);
            let lines = phone_shells::StepLines {
                lines,
                ..made::make_in_shells_step_lines(random)
            };
            news.lines.push(TextLines { text, lines });
        }
        news
    }
}

/// So many pages take turns in [`Pages`].
const KINDS: u64 = 14;

/// The replies that still grow, by the keys of their rows.
type Writing = BTreeMap<phone_chat::Key, phone_words::Growing>;

/// Pieces of replies, cut where it hurts: in marks, links, tables and code, with signs that count differently in bytes and in UTF-16.
const PIECES: [&str; 14] = [
    "The **te",
    "sts** are 🦊 ",
    "[he",
    "re](https://example.org/a) é",
    "\n\n- one 東京\n",
    "- two\n  - inside *it*",
    "\n\n> said\n> ",
    "\n\n|a|b|\n|:-|-:|\n|c|**d**|\n",
    "|e|f|\n",
    "\n```rust\nlet a",
    " = \"👩🏽‍🚀\";\n```\n",
    "\n# Quill `x`\n\n",
    "1. [x] done\n",
    "words and more words ",
];

fn words_of(row: &mut phone_chat::Row) -> Option<&mut phone_words::Written> {
    use phone_chat::Says;
    match &mut row.says {
        Says::Words(its) => Some(&mut its.words),
        Says::Aside { words, .. } | Says::Thinking { words, .. } => Some(words),
        _ => None,
    }
}

/// A row whose words were written like a real reply.
fn new_row(
    random: &mut Random,
    key: Option<phone_chat::Key>,
    writing: &mut Writing,
) -> phone_chat::Row {
    let mut row = made::make_in_chat_row(random);
    row.key = key.unwrap_or(row.key);
    if let Some(words) = words_of(&mut row) {
        let mut reply = phone_words::Growing::new(phone_words::Tags::Ours);
        for _ in 0..random.below(4) {
            reply.push(
                PIECES[random.below(PIECES.len())].as_bytes(),
                &phone_words::Alone,
            );
        }
        words.clone_from(reply.written());
        writing.insert(row.key.clone(), reply);
    } else {
        writing.remove(&row.key);
    }
    row
}

/// Some steps in the words of a row. Mostly a reply goes on. Now and then it's any step that fits, so that also those are tried that a
/// reply seldom needs, and after that nobody goes on writing there.
fn turn_words(
    random: &mut Random,
    row: &phone_chat::Row,
    writing: &mut Writing,
) -> Option<Vec<phone_words::Change>> {
    let words = row.words()?;
    if let Some(reply) = writing.get_mut(&row.key)
        && random.below(3) > 0
    {
        let piece = PIECES[random.below(PIECES.len())];
        return Some(reply.push(piece.as_bytes(), &phone_words::Alone));
    }
    for _ in 0..40 {
        let change = any_step(random, words);
        let mut after = words.clone();
        if phone_words::apply(&mut after, std::slice::from_ref(&change)).is_ok() {
            writing.remove(&row.key);
            return Some(vec![change]);
        }
    }
    None
}

/// Any step about one of these blocks. Most lead nowhere.
fn any_step(random: &mut Random, words: &phone_words::Written) -> phone_words::Change {
    use phone_words::Change;
    let there = words.blocks.get(random.below(words.blocks.len().max(1)));
    let its = there.map_or(1, |its| its.number);
    let some_way = |random: &mut Random| random.some(|random| random.below(2) as u32);
    let mut change = made::make_in_words_change(random);
    match &mut change {
        Change::Cut { from } => *from = its,
        Change::Put { block } => {
            block.number = words.blocks.last().map_or(1, |last| last.number + 3);
        }
        Change::Replace { block } => block.number = its,
        Change::Words {
            block,
            within,
            from,
            ..
        } => (*block, *within, *from) = (its, some_way(random), random.below(8) as u32),
        Change::Adds {
            block,
            within,
            keeps,
            ..
        } => (*block, *within, *keeps) = (its, some_way(random), random.below(3) as u32),
        Change::Styles { block, within, .. } | Change::Long { block, within, .. } => {
            (*block, *within) = (its, some_way(random));
        }
        Change::More { .. } => {}
    }
    change
}

/// Changes a chat a little, with every sort of step. What a step means is said by [`phone_chat::apply`].
fn turn_chat(
    random: &mut Random,
    rows: &mut Vec<phone_chat::Row>,
    writing: &mut Writing,
) -> Vec<phone_chat::Change> {
    use phone_chat::Change;
    let mut changes = Vec::new();
    for _ in 0..random.below(6) {
        let place = random.below(rows.len() + 1);
        let there = rows.get(place).map(|row| row.key.clone());
        let other = rows.get(random.below(rows.len() + 1));
        let other = other.map(|row| row.key.clone());
        let change = match (random.below(8), there) {
            (0, Some(key)) => Change::Remove { key },
            (1, Some(key)) => Change::Replace {
                row: new_row(random, Some(key), writing),
            },
            (2, Some(key)) if rows[place].words().is_some() => {
                // The words don't come along, and a type without a word says so.
                let mut row = rows[place].clone();
                *words_of(&mut row).expect("it has some") = phone_words::Written::default();
                row.above = made::make_in_chat_row(random).above;
                Change::Beside {
                    row: phone_chat::Row { key, ..row },
                }
            }
            (3, Some(key)) if rows[place].typed().is_some() => {
                let there = rows[place].typed().map(|text| text.encode_utf16().count());
                Change::Typed {
                    key,
                    from: there.unwrap_or_default() as u32,
                    text: random.text(),
                }
            }
            (4..=6, Some(key)) if rows[place].words().is_some() => {
                let Some(changes) = turn_words(random, &rows[place], writing) else {
                    continue;
                };
                Change::Words {
                    key,
                    changes,
                    flow: made::make_in_chat_flow(random),
                }
            }
            (7, Some(was)) => Change::Put {
                after: other.filter(|key| *key != was),
                row: new_row(random, None, writing),
                was: Some(was),
            },
            _ => Change::Put {
                after: other,
                row: new_row(random, None, writing),
                was: None,
            },
        };
        // Two rows never have the same key.
        if let Change::Put { row, .. } = &change
            && rows.iter().any(|its| its.key == row.key)
        {
            // What was begun for the new row has taken the place of the reply of the one that is there, so nobody goes on with that.
            writing.remove(&row.key);
            continue;
        }
        phone_chat::apply(rows, std::slice::from_ref(&change)).expect("a step that fits");
        changes.push(change);
    }
    changes
}

/// Some more rows of a document. Now and then it's another text.
fn turn_document(
    random: &mut Random,
    (number, rows): &mut (u64, Vec<TextRows>),
    begins: bool,
) -> DocumentNews {
    let mut news = DocumentNews {
        number: 1,
        is_whole: begins,
        ..made::make_document_news(random)
    };
    if begins || news.text.is_none() || random.below(20) == 0 {
        *number += 1;
        rows.clear();
    }
    if let Some(text) = &mut news.text {
        text.number = *number;
        // Colors for a block change a row that an earlier step has brought. Kotlin would change its row, and `rows` here would stay as it
        // was, so the two would differ whenever a random block number belongs to a row. `DocumentPageTest` in Kotlin tests these colors.
        text.colors
            .retain(|its| matches!(its, phone_core::TextColors::Lines { .. }));
        rows.extend(text.rows.iter().cloned());
    }
    news
}

/// Changes the notes on a document a little.
fn turn_notes(random: &mut Random, notes: &mut Vec<NoteRow>, begins: bool) -> NotesNews {
    let mut rows: Vec<NoteRow> = Vec::new();
    let before: Vec<_> = notes.iter().map(|note| note.row.key.clone()).collect();
    for _ in 0..random.below(4) {
        let place = random.below(notes.len() + 1);
        let new = made::make_note_row(random);
        match (random.below(3), notes.get(place)) {
            (0, Some(_)) => {
                let gone = notes.remove(place);
                rows.retain(|note| note.row.key != gone.row.key);
                continue;
            }
            (1, Some(old)) => {
                let row = phone_notes::Row {
                    key: old.row.key.clone(),
                    ..(*new.row).clone()
                };
                notes[place] = NoteRow {
                    row: row.into(),
                    tint: new.tint,
                };
            }
            _ if notes.iter().any(|note| note.row.key == new.row.key) => continue,
            _ => notes.insert(place, new),
        }
        rows.retain(|note| note.row.key != notes[place].row.key);
        rows.push(notes[place].clone());
    }
    let order: Vec<_> = notes.iter().map(|note| note.row.key.clone()).collect();
    NotesNews {
        number: 1,
        is_whole: begins,
        order: (begins || order != before).then_some(order),
        rows: if begins { notes.clone() } else { rows },
        ..made::make_notes_news(random)
    }
}

/// Changes the list a little: rows come, go, move and get new content. Returns the way there.
fn turn<R: Keyed + PartialEq + Clone>(
    random: &mut Random,
    rows: &mut Vec<R>,
    begins: bool,
    row: fn(&mut Random) -> R,
) -> ListChange<R> {
    let before = rows.clone();
    for _ in 0..random.below(5) {
        let place = random.below(rows.len() + 1);
        match random.below(4) {
            0 if place < rows.len() => {
                rows.remove(place);
            }
            1 if place < rows.len() => {
                let moved = rows.remove(place);
                let to = random.below(rows.len() + 1);
                rows.insert(to, moved);
            }
            _ => {
                let new = row(random);
                if rows.iter().all(|row| row.key() != new.key()) {
                    rows.insert(place, new);
                }
            }
        }
    }
    if begins {
        ListChange::Fresh(rows.clone())
    } else {
        ListChange::Changes(phone_merge::changes(&before, rows))
    }
}

// ---- Up ----

/// One of the things that Kotlin sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Up {
    /// See [`crate::command`].
    Command,
    /// See [`crate::signal`].
    Signal,
    /// See [`crate::opening`].
    Opening,
    /// See [`crate::view`].
    View,
    /// See [`crate::arrived`].
    Arrived,
}

impl Up {
    /// All of them.
    pub const ALL: [Self; 5] = [
        Self::Command,
        Self::Signal,
        Self::Opening,
        Self::View,
        Self::Arrived,
    ];

    /// A value, written by Rust. Kotlin reads it and writes it anew, and then [`again`](Self::again) has to give these bytes.
    pub fn example(self, random: &mut Random) -> Example {
        let mut text = String::new();
        let record;
        let bytes = match self {
            Self::Command => {
                let command = made::make_command(random);
                record = format!("{command:?}");
                made::text_command(&mut text, &command);
                written(|to| to_root(write_up::command(to, &command)))
            }
            Self::Signal => {
                let signal = made::make_signal(random);
                record = format!("{signal:?}");
                made::text_signal(&mut text, &signal);
                written(|to| to_root(write_up::signal(to, &signal)))
            }
            Self::Opening => {
                let opening = made::make_opening(random);
                record = format!("{opening:?}");
                made::text_opening(&mut text, &opening);
                written(|to| to_root(write_up::opening(to, &opening)))
            }
            Self::View => {
                let view = made::make_view(random);
                record = format!("{view:?}");
                made::text_view(&mut text, &view);
                written(|to| to_root(write::view(to, &view)))
            }
            Self::Arrived => {
                let arrived = made::make_arrived(random);
                record = format!("{arrived:?}");
                made::text_arrived(&mut text, &arrived);
                written(|to| to_root(write_up::arrived(to, &arrived)))
            }
        };
        Example {
            bytes,
            text,
            record,
        }
    }

    /// Reads what Kotlin has written, as the app does, and writes it down as in [`example`](Self::example). The same value has
    /// the same bytes, so whoever compares them compares also what no text shows. `None` when it can't be read.
    pub fn again(self, bytes: &[u8]) -> Option<Bytes> {
        Some(match self {
            Self::Command => {
                let id = phone_flat::flatbuffers::root::<phone_flat::Command<'_>>(bytes);
                let command: Command = crate::command(id.ok()?.id(), bytes);
                written(|to| to_root(write_up::command(to, &command)))
            }
            Self::Signal => {
                let signal = crate::signal(bytes).ok()?;
                written(|to| to_root(write_up::signal(to, &signal)))
            }
            Self::Opening => {
                let opening = crate::opening(bytes).ok()?;
                written(|to| to_root(write_up::opening(to, &opening)))
            }
            Self::View => {
                let view = crate::view(bytes).ok()??;
                written(|to| to_root(write::view(to, &view)))
            }
            Self::Arrived => {
                let arrived = crate::arrived(bytes).ok()?;
                written(|to| to_root(write_up::arrived(to, &arrived)))
            }
        })
    }
}

type Root = phone_flat::flatbuffers::WIPOffset<phone_flat::flatbuffers::UnionWIPOffset>;

fn to_root<T>(place: phone_flat::flatbuffers::WIPOffset<T>) -> Root {
    place.as_union_value()
}

fn written(write: impl FnOnce(&mut To<'_>) -> Root) -> Bytes {
    let mut to = To::new_in(phone_flat::Memory::with_room(0));
    let root = write(&mut to);
    to.finish(root, None);
    Bytes::finish(to)
}

/// A page as large as it gets in practice.
#[derive(Debug)]
pub struct Large {
    /// What it shows.
    pub name: &'static str,
    down: Down,
    /// The one before it, if it's compared with one.
    last: Option<Down>,
}

impl Large {
    /// As bytes.
    pub fn bytes(&self) -> Bytes {
        crate::down::down_after(&self.down, self.last.as_ref())
    }
}

/// The page of a run with 1,000 steps: the first one, one in which only something beside the steps is new, and one with a changed step.
fn large_run(random: &mut Random) -> [Large; 3] {
    let shown = run(random, 1_000);
    let mut other = phone_run::Shown::clone(&shown);
    other.picture.cards[500].state = phone_run::State::Done;
    let page = phone_all::RunPage {
        computer: None,
        by: None,
        stands: phone_run::Stands::Good,
        shown: Some(shown),
    };
    let known = phone_all::RunPage {
        stands: phone_run::Stands::NotRefreshed,
        ..page.clone()
    };
    let changed = phone_all::RunPage {
        shown: Some(other.into()),
        ..page.clone()
    };
    let down = |revision: u64, page: &phone_all::RunPage| {
        let content = Content::Feature {
            number: 1,
            page: None,
            is_over: false,
        };
        let batch = Batch {
            view: View::Feature("run"),
            revision,
            content,
        };
        let next = Next {
            given: Given::Batch(batch),
            loop_ran: 1,
        };
        let feature = Some(OfFeature::Page {
            follows: (revision > 1).then(|| revision - 1),
            page: Box::new(phone_all::Page::Run(page.clone())),
        });
        Down {
            next,
            ahead: 0,
            feature,
        }
    };
    let [first, second, third] = [down(1, &page), down(2, &known), down(3, &changed)];
    [
        Large {
            name: "run, 1000 steps",
            last: None,
            down: first.clone(),
        },
        Large {
            name: "run, the same steps again",
            last: Some(first),
            down: second.clone(),
        },
        Large {
            name: "run, one step changed",
            last: Some(second),
            down: third,
        },
    ]
}

/// Pages as large as they get in practice, to be measured: the bytes, and the time that each side needs for them.
pub fn large() -> Vec<Large> {
    fn many<T>(random: &mut Random, count: usize, make: impl Fn(&mut Random) -> T) -> Vec<T> {
        (0..count).map(|_| make(random)).collect()
    }
    let random = &mut Random::new(1);
    let mut home = |count| {
        let rows = ListChange::Fresh(many(random, count, made::make_home_row));
        Content::Home(rows, made::make_home_facts(random))
    };
    let (first, second) = (home(40), home(100));
    let mut question = made::make_in_question_page(random);
    let words = phone_question::TextField {
        number: 1,
        text: "".into(),
        locked: false,
    };
    question.answering = Some(phone_question::Answering::Plain {
        options: many(random, 20, made::make_in_question_option_row),
        words,
    });
    let mut approval = made::make_in_approval_page(random);
    let mut what = made::make_in_approval_what(random);
    what.facts = many(random, 40, made::make_in_approval_fact);
    approval.what = Some(what.into());
    let mut news = made::make_fonso_news(random);
    news.needs = ListChange::Fresh(many(random, 10, made::make_needs_row));
    news.lanes = ListChange::Fresh(many(random, 90, made::make_lane_row));
    let approval = Content::Approval {
        number: 1,
        opened: made::make_approval_key(random),
        words: Box::new(made::make_in_approvalwords_shown(random)),
        vault_hold: None,
        page: approval.into(),
        face: made::make_face(random),
        text: None,
        computer_refuses_phone: false,
    };
    let pages = [
        ("home, 40 rows", View::Home, first),
        ("home, 100 rows", View::Home, second),
        (
            "question, 20 options",
            View::Question,
            Content::Question(1, question.into()),
        ),
        ("approval, 40 facts", View::Approval, approval),
        (
            "Fonso, 100 rows",
            View::Fonso("a".into()),
            Content::Fonso(news.into()),
        ),
    ];
    let page = |(name, view, content)| {
        let batch = Batch {
            view,
            revision: 1,
            content,
        };
        let next = Next {
            given: Given::Batch(batch),
            loop_ran: 1,
        };
        Large {
            name,
            down: Down::new(next, 0),
            last: None,
        }
    };
    let mut all: Vec<Large> = pages.into_iter().map(page).collect();
    all.extend(large_run(random));
    all
}
