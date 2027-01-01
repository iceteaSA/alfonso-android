//! Computers that answer, a person who looks, and a clock that a test turns.

use std::sync::Arc;

pub use phone_automations::*;
pub use serde_json::{Value, json};

/// The time of day at which every test begins.
pub const NOW: Millis = 1_800_000_000_000;
pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

pub const NAMES: [&str; 3] = ["studio", "mbp", "attic"];

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().expect("an object").remove(name);
    value
}

/// An automation that Juniper has installed on its own. It runs, and everything can be done with it.
pub fn flow(id: &str) -> Value {
    json!({
        "flow_id": id, "title": format!("Title of {id}"), "purpose": "It watches the harbor.", "version": 1,
        "owner": "juniper", "audience": null, "state": "enabled", "disabled": null, "trigger": "every 5 minutes",
        "when": {"repeats": true, "schedule": {"interval": "5m"}}, "last_run": null,
        "allowed_actions": ["pause", "uninstall"],
    })
}

pub fn paused(id: &str) -> Value {
    with(
        flow(id),
        json!({
            "state": "disabled", "disabled": {"by": "operator", "reason": null},
            "allowed_actions": ["resume", "uninstall"],
        }),
    )
}

/// A copy of the template `remind-at` for Juniper that runs once.
pub fn reminder(id: &str, at: &str, about: &str) -> Value {
    with(
        flow(id),
        json!({
            "template": "remind-at", "title": id, "trigger": format!("at {at}"),
            "params": {"at": at, "text": about}, "made_by": {"kind": "agent", "agent_id": "juniper"},
            "when": {"repeats": false, "schedule": {"at": at}},
        }),
    )
}

/// One that comes with the persona `alfonso`, for this Fonso.
pub fn tidy(id: &str, fonso: &str) -> Value {
    with(
        flow(id),
        json!({
            "owner": fonso, "title": "Tidy the board",
            "persona": {"package": "board-tidy", "id": "alfonso", "source_kind": "module", "off": false,
                "reason": null, "title": "Alfonso"},
            "managed_by": {"kind": "persona", "persona_id": "alfonso", "title": "Alfonso"},
            "allowed_actions": ["pause"],
        }),
    )
}

pub fn list(rows: &[Value]) -> Value {
    json!({"as_of_ms": NOW, "flows": rows, "removed_count": 0, "removed_next_cursor": null})
}

pub fn snapshot(digest: &str, rows: &[Value]) -> Vec<u8> {
    bytes(&json!({"frame": "snapshot", "digest": digest, "body": list(rows)}))
}

pub fn changes(base: &str, digest: &str, rows: &[Value], gone: &[&str]) -> Vec<u8> {
    let frame = json!({"frame": "changes", "base": base, "digest": digest, "gone": gone});
    bytes(&with(list(rows), frame))
}

pub fn bytes(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

pub fn computer(index: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[index]))
}

pub fn key(index: usize, id: &str) -> AutomationKey {
    AutomationKey {
        computer: computer(index),
        id: id.into(),
    }
}

pub fn fonso(id: &str, name: &str, on: usize, workspace: InWorkspace) -> Fonso {
    Fonso {
        id: id.into(),
        name: name.into(),
        on: Some(computer(on)),
        workspace,
    }
}

/// Everything that a computer of today offers.
pub fn everything() -> Offers {
    Offers::of(|_| true)
}

pub fn text(words: &str) -> Arc<str> {
    words.into()
}

/// The object under test with its clock, and what it has asked for.
pub struct Phone {
    pub all: Automations,
    pub now: Now,
    /// What was asked for and hasn't been answered yet.
    pub asks: Vec<Ask>,
    /// The open watches, with their parameters.
    pub watches: Vec<(WatchId, ComputerKey, String)>,
}

impl Phone {
    /// So many paired computers that are there and offer everything. The page is in front.
    pub fn new(computers: usize) -> Self {
        Self::with_offers(&vec![everything(); computers])
    }

    pub fn with_offers(offers: &[Offers]) -> Self {
        let mut all = Automations::new();
        let paired = (0..offers.len()).map(|index| Computer {
            key: computer(index),
            name: NAMES[index].into(),
        });
        all.set_computers(paired.collect());
        all.set_fonsos(vec![
            fonso("juniper", "Juniper", 0, InWorkspace::One("w-harbor".into())),
            fonso("zoe", "Zoë", 0, InWorkspace::None),
        ]);
        let now = Now {
            steady: 1_000_000,
            real: NOW,
        };
        let mut phone = Self {
            all,
            now,
            asks: Vec::new(),
            watches: Vec::new(),
        };
        for (index, offers) in offers.iter().enumerate() {
            phone.is_there(index, 1, *offers);
        }
        phone.all.set_shown(true, now);
        phone.goes_on();
        phone
    }

    pub fn is_there(&mut self, index: usize, session: u64, offers: Offers) {
        let reach = Reach::Here { session, offers };
        self.all.set_reach(&computer(index), reach, self.now);
        self.drops(index);
    }

    /// The session of a computer has ended.
    pub fn is_away(&mut self, index: usize, reach: Reach) {
        self.all.set_reach(&computer(index), reach, self.now);
        self.drops(index);
        self.goes_on();
    }

    fn drops(&mut self, index: usize) {
        self.asks.retain(|ask| ask.computer != computer(index));
        self.watches.retain(|(_, on, _)| *on != computer(index));
    }

    /// Does what is asked for.
    pub fn goes_on(&mut self) {
        for order in self.all.orders(self.now) {
            match order {
                Order::Ask(ask) => self.asks.push(ask),
                Order::OpenWatch {
                    id,
                    computer,
                    operation,
                    params,
                } => {
                    assert_eq!(operation, "flow.overview_watch");
                    self.watches.push((id, computer, params));
                }
                Order::CloseWatch(closed) => self.watches.retain(|(id, ..)| *id != closed),
            }
        }
        assert_eq!(self.all.orders(self.now), [], "nothing is asked twice");
    }

    /// Lets time pass, and does what comes due on the way.
    pub fn waits(&mut self, span: Millis) {
        let end = self.now.steady + span;
        while let Some(at) = self.all.wake_at().filter(|at| *at <= end) {
            assert!(at > self.now.steady, "it has done this already");
            self.moves(at - self.now.steady);
            self.goes_on();
        }
        self.moves(end - self.now.steady);
        self.goes_on();
    }

    fn moves(&mut self, span: Millis) {
        self.now.steady += span;
        self.now.real += span;
    }

    pub fn watch(&self, index: usize) -> WatchId {
        let mut on = self
            .watches
            .iter()
            .filter(|(_, on, _)| *on == computer(index));
        let (id, ..) = on.next().expect("a watch");
        assert_eq!(on.next(), None, "one watch for each computer");
        *id
    }

    pub fn watch_params(&self, index: usize) -> &str {
        let id = self.watch(index);
        &self.watches.iter().find(|(one, ..)| *one == id).unwrap().2
    }

    /// The watch of a computer brings a frame that can be used.
    pub fn is_told(&mut self, index: usize, frame: &[u8]) {
        let watch = self.watch(index);
        assert_eq!(self.all.told(watch, frame, self.now), None);
        self.goes_on();
    }

    pub fn watch_ends(&mut self, index: usize, end: WatchEnd<'_>) {
        let watch = self.watch(index);
        self.watches.retain(|(id, ..)| *id != watch);
        self.all.watch_ended(watch, end, self.now);
        self.goes_on();
    }

    /// The questions to a computer of which the parameters have this text in them.
    pub fn asked(&self, index: usize, operation: &str, params: &str) -> Vec<&Ask> {
        let fits = |ask: &&Ask| {
            ask.computer == computer(index)
                && ask.operation == operation
                && ask.params.contains(params)
        };
        self.asks.iter().filter(fits).collect()
    }

    /// Takes the only open question of this kind.
    pub fn takes(&mut self, index: usize, operation: &str, params: &str) -> Ask {
        let asked = self.asked(index, operation, params);
        assert_eq!(asked.len(), 1, "{operation} {params}: {:?}", self.asks);
        let id = asked[0].id;
        let at = self.asks.iter().position(|ask| ask.id == id).unwrap();
        self.asks.remove(at)
    }

    pub fn hears(&mut self, ask: Ask, came: Came<'_>) -> Option<Unexpected> {
        let unexpected = self.all.heard(ask.id, came, self.now);
        self.goes_on();
        unexpected
    }

    /// The only open question of this kind is answered.
    pub fn answers(&mut self, index: usize, operation: &str, params: &str, answer: &Value) {
        let ask = self.takes(index, operation, params);
        assert_eq!(self.hears(ask, Came::Answer(&bytes(answer))), None);
    }

    /// The list of a computer that has no watch is read.
    pub fn reads(&mut self, index: usize, rows: &[Value]) {
        self.answers(index, "flow.overview", "{}", &list(rows));
    }

    pub fn looks(&mut self, view: View) {
        self.all.look(view);
        self.goes_on();
    }

    /// Somebody in Greenwich who reads English.
    pub fn reader(&self) -> Reader {
        Reader {
            now: self.now,
            zone: Zone::Utc,
            language: Language::English,
        }
    }

    /// What is new on the page.
    pub fn takes_page(&mut self) -> Option<News> {
        self.all.take(self.reader())
    }

    /// The whole page as it is now, whatever the screen has.
    pub fn page(&self, view: View) -> (Vec<Line>, Facts) {
        let mut all = self.all.clone();
        all.look(view);
        all.start_over();
        let News { lines, facts } = all.take(self.reader()).expect("a page");
        let ListChange::Fresh(lines) = lines else {
            panic!("all lines");
        };
        (lines, facts)
    }

    /// The card of each automation that somebody finds from the first page on, by going through every row that leads further. A number has to
    /// say how many there are behind it.
    pub fn cards(&self) -> Vec<Arc<Card>> {
        let mut cards: Vec<Arc<Card>> = Vec::new();
        let mut finds = |lines: &[Line]| {
            for line in lines {
                if let Shows::Automation(card, _) = &line.shows
                    && !cards.iter().any(|one| one.key == card.key)
                {
                    cards.push(card.clone());
                }
            }
        };
        let (lines, facts) = self.page(home());
        finds(&lines);
        for line in &lines {
            let Shows::Kind(kind) = &line.shows else {
                continue;
            };
            let view = View::Kind {
                id: kind.id.clone(),
                filter: Filter::default(),
            };
            let (inside, _) = self.page(view);
            if let Some(count) = kind.count {
                let on = inside.iter().filter(|line| match &line.shows {
                    Shows::Automation(card, _) => is_on(card),
                    _ => false,
                });
                assert_eq!(on.count(), count as usize, "{kind:?}");
            }
            finds(&inside);
        }
        let Head::All { links: Some(links) } = facts.head else {
            panic!("the first page: {:?}", facts.head);
        };
        let (paused, _) = self.page(View::Paused {
            filter: Filter::default(),
        });
        let count = links.paused.map_or(0, |link| link.count);
        assert_eq!(paused.len(), count as usize);
        finds(&paused);
        cards
    }

    pub fn card(&self, index: usize, id: &str) -> Arc<Card> {
        let cards = self.cards();
        let card = cards.iter().find(|card| card.key == key(index, id));
        card.unwrap_or_else(|| panic!("no {id} among {cards:#?}"))
            .clone()
    }

    pub fn has(&self, index: usize, id: &str) -> bool {
        self.cards().iter().any(|card| card.key == key(index, id))
    }

    pub fn notes(&self) -> Vec<Note> {
        self.page(home()).1.notes.to_vec()
    }

    pub fn taps(&mut self, index: usize, id: &str, action: Action) -> Option<Call> {
        let call = self.all.press(&key(index, id), action);
        self.goes_on();
        call
    }

    pub fn ends(&mut self, call: &Call, end: End<'_>) {
        assert_eq!(self.all.ended(call.id, end, self.now), None);
        self.goes_on();
    }

    pub fn sheet(&self) -> Sheet {
        self.all.clone().sheet(Language::English).expect("a sheet")
    }
}

/// The first page with nothing narrowed.
pub fn home() -> View {
    search("", Filter::default())
}

pub fn search(words: &str, filter: Filter) -> View {
    View::All {
        search: words.to_owned(),
        filter,
    }
}

/// Everything of one kind.
pub fn kind(id: &str) -> View {
    View::Kind {
        id: id.into(),
        filter: Filter::default(),
    }
}

/// Whether the card says that it runs. What its persona has turned off doesn't, although its computer calls it enabled.
fn is_on(card: &Card) -> bool {
    matches!(
        card.standing,
        Standing::Running
            | Standing::Waiting
            | Standing::LastRunFailed
            | Standing::NeedsReconciling
    )
}

pub fn card_of(line: &Line) -> &Arc<Card> {
    match &line.shows {
        Shows::Automation(card, _) => card,
        other => panic!("no automation: {other:?}"),
    }
}

/// The name as the tests read it: a moment is its number.
pub fn name_of(name: &Name) -> String {
    let part = |part: &NamePart| match part {
        NamePart::Text(text) => text.as_str().to_owned(),
        NamePart::At { at } => format!("<{at}>"),
    };
    name.parts.iter().map(part).collect()
}

/// What a sentence says, with a time of day as a phone writes it that is set to 24 hours and UTC.
pub fn said(sentence: &Sentence) -> String {
    let mut text = sentences::text(sentence);
    while let Some((before, rest)) = text.split_once("<clock at ") {
        let (at, after) = rest.split_once('>').expect("the end of a time");
        let minutes = at.parse::<i64>().expect("a time") / MINUTE % (24 * 60);
        text = format!("{before}{:02}:{:02}{after}", minutes / 60, minutes % 60);
    }
    text
}

/// What a line is, in a few words.
pub fn told(lines: &[Line]) -> Vec<String> {
    let line = |line: &Line| match &line.shows {
        Shows::Heading(words) => format!("{}:", said(words)),
        Shows::Kind(kind) => {
            let below = kind.below.as_ref().map(|below| match below {
                Below::Theirs(words) => words.as_str().to_owned(),
                Below::Ours(words) => said(words),
            });
            let mut text = format!("[{}", kind.title.as_str());
            if let Some(count) = kind.count {
                text += &format!(" {count}");
            }
            if let Some(below) = below {
                text += &format!(" | {below}");
            }
            text + "]"
        }
        Shows::Automation(card, beside) => {
            let mut text = name_of(&card.name);
            if let Some(need) = beside.need {
                text += &format!(" ! {need:?}");
            }
            if let Some(below) = &beside.below {
                text += &format!(" | {}", below.as_str());
            }
            match &beside.end {
                Some(AtEnd::Ran { at }) => text += &format!(" > ran at {at}"),
                Some(AtEnd::Says(words)) => text += &format!(" > {}", said(words)),
                None => {}
            }
            text
        }
        Shows::Template(card, _) => format!("{} ({})", card.title.as_str(), card.made),
        Shows::Removed(on) => format!(
            "{}: {} of {:?}, {:?}",
            on.computer.name, on.here, on.total, on.more
        ),
    };
    lines.iter().map(line).collect()
}

/// Only the names of the automations, in their order.
pub fn names(lines: &[Line]) -> Vec<String> {
    let name = |line: &Line| match &line.shows {
        Shows::Automation(card, _) => Some(name_of(&card.name)),
        _ => None,
    };
    lines.iter().filter_map(name).collect()
}

/// What a screen has after it has done what it was told.
#[derive(Default)]
pub struct Screen {
    pub lines: Vec<Line>,
    pub facts: Option<Facts>,
}

impl Screen {
    /// Returns how many steps there were.
    pub fn draws(&mut self, news: News) -> usize {
        self.facts = Some(news.facts);
        let steps = match news.lines {
            ListChange::Fresh(lines) => {
                self.lines = lines;
                return self.lines.len();
            }
            ListChange::Changes(steps) => steps,
        };
        let count = steps.len();
        for step in steps {
            let at = |lines: &[Line], key: &LineKey| {
                let place = lines.iter().position(|line| line.key == *key);
                place.expect("a line that is there")
            };
            match step {
                Change::Remove(key) => {
                    let place = at(&self.lines, &key);
                    self.lines.remove(place);
                }
                Change::Put { after, row } => {
                    let place = after.map_or(0, |key| at(&self.lines, &key) + 1);
                    self.lines.insert(place, row);
                }
                Change::Replace(row) => {
                    let place = at(&self.lines, &row.key);
                    self.lines[place] = row;
                }
            }
        }
        count
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
///
/// `PHONE_AUTOMATIONS_CASES` runs another number of them, for whoever has changed much.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    let other = std::env::var("PHONE_AUTOMATIONS_CASES").ok();
    let count = other.map_or(count, |other| other.parse().expect("a number"));
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
