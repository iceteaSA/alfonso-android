//! What has become of an answer to a question: each line of the table that the owner of the service has given, once as
//! the answer to a second send and once as a look.

use phone_changes::{
    AnswerQuestion, Answers, Choice, Dismiss, Done, End, Event, FormAnswer, Photo, QuestionState,
    Tap,
};
use serde_json::{Value, json};

use crate::samples;
use crate::support::{LOST, Phone, answer, ran};

fn answers(answer: Answers, photos: usize) -> Tap {
    let photo = |number| Photo {
        file: format!("att_{number}"),
        name: "one.png".into(),
    };
    Tap::Answer(AnswerQuestion {
        question: "ask-1".into(),
        revision: 1,
        answer,
        photos: (0..photos).map(photo).collect(),
        notes: None,
    })
}

fn yes() -> Tap {
    answers(Answers::One("Yes".into()), 0)
}

fn question(more: Value) -> Value {
    let mut question = json!({"requestID": "ask-1", "question": "Now?", "askedAt": 1});
    let members = question.as_object_mut().expect("an object");
    members.extend(more.as_object().expect("an object").clone());
    question
}

/// How it ends when the first send was lost and the look finds this.
fn after_a_look(tap: Tap, question: &Value) -> Option<End> {
    let mut phone = Phone::connected();
    phone.tap(tap);
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    let (look, ..) = phone.looks();
    phone.event(Event::Looked(look, Some(answer(&question.to_string()))));
    let end = phone.reply();
    if end.is_none() {
        phone.sent();
    }
    end
}

/// How it ends when the first send was lost, the look finds nothing, and the second send is answered with this.
fn after_a_second(tap: Tap, body: &Value) -> End {
    let mut phone = Phone::connected();
    phone.tap(tap);
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    let (look, ..) = phone.looks();
    let open = question(json!({}));
    phone.event(Event::Looked(look, Some(answer(&open.to_string()))));
    let (change, ..) = phone.sent();
    phone.ends(change, ran(&body.to_string()));
    phone.replied()
}

const DONE: End = End::Done(Done::Plain);

#[track_caller]
fn refused(end: Option<End>, code: &str, state: QuestionState, answer: Option<&str>) {
    let Some(End::Refused(refused)) = end else {
        panic!("not refused: {end:?}");
    };
    assert_eq!(refused.code(), Some(code));
    let question = refused.question.expect("the question comes along");
    assert_eq!(question.state, state);
    assert_eq!(question.answer.as_deref(), answer);
}

#[test]
fn it_never_arrived() {
    let open = question(json!({}));
    assert_eq!(after_a_look(yes(), &open), None, "it goes once more");
    let body = json!({"ok": true, "alreadyAnswered": false});
    assert_eq!(after_a_second(yes(), &body), DONE);
}

#[test]
fn it_was_stored() {
    // The computer cuts off blanks.
    let stored = question(json!({"answeredAt": 2, "answer": "Yes"}));
    let tap = answers(Answers::One(" Yes\n".into()), 0);
    assert_eq!(after_a_look(tap, &stored), Some(DONE));
    let body = json!({"ok": true, "alreadyAnswered": true, "request": stored});
    assert_eq!(after_a_second(yes(), &body), DONE);
}

#[test]
fn somebody_answered_differently_first() {
    let other = question(json!({"answeredAt": 2, "answer": "No"}));
    let state = QuestionState::Answered;
    refused(after_a_look(yes(), &other), "conflict", state, Some("No"));
    let body = json!({"ok": false, "code": "conflict", "request": other});
    let end = after_a_second(yes(), &body);
    refused(Some(end), "conflict", state, Some("No"));
}

#[test]
fn a_conflict_with_our_own_answer_is_ours() {
    let ours = question(json!({"answeredAt": 2, "answer": "Yes"}));
    let body = json!({"ok": false, "code": "conflict", "request": ours});
    assert_eq!(after_a_second(yes(), &body), DONE);
}

#[test]
fn the_same_words_with_other_photos_are_not_ours() {
    let tap = || answers(Answers::One("Yes".into()), 2);
    let stored = |photos: usize| {
        let photos = vec![json!({"artifactId": "art"}); photos];
        question(json!({"answeredAt": 2, "answer": "Yes", "answerAttachments": photos}))
    };
    assert_eq!(after_a_look(tap(), &stored(2)), Some(DONE));
    let state = QuestionState::Answered;
    let without = question(json!({"answeredAt": 2, "answer": "Yes"}));
    refused(
        after_a_look(tap(), &without),
        "conflict",
        state,
        Some("Yes"),
    );
    refused(
        after_a_look(tap(), &stored(1)),
        "conflict",
        state,
        Some("Yes"),
    );
}

#[test]
fn the_question_went_ahead_on_silence() {
    let ahead = |answer: &str| question(json!({"autoProceededAt": 2, "answer": answer}));
    let state = QuestionState::WentAhead;
    refused(
        after_a_look(yes(), &ahead("No")),
        "conflict",
        state,
        Some("No"),
    );
    let body = json!({"ok": false, "code": "conflict", "request": ahead("No")});
    refused(
        Some(after_a_second(yes(), &body)),
        "conflict",
        state,
        Some("No"),
    );
    // With exactly our words things are as the person wanted them.
    assert_eq!(after_a_look(yes(), &ahead("Yes")), Some(DONE));
}

#[test]
fn the_question_was_changed_meanwhile() {
    let changed = question(json!({"revision": 2}));
    let state = QuestionState::Open;
    refused(after_a_look(yes(), &changed), "ask_revised", state, None);
    // An older computer has the other code for it.
    for code in ["ask_revised", "conflict"] {
        let body = json!({"ok": false, "code": code, "request": changed});
        let end = after_a_second(yes(), &body);
        refused(Some(end), "ask_revised", state, None);
    }
}

#[test]
fn the_question_was_withdrawn() {
    // A dismissal puts its reason where an answer would be, and it's no answer.
    let closed = question(json!({"canceledAt": 2, "resolution": "dismissed", "answer": "Yes"}));
    let state = QuestionState::Closed;
    refused(after_a_look(yes(), &closed), "canceled", state, Some("Yes"));
    let body = json!({"ok": false, "code": "canceled", "request": closed});
    refused(
        Some(after_a_second(yes(), &body)),
        "canceled",
        state,
        Some("Yes"),
    );
}

#[test]
fn a_code_that_says_nothing_about_the_question_does_not_settle_a_doubt() {
    let body = json!({"ok": false, "code": "name_unknown"});
    let end = End::MaybeArrived {
        looked: false,
        word: Some("name_unknown".into()),
    };
    assert_eq!(after_a_second(yes(), &body), end);
}

/// The recorded form with two rounds. The person has answered the first one with these.
fn first_round() -> Vec<(String, FormAnswer)> {
    vec![
        ("codename".into(), FormAnswer::Text("Lighthouse ".into())),
        (
            "route".into(),
            FormAnswer::One(Choice::Option("admin".into())),
        ),
    ]
}

fn form(round: u64, answers: Vec<(String, FormAnswer)>) -> Tap {
    self::answers(Answers::Form { round, answers }, 0)
}

#[test]
fn the_first_round_of_a_form_can_be_stored_while_the_second_is_open() {
    let records = samples::json("ask-form-v1/records.json");
    let mut open = records["two_round_open_get"].clone();
    let recorded = &mut open["rounds"][0]["answers"];
    *recorded = json!({
        "codename": {"source": "person", "value": "Lighthouse"},
        "route": {"source": "person", "value": "admin"},
    });
    assert_eq!(after_a_look(form(1, first_round()), &open), Some(DONE));
    let body = json!({"ok": false, "code": "ask_revised", "request": open});
    assert_eq!(after_a_second(form(1, first_round()), &body), DONE);

    // It's the round that counts, and every answer in it.
    let changed = |tap| {
        let end = after_a_look(tap, &open);
        refused(end, "ask_revised", QuestionState::Open, None);
    };
    changed(form(2, first_round()));
    let mut other = first_round();
    other[1].1 = FormAnswer::One(Choice::Option("project".into()));
    changed(form(1, other));
    // Somebody else has answered a question that we have left to the Fonso.
    changed(form(1, first_round()[..1].to_vec()));
}

#[test]
fn the_answers_of_a_form_are_compared_as_the_computer_writes_them() {
    let own = |words: &str| Choice::Own(words.into());
    let option = |id: &str| Choice::Option(id.into());
    let recorded = |id: &str, value: Value| {
        let answers = json!({
            id: {"source": "person", "value": value},
            "left": {"source": "recommended", "value": 1},
        });
        question(json!({"answeredAt": 2, "rounds": [{"round": 1, "answers": answers}]}))
    };
    let platforms = || recorded("pick", json!(["a", "b", {"own": "Only beta"}]));
    for (answer, stored, is_ours) in [
        (
            // In another order, and with blanks.
            FormAnswer::Several(vec![option("b"), own(" Only beta "), option("a")]),
            platforms(),
            true,
        ),
        (
            FormAnswer::Several(vec![option("b"), option("a")]),
            platforms(),
            false,
        ),
        (
            FormAnswer::Several(Vec::new()),
            recorded("pick", json!([])),
            true,
        ),
        (
            FormAnswer::Number(15.0),
            recorded("pick", json!(15.0)),
            true,
        ),
        (FormAnswer::Number(15.0), recorded("pick", json!(15)), true),
        (
            FormAnswer::Number(0.5),
            recorded("pick", json!(0.25)),
            false,
        ),
        (
            FormAnswer::One(own("Mine")),
            recorded("pick", json!({"own": "Mine"})),
            true,
        ),
        (
            FormAnswer::One(option("Mine")),
            recorded("pick", json!({"own": "Mine"})),
            false,
        ),
    ] {
        let tap = form(1, vec![("pick".into(), answer.clone())]);
        let end = after_a_look(tap, &stored);
        assert_eq!(end == Some(DONE), is_ours, "{answer:?}: {end:?}");
    }
}

#[test]
fn a_whole_number_goes_out_as_one() {
    let mut phone = Phone::connected();
    let numbers = vec![
        ("window".into(), FormAnswer::Number(15.0)),
        ("share".into(), FormAnswer::Number(0.25)),
    ];
    phone.tap(form(1, numbers));
    let (_, call, _) = phone.sent();
    assert!(call.params.contains(r#""window":15"#), "{}", call.params);
    assert!(!call.params.contains("15.0"));
    assert!(call.params.contains(r#""share":0.25"#));
}

#[test]
fn what_has_become_of_a_dismissal() {
    let dismiss = |words: Option<&str>| {
        Tap::Dismiss(Dismiss {
            question: "ask-1".into(),
            revision: 1,
            words: words.map(Into::into),
        })
    };
    let closed = question(json!({"canceledAt": 2, "resolution": "dismissed", "answer": "By hand"}));
    assert_eq!(after_a_look(dismiss(None), &closed), Some(DONE));
    assert_eq!(after_a_look(dismiss(Some("By hand")), &closed), Some(DONE));
    let state = QuestionState::Closed;
    let end = after_a_look(dismiss(Some("Other")), &closed);
    refused(end, "already_resolved", state, Some("By hand"));
    let body = json!({"ok": false, "code": "already_resolved", "request": closed});
    assert_eq!(after_a_second(dismiss(None), &body), DONE);
    // Without the question nobody can say who has closed it.
    let body = json!({"ok": false, "code": "already_resolved"});
    let maybe = End::MaybeArrived {
        looked: false,
        word: Some("already_resolved".into()),
    };
    assert_eq!(after_a_second(dismiss(None), &body), maybe);

    let withdrawn = question(json!({"canceledAt": 2, "resolution": "withdrawn"}));
    let end = after_a_look(dismiss(None), &withdrawn);
    refused(end, "already_resolved", state, None);
    let answered = question(json!({"answeredAt": 2, "answer": "No"}));
    let end = after_a_look(dismiss(None), &answered);
    refused(end, "already_answered", QuestionState::Answered, Some("No"));
    let changed = question(json!({"revision": 3}));
    let end = after_a_look(dismiss(None), &changed);
    refused(end, "ask_revised", QuestionState::Open, None);
}

#[test]
fn a_clarification_is_found_by_its_words_and_its_time() {
    let tap = || {
        samples::tap(
            "ask.request_clarification",
            &json!({"requestID": "ask-1", "requestText": "Which one?"}),
        )
    };
    let at = crate::support::REAL;
    let line = |who: &str, text: &str, at: i64| {
        question(json!({"thread": [{"who": who, "text": text, "atMs": at}]}))
    };
    let look = |question: Value| after_a_look(tap(), &question).expect("it never goes again");
    assert_eq!(look(line("user", "Which one?", at)), DONE);
    for other in [
        // The person has asked the same before.
        line("user", "Which one?", at - 1),
        line("user", "Which two?", at),
        line("agent", "Which one?", at),
        question(json!({})),
    ] {
        assert_eq!(look(other), crate::support::LOOKED);
    }
}
#[test]
fn reopening_a_closed_question_never_resends_on_doubt() {
    use phone_changes::{AgainQuestion, End, Event, Tap};

    use crate::support::{LOST, MAC, Phone, sends};

    for (park, operation) in [(false, "ask.reopen"), (true, "ask.keep_for_later")] {
        let mut phone = Phone::connected();
        let change = AgainQuestion {
            question: "ask-1".into(),
            revision: 3,
            note: Some("Read it first.".into()),
        };
        phone.tap(if park {
            Tap::ParkClosed(change)
        } else {
            Tap::OpenAgain(change)
        });
        let (id, call, _) = phone.sent();
        assert_eq!(call.operation, operation);
        let params: serde_json::Value = serde_json::from_str(&call.params).unwrap();
        assert_eq!(
            params,
            serde_json::json!({"id": "ask-1", "revision": 3, "note": "Read it first."})
        );
        assert!(sends(phone.ends(id, LOST)).is_empty());
        assert!(matches!(phone.replied(), End::MaybeArrived { .. }));
        phone.event(Event::SessionDown(MAC));
        assert!(sends(phone.event(Event::SessionUp(MAC))).is_empty());
    }
}
