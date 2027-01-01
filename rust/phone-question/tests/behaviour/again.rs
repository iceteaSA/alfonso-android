use phone_question::{
    Action, AgainAction, AgainBlocked, Answering, ClosedActions, EarlierOutcome, Event, Field,
    Notice, Offers, Opening, ReadEnd, RecordedAnswer, RecordedWhole, ReopenedBy, Silence, State,
    TapEnd, TapId, What, Why,
};
use serde_json::{Value, json};

use crate::support::{
    Phone, SECOND, STUDIO, answered, listed, opening, plain, refused, sample, unknown, with,
};

fn recording(name: &str) -> Value {
    sample(&format!("ask-open-again-v1.1/{name}.json"))
}

fn record(name: &str) -> Value {
    recording(name)["reply"]["result"].clone()
}

fn at(record: &Value) -> Phone {
    let mut phone = Phone::opens(Opening {
        question: record["requestID"].as_str().unwrap().into(),
        ..opening(None)
    });
    phone.reads(Some(record));
    phone
}

fn touch(phone: &mut Phone, action: AgainAction, confirm: bool) {
    phone.does(Event::Again {
        page: phone.page().number,
        action,
        confirm,
    });
}

fn sends(phone: &mut Phone, action: AgainAction, note: Option<&str>) -> (TapId, String, Value) {
    touch(phone, action, false);
    if let Some(note) = note {
        phone.types(Field::AgainNote, note);
    }
    touch(phone, action, true);
    let (tap, command) = phone.sent();
    (
        tap,
        command.operation().to_owned(),
        serde_json::from_str(&command.params()).unwrap(),
    )
}

fn end(recording: &Value) -> TapEnd {
    TapEnd::read(recording["reply"].to_string().as_bytes()).expect("the reply is readable")
}

#[test]
fn asks_again_or_parks_as_one_revisioned_change() {
    for (name, action, read) in [
        ("reopen-answer", AgainAction::Open, "get-reopened"),
        ("park-closed", AgainAction::Park, "get-parked"),
    ] {
        let exchange = recording(name);
        let id = &exchange["request"]["params"]["id"];
        let closed = with(record("get-closed"), &json!({"requestID": id}));
        let mut phone = at(&closed);
        let note = exchange["request"]["params"]["note"].as_str();
        let (tap, operation, params) = sends(&mut phone, action, note);
        assert_eq!(operation, exchange["request"]["method"]);
        assert_eq!(params, exchange["request"]["params"]);
        phone.ends(tap, end(&exchange)).reads(Some(&record(read)));
        assert_eq!(phone.state(), &State::Open);
        assert_eq!(phone.page().silence, Some(Silence::Waits));
        assert_eq!(phone.page().kept.is_some(), action == AgainAction::Park);
        assert_eq!(phone.page().closed_actions, None);
        assert_eq!(phone.page().notice, None);
        assert!(phone.stored.is_none());
        let previous = phone.page().previous.as_ref().unwrap();
        assert_eq!(previous.note.as_deref(), note);
        assert_eq!(previous.by, Some(ReopenedBy::Person));
        assert_eq!(
            previous.outcome,
            EarlierOutcome::Answered(Some(RecordedWhole::Words("Settings".into())))
        );
    }
}

#[test]
fn earlier_form_round_and_dismissals_are_read_as_outcomes() {
    let mut form = record("get-reopened-form");
    form["previous"]["reopened_at_ms"] = json!(30_000);
    let phone = at(&form);
    let previous = phone.page().previous.as_ref().unwrap();
    assert_eq!(previous.at, Some(30_000));
    let EarlierOutcome::Answered(Some(RecordedWhole::Rounds(rounds))) = &previous.outcome else {
        panic!("the earlier answers must be recorded form rows");
    };
    assert_eq!(rounds[0].round, 1);
    assert_eq!(
        rounds[0].items[0].answer,
        Some(RecordedAnswer::Text("Settings".into()))
    );
    assert!(
        matches!(&phone.page().answering, Some(Answering::Form { earlier, .. }) if earlier.is_empty())
    );
    assert!(matches!(
        end(&recording("reopen-form")),
        TapEnd::Recorded(_)
    ));

    for (name, outcome) in [
        ("reopen-asker-dismissal", EarlierOutcome::Dismissed),
        ("reopen-person-dismissal", EarlierOutcome::Dismissed),
        (
            "reopen-silence",
            EarlierOutcome::Defaulted(Some(RecordedWhole::Words("Keep the existing name".into()))),
        ),
    ] {
        let exchange = recording(name);
        let mut open = record("get-reopened");
        open["previous"] = exchange["reply"]["result"]["previous"].clone();
        let phone = at(&open);
        assert!(matches!(end(&exchange), TapEnd::Recorded(_)));
        assert_eq!(phone.page().previous.as_ref().unwrap().outcome, outcome);
        assert_eq!(phone.page().silence, Some(Silence::Waits));
    }
    let asker = at(&record("get-reopened-by-asker"));
    let previous = asker.page().previous.as_ref().unwrap();
    assert_eq!(previous.by, Some(ReopenedBy::Asker));
    assert_eq!(previous.note.as_deref(), Some("We can ship now."));
}

#[test]
fn the_computer_and_the_closed_record_both_have_to_offer_the_action() {
    let closed = record("get-closed");
    let available = |phone: &Phone| match &phone.page().closed_actions {
        Some(ClosedActions::Offered { open, park, .. }) => Some((*open, *park)),
        _ => None,
    };
    let mut phone = at(&closed);
    assert_eq!(available(&phone), Some((true, true)));
    for (open, park, want) in [
        (true, false, Some((true, false))),
        (false, true, Some((false, true))),
        (false, false, None),
    ] {
        let mut around = opening(None).around;
        around.computers[0].offers = Offers {
            reopen: open,
            park_closed: park,
            ..Offers::ALL
        };
        phone.does(Event::Around(around));
        assert_eq!(available(&phone), want);
    }
    let mut old = closed.clone();
    old.as_object_mut().unwrap().remove("reopenable");
    assert_eq!(at(&old).page().closed_actions, None);
    for (word, reason) in [
        ("hire", AgainBlocked::Fonso),
        ("campaign", AgainBlocked::Work),
        ("permission", AgainBlocked::Permission),
        ("consent", AgainBlocked::Permission),
        ("review", AgainBlocked::Review),
        ("asker_gone", AgainBlocked::AskerGone),
        ("new_kind", AgainBlocked::Other),
    ] {
        let blocked = with(closed.clone(), &json!({"reopen_blocked": word}));
        let mut phone = at(&blocked);
        assert_eq!(
            phone.page().closed_actions,
            Some(ClosedActions::Blocked(reason))
        );
        touch(&mut phone, AgainAction::Open, true);
        assert!(phone.actions.is_empty());
    }
}

#[test]
fn old_pages_and_the_first_tap_cannot_send_anything() {
    let mut phone = at(&record("get-closed"));
    let page = phone.page().number;
    touch(&mut phone, AgainAction::Open, true);
    touch(&mut phone, AgainAction::Open, false);
    phone.does(Event::Again {
        page,
        action: AgainAction::Open,
        confirm: false,
    });
    phone.does(Event::Again {
        page,
        action: AgainAction::Open,
        confirm: true,
    });
    assert!(phone.actions.is_empty());
    let note_page = phone.page().number;
    phone.types(Field::AgainNote, "Check another option.");
    phone.does(Event::Again {
        page: note_page,
        action: AgainAction::Open,
        confirm: true,
    });
    assert!(phone.actions.is_empty());
    touch(&mut phone, AgainAction::Open, true);
    phone.sent();
    touch(&mut phone, AgainAction::Open, true);
    touch(&mut phone, AgainAction::Park, false);
    assert!(phone.actions.is_empty());
}

#[test]
fn a_new_closed_revision_invalidates_the_button_even_with_the_same_words() {
    let closed = record("get-closed");
    let mut phone = at(&closed);
    touch(&mut phone, AgainAction::Open, false);
    let page = phone.page().number;
    phone.is_listed(&with(closed, &json!({"revision": 2})));
    phone.does(Event::Again {
        page,
        action: AgainAction::Open,
        confirm: true,
    });
    assert!(
        phone
            .actions
            .iter()
            .all(|action| !matches!(action, Action::Send { .. }))
    );
    touch(&mut phone, AgainAction::Open, true);
    let (_, command) = phone.sent();
    let params: Value = serde_json::from_str(&command.params()).unwrap();
    assert_eq!(params["revision"], 2);
}

#[test]
fn a_late_reopen_can_only_win_once_after_an_unchanged_read() {
    let closed = record("get-closed");
    let mut phone = at(&closed);
    let (first, _, params) = sends(&mut phone, AgainAction::Open, Some("Change the choice."));
    phone.ends(first, unknown(None));
    assert_eq!(phone.page().notice, Some(Notice::Settling(What::OpenAgain)));
    touch(&mut phone, AgainAction::Open, true);
    assert!(
        phone
            .actions
            .iter()
            .all(|action| !matches!(action, Action::Send { .. }))
    );
    phone.waits(30 * SECOND).reads(Some(&closed));
    assert_eq!(phone.page().notice, None);
    assert_eq!(phone.text(&Field::AgainNote), "Change the choice.");
    assert!(phone.actions.is_empty(), "the person has to tap again");

    // The first command arrived late. A new press still names the closed revision, so the computer refuses it.
    let (second, _, retry) = sends(&mut phone, AgainAction::Open, None);
    assert_eq!(retry, params);
    phone.ends(second, end(&recording("refused-stale")));
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    phone.reads(Some(&record("get-reopened")));
    assert_eq!(phone.state(), &State::Open);
    assert_eq!(phone.page().closed_actions, None);
    assert!(
        phone
            .actions
            .iter()
            .all(|action| !matches!(action, Action::Send { .. }))
    );
}

#[test]
fn reopening_does_not_send_while_the_fonso_is_moving() {
    let closed = record("get-closed");
    let mut phone = at(&closed);
    phone.does(Event::Listed(phone_question::Listed {
        moving: true,
        ..listed(STUDIO, &closed)
    }));
    touch(&mut phone, AgainAction::Open, false);
    touch(&mut phone, AgainAction::Open, true);
    assert_eq!(
        phone.page().notice,
        Some(Notice::NotDone(What::OpenAgain, Why::Moving))
    );
    assert!(
        phone
            .actions
            .iter()
            .all(|action| !matches!(action, Action::Send { .. }))
    );
}

#[test]
fn a_killed_phone_reads_instead_of_sending_again_and_keeps_a_note_until_open() {
    let closed = record("get-closed");
    let mut phone = at(&closed);
    let restart = |phone: &Phone| {
        Phone::opens(Opening {
            question: phone.page().question.clone(),
            kept: phone.stored.clone(),
            ..opening(None)
        })
    };
    touch(&mut phone, AgainAction::Park, false);
    phone
        .types(Field::AgainNote, "After review")
        .does(Event::Back);
    let mut phone = restart(&phone);
    phone.reads(Some(&closed));
    assert_eq!(phone.text(&Field::AgainNote), "After review");
    touch(&mut phone, AgainAction::Park, true);
    phone.sent();
    let mut phone = restart(&phone);
    assert_eq!(phone.page().notice, Some(Notice::Settling(What::ParkAgain)));
    let (read, _) = phone.reading();
    phone.does(Event::Read(read, ReadEnd::Failed));
    assert_eq!(phone.page().notice, Some(Notice::Settling(What::ParkAgain)));
    let retry_at = phone.question.wake_at().expect("it will check again");
    phone.waits(retry_at - phone.now.steady);
    let opened_by_asker = with(
        record("get-reopened-by-asker"),
        &json!({"requestID": closed["requestID"]}),
    );
    phone.reads(Some(&opened_by_asker));
    assert_eq!(phone.state(), &State::Open);
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    assert_eq!(
        phone.page().previous.as_ref().unwrap().by,
        Some(ReopenedBy::Asker)
    );
    assert!(phone.stored.is_none());
    assert!(
        phone
            .actions
            .iter()
            .all(|action| !matches!(action, Action::Send { .. }))
    );
}

#[test]
fn refusal_rereads_when_the_server_may_have_a_different_question() {
    let closed = record("get-closed");
    for (name, action) in [
        ("refused-stale", AgainAction::Open),
        ("park-refused-stale", AgainAction::Park),
        ("refused-not-closed", AgainAction::Open),
        ("park-refused-legacy", AgainAction::Park),
    ] {
        let mut phone = at(&closed);
        let (tap, _, _) = sends(&mut phone, action, Some("Read it first."));
        phone.ends(tap, end(&recording(name)));
        let newer = with(closed.clone(), &json!({"revision": 2}));
        phone.reads(Some(&newer));
        assert_eq!(phone.text(&Field::AgainNote), "Read it first.", "{name}");
        let (_, _, params) = sends(&mut phone, action, None);
        assert_eq!(params["revision"], 2, "{name}");
    }
    for (name, why) in [
        (
            "refused-asker-gone",
            Why::AgainBlocked(AgainBlocked::AskerGone),
        ),
        ("refused-not-user", Why::Refused("ask_not_user_ask".into())),
    ] {
        let mut phone = at(&closed);
        let (tap, _, _) = sends(&mut phone, AgainAction::Open, None);
        phone.ends(tap, end(&recording(name)));
        assert_eq!(
            phone.page().notice,
            Some(Notice::NotDone(What::OpenAgain, why))
        );
    }
    let mut phone = at(&closed);
    let (tap, _, _) = sends(&mut phone, AgainAction::Open, None);
    phone
        .ends(tap, end(&recording("refused-not-found")))
        .reads(None);
    assert!(matches!(phone.state(), State::Gone { .. }));
}

#[test]
fn an_answer_from_the_old_opening_is_not_a_draft_for_the_new_one() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Old draft");
    let (tap, command) = phone.sends();
    let params: Value = serde_json::from_str(&command.params()).unwrap();
    assert_eq!(
        params["expectedRevision"],
        recording("refused-stale-answer")["request"]["params"]["expectedRevision"]
    );
    touch(&mut phone, AgainAction::Open, true);
    assert!(phone.actions.is_empty());
    let TapEnd::Refused { code, .. } = end(&recording("refused-stale-answer")) else {
        panic!("the late answer was refused")
    };
    phone.ends(tap, refused(&code, None));
    let closed = with(answered(plain(1), "Settings"), &json!({"reopenable": true}));
    phone.reads(Some(&closed));
    assert!(matches!(phone.state(), State::Settled(_)));
    let previous = record("get-reopened")["previous"].clone();
    let reopened = with(plain(2), &json!({"previous": previous}));
    phone.is_listed(&reopened);
    assert_eq!(phone.text(&Field::Words), "");
    phone.types(Field::Words, "New draft");
    phone.is_listed(&with(reopened, &json!({"revision": 3})));
    assert_eq!(phone.text(&Field::Words), "New draft");
    let (_, command) = phone.dismisses();
    let params: Value = serde_json::from_str(&command.params()).unwrap();
    assert_eq!(params["expectedRevision"], 3);
}
