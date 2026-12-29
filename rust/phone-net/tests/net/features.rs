//! What pages do that the work loop doesn't know: their calls, their watches, and what a computer offers them.

use std::time::Duration;

use phone_core::phone_chat::Number;
use phone_core::phone_feature::{Failure, Offer as Has, Offers};
use phone_core::{Call, ChatOrder, ChatReport, Order, Report, SessionId, WebNumber};
use phone_net::fakes::{Offer, READABLE, Reply};

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

const LIST: (&str, &str) = ("prefrontal", "rooms.list_for_user");
const WATCH: (&str, &str) = ("prefrontal", "rooms.watch_for_user");

#[test]
#[cfg(feature = "traffic")]
fn traffic_counts_a_question_and_a_standing_watch_once_in_each_connection() {
    use phone_net::{TrafficEnd, TrafficTicket};
    use std::sync::{Arc, mpsc};

    let (seen, traffic) = mpsc::channel();
    let mut scene = Scene::with_traffic(Arc::new(move |sample| {
        let _ = seen.send(sample);
    }));
    let mut at = scene.connected();
    at.computer.offers(&[
        Offer::Reads(LIST.0, LIST.1),
        Offer::Watches(WATCH.0, WATCH.1),
    ]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    let body = b" {\n \"count\": 7\n} ";
    at.computer
        .answers(LIST.1, move |_| Reply::Body(body.to_vec()));
    for pass in 0..2 {
        let question = 2 * pass + 1;
        let watch = question + 1;
        scene.order(Order::Feature(asks(&at, question, LIST)));
        assert_eq!(
            scene.next(),
            Report::Feature(ChatReport::Answered(Number(question), Ok(body.to_vec())))
        );
        let said = traffic
            .try_recv()
            .expect("the answer has crossed the driver");
        assert_eq!(said.ticket, TrafficTicket::Feature(question));
        assert_eq!(
            (said.service, said.operation, said.is_watch),
            (LIST.0, LIST.1, false)
        );
        assert_eq!(said.bytes_back, body.len());
        assert!(said.bytes_out > 2);
        assert_eq!(said.end, TrafficEnd::Answer);

        scene.order(Order::Feature(ChatOrder::Watch {
            number: Number(watch),
            computer: at.key.clone(),
            session: at.session,
            call: call(WATCH),
        }));
        assert_eq!(
            scene.next(),
            Report::Feature(ChatReport::WatchStands(Number(watch)))
        );
        let stood = traffic
            .try_recv()
            .expect("the watch has crossed the driver");
        assert_eq!(stood.ticket, TrafficTicket::FeatureWatch(watch));
        assert_eq!(
            (stood.service, stood.operation, stood.is_watch),
            (WATCH.0, WATCH.1, true)
        );
        assert_eq!(
            (stood.bytes_back, stood.bytes_out, stood.computer),
            (0, 2, said.computer)
        );
        at.computer.notify(WATCH.1, b"a notice");
        assert_eq!(
            scene.next(),
            Report::Feature(ChatReport::Notice(Number(watch), b"a notice".to_vec()))
        );
        assert!(
            traffic.try_recv().is_err(),
            "a notice is not another watch or question"
        );
        if pass == 0 {
            at.computer.breaks();
            assert_eq!(scene.next(), Report::SessionDown(at.link));
            scene.pass(2 * SECOND);
            at.session = scene.up(at.link);
        }
    }
}

fn call((service, operation): (&'static str, &'static str)) -> Call {
    Call {
        service,
        operation,
        params: "{}".into(),
    }
}

fn asks(at: &At, number: u64, what: (&'static str, &'static str)) -> ChatOrder {
    ChatOrder::Call {
        number: Number(number),
        computer: at.key.clone(),
        session: at.session,
        call: call(what),
        patience: 20_000,
    }
}

/// The numbers of a feature and those of the chat are the same, and nobody mixes them up.
#[test]
fn a_feature_and_the_chat_have_their_own_numbers() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let offers = [
        READABLE[0],
        Offer::Reads(LIST.0, LIST.1),
        Offer::Watches(WATCH.0, WATCH.1),
    ];
    at.computer.offers(&offers);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    at.computer.answers(LIST.1, |_| Reply::Later);
    at.computer.answers("session.chat_read", |_| Reply::Later);
    scene.order(Order::Feature(asks(&at, 1, LIST)));
    let of_the_chat = asks(&at, 1, ("occipital", "session.chat_read"));
    scene.order(Order::Chat(of_the_chat));
    scene.asked(&at.computer, 2);
    // Only the one of the feature is given up.
    scene.order(Order::Feature(ChatOrder::Forget(Number(1))));
    scene.pass(21 * SECOND);
    let too_slow = ChatReport::TooSlow(Number(1));
    assert_eq!(scene.next(), Report::Chat(too_slow.clone()));
    scene.order(Order::Feature(asks(&at, 2, LIST)));
    scene.pass(21 * SECOND);
    let too_slow = ChatReport::TooSlow(Number(2));
    assert_eq!(scene.next(), Report::Feature(too_slow));

    scene.order(Order::Feature(ChatOrder::Watch {
        number: Number(3),
        computer: at.key.clone(),
        session: at.session,
        call: call(WATCH),
    }));
    let stands = ChatReport::WatchStands(Number(3));
    assert_eq!(scene.next(), Report::Feature(stands));
    at.computer.notify(WATCH.1, b"news");
    let notice = ChatReport::Notice(Number(3), b"news".to_vec());
    assert_eq!(scene.next(), Report::Feature(notice));
    at.computer.ends_watches(WATCH.1, "completed", &[]);
    let ended = ChatReport::WatchEnded(Number(3), Ok(()));
    assert_eq!(scene.next(), Report::Feature(ended));
}

fn offers(scene: &Scene) -> (SessionId, Offers) {
    match scene.next() {
        Report::Offers(session, announced) => (session, announced.offers),
        other => panic!("not what a computer offers: {other:?}"),
    }
}

/// The services of a computer start one after the other. So at first nobody can say that something is missing.
#[test]
fn what_a_computer_offers_is_told_at_once_and_settles_later() {
    let mut scene = Scene::still();
    scene.hears_offers = true;
    let at = scene.connected();
    let has = |its: &Offers, (service, operation): (&str, &str)| its.of(service, operation);
    let (session, first) = offers(&scene);
    assert_eq!(session, at.session);
    assert_eq!(has(&first, LIST), Has::NotKnownYet);
    at.computer.offers(&[Offer::Reads(LIST.0, LIST.1)]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    let (_, second) = offers(&scene);
    assert_eq!(has(&second, LIST), Has::Yes);
    assert_eq!(has(&second, WATCH), Has::NotKnownYet);
    // The same once more is no news.
    at.computer.offers_the_same_again();
    scene.pass(4 * SECOND);
    scene.nothing();
    scene.pass(2 * SECOND);
    let (_, settled) = offers(&scene);
    assert_eq!(has(&settled, LIST), Has::Yes);
    assert_eq!(has(&settled, WATCH), Has::No);
    scene.pass(60 * SECOND);
    scene.nothing();
}

/// A yes of the person that doesn't count any more must not leave. The computer has room for four calls at the same time, and what
/// waits for its turn can still be stopped.
#[test]
fn a_call_that_waits_for_its_turn_can_be_taken_back() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer
        .offers(&[READABLE[0], Offer::Reads(LIST.0, LIST.1)]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    at.computer.answers(LIST.1, |_| Reply::Later);
    at.computer.answers("session.chat_read", |_| Reply::Later);
    scene.order(Order::Feature(asks(&at, 1, LIST)));
    scene.asked(&at.computer, 1);
    for number in 1..=8 {
        let chat = asks(&at, number, ("occipital", "session.chat_read"));
        scene.order(Order::Chat(chat));
    }
    scene.order(Order::Feature(asks(&at, 2, LIST)));
    // The first one has left, so only its patience ends it.
    scene.order(Order::Feature(ChatOrder::TakeBack(Number(1))));
    scene.order(Order::Feature(ChatOrder::TakeBack(Number(2))));
    let did_not_run = ChatReport::DidNotRun(Number(2));
    assert_eq!(scene.next(), Report::Feature(did_not_run));
    let of_the_feature = |report: &Report| matches!(report, Report::Feature(_));
    scene.pass(21 * SECOND);
    let mut told = scene.all();
    told.retain(of_the_feature);
    let too_slow = ChatReport::TooSlow(Number(1));
    assert_eq!(told, [Report::Feature(too_slow)]);
}

/// Whoever writes the path can't reach another host with it. Nothing goes out, and there's an end all the same.
#[test]
fn a_question_to_the_web_has_one_end() {
    let mut scene = Scene::still();
    let asks = |number, path: &str| Order::Web {
        number: WebNumber(number),
        path: path.into(),
        patience: 20_000,
    };
    scene.order(asks(1, "//example.com/"));
    assert_eq!(scene.next(), Report::Web(WebNumber(1), Err(Failure::Lost)));
    scene.order(asks(2, "//example.com/"));
    scene.order(Order::ForgetWeb(WebNumber(2)));
    scene.nothing();
}

#[test]
fn a_session_says_whether_the_computer_lets_a_phone_review() {
    let mut scene = Scene::still();
    scene.hears_offers = true;
    let reviews = |scene: &Scene| match scene.next() {
        Report::Offers(_, announced) => announced.reviews_presence,
        other => panic!("not what a computer offers: {other:?}"),
    };
    let at = scene.connected();
    assert!(!reviews(&scene));
    at.computer.reviews_presence();
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    scene.up(at.link);
    assert!(reviews(&scene));
}

/// Asked of each session anew, because an older version of the computer takes the word for a mistake.
#[test]
fn a_session_says_whether_the_computer_knows_marks_and_words() {
    let mut scene = Scene::still();
    scene.hears_offers = true;
    let announces = |scene: &Scene| match scene.next() {
        Report::Offers(_, its) => (its.reviews_presence, its.marks_presence, its.words_presence),
        other => panic!("not what a computer offers: {other:?}"),
    };
    let at = scene.connected();
    assert_eq!(announces(&scene), (false, false, false));
    for (marks, words) in [(true, false), (false, true), (true, true), (false, false)] {
        at.computer.marks_presence(marks);
        at.computer.words_presence(words);
        at.computer.breaks();
        assert_eq!(scene.next(), Report::SessionDown(at.link));
        scene.pass(2 * SECOND);
        scene.up(at.link);
        assert_eq!(announces(&scene), (false, marks, words));
    }
}
