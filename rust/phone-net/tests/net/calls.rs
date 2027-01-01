//! Readings, looks and changes.

use std::time::Duration;

use cortexkit_fed_client::{ClientStore as _, SettlementTransition};
use fed_core::frame::{CallFrameKind, EffectRef};
use phone_core::phone_documents::Rank;
use phone_core::phone_permissions::Why;
use phone_core::{
    ChangeEnd, LookNumber, NotRun, Order, Refusal, Report, Said, Sequence, UnknownCause,
};
use phone_net::Line;
use phone_net::fakes::{Asked, Offer, Reply, Seen};
use phone_store::{ExactPairing, ForSent};
use phone_wire::COMPUTER_PAGE_READ;
use phone_wire::services::CALLOSUM;
use serde_json::{Value, json};

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

fn body(text: &str) -> Reply {
    Reply::Body(text.as_bytes().to_vec())
}

fn given_up(log: &[Seen]) -> usize {
    let given_up = |line: &&Seen| matches!(line, Seen::CallGivenUp(_));
    log.iter().filter(given_up).count()
}

#[test]
fn what_each_refusal_of_a_reading_means() {
    use Refusal::{NotAllowed, NotNow, Restoring, TooLarge, Updating};
    let unavailable = "fed_target_unavailable";
    let warming = json!({"host_refusal": "module_warming"});
    let lacking = json!({
        "host_refusal": "module_warming", "host_reason": "required_capability_unprovided",
    });
    let table = [
        ("fed_not_exposed", Value::Null, NotAllowed),
        ("fed_unknown_module", Value::Null, NotAllowed),
        ("fed_subscription_unsupported", Value::Null, NotAllowed),
        ("fed_bad_call", Value::Null, NotAllowed),
        ("fed_mutability_stale", Value::Null, NotAllowed),
        ("fed_body_too_large", Value::Null, TooLarge),
        ("reply_too_large", Value::Null, TooLarge),
        (
            unavailable,
            json!({"host_refusal": "module_reloading"}),
            Updating,
        ),
        (unavailable, warming, Updating),
        (unavailable, lacking, NotNow),
        (unavailable, json!({"host_reason": "restoring"}), Restoring),
        ("fed_busy", json!({"host_reason": "restoring"}), NotNow),
        (unavailable, json!({"expected_back": false}), NotNow),
        (unavailable, json!({"host_refusal": 7}), NotNow),
        (unavailable, json!("no object"), NotNow),
        (unavailable, Value::Null, NotNow),
        ("fed_not_ready", Value::Null, NotNow),
        ("fed_busy", Value::Null, NotNow),
        ("fed_never_heard_of", Value::Null, NotNow),
        (
            "a_service_of_its_own",
            json!({"host_refusal": "module_reloading"}),
            NotNow,
        ),
    ];
    let mut scene = Scene::still();
    let at = scene.connected();
    for (code, detail, meaning) in table {
        at.computer
            .answers("ask.list", move |_| Reply::Refused(code, detail.clone()));
        let reading = scene.read(at.session, &[call(READ, "{}")], LONG);
        let refused = Report::Refused(reading, meaning, code.to_owned(), None);
        assert_eq!(scene.next(), refused);
    }
    scene.nothing();
}

/// The reason goes along unread. Whatever isn't one costs nothing else, and neither stands in any debug text.
#[test]
fn a_refusal_of_a_reading_brings_its_reason() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let causes = json!([{"code": "database_damaged", "group": "disk"}]);
    for (detail, expected) in [
        (json!({"causes": causes}), Why::of_value(&causes)),
        (json!({"other": 1}), None),
        (json!({"causes": ["database_damaged"]}), None),
        (json!({"causes": [{"code": "a".repeat(Why::MOST)}]}), None),
    ] {
        at.computer.answers("ask.list", move |_| {
            Reply::Refused("store_error", detail.clone())
        });
        let reading = scene.read(at.session, &[call(READ, "{}")], LONG);
        let report = scene.next();
        assert!(!format!("{report:?}").contains("database_damaged"));
        let code = "store_error".to_owned();
        let refused = Report::Refused(reading, Refusal::NotNow, code, expected);
        assert_eq!(report, refused);
    }
    scene.nothing();
}

/// Each recorded refusal as a phone gets it, to a reading and to a change. Only one of them says that the computer is being brought back
/// from a backup.
#[test]
fn the_recorded_refusals_of_a_computer_whose_service_is_away() {
    let expected = [
        (
            "warming_required_capability_unprovided",
            Refusal::NotNow,
            NotRun::NotReady,
        ),
        (
            "warming_unknown_reason",
            Refusal::Updating,
            NotRun::Updating,
        ),
        (
            "not_a_route_open_refusal",
            Refusal::NotNow,
            NotRun::NotReady,
        ),
        (
            "restoring_from_a_backup",
            Refusal::Restoring,
            NotRun::Restoring,
        ),
    ];
    let recorded = include_str!("../../fixtures/host-refusal-hint-v1.1/host-refusal-hint.jsonl");
    let recorded: Vec<Value> = (recorded.lines())
        .filter(|line| !line.starts_with("//"))
        .map(|line| serde_json::from_str(line).expect("a recorded line"))
        .collect();
    assert_eq!(recorded.len(), expected.len());
    let mut scene = Scene::still();
    let at = scene.connected();
    for (line, (name, refusal, not_run)) in recorded.iter().zip(expected) {
        assert_eq!(line["name"], name);
        let body = &line["terminal"]["body"];
        let code = "fed_target_unavailable";
        assert_eq!(body["code"], code);
        let reply = Reply::Refused(code, body["detail"].clone());
        let again = reply.clone();
        at.computer.answers("ask.list", move |_| reply.clone());
        at.computer.answers("ask.answer", move |_| again.clone());
        let reading = scene.read(at.session, &[call(READ, "{}")], LONG);
        let refused = Report::Refused(reading, refusal, code.to_owned(), None);
        assert_eq!(scene.next(), refused, "{name}");
        let change = scene.change(&at.key, call(CHANGE, "{}"), LONG);
        let end = Report::ChangeEnded(change, ChangeEnd::DidNotRun(not_run));
        assert_eq!(scene.next(), end, "{name}");
    }
    scene.nothing();
}

#[test]
fn an_operation_that_isnt_in_the_list_is_never_sent() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let unknown = call(Offer::Reads("prefrontal", "unknown"), "{}");
    let elsewhere = call(Offer::Reads("entorhinal", "ask.list"), "{}");
    // One that changes something is no reading, whatever the work loop thinks.
    for call in [unknown, elsewhere, call(CHANGE, "{}")] {
        let reading = scene.read(at.session, &[call], LONG);
        let refused = Report::Refused(
            reading,
            Refusal::NotAllowed,
            "unknown_method".to_owned(),
            None,
        );
        assert_eq!(scene.next(), refused);
    }
    assert!(calls_in(&at.computer.log()).is_empty());
}

#[test]
fn a_call_that_uses_up_its_patience_is_too_slow() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| Reply::Later);
    let quick = scene.read(at.session, &[call(READ, "{}")], 20_000);
    let patient = scene.read(at.session, &[call(READ, "{}")], 40_000);
    scene.asked(&at.computer, 2);
    scene.pass(19 * SECOND);
    scene.nothing();
    scene.pass(2 * SECOND);
    assert_eq!(scene.next(), Report::TooSlow(quick));
    scene.nothing();
    scene.pass(20 * SECOND);
    assert_eq!(scene.next(), Report::TooSlow(patient));
    // The computer has a clock for the same call, and it may be the first one.
    let refused = |_: &_| Reply::Refused("fed_deadline", Value::Null);
    at.computer.answers("ask.list", refused);
    let reading = scene.read(at.session, &[call(READ, "{}")], 20_000);
    assert_eq!(scene.next(), Report::TooSlow(reading));
    scene.nothing();
}

/// The answer with all Fonsos of a computer takes longer than the patience on a weak mobile network. Giving up would mean beginning
/// again for ever. Other calls of the session wait behind it, and so does the answer to a check, and none of them is given up either.
#[test]
fn an_answer_that_takes_long_to_arrive_is_no_silence() {
    const LARGE: usize = 1 << 20;
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer
        .answers("ask.list", |_| Reply::Body(vec![b' '; LARGE]));
    at.computer.sends_slowly(LARGE as u64 / 40);
    let large = scene.read(at.session, &[call(READ, "{}")], 20_000);
    scene.asked(&at.computer, 1);
    scene.pass(5 * SECOND);
    let behind = scene.read(at.session, &[call(READ_TOO, "{}")], 20_000);
    scene.order(Order::Check(at.link));
    scene.pass(12 * SECOND);
    assert_eq!(scene.next(), Report::LinkAlive(at.link));
    scene.pass(12 * SECOND);
    scene.nothing();
    scene.pass(20 * SECOND);
    let told = [scene.next(), scene.next()];
    assert!(
        matches!(&told[0], Report::Answered(its, answers) if *its == large && answers[0].len() == LARGE)
    );
    assert!(matches!(told[1], Report::Answered(its, _) if its == behind));
    scene.nothing();
}

#[test]
fn all_answers_come_together_and_in_the_order_of_the_calls() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| Reply::Later);
    let calls = ["1", "2", "3"].map(|number| call(READ, &format!(r#"{{"n":{number}}}"#)));
    let reading = scene.read(at.session, &calls, LONG);
    scene.asked(&at.computer, 3);
    // They are under way side by side, so the computer may get them in any order.
    let its_number = |wanted: i64| {
        let log = at.computer.log().into_iter();
        let mut calls = log.filter_map(|line| match line {
            Seen::Call(asked) => Some(asked),
            _ => None,
        });
        let is_it = |asked: &Asked| {
            let body: Value = serde_json::from_slice(&asked.body).expect("a call");
            body["params"]["n"] == wanted
        };
        calls.find(is_it).expect("it was asked").call
    };
    for wanted in [3, 1, 2] {
        scene.nothing();
        at.computer
            .reply(its_number(wanted), body(&wanted.to_string()));
    }
    let answers = ["1", "2", "3"].map(|text| text.as_bytes().to_vec());
    assert_eq!(scene.next(), Report::Answered(reading, answers.to_vec()));
    scene.nothing();
}

#[test]
fn one_refusal_ends_the_reading_and_the_other_calls_are_given_up() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| Reply::Later);
    let reading = scene.read(at.session, &[call(READ, "{}"), call(READ, "{}")], LONG);
    scene.asked(&at.computer, 2);
    at.computer
        .reply(1, Reply::Refused("fed_busy", Value::Null));
    let refused = Report::Refused(reading, Refusal::NotNow, "fed_busy".to_owned(), None);
    assert_eq!(scene.next(), refused);
    scene.sees(&at.computer, |log| log.contains(&Seen::CallGivenUp(0)));
    at.computer.reply(0, body("late"));
    scene.nothing();
}

#[test]
fn a_reading_that_is_forgotten_says_nothing_and_its_number_can_come_again() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| Reply::Later);
    let reading = scene.read(at.session, &[call(READ, "{}")], LONG);
    scene.asked(&at.computer, 1);
    scene.order(Order::ForgetReading(reading));
    scene.sees(&at.computer, |log| given_up(log) == 1);
    scene.nothing();
    // The next page of an answer comes with the number of the first one, at once.
    let reading = scene.numbers.reading();
    for page in ["1", "2", "3"] {
        at.computer.answers("ask.list", move |_| body(page));
        scene.order(Order::Read {
            reading,
            session: at.session,
            calls: vec![call(READ, "{}")],
            patience: LONG,
        });
        let answer = vec![page.as_bytes().to_vec()];
        assert_eq!(scene.next(), Report::Answered(reading, answer));
    }
}

#[test]
fn six_calls_are_open_at_most_and_a_look_goes_first() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| Reply::Later);
    let many = vec![call(READ, "{}"); 16];
    let reading = scene.read(at.session, &many, LONG);
    // Two places are never for the lists, so that somebody who waits gets one at once.
    scene.asked(&at.computer, 4);
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), 4);
    // One after the other, because two looks at once can arrive in any order.
    let slow = [5, 6].map(|count| {
        let look = scene.look(&at.key, call(READ, "{}"), LONG);
        scene.asked(&at.computer, count);
        look
    });
    let look = scene.look(&at.key, call(READ_TOO, "{}"), LONG);
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), 6);
    // The next place is for the look.
    at.computer.reply(0, body("0"));
    let answer = Said::Body(br#"{"result":{}}"#.to_vec());
    assert_eq!(
        scene.next(),
        Report::Looked(look, Some(answer), Some(at.session))
    );
    let log = at.computer.log();
    let asked = log.iter().filter_map(|line| match line {
        Seen::Call(asked) => Some(asked.operation.as_str()),
        _ => None,
    });
    assert_eq!(asked.skip(6).take(1).collect::<Vec<_>>(), ["rooms.list"]);
    for (number, look) in (4..).zip(slow) {
        at.computer.reply(number, body("slow"));
        let answer = Said::Body(b"slow".to_vec());
        assert_eq!(
            scene.next(),
            Report::Looked(look, Some(answer), Some(at.session))
        );
    }
    // Numbers 4 to 6 were the looks.
    for number in (1..4).chain(7..19) {
        scene.asked(&at.computer, number + 1);
        at.computer.reply(number, body("x"));
    }
    match scene.next() {
        Report::Answered(its, answers) => {
            assert_eq!((its, answers.len()), (reading, 16));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_same_computer_answers_on_a_different_session_after_reconnecting() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| body("same"));
    let answer = Some(Said::Body(b"same".to_vec()));
    let first = scene.look(&at.key, call(READ, "{}"), LONG);
    assert_eq!(
        scene.next(),
        Report::Looked(first, answer.clone(), Some(at.session))
    );
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    let next = scene.up(at.link);
    assert_ne!(next, at.session);
    let second = scene.look(&at.key, call(READ, "{}"), LONG);
    assert_eq!(scene.next(), Report::Looked(second, answer, Some(next)));
}

#[test]
fn a_scoped_look_cannot_reach_the_replacement_session() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| body("replacement"));
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    let next = scene.up(at.link);
    assert_ne!(next, at.session);

    let look = |number, session| Order::LookInSession {
        look: LookNumber(number),
        computer: at.key.clone(),
        session,
        call: call(READ, "{}"),
        time: LONG,
    };
    scene.order(look(1, at.session));
    assert_eq!(scene.next(), Report::LookNotSent(LookNumber(1)));
    assert!(calls_in(&at.computer.log()).is_empty());

    scene.order(look(2, next));
    let answer = Said::Body(b"replacement".to_vec());
    assert_eq!(
        scene.next(),
        Report::Looked(LookNumber(2), Some(answer), Some(next))
    );
    assert_eq!(calls_in(&at.computer.log()).len(), 1);
}

#[test]
fn a_scoped_look_without_a_reply_is_not_reported_unsent() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| Reply::Later);
    let look = LookNumber(1);
    scene.order(Order::LookInSession {
        look,
        computer: at.key,
        session: at.session,
        call: call(READ, "{}"),
        time: LONG,
    });
    scene.asked(&at.computer, 1);
    at.computer.breaks();
    let told = [scene.next(), scene.next()];
    assert!(told.contains(&Report::Looked(look, None, None)), "{told:?}");
    assert!(told.contains(&Report::SessionDown(at.link)), "{told:?}");
}

#[test]
fn the_pairing_page_look_keeps_the_reply_bytes() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let offer = Offer::Reads(CALLOSUM, COMPUTER_PAGE_READ);
    at.computer.offers(&[offer]);
    assert!(matches!(scene.next(), Report::PairingIdentity(session, _) if session == at.session));
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));

    let raw = r#"{"phone":"first", "phone":"second"}"#;
    at.computer.answers(COMPUTER_PAGE_READ, move |asked| {
        assert_eq!(
            asked.body,
            br#"{"method":"callosum.computer_page_read","params":{}}"#
        );
        assert!(!asked.changes);
        body(raw)
    });
    scene.order(Order::LookInSession {
        look: LookNumber(1),
        computer: at.key,
        session: at.session,
        call: call(offer, "{}"),
        time: LONG,
    });
    let answer = Said::Body(raw.as_bytes().to_vec());
    assert_eq!(
        scene.next(),
        Report::Looked(LookNumber(1), Some(answer), Some(at.session))
    );
}

#[test]
fn a_queued_pairing_page_never_goes_out_for_a_replaced_pairing() {
    let offer = Offer::Reads(CALLOSUM, COMPUTER_PAGE_READ);
    for replace_pairing in [false, true] {
        let mut scene = Scene::still();
        let at = scene.connected();
        at.computer.offers(&[READ, offer]);
        assert!(
            matches!(scene.next(), Report::PairingIdentity(session, _) if session == at.session)
        );
        assert_eq!(scene.next(), Report::OperationsChanged(at.link));
        at.computer.answers("ask.list", |_| Reply::Later);
        at.computer.answers(COMPUTER_PAGE_READ, |_| body("page"));

        let calls = vec![call(READ, "{}"); 4];
        let _reading = scene.read(at.session, &calls, LONG);
        let release = scene.asked(&at.computer, 4);
        for count in [5, 6] {
            scene.look(&at.key, call(READ, "{}"), LONG);
            scene.asked(&at.computer, count);
        }

        let look = LookNumber(100);
        scene.order(Order::LookInSession {
            look,
            computer: at.key.clone(),
            session: at.session,
            call: call(offer, "{}"),
            time: LONG,
        });
        scene.pass(SECOND);
        scene.nothing();
        assert_eq!(calls_in(&at.computer.log()).len(), 6);

        if replace_pairing {
            // Change the store directly so the driver still has the old roster and live session.
            let store = &scene.phone.store;
            let old = ExactPairing {
                file_name: scene.phone.sent.identity().name,
                computer: at.computer.key(),
                number: store.computers().unwrap()[0].pairing,
            };
            store.unpair_local(&old, &ForSent::default()).unwrap();
            store.pin_peer(old.computer).unwrap();
            assert_ne!(store.computers().unwrap()[0].pairing, old.number);
        }
        at.computer.reply(release, body("slot released"));
        let looked = scene.next();
        let page_calls = at
            .computer
            .log()
            .into_iter()
            .filter(
                |line| matches!(line, Seen::Call(asked) if asked.operation == COMPUTER_PAGE_READ),
            )
            .count();
        if replace_pairing {
            assert_eq!(page_calls, 0, "the old session sent the queued page");
            assert_eq!(looked, Report::LookNotSent(look));
        } else {
            assert_eq!(page_calls, 1);
            let answer = Said::Body(b"page".to_vec());
            assert_eq!(looked, Report::Looked(look, Some(answer), Some(at.session)));
        }
    }
}

#[test]
fn a_look_has_one_end_or_none_when_its_forgotten() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let refused = |_: &_| Reply::Refused("gone", json!({"at": 1}));
    at.computer.answers("ask.list", refused);
    let look = scene.look(&at.key, call(READ, "{}"), LONG);
    let said = Said::Refused {
        code: "gone".to_owned(),
        message: Some("no".to_owned()),
        detail: Some(br#"{"at":1}"#.to_vec()),
    };
    assert_eq!(
        scene.next(),
        Report::Looked(look, Some(said), Some(at.session))
    );

    at.computer.answers("ask.list", |_| Reply::Later);
    let slow = scene.look(&at.key, call(READ, "{}"), 3_000);
    let forgotten = scene.look(&at.key, call(READ, "{}"), 3_000);
    scene.asked(&at.computer, 3);
    scene.order(Order::ForgetLook(forgotten));
    scene.pass(4 * SECOND);
    assert_eq!(scene.next(), Report::Looked(slow, None, None));
    scene.nothing();

    let dies = scene.look(&at.key, call(READ, "{}"), LONG);
    scene.asked(&at.computer, 4);
    at.computer.breaks();
    let told = [scene.next(), scene.next()];
    assert!(told.contains(&Report::Looked(dies, None, None)), "{told:?}");
    assert!(told.contains(&Report::SessionDown(at.link)), "{told:?}");
    // Without a session there is no answer, at once.
    let late = scene.look(&at.key, call(READ, "{}"), LONG);
    assert_eq!(scene.next(), Report::Looked(late, None, None));
}

/// The pieces of a document are its bytes and no JSON, so nothing on the way may look into them. And whether one that doesn't come can
/// be asked for in another way is known only by the code of the refusal.
#[test]
fn a_fetch_brings_bytes_as_they_are_and_refusals_with_their_code() {
    const PIECE: Offer = Offer::Reads("prefrontal", "operator.file_read_range");
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.offers(&[PIECE]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    let bytes: Vec<u8> = (0..=255).cycle().take(1 << 20).collect();
    let its = bytes.clone();
    at.computer.answers("operator.file_read_range", move |_| {
        Reply::Body(its.clone())
    });
    let mut fetch = |number| {
        let look = LookNumber(number);
        scene.order(Order::Fetch {
            look,
            computer: at.key.clone(),
            call: call(PIECE, "{}"),
            time: 30_000,
            rank: Rank::Opened,
        });
        match scene.next() {
            Report::Looked(its, answer, Some(session)) if its == look && session == at.session => {
                answer.expect("there's an answer")
            }
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(fetch(1 << 62), Said::Body(bytes));
    let refused = |_: &_| Reply::Refused("file_changed", Value::Null);
    at.computer.answers("operator.file_read_range", refused);
    let Said::Refused { code, .. } = fetch((1 << 62) + 1) else {
        panic!("it was refused");
    };
    assert_eq!(code, "file_changed");
}

// Changes

#[test]
fn a_change_confirmed_in_an_old_session_does_not_leave_on_the_new_one() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.answer", |_| body("done"));
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    let current = scene.up(at.link);
    assert_ne!(current, at.session);
    let not_sent = ChangeEnd::DidNotRun(NotRun::NoConnection);
    for (n, session, end) in [(1, at.session, not_sent), (2, current, done())] {
        let change = phone_core::ChangeNumber(n);
        scene.order(Order::Change {
            report_handoff: true,
            change,
            session: Some(session),
            computer: at.key.clone(),
            sequence: Sequence::Now,
            call: call(CHANGE, "{}"),
            piece: None,
            time: LONG,
        });
        if session == current {
            assert_eq!(scene.next(), Report::ChangeHandedOver(change, current));
        }
        assert_eq!(scene.next(), Report::ChangeEnded(change, end));
    }
    assert_eq!(calls_in(&at.computer.log()).len(), 1);
}

#[test]
fn what_each_end_of_a_change_means() {
    use NotRun::{NotOffered, NotReady, TooLarge, Updating};
    let unavailable = "fed_target_unavailable";
    let refused = |code: &str, detail: Option<&str>| {
        ChangeEnd::Ran(Said::Refused {
            code: code.to_owned(),
            message: Some("no".to_owned()),
            detail: detail.map(|text| text.as_bytes().to_vec()),
        })
    };
    let not = ChangeEnd::DidNotRun;
    let table = [
        (body("done"), ChangeEnd::Ran(Said::Body(b"done".to_vec()))),
        (
            Reply::Refused("already_answered", json!({"round": 2})),
            refused("already_answered", Some(r#"{"round":2}"#)),
        ),
        // The service has done it, and only its answer was too large. So it's no "didn't run".
        (
            Reply::Refused("fed_body_too_large", Value::Null),
            ChangeEnd::Unknown(UnknownCause::AnswerLeftOut),
        ),
        (
            Reply::Refused("fed_not_exposed", Value::Null),
            not(NotOffered),
        ),
        (
            Reply::Refused("fed_unknown_module", Value::Null),
            not(NotOffered),
        ),
        (Reply::Refused("fed_bad_call", Value::Null), not(NotOffered)),
        (
            Reply::Refused("fed_payload_too_large", Value::Null),
            not(TooLarge),
        ),
        (Reply::Refused("fed_busy", Value::Null), not(NotReady)),
        (Reply::Refused(unavailable, Value::Null), not(NotReady)),
        (
            Reply::Refused(unavailable, json!({"host_refusal": "module_reloading"})),
            not(Updating),
        ),
        (
            Reply::Refused("fed_internal", Value::Null),
            ChangeEnd::Unknown(UnknownCause::NobodyKnows),
        ),
    ];
    let mut scene = Scene::still();
    let at = scene.connected();
    for (reply, end) in table {
        at.computer.answers("ask.answer", move |asked| {
            assert!(asked.changes);
            reply.clone()
        });
        let change = scene.change(&at.key, call(CHANGE, "{}"), LONG);
        assert_eq!(scene.next(), Report::ChangeEnded(change, end));
    }
    scene.nothing();
}

/// The person sees that it's done, although the connection has died before the answer was there.
#[test]
fn the_next_session_finds_out_what_became_of_a_change() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let table = [
        (
            Reply::DoneAndLost(b"done".to_vec()),
            ChangeEnd::Ran(Said::Body(b"done".to_vec())),
        ),
        (Reply::Lost, ChangeEnd::DidNotRun(NotRun::NoConnection)),
        // It has run, well or with an error, and its answer is too long for the phone. The next session begins all the same.
        (
            Reply::LeftOut(true),
            ChangeEnd::Unknown(UnknownCause::AnswerLeftOut),
        ),
        (
            Reply::LeftOut(false),
            ChangeEnd::Unknown(UnknownCause::AnswerLeftOut),
        ),
    ];
    for (reply, end) in table {
        at.computer.answers("ask.answer", move |_| reply.clone());
        let before = calls_in(&at.computer.log()).len();
        let change = scene.change(&at.key, call(CHANGE, "{}"), LONG);
        assert_eq!(scene.next(), Report::SessionDown(at.link));
        scene.nothing();
        scene.pass(2 * SECOND);
        let told = [scene.next(), scene.next()];
        assert!(told.contains(&Report::ChangeEnded(change, end)), "{told:?}");
        assert_eq!(
            calls_in(&at.computer.log()).len(),
            before + 1,
            "it was sent twice"
        );
        scene.nothing();
    }
}

#[test]
fn a_change_whose_computer_never_comes_back_is_unknown_in_the_end() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer
        .answers("ask.answer", |_| Reply::DoneAndLost(b"done".to_vec()));
    let change = scene.change(&at.key, call(CHANGE, "{}"), 60_000);
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    // The link goes, too, and the change still has its end.
    scene.order(Order::Disconnect(at.link));
    scene.pass(59 * SECOND);
    scene.nothing();
    scene.pass(2 * SECOND);
    let cause = UnknownCause::ConnectionEnded;
    let unknown = Report::ChangeEnded(change, ChangeEnd::Unknown(cause));
    assert_eq!(scene.next(), unknown);
    scene.nothing();
}

#[test]
fn a_change_without_a_session_didnt_run() {
    let mut scene = Scene::still();
    let at = scene.connected();
    scene.order(Order::Disconnect(at.link));
    let change = scene.change(&at.key, call(CHANGE, "{}"), LONG);
    let end = ChangeEnd::DidNotRun(NotRun::NoConnection);
    assert_eq!(scene.next(), Report::ChangeEnded(change, end));
    let nobody = "08".repeat(32).as_str().into();
    let change = scene.change(&nobody, call(CHANGE, "{}"), LONG);
    let end = ChangeEnd::DidNotRun(NotRun::NoConnection);
    assert_eq!(scene.next(), Report::ChangeEnded(change, end));
}

/// The services of a computer start one after the other, and a person can be quicker.
#[test]
fn a_change_waits_a_moment_for_a_service_that_has_only_just_started() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    computer.offers(&[READ]);
    let key = scene.phone.pairs(&computer);
    let link = scene.connect(&key);
    scene.up(link);
    let first = scene.change(&key, call(CHANGE, r#"{"n":1}"#), LONG);
    let second = scene.change(&key, call(CHANGE, r#"{"n":2}"#), LONG);
    scene.pass(3 * SECOND);
    scene.nothing();
    computer.offers(&OFFERS);
    let ran = ChangeEnd::Ran(Said::Body(br#"{"result":{}}"#.to_vec()));
    let mut told = vec![scene.next(), scene.next(), scene.next()];
    told.retain(|report| *report != Report::OperationsChanged(link));
    let ends = [first, second].map(|change| Report::ChangeEnded(change, ran.clone()));
    assert_eq!(told, ends);

    // Later on, what isn't offered isn't offered.
    computer.offers(&[READ]);
    assert_eq!(scene.next(), Report::OperationsChanged(link));
    let third = scene.change(&key, call(CHANGE, "{}"), LONG);
    scene.pass(6 * SECOND);
    let end = ChangeEnd::DidNotRun(NotRun::NotOffered);
    assert_eq!(scene.next(), Report::ChangeEnded(third, end.clone()));
    let fourth = scene.change(&key, call(CHANGE, "{}"), LONG);
    assert_eq!(scene.next(), Report::ChangeEnded(fourth, end));
    scene.nothing();
}

#[test]
fn changes_of_one_sequence_go_one_after_the_other() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.answer", |_| Reply::Later);
    let changes: Vec<_> = (0..3)
        .map(|_| scene.change(&at.key, call(CHANGE, "{}"), LONG))
        .collect();
    for (number, change) in changes.into_iter().enumerate() {
        scene.asked(&at.computer, number + 1);
        scene.nothing();
        assert_eq!(calls_in(&at.computer.log()).len(), number + 1);
        at.computer.reply(number, body("done"));
        let end = ChangeEnd::Ran(Said::Body(b"done".to_vec()));
        assert_eq!(scene.next(), Report::ChangeEnded(change, end));
    }
}

/// One that waits behind a slow one doesn't go out when nobody waits for it any more.
#[test]
fn the_time_of_a_change_counts_from_its_order() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.answer", |_| Reply::Later);
    let slow = scene.change(&at.key, call(CHANGE, "{}"), LONG);
    let waits = scene.change(&at.key, call(CHANGE, "{}"), 10_000);
    scene.asked(&at.computer, 1);
    scene.pass(11 * SECOND);
    // Not "unknown": the library has let it wait and has never sent it.
    let end = ChangeEnd::DidNotRun(NotRun::NotReady);
    assert_eq!(scene.next(), Report::ChangeEnded(waits, end));
    at.computer.reply(0, body("done"));
    let done = ChangeEnd::Ran(Said::Body(b"done".to_vec()));
    assert_eq!(scene.next(), Report::ChangeEnded(slow, done));
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), 1);
}

fn done() -> ChangeEnd {
    ChangeEnd::Ran(Said::Body(b"done".to_vec()))
}

/// Four changes at once for one computer is the most, and what has no turn keeps the last place. So a "Stop" goes out
/// whatever else is on its way.
#[test]
fn a_stop_goes_at_once_and_other_sequences_go_side_by_side() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.answer", |_| Reply::Later);
    let mut order = |sequence: Sequence| {
        let call = call(CHANGE, "{}");
        scene.change_in(sequence, &at.key, call, LONG)
    };
    let slow = order(Sequence::UPLOADS);
    let behind = order(Sequence::UPLOADS);
    let post = order(Sequence::room("rm_1"));
    let message = order(Sequence::chat("ses_1"));
    // The three places for what goes in turn are taken.
    let fourth = order(Sequence::SMALL_THINGS);
    let stop = order(Sequence::Now);
    scene.asked(&at.computer, 4);
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), 4);
    at.computer.reply(3, body("done"));
    assert_eq!(scene.next(), Report::ChangeEnded(stop, done()));

    // The next free place goes to whoever has waited for it, and the second piece still waits for the first.
    at.computer.reply(1, body("done"));
    assert_eq!(scene.next(), Report::ChangeEnded(post, done()));
    scene.asked(&at.computer, 5);
    at.computer.reply(4, body("done"));
    assert_eq!(scene.next(), Report::ChangeEnded(fourth, done()));
    at.computer.reply(2, body("done"));
    assert_eq!(scene.next(), Report::ChangeEnded(message, done()));
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), 5);
    at.computer.reply(0, body("done"));
    assert_eq!(scene.next(), Report::ChangeEnded(slow, done()));
    scene.asked(&at.computer, 6);
    at.computer.reply(5, body("done"));
    assert_eq!(scene.next(), Report::ChangeEnded(behind, done()));
}

/// While a change still runs on the computer, nothing of its sequence goes, also when nobody waits for its answer any more and in the
/// next session. The others go as soon as there is a session, and nothing goes twice.
#[test]
fn a_doubt_holds_back_only_its_own_sequence() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.answer", |asked| {
        match String::from_utf8_lossy(&asked.body).contains("slow") {
            true => Reply::Later,
            false => body("done"),
        }
    });
    let slow = call(CHANGE, r#"{"n":"slow"}"#);
    let slow = scene.change_in(Sequence::UPLOADS, &at.key, slow, 5_000);
    let behind = scene.change_in(Sequence::UPLOADS, &at.key, call(CHANGE, "{}"), LONG);
    scene.asked(&at.computer, 1);
    let other = scene.change_in(Sequence::chat("ses_1"), &at.key, call(CHANGE, "{}"), LONG);
    assert_eq!(scene.next(), Report::ChangeEnded(other, done()));
    scene.nothing();

    // The computer says nothing in time, and the connection is there. Nobody knows, and the reason is in the record, too.
    scene.pass(5 * SECOND);
    let cause = UnknownCause::DeadlinePassed;
    let unknown = Report::ChangeEnded(slow, ChangeEnd::Unknown(cause));
    assert_eq!(scene.next(), unknown);
    let noted =
        |line: &Line| matches!(line, Line::Called { end, .. } if end == "Unknown: DeadlinePassed");
    assert!(scene.record().iter().any(noted));
    let other = scene.change_in(Sequence::Now, &at.key, call(CHANGE, "{}"), LONG);
    assert_eq!(scene.next(), Report::ChangeEnded(other, done()));
    // The library asks the computer now and then, and hears that it's still working on it.
    scene.pass(10 * SECOND);
    scene.nothing();

    // With the connection, whatever still waits for its turn ends as never sent. It isn't kept waiting for the next one.
    at.computer.breaks();
    // The test clock can advance before the socket reports the break. Wait for both consequences first.
    let told = [scene.next(), scene.next()];
    assert!(told.contains(&Report::SessionDown(at.link)), "{told:?}");
    let not_sent = ChangeEnd::DidNotRun(NotRun::NoConnection);
    assert!(
        told.contains(&Report::ChangeEnded(behind, not_sent)),
        "{told:?}"
    );
    scene.pass(2 * SECOND);
    scene.up(at.link);
    let before = calls_in(&at.computer.log()).len();
    let again = scene.change_in(Sequence::UPLOADS, &at.key, call(CHANGE, "{}"), LONG);
    scene.pass(5 * SECOND);
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), before);
    at.computer.reply(0, body("done"));
    scene.pass(30 * SECOND);
    assert_eq!(scene.next(), Report::ChangeEnded(again, done()));
    scene.nothing();
    let is_slow = |line: &&Seen| matches!(line, Seen::Call(asked) if String::from_utf8_lossy(&asked.body).contains("slow"));
    let slow_ones = at.computer.log().iter().filter(is_slow).count();
    assert_eq!(slow_ones, 1, "it was sent twice");
}

/// One that waits for a service that starts holds back what comes behind it in its sequence, and nothing else.
#[test]
fn a_service_that_starts_holds_up_only_its_own_sequence() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    computer.offers(&[READ]);
    let key = scene.phone.pairs(&computer);
    let link = scene.connect(&key);
    scene.up(link);
    let first = scene.change(&key, call(CHANGE, r#"{"n":1}"#), LONG);
    // Its time is over while the first one still waits.
    let short = scene.change(&key, call(CHANGE, r#"{"n":2}"#), 1_000);
    let third = scene.change(&key, call(CHANGE, r#"{"n":3}"#), LONG);
    scene.pass(2 * SECOND);
    let end = ChangeEnd::DidNotRun(NotRun::NotReady);
    assert_eq!(scene.next(), Report::ChangeEnded(short, end));
    computer.offers(&OFFERS);
    let mut told = vec![scene.next(), scene.next(), scene.next()];
    told.retain(|report| *report != Report::OperationsChanged(link));
    let ran = ChangeEnd::Ran(Said::Body(br#"{"result":{}}"#.to_vec()));
    assert_eq!(
        told,
        [first, third].map(|its| Report::ChangeEnded(its, ran.clone()))
    );
}

#[test]
fn withdrawing_a_change_before_the_driver_reads_it_prevents_a_call() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let removed = scene.change(&at.key, call(CHANGE, r#"{"n":1}"#), LONG);
    scene.order(Order::WithdrawChange(removed));
    let next = scene.change(&at.key, call(CHANGE, r#"{"n":2}"#), LONG);
    assert_eq!(
        scene.next(),
        Report::ChangeEnded(removed, ChangeEnd::DidNotRun(NotRun::NotDispatched))
    );
    let ran = ChangeEnd::Ran(Said::Body(br#"{"result":{}}"#.to_vec()));
    assert_eq!(scene.next(), Report::ChangeEnded(next, ran));
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), 1);
}

#[test]
fn withdrawing_a_change_waiting_for_its_service_ends_it_once_without_a_call() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    computer.offers(&[READ]);
    let key = scene.phone.pairs(&computer);
    let link = scene.connect(&key);
    scene.up(link);
    let change = scene.change_in(Sequence::Now, &key, call(CHANGE, "{}"), LONG);
    scene.nothing();
    // The change can go as soon as the task sees the offer. Withdrawal must not wait behind that task.
    computer.offers(&OFFERS);
    scene.order(Order::WithdrawChange(change));
    let withdrawn = Report::ChangeEnded(change, ChangeEnd::DidNotRun(NotRun::NotDispatched));
    let changed = Report::OperationsChanged(link);
    let reports = [scene.next(), scene.next()];
    assert!(reports.contains(&withdrawn) && reports.contains(&changed));
    scene.order(Order::WithdrawChange(change));
    scene.nothing();
    assert!(calls_in(&computer.log()).is_empty());
}

#[test]
fn withdrawing_a_queued_change_does_not_let_its_successor_jump_the_sequence() {
    use phone_net::fakes::Offer::Changes;
    const OTHER: Offer = Changes("prefrontal", "rooms.adjourn");
    let mut scene = Scene::still();
    let computer = scene.computer();
    computer.offers(&[READ, OTHER]);
    let key = scene.phone.pairs(&computer);
    let link = scene.connect(&key);
    scene.up(link);
    let first = scene.change(&key, call(CHANGE, r#"{"n":1}"#), LONG);
    let withdrawn = scene.change(&key, call(OTHER, r#"{"n":2}"#), LONG);
    let last = scene.change(&key, call(OTHER, r#"{"n":3}"#), LONG);
    scene.nothing();
    scene.order(Order::WithdrawChange(withdrawn));
    assert_eq!(
        scene.next(),
        Report::ChangeEnded(withdrawn, ChangeEnd::DidNotRun(NotRun::NotDispatched))
    );
    scene.nothing();
    assert!(calls_in(&computer.log()).is_empty());

    computer.offers(&[READ, OTHER, CHANGE]);
    assert_eq!(scene.next(), Report::OperationsChanged(link));
    let ran = ChangeEnd::Ran(Said::Body(br#"{"result":{}}"#.to_vec()));
    assert_eq!(scene.next(), Report::ChangeEnded(first, ran.clone()));
    assert_eq!(scene.next(), Report::ChangeEnded(last, ran));
    let log = computer.log();
    let sent: Vec<_> = log
        .iter()
        .filter_map(|line| match line {
            Seen::Call(asked) => Some(asked),
            _ => None,
        })
        .collect();
    assert_eq!(sent.len(), 2);
    assert!(String::from_utf8_lossy(&sent[0].body).contains(r#""n":1"#));
    assert!(String::from_utf8_lossy(&sent[1].body).contains(r#""n":3"#));
}

#[test]
fn withdrawing_after_wire_handover_keeps_the_normal_answer() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.answer", |_| Reply::Later);
    let change = scene.change(&at.key, call(CHANGE, "{}"), LONG);
    scene.asked(&at.computer, 1);
    scene.order(Order::WithdrawChange(change));
    scene.nothing();
    at.computer.reply(0, body("done"));
    assert_eq!(
        scene.next(),
        Report::ChangeEnded(change, ChangeEnd::Ran(Said::Body(b"done".to_vec())))
    );
    scene.nothing();
}

/// The connection is gone for two seconds, and the computer works on all the time. Nobody has to hear of a doubt then: the change ends
/// with its answer, or when its own time is over. It never stays without an end.
#[test]
fn a_change_that_outlives_its_connection_ends_with_its_answer_or_with_its_time() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.answer", |_| Reply::Later);
    let answered = scene.change_in(Sequence::Now, &at.key, call(CHANGE, "{}"), 60_000);
    let never = scene.change_in(Sequence::Now, &at.key, call(CHANGE, "{}"), 60_000);
    scene.asked(&at.computer, 2);
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    scene.up(at.link);
    scene.pass(20 * SECOND);
    scene.nothing();
    at.computer.reply(0, body("done"));
    scene.pass(10 * SECOND);
    assert_eq!(scene.next(), Report::ChangeEnded(answered, done()));
    scene.nothing();
    scene.pass(30 * SECOND);
    let cause = UnknownCause::DeadlinePassed;
    let unknown = Report::ChangeEnded(never, ChangeEnd::Unknown(cause));
    assert_eq!(scene.next(), unknown);
    assert_eq!(calls_in(&at.computer.log()).len(), 2, "nothing went twice");
    scene.nothing();
}

/// The store keeps no word of what the voice of a call is told. The caller gets the answer all the same, also over a break, because the
/// library gives it out from memory. Only when the connection ends between the two is it gone. Then the change has run, the next
/// session begins like every other one, and the same question brings the answer once more.
#[test]
fn an_answer_that_is_never_kept_is_gone_only_when_the_connection_ends_in_that_moment() {
    const TOOL: Offer = Offer::Changes("colliculus", "realtime.tool_call");
    let asks = || call(TOOL, r#"{"tool_call_id":"q1"}"#);
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.offers(&[READ, TOOL]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    at.computer.answers("realtime.tool_call", |_| {
        Reply::DoneAndLost(b"done".to_vec())
    });
    let change = scene.change_in(Sequence::Now, &at.key, asks(), LONG);
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    let told = [scene.next(), scene.next()];
    assert!(
        told.contains(&Report::ChangeEnded(change, done())),
        "{told:?}"
    );

    at.computer.answers("realtime.tool_call", |_| Reply::Later);
    let change = scene.change_in(Sequence::Now, &at.key, asks(), LONG);
    scene.asked(&at.computer, 2);
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    // The computer has done it, and that got into the store. Nobody has heard of it.
    at.computer.reply(1, body("done"));
    let store = &scene.phone.store;
    let open = store
        .unsettled(&at.computer.key().fingerprint())
        .expect("the store is open");
    let [row] = &open[..] else {
        panic!("{open:?}");
    };
    let effect = EffectRef {
        incarnation: row.incarnation.clone(),
        seq: row.seq,
    };
    let settled = store.settle_recorded(&effect, CallFrameKind::Response, b"done", false);
    assert_eq!(
        settled.expect("the store is open"),
        SettlementTransition::Applied
    );
    scene.pass(2 * SECOND);
    let told = [scene.next(), scene.next()];
    let gone = ChangeEnd::Unknown(UnknownCause::AnswerLeftOut);
    assert!(
        told.contains(&Report::ChangeEnded(change, gone)),
        "{told:?}"
    );
    assert!(
        told.iter()
            .any(|its| matches!(its, Report::SessionUp(its, _) if *its == at.link)),
        "{told:?}"
    );
    at.computer.answers("realtime.tool_call", |_| body("done"));
    let again = scene.change_in(Sequence::Now, &at.key, asks(), LONG);
    assert_eq!(scene.next(), Report::ChangeEnded(again, done()));
    scene.nothing();
}
