//! What stands where: what needs the person, what runs, the page of a kind, and what is paused.

use crate::support::*;

fn titled(row: Value, title: &str) -> Value {
    with(row, json!({"title": title}))
}

/// One of a kind, as a computer of today sends it.
fn of_kind(row: Value, id: &str, title: &str) -> Value {
    let kind =
        json!({"kind": {"id": id, "title": title, "summary": format!("What {title} are for.")}});
    with(row, kind)
}

fn failed(row: Value) -> Value {
    with(
        row,
        json!({"last_run": {"at_ms": NOW - MINUTE, "outcome": "failed"}}),
    )
}

fn off(row: Value, disabled: Value) -> Value {
    with(row, json!({"state": "disabled", "disabled": disabled}))
}

fn shown(rows: &[Value]) -> Phone {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", rows));
    phone
}

#[test]
fn what_needs_the_person_stands_first_and_counts_among_what_runs() {
    let watch =
        |id: &str, title: &str| of_kind(titled(flow(id), title), "cpu", "Processor watches");
    let mut phone = shown(&[
        failed(titled(flow("backup"), "Nightly backup check")),
        with(
            titled(flow("note"), "Morning note"),
            json!({"summary": "Writes what's on today."}),
        ),
        watch("m", "Mail"),
        watch("s", "Search"),
        failed(watch("w", "Web server")),
        titled(paused("p"), "Prices"),
    ]);
    let (lines, facts) = phone.page(home());
    assert_eq!(
        told(&lines),
        [
            "NEEDS YOU:",
            "Nightly backup check ! RunFailed",
            "Web server ! RunFailed",
            "RUNNING:",
            "[Processor watches 3 | What Processor watches are for.]",
            "Morning note | Writes what's on today.",
            "Nightly backup check | It watches the harbor.",
        ]
    );
    assert_eq!(facts.empty, None);
    let Head::All { links: Some(links) } = facts.head else {
        panic!("the first page");
    };
    assert_eq!(links.paused.unwrap().count, 1);
    assert_eq!(links.removed, None);
    assert_eq!(said(&links.can_set_up), "What Fonsos can set up");
    assert_eq!(phone.cards().len(), 6);

    // Behind the number.
    let (lines, facts) = phone.page(kind("cpu"));
    assert_eq!(told(&lines), ["Web server ! RunFailed", "Mail", "Search"]);
    let Head::Kind(Some(head)) = facts.head else {
        panic!("the kind");
    };
    assert_eq!(head.title.as_str(), "Processor watches");
    assert_eq!(
        (head.does.as_ref().unwrap().as_str(), head.is_whole),
        ("It watches the harbor.", true)
    );
    let paused = View::Paused {
        filter: Filter::default(),
    };
    assert_eq!(
        told(&phone.page(paused).0),
        ["Prices | It watches the harbor."]
    );

    // The last one of the kind goes, and nobody is left on an empty page without a word.
    phone.is_told(0, &changes("d1", "d2", &[], &["m", "s", "w"]));
    let (lines, facts) = phone.page(kind("cpu"));
    assert!(lines.is_empty());
    assert_eq!(
        (facts.head, facts.empty),
        (Head::Kind(None), Some(Empty::Nothing))
    );
}

#[test]
fn more_than_two_of_one_kind_need_the_person_in_one_row() {
    let row = |id: &str| of_kind(titled(flow(id), id), "cpu", "Processor watches");
    let rows = [
        failed(row("a")),
        failed(row("b")),
        failed(row("c")),
        row("d"),
    ];
    let phone = shown(&rows);
    assert_eq!(
        told(&phone.page(home()).0),
        [
            "NEEDS YOU:",
            "[Processor watches | 3 of 4 failed]",
            "RUNNING:",
            "[Processor watches 4 | What Processor watches are for.]"
        ]
    );
    assert_eq!(phone.cards().len(), 4);
}

/// A state of the computer, and where it puts the automation.
#[test]
fn each_state_has_its_place() {
    let causes = |code: &str| json!([{"code": code}]);
    let by = |who: &str| json!({"by": who, "reason": null});
    let update = |more: Value| {
        with(
            flow("a"),
            json!({"update_pending": with(json!({"version": 2}), more)}),
        )
    };
    let pending = |more: Value| with(with(flow("a"), json!({"state": "pending_approval"})), more);
    let why = |who: &str, code: &str| json!({"by": who, "reason": null, "causes": causes(code)});
    // What it needs, and whether it's on. `None` with `false` is paused.
    for (row, need, is_on) in [
        (flow("a"), None, true),
        (failed(flow("a")), Some(Need::RunFailed), true),
        (
            with(flow("a"), json!({"state": "needs_reconcile"})),
            Some(Need::Decision),
            true,
        ),
        (
            update(json!({"card_id": "c1"})),
            Some(Need::UpdateApproval),
            true,
        ),
        (update(json!({"waiting_on": "keys"})), Some(Need::Key), true),
        (
            update(json!({"code": "secret_vault_choice_required"})),
            Some(Need::Key),
            true,
        ),
        (update(json!({"code": "busy"})), None, true),
        (pending(json!({})), Some(Need::Approval), false),
        (
            pending(json!({"waiting_on": "keys"})),
            Some(Need::Key),
            false,
        ),
        (
            pending(json!({"install_decline_reason": "keys_ended"})),
            Some(Need::StoppedByComputer),
            false,
        ),
        (off(flow("a"), Value::Null), None, false),
        (off(flow("a"), by("operator")), None, false),
        (off(failed(flow("a")), by("operator")), None, false),
        (off(flow("a"), by("owner")), None, false),
        (off(flow("a"), by("persona")), None, false),
        (
            off(flow("a"), by("auto")),
            Some(Need::StoppedByComputer),
            false,
        ),
        (
            off(flow("a"), by("core")),
            Some(Need::StoppedByComputer),
            false,
        ),
        (
            off(flow("a"), by("restore")),
            Some(Need::StoppedByComputer),
            false,
        ),
        (
            off(flow("a"), json!({"by": "move", "reason": "Allow its key."})),
            Some(Need::StoppedByMove),
            false,
        ),
        (
            off(
                flow("a"),
                json!({"by": "owner", "reason": "moved_pending_approval"}),
            ),
            Some(Need::Approval),
            false,
        ),
        (
            off(flow("a"), why("operator", "computer_replaced")),
            Some(Need::StoppedByMove),
            false,
        ),
        (
            with(
                tidy("a", "juniper"),
                json!({"persona": {"package": "p", "id": "alfonso", "off": true}}),
            ),
            None,
            false,
        ),
    ] {
        let phone = shown(std::slice::from_ref(&row));
        let (lines, facts) = phone.page(home());
        let needs = lines.iter().find_map(|line| match &line.shows {
            Shows::Automation(_, beside) => beside.need,
            _ => None,
        });
        let runs = lines
            .iter()
            .any(|line| matches!(line.key, LineKey::Automation(_)));
        let Head::All { links: Some(links) } = facts.head else {
            panic!("the first page");
        };
        assert_eq!((needs, runs), (need, is_on), "{row}");
        let is_paused = need.is_none() && !is_on;
        assert_eq!(links.paused.is_some(), is_paused, "{row}");
    }
}

/// Something may be running there, and a number would hide it.
#[test]
fn a_state_that_nobody_knows_has_a_row_of_its_own() {
    let row = |id: &str| of_kind(titled(flow(id), id), "cpu", "Processor watches");
    let asleep = with(row("c"), json!({"state": "asleep"}));
    let phone = shown(&[row("a"), row("b"), asleep]);
    let (lines, _) = phone.page(home());
    assert_eq!(names(&lines), ["c"]);
    assert_eq!(phone.cards().len(), 3);
}

/// It sends no `kind`, no `summary` and no `next_run_at_ms`.
#[test]
fn an_older_computer_has_kinds_too() {
    let mut phone = Phone::new(1);
    let reminder = |id: &str, at: &str| reminder(id, at, id);
    phone.is_told(
        0,
        &snapshot(
            "d1",
            &[
                reminder("Call the bakery", "2027-01-15T18:00:00Z"),
                reminder("Water the plants", "2027-01-16T09:00:00Z"),
                tidy("t1", "juniper"),
                tidy("t2", "zoe"),
                with(flow("w1"), json!({"template": "pr-watch"})),
                with(flow("w2"), json!({"template": "pr-watch"})),
            ],
        ),
    );
    let templates = json!({"templates": [
        {"name": "remind-at", "title": "Reminders", "icon": "bell"}, {"name": "board-tidy", "title": "Board tidying"},
    ]});
    phone.answers(0, "flow.templates", "{}", &templates);
    let (lines, _) = phone.page(home());
    assert_eq!(
        told(&lines),
        [
            "RUNNING:",
            "[Board tidying 2 | It watches the harbor.]",
            // Nobody has a title for it, so the words of its id have to do.
            "[Pr watch 2 | It watches the harbor.]",
            "[Reminders 2 | Next: today at 18:00]",
        ]
    );
    let Shows::Kind(card) = &lines[3].shows else {
        panic!("a kind");
    };
    assert_eq!(card.icon.as_deref(), Some("bell"));
    assert_eq!(phone.cards().len(), 6);
    // All copies have the name of their template there, so what somebody has written tells them apart.
    assert_eq!(
        told(&phone.page(kind("remind-at")).0),
        [
            "TODAY:",
            "Reminders | Call the bakery > 18:00",
            "TOMORROW:",
            "Reminders | Water the plants > 09:00"
        ]
    );
}

/// What can't be read of the new members is as good as missing. The row stays.
#[test]
fn a_kind_that_cant_be_read_takes_nothing_away() {
    for kind in [
        json!(5),
        json!({}),
        json!({"id": 3}),
        json!({"id": ""}),
        json!([]),
    ] {
        let row = with(
            flow("a"),
            json!({"kind": kind, "summary": {"text": "x"}, "next_run_at_ms": "soon"}),
        );
        let phone = shown(&[row]);
        assert_eq!(
            told(&phone.page(home()).0),
            ["RUNNING:", "Title of a | It watches the harbor."],
            "{kind}"
        );
    }
}

/// The same facts give another page when a reminder is over and when a day begins, and nothing else has to happen for it.
#[test]
fn reminders_stand_by_day_and_the_page_turns_by_itself() {
    // It's 08:00 on 15 January 2027.
    let hour = 60 * MINUTE;
    let at = |id: &str, hours: i64| {
        let row = titled(reminder(id, "2027-01-15T18:00:00Z", "x"), id);
        of_kind(
            with(row, json!({"next_run_at_ms": NOW + hours * hour})),
            "remind",
            "Reminders",
        )
    };
    let mut phone = shown(&[
        at("Plants", 24),
        at("Bakery", 10),
        at("Holidays", 100),
        at("Neighbour", 2),
    ]);
    phone.looks(home());
    phone.takes_page();
    let next = |phone: &Phone| told(&phone.page(home()).0)[1].clone();
    assert_eq!(next(&phone), "[Reminders 4 | Next: today at 10:00]");
    assert_eq!(
        told(&phone.page(kind("remind")).0),
        [
            "TODAY:",
            "Neighbour > 10:00",
            "Bakery > 18:00",
            "TOMORROW:",
            "Plants > 08:00",
            "LATER:",
            "Holidays > 19 Jan"
        ]
    );
    let waits = phone.all.wake_at().expect("a moment") - phone.now.steady;
    assert_eq!(waits, 2 * hour);
    phone.waits(2 * hour);
    let news = phone.takes_page().expect("another page");
    let ListChange::Changes(steps) = news.lines else {
        panic!("only the row of the kind");
    };
    assert_eq!(steps.len(), 1);
    assert_eq!(next(&phone), "[Reminders 4 | Next: today at 18:00]");
    assert_eq!(phone.takes_page(), None);
    let made = phone.all.work();
    phone.waits(14 * hour);
    assert!(phone.takes_page().is_some());
    assert_eq!(next(&phone), "[Reminders 4 | Next: today at 08:00]");
    assert_eq!(
        phone.all.work(),
        made,
        "no card is made and nothing is put in order for it"
    );

    // In the back nothing waits for it.
    phone.all.set_shown(false, phone.now);
    phone.goes_on();
    assert_eq!(phone.all.wake_at(), None);
}

#[test]
fn another_language_or_time_zone_gives_another_page() {
    let mut phone = shown(&[flow("a")]);
    phone.takes_page();
    assert_eq!(phone.takes_page(), None);
    phone.all.time_changed();
    assert_eq!(
        phone.takes_page(),
        None,
        "it's looked at, and nothing is new"
    );
    let turkish = Reader {
        language: Language::Turkish,
        ..phone.reader()
    };
    let news = phone.all.take(turkish).expect("the words are others");
    let ListChange::Changes(steps) = news.lines else {
        panic!("steps");
    };
    assert_eq!(steps.len(), 1, "only the heading has words of ours");
}

#[test]
fn what_waits_in_a_review_is_said_by_its_card_or_by_a_row() {
    let held = |id: &str| {
        let restore =
            json!({"restore": {"run": "spring-copy", "review_id": "first", "would_resume": true}});
        with(
            off(flow(id), json!({"by": "restore", "reason": null})),
            restore,
        )
    };
    let mut phone = shown(&[held("a")]);
    // The computer has the review, and the page has no card of it: then only this row says it.
    assert_eq!(
        told(&phone.page(home()).0),
        ["NEEDS YOU:", "Title of a ! StoppedByComputer"]
    );
    phone.all.set_review_cards(vec![computer(0)]);
    let (lines, facts) = phone.page(home());
    assert!(lines.is_empty());
    assert_eq!(facts.empty, None, "the card stands there");
    // Whoever looks for it finds it.
    let found = phone.page(search("title", Filter::default())).0;
    assert_eq!(names(&found), ["Title of a"]);
}

#[test]
fn an_empty_first_page_says_why() {
    let phone = shown(&[]);
    let (_, facts) = phone.page(home());
    let Some(Empty::NothingYet(words)) = &facts.empty else {
        panic!("{:?}", facts.empty);
    };
    assert_eq!(said(words), "No automations yet.");
    // Everything there is lies behind a link.
    let phone = shown(&[paused("a")]);
    assert_eq!(phone.page(home()).1.empty, None);
    let mut phone = Phone::new(1);
    let removed = with(list(&[]), json!({"removed_count": 3}));
    let frame = json!({"frame": "snapshot", "digest": "d1", "body": removed});
    phone.is_told(0, &bytes(&frame));
    let (_, facts) = phone.page(home());
    assert_eq!(facts.empty, None);
    assert!(matches!(
        facts.head,
        Head::All {
            links: Some(Links {
                removed: Some(_),
                ..
            })
        }
    ));
}

#[test]
fn many_paused_ones_of_a_kind_say_its_name_and_not_the_same_long_line() {
    let row = |id: &str| {
        let row = titled(paused(id), id);
        with(
            row,
            json!({"template": "disk-watch", "summary": "Looks at a disk."}),
        )
    };
    let phone = shown(&[row("b"), row("a"), titled(paused("c"), "c")]);
    let view = View::Paused {
        filter: Filter::default(),
    };
    assert_eq!(
        told(&phone.page(view).0),
        [
            "a | Disk watch",
            "b | Disk watch",
            "c | It watches the harbor."
        ]
    );
}

/// The person has tapped a row, and the list has changed since it was drawn. The tap is about what they saw.
#[test]
fn a_tap_is_about_the_automation_that_was_drawn() {
    let mut phone = shown(&[titled(flow("b"), "B"), titled(flow("c"), "C")]);
    let drawn = card_of(&phone.page(home()).0[1]).key.clone();
    phone.is_told(0, &changes("d1", "d2", &[titled(flow("a"), "A")], &[]));
    assert_eq!(names(&phone.page(home()).0), ["A", "B", "C"]);
    let call = phone.all.press(&drawn, Action::Pause).unwrap();
    assert_eq!(&*call.params, r#"{"flow_id":"b"}"#);
}

#[test]
fn how_the_last_runs_went_stands_on_the_sheet() {
    let run = |id: &str, at: i64, outcome: &str| json!({"run_id": id, "trigger": "schedule", "admitted_at_ms": at, "ended_at_ms": at + 5, "outcome": outcome, "error": null});
    let sheet = |runs: Value| {
        let mut phone = shown(&[flow("a")]);
        assert!(phone.all.open(&key(0, "a")));
        phone.goes_on();
        assert_eq!(phone.sheet().runs, None, "nobody has told of them yet");
        let details = with(flow("a"), json!({"runs": runs, "installs": []}));
        phone.answers(0, "flow.details", "", &details);
        phone.sheet().runs.expect("the runs").says
    };
    let LastRuns::Never(words) = sheet(json!([])) else {
        panic!("it never ran");
    };
    assert_eq!(said(&words), "It hasn’t run yet.");
    let ran = |runs: Value| match sheet(runs) {
        LastRuns::Ran {
            label,
            result,
            has_failed,
            last_failure,
        } => (said(&label), said(&result), has_failed, last_failure),
        other => panic!("{other:?}"),
    };
    let fine = [run("3", 300, "succeeded"), run("2", 200, "succeeded")];
    let (label, result, has_failed, last_failure) = ran(json!(fine));
    assert_eq!(
        (label.as_str(), result.as_str()),
        ("Last 2 runs", "All fine")
    );
    assert_eq!((has_failed, last_failure), (false, None));
    let bad = [
        run("3", 300, "succeeded"),
        run("2", 200, "failed"),
        run("1", 100, "failed"),
    ];
    let (label, result, has_failed, last_failure) = ran(json!(bad));
    assert_eq!(
        (label.as_str(), result.as_str()),
        ("Last 3 runs", "2 failed")
    );
    assert_eq!((has_failed, last_failure), (true, Some(205)));
}
