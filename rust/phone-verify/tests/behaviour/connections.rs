//! Watches that end and come back, and the app's way to the back and to the front.

use phone_approval::{NotHere, SigningHere};
use phone_verify::{Action, AnswerEnd, Approve, Back, Close, Decline, Event, Said, Stage, Touch};

use crate::support::{
    NEW, Phone, SECOND, any, attic, facts, id, plain, public, reference, signs, studio, taken,
};

#[test]
fn the_watch_waits_for_the_key_but_not_forever() {
    let key = |phone: &Phone| signs(public(&phone.key), &facts(&studio()));
    let mut phone = Phone::new();
    assert_eq!(phone.verify.watch(&studio()), None);
    phone.session(&studio(), &[]);
    assert_eq!(phone.verify.watch(&studio()), None);
    phone.does(Event::Key(studio(), SigningHere::Not(NotHere::Preparing)));
    assert_eq!(phone.verify.watch(&studio()), None);
    let ready = key(&phone);
    phone.does(Event::Key(studio(), ready.clone()));
    let watch = phone.verify.watch(&studio()).unwrap();
    assert_eq!(watch.params, r#"{"any_device":true}"#);
    // From then on it stays, whatever becomes of the key.
    phone.does(Event::Key(studio(), SigningHere::Not(NotHere::Preparing)));
    assert_eq!(phone.verify.watch(&studio()), Some(watch));

    // A key that can't be registered isn't waited for.
    phone.session(&studio(), &[]);
    assert_eq!(phone.verify.watch(&studio()), None);
    phone.does(Event::Key(
        studio(),
        SigningHere::Not(NotHere::NoScreenLock),
    ));
    assert!(phone.verify.watch(&studio()).is_some());

    phone.session(&studio(), &[]);
    phone.passes(20 * SECOND - 1);
    assert_eq!(phone.verify.watch(&studio()), None);
    phone.passes(1);
    assert!(phone.verify.watch(&studio()).is_some());
    phone.does(Event::Offers {
        computer: studio(),
        watch: false,
    });
    assert_eq!(phone.verify.watch(&studio()), None);
    phone.does(Event::Offers {
        computer: studio(),
        watch: true,
    });
    assert!(phone.verify.watch(&studio()).is_some());
    phone.loses(&studio());
    assert_eq!(phone.verify.watch(&studio()), None);
}

#[test]
fn the_watch_asks_only_for_what_this_session_lists() {
    for (features, params) in [
        (vec![], r#"{"any_device":true}"#),
        (vec!["something-v9"], r#"{"any_device":true}"#),
        (
            vec!["presence-words-v1"],
            r#"{"any_device":true,"words":true}"#,
        ),
        (
            vec!["presence-review-v1"],
            r#"{"any_device":true,"reviews":true}"#,
        ),
        (
            vec!["presence-marks-v1"],
            r#"{"any_device":true,"marks":true}"#,
        ),
        (
            vec!["presence-marks-v1", "presence-review-v1"],
            r#"{"any_device":true,"reviews":true,"marks":true}"#,
        ),
    ] {
        let mut phone = Phone::new();
        phone.connects(&studio(), &features);
        assert_eq!(phone.verify.watch(&studio()).unwrap().params, params);
    }
}

#[test]
fn a_sheet_stays_while_the_connection_comes_back() {
    let notice = plain(&studio(), &id(1), "Turn on Sleep");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    let sheet = phone.sheet();
    phone.loses(&studio());
    let waiting = phone.sheet();
    assert_eq!(waiting.id, sheet.id);
    assert_eq!(waiting.stage, Stage::Connecting);
    assert_eq!(
        (&waiting.approve, waiting.decline),
        (&Approve::Waits, Decline::Waits)
    );
    assert_eq!(
        (waiting.close, waiting.back),
        (Some(Close::WithoutAnswering), Back::Closes)
    );
    phone.touches(Touch::Approve);
    phone.touches(Touch::Decline);
    assert!(phone.take().is_empty());
    phone.passes(5 * SECOND);
    phone.connects(&studio(), &[]);
    assert_eq!(phone.sheet().stage, Stage::Connecting);
    phone.hears(&studio(), &notice);
    let back = phone.sheet();
    assert_eq!((back.id, back.stage), (sheet.id, Stage::Open));
    assert_eq!(back.ends_at, sheet.ends_at);
    // Whoever wanted to leave in that moment doesn't decline.
    assert_eq!(back.back, Back::Closes);
    assert_eq!(back.decline, Decline::Works);
}

#[test]
fn a_notice_that_comes_again_changes_nothing_on_the_sheet() {
    let mut notice = plain(&studio(), &id(1), "Turn on Sleep");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    let sheet = phone.sheet();
    notice["asked_by"] = "Somebody else".into();
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet(), sheet);
    phone.watches(&studio());
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().asked_by, sheet.asked_by);
}

#[test]
fn without_marks_one_that_doesnt_come_again_is_asked_for_or_goes() {
    // It has no name to ask by, so it goes. If its notice comes after all, so does it.
    let notice = plain(&studio(), &id(1), "Turn on Sleep");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    phone.loses(&studio());
    phone.connects(&studio(), &[]);
    phone.passes(2 * SECOND - 1);
    assert!(phone.verify.sheet().is_some());
    phone.passes(1);
    assert!(phone.verify.sheet().is_none());
    assert!(phone.take().is_empty(), "without a word");
    phone.hears(&studio(), &notice);
    assert!(phone.verify.sheet().is_some());

    for state in ["open", "ended", "unknown"] {
        let notice = any(&studio(), &id(1), "Delete a key");
        let mut phone = Phone::ready();
        phone.hears(&studio(), &notice);
        let sheet = phone.sheet();
        phone.loses(&studio());
        phone.connects(&studio(), &[]);
        phone.passes(2 * SECOND);
        let questions = phone.asked();
        let [(question, call)] = questions.as_slice() else {
            panic!("one question")
        };
        assert_eq!(
            call.params,
            format!(r#"{{"request_ref":"{}"}}"#, reference(&id(1)))
        );
        assert_eq!(phone.sheet().stage, Stage::Connecting);
        phone.is_told(*question, state);
        match state {
            "open" => {
                assert_eq!(
                    (phone.sheet().id, phone.sheet().stage),
                    (sheet.id, Stage::Open)
                );
                continue;
            }
            "ended" => assert_eq!(phone.said(), [Said::AnsweredOrNoLongerOpen]),
            _ => assert!(phone.said().is_empty()),
        }
        assert!(phone.verify.sheet().is_none());
        phone.hears(&studio(), &notice);
        assert_eq!(phone.verify.sheet().is_some(), state == "unknown");
    }
}

#[test]
fn a_question_without_an_answer_doesnt_hold_the_sheet() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &any(&studio(), &id(1), "Delete a key"));
    phone.watches(&studio());
    phone.passes(12 * SECOND - 1);
    assert_eq!(phone.asked().len(), 1);
    assert!(phone.verify.sheet().is_some());
    phone.passes(1);
    assert!(phone.verify.sheet().is_none());
}

#[test]
fn a_signature_waits_until_the_request_is_certainly_open() {
    let notice = plain(&studio(), &id(1), "Turn on Sleep");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    phone.loses(&studio());
    let signature = crate::support::sign(&phone.key, &to_sign.bytes);
    phone.does(Event::Signed(
        to_sign.id,
        phone_approval::SignEnd::Signature(signature),
    ));
    phone.connects(&studio(), &[]);
    assert!(phone.sent().is_empty());
    phone.hears(&studio(), &notice);
    let (_, params) = phone.sent_once();
    assert_eq!(
        params["statement"],
        std::str::from_utf8(&to_sign.bytes).unwrap()
    );
}

/// Nothing of the new session says yet that the phone may sign there. The key of another pairing makes it worthless.
#[test]
fn a_signature_for_another_pairing_never_leaves() {
    let notice = plain(&studio(), &id(1), "Turn on Sleep");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    phone.loses(&studio());
    let signature = crate::support::sign(&phone.key, &to_sign.bytes);
    phone.does(Event::Signed(
        to_sign.id,
        phone_approval::SignEnd::Signature(signature),
    ));
    phone.session(&studio(), &[]);
    let mut other = facts(&studio());
    other[2] = "01010101:2".to_owned();
    phone.does(Event::Key(studio(), signs(public(&phone.key), &other)));
    phone.watches(&studio());
    phone.hears(&studio(), &notice);
    assert!(phone.sent().is_empty());
    assert_eq!(phone.sheet().stage, Stage::Open);
}

#[test]
fn in_the_back_nothing_of_a_request_stays() {
    let notice = any(&studio(), &id(1), "Delete a key");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    let old = phone.watch(&studio());
    phone.does(Event::InFront(false));
    assert!(phone.verify.sheet().is_none());
    assert_eq!(phone.verify.watch(&studio()), None);
    assert!(phone.kept.is_empty(), "it doesn't count as closed");
    phone.does(Event::InFront(true));
    // The app was so short in the back that the watch still stands. It has to be another one all the same.
    assert_ne!(phone.watch(&studio()), old);
    phone.does(Event::WatchEnded(studio(), old));
    phone.watches(&studio());
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().works_from, phone.now.steady + NEW);
}

#[test]
fn a_yes_stays_a_yes_on_the_way_through_the_back() {
    let notice = plain(&studio(), &id(1), "Turn on Sleep");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    phone.approves();
    let (sending, call) = phone.sent().remove(0);
    phone.is_answered(sending, AnswerEnd::NotKnown);
    phone.does(Event::InFront(false));
    phone.loses(&studio());
    phone.passes(20 * SECOND);
    assert!(phone.take().is_empty());
    phone.does(Event::InFront(true));
    phone.connects(&studio(), &[]);
    let (sending, again) = phone.sent().remove(0);
    assert_eq!(again, call);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().stage, Stage::Approving);
    assert_eq!(phone.sheet().decline, Decline::Not);
    phone.is_answered(sending, taken());
    assert!(phone.verify.sheet().is_none());

    // A check that is open belongs to a request that isn't here any more.
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    phone.does(Event::InFront(false));
    assert_eq!(phone.take(), [Action::EndSign(to_sign.id)]);
}

#[test]
fn an_answered_request_isnt_replayed_and_is_asked_for_all_the_same() {
    let mut phone = Phone::new();
    phone.connects(&studio(), &["presence-marks-v1"]);
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    phone.approves();
    let (sending, call) = phone.sent().remove(0);
    phone.is_answered(sending, AnswerEnd::NotKnown);
    phone.loses(&studio());
    phone.connects(&studio(), &["presence-marks-v1"]);
    phone.hears(&studio(), &serde_json::json!({"replayed": true}));
    let (sending, again) = phone.sent().remove(0);
    assert_eq!(again, call);
    assert_eq!(phone.sheet().stage, Stage::Approving);
    phone.is_answered(sending, taken());
    assert!(phone.said().is_empty());
}

#[test]
fn a_computer_that_isnt_paired_any_more_takes_its_requests_along() {
    let mut phone = Phone::ready();
    phone.connects(&attic(), &[]);
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    phone.hears(&attic(), &plain(&attic(), &id(1), "Turn off Sleep"));
    phone.does(Event::Unpaired(studio()));
    assert_eq!(phone.sheet().computer, attic());
    assert_eq!(phone.verify.watch(&studio()), None);
}

#[test]
fn what_an_earlier_watch_sends_counts_for_nothing() {
    let mut phone = Phone::ready();
    let old = phone.watch(&studio());
    phone.does(Event::InFront(false));
    phone.does(Event::InFront(true));
    let body = plain(&studio(), &id(1), "Turn on Sleep").to_string();
    let notice = |number| {
        Event::Notice(
            studio(),
            number,
            phone_verify::Body(body.clone().into_bytes()),
        )
    };
    phone.does(notice(old));
    assert!(phone.verify.sheet().is_none());
    phone.watches(&studio());
    let new = phone.watch(&studio());
    phone.does(notice(new));
    assert!(phone.verify.sheet().is_some());
}
