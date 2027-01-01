//! The histories of the Fonsos: what the toy computers have of them, what the page has to say, and what it costs.
//!
//! A history here is a number of steps, and everything else follows from that: each step begins a piece of work, ends or
//! pauses others, and leaves a line on the timeline. So a page can be compared with what was so after any number of steps.

use std::collections::BTreeSet;

use phone_core::phone_changes::Answer;
use phone_core::phone_details::{
    Doing, First, How, Older, Tab, WholeRequest, WorkKey, WorkKind as Kind, WorkRow,
};
use phone_core::phone_feature::Offers;
use phone_core::{
    Announced, BoardTrouble, Call, DetailsFacts, Kind as Command, Millis, OnDetails, Refusal,
    Report, Signal, View, WorkPart,
};
use serde_json::{Value, json};

use crate::asked::refused;
use crate::computer::{Computer, Service, bytes, params};
use crate::screens::DetailsPage;
use crate::support::{DAY, HOUR, MINUTE, SECOND, START};
use crate::truth::{At, Fonso, Truth};
use crate::world::{Conduct, World, at_rest};

/// How old a page may be that calls itself new: the minute between two readings, what a slow answer takes, and the
/// time that both need over the network.
const OLDEST_NEW: Millis = 130 * SECOND;

/// How a piece of work stands after so many steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum So {
    Running,
    Paused,
    Over,
}

fn how(work: u64, steps: u64) -> So {
    let age = steps - work;
    match work {
        _ if work.is_multiple_of(5) && age < 12 => So::Paused,
        _ if work.is_multiple_of(7) && age < 40 => So::Running,
        _ if age < 3 => So::Running,
        _ => So::Over,
    }
}

fn kind(work: u64) -> &'static str {
    if work.is_multiple_of(2) {
        "mason"
    } else {
        "sidekick"
    }
}

pub fn id_of(fonso: &str, work: u64) -> String {
    // The page of a call takes only such an id for a work: `wi_` and hexadecimal digits.
    let fonso = fonso.strip_prefix("agent_").expect("the id of a Fonso");
    format!("wi_{fonso}{work:08}")
}

fn number_of(row: &WorkRow) -> u64 {
    split(&row.key.id).1
}

/// The Fonso and the number in the id of a work.
fn split(id: &str) -> (String, u64) {
    let id = id.strip_prefix("wi_").expect("one of ours");
    let (fonso, number) = id.split_at(id.len() - 8);
    (format!("agent_{fonso}"), number.parse().expect("a number"))
}

/// Those that stand so, the last one first.
fn all(steps: u64, so: So, only: Option<&str>) -> Vec<u64> {
    let all = (1..=steps).rev().filter(|work| how(*work, steps) == so);
    all.filter(|work| only.is_none_or(|only| kind(*work) == only))
        .collect()
}

fn work(fonso: &str, work: u64, steps: u64, prompt: bool) -> Value {
    let began = START - 1_000 * HOUR + work as i64 * HOUR;
    let so = how(work, steps);
    let mut row = json!({
        "id": id_of(fonso, work), "kind": kind(work), "title": format!("Work {work}"),
        "startedAtMs": began, "model": "anthropic/claude-example-5",
        "status": match so { So::Running => "running", So::Paused => "paused", So::Over => "done" },
    });
    match so {
        So::Running => {}
        So::Paused => row["pausedAtMs"] = (began + MINUTE).into(),
        So::Over => row["endedAtMs"] = (began + MINUTE).into(),
    }
    if prompt {
        row["prompt"] = format!("Please do work {work}, all of it.").into();
    }
    row
}

fn counts(works: &[u64]) -> Value {
    let count = |its: &str| works.iter().filter(|work| kind(**work) == its).count();
    json!({"mason": count("mason"), "sidekick": count("sidekick")})
}

impl Fonso {
    /// What the row of the fleet says of its running work.
    pub fn running_work(&self) -> Value {
        let running = counts(&all(self.steps, So::Running, None));
        json!({
            "masons": running["mason"], "sidekicks": running["sidekick"], "consults": 0, "campaigns": 0,
        })
    }
}

impl Computer {
    /// Answers `agent.details` and `work.row`.
    pub fn history(&self, call: &Call, truth: &Truth) -> Answer {
        let bare = |body: Value| Answer::Body(bytes(&json!({ "result": body })));
        if call.operation == "work.row" {
            let params = params(call, &["id"]);
            let id = params["id"].as_str().expect("a text");
            let (fonso, number) = split(id);
            let Some(its) = its_own(self.at, &fonso, truth) else {
                return refused("not_found");
            };
            return bare(work(&fonso, number, its.steps, true));
        }
        let known = [
            "agentId",
            "limit",
            "kinds",
            "omit",
            "workCursor",
            "asksCursor",
            "timelineCursor",
        ];
        let params = params(call, &known);
        let fonso = params["agentId"].as_str().expect("a Fonso");
        let Some(its) = its_own(self.at, fonso, truth) else {
            return refused("agent_not_found");
        };
        if params.contains_key("omit") && !self.knows_omit {
            return refused("invalid_request");
        }
        let steps = its.steps;
        let limit = params["limit"].as_u64().expect("how many") as usize;
        let only = params.get("kinds").map(|kinds| {
            let [only] = &kinds.as_array().expect("a list")[..] else {
                panic!("one kind or none");
            };
            only.as_str().expect("a text")
        });
        // A cursor names the last row that was given. Another run of the service knows none of the last one's.
        let run = self.run_name();
        let mut below = [u64::MAX; 3];
        for (place, name) in ["workCursor", "asksCursor", "timelineCursor"]
            .iter()
            .enumerate()
        {
            if let Some(cursor) = params.get(*name).and_then(Value::as_str) {
                let last = cursor
                    .strip_prefix(&*run)
                    .and_then(|it| it.strip_prefix('/'));
                let Some(last) = last.and_then(|last| last.parse().ok()) else {
                    return refused("invalid_request");
                };
                below[place] = last;
            }
        }
        let page = |place: usize, is_in: &dyn Fn(u64) -> bool| {
            let mut all = (1..=steps).rev().filter(|step| is_in(*step));
            let mut all = all.by_ref().filter(|step| *step < below[place]);
            let page: Vec<u64> = all.by_ref().take(limit).collect();
            let cursor = all.next().and(page.last());
            (page.clone(), cursor.map(|last| format!("{run}/{last}")))
        };
        let prompt = !params.contains_key("omit");
        let rows = |works: Vec<u64>| -> Vec<Value> {
            (works.into_iter())
                .map(|number| work(fonso, number, steps, prompt))
                .collect()
        };
        let is_wanted = |step: u64| only.is_none_or(|only| kind(step) == only);
        let (works, work_cursor) = page(0, &is_wanted);
        let (asks, asks_cursor) = page(1, &|step| step % 3 == 0);
        let (events, events_cursor) = page(2, &|_| true);
        let asks = asks.into_iter().map(|step| {
            json!({
                "askId": format!("closed_{fonso}_{step}"), "question": format!("Question {step}?"),
                "outcome": "answered", "answer": format!("Answer {step}"),
                "closedAtMs": START - 1_000 * HOUR + step as i64 * HOUR,
            })
        });
        let events = events.into_iter().map(|step| {
            json!({
                "id": format!("tl_{step}"), "kind": "status", "text": format!("Step {step}"),
                "atMs": START - 1_000 * HOUR + step as i64 * HOUR,
            })
        });
        let mut answer = json!({
            "work": rows(works), "closedAsks": asks.collect::<Vec<_>>(),
            "timeline": {"events": events.collect::<Vec<_>>()},
        });
        if let Some(purpose) = truth.asked.purposes.get(fonso) {
            answer["purpose"] = purpose.as_str().into();
        }
        if below[0] == u64::MAX {
            let everything: Vec<u64> = (1..=steps).collect();
            answer["running"] = rows(all(steps, So::Running, only)).into();
            answer["paused"] = rows(all(steps, So::Paused, only)).into();
            answer["runningCounts"] = counts(&all(steps, So::Running, None));
            answer["pausedCounts"] = counts(&all(steps, So::Paused, None));
            answer["workCounts"] = counts(&everything);
        }
        for (name, cursor) in [("workCursor", work_cursor), ("asksCursor", asks_cursor)] {
            if let Some(cursor) = cursor {
                answer[name] = cursor.into();
            }
        }
        if let Some(cursor) = events_cursor {
            answer["timeline"]["nextCursor"] = cursor.into();
        }
        bare(answer)
    }
}

fn its_own<'a>(at: At, fonso: &str, truth: &'a Truth) -> Option<&'a Fonso> {
    truth.fonsos.get(fonso).filter(|its| its.at == at)
}

impl World {
    pub fn show_details(&mut self, id: &str) {
        self.show(View::Details(id.into()));
    }

    pub fn on_details(&mut self, what: OnDetails) {
        if let View::Details(fonso) = &self.view {
            self.command(Command::OnDetails(fonso.clone(), what));
        }
    }

    pub fn details(&self) -> &DetailsPage {
        self.screens.details.as_ref().expect("the page is there")
    }

    fn steps(&mut self, id: &str, more: u64) {
        self.change_truth(|truth| {
            truth.fonsos.get_mut(id).expect("it's there").steps += more;
        });
    }

    /// A page of a history that was drawn. It was so at some moment, not longer ago than it says, and it hides no hole.
    pub fn history_was_so(&self, page: &DetailsPage) {
        let id = page.fonso.as_str();
        let facts = page.facts();
        let rows = |part| {
            let rows = page.work.rows.iter().filter(move |line| line.part == part);
            rows.map(|line| number_of(&line.row)).collect::<Vec<u64>>()
        };
        let (running, paused) = (rows(WorkPart::Running), rows(WorkPart::Paused));
        let others = rows(WorkPart::Other);
        for line in &page.work.rows {
            assert!(split(&line.row.key.id).0 == id, "the work of another Fonso");
        }
        let Some(known) = self.steps_of.get(id) else {
            return assert!(page.work.rows.is_empty());
        };
        if facts.work.list.first == First::Read {
            let only = facts.work.chosen.as_ref().map(|kind| match kind {
                Kind::Mason => "mason",
                _ => "sidekick",
            });
            let latest = self.was_made();
            let from = facts.as_of.unwrap_or(latest - OLDEST_NEW) - 40 * SECOND;
            let ends = known.iter().skip(1).map(|(at, _)| *at).chain([Millis::MAX]);
            let is_so = known.iter().zip(ends).any(|((_, steps), end)| {
                let count = |so| Some(all(*steps, so, only).len() as u32);
                end >= from
                    && running == all(*steps, So::Running, only)
                    && paused == all(*steps, So::Paused, only)
                    && facts.work.running_count == count(So::Running)
                    && facts.work.paused_count == count(So::Paused)
                    && facts.work.active == Some(all(*steps, So::Running, None).len() as u32)
            });
            assert!(is_so, "{id} runs {running:?} {facts:?}, and had {known:?}");
            // Whatever lies between the first and the last one is there.
            let shown: BTreeSet<u64> = running
                .iter()
                .chain(&paused)
                .chain(&others)
                .copied()
                .collect();
            if let (Some(last), Some(first)) = (others.first(), others.last()) {
                let steps = known.last().map_or(0, |(_, steps)| *steps);
                let missing = (*first..=*last).filter(|work| {
                    only.is_none_or(|only| kind(*work) == only)
                        && !shown.contains(work)
                        // One that runs or is paused stands on top, whatever else is there.
                        && how(*work, steps) == So::Over
                });
                assert_eq!(missing.collect::<Vec<_>>(), [0; 0], "{id} hides a hole");
            }
        }
        assert!(others.is_sorted_by(|one, other| one > other), "{others:?}");
        let events: Vec<&str> = (page.timeline.rows.iter())
            .map(|line| &*line.0.id)
            .collect();
        let first = events.first().map_or(0, |id| step_of(id));
        let expected = (1..=first).rev().map(|step| format!("tl_{step}"));
        assert!(
            events
                .iter()
                .copied()
                .eq(expected.take(events.len()).collect::<Vec<_>>())
        );
        assert!(known.iter().any(|(_, steps)| *steps == first) || events.is_empty());
    }

    /// The page of the history that is shown says what is so.
    pub fn check_details(&self) {
        let View::Details(id) = &self.view else {
            return;
        };
        let page = self.details();
        assert_eq!(page.fonso, *id, "another Fonso's page");
        let facts = page.facts();
        let of_home = self.screens.home.rows.iter().find(|row| row.fonso == *id);
        assert_eq!(facts.row.as_ref(), of_home, "{id}");
        let fonso = self.truth.fonsos.get(id.as_str());
        let Some(fonso) = fonso.filter(|fonso| self.is_paired(fonso.at)) else {
            let is_old = facts.as_of.is_some();
            assert!(is_old || facts.work.list.first != First::Read, "{facts:?}");
            return;
        };
        assert_eq!((facts.as_of, facts.trouble), (None, None), "{id}");
        assert_eq!(facts.work.list.first, First::Read, "{id}");
        assert_eq!(facts.silent, None);
        let steps = fonso.steps;
        let newest = page
            .timeline
            .rows
            .first()
            .map_or(0, |line| step_of(&line.0.id));
        assert_eq!(newest, steps, "{id}");
        if facts.work.chosen.is_none() {
            let count = facts.work.active.expect("it was read");
            assert_eq!(count as usize, all(steps, So::Running, None).len());
        }
        for line in &page.work.rows {
            let expected = match how(number_of(&line.row), steps) {
                So::Running => Doing::Running,
                So::Paused => Doing::Paused { reason: None },
                So::Over => Doing::Ended(How::Done),
            };
            assert_eq!(line.row.doing, expected, "{:?}", line.row.key);
        }
    }
}

fn step_of(id: &str) -> u64 {
    let number = id.strip_prefix("tl_").and_then(|it| it.parse().ok());
    number.expect("one of ours")
}

/// Everything of a page that doesn't depend on how far down somebody has read.
pub fn top_of(page: &DetailsPage) -> (Vec<WorkRow>, Vec<String>, DetailsFacts) {
    let mut facts = page.facts().clone();
    facts.card = None;
    for list in [&mut facts.work.list, &mut facts.closed, &mut facts.timeline] {
        list.older = Older::Unknown;
    }
    // Another phone has other pictures at first.
    facts.row = None;
    let work = page.work.rows.iter().take(20);
    let events = page.timeline.rows.iter().take(20);
    (
        work.map(|line| line.row.clone()).collect(),
        events.map(|line| line.0.id.to_string()).collect(),
        facts,
    )
}

/// How often the history was read by the keeper, and how often by a finger, since the last look.
pub fn asked(world: &mut World) -> (u32, u32) {
    let readings = world.tally.readings.get(&Service::Details).copied();
    let looks = world.tally.looks.get("agent.details").copied();
    let rows = world.tally.looks.get("work.row").copied();
    world.forget_the_past();
    let looks = looks.unwrap_or(0) + rows.unwrap_or(0);
    (readings.unwrap_or(0), looks)
}

/// The page of a Fonso with so many steps is open, and was read once.
fn open_after(steps: u64) -> (World, String) {
    let mut world = at_rest(3);
    let id = world.screens.home.rows[0].fonso.to_string();
    let has = world.truth.fonsos[&id].steps;
    world.steps(&id, steps - has);
    world.run(MINUTE);
    world.forget_the_past();
    world.show_details(&id);
    world.run(SECOND);
    world.check_details();
    (world, id)
}

fn others(world: &World) -> usize {
    let lines = world.details().work.rows.iter();
    lines.filter(|line| line.part == WorkPart::Other).count()
}

#[test]
fn a_history_is_there_with_one_reading_and_then_with_one_a_minute() {
    let (mut world, _) = open_after(30);
    assert_eq!(
        world.screens.batches[&world.view], 2,
        "that it's read, and the rows"
    );
    assert_eq!(asked(&mut world), (1, 0));
    world.run(10 * MINUTE);
    assert_eq!(asked(&mut world), (10, 0));
    assert!(world.screens.batches.is_empty(), "nothing has changed");
    world.show(View::Home);
    world.run(DAY);
    assert_eq!(asked(&mut world), (0, 0));
    assert_eq!(world.core().wake_at(), None);
}

/// The person goes back and forth between the board and the history.
#[test]
fn a_history_that_is_opened_again_within_a_minute_costs_nothing() {
    let (mut world, id) = open_after(30);
    world.forget_the_past();
    for _ in 0..3 {
        world.show_fonso(&id);
        world.run(5 * SECOND);
        world.show_details(&id);
        world.settle();
        assert_eq!(world.details().facts().as_of, None);
        world.run(5 * SECOND);
    }
    world.check_details();
    assert_eq!(asked(&mut world), (0, 0));
}

#[test]
fn work_that_begins_shows_after_ten_seconds_and_never_sooner_after_the_last_time() {
    let (mut world, id) = open_after(30);
    world.forget_the_past();
    world.steps(&id, 1);
    world.run(8 * SECOND);
    assert_eq!(asked(&mut world), (0, 0));
    world.run(2 * SECOND);
    world.check_details();
    assert_eq!(asked(&mut world), (1, 0));
    // One that works all the time.
    for _ in 0..60 {
        world.steps(&id, 1);
        world.run(SECOND);
    }
    let (readings, _) = asked(&mut world);
    assert!((5..=6).contains(&readings), "{readings}");
}

#[test]
fn one_work_that_ends_is_one_line_that_goes_and_one_that_comes() {
    let (mut world, id) = open_after(33);
    // Nothing else has changed than that number 31 is over and number 34 has begun.
    world.forget_the_past();
    world.steps(&id, 1);
    world.run(20 * SECOND);
    world.check_details();
    assert_eq!(world.screens.batches[&world.view], 1, "one batch");
    assert_eq!(
        world.screens.last_steps, 3,
        "one that goes from the top, one that comes below, one that is new"
    );
}

#[test]
fn pulling_reads_at_once() {
    let (mut world, _) = open_after(30);
    world.run(3 * SECOND);
    world.forget_the_past();
    world.on_details(OnDetails::ReadAnew);
    world.run(SECOND);
    assert_eq!(asked(&mut world), (1, 0));
}

#[test]
fn older_rows_come_by_a_look_and_stay() {
    let (mut world, id) = open_after(75);
    world.forget_the_past();
    let before = others(&world);
    for _ in 0..3 {
        // A finger that is too quick.
        world.on_details(OnDetails::Older(Tab::Work));
        world.on_details(OnDetails::Older(Tab::Work));
        world.run(SECOND);
    }
    world.check_details();
    assert_eq!(asked(&mut world).1, 3);
    assert!(others(&world) > before + 40);
    assert_eq!(world.details().facts().work.list.older, Older::Nothing);
    world.steps(&id, 1);
    world.run(MINUTE);
    world.check_details();
    assert!(others(&world) > before + 40, "they're still there");
    // And they stay while the person is somewhere else.
    world.show(View::Home);
    world.run(HOUR);
    world.show_details(&id);
    world.settle();
    assert!(others(&world) > before + 40);
    let age = world.details().facts().as_of.expect("it's an hour old");
    assert!(world.real() - age >= HOUR);
    world.run(SECOND);
    world.check_details();
}

/// Work that ran for long began before everything on the newest page. When it ends, no page says how.
#[test]
fn a_work_whose_end_is_in_no_reply_is_asked_for_once() {
    let (mut world, id) = open_after(40);
    for _ in 0..2 {
        world.on_details(OnDetails::Older(Tab::Work));
        world.run(SECOND);
    }
    world.forget_the_past();
    // Number 7 is over with step 47, and it's far below by then.
    world.steps(&id, 7);
    world.run(MINUTE);
    world.check_details();
    let rows = world.tally.looks.get("work.row").copied();
    assert_eq!(rows, Some(1));
    world.run(10 * MINUTE);
    assert_eq!(world.tally.looks.get("work.row").copied(), Some(1));
}

#[test]
fn another_kind_is_asked_for_at_once_and_its_rows_stand_there_meanwhile() {
    let (mut world, _) = open_after(50);
    world.forget_the_past();
    world.on_details(OnDetails::Choose(Some(Kind::Mason)));
    world.settle();
    let facts = world.details().facts();
    assert_eq!(facts.work.list.first, First::Reading);
    assert!(others(&world) > 0);
    world.run(SECOND);
    world.check_details();
    assert_eq!(asked(&mut world), (0, 1));
    let rows = &world.details().work.rows;
    assert!(rows.iter().all(|line| line.row.key.kind == Kind::Mason));
}

/// The choice got no answer. The page can't stay without one until the next minute.
#[test]
fn a_choice_that_brought_nothing_is_tried_again() {
    let (mut world, _) = open_after(50);
    world.looks_get_lost = true;
    world.on_details(OnDetails::Choose(Some(Kind::Mason)));
    world.run(32 * SECOND);
    world.check_details();
}

#[test]
fn a_card_has_its_whole_request() {
    let (mut world, id) = open_after(20);
    let key = WorkKey {
        kind: Kind::Mason,
        id: id_of(&id, 6).into(),
    };
    world.forget_the_past();
    world.on_details(OnDetails::Card(Some(key.clone())));
    world.settle();
    let card = world.details().facts().card.clone().expect("it's open");
    assert_eq!(card.request, WholeRequest::Reading);
    world.run(SECOND);
    let card = world.details().facts().card.clone().expect("it's open");
    let WholeRequest::Words(words) = &card.request else {
        panic!("{:?}", card.request);
    };
    assert_eq!(words.as_str(), "Please do work 6, all of it.");
    assert_eq!(asked(&mut world), (0, 1));
    // A second time it's there at once.
    world.on_details(OnDetails::Card(None));
    world.settle();
    assert_eq!(world.details().facts().card, None);
    world.on_details(OnDetails::Card(Some(key)));
    world.run(SECOND);
    assert_eq!(asked(&mut world), (0, 0));
}

/// An older computer refuses the word that leaves the whole requests out. The person sees nothing of it.
#[test]
fn a_computer_that_is_too_old_is_asked_twice_once_in_a_session() {
    let mut world = at_rest(3);
    let id = world.screens.home.rows[0].fonso.to_string();
    world.steps(&id, 30);
    world.computers[0].knows_omit = false;
    world.run(MINUTE);
    world.forget_the_past();
    world.show_details(&id);
    world.run(SECOND);
    world.check_details();
    let asked = &world.tally;
    assert_eq!(
        (asked.readings[&Service::Details], asked.more_calls),
        (1, 1)
    );
    world.forget_the_past();
    let calls = |world: &mut World| {
        let more = world.tally.more_calls;
        world.forget_the_past();
        more
    };
    world.run(5 * MINUTE);
    assert_eq!(calls(&mut world), 0, "it's known by now");
    // The next session may be with a newer one.
    world.computers[0].knows_omit = true;
    world.break_session(0, 0);
    world.run(2 * MINUTE);
    world.check_details();
}

/// After an update of the computer, nobody there knows the way on from an old page.
#[test]
fn a_way_on_that_is_refused_begins_anew_without_a_word() {
    let (mut world, _) = open_after(60);
    world.restart(0, phone_core::WatchEnd::Restarted);
    world.on_details(OnDetails::Older(Tab::Work));
    world.run(SECOND);
    world.check_details();
    world.on_details(OnDetails::Older(Tab::Work));
    world.run(SECOND);
    world.check_details();
    assert!(others(&world) >= 25);
}

#[test]
fn a_silent_computer_is_named_and_what_is_there_carries_its_moment() {
    let (mut world, id) = open_after(30);
    let read = world.real();
    world.vanish(0, 0);
    world.run(30 * SECOND);
    let facts = world.details().facts();
    let name = facts.silent.as_ref().expect("it doesn't answer");
    assert_eq!(&*name.name, "computer 0");
    let as_of = facts.as_of.expect("nobody knows what is so now");
    assert!((read - 2 * SECOND..=read).contains(&as_of));
    assert!(!world.details().work.rows.is_empty());
    assert_eq!(facts.trouble, None);
    // Another Fonso's was never read.
    let other = world.screens.home.rows[1].fonso.to_string();
    world.show_details(&other);
    world.run(MINUTE);
    let facts = world.details().facts();
    assert_eq!((facts.as_of, facts.work.list.first), (None, First::NotRead));
    assert!(facts.silent.is_some());
    world.come_back(0);
    world.run(MINUTE);
    world.show_details(&id);
    world.run(MINUTE);
    world.check_details();
}

#[test]
fn readings_that_fail_are_told_after_ten_seconds() {
    let (mut world, _) = open_after(30);
    for (refusal, trouble) in [
        (Refusal::NotNow, BoardTrouble::Fails),
        (Refusal::TooLarge, BoardTrouble::CantBeRead),
        (Refusal::NotAllowed, BoardTrouble::NotOffered),
    ] {
        world.behave(0, Service::Details, Conduct::RefusesReadings(refusal));
        world.run(MINUTE);
        if refusal == Refusal::NotNow {
            world.run(12 * SECOND);
        } else {
            world.run(20 * SECOND);
        }
        assert_eq!(world.details().facts().trouble, Some(trouble));
        world.is_good_at(0, Service::Details);
        world.break_session(0, 0);
        world.on_details(OnDetails::ReadAnew);
        world.run(10 * SECOND);
        world.check_details();
    }
}

/// The last five stay, and with an unpaired computer everything of it goes.
#[test]
fn the_last_five_histories_stay_in_memory_and_none_on_the_disk() {
    let mut world = at_rest(7);
    let ids: Vec<String> = (world.screens.home.rows.iter())
        .map(|row| row.fonso.to_string())
        .collect();
    for id in &ids {
        world.steps(id, 10);
        world.show_details(id);
        world.run(SECOND);
        world.check_details();
    }
    world.show(View::Home);
    world.run(MINUTE);
    let has_rows = |world: &mut World, id: &str| {
        world.show_details(id);
        world.settle();
        !world.details().work.rows.is_empty()
    };
    // The page of the first two begins empty, and with that it takes the place of another one.
    for id in ids[2..].iter() {
        assert!(has_rows(&mut world, id), "{id}");
    }
    assert!(!has_rows(&mut world, &ids[0]));
    world.run(SECOND);
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.go_front_unopened();
    world.vanish(0, 0);
    world.view = View::Details(ids[0].as_str().into());
    world.open();
    world.settle();
    assert!(
        world.details().work.rows.is_empty(),
        "nothing of it was written"
    );
}

#[test]
fn a_history_goes_with_its_computer() {
    let (mut world, id) = open_after(30);
    world.join(crate::world::member_of([]));
    world.run(SECOND);
    let page = world.details();
    assert!(page.work.rows.is_empty() && page.timeline.rows.is_empty());
    world.join(crate::world::member_of([0]));
    world.show_details(&id);
    world.run(MINUTE);
    world.check_details();
}

#[test]
fn shells_tab_uses_the_current_sessions_catalog_before_the_list_is_open() {
    let (mut world, id) = open_after(30);
    let computer = world.truth.fonsos[&id].at;
    let session = world.living_session(computer).expect("session");
    assert_eq!(world.details().facts().shells_offered, None);

    for (operation, expected) in [("shells.watch", false), ("shells.list", true)] {
        world.report(Report::Offers(
            session,
            Announced {
                offers: Offers::new([("aft", operation)], true),
                ..Announced::default()
            },
        ));
        world.settle();
        assert_eq!(world.details().facts().shells_offered, Some(expected));
    }
    world.break_session(computer, 0);
    world.run(SECOND);
    assert_eq!(world.details().facts().shells_offered, None);
    assert!(!world.tally.looks.contains_key("shells.list"));
}

#[test]
fn a_fonso_that_moves_is_read_from_its_new_computer() {
    let mut world = World::new(2, 1);
    let mut id = String::new();
    world.change_truth(|truth| id = truth.hire(0));
    world.steps(&id, 30);
    world.comes_to_rest();
    world.show_details(&id);
    world.run(2 * MINUTE);
    world.behave(1, Service::Details, Conduct::Slow(5 * SECOND));
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&id).expect("it's there");
        fonso.at = 1;
        fonso.epoch += 1;
        fonso.steps += 4;
    });
    world.run(4 * SECOND);
    assert!(
        !world.details().work.rows.is_empty(),
        "the old one's rows stay"
    );
    assert!(world.details().facts().as_of.is_some(), "with their moment");
    world.run(MINUTE);
    world.check_details();
}

/// What one opened page costs, for the report.
#[test]
fn what_one_opened_history_costs() {
    let mut world = at_rest(3);
    let id = world.screens.home.rows[0].fonso.to_string();
    world.steps(&id, 200);
    world.run(MINUTE);
    for what in [
        "never seen",
        "an hour later, unchanged",
        "an hour later, changed",
    ] {
        if what.ends_with(", changed") {
            world.steps(&id, 5);
            world.run(MINUTE);
        }
        world.forget_the_past();
        let jobs = world.jobs;
        world.show_details(&id);
        world.run(10 * SECOND);
        world.check_details();
        let batches = world.screens.batches[&world.view];
        let writes = world.jobs - jobs;
        let (sent, came) = world.page_bytes;
        let asked = asked(&mut world);
        println!(
            "{what}: {} reading, {} looks, {sent} bytes sent, {came} received, {batches} batches, {writes} writes",
            asked.0, asked.1
        );
        assert_eq!((asked, writes), ((1, 0), 0));
        assert_eq!(batches, 2);
        world.show(View::Home);
        world.run(HOUR);
    }
}

/// While Android has stopped the app, nothing gets newer.
#[test]
fn an_hour_in_the_pocket_makes_no_old_history_look_new() {
    let (mut world, id) = open_after(30);
    world.is_asked = true;
    let read = world.real();
    world.go_back();
    world.run(5 * SECOND);
    world.stop(true);
    world.vanish(0, 20 * SECOND);
    world.steps(&id, 5);
    world.run(HOUR);
    world.stop(false);
    world.go_front();
    world.settle();
    let as_of = world.details().facts().as_of.expect("it's an hour old");
    assert!(as_of <= read);
    world.come_back(0);
    world.signal(Signal::TimeChanged);
    world.run(MINUTE);
    world.check_details();
}
