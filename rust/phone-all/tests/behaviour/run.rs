//! The picture of a run in the toy world, with the runs that were recorded.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock};

use phone_all::{OnRun, OpenRun, Run, RunPage, RunsOn, StartedBy};
use phone_feature::causes::KnownNames;
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, ComputerKey, Event, Facts, Failure, Feature, Now, Number, Offers, Order, Random,
};
use phone_run::{Event as Its, Order as Wants, Over, Run as Rules, Shown, Stands};
use serde_json::{Value, json};

use crate::by_hand::studio;

macro_rules! sample {
    ($name:literal) => {
        include_str!(concat!("../../../phone-run/fixtures/", $name, ".json"))
    };
}

const CAMPAIGN: &str = "ct_wg_campaign";
const CONSULT: &str = "ct_wg_live";
const WATCHED: &str = "ct_watch";
/// It has more than a thousand steps, so a notice only names it.
const LARGE: &str = "ct_wg_truncated_group";

const GRAPH: &str = "work.graph";
const WATCH: &str = "work.graph_watch";

/// Every state in which a run was recorded, in some order.
static RUNS: LazyLock<BTreeMap<&str, Vec<Value>>> = LazyLock::new(|| {
    let read = |text: &str| serde_json::from_str::<Value>(text).expect("a sample is JSON");
    let answer = |text| read(text)["reply"]["result"].take();
    let mut watched = read(sample!("app-read-watch-v1/work.graph_watch-snapshot"));
    let campaign = [
        sample!("work-graph-v1/campaign-slices-masons"),
        sample!("work-graph-v1/paused-campaign-hold"),
        sample!("work-graph-v1/paused-campaign"),
        sample!("work-graph-v1/run-state-answer"),
        sample!("work-graph-v1/run-state-research"),
        sample!("work-graph-v1/run-state-running"),
    ];
    let consult = [
        sample!("work-graph-v1/live-consult"),
        sample!("work-graph-v1/paused-consult-hold"),
    ];
    let large = sample!("work-graph-v1/truncated-round-group");
    BTreeMap::from([
        (CAMPAIGN, campaign.map(answer).to_vec()),
        (CONSULT, consult.map(answer).to_vec()),
        (
            WATCHED,
            vec![watched["read"].take(), watched["changedRead"].take()],
        ),
        (LARGE, vec![answer(large)]),
    ])
});

/// How a run stands on one computer.
struct Stood {
    /// Which of the recorded states it's in. `None` when the computer has no record of it any more.
    at: Option<usize>,
    /// Its answer, and that as a notice.
    texts: Option<(String, String)>,
}

/// What the computers have: their runs.
struct Runs {
    there: BTreeMap<(ComputerKey, &'static str), Stood>,
    ids: Vec<&'static str>,
    /// Every run is too large for a notice.
    only_hints: bool,
    opened: Option<OpenRun>,
    /// The size of the text that the page was told of last. A new core only hears that of the opening again.
    text: Cell<u16>,
}

/// The same run is on every computer under the same id, and its title says which one this is.
fn graph(computer: &ComputerKey, run: &str, at: usize) -> Value {
    let mut graph = RUNS[run][at].clone();
    let title = graph["title"].as_str().expect("a title");
    graph["title"] = format!("{title}{}", mark(computer)).into();
    graph
}

fn mark(computer: &ComputerKey) -> String {
    format!(" on {}", &computer.as_str()[60..])
}

impl Runs {
    fn new(dice: &mut Dice) -> Self {
        // It takes a hundred times as long to read as the others.
        let has_large = dice.once_in(40);
        let ids = [CAMPAIGN, CONSULT, WATCHED].into_iter();
        let ids: Vec<_> = ids.chain(has_large.then_some(LARGE)).collect();
        let mut runs = Self {
            there: BTreeMap::new(),
            ids: ids.clone(),
            only_hints: dice.once_in(3),
            opened: None,
            text: Cell::new(100),
        };
        for computer in 1..=3 {
            for id in &ids {
                let computer = ComputerKey::from(format!("{computer:064x}"));
                let at = (!dice.once_in(8)).then(|| dice.below(RUNS[id].len()));
                runs.is(computer, id, at);
            }
        }
        runs
    }

    fn is(&mut self, computer: ComputerKey, id: &'static str, at: Option<usize>) {
        let texts = at.map(|at| {
            let graph = graph(&computer, id, at);
            let answer = json!({ "result": graph }).to_string();
            // A computer names an answer by the sum of its bytes. Any name does that is another one for another answer: then the
            // page reads once more than it had to, because it counts the bytes itself.
            let digest = &graph["version"];
            let notice = match self.only_hints || id == LARGE {
                true => json!({"frame": "hint", "digest": digest}),
                false => json!({"frame": "snapshot", "digest": digest, "body": graph}),
            };
            (answer, notice.to_string())
        });
        self.there.insert((computer, id), Stood { at, texts });
    }

    fn asked(&self, computer: &ComputerKey, call: &Call) -> &Stood {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let id = params["id"].as_str().expect("it names a run");
        assert_eq!(
            params,
            json!({ "id": id }),
            "the computers refuse any other member"
        );
        let mut there = self.there.iter();
        let its = there.find(|((key, run), _)| key == computer && *run == id);
        its.expect("a run that was opened").1
    }
}

/// The page of this answer, as the rules make it without a core, and without the words for why a step has failed.
fn expected(answer: &str, text: u16) -> Arc<Shown> {
    let mut rules = Rules::new("any");
    rules.handle(Its::TextSize(text), 0);
    rules.handle(Its::SessionUp, 0);
    let orders = rules.handle(Its::InFront(true), 0);
    let [Wants::Watch { number, .. }] = orders[..] else {
        panic!("{orders:?}");
    };
    let body = format!(r#"{{"frame":"snapshot","digest":"any","body":{answer}}}"#).into();
    rules.handle(Its::Notice { number, body }, 0);
    rules.page().shown.expect("a recorded run can be read")
}

/// Who and what stands on the page beside the run, by the facts of this moment.
fn beside(what: &OpenRun, facts: &Facts) -> (Option<RunsOn>, Option<StartedBy>) {
    let computer = facts.computer_with_key(&what.computer);
    let computer = computer.map(|its| RunsOn {
        name: its.name.clone(),
        reach: its.reach,
    });
    let by = what.fonso.as_ref().and_then(|id| facts.fonso(id));
    let by = by.map(|its| StartedBy {
        id: its.id.clone(),
        name: its.name.clone(),
        face: its.face.clone(),
    });
    (computer, by)
}

impl Toy for Runs {
    type Feature = Run;

    fn begins(&self, random: Random) -> Run {
        // The screen opens its page once more with what it had, and the size is a part of that.
        let text = self.opened.as_ref().map(|what| what.text);
        self.text.set(text.unwrap_or(100));
        Run::new(random)
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenRun> {
        let computer = dice.one_of(&facts.computers)?.key.clone();
        let run = (*dice.one_of(&self.ids)?).into();
        // Not every place that opens the page knows the Fonso.
        let is_known = dice.once_in(2);
        let fonso = dice.one_of(&facts.fonsos).filter(|_| is_known);
        let what = OpenRun {
            computer,
            run,
            fonso: fonso.map(|its| its.id.clone()),
            text: *dice.one_of(&[100, 130, 200])?,
        };
        self.text.set(what.text);
        self.opened = Some(what.clone());
        Some(what)
    }

    fn does(&mut self, _: &RunPage, dice: &mut Dice) -> Option<OnRun> {
        Some(match dice.below(4) {
            0 => {
                let text = *dice.one_of(&[100, 115, 160])?;
                self.text.set(text);
                OnRun::TextSize(text)
            }
            finger => OnRun::Finger(finger > 1),
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        assert_eq!(call.operation, GRAPH);
        match &self.asked(computer, call).texts {
            Some((answer, _)) => Said::Body(answer.clone().into()),
            None => Said::RefusedWith {
                code: "work_not_found",
                detail: None,
                message: Some("no consult or campaign has that id".to_owned()),
            },
        }
    }

    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        assert_eq!(call.operation, WATCH);
        Some(match &self.asked(computer, call).texts {
            Some((_, notice)) => notice.clone().into(),
            // Something has changed, and the next question brings out what it is.
            None => br#"{"frame":"hint"}"#.to_vec(),
        })
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        panic!("this page changes nothing, and here comes {call:?}");
    }

    fn moves(&mut self, dice: &mut Dice) {
        let at = dice.below(self.there.len());
        let (computer, id) = self.there.keys().nth(at).expect("one of them").clone();
        // What is gone doesn't come back.
        if self.there[&(computer.clone(), id)].at.is_some() {
            let at = (!dice.once_in(6)).then(|| dice.below(RUNS[id].len()));
            self.is(computer, id, at);
        }
    }

    fn holds(&self, page: Option<&RunPage>, facts: &Facts) -> Result<(), String> {
        let (Some(page), Some(what)) = (page, &self.opened) else {
            return Ok(());
        };
        if let Some(shown) = &page.shown {
            let title = shown.title.as_str();
            let its = &RUNS[&*what.run][0]["title"];
            let is_its =
                title == format!("{}{}", its.as_str().expect("a title"), mark(&what.computer));
            if !is_its {
                return Err(format!("{what:?} is open, and the page has {title}"));
            }
        }
        match (page.computer.clone(), page.by.clone()) == beside(what, facts) {
            true => Ok(()),
            false => Err("the computer or the Fonso aren't as in the facts".to_owned()),
        }
    }

    fn is_right(&self, what: &OpenRun, page: &RunPage, facts: &Facts) -> Result<(), String> {
        if facts.computer_with_key(&what.computer).is_none() {
            return Ok(());
        }
        let mut there = self.there.iter();
        let its = there.find(|((key, run), _)| *key == what.computer && **run == *what.run);
        let stood = its.expect("it was opened").1;
        let Some(at) = stood.at else {
            return match page.stands {
                Stands::Over(Over::NoRecord) => Ok(()),
                other => Err(format!("the run is gone, and the page says {other:?}")),
            };
        };
        if page.stands != Stands::Good {
            return Err(format!(
                "the run is there, and the page says {:?}",
                page.stands
            ));
        }
        let shown = page.shown.as_ref().ok_or("the page is empty")?;
        let graph = graph(&what.computer, &what.run, at);
        // Once by the computer's own words, and once by the whole picture.
        let nodes = graph["nodes"].as_array().expect("steps").iter();
        let nodes: BTreeSet<&str> = nodes.filter_map(|node| node["id"].as_str()).collect();
        let cards: BTreeSet<&str> = shown.picture.cards.iter().map(|card| &*card.id).collect();
        if cards != nodes {
            return Err(format!("{nodes:?} are there, and the page has {cards:?}"));
        }
        // What a listener hears about a failed step is said by the facts of this moment.
        let names = KnownNames::new(facts, &what.computer);
        let expected = expected(&graph.to_string(), self.text.get())
            .with_cause_words(&names.view("prefrontal"), None);
        match **shown == *expected {
            true => Ok(()),
            false => Err(format!("the page has another state than the {at}. one")),
        }
    }
}

#[test]
fn a_run_keeps_every_promise() {
    run(Runs::new, 0..1_000);
}

// What the toy world has no word for: what a computer offers, and what follows from it.

/// The page of a consult on studio, as a core has it.
struct Phone {
    run: Run,
    steady: i64,
    page: RunPage,
    /// What was ordered since somebody looked last, without the pages.
    orders: Vec<Order<OpenRun, RunPage>>,
}

impl Phone {
    fn opens(facts: &Arc<Facts>) -> Self {
        let (computer, by) = (None, None);
        let (stands, shown) = (Stands::NotRefreshed, None);
        let mut phone = Self {
            run: Run::new(Random::system()),
            steady: 1_000,
            page: RunPage {
                computer,
                by,
                stands,
                shown,
            },
            orders: Vec::new(),
        };
        let what = OpenRun {
            computer: "studio".into(),
            run: CONSULT.into(),
            fonso: None,
            text: 100,
        };
        phone.hears(Event::Opened(7, what), facts);
        phone
    }

    fn hears(&mut self, event: Event<OpenRun, OnRun>, facts: &Arc<Facts>) {
        let real = 1_800_000_000_000 + self.steady;
        let steady = self.steady;
        for order in self.run.hears(event, facts, Now { steady, real }) {
            match order {
                Order::Shows(7, page) => self.page = page,
                order => self.orders.push(order),
            }
        }
    }

    /// Lets the time pass until it has ordered something.
    fn waits_for_an_order(&mut self, facts: &Arc<Facts>) {
        for _ in 0..100 {
            if !self.orders.is_empty() {
                return;
            }
            self.steady = self.run.wake_at().expect("it waits for something");
            self.hears(Event::Wakes, facts);
        }
        panic!("it orders nothing");
    }

    /// The number of the only order, and its operation.
    fn ordered(&mut self) -> (Number, &'static str) {
        let its = match &self.orders[..] {
            [Order::Ask { number, call, .. }] | [Order::Watch { number, call, .. }] => {
                (*number, call.operation)
            }
            other => panic!("not one question: {other:?}"),
        };
        self.orders.clear();
        its
    }
}

fn refused(code: &str) -> Failure {
    Failure::Refused {
        code: code.to_owned(),
        detail: None,
        message: None,
    }
}

const PREFRONTAL: &str = "prefrontal";

/// A computer refuses everything while its services start. That mustn't look as if it were too old.
#[test]
fn a_run_waits_until_the_computer_says_what_it_offers() {
    let starting = studio(Offers::default());
    let mut phone = Phone::opens(&starting);
    assert_eq!(phone.orders, []);
    assert_eq!(phone.page.stands, Stands::Good);

    let old = studio(Offers::new([], true));
    phone.hears(Event::Facts, &old);
    let (watch, operation) = phone.ordered();
    assert_eq!(operation, WATCH);
    let not_offered = refused("fed_not_exposed");
    phone.hears(Event::WatchEnded(watch, Err(not_offered.clone())), &old);
    let (question, operation) = phone.ordered();
    assert_eq!(operation, GRAPH);
    phone.hears(Event::Answered(question, Err(not_offered)), &old);
    assert_eq!(phone.page.stands, Stands::Over(Over::NotOffered));
    assert_eq!((&phone.orders[..], phone.run.wake_at()), (&[][..], None));

    // It was updated, and has the question now. The watch comes a moment later.
    let new = studio(Offers::new([(PREFRONTAL, GRAPH)], false));
    phone.hears(Event::Facts, &new);
    assert_eq!(phone.page.stands, Stands::Good);
    assert_eq!(phone.ordered().1, WATCH);
}

/// The way in which a computer without the watch, or whose watch can't be served, is read.
#[test]
fn a_refusal_of_what_is_offered_is_tried_again() {
    let there = studio(Offers::new(
        [(PREFRONTAL, GRAPH), (PREFRONTAL, WATCH)],
        true,
    ));
    let mut phone = Phone::opens(&there);
    let (watch, _) = phone.ordered();
    let unsupported = refused("fed_subscription_unsupported");
    phone.hears(Event::WatchEnded(watch, Err(unsupported)), &there);
    let (question, _) = phone.ordered();
    let answer = Event::Answered(question, Err(refused("fed_mutability_stale")));
    phone.hears(answer, &there);
    assert_eq!(phone.page.stands, Stands::NotRefreshed);
    phone.waits_for_an_order(&there);
    let (question, operation) = phone.ordered();
    assert_eq!(operation, GRAPH);
    let body = json!({ "result": RUNS[CONSULT][0] }).to_string().into();
    phone.hears(Event::Answered(question, Ok(body)), &there);
    assert_eq!(phone.page.stands, Stands::Good);
    let shown = phone.page.shown.clone().expect("the run");

    // What says the same again is no news for the screen: it's still the same piece.
    phone.waits_for_an_order(&there);
    let (question, _) = phone.ordered();
    let body = json!({ "result": RUNS[CONSULT][0] }).to_string().into();
    phone.hears(Event::Answered(question, Ok(body)), &there);
    assert!(Arc::ptr_eq(
        &shown,
        phone.page.shown.as_ref().expect("the run")
    ));
}

/// A service that starts anew takes its watches with it. The page watches again at once and says nothing about it.
#[test]
fn a_watch_that_was_lost_is_opened_again_at_once() {
    let there = studio(Offers::new(
        [(PREFRONTAL, GRAPH), (PREFRONTAL, WATCH)],
        true,
    ));
    let mut phone = Phone::opens(&there);
    let (watch, _) = phone.ordered();
    phone.hears(Event::WatchEnded(watch, Err(Failure::Lost)), &there);
    assert_eq!(phone.page.stands, Stands::Good);
    let (again, operation) = phone.ordered();
    assert_eq!(operation, WATCH);
    assert_ne!(watch, again);

    // The service's own word is heard, too: this run is gone.
    let gone = Event::WatchEnded(again, Err(refused("work_not_found")));
    phone.hears(gone, &there);
    assert_eq!(phone.page.stands, Stands::Over(Over::NoRecord));
    assert_eq!(phone.orders, []);
}
