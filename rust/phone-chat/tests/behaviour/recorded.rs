//! The recorded answers of Chat Views, played to the phone as they are.

use serde_json::{Value, json};

use crate::desk::{BIRCH, Desk};
use crate::phone::{PAGE, line, settled};
use phone_chat::{CallState, Event, Level, PeerThread, Row, Says, Tone, Window};

macro_rules! recorded {
    ($name:literal) => {
        serde_json::from_str::<Value>(include_str!(concat!("../../fixtures/", $name, ".json")))
            .unwrap()
    };
}

/// The rows of a chat whose watch says this, one answer after the other.
fn plays(answers: &[Value]) -> Vec<Row> {
    plays_at(answers, Level::Everything)
}

fn plays_at(answers: &[Value], level: Level) -> Vec<Row> {
    play_on_desk(answers, level).chats.rows()
}

fn play_on_desk(answers: &[Value], level: Level) -> Desk {
    let mut desk = Desk::before_the_opening("ses", "one");
    if level != Level::Everything {
        desk.give(Event::Shows {
            page: PAGE.into(),
            level,
        });
    }
    play_on(desk, answers)
}

fn play_on(mut desk: Desk, answers: &[Value]) -> Desk {
    let (number, _) = desk.take("session.chat_watch");
    for (nth, answer) in answers.iter().enumerate() {
        // The first answer of a watch stands in a member of its own, and a notice doesn't.
        let first = json!({ "result": answer });
        desk.notice(number, if nth == 0 { &first } else { answer });
        desk.wait(100);
    }
    desk.wait(5_000);
    let (whole, current) = desk.chats.rows_from_the_top().expect("a page");
    assert!(current);
    assert_eq!(settled(&desk.chats.rows()), settled(&whole));
    desk
}

#[test]
fn chat_redraws_with_the_new_catalog_without_changing_row_ids() {
    let answer = recorded!("spend-check-wait-v1/paused");
    let mut desk = Desk::before_the_opening("broca", "one");
    desk.now.real = answer["atMs"].as_i64().unwrap();
    let (watch, _) = desk.take("session.chat_watch");
    desk.notice(watch, &json!({"result": answer}));
    desk.wait(250);
    let before = desk.chats.rows();
    assert!(
        before
            .iter()
            .map(crate::phone::text)
            .any(|line| line == "Waiting: your spending can’t be checked right now.")
    );
    assert!(before.iter().all(|row| row.language == "en"));
    desk.give(Event::Language(sentences::Language::German));
    desk.wait(250);
    let after = desk.chats.rows();
    assert!(
        before
            .iter()
            .map(|row| &row.key)
            .eq(after.iter().map(|row| &row.key))
    );
    assert!(after.iter().all(|row| row.language == "de"));
    assert!(
        after
            .iter()
            .map(crate::phone::text)
            .any(|line| line == "Wartet: Deine Ausgaben können gerade nicht geprüft werden.")
    );
}

/// The same line, made anew: no row comes or goes.
#[test]
fn a_pause_at_the_limit_of_a_sign_in_has_the_name_that_is_known_at_the_moment() {
    const ID: &str = "apikey:openai:second";
    const NAMELESS: &str = "Paused: the Fonso’s sign-in reached its $1.00 daily spending limit. ";
    let paused_at = |scope: &str| {
        let mut answer = recorded!("spend-check-wait-v1/paused");
        let at = answer["atMs"].as_i64().unwrap();
        answer["entries"][3]["content"]["lastRun"] = json!({
            "runId": "r0", "state": "paused", "reason": "spend_limit",
            "spendLimit": {
                "scope": scope, "id": ID, "period": "day", "limitNanos": 1_000_000_000,
                "spentNanos": 1_000_000_000, "resetsAtMs": at + 3_600_000,
            },
        });
        let mut desk = Desk::before_the_opening("broca", "one");
        desk.now.real = at;
        let (watch, _) = desk.take("session.chat_watch");
        desk.notice(watch, &json!({ "result": answer }));
        desk.wait(250);
        desk
    };
    let rows = |desk: &Desk| {
        let rows = desk.chats.rows().into_iter();
        let rows: Vec<_> = rows
            .map(|row| (row.key.clone(), crate::phone::text(&row)))
            .collect();
        assert!(!rows.iter().any(|(_, text)| text.contains("apikey")));
        rows
    };
    let line = |desk: &Desk| {
        let mut lines = rows(desk).into_iter().map(|(_, text)| text);
        lines
            .find(|text| text.starts_with("Paused: "))
            .expect("it's paused")
    };
    let keys = |desk: &Desk| {
        rows(desk)
            .into_iter()
            .map(|(key, _)| key)
            .collect::<Vec<_>>()
    };
    let mut desk = paused_at("sign_in");
    assert!(line(&desk).starts_with(NAMELESS), "{}", line(&desk));
    let (computer, id) = desk.chats.paused_at_sign_in().expect("it's asked for");
    assert_eq!((computer, id.as_str()), (crate::phone::STUDIO, ID));
    let before = keys(&desk);
    for name in ["Second key", "Work key"] {
        desk.chats.sign_in_is_called(Some(name.into()), desk.now);
        desk.wait(250);
        let named =
            format!("Paused: the sign-in “{name}” reached its $1.00 daily spending limit. ");
        assert!(line(&desk).starts_with(&named), "{}", line(&desk));
        assert_eq!(keys(&desk), before);
    }
    desk.chats.sign_in_is_called(None, desk.now);
    desk.wait(250);
    assert!(line(&desk).starts_with(NAMELESS), "{}", line(&desk));

    desk.give(Event::Left);
    assert_eq!(desk.chats.paused_at_sign_in(), None);
    // The limit of a project has an id, too, and none of a sign-in.
    assert_eq!(paused_at("project").chats.paused_at_sign_in(), None);
}

#[test]
fn spend_check_chat_words_follow_the_clock_without_network_news() {
    const SHORT: &str = "Waiting: your spending can’t be checked right now.";
    const LONG: &str = "Waiting: your spending can’t be checked right now. The Spending Tracker may need attention. If it’s switched off, work goes on without spending limits.";
    const BOUNDED: &str =
        "Waiting: your spending can’t be checked right now. It gives up at 12:01.";
    let has = |desk: &Desk, expected: &str| {
        let rows: Vec<_> = desk.chats.rows().iter().map(crate::phone::text).collect();
        assert!(
            rows.iter().any(|text| text == expected),
            "{expected:?} is missing: {rows:?}"
        );
    };
    let play = |recorded: &str, age| {
        let answer: Value = serde_json::from_str(recorded).unwrap();
        let mut desk = Desk::before_the_opening("broca", "one");
        desk.now.real = answer["atMs"].as_i64().unwrap() + age;
        let (watch, _) = desk.take("session.chat_watch");
        desk.notice(watch, &json!({"result": answer}));
        desk.wait(250);
        desk
    };
    let paused = include_str!("../../fixtures/spend-check-wait-v1/paused.json");
    let bounded = include_str!("../../fixtures/spend-check-wait-v1/bounded.json");
    for (sample, first) in [(paused, SHORT), (bounded, BOUNDED)] {
        let mut desk = play(sample, 0);
        has(&desk, first);
        desk.wait(59_749);
        has(&desk, first);
        desk.wait(1);
        has(&desk, LONG);
    }
    has(&play(paused, 75_000), LONG);
    let mut resumed = play(bounded, 0);
    resumed.give(Event::Back);
    resumed.wait(75_000);
    resumed.give(Event::Front);
    has(&resumed, LONG);

    let mut queued = play(
        include_str!("../../fixtures/spend-check-wait-v1/queued.json"),
        0,
    );
    let waiting = |desk: &Desk| {
        desk.chats.rows().iter().find_map(|row| match &row.says {
            Says::Person(person) if person.stands == phone_chat::Stands::Waiting => {
                person.says.clone()
            }
            _ => None,
        })
    };
    assert_eq!(waiting(&queued).as_deref(), Some(BOUNDED));
    queued.wait(59_750);
    assert_eq!(waiting(&queued).as_deref(), Some(SHORT));

    let mut unsettled: Value = serde_json::from_str(bounded).unwrap();
    let run = &mut unsettled["entries"][3]["content"]["lastRun"];
    run["reason"] = json!("spending_unsettled");
    run["awaits"]["reason"] = json!("spending_unsettled");
    has(
        &play(&unsettled.to_string(), 0),
        "Waiting: earlier spending is still being added up.",
    );

    let mut ended: Value = serde_json::from_str(bounded).unwrap();
    let at = ended["atMs"].as_i64().unwrap();
    ended["entries"][3]["content"]["lastRun"] = json!({
        "runId": "r0", "state": "error",
        "error": {"class": "transient", "providerCode": "spend_check_unavailable"},
        "awaits": {"party": "caller", "sinceMs": at, "nextMs": at + 60_000}
    });
    has(
        &play(&ended.to_string(), 0),
        "Stopped: your spending couldn’t be checked.",
    );
}

#[test]
fn a_waiting_row_and_its_moment_change_at_the_same_draw() {
    let mut desk = Desk::before_the_opening("ses", "one");
    desk.give(Event::Covered(true));
    let (watch, params) = desk.take("session.chat_watch");
    desk.chat
        .takes(&json!({"clientMessageId": "tablet-1", "text": "The notes are ready."}));
    let opened = desk.chat.opening(watch.0, &params);
    desk.notice(watch, &json!({"result": opened}));
    desk.wait(250);

    let waiting = desk.chats.rows();
    let row = &waiting[0];
    assert!(
        matches!(&row.says, Says::Person(person) if person.stands == phone_chat::Stands::Waiting)
    );
    let accepted = row.at.expect("when the computer accepted it");
    let (whole, current) = desk.chats.rows_from_the_top().unwrap();
    assert!(current);
    assert_eq!(settled(&waiting), settled(&whole));

    desk.chat
        .takes_the_next()
        .expect("there is a waiting message");
    for (_, notice) in desk.chat.tells() {
        desk.notice(watch, &notice);
    }
    assert_eq!(desk.chats.rows(), waiting);
    let (mut whole, current) = desk.chats.rows_from_the_top().unwrap();
    assert!(!current);
    assert_ne!(whole[0].at, Some(accepted));
    whole[0].at = Some(accepted);
    assert_eq!(settled(&waiting), settled(&whole));

    desk.wait(250);
    let delivered = desk.chats.rows();
    let row = &delivered[0];
    assert!(matches!(&row.says, Says::Person(person) if person.stands == phone_chat::Stands::Sent));
    assert!(row.at.is_some_and(|at| at > accepted));
    let (whole, current) = desk.chats.rows_from_the_top().unwrap();
    assert!(current);
    assert_eq!(settled(&delivered), settled(&whole));
}

fn lines(rows: &[Row]) -> Vec<String> {
    rows.iter().map(line).collect()
}

/// An answer that says that these entries are the whole chat.
fn whole(entries: &Value) -> Value {
    let last = entries.as_array().unwrap().iter();
    let last = last.filter_map(|entry| entry["rev"].as_u64()).max();
    json!({
        "log": "log", "asOf": last, "atMs": 0, "view": "full", "stretches": [{}], "entries": entries,
    })
}

#[test]
fn peer_send_card_opens_the_recorded_recipient_and_message() {
    let template = recorded!("chat-list-draft-3/every-kind");
    let call = template["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["content"]["tool"] == "peer_send")
        .unwrap();
    let vectors = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../phone-threads/fixtures/tool-views-peer-send-v1"
    );
    for (name, expected) in [
        ("direct-send", Some("0000000000000041")),
        ("reply-to-registry-sender", Some("0000000000000042")),
        ("held-elsewhere", Some("0000000000000043")),
        ("reply-to-outside-session", None),
        ("refused-unknown-recipient", None),
    ] {
        let bytes = std::fs::read(format!("{vectors}/{name}.json")).unwrap();
        let vector: Value = serde_json::from_slice(&bytes).unwrap();
        let mut entry = call.clone();
        entry["content"]["arguments"] = vector["input"].to_string().into();
        entry["content"]["input"] = vector["input"].clone();
        entry["content"]["record"] = vector["record"].clone();
        let rows = plays(&[whole(&json!([entry]))]);
        let card = rows
            .iter()
            .find_map(|row| match &row.says {
                Says::BetweenFonsos(letter) => Some(letter),
                _ => None,
            })
            .expect("message card");
        assert_eq!(
            card.peer,
            expected.map(|suffix| PeerThread {
                other: format!("agent_{suffix}"),
                message: Some(format!("pm_{suffix}")),
            }),
            "{name}"
        );
    }
}

#[test]
fn peer_message_that_arrived_opens_the_sender_and_message_not_the_chat_row() {
    let rows = plays(&[whole(&json!([{
        "id": "m1", "message": "m1", "ordinal": 1, "place": "0000000001.00000",
        "kind": "arrival", "rev": 1, "atMs": 8000,
        "content": {
            "notice": {"sender": "prefrontal", "deliveredAs": "idle_start"},
            "wake": {"items": [{
                "kind": "peer_message", "refs": {"id": "pm_arrived"},
                "from": {"agent_id": "agent_juniper", "display_name": "Juniper"},
                "to": {"agent_id": "agent_moss", "display_name": "Moss"},
                "at": 8000, "excerpt": "The trail is clear."
            }]}
        }
    }]))]);
    let card = rows
        .iter()
        .find_map(|row| match &row.says {
            Says::Arrivals { rows, .. } => rows.first(),
            _ => None,
        })
        .expect("arrival card");
    assert_eq!(
        card.peer,
        Some(PeerThread {
            other: "agent_juniper".into(),
            message: Some("pm_arrived".into()),
        })
    );
}

/// The answer of another Fonso reaches the one that has asked as an ordinary notice. Its `family`, the service's word for the kind of
/// notice, is `user_answer` all the same. Only an item of the kind `ask_answer` that is `by` the person is an answer of the person.
#[test]
fn the_answer_of_another_fonso_is_never_the_persons() {
    let came = |item: Value| {
        plays(&[whole(&json!([{
            "id": "m1", "message": "m1", "ordinal": 1, "place": "0000000001.00000",
            "kind": "arrival", "rev": 1, "atMs": 8000,
            "content": {
                "notice": {"sender": "prefrontal", "deliveredAs": "idle_start"},
                "wake": {"items": [item]}
            }
        }]))])
    };
    let rows = came(json!({
        "kind": "notice", "refs": {"family": "user_answer", "title": "Answer from Ada"},
        "from": null, "to": null, "at": 8000, "excerpt": "Continue",
    }));
    let letters: Vec<_> = (rows.iter())
        .filter_map(|row| match &row.says {
            Says::Arrivals { rows, .. } => Some(rows),
            _ => None,
        })
        .flatten()
        .collect();
    let [letter] = &letters[..] else {
        panic!("{rows:?}");
    };
    assert_eq!(letter.subject.as_deref(), Some("Answer from Ada"));
    assert_eq!(crate::phone::words_of(&letter.words).trim(), "Continue");
    let is_a_question = |rows: &[Row]| rows.iter().any(|row| matches!(row.says, Says::Question(_)));
    assert!(!is_a_question(&rows));
    let all = format!("{rows:?}");
    assert!(
        !all.contains("You answered") && !all.contains("On an ask"),
        "{all}"
    );
}

#[test]
fn every_harness_leads_step_by_step_to_the_page_that_its_whole_list_makes() {
    let chats = [
        ("anthropic", recorded!("chat-list-draft-1/anthropic")),
        ("antigravity", recorded!("chat-list-draft-1/antigravity")),
        ("claude-code", recorded!("chat-list-draft-1/claude-code")),
        ("gemini", recorded!("chat-list-draft-1/gemini")),
        ("openai-chat", recorded!("chat-list-draft-1/openai-chat")),
        (
            "openai-responses-no-summary",
            recorded!("chat-list-draft-1/openai-responses-no-summary"),
        ),
        (
            "openai-responses",
            recorded!("chat-list-draft-1/openai-responses"),
        ),
        ("opencode2", recorded!("chat-list-draft-1/opencode2")),
        ("pi", recorded!("chat-list-draft-1/pi")),
    ];
    for (name, chat) in chats {
        let mut answers = vec![chat["opened"].clone()];
        answers.extend(chat["notices"].as_array().unwrap().iter().cloned());
        let steps = lines(&plays(&answers));
        assert!(steps.len() >= 2, "{name}: {steps:?}");
        let at_once = lines(&plays(&[whole(&chat["screen"])]));
        assert_eq!(steps, at_once, "{name}");
    }
}

/// The computer is played by its recorded answers, for a message that another device has sent.
#[test]
fn a_message_that_waits_goes_or_stays_as_the_recorded_answers_say() {
    let names = [
        "02-gone",
        "03-asked-again",
        "05-unavailable",
        "06-unsupported",
        "07-unknown",
        "08-delivered",
    ];
    for name in names {
        let recorded = |name: &str| -> Value {
            let folder = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/fixtures/phone-chat-take-back-v1/"
            );
            let text = std::fs::read_to_string(format!("{folder}{name}.json")).unwrap();
            serde_json::from_str(&text).unwrap()
        };
        let (answer, request) = (recorded(name), recorded(&format!("{name}.request")));
        // The other samples are about a second message, which waited in the same chat.
        let id = request["params"]["ids"][0].as_str().unwrap();
        let mut chat = whole(&recorded("01-chat")["entries"]);
        chat["entries"][0]["id"] = id.into();
        let params = &request["params"];
        let harness = params["harness"].as_str().unwrap();
        let mut desk = Desk::before_the_opening(harness, params["session"].as_str().unwrap());
        let (number, _) = desk.take("session.chat_watch");
        desk.notice(number, &json!({ "result": chat }));
        desk.wait(1_000);
        let row = desk.chats.rows().remove(0);
        let phone_chat::Says::Person(person) = &row.says else {
            panic!("{row:?}");
        };
        assert!(person.offers_delete, "{name}");
        desk.give(phone_chat::Event::TakesBack {
            page: crate::phone::PAGE.into(),
            key: row.key.clone(),
        });
        desk.wait(100);
        let words = "person: And the hour before that?";
        assert_eq!(
            lines(&desk.chats.rows()),
            [format!("{words} (being taken back)")]
        );
        let (number, asked) = desk.take("session.chat_take_back");
        assert_eq!(asked, *params, "{name}");
        desk.answer(number, Ok(&answer));
        desk.wait(100);
        let then = lines(&desk.chats.rows());
        let stays = |why: &str| vec![format!("{words} (Waiting, {why})")];
        match name {
            "02-gone" | "03-asked-again" => assert!(then.is_empty(), "{then:?}"),
            "05-unavailable" => assert_eq!(then, stays("StillWaits")),
            "06-unsupported" => assert_eq!(then, stays("CannotBe")),
            "07-unknown" => assert_eq!(then, [format!("{words} (being taken back)")]),
            _ => assert_eq!(then, stays("HasArrived")),
        }
    }
}

/// The keys of the computer can't be reached for a while. What waits says why, and what has given up says it, too.
#[test]
fn a_message_that_waits_for_the_vault_says_so() {
    let recorded = recorded!("chat-list-vault-wait-v1/vault-wait");
    let says = |row: &Row| match &row.says {
        phone_chat::Says::Person(person) => vec![person.says.clone(), person.why.clone()],
        phone_chat::Says::Note(note) => vec![Some(note.text.clone())],
        other => panic!("{other:?}"),
    };
    let end = |name: &str| -> Vec<String> {
        let rows = plays(&[recorded[name].clone()]);
        let at = rows.iter().position(|row| *row.key == *"c-first:person");
        let rows = &rows[at.expect("the message is there")..];
        rows.iter().flat_map(says).flatten().collect()
    };
    let vault = "The Credential Vault on the Fonso\u{2019}s computer";
    let waits = "can\u{2019}t be reached right now. Your message will start when it\u{2019}s back.";
    assert_eq!(end("waiting"), [format!("{vault} {waits}")]);
    let away = "couldn\u{2019}t be reached.";
    assert_eq!(
        end("refused"),
        [
            "Couldn\u{2019}t be sent".to_owned(),
            format!("{vault} {away}"),
            format!("No answer: t{} {away} Sending again may work.", &vault[1..]),
        ]
    );
}

#[test]
fn recorded_unanswered_calls_never_add_to_the_failed_count() {
    let claude = recorded!("chat-list-stopped-call-v2/claude-code");
    let runner = recorded!("chat-list-stopped-call-v2/model-runner");
    for (chat, expected_failed, expected_unanswered) in [(&claude, 1, 2), (&runner, 0, 2)] {
        let mut answers = vec![chat["opened"].clone()];
        answers.extend(chat["notices"].as_array().unwrap().iter().cloned());
        let rows = plays(&answers);
        assert_eq!(lines(&rows), lines(&plays(&[whole(&chat["screen"])])));
        let folded = plays_at(&answers, Level::Activity);
        let failed: u32 = folded
            .iter()
            .filter_map(|row| match &row.says {
                Says::Stretch(stretch) => Some(stretch.failed),
                _ => None,
            })
            .sum();
        assert_eq!(failed, expected_failed);
        let calls = || {
            rows.iter().filter_map(|row| match &row.says {
                Says::Call(call) => Some(call),
                _ => None,
            })
        };
        assert_eq!(
            calls().filter(|call| call.failed).count(),
            expected_failed as usize
        );
        assert_eq!(
            calls().filter(|call| call.unanswered).count(),
            expected_unanswered
        );
        assert_eq!(calls().filter(|call| {
            matches!(&call.state, CallState::Ended(remark)
                if remark.tone == Tone::Quiet && matches!(remark.text.as_str(), "Not run" | "Stopped"))
        }).count(), expected_unanswered);
    }

    // Other runners can use either of these reasons for a call that never answered.
    let entries = runner["screen"].as_array().unwrap();
    let call = entries
        .iter()
        .find(|entry| entry["state"] == "unanswered")
        .unwrap();
    for (reason, word) in [
        ("denied", "Refused"),
        ("interrupted", "Stopped"),
        ("cancelled", "Stopped"),
        ("not_executed", "Not run"),
    ] {
        let mut call = call.clone();
        call["content"]["unanswered"] = reason.into();
        let mut desk = play_on_desk(&[whole(&json!([call]))], Level::Everything);
        let rows = desk.chats.rows();
        assert!(rows.iter().any(|row| matches!(&row.says, Says::Call(call)
            if call.unanswered && !call.failed && matches!(&call.state, CallState::Ended(remark)
                if remark.tone == Tone::Quiet && remark.text == word))));
        desk.tap(0);
        assert!(desk.step().row.unanswered, "{reason}");
        assert!(!desk.step().row.failed, "{reason}");
    }
}

/// The rows without the questions, and without what the person could do about a message.
fn read_only(rows: Vec<Row>) -> Vec<Row> {
    let is_a_question = |row: &Row| match &row.says {
        Says::Question(_) | Says::Answer(_) => true,
        Says::Call(call) => call.title.starts_with("Asked "),
        _ => false,
    };
    let mut is_after_one = false;
    let rows = rows.into_iter().filter_map(|mut row| {
        // A card stands apart from the calls around it.
        if std::mem::replace(&mut is_after_one, is_a_question(&row)) {
            row.above = phone_chat::Above::Apart;
        }
        (!is_after_one).then_some(row)
    });
    rows.map(|mut row| {
        if let Says::Person(person) = &mut row.says {
            person.offers_delete = false;
            person.offers.clear();
            person.id = None;
        }
        row
    })
    .collect()
}

#[test]
fn a_transcript_has_the_rows_of_a_chat_but_for_questions_and_buttons() {
    let mut chats: Vec<(String, Vec<Value>)> = Vec::new();
    for (name, chat) in [
        ("anthropic", recorded!("chat-list-draft-1/anthropic")),
        ("antigravity", recorded!("chat-list-draft-1/antigravity")),
        ("claude-code", recorded!("chat-list-draft-1/claude-code")),
        ("gemini", recorded!("chat-list-draft-1/gemini")),
        ("openai-chat", recorded!("chat-list-draft-1/openai-chat")),
        (
            "openai-responses",
            recorded!("chat-list-draft-1/openai-responses"),
        ),
        ("opencode2", recorded!("chat-list-draft-1/opencode2")),
        ("pi", recorded!("chat-list-draft-1/pi")),
        (
            "stopped, claude-code",
            recorded!("chat-list-stopped-call-v2/claude-code"),
        ),
        (
            "stopped, model-runner",
            recorded!("chat-list-stopped-call-v2/model-runner"),
        ),
    ] {
        let mut answers = vec![chat["opened"].clone()];
        answers.extend(chat["notices"].as_array().unwrap().iter().cloned());
        chats.push((name.to_owned(), answers));
    }
    chats.push((
        "every kind".to_owned(),
        vec![recorded!("chat-list-draft-3/every-kind")],
    ));
    for name in ["waiting", "refused"] {
        let chat = recorded!("chat-list-vault-wait-v1/vault-wait");
        chats.push((name.to_owned(), vec![chat[name].clone()]));
    }
    for chat in [
        recorded!("chat-list-switched-v2/1-before"),
        recorded!("chat-list-switched-v2/3-back"),
    ] {
        let reads = chat["full"].as_array().unwrap().iter();
        let answers = reads.map(|read| vec![read["answer"].clone()]);
        chats.extend(answers.map(|answers| ("switched".to_owned(), answers)));
    }
    for (name, answers) in chats {
        let chat = plays(&answers);
        let desk = play_on(Desk::of_a_work("ses", "one"), &answers);
        let transcript = desk.chats.rows();
        assert_eq!(chat.len(), transcript.len(), "{name}");
        assert_eq!(read_only(chat), read_only(transcript.clone()), "{name}");
        for row in &transcript {
            assert!(!matches!(row.says, Says::Question(_)), "{name}: {row:?}");
            if let Says::Person(person) = &row.says {
                assert!(!person.offers_delete && person.offers.is_empty(), "{name}");
            }
        }
        assert!(desk.shown.is_empty(), "{name}");
        assert_eq!((desk.copies, desk.said_of_the_chat), (0, 0), "{name}");
    }
}

/// The person can't answer there, so no card asks them for it.
#[test]
fn whoever_works_for_a_fonso_asks_that_fonso() {
    let answers = [recorded!("chat-list-draft-3/every-kind")];
    let asked = |desk: &Desk| {
        let rows = desk.chats.rows().into_iter();
        let rows = rows.filter_map(|row| match row.says {
            Says::Call(call) if call.title.starts_with("Asked ") => Some(call.title),
            _ => None,
        });
        rows.collect::<Vec<_>>()
    };
    let is_a_question = |row: &Row| matches!(row.says, Says::Question(_));
    let mut desk = play_on(Desk::of_a_work("ses", "one"), &answers);
    assert!(plays(&answers).iter().any(is_a_question));
    assert!(!desk.chats.rows().iter().any(is_a_question));
    assert_eq!(asked(&desk), ["Asked its Fonso"]);
    desk.give(Event::Names(vec![(BIRCH.into(), Some("Birch".into()))]));
    desk.wait(100);
    assert_eq!(asked(&desk), ["Asked Birch"]);
    // The page of the call says the same.
    desk.give(Event::Step(phone_chat::StepAct::Open {
        call: "m6#ccall_ask".into(),
    }));
    desk.wait(5_000);
    assert_eq!(desk.step().row.title, "Asked Birch");
}

#[test]
fn every_kind_of_entry_has_its_row() {
    let rows = plays(&[recorded!("chat-list-draft-3/every-kind")]);
    println!("{:#?}", lines(&rows));
    assert!(rows.len() > 10);
}

/// A Fonso that has changed its program twice still has one chat. The person scrolls up from its end to its beginning.
#[test]
fn a_chat_over_two_changes_of_the_program_is_read_back_to_its_beginning() {
    let chats = [
        recorded!("chat-list-switched-v2/1-before"),
        recorded!("chat-list-switched-v2/2-switched"),
        recorded!("chat-list-switched-v2/3-back"),
    ];
    for (nth, chat) in chats.iter().enumerate() {
        let reads = chat["full"].as_array().unwrap();
        let before = |read: &Value| read["params"]["before"].as_str().map(str::to_owned);
        let first = &reads[0];
        let text = |name: &str| first["params"][name].as_str().unwrap();
        let mut desk = Desk::before_the_opening(text("harness"), text("session"));
        let (number, _) = desk.take("session.chat_watch");
        desk.notice(number, &json!({ "result": first["answer"] }));
        desk.wait(1_000);
        let mut pages = 0;
        loop {
            // The upper half of what is there, so the beginning of it is in sight.
            let rows = desk.chats.rows();
            let window = Window {
                first: rows[0].key.clone(),
                offset: 0,
                last: rows[rows.len() / 2].key.clone(),
                is_at_end: false,
                by_hand: true,
            };
            let page = PAGE.into();
            desk.give(Event::Sees { page, window });
            desk.wait(1_000);
            let is_read = |(_, operation, _): &(_, &str, _)| *operation == "session.chat_read";
            if !desk.asked.iter().any(is_read) {
                break;
            }
            let (number, asked) = desk.take("session.chat_read");
            let place = asked["before"].as_str().map(str::to_owned);
            let recorded = reads
                .iter()
                .find(|read| before(read) == place && place.is_some());
            let recorded = recorded.unwrap_or_else(|| panic!("nobody has recorded {asked}"));
            desk.answer(number, Ok(&recorded["answer"]));
            desk.wait(1_000);
            pages += 1;
        }
        let expected = reads.iter().filter(|read| before(read).is_some()).count();
        assert_eq!(pages, expected, "chat {nth}: every page once");
        // The recording has the whole chat in one answer, too.
        let whole = reads.iter().find(|read| read["params"]["count"] == 200);
        let at_once = plays(&[whole.unwrap()["answer"].clone()]);
        assert_eq!(lines(&desk.chats.rows()), lines(&at_once), "chat {nth}");
    }
}
