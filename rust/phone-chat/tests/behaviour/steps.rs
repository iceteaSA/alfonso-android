//! The page of one step: what it shows at once and later, how it follows a command, and that it stops when it's closed.

use alfonso_chat::chat_levels::Level;
use phone_chat::{
    Aim, CallState, Copied, Event, Failure, FileKey, First, Origin, Says, StepAct, TextId, What,
    Whole, refused,
};
use serde_json::{Value, json};

use crate::desk::{Desk, page_of, page_with, whole};
use crate::over::{all_lines, joined};
use crate::phone::{PAGE, STUDIO};
use crate::world::World;
use phone_chat::fakes::{Chat, Computer};

/// A recorded answer, or with `.request` what was asked for it.
macro_rules! sample {
    ($name:literal) => {
        serde_json::from_str::<Value>(include_str!(concat!("../../fixtures/", $name, ".json")))
            .unwrap()
    };
    ($name:literal, $kind:literal) => {
        serde_json::from_str::<Value>(include_str!(concat!(
            "../../fixtures/",
            $name,
            $kind,
            ".json"
        )))
        .unwrap()
    };
}

const EXACT: &str = "session.transcript_page";

/* ------------------------------------------------------------- the recorded reads of a whole call */

/// Opens the only call of a recorded read, answers with it, and checks that the same was asked for.
fn read(answer: &Value, request: &Value) -> Desk {
    let params = &request["params"];
    let harness = params["harness"].as_str().unwrap_or("broca");
    let mut desk = Desk::open(
        harness,
        params["session"].as_str().unwrap(),
        &page_of(answer),
    );
    desk.tap(0);
    assert_eq!(desk.step().whole, Whole::Reading);
    assert!(desk.step().output.is_none());
    let (number, asked) = desk.take(EXACT);
    assert_eq!(
        (&asked["messageOrdinal"], &asked["session"]),
        (&params["messageOrdinal"], &params["session"])
    );
    assert!(asked.get("limit").is_none());
    desk.answer(number, Ok(answer));
    desk
}

macro_rules! read {
    ($name:literal) => {
        read(&sample!($name), &sample!($name, ".request"))
    };
}

fn content(answer: &Value) -> &str {
    answer["result"]["messages"][0]["parts"][0]["content"]
        .as_str()
        .unwrap()
}

#[test]
fn a_whole_call_brings_its_output_whatever_runner_has_it() {
    let reads = [
        (
            sample!("phone-reader-exact-reads-v1/01-opencode2-long-output"),
            sample!(
                "phone-reader-exact-reads-v1/01-opencode2-long-output",
                ".request"
            ),
        ),
        (
            sample!("phone-reader-exact-reads-v1/03-pi-long-output"),
            sample!("phone-reader-exact-reads-v1/03-pi-long-output", ".request"),
        ),
        (
            sample!("phone-reader-exact-reads-v1/05-broca-long-output"),
            sample!(
                "phone-reader-exact-reads-v1/05-broca-long-output",
                ".request"
            ),
        ),
    ];
    for (answer, request) in &reads {
        let desk = read(answer, request);
        let step = desk.step();
        assert_eq!((step.whole, step.place), (Whole::Here, Some((1, 1))));
        let First::Command { command, .. } = &step.first else {
            panic!("{:?}", step.first)
        };
        assert_eq!(command.whole.as_deref(), Some("cargo test --workspace"));
        let output = step.output.as_ref().unwrap();
        assert_eq!(
            (output.text.lines, output.text.bytes, output.earlier),
            (2_000, 94_000, 0)
        );
        assert_eq!((output.from, output.has_failed), (Origin::Stored, false));
        assert_eq!(
            joined(&all_lines(&desk.chats, TextId::Output)),
            content(answer)
        );
    }
}

#[test]
fn a_failed_call_says_why() {
    let reads = [
        read!("phone-reader-exact-reads-v1/02-opencode2-error"),
        read!("phone-reader-exact-reads-v1/04-pi-error"),
        read!("phone-reader-exact-reads-v1/06-broca-error"),
    ];
    for desk in reads {
        let output = desk.step().output.clone().unwrap();
        assert!(output.has_failed);
        assert_eq!(
            output.text.whole.unwrap(),
            "error[E0425]: cannot find value `limit` in this scope"
        );
    }
}

#[test]
fn a_result_that_is_not_stored_yet_is_no_failure() {
    let mut desk = read!("phone-reader-exact-reads-v1/07-broca-no-output-yet");
    assert_eq!(
        (desk.step().whole, &desk.step().output),
        (Whole::NotStored, &None)
    );
    let First::Command { command, .. } = &desk.step().first else {
        panic!()
    };
    assert_eq!(command.whole.as_deref(), Some("cargo test --release"));
    // Nothing is asked again and again. The chat says when there's a result.
    desk.wait(3_600_000);
    assert!(
        !desk
            .asked
            .iter()
            .any(|(_, operation, _)| *operation == EXACT)
    );
}

#[test]
fn what_a_tool_has_given_back_is_shown_by_its_kind() {
    let text = read!("phone-reader-tool-output-v1/01-text");
    assert_eq!(
        text.step().first,
        First::Read {
            path: "src/lib.rs".into(),
            lines: None
        }
    );
    assert_eq!(text.step().output.as_ref().unwrap().text.lines, 3);

    let json = read!("phone-reader-tool-output-v1/02-json");
    let First::Arguments(arguments) = &json.step().first else {
        panic!("{:?}", json.step().first)
    };
    assert_eq!(arguments.whole.as_deref(), Some(r#"{"path":"src/lib.rs"}"#));
    let output = json.step().output.clone().unwrap().text.whole;
    assert_eq!(
        output.as_deref(),
        Some(r#"{"symbols":[{"line":1,"name":"limit"}]}"#)
    );

    let denied = read!("phone-reader-tool-output-v1/03-denied")
        .step()
        .output
        .clone()
        .unwrap();
    assert!(denied.has_failed && denied.text.whole.unwrap() == "denied: the person declined");

    let error = read!("phone-reader-tool-output-v1/04-error")
        .step()
        .output
        .clone()
        .unwrap();
    assert!(error.has_failed && error.text.lines == 4);

    let desk = read!("phone-reader-tool-output-v1/05-picture-and-document");
    let step = desk.step();
    assert_eq!(
        joined(&all_lines(&desk.chats, TextId::Output)),
        "before-media\nafter-media\n"
    );
    let [picture] = &step.pictures[..] else {
        panic!("{:?}", step.pictures)
    };
    let key = "2bb3f6f7eb60006453f46d1a1f6fb72cb30be54fbe604d29a31a8a41cc0a5fe7";
    assert_eq!(
        picture.key,
        phone_documents::PictureKey::Checksum(key.into())
    );
    assert_eq!(
        (picture.size, picture.bytes),
        (Some((640, 160)), Some(4_749))
    );
    let [file] = &step.files[..] else {
        panic!("{:?}", step.files)
    };
    assert_eq!(
        (file.mime.as_deref(), file.bytes),
        (Some("application/pdf"), Some(584))
    );
    let opens = file.opens.as_ref().expect("a tap opens it");
    let sha256 = file.sha256.clone().unwrap();
    assert_eq!(opens.by, FileKey::Checksum(sha256));
}

/// The recorded answer has no name yet, so here its document gets one, and once more an empty one.
#[test]
fn a_file_that_a_call_has_given_back_shows_its_name() {
    let request = sample!(
        "phone-reader-tool-output-v1/05-picture-and-document",
        ".request"
    );
    let named = |name: &str| {
        let mut answer = sample!("phone-reader-tool-output-v1/05-picture-and-document");
        answer["result"]["messages"][0]["parts"][0]["media"][1]["name"] = name.into();
        let desk = read(&answer, &request);
        let [file] = &desk.step().files[..] else {
            panic!("{:?}", desk.step().files)
        };
        let opens = file.opens.as_ref().expect("a tap opens it");
        assert_eq!(opens.name.as_deref(), Some(&*file.name));
        file.name.clone()
    };
    assert_eq!(named("harvest-plan.pdf"), "harvest-plan.pdf");
    let kind = named("");
    assert!(!kind.is_empty() && kind != "harvest-plan.pdf", "{kind}");
}

#[test]
fn the_arrows_lead_through_a_recorded_page() {
    let mut desk = Desk::open(
        "broca",
        "alfonso:worker",
        &sample!("phone-reader-tool-output-v1/06-newest-page"),
    );
    let answers = [
        sample!("phone-reader-tool-output-v1/01-text"),
        sample!("phone-reader-tool-output-v1/02-json"),
        sample!("phone-reader-tool-output-v1/03-denied"),
        sample!("phone-reader-tool-output-v1/04-error"),
        sample!("phone-reader-tool-output-v1/05-picture-and-document"),
    ];
    desk.tap(0);
    for (nth, answer) in (1..).zip(&answers) {
        let step = desk.step();
        assert_eq!(step.place, Some((nth, 5)));
        assert_eq!((step.has_before, step.has_next), (nth > 1, nth < 5));
        assert!(step.size.is_some(), "the size is there before the output");
        let (number, asked) = desk.take(EXACT);
        assert_eq!(
            asked,
            json!({"messageOrdinal": nth * 2 - 1, "session": "alfonso:worker"})
        );
        desk.answer(number, Ok(answer));
        assert_eq!(
            joined(&all_lines(&desk.chats, TextId::Output)).trim_end(),
            content(answer).trim_end()
        );
        desk.give(Event::Step(StepAct::Next));
    }
    assert_eq!(desk.step().place, Some((5, 5)), "there is no sixth one");
    desk.give(Event::Step(StepAct::Before));
    assert_eq!(
        (desk.step().place, desk.step().whole),
        (Some((4, 5)), Whole::Reading)
    );
}

#[test]
fn what_the_runner_has_cut_says_so_in_its_own_words() {
    let mut desk = Desk::open(
        "broca",
        "alfonso:head",
        &sample!("phone-reader-tool-result-cut-v2/01-cut-on-page"),
    );
    desk.tap(0);
    let (number, _) = desk.take(EXACT);
    desk.answer(
        number,
        Ok(&sample!("phone-reader-tool-result-cut-v2/02-cut-on-exact")),
    );
    let lines = all_lines(&desk.chats, TextId::Output);
    assert_eq!(lines.len(), 2_001);
    assert_eq!(
        lines[2_000].text,
        "[The runner cut this result: 1 more line (65537 bytes) was left out.]"
    );
    assert!(!desk.step().output.as_ref().unwrap().has_failed);

    let mut desk = Desk::open(
        "broca",
        "alfonso:head",
        &sample!("phone-reader-tool-result-cut-v2/03-cut-line-page"),
    );
    desk.tap(0);
    let (number, _) = desk.take(EXACT);
    desk.answer(
        number,
        Ok(&sample!(
            "phone-reader-tool-result-cut-v2/04-cut-line-exact"
        )),
    );
    let lines = all_lines(&desk.chats, TextId::Output);
    assert_eq!(
        (lines.len(), lines[0].text.len(), lines[0].missing),
        (2, 2_000, 49_200)
    );
    assert_eq!(
        lines[1].text,
        "[The runner cut this result: 0 more lines (1 byte) were left out.]"
    );
}

/* ------------------------------------------------------------------- what was recorded at Agent Foundational Toolkit */

#[test]
fn a_call_shows_its_start_only_while_running() {
    let start = 1_799_999_998_000_i64;
    for (finished, expected) in [(false, start), (true, 0)] {
        let mut page = page_with(&[("bash", "cmd", json!({"command": "make"}), finished)]);
        page["result"]["messages"][0]["parts"][0]["startedAtMs"] = start.into();
        let mut desk = Desk::open("ses", "session-alf", &page);
        let rows = desk.chats.rows();
        let call = rows.iter().find_map(|row| match &row.says {
            Says::Call(call) => Some(call),
            _ => None,
        });
        assert_eq!(call.unwrap().began, expected);
        desk.tap(0);
        assert_eq!(desk.step().row.began, expected);
    }
}

/// A command that runs, with its page open and the watch of the Fonso's commands standing.
fn running(call: &str) -> (Desk, phone_chat::Number) {
    let page = page_with(&[("bash", call, json!({"command": "make"}), false)]);
    let mut desk = Desk::open("ses", "session-alf", &page);
    desk.tap(0);
    assert_eq!(desk.step().row.state, CallState::Runs);
    let (number, params) = desk.take("shells.watch");
    assert_eq!(
        params,
        json!({"agent_ids": [PAGE], "include_workers": false})
    );
    let (exact, _) = desk.take(EXACT);
    let mut unstored = page.clone();
    unstored["result"]["fullContentUnavailable"] = "not yet recorded".into();
    desk.answer(exact, Ok(&unstored));
    assert_eq!(desk.step().whole, Whole::NotStored);
    (desk, number)
}

#[test]
fn a_recorded_command_prints_on_its_page_while_it_runs() {
    let (mut desk, watch) = running("call-bash-9123456789abcdef");
    let list = sample!("../../phone-shells/fixtures/shells-v1/running-watch");
    let outputs = sample!("../../phone-shells/fixtures/shells-v1/running-output");
    desk.notice(watch, &list["reply"][0]);
    let First::Command { folder, .. } = &desk.step().first else {
        panic!()
    };
    assert_eq!(
        folder.as_deref(),
        Some("/work/project"),
        "the call didn't say where it runs, and Agent Foundational Toolkit does"
    );
    let (first, params) = desk.take("shells.output");
    assert_eq!(
        params,
        json!({"task_id": "bash-9123456789abcdef", "ansi": "strip"})
    );
    for entry in outputs[0]["reply"].as_array().unwrap() {
        desk.notice(first, entry);
    }
    let output = desk.step().output.clone().unwrap();
    assert_eq!(
        (output.from, output.text.whole.as_deref()),
        (Origin::Running, Some("Starting… "))
    );
    desk.notice(watch, &list["reply"][1]);

    // The watch breaks off, and the next one goes on from where this one was.
    desk.give(Event::WatchEnded {
        number: first,
        result: Err(Failure::RouteDead),
    });
    desk.wait(2_000);
    let (second, params) = desk.take("shells.output");
    let mut asked = outputs[1]["request"].clone();
    asked["ansi"] = "strip".into();
    assert_eq!(params, asked);
    for entry in outputs[1]["reply"].as_array().unwrap() {
        desk.notice(second, entry);
    }
    desk.wait(250);
    let output = desk.step().output.clone().unwrap();
    assert_eq!(
        (output.earlier, output.text.lines),
        (0, 2),
        "nothing is missing"
    );
    let lines = joined(&all_lines(&desk.chats, TextId::Output));
    assert_eq!(
        lines,
        "Starting… Preparing the foreground build.\nStill running: \n"
    );
}

#[test]
fn recorded_outputs_come_in_pieces_that_end_anywhere() {
    let outputs = sample!("../../phone-shells/fixtures/shells-v1/output");
    let expected = [
        (format!("{}€\u{0}green\n", "a".repeat(61)), 16),
        (format!("{}€\u{0}green\n", "a".repeat(61)), 16),
        ("Tests passed\n".into(), 0),
        ("o\n".repeat(32_768), 16),
    ];
    for (output, (text, earlier)) in outputs.as_array().unwrap().iter().zip(expected) {
        let text = text.replace('\u{0}', "");
        let row = &output["reply"].as_array().unwrap().last().unwrap()["row"];
        let (mut desk, watch) = running(row["call_id"].as_str().unwrap());
        let mut now = row.clone();
        // The second one is a worker's. Its row differs in nothing else.
        now["session"] = "session-alf".into();
        now["state"] = "running".into();
        desk.notice(watch, &json!({"type": "resync", "reason": "initial", "part": 0, "final": true, "rows": [now]}));
        let (number, _) = desk.take("shells.output");
        for entry in output["reply"].as_array().unwrap() {
            desk.notice(number, entry);
        }
        let step = desk.step();
        let shown = step.output.as_ref().unwrap();
        assert_eq!(shown.earlier, earlier);
        assert_eq!(joined(&all_lines(&desk.chats, TextId::Output)), text);
        let is_screen = row["kind"] == "pty";
        assert_eq!(
            shown.from,
            if is_screen {
                Origin::Screen
            } else {
                Origin::Running
            }
        );
        let end = step.end.as_ref().unwrap();
        assert_eq!((end.code, end.why.as_deref()), (Some(0), Some("exited")));
        // The stored result takes over now.
        desk.take(EXACT);
    }
}

#[test]
fn recorded_lists_of_commands_are_read_whatever_they_hold() {
    let (mut desk, watch) = running("call-bash-3123456789abcdef");
    for notice in sample!("../../phone-shells/fixtures/shells-v1/watch")["reply"]
        .as_array()
        .unwrap()
    {
        desk.notice(watch, notice);
    }
    // It was queued on a build server, ran, ended and was taken off the list.
    let (_, params) = desk.take("shells.output");
    assert_eq!(params["task_id"], "bash-3123456789abcdef");
    let rows = &sample!("../../phone-shells/fixtures/shells-v1/list")["reply"]["rows"];
    desk.notice(
        watch,
        &json!({"type": "resync", "reason": "lagged", "part": 0, "final": true, "rows": rows}),
    );
    for stop in sample!("../../phone-shells/fixtures/shells-v1/stop")
        .as_array()
        .unwrap()
    {
        desk.notice(
            watch,
            &json!({"type": "upsert", "row": stop["reply"]["row"]}),
        );
    }
    assert!(desk.over.step.is_some());
}

#[test]
fn a_list_whose_parts_come_in_the_wrong_order_is_asked_for_again() {
    let (mut desk, watch) = running("one");
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 0, "final": false, "rows": []}),
    );
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 2, "final": true, "rows": []}),
    );
    assert!(desk.given_up.contains(&watch));
    desk.wait(1_000);
    desk.take("shells.watch");
}

#[test]
fn without_code_tools_a_command_simply_runs() {
    let errors = sample!("../../phone-shells/fixtures/shells-v1/errors");
    for (what, is_output) in [
        ("agent_scoped_route", false),
        ("invalid_params", false),
        ("shell_not_found", true),
    ] {
        let error = &errors[what];
        let refusal = refused(
            error["code"].as_str().unwrap(),
            error["message"].as_str().unwrap(),
            None,
        );
        let (mut desk, watch) = running("one");
        let number = if is_output {
            let row = json!({"task_id": "t", "session": "session-alf", "call_id": "one", "state": "running", "kind": "foreground"});
            desk.notice(
                watch,
                &json!({"type": "resync", "part": 0, "final": true, "rows": [row]}),
            );
            desk.take("shells.output").0
        } else {
            watch
        };
        desk.give(Event::WatchEnded {
            number,
            result: Err(refusal),
        });
        desk.wait(3_600_000);
        assert_eq!(
            (desk.step().whole, &desk.step().row.state),
            (Whole::NotStored, &CallState::Runs)
        );
        assert!(
            !desk
                .asked
                .iter()
                .any(|(_, operation, _)| operation.starts_with("shells.output"))
        );
        assert_eq!(
            desk.asked
                .iter()
                .filter(|(_, operation, _)| *operation == "shells.watch")
                .count(),
            0,
            "{what}"
        );
    }
}

/* ---------------------------------------------------------------------------------- large outputs */

fn large() -> [String; 3] {
    let line = format!("{}\n", "0123456789".repeat(4));
    let one = "x".repeat(4 << 20);
    // The letters are cut by any limit that counts bytes.
    let letters = "añ漢👩\u{200D}🚀e\u{301}".repeat(200_000);
    [one, line.repeat(100_000), letters]
}

#[test]
fn an_output_of_four_megabytes_stays_here_and_the_screen_gets_windows() {
    for text in large() {
        let page = page_with(&[("bash", "one", json!({"command": "make"}), true)]);
        let mut desk = Desk::open("ses", "s", &page);
        desk.tap(0);
        let (number, _) = desk.take(EXACT);
        desk.answer(number, Ok(&whole(&page, &[&text])));
        let step = format!("{:?}", desk.step());
        assert!(
            step.len() < 4_000,
            "{} bytes cross with the page",
            step.len()
        );
        let held = desk.chats.step_work();
        assert_eq!(held, text.len() + "make".len(), "it's held once");
        let output = desk.step().output.clone().unwrap().text;
        assert_eq!(
            (output.bytes, output.lines),
            (text.len() as u64, text.lines().count() as u64)
        );
        let lines = all_lines(&desk.chats, TextId::Output);
        for (line, whole) in lines.iter().zip(text.lines()) {
            assert!(
                whole.starts_with(&line.text),
                "nothing is cut inside of a letter"
            );
            assert!(line.text.len() <= 2_000);
            assert_eq!(
                line.text.len() as u64 + line.missing,
                whole.len() as u64,
                "it says how much is missing"
            );
            assert!(line.missing == 0 || !line.text.ends_with('\u{200D}'));
        }
        // From the end upwards, as a person does who wants to know how it ended.
        let last = desk
            .chats
            .step_lines_before(TextId::Output, output.lines + 1)
            .unwrap();
        crate::over::check(&last);
        assert_eq!(last.lines.last().unwrap().number, output.lines);
        assert_eq!(
            desk.chats.step_copy(TextId::Output),
            Some(Copied::TooLarge(text.len() as u64))
        );
        assert_eq!(
            desk.chats.step_text(TextId::Output),
            Some(&*text),
            "for a file to share"
        );
    }
}

#[test]
fn of_a_running_output_a_quarter_of_a_megabyte_is_held() {
    for text in large() {
        let (mut desk, watch) = running("one");
        let row = json!({
            "task_id": "t", "session": "session-alf", "call_id": "one", "state": "running", "kind": "foreground",
            "output_bytes": {"stdout": 0, "stderr": 0},
        });
        desk.notice(
            watch,
            &json!({"type": "resync", "part": 0, "final": true, "rows": [row]}),
        );
        let (number, _) = desk.take("shells.output");
        desk.notice(
            number,
            &json!({"type": "start", "task_id": "t", "ansi": "strip"}),
        );
        let mut at = 0;
        let mut most = 0;
        while at < text.len() {
            let to = (at + 16_384).min(text.len());
            let to = (at..=to)
                .rev()
                .find(|to| text.is_char_boundary(*to))
                .unwrap();
            let chunk = json!({"type": "chunk", "stream": "stdout", "offset": at, "end_offset": to, "text": &text[at..to]});
            desk.notice(number, &chunk);
            most = most.max(desk.chats.step_work());
            at = to;
        }
        assert!(most <= 256 * 1024 + 4, "{most} bytes are held");
        desk.wait(250);
        let output = desk.step().output.clone().unwrap();
        let held = desk.chats.step_text(TextId::Output).unwrap();
        assert_eq!(
            output.earlier + held.len() as u64,
            text.len() as u64,
            "it says how much came before"
        );
        assert!(text.ends_with(held));
        assert!(held.len() > 200 * 1024);
        // The numbers of the lines are those of the whole output.
        let lines = all_lines(&desk.chats, TextId::Output);
        assert_eq!(lines.last().unwrap().number, text.lines().count() as u64);
        assert!(
            matches!(desk.chats.step_copy(TextId::Output), Some(Copied::Text { missing, .. }) if missing == output.earlier)
        );
    }
}

#[test]
fn a_printing_command_is_drawn_four_times_a_second_at_most() {
    let (mut desk, watch) = running("one");
    let row = json!({"task_id": "t", "session": "session-alf", "call_id": "one", "state": "running", "kind": "foreground"});
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 0, "final": true, "rows": [row]}),
    );
    let (number, _) = desk.take("shells.output");
    let before = desk.over.drawn.len();
    for nth in 0..1_000 {
        let chunk = json!({"type": "chunk", "stream": "stdout", "offset": nth, "end_offset": nth + 1, "text": "x"});
        desk.notice(number, &chunk);
        desk.wait(10);
    }
    let drawn = desk.over.drawn[before..].to_vec();
    assert!(
        (40..=41).contains(&drawn.len()),
        "{} times in ten seconds",
        drawn.len()
    );
    assert!(drawn.windows(2).all(|two| two[1] - two[0] >= 250));
    desk.wait(250);
    assert_eq!(
        desk.step().output.as_ref().unwrap().text.bytes,
        1_000,
        "the last piece is drawn, too"
    );
    let rests = desk.over.drawn.len();
    desk.wait(3_600_000);
    assert_eq!(desk.over.drawn.len(), rests);
}

#[test]
fn whatever_is_missing_in_the_middle_says_so() {
    let (mut desk, watch) = running("one");
    let row = json!({"task_id": "t", "session": "session-alf", "call_id": "one", "state": "running", "kind": "foreground"});
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 0, "final": true, "rows": [row]}),
    );
    let (number, _) = desk.take("shells.output");
    let chunk = |stream: &str, from: u64, to: u64, text: &str| {
        json!({
            "type": "chunk", "stream": stream, "offset": from, "end_offset": to, "text": text,
        })
    };
    for piece in [
        chunk("stdout", 0, 5, "one\r"),
        chunk("stdout", 5, 9, "\ntwo"),
        // Colors that were left, and a program that draws its progress in one line.
        chunk("stderr", 0, 9, " \u{1b}[31mred\u{1b}[0m\r10%\r20%"),
        // This one has come already.
        chunk("stdout", 0, 9, "one\r\ntwo"),
        chunk("stdout", 29, 34, "three"),
        chunk(
            "stdout",
            34,
            90,
            "[output withheld: masking context unavailable]",
        ),
        chunk("stdout", 90, 94, "four"),
    ] {
        desk.notice(number, &piece);
    }
    desk.wait(250);
    let lines = all_lines(&desk.chats, TextId::Output);
    let shown: Vec<(&str, &What)> = lines.iter().map(|line| (&*line.text, &line.what)).collect();
    let expected = [
        ("one", &What::Plain),
        ("two red", &What::Plain),
        ("10%", &What::Plain),
        ("20%", &What::Plain),
        ("", &What::Lost(20)),
        ("three", &What::Plain),
        ("", &What::Withheld),
        ("four", &What::Plain),
    ];
    assert_eq!(shown, expected);
}

/* ------------------------------------------------------------------------- a command from its start to its end */

fn call_row(world: &World, nth: usize) -> String {
    let rows = world.phone.screen.rows.iter();
    let mut calls = rows.filter_map(|row| match &row.says {
        Says::Call(call) => call.call.clone(),
        _ => None,
    });
    calls.nth(nth).expect("a call")
}

fn tap(world: &mut World, nth: usize) {
    let call = call_row(world, nth);
    world.give(Event::Step(StepAct::Open { call }));
    world.phone.fetch();
}

fn step(world: &World) -> &phone_chat::Step {
    world.phone.over.step.as_ref().expect("an open step")
}

fn output(world: &World) -> String {
    joined(&all_lines(&world.phone.chats, TextId::Output))
}

fn chat_that_works() -> World {
    let mut chat = Chat::new("ses", "one");
    chat.fill(4, || "hello".into());
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.write(|chat| chat.person("Run it."));
    world.run(1_000);
    world
}

#[test]
fn a_command_is_followed_from_its_first_word_to_its_stored_result() {
    let mut world = chat_that_works();
    world.write(|chat| chat.run("make", "foreground"));
    world.run(500);
    tap(&mut world, 0);
    // At once there's what the row knows, before anything is answered.
    assert_eq!(
        (&*step(&world).row.title, &step(&world).row.state),
        ("make", &CallState::Runs)
    );
    let First::Command { command, .. } = &step(&world).first else {
        panic!()
    };
    assert_eq!(command.whole.as_deref(), Some("make"));
    assert_eq!(
        step(&world).whole,
        Whole::NotStored,
        "a live call isn't stored, so nobody asks for it"
    );
    let page = step(&world).call.clone();

    let mut all = String::new();
    for nth in 0..200 {
        let line = format!("line {nth} says ñandú and more\n");
        all.push_str(&line);
        world.write(|chat| chat.prints(&line));
        match nth {
            40 => {
                world.studio().restart_tools();
                world.send_notices(STUDIO);
            }
            80 => world.disconnect(STUDIO),
            90 => world.connect(STUDIO),
            120 => {
                world.write(Chat::store_step);
            }
            _ => {}
        }
        world.run(97);
        if let Some(shown) = &step(&world).output {
            assert_eq!(shown.earlier, 0);
            assert!(
                all.starts_with(output(&world).trim_end_matches('\n')),
                "nothing comes twice and nothing is missing"
            );
        }
        assert_eq!(step(&world).call, page, "it's the same page all the time");
    }
    world.run(3_000);
    assert_eq!(step(&world).output.as_ref().unwrap().from, Origin::Running);
    world.write(Chat::end_call);
    world.run(3_000);
    let shown = step(&world).output.clone().unwrap();
    assert_eq!(
        (step(&world).whole, shown.from, shown.shift),
        (Whole::Here, Origin::Stored, 0)
    );
    assert_eq!(output(&world), all);
    assert_eq!(
        (&step(&world).call, step(&world).end.as_ref().unwrap().code),
        (&page, Some(0))
    );
    assert!(
        !world
            .watches
            .values()
            .any(|(_, operation)| *operation == "shells.output")
    );
}

#[test]
fn the_place_in_a_long_output_stays_when_the_stored_one_takes_over() {
    let mut world = chat_that_works();
    world.write(|chat| chat.run("make", "foreground"));
    world.write(|chat| {
        let lines: String = (1..=20_000).map(|nth| format!("line {nth}\n")).collect();
        chat.prints(&lines)
    });
    world.run(500);
    tap(&mut world, 0);
    world.run(1_000);
    let shown = step(&world).output.clone().unwrap();
    assert!(shown.earlier > 100_000, "only the last 64 KB have come");
    let some = shown.text.first + 500;
    let read = world
        .phone
        .chats
        .step_lines(TextId::Output, some)
        .unwrap()
        .lines[0]
        .text
        .clone();
    world.write(Chat::store_step);
    world.write(Chat::end_call);
    world.run(3_000);
    let shown = step(&world).output.clone().unwrap();
    assert_eq!(
        (shown.from, shown.earlier, shown.text.lines),
        (Origin::Stored, 0, 20_000)
    );
    let there = some.checked_add_signed(shown.shift).unwrap();
    let line = &world
        .phone
        .chats
        .step_lines(TextId::Output, there)
        .unwrap()
        .lines[0];
    assert_eq!((&line.text, line.number), (&read, there));
}

/// The sheet is drawn four times a second at most, and a long output lets its oldest lines go as often as it has to. What the
/// screen has fits together all the same: its text, and how much came before that.
#[test]
fn an_output_that_lets_lines_go_between_two_drawings_fits_together_on_the_screen() {
    let mut world = chat_that_works();
    world.write(|chat| chat.run("make", "foreground"));
    world.run(500);
    tap(&mut world, 0);
    world.run(1_000);
    let call = world.studio().chat().shells[0].call.clone();
    let mut was_let_go = false;
    for nth in 0..40 {
        let lines: String = (0..2_000)
            .map(|at| format!("line {nth} {at} ñ\n"))
            .collect();
        world.write(|chat| chat.prints(&lines));
        world.run(60);
        if let Some(output) = &step(&world).output {
            was_let_go |= output.earlier > 0;
            let chat = world.links[&STUDIO].computer.chats.values().next();
            let over = &world.phone.over;
            over.check_output(chat.unwrap(), &call);
        }
    }
    assert!(was_let_go, "it never was long enough");
}

#[test]
fn a_command_in_the_background_goes_on_after_its_call() {
    let mut world = chat_that_works();
    world.write(|chat| chat.run("serve", "background"));
    world.write(|chat| chat.prints("listening on 8080, and then some more words\n"));
    world.write(Chat::store_step);
    world.write(Chat::end_call);
    world.write(Chat::rest);
    world.run(500);
    tap(&mut world, 0);
    world.run(1_000);
    let now = step(&world);
    assert_eq!(
        (now.whole, &now.row.state),
        (Whole::Here, &CallState::RunsBehind)
    );
    assert_eq!(now.output.as_ref().unwrap().from, Origin::Running);
    assert!(output(&world).starts_with("listening"));
    world.write(|chat| chat.prints("a visitor came\n"));
    world.write(Chat::ends_behind);
    world.run(1_000);
    // Nothing takes its place, because nothing else has it.
    let now = step(&world);
    assert_eq!(
        (&now.row.state, now.output.as_ref().unwrap().from),
        (&CallState::Over, Origin::Running)
    );
    assert!(now.end.is_some());
    assert!(output(&world).ends_with("a visitor came\n"));
}

#[test]
fn a_finished_command_is_not_called_running_for_a_moment() {
    // The result is stored before Agent Foundational Toolkit has said that the command is over.
    let (mut desk, watch) = running("one");
    let page = page_with(&[("bash", "one", json!({"command": "make"}), true)]);
    let row = |state: &str, revision: u64| {
        json!({
            "task_id": "t", "session": "session-alf", "call_id": "one", "state": state, "kind": "foreground", "revision": revision,
        })
    };
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 0, "final": true, "rows": [row("running", 1)]}),
    );
    desk.write(|chat| {
        chat.messages = page["result"]["messages"].as_array().unwrap().clone();
        chat.busy = false;
    });
    let (number, _) = desk.take(EXACT);
    desk.answer(number, Ok(&whole(&page, &["done"])));
    assert_ne!(desk.step().row.state, CallState::RunsBehind);
    desk.wait(500);
    desk.notice(watch, &json!({"type": "upsert", "row": row("ended", 2)}));
    desk.wait(10_000);
    assert_ne!(desk.step().row.state, CallState::RunsBehind);
    assert_eq!(desk.step().output.as_ref().unwrap().from, Origin::Stored);

    // One that is still running two seconds later goes on in the background, whatever it was begun as.
    desk.notice(watch, &json!({"type": "upsert", "row": row("running", 3)}));
    desk.wait(1_900);
    assert_ne!(desk.step().row.state, CallState::RunsBehind);
    desk.wait(200);
    assert_eq!(desk.step().row.state, CallState::RunsBehind);
}

/* ------------------------------------------------------------------------------- trouble, and the end */

#[test]
fn a_lost_answer_is_asked_for_once_more_and_then_it_says_so() {
    let page = page_with(&[("read", "one", json!({"path": "a.rs"}), true)]);
    let mut desk = Desk::open("ses", "s", &page);
    desk.tap(0);
    let (first, _) = desk.take(EXACT);
    desk.give(Event::TooSlow { number: first });
    assert_eq!(desk.step().whole, Whole::Reading);
    let (second, _) = desk.take(EXACT);
    desk.give(Event::TooSlow { number: second });
    assert_eq!(desk.step().whole, Whole::Failed);
    assert_eq!(
        desk.step().first,
        First::Read {
            path: "a.rs".into(),
            lines: None
        },
        "what the chat holds stays"
    );
    desk.wait(3_600_000);
    assert!(
        !desk
            .asked
            .iter()
            .any(|(_, operation, _)| *operation == EXACT)
    );
    desk.give(Event::Step(StepAct::Again));
    let (third, _) = desk.take(EXACT);
    desk.answer(third, Ok(&whole(&page, &["fine"])));
    assert_eq!(desk.step().whole, Whole::Here);
}

#[test]
fn without_a_connection_it_says_so_at_once_and_reads_when_it_is_back() {
    let page = page_with(&[("read", "one", json!({"path": "a.rs"}), true)]);
    let mut desk = Desk::open("ses", "s", &page);
    desk.give(Event::Session {
        computer: STUDIO,
        session: None,
    });
    desk.asked.clear();
    desk.tap(0);
    assert_eq!(desk.step().whole, Whole::Failed);
    desk.give(Event::Session {
        computer: STUDIO,
        session: Some(2),
    });
    assert_eq!(desk.step().whole, Whole::Reading);
    let (number, _) = desk.take(EXACT);
    desk.answer(number, Ok(&whole(&page, &["fine"])));
    assert_eq!(desk.step().whole, Whole::Here);
}

#[test]
fn an_answer_with_another_message_or_two_such_calls_is_none() {
    let page = page_with(&[("read", "one", json!({"path": "a.rs"}), true)]);
    let mut other = whole(&page, &["another one"]);
    other["result"]["messages"][0]["messageId"] = "m2".into();
    let mut twice = whole(&page, &["one of two"]);
    let part = twice["result"]["messages"][0]["parts"][0].clone();
    twice["result"]["messages"][0]["parts"]
        .as_array_mut()
        .unwrap()
        .push(part);
    for answer in [other, twice] {
        let mut desk = Desk::open("ses", "s", &page);
        desk.tap(0);
        let (number, _) = desk.take(EXACT);
        desk.answer(number, Ok(&answer));
        assert_eq!(
            (desk.step().whole, &desk.step().output),
            (Whole::Failed, &None)
        );
    }
}

#[test]
fn nothing_is_asked_for_once_the_page_is_closed() {
    let (mut desk, watch) = running("one");
    let row = json!({"task_id": "t", "session": "session-alf", "call_id": "one", "state": "running", "kind": "foreground"});
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 0, "final": true, "rows": [row]}),
    );
    let (output, _) = desk.take("shells.output");
    desk.give(Event::Step(StepAct::Closed));
    assert!(desk.given_up.contains(&watch) && desk.given_up.contains(&output));
    assert!(desk.over.step.is_none());
    desk.wait(3_600_000);
    assert!(
        desk.asked
            .iter()
            .all(|(_, operation, _)| operation.ends_with("_watch")),
        "{:?}",
        desk.asked
    );

    // An answer that is on its way isn't waited for either.
    desk.tap(0);
    let (number, _) = desk.take(EXACT);
    desk.give(Event::Left);
    assert!(desk.given_up.contains(&number));
    assert!(!desk.chats.is_step_open());
}

fn calls(world: &World) -> u32 {
    let rows = world.phone.screen.rows.iter();
    let calls = rows.filter(|row| matches!(row.says, Says::Call(_)));
    u32::try_from(calls.count()).unwrap()
}

#[test]
fn the_number_stays_right_while_the_chat_grows_at_both_ends() {
    let mut chat = Chat::new("ses", "one");
    for nth in 0..150 {
        chat.words("w ");
        chat.call(&format!("{nth}.rs"));
        chat.end_live_call();
        chat.store_step();
    }
    chat.person("Go on.");
    let mut world = World::new(Computer::with(chat));
    // At this level no call has a row of its own.
    world.give(Event::Open {
        page: PAGE.into(),
        at: Some(crate::phone::address(STUDIO, &("ses".into(), "one".into()))),
        level: Level::Everything,
        aim: Aim::Usual,
    });
    world.run(2_000);
    let count = calls(&world);
    let last = world
        .phone
        .screen
        .rows
        .iter()
        .filter(|row| matches!(row.says, Says::Call(_)))
        .count()
        - 1;
    tap(&mut world, last);
    world.run(1_000);
    assert_eq!(step(&world).place, Some((count, count)));
    let page = step(&world).call.clone();
    world.give(Event::Shows {
        page: PAGE.into(),
        level: Level::Conversation,
    });
    world.run(500);
    assert_eq!(
        step(&world).place,
        Some((count, count)),
        "a level hides rows and no calls"
    );

    // The Fonso calls something, and older messages come.
    world.write(|chat| chat.call("new.rs"));
    world.run(500);
    assert_eq!(step(&world).place, Some((count, count + 1)));
    world.write(Chat::store_step);
    world.run(500);
    assert_eq!(step(&world).place, Some((count, count + 1)));
    world.give(Event::Shows {
        page: PAGE.into(),
        level: Level::Everything,
    });
    let held = calls(&world);
    for _ in 0..3 {
        world.sees(0, 5, false);
        world.run(3_000);
    }
    assert!(calls(&world) > held + 10, "older messages have come");
    let (nth, all) = step(&world).place.unwrap();
    assert_eq!(
        (all - nth, step(&world).call.clone()),
        (1, page.clone()),
        "it's the last but one as before"
    );

    // The arrow leads over what the level hides, too.
    world.give(Event::Step(StepAct::Before));
    world.phone.fetch();
    assert_eq!(step(&world).place, Some((nth - 1, all)));
    world.give(Event::Step(StepAct::Next));
    world.phone.fetch();
    assert_eq!(
        (step(&world).place, &step(&world).call),
        (Some((nth, all)), &page)
    );
}

#[test]
fn the_chat_underneath_does_not_notice() {
    let story = |looks: bool| {
        let mut chat = Chat::new("ses", "one");
        chat.fill(60, || "some words".into());
        let mut world = World::new(Computer::with(chat));
        world.open(Aim::Usual);
        world.write(|chat| chat.person("Run it."));
        world.write(|chat| chat.run("make", "foreground"));
        world.run(2_000);
        for nth in 0..40 {
            if looks {
                match nth {
                    0 => tap(&mut world, 0),
                    5 => world.give(Event::Step(StepAct::Before)),
                    8 => world.give(Event::Step(StepAct::Next)),
                    15 => world.give(Event::Step(StepAct::Closed)),
                    20 => {
                        world.give(Event::Search(phone_chat::SearchAct::Open(PAGE.into())));
                        world.give(Event::Search(phone_chat::SearchAct::Types("words".into())));
                    }
                    30 => world.give(Event::Search(phone_chat::SearchAct::Closed)),
                    _ => {}
                }
            }
            world.write(|chat| match nth % 4 {
                0 => drop(chat.prints("more\n")),
                1 => drop(chat.words("word ")),
                2 => drop(chat.call("a.rs")),
                _ => drop(chat.store_step()),
            });
            world.run(150);
        }
        world.run(5_000);
        world.phone.screen.batches
    };
    assert_eq!(story(true), story(false));
}

/* ------------------------------------------------------------------------------------- what it costs */

#[test]
fn one_more_word_of_a_reply_costs_an_open_step_nothing() {
    let mut chat = Chat::new("ses", "one");
    chat.fill(60, || "w".into());
    chat.person("Go on.");
    chat.call("a.rs");
    chat.words("word ");
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(2_000);
    tap(&mut world, 0);
    world.run(1_000);
    let drawn = world.phone.over.drawn.len();
    for _ in 0..100 {
        world.write(|chat| chat.words("word "));
        world.run(50);
    }
    assert_eq!(
        world.phone.over.drawn.len(),
        drawn,
        "nothing of the page is new"
    );
}

/// The command `one` runs and hasn't printed anything. With the watch of its output.
fn runs_without_a_word() -> (Desk, phone_chat::Number) {
    let (mut desk, watch) = running("one");
    let row = json!({"task_id": "t", "session": "session-alf", "call_id": "one", "state": "running", "kind": "foreground"});
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 0, "final": true, "rows": [row]}),
    );
    let (number, _) = desk.take("shells.output");
    (desk, number)
}

/// The command `one` runs, and this many lines are printed, in pieces as Agent Foundational Toolkit sends them.
fn prints(lines: std::ops::RangeInclusive<u32>) -> (Desk, phone_chat::Number, usize) {
    let (mut desk, number) = runs_without_a_word();
    let at = print(&mut desk, number, 0, lines);
    (desk, number, at)
}

fn print(
    desk: &mut Desk,
    number: phone_chat::Number,
    at: usize,
    lines: std::ops::RangeInclusive<u32>,
) -> usize {
    let text: String = lines.map(|nth| format!("line {nth}\n")).collect();
    let mut from = 0;
    while from < text.len() {
        let to = text.len().min(from + 16_384);
        let chunk = json!({
            "type": "chunk", "stream": "stdout", "offset": at + from, "end_offset": at + to, "text": &text[from..to],
        });
        desk.notice(number, &chunk);
        from = to;
    }
    at + text.len()
}

/// The oldest lines go in the middle of a quarter of a second, and nothing is drawn for that. Whoever scrolls up just then must
/// get the lines that they ask for.
#[test]
fn a_line_asked_for_between_two_drawings_is_the_line_of_its_number() {
    let (mut desk, number, at) = prints(1..=20_000);
    desk.wait(1_000);
    let mut at = at;
    for thousand in 20..80 {
        at = print(
            &mut desk,
            number,
            at,
            thousand * 1_000 + 1..=(thousand + 1) * 1_000,
        );
        let first = desk.chats.step_lines(TextId::Output, 0).unwrap().lines[0].number;
        for asked in [first + 1, first + 700, first + 12_345] {
            let window = desk.chats.step_lines(TextId::Output, asked).unwrap();
            let line = &window.lines[0];
            assert_eq!(line.text, format!("line {}", line.number));
            assert!(line.number <= asked);
        }
    }
    assert!(at > 512 * 1024, "lines have gone");
}

/// A screen that takes its time gets the page as it is by then, with all that was printed since. Its facts have to be about that text:
/// one that had a single line a moment ago can have three now.
#[test]
fn a_page_that_is_fetched_late_counts_the_lines_that_it_has() {
    let (mut desk, number) = runs_without_a_word();
    desk.wait(1_000);
    let mut from = 0;
    for text in ["one line", " and more\ntwo\nthree"] {
        let to = from + text.len();
        let body = json!({"type": "chunk", "stream": "stdout", "offset": from, "end_offset": to, "text": text});
        // The desk would fetch the page after each of them.
        let body = serde_json::to_vec(&body).unwrap();
        desk.chats.handle(Event::Notice { number, body }, desk.now);
        from = to;
    }
    let output = desk.chats.step().and_then(|step| step.output);
    let text = output.expect("it has printed").text;
    assert_eq!((text.lines, text.whole), (3, None));
    let drawn = desk.over.drawn.len();
    desk.wait(1_000);
    assert_eq!(desk.over.drawn.len(), drawn, "the screen has all of it");
}

#[test]
fn a_text_has_another_number_only_when_it_is_another_text() {
    let mut world = chat_that_works();
    world.write(|chat| chat.run("make", "foreground"));
    world.write(|chat| chat.prints("one of them\nand a second line that is long enough\n"));
    world.run(500);
    tap(&mut world, 0);
    world.run(1_000);
    let numbers = |world: &World| -> Vec<u64> {
        step(world).texts().iter().map(|text| text.number).collect()
    };
    let shown = numbers(&world);
    let [command, printed] = shown[..] else {
        panic!("{shown:?}")
    };
    assert!(command > 0 && printed > 0 && command != printed);
    world.write(|chat| chat.prints(&"many more words come out of it\n".repeat(20_000)));
    world.run(1_000);
    assert_eq!(
        numbers(&world),
        [command, printed],
        "it has only grown, and lost its beginning"
    );
    world.write(Chat::store_step);
    world.write(Chat::end_call);
    world.run(3_000);
    let stored = numbers(&world);
    assert_eq!(stored[0], command, "the whole call has the same command");
    assert!(!shown.contains(&stored[1]), "{stored:?} after {shown:?}");
    let chats = &world.phone.chats;
    assert!(chats.has_step_text(TextId::Output, stored[1]));
    assert!(!chats.has_step_text(TextId::Output, printed));
}

/// The chat closes its watch in the back, and the page of a step closes its two. In front the output goes on from its last byte.
#[test]
fn in_the_back_nothing_is_asked_for_a_step_and_its_output_goes_on_afterwards() {
    let (mut desk, number, at) = prints(1..=10);
    desk.asked.clear();
    desk.give(Event::Back);
    assert!(desk.given_up.contains(&number));
    assert!(desk.asked.is_empty());
    desk.wait(3_600_000);
    assert!(desk.asked.is_empty(), "{:?}", desk.asked);
    let output = desk.step().output.clone().unwrap();
    assert_eq!(
        (output.from, output.text.lines),
        (Origin::Running, 10),
        "the page stays"
    );
    desk.give(Event::Front);
    let (watch, _) = desk.take("shells.watch");
    let row = json!({"task_id": "t", "session": "session-alf", "call_id": "one", "state": "running", "kind": "foreground"});
    desk.notice(
        watch,
        &json!({"type": "resync", "part": 0, "final": true, "rows": [row]}),
    );
    let (_, params) = desk.take("shells.output");
    assert_eq!(params["from_offset"]["stdout"], at);
}

/// Words flow into a chat that something lies over. It's drawn less often, and nothing of it is missing afterwards.
#[test]
fn a_covered_chat_is_drawn_four_times_a_second_and_is_up_to_date_at_once() {
    let mut drawn = Vec::new();
    let mut behind = Vec::new();
    for is_covered in [false, true] {
        let mut world = chat_that_works();
        world.run(5_000);
        world.give(Event::Covered(is_covered));
        world.run(1_000);
        let before = world.phone.screen.batches.len();
        for _ in 0..100 {
            world.write(|chat| chat.words("word "));
            world.run(40);
        }
        drawn.push(world.phone.screen.batches.len() - before);
        world.give(Event::Covered(false));
        world.phone.fetch();
        let words = |text: Vec<String>| text.join(" ").matches("word").count();
        behind.push(100 - words(world.phone.text()));
        world.run(2_000);
        assert_eq!(words(world.phone.text()), 100);
    }
    // The newest words appear at the pace of reading, here as there.
    assert!(behind[1] <= behind[0] + 7, "{behind:?} words behind");
    let [open, covered] = drawn[..] else {
        unreachable!()
    };
    assert!(
        open > 80 && covered <= 18,
        "{open} batches, and {covered} under a page"
    );
}
