//! The calls and watches of an open chat.

use std::time::Duration;

use phone_core::phone_chat::Number;
use phone_core::{Call, ChatOrder, ChatRefusal, ChatReport, Order, Report};
use phone_net::fakes::{Offer, READABLE, Reply, Seen};
use serde_json::{Value, json};

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

fn page() -> Call {
    Call {
        service: "occipital",
        operation: "session.chat_read",
        params: r#"{"harness":"pi","session":"s1"}"#.into(),
    }
}

fn reads_the_page(scene: &mut Scene, at: &At, number: u64, patience: i64) {
    scene.order(Order::Chat(ChatOrder::Call {
        number: Number(number),
        computer: at.key.clone(),
        session: at.session,
        call: page(),
        patience,
    }));
}

fn watches(scene: &mut Scene, at: &At, number: u64) {
    scene.order(Order::Chat(ChatOrder::Watch {
        number: Number(number),
        computer: at.key.clone(),
        session: at.session,
        call: Call {
            operation: "session.chat_watch",
            ..page()
        },
    }));
}

fn with_chats() -> (Scene, At) {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.offers(&READABLE);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    (scene, at)
}

fn hears(scene: &Scene) -> ChatReport {
    match scene.next() {
        Report::Chat(report) => report,
        other => panic!("not about a chat: {other:?}"),
    }
}

fn service(code: &str, detail: Option<Value>) -> ChatRefusal {
    ChatRefusal::Service {
        code: code.into(),
        message: "no".into(),
        detail,
    }
}

#[test]
fn a_call_brings_the_words_of_the_service_as_they_are() {
    let (mut scene, at) = with_chats();
    let answers = [
        Reply::Body(b"{\"result\": 7}".to_vec()),
        Reply::Refused("session_unknown", json!({"on": "studio"})),
        Reply::Refused("fed_deadline", Value::Null),
    ];
    let mut answers = answers.into_iter();
    at.computer
        .answers("session.chat_read", move |_| answers.next().unwrap());
    let refusals = [
        Ok(b"{\"result\": 7}".to_vec()),
        Err(service("session_unknown", Some(json!({"on": "studio"})))),
    ];
    for (number, expected) in (1..).zip(refusals) {
        reads_the_page(&mut scene, &at, number, 20_000);
        assert_eq!(
            hears(&scene),
            ChatReport::Answered(Number(number), expected)
        );
    }
    reads_the_page(&mut scene, &at, 9, 20_000);
    assert_eq!(hears(&scene), ChatReport::TooSlow(Number(9)));
    scene.nothing();
}

/// The computer says itself that the service isn't there. That's nothing that the service has said, and the library knows why.
#[test]
fn a_service_that_isnt_there_comes_with_the_reasons_of_the_library() {
    let (mut scene, at) = with_chats();
    let own = json!({"causes": [{"code": "vault_locked", "group": "locked"}]});
    let details = [
        (Value::Null, "part_not_answering"),
        (json!({"host_refusal": "module_warming"}), "part_starting"),
        (json!({"host_reason": "restoring"}), "part_restoring"),
        // What the computer has sent itself counts more than what the library makes of the code.
        (own, "vault_locked"),
    ];
    let mut answers = details.clone().into_iter();
    at.computer.answers("session.chat_read", move |_| {
        Reply::Refused("fed_target_unavailable", answers.next().unwrap().0)
    });
    for (number, (sent, expected)) in (1..).zip(details) {
        reads_the_page(&mut scene, &at, number, 20_000);
        let refusal = hears(&scene);
        let ChatReport::Answered(
            _,
            Err(ChatRefusal::NotThere {
                code,
                detail,
                reasons,
            }),
        ) = refusal
        else {
            panic!("the reasons are missing: {expected}");
        };
        assert_eq!(code, "fed_target_unavailable");
        assert_eq!(
            detail.as_deref(),
            Some(&sent).filter(|sent| !sent.is_null())
        );
        let cause = &reasons.add_to(None)["causes"][0];
        assert_eq!(cause["code"], expected);
        if expected != "vault_locked" {
            assert_eq!(cause["module"], "callosum");
            assert_eq!(cause["values"]["target"]["id"], at.key.as_str());
        }
    }
    scene.nothing();
}

/// A refusal of the computer itself that isn't about a service keeps its code, and gets the reason beside it.
#[test]
fn a_refusal_of_the_computer_gets_the_reasons_of_the_library_into_its_detail() {
    let (mut scene, at) = with_chats();
    let sent = json!({"limit": 3});
    let answer = sent.clone();
    at.computer.answers("session.chat_read", move |_| {
        Reply::Refused("fed_not_exposed", answer.clone())
    });
    reads_the_page(&mut scene, &at, 1, 20_000);
    let ChatReport::Answered(_, Err(ChatRefusal::Service { code, detail, .. })) = hears(&scene)
    else {
        panic!("it was refused");
    };
    let detail = detail.expect("a detail");
    assert_eq!(
        (&*code, &detail["limit"]),
        ("fed_not_exposed", &sent["limit"])
    );
    assert_eq!(detail["causes"][0]["code"], "not_allowed_there");
}

#[test]
fn a_call_is_too_slow_after_its_patience_and_one_that_was_given_up_says_nothing() {
    let (mut scene, at) = with_chats();
    at.computer.answers("session.chat_read", |_| Reply::Later);
    reads_the_page(&mut scene, &at, 1, 20_000);
    reads_the_page(&mut scene, &at, 2, 20_000);
    scene.asked(&at.computer, 2);
    scene.order(Order::Chat(ChatOrder::Forget(Number(2))));
    scene.sees(&at.computer, |log| {
        log.iter().any(|line| matches!(line, Seen::CallGivenUp(_)))
    });
    scene.pass(19 * SECOND);
    scene.nothing();
    scene.pass(2 * SECOND);
    assert_eq!(hears(&scene), ChatReport::TooSlow(Number(1)));
    scene.nothing();
}

#[test]
fn a_chat_doesnt_wait_behind_the_lists() {
    let (mut scene, at) = with_chats();
    at.computer.offers(&[READABLE[0], READ]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    let Offer::Reads(_, lists) = READ else {
        panic!("the lists are read");
    };
    at.computer.answers(lists, |_| Reply::Later);
    let calls = vec![call(READ, "{}"); 8];
    scene.read(at.session, &calls, 60_000);
    scene.asked(&at.computer, 4);
    reads_the_page(&mut scene, &at, 1, 20_000);
    let answered = ChatReport::Answered(Number(1), Ok(b"{\"result\":{}}".to_vec()));
    assert_eq!(hears(&scene), answered);
}

#[test]
fn a_watch_stands_and_brings_notices_and_says_how_it_ended() {
    let (mut scene, at) = with_chats();
    let operation = "session.chat_watch";
    let ends = [
        ("completed", Vec::new(), Ok(())),
        (
            "module_restarted",
            Vec::new(),
            Err(ChatRefusal::WayLost("module_restarted".into())),
        ),
        (
            "module_error",
            json!({"code": "claim_expired", "message": "no"})
                .to_string()
                .into_bytes(),
            Err(service("claim_expired", None)),
        ),
        // The word of a computer that is being brought back from a backup comes along, however the watch ends with it.
        (
            "module_error",
            json!({"code": "target_unavailable", "message": "no", "detail": {"reason": "restoring"}})
                .to_string()
                .into_bytes(),
            Err(service(
                "target_unavailable",
                Some(json!({"reason": "restoring"})),
            )),
        ),
        (
            "module_error",
            json!({"code": "fed_target_unavailable", "message": "no", "detail": {"host_reason": "restoring"}})
                .to_string()
                .into_bytes(),
            Err(service(
                "fed_target_unavailable",
                Some(json!({"host_reason": "restoring"})),
            )),
        ),
    ];
    for (number, (reason, body, expected)) in (1..).zip(ends) {
        watches(&mut scene, &at, number);
        assert_eq!(hears(&scene), ChatReport::WatchStands(Number(number)));
        at.computer.notify(operation, b"news");
        let notice = ChatReport::Notice(Number(number), b"news".to_vec());
        assert_eq!(hears(&scene), notice);
        at.computer.ends_watches(operation, reason, &body);
        let end = ChatReport::WatchEnded(Number(number), expected);
        assert_eq!(hears(&scene), end);
    }
    // A watch that is refused before it's open comes with a bare code, so nothing is known of a backup then.
    for (number, code) in [(6, "fed_subscription_limit"), (7, "fed_target_unavailable")] {
        at.computer.refuses_watches(operation, code);
        watches(&mut scene, &at, number);
        let lost = ChatRefusal::WayLost(code.into());
        let end = ChatReport::WatchEnded(Number(number), Err(lost));
        assert_eq!(hears(&scene), end);
    }
    at.computer.serves_watches(operation);
    watches(&mut scene, &at, 8);
    assert_eq!(hears(&scene), ChatReport::WatchStands(Number(8)));
    scene.order(Order::Chat(ChatOrder::Close(Number(8))));
    scene.sees(&at.computer, |log| {
        log.iter()
            .any(|line| matches!(line, Seen::WatchGoodbye(..)))
    });
    scene.nothing();
}

#[test]
fn everything_of_a_chat_ends_with_its_session_without_a_word() {
    let (mut scene, at) = with_chats();
    at.computer.answers("session.chat_read", |_| Reply::Later);
    reads_the_page(&mut scene, &at, 1, 60_000);
    watches(&mut scene, &at, 2);
    assert_eq!(hears(&scene), ChatReport::WatchStands(Number(2)));
    scene.asked(&at.computer, 1);
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    scene.up(at.link);
    // An order for the session that is over does nothing in the next one.
    reads_the_page(&mut scene, &at, 3, 60_000);
    watches(&mut scene, &at, 4);
    scene.nothing();
}
