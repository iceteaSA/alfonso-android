//! The recorded answers of Agent Foundational Toolkit, played to a phone as they are.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use phone_shells::{
    Choice, Event, Failure, How, ListState, Phase, Place, ShellRow, StopButton, StopEnd, StopSaid,
    Who,
};
use sha2::{Digest, Sha256};

use crate::support::*;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/shells-v1")
}

fn sample(name: &str) -> Value {
    let text = fs::read_to_string(folder().join(name).with_extension("json")).expect("a sample");
    serde_json::from_str(&text).expect("JSON")
}

/// Every file here is looked at by one of the tests below.
#[test]
fn the_samples_are_those_of_aft_and_none_is_left_out() {
    let sums = fs::read_to_string(folder().join("SHA256SUMS")).expect("the checksums");
    let listed: BTreeMap<&str, &str> = sums
        .lines()
        .map(|line| (&line[66..], &line[..64]))
        .collect();
    for (name, sum) in &listed {
        let bytes = fs::read(folder().join(name)).expect("a file");
        assert_eq!(format!("{:x}", Sha256::digest(bytes)), *sum, "{name}");
    }
    let here = fs::read_dir(folder()).expect("the folder");
    let mut here: Vec<String> = here
        .map(|file| {
            file.expect("a file")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .filter(|name| name.ends_with(".json"))
        .collect();
    here.sort();
    assert_eq!(listed.into_keys().collect::<Vec<_>>(), here);
    let played = [
        "errors.json",
        "list.json",
        "output.json",
        "running-output.json",
        "running-watch.json",
        "stop.json",
        "watch.json",
    ];
    assert_eq!(here, played);
}

/// One row in a few words.
fn line(row: &ShellRow) -> String {
    let who = match &row.who {
        Who::Fonso => "Fonso".to_owned(),
        Who::Worker { execution, .. } => format!("{:?}", execution.as_deref().unwrap_or("?")),
    };
    let command: String = row.command.chars().take(24).collect();
    let title = row.title.as_deref().unwrap_or("-");
    let place = match row.place {
        Place::Computer => String::new(),
        Place::BuildServer(phase) => format!(" at a server, {phase:?}"),
    };
    format!("{title} | {command} | {who}{place} | {:?}", row.how)
}

fn lines(phone: &Phone) -> Vec<String> {
    let list = phone.list.as_ref().expect("a list");
    list.rows.iter().map(|row| line(row)).collect()
}

#[test]
fn a_list_has_a_row_for_each_command_of_the_fonso_and_none_for_a_plain_session() {
    let mut phone = Phone::new(Choice::WithWorkers);
    let watch = phone.takes_watch("shells.watch").0;
    phone.breaks(watch, Failure::Refused("unknown_method".into()));
    let (number, params) = phone.takes_ask();
    assert_eq!(
        params,
        json!({"agent_ids": [FONSO], "include_workers": true})
    );
    phone.answer(number, &sample("list")["reply"]);
    let running = "Running { since: 1800000000000 }";
    assert_eq!(
        lines(&phone),
        [
            format!("Run focused tests | TOKEN=<REDACTED_SECRET>  | Fonso | {running}"),
            format!("Check the API package | cargo check -p api | \"bg_worker_cedar\" | {running}"),
            format!("Inspect terminal progress | watch cargo test -p term | \"bg_worker_cedar\" | {running}"),
            "Build the Linux release | cargo build --release | Fonso at a server, Some(Queued) | Waiting".to_owned(),
            format!("Print a generated argument list | {} | Fonso | {running}", "x".repeat(24)),
            format!(
                "Run remote integration tests | cargo test --test integr | \"bg_worker_cedar\" at a server, \
                 Some(Running) | {running}"
            ),
        ]
    );
    let list = phone.list.as_ref().unwrap();
    assert_eq!(
        (list.state, list.runs, list.cut),
        (ListState::Current, Some(6), None)
    );
    assert!(
        list.rows[4].command.ends_with("x…"),
        "Agent Foundational Toolkit has cut this one"
    );
    assert!(!list.rows[0].command.ends_with('…'));
}

#[test]
fn a_watch_is_followed_through_all_of_its_notices() {
    let mut phone = Phone::new(Choice::WithWorkers);
    let watch = phone.takes_watch("shells.watch").0;
    let notices = sample("watch")["reply"].as_array().unwrap().clone();
    let release = "bash-3123456789abcdef";

    assert_eq!(
        phone.notice(watch, &notices[0]).list,
        None,
        "it isn't whole yet"
    );
    assert_eq!(phone.list.as_ref().unwrap().state, ListState::Reading);
    phone.notice(watch, &notices[1]);
    assert_eq!(phone.tasks().len(), 4);
    assert_eq!(phone.how(release), How::Waiting);
    phone.notice(watch, &notices[2]);
    assert_eq!(phone.list.as_ref().unwrap().runs, Some(5));
    phone.notice(watch, &notices[3]);
    assert_eq!(phone.how(release), How::Running { since: BEGAN });
    phone.notice(watch, &notices[4]);
    let list = phone.list.clone().unwrap();
    let last = list.rows.last().unwrap();
    assert_eq!(
        (&*last.task, last.how, last.took()),
        (release, How::Exit(0), Some(1_000))
    );
    assert_eq!(last.place, Place::BuildServer(Some(Phase::Done)));
    assert_eq!(list.runs, Some(4));
    phone.notice(watch, &notices[5]);
    assert!(!phone.tasks().contains(&release));
    // How Agent Foundational Toolkit itself does is no news here.
    assert_eq!(phone.notice(watch, &notices[6]).list, None);
    phone.notice(watch, &notices[7]);
    assert_eq!(phone.tasks(), ["bash-0123456789abcdef"]);
    assert_eq!(notices.len(), 8);
}

#[test]
fn a_running_command_prints_on_its_page_and_never_in_the_list() {
    let mut phone = Phone::new(Choice::Own);
    let watch = phone.takes_watch("shells.watch").0;
    let notices = sample("running-watch");
    let outputs = sample("running-output");
    phone.notice(watch, &notices["reply"][0]);
    phone.give(Event::OpenShell("bash-9123456789abcdef".into()));
    let (first, params) = phone.takes_watch("shells.output");
    assert_eq!(
        params,
        json!({"task_id": "bash-9123456789abcdef", "ansi": "strip"})
    );
    for entry in outputs[0]["reply"].as_array().unwrap() {
        phone.notice(first, entry);
    }
    assert_eq!(phone.output(), "Starting… ");
    let command = &phone.page().command;
    assert!(command.starts_with("exec 3<progress-gate;"), "{command}");
    assert_eq!(phone.notice(watch, &notices["reply"][1]).list, None);

    phone.breaks(first, Failure::Lost);
    phone.wait(SECOND);
    let (second, params) = phone.takes_watch("shells.output");
    let asked = with(outputs[1]["request"].clone(), json!({"ansi": "strip"}));
    assert_eq!(params, asked, "it goes on where it was");
    for entry in outputs[1]["reply"].as_array().unwrap() {
        phone.notice(second, entry);
    }
    phone.wait(SECOND);
    assert_eq!(
        phone.output(),
        "Starting… Preparing the foreground build.\nStill running: "
    );
}

#[test]
fn every_recorded_output_is_shown_up_to_its_end() {
    let outputs = sample("output");
    let outputs = outputs.as_array().unwrap();
    let mut seen = Vec::new();
    for output in outputs {
        let task = output["request"]["task_id"].as_str().unwrap();
        let mut phone = Phone::with(&[with(runs(task), json!({"revision": 0}))]);
        let watch = phone.opens(task);
        for entry in output["reply"].as_array().unwrap() {
            phone.notice(watch, entry);
        }
        let page = phone.page().clone();
        let its = page.output.as_ref().unwrap();
        // The recorded texts are long rows of one letter, so their beginning and their size say enough.
        let text = phone.output();
        let start: String = text.chars().take(30).collect();
        seen.push(format!(
            "{start:?}, {} bytes, {} earlier, screen {}, {:?}, {:?}",
            its.text.bytes, its.earlier, its.is_screen, page.row.how, page.stop
        ));
        assert_eq!(
            phone.how(task),
            page.row.how,
            "the end counts for the list, too"
        );
        assert!(page.row.how.is_over());
        phone.wait(60 * SECOND);
        assert!(phone.asked().is_empty(), "nothing is asked for it any more");
    }
    assert_eq!(seen, RECORDED);
}

/// What the page of each recorded output says in the end.
const RECORDED: [&str; 4] = [
    "\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\", 70 bytes, 16 earlier, screen false, Exit(0), Nothing",
    "\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\", 70 bytes, 16 earlier, screen false, Exit(0), Nothing",
    "\"Tests passed\", 12 bytes, 0 earlier, screen true, Exit(0), Nothing",
    "\"o\\no\\no\\no\\no\\no\\no\\no\\no\\no\\no\\no\\no\\no\\no\\n\", 65536 bytes, 16 earlier, screen false, Exit(0), Nothing",
];

/// A phone on the page of this running command, after "Stop" was held.
fn stopping(row: &Value) -> (Phone, phone_shells::Number) {
    let task = row["task_id"].as_str().unwrap();
    let running =
        json!({"revision": 1, "state": "running", "holder": {"kind": "agent", "agent_id": FONSO}});
    let mut phone = Phone::with(&[with(runs(task), running)]);
    phone.opens(task);
    assert_eq!(phone.page().stop, StopButton::Offered);
    let number = phone.stops().expect("it's offered");
    assert_eq!(phone.page().stop, StopButton::Stopping);
    (phone, number)
}

#[test]
fn each_recorded_answer_to_a_stop_says_what_came_of_it() {
    let answers = sample("stop");
    let said: Vec<_> = (answers.as_array().unwrap().iter())
        .map(|answer| {
            let (mut phone, number) = stopping(&answer["request"]);
            phone.stop_answered(number, &answer["reply"]);
            let page = phone.page();
            assert_eq!(page.row.how, phone.how(&page.row.task.clone()));
            let word = answer["reply"]["result"].as_str().unwrap().to_owned();
            (word, page.row.how, page.stop, page.said)
        })
        .collect();
    let running = How::Running { since: BEGAN };
    let expected = [
        ("stopped", How::StoppedByYou, StopButton::Nothing, None),
        (
            "already_finished",
            How::Exit(0),
            StopButton::Nothing,
            Some(StopSaid::AlreadyEnded),
        ),
        ("stop_pending", running, StopButton::Stopping, None),
        // Its row has the person's name on it, and still nobody has said that it stopped.
        (
            "stop_unconfirmed",
            How::Lost,
            StopButton::Offered,
            Some(StopSaid::NotConfirmed),
        ),
        (
            "not_found",
            running,
            StopButton::Nothing,
            Some(StopSaid::NotListed),
        ),
    ];
    let expected = expected.map(|(word, how, stop, said)| (word.to_owned(), how, stop, said));
    assert_eq!(said, expected);
}

#[test]
fn the_same_answers_count_inside_of_an_envelope() {
    let stopped = &sample("stop")[0];
    let (mut phone, number) = stopping(&stopped["request"]);
    phone.stop_answered(number, &json!({"result": stopped["reply"]}));
    assert_eq!(phone.page().row.how, How::StoppedByYou);
}

#[test]
fn each_recorded_refusal_has_its_meaning() {
    let errors = sample("errors");
    let code = |name: &str| errors[name]["code"].as_str().unwrap().to_owned();
    let mut names: Vec<&String> = errors.as_object().unwrap().keys().collect();
    names.sort();
    assert_eq!(
        names,
        [
            "agent_scoped_route",
            "invalid_params",
            "shell_not_found",
            "shells_read_only",
            "unknown_agent"
        ]
    );

    // A route that may not even look: both ways are refused, and there's no such tab.
    let mut phone = Phone::new(Choice::Own);
    let watch = phone.takes_watch("shells.watch").0;
    phone.breaks(watch, Failure::Refused(code("agent_scoped_route")));
    let number = phone.takes_ask().0;
    let result = Err(Failure::Refused(code("agent_scoped_route")));
    phone.give(Event::Answer { number, result });
    assert_eq!(phone.list.as_ref().unwrap().state, ListState::NotOffered);
    phone.wait(600 * SECOND);
    assert!(
        phone.orders.is_empty(),
        "nothing is asked again in this session"
    );

    // A Fonso that has never run anything.
    let mut phone = Phone::new(Choice::Own);
    let watch = phone.takes_watch("shells.watch").0;
    phone.breaks(
        watch,
        Failure::Refused("fed_subscription_unsupported".into()),
    );
    let number = phone.takes_ask().0;
    phone.answer(number, &errors["unknown_agent"]);
    let list = phone.list.clone().unwrap();
    assert_eq!(
        (list.state, list.runs, list.rows.len()),
        (ListState::Current, Some(0), 0)
    );

    // An output that isn't there, or not in this way, leaves the rest of the page.
    let mut phone = Phone::with(&[runs("a")]);
    let output = phone.opens("a");
    phone.breaks(output, Failure::Refused(code("shell_not_found")));
    assert!(phone.page().has_no_output && phone.page().stop == StopButton::Offered);
    phone.wait(59 * SECOND);
    assert!(phone.asked().is_empty());
    let output = {
        phone.give(Event::CloseShell);
        phone.opens("a")
    };
    phone.breaks(output, Failure::Refused(code("invalid_params")));
    assert!(!phone.page().has_no_output);

    let refused = |name: &str| {
        let (mut phone, number) = stopping(&json!({"task_id": "a"}));
        phone.stop_ended(number, StopEnd::Refused(code(name)));
        (phone.page().stop, phone.page().said)
    };
    assert_eq!(refused("shells_read_only"), (StopButton::OnlyLooks, None));
    assert_eq!(refused("agent_scoped_route"), (StopButton::OnlyLooks, None));
    let not_confirmed = (StopButton::Offered, Some(StopSaid::NotConfirmed));
    assert_eq!(refused("invalid_params"), not_confirmed);
    assert_eq!(
        refused("shell_not_found"),
        (StopButton::Nothing, Some(StopSaid::NotListed))
    );
}
