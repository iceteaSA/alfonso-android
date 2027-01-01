//! What waits, in which order, and what is counted.

use std::sync::Arc;

use phone_views::{
    BellPart, ComputerName, Input, NeedsKey, NoticesRead, OfTheAccount, Older, Part, Reach, Saved,
    WaitsKey, Words,
};

use crate::support::*;

#[path = "../../../phone-question/tests/fixtures/review-news/recordings.rs"]
mod recordings;

#[test]
fn review_news_list_and_same_revision_watch_keep_the_question_tap_current() {
    use phone_views::{ReadDocument, ReviewSeen};
    use recordings::{ANSWERED_AT, QUESTION, RECORDINGS, REVISED, recording};
    use sentences::Piece;

    let rows = |index: usize| recording(RECORDINGS[index])["list"]["reply"].clone();
    let mut before = rows(1);
    before[0]["asOf"] = value!({"incarnation": "run", "seq": 1});
    let mut phone = studio(&["ada", "bo", "cy"]);
    phone.handle(Input::Notice {
        computer: "studio".into(),
        part: Part::Questions,
        body: value!({
            "kind": "resync", "asOf": {"incarnation": "run", "seq": 1},
            "cursor": {"incarnation": "run", "scope": "s", "seq": 1},
        })
        .to_string()
        .into_bytes(),
    });
    phone.reads("studio", Part::Questions, &before);
    assert!(
        phone.need(QUESTION).review_news.is_none(),
        "history is not loaded yet"
    );
    phone.handle(Input::ReviewSeen(Some(Arc::new(ReviewSeen::default()))));
    assert!(
        phone.need(QUESTION).review_news.is_none(),
        "open note counts don't say a Fonso replied"
    );
    let key = phone.need(QUESTION).key;
    let revision = phone.bell.revision;
    let notice = |phone: &mut Phone, rows: &Value, seq| {
        phone.handle(Input::Notice {
            computer: "studio".into(),
            part: Part::Questions,
            body: value!({
                "kind": "changes", "asOf": {"incarnation": "run", "seq": seq},
                "cursor": {"incarnation": "run", "scope": "s", "seq": seq},
                "changed": [{"row": rows[0], "version": seq}], "ids": [QUESTION],
            })
            .to_string()
            .into_bytes(),
        });
        phone.need(QUESTION)
    };
    let after = notice(&mut phone, &rows(2), 2);
    assert_eq!(after.answer_to, Some(1));
    let said = after
        .review_news
        .expect("same-revision watch redraws the row");
    assert!(said.pieces.iter().any(
        |piece| matches!(piece, Piece::Words(words) if words.contains("answered your notes"))
    ));
    assert!(said.pieces.iter().any(
        |piece| matches!(piece, Piece::Name { text, .. } if text.eq_ignore_ascii_case("ada"))
    ));
    assert!(
        phone.views.is_current_need(&key, revision),
        "same-revision news doesn't invalidate a tap"
    );
    let replaced = notice(&mut phone, &rows(5), 3).review_news.unwrap();
    assert!(replaced.pieces.iter().any(|piece| matches!(piece, Piece::Words(words) if words.contains("answered with a new version"))));
    assert!(
        !phone.views.is_current_need(&key, revision),
        "the replacement itself changed the answer revision"
    );
    let revision = phone.bell.revision;
    phone.handle(Input::ReviewSeen(Some(Arc::new(ReviewSeen {
        answers: vec![("ada".into(), "<review-id>".into(), ANSWERED_AT)],
        documents: vec![ReadDocument {
            fonso: "ada".into(),
            question: QUESTION.into(),
            artifact: REVISED.into(),
        }],
    }))));
    assert!(phone.need(QUESTION).review_news.is_none());
    assert!(
        phone.views.is_current_need(&key, revision),
        "clearing the line doesn't invalidate a tap"
    );
}

fn asks(rows: &[Value]) -> Phone {
    let mut phone = studio(&["ada", "bo", "cy"]);
    phone.reads("studio", Part::Questions, &value!(rows));
    phone
}

fn stops(row: Value) -> Value {
    with(row, value!({"blocking": true}))
}

fn kept(row: Value) -> Value {
    with(row, value!({"kept_for_later": {"note": "Friday"}}))
}

#[test]
fn reopened_questions_return_once_and_parked_ones_are_not_counted() {
    let reopen: Value = serde_json::from_str(include_str!(
        "../../../phone-question/fixtures/ask-open-again-v1.1/pending-list.json"
    ))
    .unwrap();
    let park: Value = serde_json::from_str(include_str!(
        "../../../phone-question/fixtures/ask-open-again-v1.1/list-after-parking.json"
    ))
    .unwrap();
    let rows = |reply: &Value| reply["reply"]["result"].as_array().unwrap().clone();
    let mut phone = asks(&[]);
    phone.draws();
    assert_eq!(phone.bell.facts.questions, 0);

    phone
        .reads("studio", Part::Questions, &value!(rows(&reopen)))
        .draws();
    assert_eq!(phone.bell.facts.questions, 1);
    assert_eq!(phone.bell.rows.len(), 1);
    assert_eq!(phone.bell.rows[0].answer_to, Some(2));

    phone
        .reads("studio", Part::Questions, &value!(rows(&park)))
        .draws();
    assert_eq!(phone.bell.facts.questions, 4);
    assert_eq!(phone.bell.rows.len(), 5);
    assert_eq!(phone.bell.rows.iter().filter(|row| row.kept).count(), 1);
}

#[test]
fn chat_approval_glances_use_only_the_computer_that_filed_them() {
    let recording: Value = serde_json::from_str(include_str!(
        "../../../phone-core/fixtures/approval-card-words/sandbox-escape-v1.6/partly-read.json"
    ))
    .unwrap();
    let card = recording["desktop-get"]["reply"]["result"].clone();
    let mut phone = Phone::with(&["studio", "meadow"]);
    phone.reads("studio", Part::Approvals, &cards(&[card]));
    phone.reads(
        "meadow",
        Part::Approvals,
        &cards(&[super::support::card("el_1", "ada")]),
    );
    let before = phone.views.approval_glances(&"studio".into());
    assert_eq!(before.first().unwrap().0, "el_1");
    assert!(phone.views.approval_glances(&"meadow".into()).is_empty());
    phone.handle(Input::Language(phone_causes::Language::German));
    let after = phone.views.approval_glances(&"studio".into());
    let approval_words::Headline::App(question) = &after.first().unwrap().1.line else {
        panic!("the sandbox question")
    };
    assert_eq!(question.language, phone_causes::Language::German);
    assert_ne!(before, after);
}

#[test]
fn the_order_of_the_bell() {
    let four = [
        ask("late", "ada", 9),
        ask("early", "ada", 1),
        stops(ask("stops", "ada", 5)),
        kept(stops(ask("kept", "ada", 0))),
    ];
    let of_three = [
        ask("ada-late", "ada", 9),
        ask("bo", "bo", 2),
        ask("ada-early", "ada", 1),
        ask("cy", "cy", 3),
    ];
    let with_stop = |id: &str, fonso: &str| {
        let mut rows = of_three.to_vec();
        rows.push(stops(ask(id, fonso, 7)));
        rows
    };
    let unreadable = value!({"requestID": "damaged", "askerAgentID": "ada", "question": 7});
    let table: [(&str, Vec<Value>, bool, &[&str]); 8] = [
        ("nothing", vec![], false, &[]),
        (
            "one that stops its Fonso, then the longest waiting, then what is kept",
            four.to_vec(),
            false,
            &["stops", "early", "late", "kept"],
        ),
        (
            "the newest first turns only the time around",
            four.to_vec(),
            true,
            &["stops", "late", "early", "kept"],
        ),
        (
            "those without a moment come after those with one",
            [four.to_vec(), vec![unreadable.clone()]].concat(),
            false,
            &["stops", "early", "late", "damaged", "kept"],
        ),
        (
            "in both directions",
            [four.to_vec(), vec![unreadable]].concat(),
            true,
            &["stops", "late", "early", "damaged", "kept"],
        ),
        (
            "the questions of a Fonso stand together, in the order of the first of each group",
            of_three.to_vec(),
            false,
            &["ada-early", "ada-late", "bo", "cy"],
        ),
        (
            "one that stops its Fonso lifts the whole group",
            with_stop("ada-stops", "ada")[1..]
                .iter()
                .cloned()
                .chain([of_three[0].clone()])
                .collect(),
            false,
            &["ada-stops", "ada-early", "ada-late", "bo", "cy"],
        ),
        (
            "also that of the last one",
            with_stop("cy-stops", "cy"),
            false,
            &["cy-stops", "cy", "ada-early", "ada-late", "bo"],
        ),
    ];
    for (what, rows, turned, expected) in table {
        let mut phone = asks(&rows);
        if turned {
            newest_first(&mut phone);
        }
        assert_eq!(phone.needs(), expected, "{what}");
    }
}

#[test]
fn approvals_stand_before_the_questions_in_one_flat_list() {
    let mut phone = asks(&[stops(ask("q", "ada", 0))]);
    let at = |id: &str, fonso: &str, more| with(card(id, fonso), more);
    phone.reads(
        "studio",
        Part::Approvals,
        &cards(&[
            at("ada-2", "ada", value!({"createdAtMs": 5})),
            at("bo", "bo", value!({"createdAtMs": 3})),
            at("ada-1", "ada", value!({"createdAtMs": 1})),
            at(
                "ended",
                "ada",
                value!({"createdAtMs": 0, "expiresAtMs": START, "blockUntilMs": 1}),
            ),
            at("stops", "bo", value!({"createdAtMs": 9, "blockUntilMs": 1})),
        ]),
    );
    assert_eq!(
        phone.needs(),
        ["stops", "ada-1", "bo", "ada-2", "ended", "q"]
    );
    assert_eq!(
        (phone.bell.facts.approvals, phone.bell.facts.questions),
        (4, 1)
    );
}

#[test]
fn what_is_kept_for_later_isnt_counted_and_raises_nobody() {
    let mut phone = asks(&[kept(stops(ask("kept", "ada", 0))), ask("open", "bo", 1)]);
    assert_eq!(phone.needs(), ["open", "kept"]);
    assert_eq!(phone.bell.facts.questions, 1);
    assert!(phone.need("kept").kept);
    assert_eq!(phone.fonso("ada").badge.waiting, 0);
    assert_eq!(phone.fonso("bo").badge.waiting, 1);
}

#[test]
fn an_approval_that_ends_leaves_the_badge_with_nothing_but_a_tick() {
    let mut phone = studio(&["ada"]);
    let ends = with(
        card("el_1", "ada"),
        value!({"expiresAtMs": START + 100 * SECOND}),
    );
    phone.reads("studio", Part::Approvals, &cards(&[ends]));
    let badge = |phone: &mut Phone| phone.fonso("ada").badge.waiting;
    assert_eq!((badge(&mut phone), phone.need("el_1").ended), (1, false));
    while phone.now.real < START + 100 * SECOND {
        assert_eq!(badge(&mut phone), 1);
        phone.sleeps();
    }
    assert_eq!(phone.now.real, START + 100 * SECOND);
    assert_eq!(badge(&mut phone), 0);
    let row = phone.need("el_1");
    assert!(row.ended, "it stays until its computer says that it's gone");
    assert_eq!(phone.bell.facts.approvals, 0);
    assert!(!phone.bell.facts.nothing_waits);
}

#[test]
fn a_signed_approval_lends_nothing_from_outside_its_signed_text() {
    let mut phone = studio(&["ada"]);
    let more = value!({
        "title": "Harmless title", "materialDamage": true,
        "preview": {"label": "A mail", "text": "Dear all"},
        "expiresAtMs": START + HOUR,
    });
    let open = with(card("open", "ada"), more.clone());
    let signed = with(with(card("signed", "ada"), more), value!({"kind": "grant"}));
    phone.reads("studio", Part::Approvals, &cards(&[open, signed]));

    let row = phone.need("open");
    assert!(
        matches!(&row.words, Words::Approval { line, .. } if matches!(line.as_ref(), phone_approval::GlanceLine::Question(text) if text.text == "Harmless title"))
    );
    assert_eq!(row.ends_at, Some(START + HOUR));
    assert_eq!(
        (row.hard_to_undo, row.draft.as_deref()),
        (true, Some("A mail"))
    );
    let row = phone.need("signed");
    assert_eq!(
        (&row.words, row.hard_to_undo, &row.draft),
        (
            &Words::Approval {
                line: phone_approval::GlanceLine::Unreadable.into(),
                asker: phone_approval::GlanceAsker::ApprovalNeeded.into(),
            },
            false,
            &None
        )
    );
    assert!(row.fonso.is_none(), "nobody has signed whose it is");
    assert_eq!(row.ends_at, Some(START + HOUR), "the row can go after that");
    assert!(!format!("{row:?}").contains("Harmless"));
    assert!(
        !format!("{:?}", phone.bell.rows).contains("Dear all"),
        "a draft stays out of lists"
    );
}

#[test]
fn the_sandbox_heading_does_not_repeat_the_requesters_words() {
    let mut phone = studio(&["ada"]);
    let sandbox = with(
        card("sandbox", "ada"),
        value!({
            "kind": "sandbox_escape", "title": "Just a minute", "prompt": "Nothing will run",
        }),
    );
    phone.reads("studio", Part::Approvals, &cards(&[sandbox]));
    let row = phone.need("sandbox");
    assert!(matches!(
        &row.words,
        Words::Approval { line, .. } if matches!(line.as_ref(), phone_approval::GlanceLine::Sandbox)
    ));
}

#[test]
fn a_row_says_who_asks_and_what_hangs_on_the_answer() {
    let silence = |mode| value!({"silencePolicy": {"mode": mode, "waitUntil": START + HOUR}});
    let session = |id| value!({"askerAgentID": null, "askerSessionID": id});
    let mut phone = asks(&[
        with(ask("decides", "ada", 1), silence("veto_window")),
        with(ask("waits", "ada", 1), silence("block")),
        // As the computers send it: both ids name the Fonso.
        with(ask("worker", "ada", 1), value!({"headAgentId": "ada"})),
        with(ask("session", "", 1), session("ses-bo")),
        with(ask("nobody", "", 1), session("ses-strange")),
        with(ask("hard", "ada", 1), value!({"reversibility": 0.39})),
        with(ask("easy", "ada", 1), value!({"reversibility": 0.4})),
        with(ask("damage", "ada", 1), value!({"materialDamage": true})),
        with(ask("third", "ada", 1), value!({"revision": 3})),
    ]);
    let fonso = |phone: &mut Phone, id| {
        phone
            .need(id)
            .fonso
            .map(|asker| asker.fonso.as_str().to_owned())
    };
    assert_eq!(phone.need("decides").decides_at, Some(START + HOUR));
    assert_eq!(phone.need("waits").decides_at, None);
    assert_eq!(fonso(&mut phone, "worker").as_deref(), Some("ada"));
    assert!(phone.need("worker").by_worker && !phone.need("waits").by_worker);
    assert_eq!(fonso(&mut phone, "session").as_deref(), Some("bo"));
    assert!(!phone.need("session").by_worker);
    assert_eq!(
        fonso(&mut phone, "nobody"),
        None,
        "it's in the bell all the same"
    );
    let hard = ["hard", "easy", "damage"].map(|id| phone.need(id).hard_to_undo);
    assert_eq!(hard, [true, false, true]);
    assert_eq!(phone.need("third").answer_to, Some(3));
    assert_eq!(
        phone
            .need("waits")
            .fonso
            .and_then(|its| its.name)
            .as_deref(),
        Some("ADA")
    );
    assert_eq!(phone.fonso("ada").badge.waiting, 7);
}

/// The session of a question is looked up again when the computer says more about its Fonsos.
#[test]
fn a_question_finds_its_fonso_when_the_fleet_comes_later() {
    let mut phone = Phone::with(&["studio"]);
    let row = with(
        ask("q", "", 1),
        value!({"askerAgentID": null, "askerSessionID": "ses-ada"}),
    );
    phone
        .reads("studio", Part::Names, &names(1, &[name("ada")]))
        .reads("studio", Part::Questions, &value!([row]));
    assert_eq!(phone.need("q").fonso, None);
    phone.reads("studio", Part::Fleet, &fleet(&[runs("ada")]));
    assert!(phone.need("q").fonso.is_some());
}

#[test]
fn what_this_version_cant_read_still_waits() {
    let mut phone = asks(&[
        value!({"requestID": "damaged", "askerAgentID": "ada", "question": 7}),
        value!({"question": "no id"}),
        value!("not even a row"),
    ]);
    let damaged = value!({"elicitationId": 7, "subject": {"agentId": "ada"}});
    phone.reads("studio", Part::Approvals, &cards(&[damaged]));
    phone.draws();
    assert_eq!(phone.bell.rows.len(), 4);
    for row in &phone.bell.rows {
        assert_eq!((row.readable, row.answer_to), (false, None));
        assert_eq!(row.words, Words::Missing);
    }
    assert_eq!(
        (phone.bell.facts.approvals, phone.bell.facts.questions),
        (1, 3)
    );
    assert_eq!(phone.fonso("ada").badge.waiting, 2);
    phone.reads("studio", Part::Approvals, &cards(&[]));
    phone.reads("studio", Part::Questions, &value!([]));
    assert!(phone.needs().is_empty());
}

#[test]
fn the_bell_names_a_fonso_from_the_fleet_not_the_card() {
    let mut phone = studio(&["ada"]);
    let mut card = card("el_1", "ada");
    card["subject"]["label"] = value!("Served name");
    phone.reads("studio", Part::Approvals, &cards(&[card]));
    let row = phone.need("el_1");
    let shown = row.approval_words.as_ref().unwrap();
    let who = shown.above.pieces.iter().find_map(|piece| match piece {
        phone_causes::Piece::Name {
            text,
            of: phone_causes::Of::Fonso,
            ..
        } => Some(text.as_str()),
        _ => None,
    });
    assert_eq!(who, Some("ADA"));
}

#[test]
fn an_approval_always_names_its_computer_and_a_question_only_among_several() {
    let named = |phone: &mut Phone, id: &str| phone.need(id).computer_name.is_some();
    let mut phone = asks(&[ask("q", "ada", 1)]);
    phone.reads("studio", Part::Approvals, &cards(&[card("el_1", "ada")]));
    assert!(named(&mut phone, "el_1") && !named(&mut phone, "q"));
    phone.pairs(&["studio", "workshop"]);
    assert!(named(&mut phone, "el_1") && named(&mut phone, "q"));

    // Each computer counts its cards from 1.
    phone.reads("workshop", Part::Approvals, &cards(&[card("el_1", "ada")]));
    assert_eq!(phone.needs(), ["el_1", "el_1", "q"]);
    let keys: Vec<_> = phone.bell.rows.iter().map(|row| row.key.clone()).collect();
    assert_eq!(
        keys[..2],
        [card_key("studio", "el_1"), card_key("workshop", "el_1")]
    );
}

#[test]
fn nothing_waits_only_when_everybody_answers_and_everything_was_read() {
    let mut phone = studio(&["ada"]);
    let says_so = |phone: &mut Phone| {
        phone.draws();
        phone.bell.facts.nothing_waits
    };
    assert!(says_so(&mut phone));
    let last_answer = Some(START);
    phone.reach("studio", Reach::Connecting { last_answer });
    assert!(!says_so(&mut phone));
    assert!(
        phone.bell.facts.silent.is_empty(),
        "connecting isn't silent"
    );
    phone.reach("studio", Reach::silent(last_answer));
    assert!(!says_so(&mut phone));
    let [silent] = &phone.bell.facts.silent[..] else {
        panic!("one silent computer")
    };
    assert_eq!(
        (silent.name.name.as_ref(), silent.last_answer),
        ("studio's name", last_answer)
    );
    phone.reach("studio", Reach::Updating);
    assert!(!says_so(&mut phone));
    phone.reach("studio", Reach::Answering);
    assert!(says_so(&mut phone));

    phone.pairs(&["studio", "workshop"]);
    phone
        .reach("studio", Reach::Answering)
        .reach("workshop", Reach::Answering);
    assert!(!says_so(&mut phone), "nobody has asked the second one yet");
    settle(&mut phone, "workshop", 1, &[]);
    assert!(says_so(&mut phone));
    phone.reads(
        "workshop",
        Part::Questions,
        &value!([kept(ask("q", "ada", 1))]),
    );
    assert!(!says_so(&mut phone));
    phone.pairs(&[]);
    assert!(!says_so(&mut phone), "nobody is there to say it");
}

#[test]
fn the_bell_lists_who_is_silent_and_who_refuses_and_tells_them_apart() {
    let last_answer = Some(START);
    for (reach, listed) in [
        (Reach::Answering, None),
        (Reach::Connecting { last_answer }, None),
        (Reach::Updating, None),
        (Reach::silent(last_answer), Some((last_answer, false))),
        (Reach::Refused { last_answer }, Some((last_answer, true))),
    ] {
        let mut phone = studio(&["ada"]);
        phone.reach("studio", reach).draws();
        let silent = phone.bell.facts.silent.iter();
        let is: Vec<_> = silent.map(|its| (its.last_answer, its.refused)).collect();
        assert_eq!(is, Vec::from_iter(listed), "{reach:?}");
        assert_eq!(
            phone.bell.facts.nothing_waits,
            reach == Reach::Answering,
            "{reach:?}"
        );
    }
}

/// The switch hides that something is wrong with a computer, and nothing else.
#[test]
fn a_computer_whose_alerts_are_off_is_never_listed_and_what_waits_there_still_is() {
    let last_answer = Some(START);
    let mut phone = studio(&["ada"]);
    let alerts = |phone: &mut Phone, on| {
        let computer = "studio".into();
        phone.handle(Input::Alerts { computer, on }).draws();
    };
    let listed = |phone: &Phone| {
        let facts = &phone.bell.facts;
        (facts.silent.len(), facts.unreadable.len())
    };
    phone.reach("studio", Reach::silent(last_answer)).draws();
    assert_eq!(listed(&phone), (1, 0));
    alerts(&mut phone, false);
    assert_eq!(listed(&phone), (0, 0));
    assert!(phone.views.is_quiet(&"studio".into()));
    assert!(
        phone.bell.facts.nothing_waits,
        "the page would wait for a word and not say whose"
    );
    for reach in [
        Reach::Refused { last_answer },
        Reach::TooOld {
            older: Older::ThisApp,
            last_answer,
        },
    ] {
        phone.reach("studio", reach).draws();
        assert_eq!(listed(&phone), (0, 0), "{reach:?}");
    }
    // It will answer in a moment, so its word is worth waiting for.
    phone
        .reach("studio", Reach::Connecting { last_answer })
        .draws();
    assert!(!phone.bell.facts.nothing_waits);

    phone.reach("studio", Reach::Answering);
    phone.reads("studio", Part::Approvals, &value!("no list"));
    phone.reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]));
    phone.draws();
    assert_eq!(listed(&phone), (0, 0));
    assert_eq!(phone.needs(), ["q"]);
    assert_eq!(phone.bell.facts.questions, 1);
    assert!(!phone.bell.facts.nothing_waits);
    alerts(&mut phone, true);
    assert_eq!(listed(&phone), (0, 1));

    // Paired once more it's the same computer. Removed and paired later it begins as every other one.
    alerts(&mut phone, false);
    phone.pairs(&["workshop", "studio"]);
    assert!(phone.views.is_quiet(&"studio".into()));
    phone.pairs(&["workshop"]).pairs(&["workshop", "studio"]);
    assert!(!phone.views.is_quiet(&"studio".into()));
    let computer = "nobody".into();
    phone.handle(Input::Alerts {
        computer,
        on: false,
    });
    assert!(!phone.views.is_quiet(&"nobody".into()));
}

/// One computer that nobody wants to hear of says nothing about the others.
#[test]
fn the_other_computers_still_have_to_say_that_nothing_waits() {
    let saved = Saved {
        quiet: vec!["workshop".into()],
        ..Saved::default()
    };
    let mut phone = Phone::starts(saved, &["studio", "workshop"]);
    let last_answer = None;
    phone
        .reach("studio", Reach::silent(last_answer))
        .reach("workshop", Reach::silent(last_answer))
        .draws();
    let silent = &phone.bell.facts.silent;
    assert!(
        matches!(&silent[..], [one] if one.computer.as_str() == "studio"),
        "{silent:?}"
    );
    assert!(!phone.bell.facts.nothing_waits);
    phone.reach("studio", Reach::Answering);
    phone.draws();
    assert!(!phone.bell.facts.nothing_waits, "it hasn't been read yet");
    settle(&mut phone, "studio", 1, &[]);
    phone.draws();
    assert!(phone.bell.facts.nothing_waits);
}

#[test]
fn a_computer_whose_list_cant_be_read_is_named_until_it_can() {
    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]));
    let says = |phone: &mut Phone| {
        phone.draws();
        let facts = &phone.bell.facts;
        let named = facts.unreadable.iter();
        let parts: Vec<_> = named
            .map(|its| (its.name.name.to_string(), its.parts.clone()))
            .collect();
        (parts, facts.nothing_waits)
    };
    assert_eq!(says(&mut phone), (vec![], false));

    phone.reads("studio", Part::Approvals, &value!("no list"));
    phone.reads("studio", Part::Questions, &value!("no list"));
    let name = "studio's name".to_owned();
    let both = vec![BellPart::Questions, BellPart::Approvals];
    assert_eq!(says(&mut phone), (vec![(name.clone(), both)], false));
    assert_eq!(phone.needs(), ["q"], "what was there stays");

    phone.reads("studio", Part::Questions, &value!([]));
    let one = vec![BellPart::Approvals];
    assert_eq!(
        says(&mut phone),
        (vec![(name, one)], false),
        "nothing is in the rows, but nobody knows whether something waits"
    );
    phone.reads("studio", Part::Approvals, &cards(&[]));
    assert_eq!(says(&mut phone), (vec![], true));
}

/// A silent computer goes on listing a question that was answered after its Fonso had moved on. One that is being updated
/// still gets its word, and one that refuses this phone doesn't.
#[test]
fn a_question_that_only_a_former_computer_lists_counts_while_that_one_is_there() {
    let last_answer = Some(START);
    for (reach, counts) in [
        (Reach::Answering, true),
        (Reach::Updating, true),
        (Reach::silent(last_answer), false),
        (Reach::Refused { last_answer }, false),
    ] {
        let mut phone = Phone::with(&["studio", "workshop"]);
        settle(&mut phone, "studio", 1, &["ada"]);
        phone
            .reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]))
            .reads("workshop", Part::Places, &places(&[here("ada", 2)]))
            .reads("workshop", Part::Questions, &value!([]))
            .reach("studio", reach);
        assert_eq!(phone.needs().len(), usize::from(counts), "{reach:?}");
    }
}

/// The page of such a question stays open, but an answer to it has to wait.
#[test]
fn a_question_whose_fonso_is_just_moving_says_so() {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    phone.reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]));
    phone
        .reads("workshop", Part::Places, &places(&[on("ada", 1, "studio")]))
        .reads("workshop", Part::Questions, &value!([]));
    assert!(!phone.need("q").moving);
    phone
        .reads("workshop", Part::Places, &places(&[here("ada", 2)]))
        .reads("studio", Part::Questions, &value!([]));
    assert!(phone.need("q").moving);
    phone.reads("workshop", Part::Questions, &value!([ask("q", "ada", 1)]));
    let row = phone.need("q");
    assert!(!row.moving);
    let name = Some(Arc::new(ComputerName {
        name: "workshop's name".into(),
        mark: None,
    }));
    assert_eq!(
        (row.computer.as_str(), row.computer_name),
        ("workshop", name)
    );
}

#[test]
fn whereabouts_name_the_computer_that_has_each_thing_now() {
    let room = value!({"rooms": [{
        "room": {"roomId": "atelier", "title": "Atelier"}, "headSeq": 1, "canPost": true,
    }]});
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada", "lin", "sam"]);
    phone
        .reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]))
        .reads("studio", Part::Rooms, &room);
    // Ada moves with her question, and Sam to a computer that the phone isn't paired with.
    let sam = on("sam", 2, "elsewhere");
    let rows = [here("ada", 2), on("lin", 1, "studio"), sam];
    phone
        .reads("workshop", Part::Places, &places(&rows))
        .reads("workshop", Part::Questions, &value!([ask("q", "ada", 1)]))
        .reads("workshop", Part::Rooms, &room);
    let whereabouts = phone.views.whereabouts();
    let of = |fonso: &str| {
        whereabouts
            .fonsos
            .get(&fonso.into())
            .map(|its| its.as_str())
    };
    assert_eq!(of("ada"), Some("workshop"));
    assert_eq!(of("lin"), Some("studio"));
    assert_eq!(of("sam"), None);
    assert_eq!(whereabouts.questions[&"q".into()], "workshop".into());
    assert_eq!(whereabouts.rooms[&"atelier".into()], "studio".into());

    // A room that both have goes on without the one that has served it.
    phone.pairs(&["workshop"]);
    let whereabouts = phone.views.whereabouts();
    assert_eq!(whereabouts.rooms[&"atelier".into()], "workshop".into());
}

/// What waits at another page has its row above everything else, whatever waits below for longer, and counts in the badge. The computer
/// that it names can be unpaired: then nobody has a name for that, and the row is there all the same.
#[test]
fn what_waits_at_other_pages_stands_above_everything_and_counts() {
    let mut phone = asks(&[stops(ask("stops", "ada", 0))]);
    phone.handle(Input::Account(OfTheAccount {
        waiting: 0,
        nothing_waits: true,
    }));
    let waits = |code: &str, computer: &str, since| WaitsKey {
        feature: "recovery".into(),
        code: code.into(),
        computer: computer.into(),
        since: START + since,
    };
    let two = [waits("late", "studio", 9), waits("early", "attic", 5)];
    phone.handle(Input::AtFeatures(two.to_vec())).draws();
    let rows = &phone.bell.rows;
    let keys: Vec<_> = rows.iter().map(|row| row.key.clone()).collect();
    let [late, early] = two.clone().map(NeedsKey::Feature);
    assert_eq!(keys, [early, late, NeedsKey::Question("stops".into())]);
    assert_eq!(rows[0].computer_name, None);
    assert_eq!(
        &*rows[1].computer_name.as_ref().unwrap().name,
        "studio's name"
    );
    let facts = &phone.bell.facts;
    assert_eq!((facts.features, facts.questions), (2, 1));
    let revision = phone.bell.revision;
    phone.handle(Input::AtFeatures(two.to_vec())).draws();
    assert_eq!(phone.bell.revision, revision, "nothing is new");

    phone.reads("studio", Part::Questions, &value!([]));
    phone.reads("studio", Part::Approvals, &cards(&[])).draws();
    assert!(!phone.bell.facts.nothing_waits);
    phone.handle(Input::AtFeatures(Vec::new())).draws();
    assert!(phone.bell.facts.nothing_waits);
    assert!(phone.bell.rows.is_empty());
}

/// The page of the notices is open nowhere here. The number comes with the lists of Fonsos.
#[test]
fn the_unread_notices_are_the_sum_of_what_the_computers_say() {
    let count = |body: Value, count: u64| with(body, value!({ "unreadNoticeCount": count }));
    let says = |phone: &mut Phone| {
        phone.draws();
        let facts = &phone.bell.facts;
        (facts.notices, facts.nothing_waits)
    };
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    settle(&mut phone, "workshop", 1, &[]);
    assert_eq!(says(&mut phone), (0, true), "neither of them counts");
    let ada = [runs("ada")];
    phone.reads("studio", Part::Fleet, &count(fleet(&ada), 2));
    assert_eq!(says(&mut phone), (2, false), "a page can't say nothing");
    phone.reads("workshop", Part::Fleet, &count(fleet(&[]), 3));
    assert_eq!(says(&mut phone), (5, false));

    // Another number beside the same rows is news, and the same number isn't.
    phone.notice("studio", Part::Fleet, &count(resync(&ada), 2));
    assert_eq!(says(&mut phone), (5, false));
    phone.notice("studio", Part::Fleet, &count(patch(&[]), 1));
    assert_eq!(says(&mut phone), (4, false));
    let revision = phone.bell.revision;
    phone
        .notice("studio", Part::Fleet, &count(patch(&[]), 1))
        .draws();
    assert_eq!(phone.bell.revision, revision);

    // One that is away counts with its last word, and one that isn't paired any more doesn't count.
    phone.reach("studio", Reach::silent(None));
    assert_eq!(says(&mut phone), (4, false));
    phone.pairs(&["studio"]);
    assert_eq!(says(&mut phone), (1, false));
    phone.reach("studio", Reach::Answering);
    phone.notice("studio", Part::Fleet, &count(patch(&[]), 0));
    assert_eq!(says(&mut phone), (0, true));

    // After a start the stored list says it before the computer does.
    phone.notice("studio", Part::Fleet, &count(patch(&[]), 7));
    phone.handle(Input::Leaving);
    let (_, body) = phone.stored_part("studio", Part::Fleet);
    let mut phone = Phone::starts(Saved::default(), &["studio"]);
    phone.restores("studio", Part::Fleet, &body, START);
    assert_eq!(says(&mut phone), (7, false));
}

/// "Mark all read". The number of the computer counts again as soon as it knows of that, so that nothing newer is hidden.
#[test]
fn notices_that_were_all_read_do_not_count_until_the_computer_says_a_number_that_knows_it() {
    let count = |body: Value, count: u64| with(body, value!({ "unreadNoticeCount": count }));
    let says = |phone: &mut Phone| {
        phone.draws();
        phone.bell.facts.notices
    };
    let read = |phone: &mut Phone, how| {
        phone.handle(Input::NoticesRead("studio".into(), how));
    };
    let ada = [runs("ada")];
    let begins = || {
        let mut phone = Phone::with(&["studio", "workshop"]);
        settle(&mut phone, "studio", 1, &["ada"]);
        settle(&mut phone, "workshop", 1, &[]);
        phone.reads("studio", Part::Fleet, &count(fleet(&ada), 3));
        phone.reads("workshop", Part::Fleet, &count(fleet(&[]), 2));
        phone.notice("studio", Part::Fleet, &count(resync(&ada), 3));
        assert_eq!(says(&mut phone), 5);
        read(&mut phone, NoticesRead::Here);
        assert_eq!(says(&mut phone), 2, "the other computer counts as before");
        phone
    };
    let is_read_anew = |phone: &mut Phone| {
        let part = ("studio".into(), Part::Fleet);
        phone.handle(Input::Tick);
        phone.output.read_anew.contains(&part)
    };

    // A notice that comes meanwhile counts, and after the answer the list is read once more.
    let mut phone = begins();
    phone.notice("studio", Part::Fleet, &count(patch(&[]), 4));
    assert_eq!(says(&mut phone), 3);
    assert!(!is_read_anew(&mut phone));
    let old = phone.begin("studio", Part::Fleet);
    read(&mut phone, NoticesRead::Heard);
    assert_eq!(says(&mut phone), 3);
    phone.answer("studio", Part::Fleet, old, &count(fleet(&ada), 4));
    assert_eq!(says(&mut phone), 3, "it was asked for before that");
    assert!(is_read_anew(&mut phone));
    phone.reads("studio", Part::Fleet, &count(fleet(&ada), 4));
    assert_eq!(says(&mut phone), 6, "four have come since, so all count");
    assert!(!is_read_anew(&mut phone));

    // The watch is quicker than the answer, or comes behind it.
    let mut phone = begins();
    phone.notice("studio", Part::Fleet, &count(patch(&[]), 4));
    phone.notice("studio", Part::Fleet, &count(patch(&[]), 1));
    assert_eq!(says(&mut phone), 3);
    read(&mut phone, NoticesRead::Heard);
    assert_eq!(says(&mut phone), 3);
    let mut phone = begins();
    read(&mut phone, NoticesRead::Heard);
    assert_eq!(says(&mut phone), 2);
    phone.notice("studio", Part::Fleet, &count(patch(&[]), 1));
    assert_eq!(says(&mut phone), 3);

    // A refusal brings them back.
    let mut phone = begins();
    read(&mut phone, NoticesRead::NotAtAll);
    assert_eq!(says(&mut phone), 5);

    // After a start it's still owed, and the stored number has those that were read.
    let mut phone = begins();
    phone.handle(Input::Leaving);
    let (_, body) = phone.stored_part("studio", Part::Fleet);
    let mut phone = Phone::starts(Saved::default(), &["studio"]);
    read(&mut phone, NoticesRead::Here);
    phone.restores("studio", Part::Fleet, &body, START);
    assert_eq!(says(&mut phone), 0);
}
