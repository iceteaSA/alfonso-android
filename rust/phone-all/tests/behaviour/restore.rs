use phone_all::{OnRestore, OpenRestore, Restore, RestorePage, RestoreTask};
use phone_feature::causes::{Language, Leads};
use phone_feature::{Change, Event, Feature, Lane, Number, Offers, Order, Tap, TapEnd};
use phone_restore::{Bytes, Card, Order as Wants, READ, Restore as Rules, Source, TODO_SET, WATCH};
use phone_wire::services::CALLOSUM;
use sentences::{Of, Piece, Sentence, TimeForm, text};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, later};

mod random;

const CASES: &str = include_str!("../../../phone-wire/fixtures/restore-status-v1/cases.json");
const WATCH_CASES: &str = include_str!("../../../phone-wire/fixtures/restore-run-v1/watch.json");
const UNDOING: &str =
    include_str!("../../../phone-wire/fixtures/restore-run-v1/status-undoing.json");
const UNDOING_WITH_CAUSE: &str =
    include_str!("../../../phone-wire/fixtures/restore-run-v1-before-0.25.56/status-undoing.json");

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

/// The rules of the crate `phone-restore` alone, fed with the same answers as the page. The page only has finished sentences, so the facts behind
/// them, such as the state of a run, are checked here.
struct Known {
    rules: Rules,
    watch: u64,
}

impl Known {
    fn new() -> Self {
        let mut rules = Rules::default();
        let orders = rules.connection(Some(Source::Watch), false, true, true);
        let [Wants::Watch { number: watch }] = *orders.as_slice() else {
            panic!("expected a watch: {orders:?}");
        };
        Self { rules, watch }
    }

    fn hears(&mut self, status: &Value) -> Option<Card> {
        self.rules.frame(self.watch, status.to_string().as_bytes());
        self.rules.card()
    }
}

/// The facts on which the sentences of a page depend.
fn known(card: Option<&Card>) -> String {
    let Some(card) = card else {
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
            run.causes.is_some()
        ));
        for part in &run.parts {
            lines.push(format!(
                "  {} {:?}; cause={}",
                part.id.as_deref().unwrap_or("-"),
                part.state,
                part.causes.is_some()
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

/// Everything that a person reads on the page, from top to bottom.
fn lines(page: &RestorePage) -> String {
    let mut lines = Vec::new();
    let mut say = |indent: &str, sentences: &[Option<&Sentence>]| {
        let said: Vec<_> = sentences.iter().flatten().map(|it| text(it)).collect();
        if !said.is_empty() {
            lines.push(format!("{indent}{}", said.join(" | ")));
        }
    };
    if let Some(run) = &page.run {
        say("", &[Some(&run.heading)]);
        let progress = run.progress.as_ref().map(|it| &it.text);
        say("  ", &[run.phase.as_ref(), progress]);
        for cause in &run.causes {
            say("  ", &[Some(&cause.text), cause.advice.as_ref()]);
        }
        say("  ", &[run.unchanged.as_ref()]);
        say("  ", &[run.lost_removed.as_ref()]);
        say("  ", &[run.continuation.as_ref()]);
        say("  ", &[run.chats.as_ref()]);
        for part in &run.parts {
            let progress = part.progress.as_ref().map(|it| &it.text);
            say("- ", &[Some(&part.name), part.state.as_ref(), progress]);
            for cause in &part.causes {
                say("    ", &[Some(&cause.text), cause.advice.as_ref()]);
            }
        }
    }
    if let Some(checklist) = &page.checklist {
        say("", &[Some(&checklist.heading)]);
        for task in &checklist.rows {
            let mark = if task.done == Some(true) {
                "[x] "
            } else {
                "[ ] "
            };
            for cause in &task.causes {
                say(mark, &[Some(&cause.text), cause.advice.as_ref()]);
            }
        }
    }
    if let Some(notice) = &page.notice {
        say("", &[Some(&notice.text)]);
    }
    if lines.is_empty() {
        return "Nothing".into();
    }
    lines.join("\n")
}

fn first_task(phone: &Phone<Restore>) -> &RestoreTask {
    &phone.page().checklist.as_ref().unwrap().rows[0]
}

fn notice(phone: &Phone<Restore>) -> Option<String> {
    phone.page().notice.as_ref().map(|it| text(&it.text))
}

const RECORDED_PAGES: &str = concat!(
    "Bringing back Fern Study\n",
    "  Downloading | <262144 bytes> of <1048576 bytes>\n",
    "  Fern Study has already left your account.\n",
    "  It goes on by itself.\n",
    "  You can’t write in Garden’s chats until it’s done.\n",
    "- Part of the backup | Downloading | <262144 bytes> of <1048576 bytes>\n",
    "- Spending Tracker | Waiting\n",
    "\n",
    "Only part of the backup was restored\n",
    "  example has a problem with an old version or an unfinished update.\n",
    "  Fern Study has already left your account.\n",
    "  You can go on with it in Alfonso on Garden.\n",
    "- Part of the backup | Waiting | <1048576 bytes> of <1048576 bytes>\n",
    "    example has a problem with an old version or an unfinished update.\n",
    "- Spending Tracker | Back\n",
    "What’s left to do\n",
    "[ ] example has a problem with a setting.\n",
    "\n",
    "What’s left to do\n",
    "[ ] example has a problem with a setting.\n",
    "\n",
    "The restore was interrupted\n",
    "  Fern Study has already left your account.\n",
    "  It goes on when Garden starts again.\n",
    "  You can’t write in Garden’s chats until it’s done.\n",
    "- Part of the backup | Downloading | <262144 bytes> of <1048576 bytes>\n",
    "- Spending Tracker | Waiting\n",
    "What’s left to do\n",
    "[x] example has a problem with a setting.",
);

const NOT_SENT: &str = "Your checklist change wasn’t sent.";
const REFUSED: &str = "The computer didn’t accept your checklist change.";
const MAY_HAVE_RUN: &str = "Your checklist change may have reached the computer.";

#[test]
fn restore_recordings_as_pages() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let mut rules = Known::new();
    let mut pages = Vec::new();
    let mut hears = |phone: &mut Phone<Restore>, status: &Value| {
        frame(phone, watch, status);
        (known(rules.hears(status).as_ref()), lines(phone.page()))
    };
    let (facts, page) = hears(&mut phone, &case("empty")["response"]);
    assert_eq!((facts.as_str(), page.as_str()), ("No card", "Nothing"));
    let (facts, page) = hears(&mut phone, &case("running")["response"]);
    assert_eq!(
        facts,
        concat!(
            "Some(Running) Some(Prepare) Some(Bytes { done: 262144, total: 1048576 }); alive=Some(true); changed=Some(true); removed=Some(true); lost=Some(\"Fern Study\") Some(false); cause=false\n",
            "  example Some(Preparing); cause=false\n  astrocyte Some(Waiting); cause=false",
        )
    );
    pages.push(page);
    let (facts, page) = hears(&mut phone, &case("partial-with-todo")["response"]);
    assert_eq!(
        facts,
        concat!(
            "Some(Partial) None None; alive=Some(false); changed=Some(true); removed=Some(true); lost=Some(\"Fern Study\") Some(false); cause=true\n",
            "  example Some(Held); cause=true\n  astrocyte Some(Back); cause=false\n  todo_1 Some(false); cause=true",
        )
    );
    pages.push(page);
    let (facts, page) = hears(&mut phone, &case("done")["response"]);
    assert_eq!(facts, "  todo_1 Some(false); cause=true");
    pages.push(page);
    let events: Value = serde_json::from_str(WATCH_CASES).unwrap();
    let interrupted = &events["events"][1]["status"];
    let (facts, page) = hears(&mut phone, interrupted);
    assert!(facts.contains("alive=Some(false)"), "{facts}");
    let current = Known::new().hears(interrupted).unwrap().run.unwrap();
    assert_eq!(current.backup_made_at_ms, Some(1_798_289_940_000));
    pages.push(page);
    assert_eq!(pages.join("\n\n"), RECORDED_PAGES);

    let mut rules = Known::new();
    for (status, has_cause) in [(UNDOING, false), (UNDOING_WITH_CAUSE, true)] {
        let status = serde_json::from_str(status).unwrap();
        frame(&mut phone, watch, &status);
        let known = rules.hears(&status).unwrap().run.unwrap();
        assert_eq!((known.undoing, known.bytes), (Some(true), None));
        assert_eq!(
            known.backup_made_at_ms,
            (!has_cause).then_some(1_798_289_940_000)
        );
        let run = phone.page().run.as_ref().unwrap();
        assert_eq!(text(&run.heading), "Undoing the restore");
        assert!(run.phase.is_none() && run.progress.is_none());
        assert_eq!(!run.causes.is_empty(), has_cause);
    }
}

#[test]
fn restore_reads_only_for_the_open_page_and_reopens_a_watch_after_a_pause() {
    let mut no_read = phone(&[WATCH, TODO_SET]);
    assert!(open(&mut no_read).is_empty());
    assert_eq!(lines(no_read.page()), "Nothing");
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
    let mut rules = Known::new();
    let status = |state: &str, run: &str, phase: &str, done: u64| {
        json!({"run": {
            "run": run, "state": state, "step": {"phase": phase}, "modules": [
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
        let card = rules.hears(&status("future", run, phase, done)).unwrap();
        let known = card.run.unwrap();
        assert_eq!(known.bytes, expected);
        assert_eq!(known.state, Some(phone_restore::State::Other));
        assert_eq!(known.parts[0].state, Some(phone_restore::PartState::Other));
        frame(&mut phone, watch, &status("running", run, phase, done));
        let shown = phone.page().run.as_ref().unwrap();
        let bytes = shown.progress.as_ref().map(|it| Bytes {
            done: it.done,
            total: it.total,
        });
        assert_eq!(bytes, expected);
        assert!(shown.parts[0].state.is_none());
    }
}

fn run_of_checklist(phone: &Phone<Restore>) -> String {
    let checklist = phone.page().checklist.as_ref().unwrap();
    checklist.run.clone().unwrap()
}

fn set(phone: &mut Phone<Restore>, id: &str, done: bool) -> Orders {
    let run = run_of_checklist(phone);
    phone.hears(Event::Input(
        PAGE,
        OnRestore::SetDone {
            run,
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
    let row = first_task(phone);
    (row.done, row.pending)
}

#[test]
fn restore_rapid_tick_and_undo_follow_the_lane_and_then_the_new_reading() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let mut status = case("partial-with-todo")["response"].clone();
    status["todo"]["rows"][0]["code"] = json!("action_from_a_newer_service");
    frame(&mut phone, watch, &status);
    let known = Known::new().hears(&status).unwrap();
    let cause = known.todo[0].cause.as_ref().unwrap();
    assert!(cause.json().contains("action_from_a_newer_service"));
    // A person reads the general sentence for its group, and never the code.
    let [unknown] = first_task(&phone).causes.as_slice() else {
        panic!("a task without words");
    };
    assert_eq!(text(&unknown.text), "example has a problem with a setting.");
    assert!(unknown.step.is_none());
    assert!(first_task(&phone).can_tick);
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
    assert!(!first_task(&phone).can_tick);
    let watch = watching(&phone.learns(online));
    assert!(set(&mut phone, "todo_1", true).is_empty());
    frame(&mut phone, watch, status);
    let never_sent = tap(
        &set(&mut phone, "todo_1", true),
        &case("tick")["request"]["params"],
    );
    let ask = reading(&phone.hears(Event::Tapped(never_sent, TapEnd::NotSent)));
    assert_eq!(notice(&phone).as_deref(), Some(NOT_SENT));
    assert_eq!(tick_shown(&phone), (Some(false), false));
    watching(&answer(&mut phone, ask, status));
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
    assert_eq!(notice(&phone).as_deref(), Some(REFUSED));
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
        assert_eq!(notice(&phone), None);
        assert_eq!(tick_shown(&phone), (Some(false), false));
        watching(&answer(&mut phone, ask, status));
    }
}

#[test]
fn restore_does_not_transfer_an_old_press_to_a_new_checklist() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let mut status = case("done")["response"].clone();
    frame(&mut phone, watch, &status);
    let old = run_of_checklist(&phone);
    let queued = tap(
        &set(&mut phone, "todo_1", true),
        &case("tick")["request"]["params"],
    );
    assert!(phone.feature.may_dispatch(queued));
    status["todo"]["run"] = json!("another-checklist");
    frame(&mut phone, watch, &status);
    assert!(!phone.feature.may_dispatch(queued));
    assert!(
        phone
            .hears(Event::Tapped(queued, TapEnd::NotSent))
            .is_empty()
    );
    assert!(
        phone
            .hears(Event::Input(
                PAGE,
                OnRestore::SetDone {
                    run: old,
                    id: "todo_1".into(),
                    done: true,
                }
            ))
            .is_empty()
    );
    assert_eq!(tick_shown(&phone), (Some(false), false));
    tap(
        &set(&mut phone, "todo_1", true),
        &case("tick")["request"]["params"],
    );
}

#[test]
fn restore_an_unnamed_backup_does_not_select_a_computer_to_remove() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let mut status = json!({"run":{"run":"restored", "state":"done", "lost":{},
        "lost_removed":false,"started_at_ms":77}, "recent":[]});
    assert!(frame(&mut phone, watch, &status).is_empty());
    let known = Known::new().hears(&status).unwrap();
    assert_eq!(known.run.unwrap().backup_made_at_ms, None);
    assert!(phone.page().checklist.is_none());
    let run = phone.page().run.as_ref().unwrap();
    assert_eq!(text(&run.heading), "The restore is complete");
    assert!(run.lost_removed.is_none());
    status["todo"] = json!({"run":"restored","rows":[{"id":"manual", "module":"ck", "code":"remove_lost_computer", "group":"sign_in", "done":false}]});
    assert!(frame(&mut phone, watch, &status).is_empty());
    assert_eq!(tick_shown(&phone), (Some(false), false));
    assert_eq!(first_task(&phone).causes[0].step, Some(Leads::Computers));
    tap(
        &set(&mut phone, "manual", true),
        &json!({"id":"manual","done":true}),
    );
}

#[test]
fn restore_members_are_independent_and_new_words_remain_open() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    for bad in [json!([]), json!({})] {
        frame(&mut phone, watch, &bad);
        assert_eq!(lines(phone.page()), "Nothing");
    }
    let status = json!({"result":{"run":{"state":"suspended","step":{"phase":"compare"},
        "can":42,"modules":[null,{"module":"new","state":"skipped","done_bytes":false,"total_bytes":60},{}]},
        "todo":{"rows":[{"id":"abc","group":"settings","code":"new_code"}]}}});
    frame(&mut phone, watch, &status);
    let card = Known::new().hears(&status).unwrap();
    let run = card.run.unwrap();
    assert_eq!(run.state, Some(phone_restore::State::Other));
    assert_eq!(run.phase, Some(phone_restore::Phase::Other));
    assert_eq!(run.alive, None);
    assert_eq!(run.parts[0].state, Some(phone_restore::PartState::Other));
    assert_eq!(run.parts[1].id, None);
    assert!(
        card.todo[0]
            .cause
            .as_ref()
            .unwrap()
            .json()
            .contains("new_code")
    );

    let task = first_task(&phone);
    assert_eq!(task.id.as_deref(), Some("abc"));
    assert_eq!(task.done, None);
    assert!(!task.can_tick);
    assert_eq!(
        lines(phone.page()),
        concat!(
            "Restore status\n- Part of the backup\n- Part of the backup\n",
            "What’s left to do\n[ ] Connected Devices has a problem with a setting.",
        )
    );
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
    assert_eq!(notice(&phone).as_deref(), Some(MAY_HAVE_RUN));
    watching(&answer(&mut phone, ask, status));
    assert_eq!(notice(&phone), None);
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
    assert!(phone.page().checklist.is_none());
    phone.hears(Event::Closed(PAGE));
    let watch = watching(&open(&mut phone));
    frame(&mut phone, watch, &done);
    assert_eq!(lines(phone.page()), "Nothing");
}

#[test]
fn restore_a_link_belongs_to_its_own_cause_and_only_a_press_on_the_box_ticks() {
    let mut phone = phone(&[READ, WATCH, TODO_SET]);
    let watch = watching(&open(&mut phone));
    let status = json!({
        "run": {"run": "r", "state": "partial", "causes": [
            {"code": "new_code", "group": "other", "module": "example"},
            {"code": 7},
            {"code": "restore_automations_paused", "group": "other", "module": "basal", "values": {"count": 3}},
        ], "modules": [{"module": "basal", "state": "held", "causes": [
            {"code": "restore_automations_paused", "group": "other", "values": {"count": 3}},
        ]}]},
        "todo": {"run": "list", "rows": [
            {"id": "a", "done": false, "code": "restore_automations_paused", "group": "other", "module": "basal", "values": {"count": 3}},
            {"id": "b", "done": false, "code": "remove_lost_computer", "group": "sign_in", "module": "ck"},
            {"id": "c", "done": false, "code": "needs_more", "group": "settings", "module": "example"},
        ]},
    });
    frame(&mut phone, watch, &status);
    let page = phone.page();
    let run = page.run.as_ref().unwrap();
    let steps: Vec<_> = run.causes.iter().map(|it| it.step.clone()).collect();
    assert_eq!(steps, [None, Some(Leads::Automations)]);
    // A cause in the row of a part is about that part, also when it doesn't say so.
    assert_eq!(run.parts[0].causes[0].step, Some(Leads::Automations));
    let rows = &page.checklist.as_ref().unwrap().rows;
    let steps: Vec<_> = rows.iter().map(|it| it.causes[0].step.clone()).collect();
    assert_eq!(
        steps,
        [Some(Leads::Automations), Some(Leads::Computers), None]
    );
    assert!(rows.iter().all(|it| it.can_tick));
}

#[test]
fn restore_sentences_name_the_paired_computer_in_the_language_of_the_phone() {
    let mut phone = phone(&[READ, WATCH]);
    let mut status = case("partial-with-todo")["response"].clone();
    let watch = watching(&open(&mut phone));
    frame(&mut phone, watch, &status);
    let go_on = |phone: &Phone<Restore>| {
        let run = phone.page().run.as_ref().unwrap();
        run.continuation.clone().unwrap()
    };
    assert_eq!(
        text(&go_on(&phone)),
        "You can go on with it in Alfonso on Garden."
    );
    let mut facts = (*phone.facts).clone();
    facts.language = Language::German;
    phone.learns(facts);
    let german = go_on(&phone);
    assert_eq!(german.language, Language::German);
    assert!(text(&german).contains("Garden"));

    // The day of the backup stands in for a name that isn't known, and never the day on which the restore began.
    status["run"] = json!({"run": "r", "state": "running", "alive": true, "lost": {},
        "backup_made_at_ms": 1_798_100_000_000_i64, "started_at_ms": 77});
    frame(&mut phone, watch, &status);
    let day = |phone: &Phone<Restore>| {
        let run = phone.page().run.clone().unwrap();
        let times = run.heading.pieces.iter().filter_map(|piece| match piece {
            Piece::Time { at, form } => Some((*at, *form)),
            Piece::Name {
                of: Of::Computer, ..
            } => panic!("a name that nobody has said"),
            _ => None,
        });
        times.collect::<Vec<_>>()
    };
    assert_eq!(day(&phone), [(1_798_100_000_000, TimeForm::Day)]);
    status["run"]
        .as_object_mut()
        .unwrap()
        .remove("backup_made_at_ms");
    frame(&mut phone, watch, &status);
    assert_eq!(day(&phone), []);
}

#[test]
fn restore_only_an_ended_run_that_isnt_whole_waits_for_the_person() {
    let mut phone = phone(&[READ, WATCH]);
    let watch = watching(&open(&mut phone));
    for (state, alive, waits) in [
        ("running", true, false),
        ("running", false, false),
        ("stopped", false, true),
        ("partial", false, true),
        ("expired", false, true),
        ("undone", false, false),
        ("done", false, false),
        ("a_newer_state", false, false),
    ] {
        let mut status = case("partial-with-todo")["response"].clone();
        status["run"]["state"] = json!(state);
        status["run"]["alive"] = json!(alive);
        frame(&mut phone, watch, &status);
        let run = phone.page().run.as_ref().unwrap();
        assert_eq!(run.is_unfinished, waits, "{state}");
        let backs: Vec<_> = run.parts.iter().map(|part| part.is_back).collect();
        assert_eq!(backs, [false, true]);
        // What the service has written for a technician stays behind.
        assert!(!format!("{:?}", phone.page()).contains("One module needs an update"));
    }
}
