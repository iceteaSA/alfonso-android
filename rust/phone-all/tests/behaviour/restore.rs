use phone_all::{OnRestore, OpenRestore, Restore, RestorePage};
use phone_feature::{Change, Event, Feature, Lane, Number, Offers, Order, Tap, TapEnd};
use phone_restore::{Bytes, Notice};
use phone_wire::restore::{READ, TODO_SET, WATCH};
use phone_wire::services::CALLOSUM;
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, later};

mod random;

const CASES: &str = include_str!("../../../phone-wire/fixtures/restore-status-v1/cases.json");
const WATCH_CASES: &str = include_str!("../../../phone-wire/fixtures/restore-run-v1/watch.json");
const UNDOING: &str =
    include_str!("../../../phone-wire/fixtures/restore-run-v1/status-undoing.json");

type Orders = Vec<Order<OpenRestore, RestorePage>>;

fn case(name: &str) -> Value {
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    cases.into_iter().find(|case| case["case"] == name).unwrap()
}

fn phone(operations: &[&'static str]) -> Phone<Restore> {
    let mut computer = computer(1, "Garden", Some(1));
    computer.offers = Offers::new(operations.iter().map(|&op| (CALLOSUM, op)), true);
    Phone::new(Restore::default(), facts(&[computer]))
}

fn open(phone: &mut Phone<Restore>) -> Orders {
    let computer = phone.facts.computers[0].key.clone();
    phone.hears(Event::Opened(PAGE, OpenRestore { computer }))
}

fn watching(orders: &Orders) -> Number {
    let calls: Vec<_> = orders
        .iter()
        .filter_map(|order| match order {
            Order::Watch { number, call, .. } if call.operation == WATCH => Some(*number),
            _ => None,
        })
        .collect();
    assert_eq!(calls.len(), 1, "{orders:?}");
    calls[0]
}

fn reading(orders: &Orders) -> Number {
    let calls: Vec<_> = orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == READ => Some(*number),
            _ => None,
        })
        .collect();
    assert_eq!(calls.len(), 1, "{orders:?}");
    calls[0]
}

fn answer(phone: &mut Phone<Restore>, number: Number, value: &Value) -> Orders {
    phone.hears(Event::Answered(number, Ok(value.to_string().into_bytes())))
}

fn frame(phone: &mut Phone<Restore>, watch: Number, value: &Value) -> Orders {
    phone.hears(Event::Frame(watch, value.to_string().into_bytes()))
}

fn lines(page: &RestorePage) -> String {
    let Some(card) = &page.card else {
        return "No card".into();
    };
    let mut lines = Vec::new();
    if let Some(run) = &card.run {
        lines.push(format!(
            "{:?} {:?} {:?}; alive={:?}; changed={:?}; removed={:?}; lost={:?} {:?}; cause={}",
            run.state,
            run.phase,
            run.bytes,
            run.alive,
            run.changed,
            run.lost_removed,
            run.lost_name,
            run.lost_this_computer,
            run.trouble.is_some()
        ));
        for part in &run.parts {
            lines.push(format!(
                "  {} {:?}; cause={}",
                part.id.as_deref().unwrap_or("-"),
                part.state,
                part.trouble.is_some()
            ));
        }
    }
    for row in &card.todo {
        lines.push(format!(
            "  {} {:?}; cause={}",
            row.id.as_deref().unwrap_or("-"),
            row.done,
            row.cause.is_some()
        ));
    }
    lines.join("\n")
}

#[test]
fn restore_recordings_as_pages() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    assert!(frame(&mut phone, watch, &case("empty")["response"]).is_empty());
    assert_eq!(lines(phone.page()), "No card");
    frame(&mut phone, watch, &case("running")["response"]);
    assert_eq!(
        lines(phone.page()),
        concat!(
            "Some(Running) Some(Prepare) Some(Bytes { done: 262144, total: 1048576 }); alive=Some(true); changed=Some(true); removed=Some(true); lost=Some(\"Fern Study\") Some(false); cause=false\n",
            "  example Some(Preparing); cause=false\n  astrocyte Some(Waiting); cause=false",
        )
    );
    frame(&mut phone, watch, &case("partial-with-todo")["response"]);
    assert_eq!(
        lines(phone.page()),
        concat!(
            "Some(Partial) None None; alive=Some(false); changed=Some(true); removed=Some(true); lost=Some(\"Fern Study\") Some(false); cause=true\n",
            "  example Some(Held); cause=true\n  astrocyte Some(Back); cause=false\n  todo_1 Some(false); cause=true",
        )
    );
    frame(&mut phone, watch, &case("done")["response"]);
    assert_eq!(lines(phone.page()), "  todo_1 Some(false); cause=true");
    let events: Value = serde_json::from_str(WATCH_CASES).unwrap();
    frame(&mut phone, watch, &events["events"][1]["status"]);
    assert_eq!(
        phone
            .page()
            .card
            .as_ref()
            .unwrap()
            .run
            .as_ref()
            .unwrap()
            .alive,
        Some(false)
    );
    frame(&mut phone, watch, &serde_json::from_str(UNDOING).unwrap());
    let run = phone.page().card.as_ref().unwrap().run.as_ref().unwrap();
    assert_eq!(run.undoing, Some(true));
    assert_eq!(run.bytes, None);
}

#[test]
fn restore_reads_only_for_the_open_page_and_reopens_a_watch_after_a_pause() {
    let mut no_read = phone(&[WATCH, TODO_SET]);
    assert!(open(&mut no_read).is_empty());
    assert!(no_read.page().card.is_none());
    let mut read_only = phone(&[READ]);
    let read = reading(&open(&mut read_only));
    assert!(answer(&mut read_only, read, &case("running")["response"]).is_empty());
    let mut facts = (*read_only.facts).clone();
    facts.in_front = false;
    assert!(read_only.learns(facts.clone()).is_empty());
    facts.in_front = true;
    let again = reading(&read_only.learns(facts));
    assert_ne!(again, read);
    assert!(
        matches!(read_only.hears(Event::Closed(PAGE)).as_slice(), [Order::Forget(id)] if *id == again)
    );
    assert!(answer(&mut read_only, again, &case("done")["response"]).is_empty());

    let mut watched = phone(&[READ, WATCH]);
    let watch = watching(&open(&mut watched));
    assert!(watched.hears(Event::WatchEnded(watch, Ok(()))).is_empty());
    assert!(watched.hears(Event::Wakes).is_empty());
    let at = watched.feature.wake_at().unwrap();
    watched.now = later(at - watched.now.steady);
    let next = watching(&watched.hears(Event::Wakes));
    assert_ne!(watch, next);
    assert!(
        matches!(watched.hears(Event::Closed(PAGE)).as_slice(), [Order::Forget(id)] if *id == next)
    );
    assert!(watched.feature.wake_at().is_none());
    assert!(frame(&mut watched, next, &case("done")["response"]).is_empty());
}

#[test]
fn restore_progress_adds_pairs_and_never_rewinds_within_a_run() {
    let mut phone = phone(&[READ, WATCH]);
    let watch = watching(&open(&mut phone));
    let status = |run: &str, phase: &str, done: u64| {
        json!({"run": {
            "run": run, "state": "future", "step": {"phase": phase}, "modules": [
                {"module": "example", "state": "future", "done_bytes": done, "total_bytes": 100},
                {"module": "astrocyte", "done_bytes": 7, "total_bytes": 20},
                {"module": "prefrontal", "done_bytes": 500}
            ]
        }})
    };
    for (run, phase, done, expected) in [
        (
            "a",
            "prepare",
            60,
            Some(Bytes {
                done: 67,
                total: 120,
            }),
        ),
        (
            "a",
            "prepare",
            15,
            Some(Bytes {
                done: 67,
                total: 120,
            }),
        ),
        ("a", "place", 60, None),
        (
            "b",
            "prepare",
            12,
            Some(Bytes {
                done: 19,
                total: 120,
            }),
        ),
        (
            "b",
            "prepare",
            u64::MAX,
            Some(Bytes {
                done: i64::MAX,
                total: 120,
            }),
        ),
    ] {
        frame(&mut phone, watch, &status(run, phase, done));
        let run = phone.page().card.as_ref().unwrap().run.as_ref().unwrap();
        assert_eq!(run.bytes, expected);
        assert_eq!(run.state, Some(phone_restore::State::Other));
        assert_eq!(run.parts[0].state, Some(phone_restore::PartState::Other));
    }
}

fn set(phone: &mut Phone<Restore>, id: &str, done: bool) -> Orders {
    phone.hears(Event::Input(
        PAGE,
        OnRestore::SetDone {
            id: id.into(),
            done,
        },
    ))
}

fn tap(orders: &Orders, params: &Value) -> Number {
    let [
        Order::Tap(Tap {
            number,
            change: Change::Call { call, lane, .. },
            ..
        }),
    ] = orders.as_slice()
    else {
        panic!("expected one tap: {orders:?}");
    };
    assert_eq!(call.service, CALLOSUM);
    assert_eq!(call.operation, TODO_SET);
    assert_eq!(*lane, Lane::InTurn("todo".into()));
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        *params
    );
    *number
}

fn tick_shown(phone: &Phone<Restore>) -> (Option<bool>, bool) {
    let row = &phone.page().card.as_ref().unwrap().todo[0];
    (row.done, row.pending)
}

#[test]
fn restore_rapid_tick_and_undo_follow_the_lane_and_then_the_new_reading() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let mut status = case("partial-with-todo")["response"].clone();
    status["todo"]["rows"][0]["code"] = json!("action_from_a_newer_service");
    frame(&mut phone, watch, &status);
    let unknown = phone.page().card.as_ref().unwrap().todo[0]
        .cause
        .as_ref()
        .unwrap();
    assert!(!unknown.says.pieces.is_empty());
    assert!(
        unknown
            .code
            .as_ref()
            .unwrap()
            .ends_with("action_from_a_newer_service")
    );
    let yes = tap(
        &set(&mut phone, "todo_1", true),
        &case("tick")["request"]["params"],
    );
    assert_eq!(tick_shown(&phone), (Some(true), true));
    let no = tap(
        &set(&mut phone, "todo_1", false),
        &case("untick")["request"]["params"],
    );
    assert_eq!(tick_shown(&phone), (Some(false), true));
    assert!(
        phone
            .hears(Event::Tapped(yes, TapEnd::Done(b"{}".to_vec())))
            .is_empty()
    );
    let mut older = status.clone();
    older["todo"]["rows"][0]["done"] = json!(true);
    frame(&mut phone, watch, &older);
    assert_eq!(tick_shown(&phone), (Some(false), true));
    let reconcile = phone.hears(Event::Tapped(no, TapEnd::Done(b"{}".to_vec())));
    assert!(matches!(reconcile.first(), Some(Order::Forget(id)) if *id == watch));
    let ask = reading(&reconcile);
    assert!(frame(&mut phone, watch, &older).is_empty());
    let new = watching(&answer(&mut phone, ask, &status));
    assert_ne!(watch, new);
    assert_eq!(tick_shown(&phone), (Some(false), false));
    assert!(answer(&mut phone, ask, &older).is_empty());
    assert_eq!(tick_shown(&phone), (Some(false), false));
}

#[test]
fn restore_refusal_and_no_connection_never_leave_a_false_tick() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let status = &case("done")["response"];
    frame(&mut phone, watch, status);
    let mut off = (*phone.facts).clone();
    let mut computer = off.computers[0].clone();
    computer.session = None;
    computer.offers = Offers::default();
    off.computers = [computer].into();
    let online = (*phone.facts).clone();
    assert!(matches!(phone.learns(off).as_slice(), [Order::Forget(id)] if *id == watch));
    assert!(set(&mut phone, "todo_1", true).is_empty());
    assert_eq!(tick_shown(&phone), (Some(false), false));
    assert_eq!(phone.page().notice, Some(Notice::NotSent));
    watching(&phone.learns(online));
    let params = &case("tick")["request"]["params"];
    let tick = tap(&set(&mut phone, "todo_1", true), params);
    let ask = reading(&phone.hears(Event::Tapped(
        tick,
        TapEnd::Refused {
            code: "not_ready".into(),
            detail: None,
            message: None,
        },
    )));
    assert_eq!(tick_shown(&phone), (Some(false), false));
    assert_eq!(phone.page().notice, Some(Notice::Refused));
    watching(&answer(&mut phone, ask, status));
    for code in [
        case("refused")["error"]["code"].as_str().unwrap(),
        "run_unknown",
    ] {
        let tick = tap(&set(&mut phone, "todo_1", true), params);
        let ask = reading(&phone.hears(Event::Tapped(
            tick,
            TapEnd::Refused {
                code: code.into(),
                detail: None,
                message: None,
            },
        )));
        assert_eq!(phone.page().notice, None);
        assert_eq!(tick_shown(&phone), (Some(false), false));
        watching(&answer(&mut phone, ask, status));
    }
}

#[test]
fn restore_a_lost_answer_is_in_doubt_only_until_the_next_reading() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let status = &case("done")["response"];
    frame(&mut phone, watch, status);
    let tick = tap(
        &set(&mut phone, "todo_1", true),
        &case("tick")["request"]["params"],
    );
    let ask = reading(&phone.hears(Event::Tapped(tick, TapEnd::MayHaveRun)));
    assert_eq!(phone.page().notice, Some(Notice::MayHaveRun));
    watching(&answer(&mut phone, ask, status));
    assert_eq!(phone.page().notice, None);
    assert_eq!(tick_shown(&phone), (Some(false), false));
}

#[test]
fn restore_completed_rows_stay_until_the_page_closes_but_a_new_run_replaces_them() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let status = &case("done")["response"];
    frame(&mut phone, watch, status);
    let tick = tap(
        &set(&mut phone, "todo_1", true),
        &case("tick")["request"]["params"],
    );
    let done = case("empty")["response"].clone();
    frame(&mut phone, watch, &done);
    assert_eq!(tick_shown(&phone), (Some(true), true));
    let read = reading(&phone.hears(Event::Tapped(tick, TapEnd::Done(b"{}".to_vec()))));
    let next = watching(&answer(&mut phone, read, &done));
    assert_eq!(tick_shown(&phone), (Some(true), false));
    let mut replacement = case("running")["response"].clone();
    replacement["run"]["run"] = json!("something-else");
    frame(&mut phone, next, &replacement);
    assert!(phone.page().card.as_ref().unwrap().todo.is_empty());
    phone.hears(Event::Closed(PAGE));
    let watch = watching(&open(&mut phone));
    frame(&mut phone, watch, &done);
    assert!(phone.page().card.is_none());
}
