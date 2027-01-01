//! A world that does whatever it likes: a Fonso that writes, moves and rewrites its history, services that restart and
//! hang, a network that breaks, a person who opens, leaves, scrolls and folds, and an app that Android ends.
//!
//! After every single thing that happens the page that the batches have made is compared with the one made from the top
//! ([`Phone::fetch`](crate::phone::Phone::fetch)), and no word may stand on it twice. In the end, when all is well again, it has
//! to be the page of a phone that was never there before.
//!
//! In between, whenever nothing is on its way, the question is: **does the screen say what the computer has?** One stretch of
//! the chat has to stand there, word by word, without a hole.
//!
//! Most chats have calls with cards of their makers, which come late, from the store or never. A row on the screen keeps its height
//! whatever comes ([`Heights`](crate::drawn::Heights)), and what the plain row says is on its card, too.
//!
//! Meanwhile the person also opens steps of the work and goes from one to the next, searches, goes to a message and comes back.
//! The chat underneath must not notice.

use std::collections::{BTreeMap, BTreeSet};

use alfonso_chat::chat_levels::Level;
use phone_chat::{
    Aim, ComputerId, DetailState, Edge, Event, Finding, Goal, Looking, OnRefused, Row, Says,
    SearchAct, Stands, StepAct, Unknown, Waiting, Whole, refused,
};
use serde_json::json;

use crate::drawn::Shelf;
use crate::phone::{PAGE, Phone, STUDIO, WORKSHOP, everything, written};
use crate::world::World;
use phone_chat::fakes::{Chat, Computer, Key, Makers, READ};

/// Numbers that look like chance and are the same every time.
pub struct Chance(u64);

impl Chance {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x1234_5678)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    pub fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    pub fn one_in(&mut self, many: u64) -> bool {
        self.below(many) == 0
    }
}

/// Every word that is written is another one, so that one that shows twice or is missing can be told.
struct Words(u64);

impl Words {
    fn next(&mut self) -> String {
        self.0 += 1;
        format!("w{} ", self.0)
    }
}

/// The words of a text without the marks around them: a letter and a number.
fn bare(text: &str) -> impl Iterator<Item = &str> {
    let words = text.split(|sign: char| !sign.is_ascii_alphanumeric());
    words.filter(|word| {
        let number = word.strip_prefix('w').unwrap_or_default();
        !number.is_empty() && number.bytes().all(|sign| sign.is_ascii_digit())
    })
}

/// The words on a page, in their order.
fn words(rows: &[Row]) -> Vec<String> {
    let all: Vec<String> = rows.iter().map(written).collect();
    let all = all.iter().flat_map(|text| bare(text));
    all.map(str::to_owned).collect()
}

/// What a Fonso writes has marks, sometimes with only one of their halves.
fn marked(words: &str, chance: u64) -> String {
    let its = words.trim_end();
    match chance {
        0 => format!("**{its}** "),
        1 => format!("`{its}` "),
        2 => format!("\n\n{words}"),
        3 => format!("\n- {words}"),
        4 => format!("\n  - {words}"),
        5 => format!("\n\n## {its}\n\n"),
        6 => format!("\n\n```sh\n{its}\n```\n\n"),
        7 => format!("\n\n| | |\n|---|---|\n| {its} | |\n\n"),
        8 => format!("[{its}](https://example.org/x) "),
        9 => format!("\n> {words}"),
        10 => format!("**{words}"),
        11 => format!("{its} | "),
        12 => format!("*{words}"),
        _ => words.to_owned(),
    }
}

/// The words that a chat has lost between two moments: altogether, or their place in the history. What has stood there doesn't
/// come back, even while a refused message still says the same.
fn lost(before: &Truth, after: &Truth) -> Vec<u64> {
    let words = before.words.iter();
    let words = words.filter(|word| !after.words.contains(word));
    let history = before.history.iter();
    let history = history.filter(|word| !after.history.contains(word));
    let lost: BTreeSet<&String> = words.chain(history).collect();
    let number = |word: &String| word[1..].parse().unwrap();
    lost.into_iter().map(number).collect()
}

/// What a chat has at one moment.
struct Truth {
    /// All its words, also those of messages that wait or were refused.
    words: Vec<String>,
    /// Those that the Fonso has or has written.
    history: Vec<String>,
}

impl Truth {
    fn of(chat: &Chat) -> Self {
        let entries = chat.entries().into_iter();
        let entries = entries.filter(|entry| entry.kind != "person" || entry.state.is_empty());
        let texts: Vec<String> = entries.map(|entry| entry.text().to_owned()).collect();
        let history = texts.iter().flat_map(|text| bare(text));
        Self {
            words: truth(chat),
            history: history.map(str::to_owned).collect(),
        }
    }
}

/// A message was refused and sent again, so the chat has its words twice, until the phone has the first one taken back. When the
/// history is written anew without the second one, the words are deleted, although the first one still has them.
#[test]
fn a_word_is_lost_with_its_place_in_the_history_also_while_a_refused_message_has_it() {
    let mut chat = Chat::new("ses", "one");
    let sends = |chat: &mut Chat, id: &str| {
        chat.takes(&serde_json::json!({"clientMessageId": id, "text": "w101 "}));
    };
    sends(&mut chat, "first");
    chat.gives_up();
    sends(&mut chat, "again");
    chat.takes_the_next();
    let before = Truth::of(&chat);
    chat.rewrite(0, "w102 ");
    assert_eq!(lost(&before, &Truth::of(&chat)), [101]);
}

/// The words that are in the chat, in their order, with those that are being written and those of messages that wait.
fn truth(chat: &Chat) -> Vec<String> {
    let entries = chat.entries();
    let words = entries.iter().flat_map(|entry| bare(entry.text()));
    words.map(str::to_owned).collect()
}

/// Whether these words stand in the others in the same order, one right after the other or with others between them.
fn is_part(some: &[String], all: &[String], without_a_hole: bool) -> bool {
    if without_a_hole {
        return some.is_empty() || all.windows(some.len()).any(|part| part == some);
    }
    let mut all = all.iter();
    some.iter().all(|word| all.any(|it| it == word))
}

struct Life {
    world: World,
    chance: Chance,
    /// What the person does over the chat, and which commands run, is decided apart, so that the chat's own story stays.
    over: Chance,
    query: String,
    words: Words,
    /// Where the chats of the two pages are.
    at: [(ComputerId, Key); 2],
    shown: Option<usize>,
    level: Level,
    profile: Level,
    picks: [Option<Level>; 2],
    steps: Vec<String>,
    /// What other services have told.
    names: BTreeMap<String, Option<String>>,
    /// The calls with which a Fonso has asked something.
    asks: Vec<String>,
    /// How many of the questions that the rows name were looked up in the list.
    told: usize,
    /// How many messages the person has sent to the first Fonso.
    sent: usize,
    /// What was kept on the disk at some time before.
    old: Option<crate::phone::Disk>,
    /// How often a page was compared with what its computer has.
    compared: usize,
    /// Each call gets its card when all is well.
    has_cards: bool,
}

const PAGES: [&str; 2] = [PAGE, "bo"];

impl Life {
    fn new(seed: u64) -> Self {
        let mut chance = Chance::new(seed);
        // All words of a chat are equally long, so none is the beginning of another one.
        let mut words = Words(100);
        // What the makers of the tools have. It's decided by numbers of its own, so that the rest of a story stays the same with other cards.
        let mut cards = Chance::new(seed + 4_000_000);
        let mut computer = || {
            let mut makers = Makers::of_code_tools();
            makers.is_old = cards.one_in(5);
            let is_broken = cards.one_in(5);
            if is_broken {
                for template in makers.templates.values_mut() {
                    template["template"]["source"] = "something else".into();
                }
            }
            let has_all = !makers.is_old && !is_broken;
            // The page of a file that was read shows what is true now, and one thing of that can never be had.
            makers.views[READ]["reads"] = json!([
                {"name": "now", "op": "file.now"}, {"name": "then", "op": "file.then"}, {"op": "file.all"},
            ]);
            let passes = json!({"retryable": true});
            let refusal = refused("read_unavailable", "not now", Some(passes));
            makers.reads.insert("then".into(), Err(refusal));
            let computer = Computer {
                makers,
                ..Computer::default()
            };
            (computer, has_all)
        };
        let ((studio, first), (workshop, second)) = (computer(), computer());
        let has_cards = !cards.one_in(4);
        let mut world = World::new(studio);
        world.add(WORKSHOP, workshop);
        let mut at = Vec::new();
        for (nth, harness) in ["ses", "broca"].into_iter().enumerate() {
            let mut chat = Chat::new(harness, &format!("s{nth}"));
            chat.names = ["a", "b"][nth];
            chat.renames = chance.one_in(4);
            chat.has_cards = has_cards;
            chat.keeps_details = true;
            chat.gives_back = !chance.one_in(4);
            let count = [0, 3, 12, 60, 170][chance.below(5) as usize];
            chat.fill(count, || words.next());
            // The kept history can cover several days even when it's only a few rows long.
            let older = chat.messages.len() / 2;
            for message in &mut chat.messages[..older] {
                let at = message["createdAtMs"].as_i64().unwrap();
                message["createdAtMs"] = (at - 86_400_000 * (nth as i64 + 1)).into();
            }
            let key = chat.key.clone();
            let studio = world.studio();
            studio
                .runners
                .insert(key.clone(), "thalamus-harness".into());
            studio.chats.insert(key.clone(), chat);
            at.push((STUDIO, key));
        }
        Self {
            world,
            chance,
            over: Chance::new(seed + 3_000_000),
            query: String::new(),
            words,
            at: [at[0].clone(), at[1].clone()],
            shown: None,
            level: Level::Everything,
            profile: Level::Everything,
            picks: [None; 2],
            steps: Vec::new(),
            names: Default::default(),
            asks: Vec::new(),
            told: 0,
            sent: 0,
            old: None,
            compared: 0,
            has_cards: has_cards && first && second,
        }
    }

    /// The key of a call that is stored in this chat.
    fn some_call(&mut self, page: usize) -> Option<String> {
        let (computer, key) = &self.at[page];
        let chat = &self.world.links[computer].computer.chats.get(key)?;
        let parts = chat.messages.iter().flat_map(|its| its["parts"].as_array());
        let keys = parts.flatten().filter_map(|part| part["callKey"].as_str());
        let keys: Vec<String> = keys.map(str::to_owned).collect();
        let count = u64::try_from(keys.len()).ok().filter(|count| *count > 0)?;
        keys.get(self.over.below(count) as usize).cloned()
    }

    fn open(&mut self, page: usize) {
        self.level = self.picks[page].unwrap_or(self.profile);
        let (computer, key) = self.at[page].clone();
        let aim = match self.chance.below(8) {
            0 => Aim::End,
            1 => Aim::At {
                goal: Goal::Message {
                    message: format!("{}{}", ["a", "b"][page], self.chance.below(40) + 1),
                },
                sent: None,
            },
            _ => Aim::Usual,
        };
        self.world.give(Event::Open {
            page: PAGES[page].into(),
            at: Some(crate::phone::address(computer, &key)),
            level: self.level,
            aim,
        });
        self.shown = Some(page);
    }

    fn truth_of(&self, page: usize) -> Truth {
        let (computer, key) = &self.at[page];
        Truth::of(&self.world.links[computer].computer.chats[key])
    }

    fn truth(&self, page: usize) -> Vec<String> {
        let (computer, key) = &self.at[page];
        truth(&self.world.links[computer].computer.chats[key])
    }

    /// The person does something with what lies over the chat, and commands go on.
    fn over_the_chat(&mut self) {
        let page = self.shown.unwrap_or(0);
        let (computer, key) = self.at[page].clone();
        let printed = format!("p{} ñ\n", self.over.next());
        match self.over.below(14) {
            0..=5 => {
                let half = printed[..printed.len() / 2].to_owned();
                self.world
                    .write_at(computer, &key, |chat| chat.prints(&half));
                self.world
                    .write_at(computer, &key, |chat| chat.prints(&printed));
            }
            6 => {
                let much = printed.repeat(4_000);
                self.world
                    .write_at(computer, &key, |chat| chat.prints(&much));
            }
            7 => {
                self.world.write_at(computer, &key, Chat::ends_behind);
            }
            8 => {
                self.world.link(computer).computer.restart_tools();
                self.world.send_notices(computer);
            }
            9..=10 => self.a_question_goes_on(),
            11..=12 => self.somebody_asks(computer, &key),
            _ => self.tells_the_list(),
        }
        if self.shown.is_none() {
            return;
        }
        let rows: Vec<Row> = self.world.phone.screen.rows.clone();
        let act = match self.over.below(24) {
            0..=5 => {
                let calls = rows.iter().filter_map(|row| match &row.says {
                    Says::Call(call) => call.call.clone(),
                    _ => None,
                });
                let calls: Vec<String> = calls.collect();
                if calls.is_empty() {
                    return;
                }
                let call = calls[self.over.below(calls.len() as u64) as usize].clone();
                Event::Step(StepAct::Open { call })
            }
            6..=9 => Event::Step(StepAct::Next),
            10..=12 => Event::Step(StepAct::Before),
            13 => Event::Step(StepAct::Again),
            14 => Event::Step(StepAct::Closed),
            15 => Event::Search(SearchAct::Open(PAGES[page].into())),
            16 => {
                self.query = format!("w{}", 101 + self.over.below(30));
                Event::Search(SearchAct::Types(self.query.clone()))
            }
            17 => Event::Search(
                [
                    SearchAct::More,
                    SearchAct::Again,
                    SearchAct::Closed,
                    SearchAct::Covered(true),
                    SearchAct::Covered(false),
                ][self.over.below(5) as usize]
                    .clone(),
            ),
            18..=19 => {
                let hits = self.world.phone.over.search.iter();
                let hits = hits.flat_map(|search| &search.hits);
                let hit = hits.last().map(|hit| hit.message.clone());
                let any = format!("{}{}", ["a", "b"][page], self.over.below(200) + 1);
                let message = hit.filter(|_| self.over.one_in(2)).unwrap_or(any);
                // An alert names a call, and it's hardly ever faster than what it's about.
                let call = self.some_call(page).filter(|_| self.over.one_in(3));
                Event::LookFor {
                    page: PAGES[page].into(),
                    goal: call.map_or(Goal::Message { message }, |key| Goal::Call { key }),
                    sent: None,
                }
            }
            20 => Event::ToEnd(PAGES[page].into()),
            21 => Event::Covered(self.over.one_in(2)),
            _ => return,
        };
        if crate::phone::is_loud() {
            eprintln!("== {act:?}");
        }
        self.steps.push(format!("{act:?}"));
        self.world.give(act);
    }

    /// The Fonso of this chat asks the person, or the one that it reports to.
    fn somebody_asks(&mut self, computer: ComputerId, key: &Key) {
        let question = self.words.next();
        let goes_to = self.over.one_in(3).then_some("agent_1");
        let call = self.world.write_at(computer, key, |chat| {
            chat.live.is_none().then(|| match goes_to {
                Some(fonso) => chat.asks_another(&question, fonso),
                None => chat.asks(&question),
            })
        });
        self.asks.extend(call);
    }

    /// A question ends, or another Fonso passes it on. The list of what waits for the person hears of it later, or at once.
    fn a_question_goes_on(&mut self) {
        let count = self.asks.len() as u64;
        if count == 0 {
            return;
        }
        let call = self.asks[self.over.below(count) as usize].clone();
        let how = [
            json!({"answer": "Staging", "answeredAt": 5, "resolution": "answered_delivered"}),
            json!({"answer": "Neither of them", "answeredAt": 5}),
            json!({"answer": "Not now", "canceledAt": 5, "resolution": "dismissed"}),
            json!({"canceledAt": 5}),
            json!({"autoProceededAt": 5, "defaultDecision": "Production"}),
        ];
        let which = self.over.below(8) as usize;
        for (id, key) in self.at.clone() {
            self.world.write_at(id, &key, |chat| {
                let is_its = chat.questions.contains_key(&format!("ask_{call}"));
                match which {
                    _ if !is_its => {}
                    0..=4 => _ = chat.question_ends(&call, &how[which]),
                    // It ended long ago, and nobody has read it before it was deleted.
                    5 if chat.question_ends(&call, &how[3]) => {
                        chat.questions.remove(&format!("ask_{call}"));
                    }
                    5 => {}
                    _ => chat.question_is_passed_on(&call),
                }
            });
        }
        if self.over.one_in(2) {
            self.tells_the_list();
        }
    }

    /// The questions that the rows have named since the app was started.
    fn named(&self) -> BTreeSet<String> {
        let unknown = self.world.phone.unknown.iter();
        let named = unknown.filter_map(|its| match its {
            Unknown::Ask(ask) => Some(ask.clone()),
            _ => None,
        });
        named.collect()
    }

    fn waits_for_the_person(&self, ask: &str) -> bool {
        let call = ask.strip_prefix("ask_").expect("a question of this world");
        self.at.iter().any(|(id, key)| {
            let chat = &self.world.links[id].computer.chats[key];
            chat.waits_for_the_person(call)
        })
    }

    /// The core looks up in the list what the rows have named. A list that is just being read anew says nothing of the others.
    fn tells_the_list(&mut self) {
        let named = self.named();
        self.told = named.len();
        let questions = named.into_iter();
        let questions = questions.map(|ask| (ask.clone(), self.waits_for_the_person(&ask)));
        let questions = questions.collect();
        let lists = [STUDIO, WORKSHOP].into_iter();
        let lists = lists.filter(|_| !self.over.one_in(6)).collect();
        self.world
            .give(Event::Waiting(Waiting { questions, lists }));
    }

    /// All is well, and every row was on the screen: each question says how it stands.
    fn check_the_questions(&self) {
        for row in &self.world.phone.screen.rows {
            let Says::Question(card) = &row.says else {
                continue;
            };
            let text = card.question.trim();
            let questions = self.at.iter().flat_map(|(id, key)| {
                let chat = &self.world.links[id].computer.chats[key];
                chat.questions.values()
            });
            let its = |record: &&serde_json::Value| {
                record["question"]
                    .as_str()
                    .is_some_and(|its| its.trim() == text)
            };
            let mut records = questions.filter(its);
            let record = records.next();
            let fonso = record.is_some_and(|record| record.get("recipient").is_some());
            let has = |name| record.is_some_and(|record| record.get(name).is_some());
            let expected = match record {
                None => "Closed",
                Some(record) if has("answeredAt") => {
                    let answer = record["answer"].as_str().expect("an answer");
                    assert!(
                        card.answers.iter().any(|(_, its)| its.ends_with(answer)),
                        "{card:#?}\n{record:#?}"
                    );
                    match record["answer"].as_str() {
                        Some("Staging") => "answered \u{b7} Staging",
                        _ => "answered",
                    }
                }
                Some(record) if has("canceledAt") => match record.get("resolution") {
                    Some(_) => "Dismissed",
                    None => "Cancelled",
                },
                Some(_) if has("autoProceededAt") => "No answer \u{b7} went ahead with Production",
                Some(_) if fonso => "Waits for ",
                Some(_) => "Waiting for your answer",
            };
            assert!(card.stands.contains(expected), "{card:#?}\n{record:#?}");
            let how = ENDS.iter().position(|end| *end == expected);
            CHECKED[how.expect("one of them")].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            assert_eq!(card.id.is_some(), record.is_some(), "{card:#?}");
            assert_eq!(card.waits, Some(expected == "Waiting for your answer"));
            let to_the_person = ["Asks you", "Asked you"].contains(&card.heading.as_str());
            assert_eq!(to_the_person, !fonso, "{card:#?}");
        }
    }

    /// Whatever stands on a sheet is what the computer has.
    fn check_over(&self) {
        let phone = &self.world.phone;
        let watches = self.world.watches.values();
        let tools = watches
            .filter(|(_, operation)| operation.starts_with("shells."))
            .count();
        assert!(
            tools <= if phone.chats.is_step_open() { 2 } else { 0 },
            "something is watched for nobody"
        );
        if let Some(step) = &phone.over.step
            && step.output.is_some()
            && let Some(page) = self.shown
        {
            let (computer, key) = &self.at[page];
            let chat = &self.world.links[computer].computer.chats[key];
            // An entry of a call is named after its message and the call.
            let call = step.call.rsplit_once("#c").expect("a call").1;
            phone.over.check_output(chat, call);
        }
        if let Some(search) = &phone.over.search
            && search.state == Finding::Found
        {
            for hit in &search.hits {
                let [(from, to)] = hit.marks[..] else {
                    panic!("{hit:?}")
                };
                assert_eq!(hit.words[from as usize..to as usize], self.query);
            }
        }
    }

    /// All is well, and the person looks at the newest call and at a piece of the history once more.
    fn look_over(&mut self) {
        let (computer, key) = self.at[0].clone();
        self.world
            .write_at(computer, &key, |chat| while chat.end_call() {});
        self.world.run(1_000);
        let mut calls = self
            .world
            .phone
            .screen
            .rows
            .iter()
            .filter_map(|row| match &row.says {
                Says::Call(call) => call.call.clone(),
                _ => None,
            });
        if let Some(call) = calls.next_back() {
            self.world
                .give(Event::Step(StepAct::Open { call: call.clone() }));
            self.world.run(5_000);
            let step = self.world.phone.over.step.clone().expect("a step");
            assert_eq!((step.call.as_ref(), step.whole), (&*call, Whole::Here));
            assert!(
                matches!(step.detail, DetailState::None | DetailState::Here),
                "{step:#?}"
            );
            let (nth, all) = step.place.unwrap();
            assert!(nth <= all && step.has_next == (nth < all) && step.has_before == (nth > 1));
            self.check_over();
            self.world.give(Event::Step(StepAct::Closed));
            self.world.run(1_000);
            self.check_over();
        }
        // Then they go to some message, and read on from there in both directions.
        let (computer, key) = self.at[0].clone();
        let chat = &self.world.links[&computer].computer.chats[&key];
        let count = chat.messages.len() as u64;
        let message = &chat.messages[self.over.below(count) as usize];
        let message = message["messageId"].as_str().unwrap().to_owned();
        self.world.give(Event::LookFor {
            page: PAGE.into(),
            goal: Goal::Message {
                message: message.clone(),
            },
            sent: None,
        });
        self.world.run(5_000);
        assert_eq!(self.world.phone.screen.facts.looking, Looking::No);
        self.compare();
        for _ in 0..60 {
            let facts = self.world.phone.screen.facts.clone();
            if facts.below == Edge::Whole {
                break;
            }
            let last = self.world.phone.screen.rows.len() - 1;
            self.world.sees(last.saturating_sub(5), last, false);
            self.world.run(3_000);
            self.compare();
        }
        assert_eq!(self.world.phone.screen.facts.below, Edge::Whole);
        self.world.give(Event::ToEnd(PAGE.into()));
        self.world.run(5_000);
    }

    /// Compares the page with what its computer has, if everything that the computer has said has arrived.
    fn compare(&mut self) {
        let Some(page) = self.shown else {
            return;
        };
        let (computer, key) = self.at[page].clone();
        let is_there = self.world.links[&computer].session.is_some() && !self.world.hangs(computer);
        let phone = &self.world.phone;
        let has_all = phone.chats.has_news().is_none() && phone.screen.batches.last().is_some();
        // What has just come appears at the page's own pace, and what waits for the next word a second after the last one.
        let is_soon = phone
            .chats
            .wake_at()
            .is_some_and(|at| at <= phone.now.display + 1_000);
        let is_unsure = is_soon || phone.now.display < self.world.unsure_until;
        if is_unsure
            || !is_there
            || !has_all
            || !self.world.is_quiet()
            || !phone.chats.is_complete(PAGES[page])
        {
            return;
        }
        let chat = &self.world.links[&computer].computer.chats[&key];
        let facts = &phone.screen.facts;
        assert!(facts.is_current, "nothing is on its way: {facts:?}");
        if facts.below == Edge::Whole {
            assert_eq!(facts.works, chat.busy, "{facts:?}");
        }
        // What this phone's outbox has is on the page as the outbox has it, and the person has given up some of it.
        let own = phone.sender.messages(PAGES[page]);
        let own: Vec<&str> = own.iter().map(|own| own.message.id.as_str()).collect();
        let entries = chat.entries().into_iter().filter(|entry| {
            let is_settled = entry.state.is_empty() || entry.kind != "person";
            is_settled || !own.contains(&entry.id.as_str())
        });
        let texts: Vec<String> = entries.map(|entry| entry.text().to_owned()).collect();
        let is_deleted = |word: &str| {
            let number = word[1..].parse::<u64>();
            number.is_ok_and(|number| phone.deleted.contains(&number))
        };
        let there = texts.iter().flat_map(|text| bare(text));
        let there: Vec<String> = there.map(str::to_owned).collect();
        let rows = phone.screen.rows.iter();
        let rows = rows.filter(|row| !matches!(row.says, Says::Own(_)));
        let shown = words(&rows.cloned().collect::<Vec<_>>());
        let is_whole = self.level == Level::Everything;
        let left: Vec<String> = there
            .iter()
            .filter(|word| shown.contains(word) || !is_deleted(word))
            .cloned()
            .collect();
        assert!(
            is_part(&shown, &left, is_whole),
            "the page says something else than the computer:\n{shown:?}\n{left:?}\n{:#?}\n{:#?}",
            texts.iter().rev().take(12).collect::<Vec<_>>(),
            phone.text()
        );
        // At the chat's end nothing is missing but the words that are about to appear.
        let facts = &phone.screen.facts;
        if is_whole && facts.below == Edge::Whole && !facts.works {
            assert_eq!(
                shown.last(),
                left.last(),
                "the end is missing: {:?}",
                phone.text()
            );
        }
        self.compared += 1;
    }

    fn step(&mut self) {
        if self.over.one_in(2) {
            self.over_the_chat();
            self.world.phone.fetch();
            self.check_over();
        }
        let what = self.chance.below(150);
        let page = self.shown.unwrap_or(0);
        let (computer, key) = self.at[page].clone();
        let before = self.truth_of(page);
        let word = |life: &mut Self| {
            let count = life.chance.below(4) + 1;
            (0..count).map(|_| life.words.next()).collect::<String>()
        };
        let name = match what {
            0..=29 => {
                let chunk = word(self);
                let chunk_marked = marked(&chunk, self.over.below(26));
                self.world.write_at(computer, &key, |chat| {
                    if chat.busy {
                        chat.words(&chunk_marked);
                    } else {
                        chat.person(&chunk);
                    }
                });
                "words"
            }
            30..=37 => {
                let kind = ["", "foreground", "background"][self.over.below(3) as usize];
                self.world.write_at(computer, &key, |chat| {
                    chat.busy.then(|| match kind {
                        "" => chat.call("a.rs"),
                        kind => chat.run("make", kind),
                    })
                });
                "call"
            }
            38..=45 => {
                self.world
                    .write_at(computer, &key, |chat| chat.busy.then(|| chat.store_step()));
                "store"
            }
            46..=51 => {
                self.world.write_at(computer, &key, Chat::end_call);
                "end a call"
            }
            52..=54 => {
                self.world
                    .write_at(computer, &key, |chat| chat.busy.then(|| chat.rest()));
                "rest"
            }
            55..=56 => {
                let text = word(self);
                self.world
                    .write_at(computer, &key, |chat| chat.person(&text));
                "the person writes"
            }
            57 => {
                let (back, text) = (self.chance.below(5) as usize, word(self));
                self.world.write_at(computer, &key, |chat| {
                    if chat.live.is_none() && !chat.messages.is_empty() {
                        chat.rewrite(back, &text);
                    }
                });
                "rewrite"
            }
            58..=59 => {
                let loses = self.chance.one_in(2);
                self.world.link(computer).computer.restart(loses);
                self.world.send_notices(computer);
                if loses {
                    "restart that loses"
                } else {
                    "restart"
                }
            }
            60..=63 => {
                let link = self.world.link(computer);
                if link.session.is_some() {
                    self.world.disconnect(computer);
                    "disconnect"
                } else {
                    self.world.connect(computer);
                    "connect"
                }
            }
            64 => {
                let hangs = self.world.hangs(computer);
                self.world.hang(computer, !hangs);
                "hang or wake"
            }
            65..=69 => {
                let page = self.chance.below(2) as usize;
                self.open(page);
                ["open ada", "open bo"][page]
            }
            70..=71 => {
                self.world.give(Event::Left);
                self.shown = None;
                "leave"
            }
            72..=81 => {
                let rows = self.world.phone.screen.rows.len() as u64;
                if self.shown.is_some() && rows > 0 {
                    let first = self.chance.below(rows);
                    let last = (first + 1 + self.chance.below(10)).min(rows - 1).max(first);
                    self.world
                        .sees(first as usize, last as usize, last == rows - 1);
                }
                "scroll"
            }
            82..=84 => {
                let level = Level::ALL[self.chance.below(4) as usize];
                if self.shown.is_some() {
                    self.picks[page] = Some(level);
                    self.level = level;
                    self.world.give(Event::Shows {
                        page: PAGES[page].into(),
                        level,
                    });
                }
                "the person picks a level"
            }
            85..=88 => {
                let rows = &self.world.phone.screen.rows;
                let lines: Vec<_> = rows
                    .iter()
                    .filter_map(|row| match &row.says {
                        Says::Stretch(stretch) => Some((row.key.clone(), !stretch.open)),
                        _ => None,
                    })
                    .collect();
                if !lines.is_empty() && self.shown.is_some() {
                    let (key, open) = lines[self.chance.below(lines.len() as u64) as usize].clone();
                    self.world.give(Event::Folds {
                        page: PAGES[page].into(),
                        key,
                        open,
                    });
                }
                "fold"
            }
            89 => {
                if self.shown.is_some() {
                    self.world.give(Event::Lost(PAGES[page].into()));
                }
                "the screen has lost the page"
            }
            90..=91 => {
                self.moves(page);
                "move"
            }
            92 => {
                self.new_app();
                "the app ends and begins again"
            }
            93 => {
                self.world.give(Event::Back);
                assert_eq!(self.world.chats_watched(), 0);
                assert!(self.world.watches.is_empty(), "nothing is watched");
                let ms = self.chance.below(100_000) as i64;
                self.world.run(ms);
                self.world.give(Event::Front);
                "back and front"
            }
            94 => {
                let (from, text) = (format!("agent_{}", self.chance.below(3)), word(self));
                self.world
                    .write_at(computer, &key, |chat| chat.arrives(&from, &text));
                "another Fonso writes"
            }
            95 => {
                self.somebody_asks(computer, &key);
                "a question"
            }
            96 => {
                let name = format!("Name{}", self.chance.below(5));
                let name = (!self.chance.one_in(4)).then_some(name);
                let fonso = format!("agent_{}", self.chance.below(3));
                self.names.insert(fonso.clone(), name.clone());
                self.world.give(Event::Names(vec![(fonso, name)]));
                "a name"
            }
            97 => {
                self.tells_the_list();
                "the list is read"
            }
            100..=109 => {
                self.sent += 1;
                let text = word(self);
                self.world.send(&format!("sent-{}", self.sent), &text);
                "the person sends"
            }
            110..=117 => {
                let (computer, key) = self.at[0].clone();
                self.world.write_at(computer, &key, Chat::takes_the_next);
                "the run takes a message"
            }
            118 => {
                let (computer, key) = self.at[0].clone();
                self.world.write_at(computer, &key, Chat::gives_up);
                "a message is given up"
            }
            119 => {
                let (computer, key) = self.at[0].clone();
                self.world
                    .write_at(computer, &key, |chat| chat.sends.refuses_next = true);
                "the next message is refused"
            }
            120 => {
                self.world.loses_an_answer = true;
                "an answer gets lost"
            }
            121..=124 => {
                self.settles();
                "the person settles one that has stopped"
            }
            98 => {
                let back = self.chance.below(5) as usize;
                self.world.write_at(computer, &key, |chat| chat.undo(back));
                "undo"
            }
            99 => {
                self.old = Some(self.world.phone.kept.clone());
                "a copy of the disk"
            }
            125 => {
                self.world.loses_notices = 1 + self.chance.below(3) as usize;
                "notices get lost"
            }
            126 => {
                self.takes_back(page);
                "a message is taken back"
            }
            127 => {
                let (computer, key) = self.at[0].clone();
                self.world.write_at(computer, &key, Chat::loses_sight);
                "nobody knows whether a message has arrived"
            }
            134..=138 => {
                self.wants_one_back();
                "the person takes back one that waits"
            }
            139..=140 => {
                use phone_chat::fakes::ToAWish::{GoneUnsaid, Stays};
                let answers = [
                    GoneUnsaid,
                    Stays("unknown"),
                    Stays("unavailable"),
                    Stays("unsupported"),
                    Stays("a later word"),
                ];
                let answer = answers[self.chance.below(5) as usize];
                self.world.write_at(computer, &key, |chat| {
                    chat.sends.to_wishes.push_back(answer);
                });
                "another answer to the next wish"
            }
            141 => {
                self.world
                    .write_at(computer, &key, |chat| chat.gives_back = !chat.gives_back);
                "the chat gives back, or not any more"
            }
            142..=145 => {
                self.sent += 1;
                let (id, text) = (format!("tablet-{}", self.sent), word(self));
                let send = serde_json::json!({"clientMessageId": id, "text": text});
                self.world
                    .write_at(computer, &key, |chat| chat.takes(&send));
                "another device sends"
            }
            146..=149 => {
                self.profile = [Level::Conversation, Level::Activity, Level::Everything]
                    [self.chance.below(3) as usize];
                if self.shown.is_some() && self.picks[page].is_none() {
                    self.level = self.profile;
                    self.world.give(Event::Shows {
                        page: PAGES[page].into(),
                        level: self.level,
                    });
                }
                "the profile changes"
            }
            _ => {
                let ms = [3_000, 20_000, 70_000][self.chance.below(3) as usize];
                self.steps.push(format!("wait {ms}"));
                self.world.run(ms);
                self.compare();
                return;
            }
        };
        if crate::phone::is_loud() {
            eprintln!("== {name}");
        }
        let lost = lost(&before, &self.truth_of(page));
        self.world.phone.deleted.extend(lost);
        self.steps.push(name.into());
        // What this led to at once has to be on the page, too.
        if self.chance.one_in(2) {
            self.world.phone.fetch();
        }
        let ms = [0, 5, 50, 300][self.chance.below(4) as usize];
        self.world.run(ms);
        self.looks_up_what_is_named();
    }

    /// The core answers at once when a row names another question.
    fn looks_up_what_is_named(&mut self) {
        if self.named().len() != self.told {
            self.tells_the_list();
        }
    }

    /// The person takes back a message on another device, or here one that was written there.
    fn takes_back(&mut self, page: usize) {
        let rows = self.world.phone.screen.rows.iter();
        let ended = rows.filter(|row| match &row.says {
            Says::Person(person) => matches!(person.stands, Stands::Failed | Stands::Unknown),
            _ => false,
        });
        let ended = ended.map(|row| (row.key.clone(), written(row))).next();
        // Only the first page has an outbox here.
        if PAGES[page] == PAGE && self.chance.one_in(2) && self.takes_one_over() {
            return;
        }
        if let Some((key, text)) = ended.filter(|_| self.shown.is_some()) {
            self.forgets(&text);
            self.world.give(Event::TakesBack {
                page: PAGES[page].into(),
                key,
            });
            return;
        }
        let (computer, key) = self.at[0].clone();
        let chat = &self.world.links[&computer].computer.chats[&key];
        let ended = chat.sends.waiting.iter().find(|its| its.state != "queued");
        if let Some((id, text)) = ended.map(|its| (its.id.clone(), its.text.clone())) {
            self.forgets(&text);
            self.world
                .write_at(computer, &key, |chat| chat.settles(&id));
        }
    }

    /// "Edit" or "Send again" for a refused message of another device. Its words stay on the page through all of it.
    fn takes_one_over(&mut self) -> bool {
        let rows = self.world.phone.screen.rows.iter();
        let mut offered = rows.filter_map(|row| match &row.says {
            Says::Person(person) if person.offers.contains(&OnRefused::Edit) => person.id.clone(),
            _ => None,
        });
        let Some(id) = offered.next() else {
            return false;
        };
        let refused = self.world.phone.chats.refused_elsewhere(&id);
        let Some((refused, at)) = refused.and_then(|its| Some((its.clone(), its.at?))) else {
            return false;
        };
        let chat = crate::sender::address(at.computer.unwrap(), &(at.harness, at.session));
        let to = chat_outbox::To::Fonso {
            fonso: chat_outbox::FonsoId::new(PAGE),
            mode: None,
        };
        if self.chance.one_in(2) {
            self.sent += 1;
            self.world.outbox(chat_outbox::Event::RetryListed {
                to,
                chat,
                id,
                refusal: refused.refusal,
                new_id: chat_outbox::MessageId::new(format!("over-{}", self.sent)),
            });
        } else {
            self.world.outbox(chat_outbox::Event::TakeOver {
                letter: chat_outbox::Letter {
                    id,
                    to,
                    text: refused.edit.unwrap().into(),
                    files: Vec::new(),
                    written: refused.written.unwrap_or_default(),
                },
                chat,
            });
        }
        true
    }

    /// "Edit" or "Delete" for one of the person's messages that waits at its computer, or "Delete" for one of another device.
    fn wants_one_back(&mut self) {
        let page = self.shown.unwrap_or(0);
        let rows = self.world.phone.screen.rows.iter();
        let of_others = rows.filter(|row| match &row.says {
            Says::Person(person) => person.offers_delete,
            _ => false,
        });
        let of_others = of_others.map(|row| (row.key.clone(), written(row))).next();
        if self.shown.is_some()
            && self.chance.one_in(2)
            && let Some((key, text)) = of_others
        {
            self.forgets(&text);
            self.world.give(Event::TakesBack {
                page: PAGES[page].into(),
                key,
            });
            return;
        }
        let messages = self.world.phone.sender.messages(PAGE).into_iter();
        let mut waiting = messages.filter(|own| {
            let is_taken = matches!(own.message.state, chat_outbox::State::Taken { .. });
            is_taken && own.message.offers.edit
        });
        let Some(own) = waiting.next() else {
            return;
        };
        let id = own.message.id.clone();
        let event = if self.chance.one_in(2) {
            chat_outbox::Event::Edit(id)
        } else {
            self.forgets(&own.message.text);
            chat_outbox::Event::Delete(id)
        };
        self.world.outbox(event);
    }

    /// Words in the field are nowhere else: the Fonso never gets what the person has taken back.
    fn check_the_field(&self) {
        let (computer, key) = &self.at[0];
        let chat = &self.world.links[computer].computer.chats[key];
        let entries = chat.entries();
        for text in &self.world.phone.sender.field {
            let has_it = entries
                .iter()
                .any(|entry| entry.state.is_empty() && entry.text().trim() == text.trim());
            assert!(!has_it, "{text} is in the field and in the chat");
        }
    }

    /// These words are deleted from now on.
    fn forgets(&mut self, text: &str) {
        let words = text.split_whitespace();
        let words = words.map(|word| word[1..].parse::<u64>().unwrap());
        self.world.phone.deleted.extend(words.collect::<Vec<_>>());
    }

    /// "Send again" or "Delete" for the first message that has stopped.
    fn settles(&mut self) {
        let messages = self.world.phone.sender.messages(PAGE);
        let mut stopped = (messages.iter())
            .filter(|own| matches!(own.message.state, chat_outbox::State::Stopped { .. }));
        let Some(own) = stopped.next() else {
            return;
        };
        let id = own.message.id.clone();
        let is_taken_back = matches!(
            &own.message.state,
            chat_outbox::State::Stopped { why, .. } if *why == chat_outbox::Why::TakenBack
        );
        if own.message.offers.send_again && !is_taken_back && !self.chance.one_in(3) {
            self.sent += 1;
            let new_id = chat_outbox::MessageId::new(format!("again-{}", self.sent));
            (self.world).outbox(chat_outbox::Event::SendAgain { id, new_id });
            return;
        }
        self.forgets(&own.message.text.clone());
        if is_taken_back {
            // As the page does it by itself.
            self.world.outbox(chat_outbox::Event::Edit(id));
            return;
        }
        self.world.outbox(chat_outbox::Event::Delete(id));
    }

    /// The Fonso goes to the other computer, or changes its harness.
    fn moves(&mut self, page: usize) {
        let (from, key) = self.at[page].clone();
        let to = if self.chance.one_in(2) {
            from
        } else if from == STUDIO {
            WORKSHOP
        } else {
            STUDIO
        };
        self.world.write_at(from, &key, Chat::rest);
        let chat = self.world.link(from).computer.chats.remove(&key).unwrap();
        let session = format!("{}x", key.1);
        let session = if self.chance.one_in(2) && to != from {
            &key.1
        } else {
            &session
        };
        let harness = if from == to {
            if key.0 == "broca" { "ses" } else { "broca" }
        } else {
            &key.0
        };
        let new = chat.moved_to(harness, session);
        let new_key = new.key.clone();
        let computer = &mut self.world.link(to).computer;
        computer
            .runners
            .insert(new_key.clone(), "thalamus-harness".into());
        computer.chats.insert(new_key.clone(), new);
        self.at[page] = (to, new_key.clone());
        if page == 0 {
            self.world.lives(to, &new_key);
        }
        self.world.give(Event::Moved {
            page: PAGES[page].into(),
            at: Some(crate::phone::address(to, &new_key)),
        });
    }

    /// Only what was kept is still there.
    fn new_app(&mut self) {
        let kept = std::mem::take(&mut self.world.phone.kept);
        let disk = std::mem::take(&mut self.world.phone.sender.disk);
        // The outbox can still have words that have been deleted from the chat meanwhile.
        let deleted = std::mem::take(&mut self.world.phone.deleted);
        self.new_phone(disk);
        self.world.phone.deleted = deleted;
        // A phone can also begin with what it had last week, as after a restored backup.
        let old = self.old.take().filter(|_| self.chance.one_in(2));
        self.world.phone.kept = old.unwrap_or(kept);
        if let Some(page) = self.shown {
            self.open(page);
        }
    }

    fn new_phone(&mut self, disk: BTreeMap<chat_outbox::MessageId, chat_outbox::Record>) {
        for id in [STUDIO, WORKSHOP] {
            if self.world.links[&id].session.is_some() {
                self.world.disconnect(id);
            }
        }
        let now = self.world.phone.now;
        let mut shelf = std::mem::take(&mut self.world.phone.shelf);
        if self.over.one_in(3) {
            // `cache.db` was thrown away.
            shelf = Shelf::default();
        }
        self.world.phone = Phone::new();
        let found = shelf.found();
        self.world.phone.shelf = shelf;
        self.world.phone.now = now;
        self.world.phone.sender = crate::sender::Sender::new(disk, now.steady, now.real);
        self.world.give(Event::CardsFound(found));
        let (computer, key) = self.at[0].clone();
        self.world.lives(computer, &key);
        self.world.tell_own();
        for id in [STUDIO, WORKSHOP] {
            self.world.connect(id);
        }
        let names = self.names.clone().into_iter().collect();
        self.world.give(Event::Names(names));
        self.told = 0;
    }

    fn check(&self) {
        if self.shown.is_none() {
            return;
        }
        let mut all = words(&self.world.phone.screen.rows);
        let count = all.len();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            count,
            "a word shows twice: {:#?}",
            self.world.phone.text()
        );
    }

    /// What the plain row of a call says stands on its card, too: here that's the file or the command.
    fn check_the_cards(&self) {
        for row in &self.world.phone.screen.rows {
            let Says::Call(call) = &row.says else {
                continue;
            };
            let Some(card) = &call.card else { continue };
            let plain = format!("{} {}", call.title, call.detail);
            let word = ["a.rs", "make"].into_iter().find(|its| plain.contains(its));
            let word = word.unwrap_or_else(|| panic!("no such call was made: {row:#?}"));
            assert!(card.title.contains(word), "{row:#?}");
        }
    }

    /// The last rows are on the screen, all is well, and nothing is on its way.
    fn has_its_cards(&self) {
        let rows = &self.world.phone.screen.rows;
        let calls = rows.iter().rev().take(6).filter_map(|row| match &row.says {
            Says::Call(call) => Some(call),
            _ => None,
        });
        for call in calls {
            assert_eq!(call.card.is_some(), self.has_cards, "{call:#?}");
        }
    }

    /// All is well again, for long enough. Everything that the person has sent is settled then.
    fn heal(&mut self) {
        for id in [STUDIO, WORKSHOP] {
            self.world.hang(id, false);
            self.world.mood = None;
            self.world.disconnect(id);
            self.world.connect(id);
        }
        self.world.loses_notices = 0;
        for (id, key) in self.at.clone() {
            let (asks, says) = (self.words.next(), self.words.next());
            self.world.write_at(id, &key, |chat| {
                chat.store_step();
                chat.person(&asks);
                chat.words(&says);
            });
        }
        self.world.run(400_000);
        // Everything that waits gets its turn, and the person settles what has stopped.
        for _ in 0..200 {
            if self.world.phone.sender.messages(PAGE).is_empty() {
                break;
            }
            let (computer, key) = self.at[0].clone();
            self.world.write_at(computer, &key, Chat::takes_the_next);
            self.settles();
            self.world.run(20_000);
        }
        let left = self.world.phone.sender.messages(PAGE);
        let (computer, key) = &self.at[0];
        let entries = self.world.links[computer].computer.chats[key].entries();
        let there: Vec<String> = (entries.iter())
            .map(|its| format!("{} {}: {}", its.id, its.state, its.text()))
            .collect();
        assert!(
            left.is_empty(),
            "never settled: {left:#?}\nthe chat has {there:#?}"
        );
        for (id, key) in self.at.clone() {
            self.world.write_at(id, &key, |chat| {
                chat.rest();
            });
        }
        self.world.run(20_000);
    }

    /// The lists of both computers have come, and say what is true.
    fn has_the_lists(&mut self) {
        let named = self.named();
        self.told = named.len();
        let named = named.into_iter();
        let questions = named.map(|ask| (ask.clone(), self.waits_for_the_person(&ask)));
        let questions = questions.collect();
        let lists = [STUDIO, WORKSHOP].into();
        self.world
            .give(Event::Waiting(Waiting { questions, lists }));
    }

    /// Scrolls up until there is nothing older, and then down past every row. What the phone has kept from an earlier time stands above
    /// the newest entries as it was, and is read again when somebody comes near it.
    fn read_all(&mut self) {
        for _ in 0..60 {
            if self.world.phone.screen.facts.above == Edge::Whole {
                let mut first = 0;
                while first < self.world.phone.screen.rows.len() {
                    let end = self.world.phone.screen.rows.len() - 1;
                    let last = (first + 5).min(end);
                    self.world.sees(first, last, last == end);
                    self.world.run(1_000);
                    self.has_the_lists();
                    self.world.run(4_000);
                    first += 5;
                }
                return;
            }
            let last = self.world.phone.screen.rows.len().min(5) - 1;
            self.world.sees(0, last, false);
            self.world.run(5_000);
        }
        panic!(
            "it never reaches the beginning: {:?}",
            self.world.phone.screen.facts
        );
    }
}

/// What a card can say of its question.
const ENDS: [&str; 8] = [
    "Closed",
    "answered \u{b7} Staging",
    "answered",
    "Dismissed",
    "Cancelled",
    "No answer \u{b7} went ahead with Production",
    "Waits for ",
    "Waiting for your answer",
];

/// How often each of them was on a card and right, in all lives.
static CHECKED: [std::sync::atomic::AtomicUsize; 8] =
    [const { std::sync::atomic::AtomicUsize::new(0) }; 8];

/// How often a page was compared with its computer, in all lives.
static COMPARED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn live(seed: u64, steps: usize) {
    let mut life = Life::new(seed);
    let moods = Chance::new(seed + 1_000_000);
    let slow = life.chance.one_in(3);
    let mut looks = Chance::new(seed + 2_000_000);
    if life.chance.one_in(3) {
        life.world.phone.is_slow = Some(Box::new(move || {
            (!looks.one_in(5)).then(|| looks.below(3) as usize)
        }));
    }
    let mut moods = moods;
    life.world.mood = Some(Box::new(move || {
        if slow {
            moods.below(4_000) as i64
        } else {
            moods.below(80) as i64
        }
    }));
    let story = std::panic::AssertUnwindSafe(|| {
        let (computer, key) = life.at[0].clone();
        life.world.lives(computer, &key);
        life.open(0);
        for _ in 0..steps {
            life.step();
            life.check();
            life.check_the_cards();
            life.check_the_field();
            life.check_over();
            if life.over.one_in(4) {
                // A calm moment, in which everything arrives that is on its way.
                life.world.run(6_000);
            }
            life.compare();
        }
        life.steps.push("all is well again".into());
        life.picks[0] = Some(Level::Everything);
        life.open(0);
        life.world.give(Event::Shows {
            page: PAGE.into(),
            level: everything(),
        });
        life.heal();
        life.check();
        life.look_over();
        life.check();
        life.read_all();
        life.world.phone.fetch_after_rest();
        if life.has_cards {
            life.has_its_cards();
        }
        life.check_the_questions();
        let truth = life.truth(0);
        let (computer, key) = &life.at[0];
        let sources = life.world.links[computer].computer.chats[key].entries();
        let sources: Vec<String> = (sources.iter())
            .map(|entry| entry.text().to_owned())
            .collect();
        assert_eq!(
            words(&life.world.phone.screen.rows),
            truth,
            "not every word is there:\n{:#?}\n{:#?}",
            sources,
            life.world.phone.text()
        );
        COMPARED.fetch_add(life.compared, std::sync::atomic::Ordering::Relaxed);
        // Why a message of another device couldn't be deleted is said only on the phone where the person has tried it.
        let lines = |life: &Life| -> Vec<String> {
            let rows = life.world.phone.screen.rows.iter().cloned();
            let rows = rows.map(|mut row| {
                if let Says::Person(person) = &mut row.says {
                    person.stays = None;
                }
                crate::phone::line(&row)
            });
            rows.collect()
        };
        let old = lines(&life);
        life.new_phone(BTreeMap::new());
        life.open(0);
        life.world.give(Event::ToEnd(PAGE.into()));
        life.world.run(400_000);
        life.read_all();
        life.world.phone.fetch_after_rest();
        life.check_the_questions();
        assert_eq!(old, lines(&life), "the page isn't that of a new phone");
    });
    let result = std::panic::catch_unwind(story);
    if let Err(panic) = result {
        eprintln!("seed {seed} after {:?}", life.steps);
        std::panic::resume_unwind(panic);
    }
}

#[test]
fn whatever_happens_the_page_is_right() {
    let seeds = std::env::var("SEEDS").ok();
    let seeds: Vec<u64> = match seeds.as_deref().map(|seeds| seeds.split_once("..")) {
        Some(Some((from, to))) => (from.parse().unwrap()..to.parse().unwrap()).collect(),
        Some(None) => vec![seeds.unwrap().parse().unwrap()],
        None => (0..60).collect(),
    };
    let count = seeds.len();
    for seed in seeds {
        live(seed, 60);
    }
    let compared = COMPARED.load(std::sync::atomic::Ordering::Relaxed);
    println!("{count} chats, compared {compared} times");
    assert!(
        count < 20 || compared > count * 5,
        "nobody has looked: {compared}"
    );
    let checked = CHECKED.each_ref();
    let checked = checked.map(|its| its.load(std::sync::atomic::Ordering::Relaxed));
    println!("cards of questions: {checked:?}");
    assert!(
        count < 60 || checked.iter().all(|count| *count > 0),
        "some cards were never there: {checked:?}"
    );
}
