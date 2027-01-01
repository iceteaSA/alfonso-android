//! What fills the context of the Fonsos' chats, in the toy world.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use phone_all::{
    Context, ContextPage, ContextShown, ContextTab, ContextView, OnContext, OpenContext,
};
use phone_context::{Fills, Older, PanelFills, StepRow, StepsStand};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, ChatOf, Computer, ComputerKey, Event, Facts, Failure, Feature, Fonso, FonsoId, Millis,
    Now, Offers, Order, Portrait, PortraitSize, Random, Whose,
};
use phone_wire::operations::OPERATIONS;
use phone_wire::services::{ASTROCYTE, MAGIC_CONTEXT};
use serde_json::{Value, json};

use crate::by_hand::{NOW, PAGE, Phone, computer, facts, fonso, key, later};

macro_rules! sample {
    ($name:literal) => {
        sample(include_str!(concat!(
            "../../../phone-context/fixtures/",
            $name,
            ".json"
        )))
    };
}

const STEPS: &str = "usage.steps.read";
const SNAPSHOT: &str = "usage.steps.context";
const OLDER: &str = "usage.cache.steps";
const STEPS_WATCH: &str = "usage.steps.subscribe";
const SECTION: &str = "session_data.read";
const WHY: &str = "context.cache_why";

/// The chat was moved, and has had no message since.
const WAITING: &str = include_str!(
    "../../../phone-context/fixtures/mc-app-read-waiting-v1/token-breakdown-waits.json"
);

fn sample(text: &str) -> Value {
    serde_json::from_str(text).expect("it's JSON")
}

/// The answers of the services, as they have recorded them.
struct Samples {
    step: Value,
    breakdown: Value,
    summary: Value,
    notice: Value,
    reason: Value,
}

impl Samples {
    fn new() -> Self {
        let mut feed = sample!("usage-steps-turn-v1/03-file-feed");
        let mut why = sample!("mc-app-read-samples-v42/cache-why-views");
        Self {
            step: feed["result"]["rows"][1].take(),
            breakdown: sample!("mc-app-read-samples-v42/token-breakdown")["response"].take(),
            summary: sample!("mc-app-read-samples-v42/summarizer-running")["response"].take(),
            notice: sample!("mc-app-read-samples-v42/watch-summarizer-change")["response"].take(),
            reason: why["response"]["result"]["decisions"][0].take(),
        }
    }
}

/// How often the lives of this test have got to what matters. A page that shows nothing would keep every promise, too.
#[derive(Default)]
struct Reached {
    right_tabs: AtomicUsize,
    /// Those that go further back than what comes at first.
    older_pages: AtomicUsize,
    whole_chats: AtomicUsize,
    waiting_chats: AtomicUsize,
    right_panels: AtomicUsize,
}

fn is_reached(count: &AtomicUsize) {
    count.fetch_add(1, Ordering::Relaxed);
}

#[derive(Clone, Debug)]
struct Step {
    id: String,
    at: Millis,
    /// Where the feed has its last word.
    changed: u64,
    new: u64,
    read: u64,
    verdict: &'static str,
    view: Option<u64>,
}

/// One chat, as its computer has it.
#[derive(Clone, Debug)]
struct Chat {
    /// The oldest first.
    steps: Vec<Step>,
    /// How far the feed goes, and what came before the feed has begun.
    head: u64,
    floor: u64,
    tokens: u64,
    /// Every size that the context has ever had.
    sizes: BTreeSet<u64>,
    summarized: u64,
    /// Magic Context starts with the next message.
    waits: bool,
    has_waited: bool,
}

impl Chat {
    /// What the computer has had since long ago. It's the same whoever asks, and every second chat is a long one.
    fn of(computer: &ComputerKey, session: &str) -> Self {
        let sum = |text: &str| text.bytes().map(usize::from).sum::<usize>();
        let seed = sum(computer.as_str()) + sum(session);
        let waits = seed.is_multiple_of(5);
        let mut chat = Self {
            steps: Vec::new(),
            head: 0,
            floor: 0,
            tokens: 1_000,
            sizes: [1_000].into(),
            summarized: 0,
            waits,
            has_waited: waits,
        };
        let count = match seed.is_multiple_of(2) {
            true => 850,
            false => seed % 40,
        };
        for nth in 0..count {
            let at = NOW.real - 100_000_000 + nth as Millis * 60_000;
            chat.makes_a_step(at, nth as u64);
        }
        (chat.floor, chat.waits) = (chat.head, waits);
        chat
    }

    /// `chance` decides what became of the cache.
    fn makes_a_step(&mut self, at: Millis, chance: u64) {
        let verdicts = ["stable", "stable", "warning", "stable", "bust", "full_bust"];
        let verdict = verdicts[(chance % 6) as usize];
        self.head += 1;
        let after = self.steps.last().map_or(at, |last| at.max(last.at + 1));
        self.steps.push(Step {
            id: format!("s{}", self.steps.len()),
            at: after,
            changed: self.head,
            new: chance % 90 + 1,
            read: chance % 700,
            verdict,
            view: (verdict != "stable" && chance % 5 < 2).then_some(chance % 60 + 1),
        });
        self.tokens += chance % 50 + 1;
        self.sizes.insert(self.tokens);
        self.waits = false;
    }

    /// Something about an older step is known only now, so the feed has it once more.
    fn learns_of_a_step(&mut self, chance: u64) {
        let last = self.steps.len().min(30) as u64;
        // The newest one would change what fills the context.
        let Some(back) = (last > 1).then(|| chance % (last - 1) + 1) else {
            return;
        };
        self.head += 1;
        let at = self.steps.len() - 1 - back as usize;
        (self.steps[at].changed, self.steps[at].new) = (self.head, 100 + chance % 90);
    }

    fn row(step: &Step, samples: &Samples, session: &Value) -> Value {
        let mut row = samples.step.clone();
        row["step_ref"] = json!(step.id);
        row["occurred_at_ms"] = json!(step.at);
        row["input"] = json!(step.new);
        row["cache_read"] = json!(step.read);
        row["prompt"] = json!(step.new + step.read);
        row["verdict"] = json!(step.verdict);
        (row["harness"], row["session"]) = (session["harness"].clone(), session["session"].clone());
        let row_of = row.as_object_mut().expect("an object");
        match step.view {
            Some(view) => {
                row_of.insert("cause".to_owned(), json!("view_changed"));
                row_of.insert("view_version".to_owned(), json!(view));
            }
            None => drop(row_of.remove("cause")),
        }
        row
    }

    fn older(&self, params: &Value, samples: &Samples) -> Value {
        let end = match params["before_cursor"].as_u64() {
            Some(number) => number as usize - 1,
            None => self.steps.len(),
        };
        let most = params["limit"].as_u64().unwrap_or(200) as usize;
        let start = end.saturating_sub(most);
        let rows = self.steps[start..end].iter().zip(start + 1..);
        let rows = rows.map(|(step, number)| {
            let mut row = Self::row(step, samples, params);
            row["cursor"] = json!(number);
            row
        });
        json!({"result": {"harness": params["harness"], "session": params["session"], "earlier_steps": start > 0,
            "undated_steps": 0, "steps": rows.collect::<Vec<_>>()}})
    }

    fn feed(&self, params: &Value, samples: &Samples) -> Value {
        let after = params["after"].as_str().map(|after| after[1..].parse());
        let after = after.map_or(self.floor, |after| after.expect("its own cursor"));
        let mut news: Vec<&Step> = self
            .steps
            .iter()
            .filter(|its| its.changed > after)
            .collect();
        news.sort_by_key(|its| its.changed);
        // A page is short, so that there's often another one.
        let page = &news[..news.len().min(5)];
        let next = (news.len() > page.len()).then(|| page[page.len() - 1].changed);
        let rows = page.iter().map(|step| {
            let mut row = Self::row(step, samples, params);
            row["cursor"] = json!(format!("c{}", step.changed));
            row
        });
        json!({"result": {"rows": rows.collect::<Vec<_>>(), "next": next.map(|at| format!("c{at}")),
            "through": format!("c{}", self.head)}})
    }

    fn section(&self, params: &Value, samples: &Samples) -> Said {
        if params["section"] == "summarizer" {
            let mut answer = samples.summary.clone();
            let its = &mut answer["result"]["row"]["summarizer"];
            its["unsummarized_messages"] = json!(self.summarized);
            return Said::Body(answer.to_string().into());
        }
        if self.waits {
            return waits();
        }
        let version = format!("v{}", self.tokens);
        if params["if_version"] == json!(version) {
            let same = json!({"result": {"state": "unchanged", "version": version}});
            return Said::Body(same.to_string().into());
        }
        let mut answer = samples.breakdown.clone();
        answer["result"]["version"] = json!(version);
        answer["result"]["row"]["total"]["tokens"] = json!(self.tokens);
        Said::Body(answer.to_string().into())
    }

    fn why(&self, params: &Value, samples: &Samples) -> Said {
        if self.waits {
            return waits();
        }
        let views = params["views"].as_array().expect("a list");
        let decisions = views.iter().map(|view| {
            let mut reason = samples.reason.clone();
            reason["view_version"] = view.clone();
            reason
        });
        let decisions: Vec<_> = decisions.collect();
        let answer = json!({"result": {"state": "ready", "decisions": decisions, "missing": []}});
        Said::Body(answer.to_string().into())
    }
}

fn waits() -> Said {
    let error = sample(WAITING)["response"]["error"].take();
    assert_eq!(error["code"], "store_unavailable");
    Said::RefusedWith {
        code: "store_unavailable",
        detail: Some(error["detail"].to_string().into()),
        message: error["message"].as_str().map(str::to_owned),
    }
}

/// The computers with their chats. A chat is there from the moment on at which somebody asks for it.
struct Computers {
    samples: Arc<Samples>,
    now: Millis,
    chats: BTreeMap<(ComputerKey, String), Chat>,
    reached: Arc<Reached>,
}

impl Computers {
    fn new(samples: &Arc<Samples>, reached: &Arc<Reached>) -> Self {
        Self {
            samples: samples.clone(),
            now: NOW.real,
            chats: BTreeMap::new(),
            reached: reached.clone(),
        }
    }

    fn chat(&mut self, computer: &ComputerKey, session: &str) -> &mut Chat {
        let its = (computer.clone(), session.to_owned());
        let its = self.chats.entry(its);
        its.or_insert_with(|| Chat::of(computer, session))
    }

    fn known_chat(&self, computer: &ComputerKey, session: &str) -> Chat {
        let its = self.chats.get(&(computer.clone(), session.to_owned()));
        its.cloned().unwrap_or_else(|| Chat::of(computer, session))
    }

    fn is_right_tab(&self, tab: &ContextTab, chat: &Chat) -> Result<(), String> {
        let ContextTab {
            steps,
            facts,
            heard_at,
            ..
        } = tab;
        if (facts.steps, *heard_at) != (StepsStand::Current, None) {
            return Err(format!("the steps are {:?}, {heard_at:?}", facts.steps));
        }
        if steps.iter().any(|piece| piece.steps.is_empty()) {
            return Err("a piece is empty".to_owned());
        }
        let rows: Vec<&StepRow> = steps.iter().flat_map(|piece| &piece.steps).collect();
        let whole = facts.whole_down_to.as_ref();
        let whole = whole.map_or(rows.len(), |key| {
            let at = rows.iter().position(|row| row.key == *key);
            at.map_or(0, |at| at + 1)
        });
        let mut there = chat.steps.iter().rev();
        for (nth, row) in rows.iter().enumerate() {
            // Down to that row nothing is missing. Below it, others can be between them.
            let step = match nth < whole {
                true => there.next(),
                false => there.find(|step| *step.id == *row.key.0),
            };
            let step = step.ok_or_else(|| format!("{} isn't there", row.key.0))?;
            let count = |tokens: Option<phone_context::Tokens>| tokens.map(|its| its.count);
            let has_reason = step.view.is_some() && !chat.waits;
            let is_it = (*step.id == *row.key.0)
                && (step.at, Some(step.new), Some(step.read))
                    == (row.at, count(row.new), count(row.read))
                && row.is_bust == step.verdict.ends_with("bust")
                && row.rebuilt.is_some() == has_reason;
            if !is_it {
                return Err(format!("{row:?} isn't {step:?}"));
            }
        }
        let (count, all) = (rows.len(), chat.steps.len());
        let is_whole = count == all;
        let is_said = match facts.older {
            Older::Nothing => is_whole,
            Older::Exist | Older::NotLoaded => !is_whole,
            _ => false,
        };
        if !is_said || count < all.min(200) || facts.cache.steps as usize != count {
            return Err(format!(
                "{count} of {all} steps, and older {:?}",
                facts.older
            ));
        }
        let is_filled = match &facts.fills {
            Fills::StartsWithNextMessage => chat.waits,
            Fills::Measured(its) => {
                !chat.waits && its.total.map(|its| its.count) == Some(chat.tokens)
            }
            _ => false,
        };
        if !is_filled || facts.fills_failed {
            let fills = &facts.fills;
            let (waits, tokens) = (chat.waits, chat.tokens);
            return Err(format!("{fills:?}, and it waits: {waits}, with {tokens}"));
        }
        let waiting = facts.summary.as_ref().and_then(|its| its.waiting);
        if waiting != Some(chat.summarized) {
            return Err(format!("{waiting:?} messages, and not {}", chat.summarized));
        }
        is_reached(&self.reached.right_tabs);
        if count > 200 {
            is_reached(&self.reached.older_pages);
        }
        if count > 700 && is_whole {
            is_reached(&self.reached.whole_chats);
        }
        if chat.waits {
            is_reached(&self.reached.waiting_chats);
        }
        Ok(())
    }

    /// The panel has one reading, so it may be an older one, but never one that the computer hasn't given.
    fn is_right_panel(&self, fills: &PanelFills, chat: &Chat) -> Result<(), String> {
        let is_right = match fills {
            PanelFills::Bar(bar) => {
                let total = bar.total.map(|its| its.count);
                total.is_some_and(|its| chat.sizes.contains(&its))
            }
            PanelFills::StartsWithNextMessage => chat.has_waited,
            PanelFills::NotRead => return Ok(()),
            _ => false,
        };
        if !is_right {
            return Err(format!("the panel shows {fills:?}"));
        }
        is_reached(&self.reached.right_panels);
        Ok(())
    }
}

fn portrait(fonso: &FonsoId) -> Portrait {
    Portrait {
        of: Whose::Fonso(fonso.clone()),
        size: PortraitSize::Head,
    }
}

impl Toy for Computers {
    type Feature = Context;

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenContext> {
        // Whoever goes back to the first step stays on the page for a while.
        if !dice.once_in(3) {
            return None;
        }
        let fonso = dice.one_of(&facts.fonsos)?.id.clone();
        let view = match dice.once_in(4) {
            true => ContextView::Panel,
            false => ContextView::Tab,
        };
        Some(OpenContext { fonso, view })
    }

    fn does(&mut self, page: &ContextPage, dice: &mut Dice) -> Option<OnContext> {
        let ContextShown::Tab(tab) = &page.shown else {
            return None;
        };
        let has_older = matches!(tab.facts.older, Older::Exist | Older::NotLoaded);
        match dice.below(9) {
            0 => Some(OnContext::Pulled),
            1..=7 if has_older => Some(OnContext::NearTheEnd),
            _ => None,
        }
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let its = params.get("session").filter(|its| its.is_object());
        let session = its.unwrap_or(&params)["session"].as_str();
        let session = session.expect("a chat").to_owned();
        if let Some(its) = its {
            let runner = match its["harness"] == "broca" {
                true => "broca",
                false => "a runner",
            };
            assert_eq!(its["runner"], runner);
        }
        let samples = self.samples.clone();
        let chat = self.chat(computer, &session);
        let answer = match call.operation {
            SNAPSHOT => {
                assert_eq!(params, json!({"harness": "pi", "session": "quiet"}));
                let cases = sample!("usage-steps-context-v1/cases");
                cases[5]["reply"].clone()
            }
            OLDER => chat.older(&params, &samples),
            STEPS => chat.feed(&params, &samples),
            SECTION => return chat.section(&params, &samples),
            WHY => return chat.why(&params, &samples),
            "agent.session_for_harness" => json!({"result": {"runner": "a runner"}}),
            other => panic!("nobody asks {other}"),
        };
        Said::Body(answer.to_string().into())
    }

    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let samples = self.samples.clone();
        let said = if call.operation == STEPS_WATCH {
            let session = params["session"].as_str().expect("a chat");
            json!({"through": format!("c{}", self.chat(computer, session).head)})
        } else {
            let its = &params["sessions"][0];
            let session = its["session"].as_str().expect("a chat");
            let chat = self.chat(computer, session);
            let mut notice = samples.notice.clone();
            notice["cursor"] = json!(format!("{}:{}", chat.tokens, chat.summarized));
            notice["sessions"] = json!([its]);
            notice
        };
        Some(said.to_string().into())
    }

    fn changes(&mut self, _: &ComputerKey, _: &Call) -> Said {
        Said::Refused("nothing_is_changed_here")
    }

    fn moves(&mut self, dice: &mut Dice) {
        let chance = dice.number() % 100_000;
        let (which, now) = (dice.below(self.chats.len() + 1), self.now);
        let Some(chat) = self.chats.values_mut().nth(which) else {
            return;
        };
        match dice.below(6) {
            0..=2 => chat.makes_a_step(now, chance),
            3 | 4 => chat.learns_of_a_step(chance),
            _ => chat.summarized += 1,
        }
    }

    fn holds(&self, page: Option<&ContextPage>, facts: &Facts) -> Result<(), String> {
        let Some(page) = page else { return Ok(()) };
        // A piece that is copied with each step has to stay small.
        if let ContextShown::Tab(tab) = &page.shown
            && tab.steps.iter().any(|piece| piece.steps.len() > 200)
        {
            return Err("a piece is too long".to_owned());
        }
        match page.on.is_some() == chat_of(facts, &page.fonso.id).is_some() {
            true => Ok(()),
            false => Err("the page names another place than the facts".to_owned()),
        }
    }

    fn is_right(
        &self,
        what: &OpenContext,
        page: &ContextPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let known = facts.fonso(&what.fonso).ok_or("nobody knows the Fonso")?;
        let face = facts.face(&portrait(&what.fonso));
        if (&page.fonso.name, &page.fonso.face) != (&known.name, &face) {
            return Err(format!("{:?} isn't {known:?} with {face:?}", page.fonso));
        }
        let Some((computer, session)) = chat_of(facts, &what.fonso) else {
            return Ok(());
        };
        let on = page.on.as_ref().map(|on| (&on.name, on.reach));
        if on != Some((&computer.name, computer.reach)) || page.is_starting {
            return Err(format!("the chat is on {:?}", page.on));
        }
        let chat = self.known_chat(&computer.key, session);
        match &page.shown {
            ContextShown::Tab(tab) if what.view == ContextView::Tab => {
                self.is_right_tab(tab, &chat)
            }
            ContextShown::Panel(fills) if what.view == ContextView::Panel => {
                self.is_right_panel(fills, &chat)
            }
            _ => Err("it shows the other view".to_owned()),
        }
    }
}

/// Where the chat of a Fonso is, if its computer is paired.
fn chat_of<'a>(facts: &'a Facts, fonso: &FonsoId) -> Option<(&'a Computer, &'a str)> {
    let ChatOf::At {
        computer, session, ..
    } = &facts.fonso(fonso)?.chat
    else {
        return None;
    };
    Some((facts.computer_with_key(computer)?, session))
}

fn lives(seeds: std::ops::Range<u64>) -> [usize; 5] {
    let (samples, reached) = (Arc::new(Samples::new()), Arc::<Reached>::default());
    run(|_| Computers::new(&samples, &reached), seeds);
    let counts = [
        &reached.right_tabs,
        &reached.older_pages,
        &reached.whole_chats,
        &reached.waiting_chats,
        &reached.right_panels,
    ];
    counts.map(|count| count.load(Ordering::Relaxed))
}

#[test]
fn the_context_keeps_every_promise() {
    let counts = lives(0..1_000);
    println!("tabs, older pages, whole chats, waiting chats, panels: {counts:?}");
    assert!(counts[0] > 300, "{counts:?}");
    assert!(counts.iter().all(|count| *count > 10), "{counts:?}");
}

#[test]
#[ignore = "it takes minutes"]
fn the_context_does_so_in_many_lives() {
    let counts = lives(0..20_000);
    println!("tabs, older pages, whole chats, waiting chats, panels: {counts:?}");
}

// By hand

/// Fay has a chat on the first computer.
fn fay(computers: &[Computer], session: &str) -> Facts {
    let fay = Fonso {
        chat: ChatOf::At {
            computer: computers[0].key.clone(),
            harness: "pi".to_owned(),
            session: session.to_owned(),
        },
        ..fonso("fay", "Fay", Some(computers[0].id))
    };
    Facts {
        fonsos: [fay].into(),
        ..facts(computers)
    }
}

/// A phone beside computers that answer at once, and the operations that it asks for.
struct Beside {
    phone: Phone<Context>,
    computers: Computers,
    /// What the computers refuse, although they have it.
    refuses: Vec<&'static str>,
    asked: Vec<&'static str>,
}

impl Beside {
    fn new(facts: Facts, view: ContextView) -> Self {
        Self::with_samples(facts, view, Samples::new())
    }

    fn with_samples(facts: Facts, view: ContextView, samples: Samples) -> Self {
        let samples = Arc::new(samples);
        let mut beside = Self {
            phone: Phone::new(Context::new(Random::system()), facts),
            computers: Computers::new(&samples, &Arc::default()),
            refuses: Vec::new(),
            asked: Vec::new(),
        };
        let fonso = FonsoId::from("fay");
        beside.hears(Event::Opened(PAGE, OpenContext { fonso, view }));
        beside
    }

    fn hears(&mut self, event: Event<OpenContext, OnContext>) {
        let mut events = std::collections::VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            for order in self.phone.hears(event) {
                match order {
                    Order::Ask {
                        number,
                        session,
                        call,
                        ..
                    } => {
                        self.asked.push(call.operation);
                        let key = self.phone.facts.computer_in(session).expect("a session");
                        let refused = |code: &str, detail| {
                            Err(Failure::Refused {
                                code: code.to_owned(),
                                detail,
                                message: None,
                            })
                        };
                        let result = match self.computers.answers(&key.key, &call) {
                            _ if self.refuses.contains(&call.operation) => {
                                refused("fed_not_exposed", None)
                            }
                            Said::Body(body) => Ok(body),
                            Said::Refused(code) => refused(code, None),
                            Said::RefusedWith { code, detail, .. } => refused(code, detail),
                        };
                        events.push_back(Event::Answered(number, result));
                    }
                    Order::Watch { number, call, .. } => {
                        self.asked.push(call.operation);
                        events.push_back(Event::WatchStands(number));
                    }
                    _ => {}
                }
            }
        }
    }

    fn learns(&mut self, facts: Facts) {
        self.phone.facts = Arc::new(facts);
        self.hears(Event::Facts);
    }

    fn tab(&self) -> &ContextTab {
        match &self.phone.page().shown {
            ContextShown::Tab(tab) => tab,
            ContextShown::Panel(_) => panic!("it's the panel"),
        }
    }

    /// The first chat of this computer that is a long one, or a short one.
    fn session_of(length: usize) -> String {
        let mut names = (0..).map(|nth| format!("ses-{nth}"));
        let is_it = |name: &String| {
            let chat = Chat::of(&key(1), name);
            !chat.waits && (chat.steps.len() > 800) == (length > 800) && !chat.steps.is_empty()
        };
        names.find(is_it).expect("there is one")
    }
}

#[test]
fn context_summarizer_uses_the_second_reasons_advice_and_keeps_the_original_for_copying() {
    let response = sample!("mc-app-read-summarizer-cause-v3/paused.session-data.reply");
    let response = response["response"].clone();
    let original = response["result"]["row"]["summarizer"]["cause"]["message"]
        .as_str()
        .unwrap();
    let show = |summary| {
        Beside::with_samples(
            fay(&[computer(1, "studio", Some(1))], &Beside::session_of(10)),
            ContextView::Tab,
            Samples {
                summary,
                ..Samples::new()
            },
        )
    };
    let page = show(response.clone());
    let trouble = page
        .tab()
        .summary_trouble
        .as_ref()
        .expect("a known first cause");
    assert!(format!("{:?}", trouble.says).contains("No AI model can summarize this chat"));
    assert!(format!("{:?}", trouble.reason).contains("You haven’t allowed the key"));
    assert!(format!("{:?}", trouble.help).contains("If you want that, allow it"));
    assert!(trouble.details.as_deref().unwrap().contains(original));

    let mut unknown = response.clone();
    let cause = &mut unknown["result"]["row"]["summarizer"]["cause"];
    cause["causes"][0]["code"] = json!("a_reason_from_a_newer_computer");
    let mut old = response.clone();
    old["result"]["row"]["summarizer"]["cause"]
        .as_object_mut()
        .unwrap()
        .remove("causes");
    for fallback in [unknown, old] {
        let page = show(fallback);
        assert!(page.tab().summary_trouble.is_none());
        assert_eq!(
            page.tab()
                .facts
                .summary
                .as_ref()
                .unwrap()
                .message
                .as_deref(),
            Some(original)
        );
    }
}

/// A slow phone gets a page for each step. So a page may not cost more the longer the chat is.
#[test]
fn a_new_step_copies_one_piece_of_a_long_list() {
    let session = Beside::session_of(850);
    let mut beside = Beside::new(
        fay(&[computer(1, "studio", Some(1))], &session),
        ContextView::Tab,
    );
    beside.hears(Event::Input(PAGE, OnContext::NearTheEnd));
    beside.hears(Event::Input(PAGE, OnContext::NearTheEnd));
    let before = beside.tab().steps.clone();
    let count = |steps: &[Arc<_>]| steps.len();
    assert_eq!(beside.tab().facts.older, Older::Nothing);
    assert!(count(&before) >= 5);

    let now = later(10_000);
    beside.phone.now = now;
    let chat = beside.computers.chat(&key(1), &session);
    chat.makes_a_step(now.real, 0);
    let through = json!({"through": format!("c{}", chat.head)}).to_string();
    // The watch of the steps is the first thing that was ordered.
    let watch = phone_feature::Number(1);
    beside.hears(Event::Frame(watch, through.into()));
    let after = &beside.tab().steps;
    let known: Vec<_> = before.iter().map(Arc::as_ptr).collect();
    let others = after
        .iter()
        .filter(|its| !known.contains(&Arc::as_ptr(its)));
    assert_eq!(others.count(), 1);
    assert_eq!(beside.tab().facts.cache.steps, 851);
}

/// Its Magic Context starts a little later than its Spending Tracker, and refuses until then. The rules believe a refusal until the next
/// session, and that can be days away.
#[test]
fn what_a_computer_refuses_while_it_starts_is_asked_for_again_when_it_offers_it() {
    let all = || {
        OPERATIONS
            .iter()
            .map(|(service, operation, _)| (*service, *operation))
    };
    let only = |service: &'static str| all().filter(move |its| its.0 == service);
    let studio = |offers| Computer {
        offers,
        ..computer(1, "studio", Some(1))
    };
    let session = Beside::session_of(10);
    for view in [ContextView::Tab, ContextView::Panel] {
        // Nothing is asked before the computer has said anything.
        let mut beside = Beside::new(fay(&[studio(Offers::default())], &session), view);
        assert!(beside.asked.is_empty() && beside.phone.page().is_starting);

        beside.refuses = vec![SECTION, WHY];
        let some = Offers::new(only(ASTROCYTE), false);
        beside.learns(fay(&[studio(some)], &session));
        assert!(beside.asked.contains(&SECTION));
        assert!(beside.phone.page().is_starting);

        beside.refuses.clear();
        beside.asked.clear();
        beside.learns(fay(&[studio(Offers::new(all(), true))], &session));
        let is_filled = match &beside.phone.page().shown {
            ContextShown::Tab(tab) => matches!(tab.facts.fills, Fills::Measured(_)),
            ContextShown::Panel(fills) => matches!(**fills, PanelFills::Bar(_)),
        };
        assert!(is_filled && !beside.phone.page().is_starting);

        // From now on nothing was refused, so another list of the same computer changes nothing.
        beside.asked.clear();
        let fewer = Offers::new(only(MAGIC_CONTEXT).chain(only(ASTROCYTE)), true);
        beside.learns(fay(&[studio(fewer)], &session));
        assert!(beside.asked.is_empty(), "{:?}", beside.asked);
    }
}

#[test]
fn context_requires_the_tracker_word_and_the_phone_offer() {
    for word in [false, true] {
        for exposed in [false, true] {
            let mut studio = computer(1, "studio", Some(1));
            studio.extras.usage_steps_summary = word;
            studio.offers = Offers::new(
                OPERATIONS.iter().filter_map(|&(service, operation, _)| {
                    (exposed || operation != SNAPSHOT).then_some((service, operation))
                }),
                true,
            );
            let beside = Beside::new(fay(&[studio], "quiet"), ContextView::Tab);
            let tracker: Vec<_> = beside
                .asked
                .into_iter()
                .filter(|op| [STEPS_WATCH, SNAPSHOT, OLDER, STEPS].contains(op))
                .collect();
            if word && exposed {
                assert_eq!(tracker, [STEPS_WATCH, SNAPSHOT]);
            } else {
                assert!(
                    tracker.starts_with(&[STEPS_WATCH, OLDER, STEPS]),
                    "{tracker:?}"
                );
                assert!(!tracker.contains(&SNAPSHOT));
            }
        }
    }
}

/// Something lies over the tab, and the Fonso begins another chat meanwhile. The rules say nothing of a tab that nobody sees.
#[test]
fn a_covered_tab_never_shows_the_steps_of_another_chat() {
    let computers = [computer(1, "studio", Some(1))];
    let mut beside = Beside::new(fay(&computers, &Beside::session_of(10)), ContextView::Tab);
    assert!(!beside.tab().steps.is_empty());
    let covered = |session: &str| Facts {
        on_top: None,
        ..fay(&computers, session)
    };
    beside.learns(covered(&Beside::session_of(10)));
    assert!(!beside.tab().steps.is_empty(), "it's still the same chat");
    beside.learns(covered("another"));
    assert!(beside.tab().steps.is_empty());
}

/// It has one reading, and that was one of another chat.
#[test]
fn an_open_panel_follows_its_fonso() {
    let first = Beside::session_of(10);
    let two = [
        computer(1, "studio", Some(1)),
        computer(2, "attic", Some(2)),
    ];
    let mut beside = Beside::new(fay(&two, &first), ContextView::Panel);
    let shown = |beside: &Beside| match &beside.phone.page().shown {
        ContextShown::Panel(fills) => (**fills).clone(),
        ContextShown::Tab(_) => panic!("it's the tab"),
    };
    let before = shown(&beside);
    let attic = [two[1].clone(), two[0].clone()];
    let second = (0..).map(|nth| format!("other-{nth}"));
    let mut second = second.filter(|name| !Chat::of(&key(2), name).waits);
    beside.learns(fay(&attic, &second.next().expect("a chat")));
    let after = shown(&beside);
    assert!(matches!(after, PanelFills::Bar(_)) && after != before);
    assert_eq!(
        beside.phone.page().on.as_ref().map(|on| &*on.name.name),
        Some("attic")
    );
}

#[test]
fn a_page_that_closes_gives_up_everything_and_asks_nothing() {
    let facts_of = |session: Option<u64>| fay(&[computer(1, "studio", session)], "s1");
    for view in [ContextView::Tab, ContextView::Panel] {
        let mut phone = Phone::new(Context::new(Random::system()), facts_of(Some(1)));
        let fonso = FonsoId::from("fay");
        let asked = phone.hears(Event::Opened(PAGE, OpenContext { fonso, view }));
        let is_open = |order: &&Order<OpenContext, ContextPage>| {
            matches!(order, Order::Ask { .. } | Order::Watch { .. })
        };
        let open = asked.iter().filter(is_open).count();
        assert!(open > 0);
        // A new session has begun at the same moment.
        phone.facts = Arc::new(facts_of(Some(2)));
        let orders = phone.hears(Event::Closed(PAGE));
        assert_eq!(orders.iter().filter(is_open).count(), 0);
        let forgotten = orders.iter().filter(|its| matches!(its, Order::Forget(_)));
        assert_eq!(forgotten.count(), open);
        assert_eq!(phone.feature.wake_at(), None);
    }
}
