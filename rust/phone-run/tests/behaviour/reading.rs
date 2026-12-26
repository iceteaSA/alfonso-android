//! When a run is read, and what is said when that goes wrong.

use std::sync::Arc;

use phone_run::{Event, Millis, Number, Order, Over, Refusal, Stands, State, WatchEnd};

use crate::support::*;

fn run(version: &str, state: &str) -> Value {
    graph(version, state, &[step("a", state, &[])])
}

fn ended(number: Number, end: WatchEnd) -> Event {
    Event::WatchEnded {
        number,
        end,
        code: None,
    }
}

fn refused(number: Number, why: Refusal, code: &str) -> Event {
    Event::Refused {
        number,
        why,
        code: code.into(),
    }
}

/// The next order, with the time after which it came. The clock stands at that moment then.
fn next_order(phone: &mut Phone, within: Millis) -> (Millis, Vec<Order>) {
    let from = phone.now;
    while let Some(at) = phone.run.wake_at().filter(|at| *at <= from + within) {
        phone.now = at;
        let orders = phone.does(Event::Tick);
        if !orders.is_empty() {
            return (at - from, orders);
        }
    }
    panic!("nothing within {within} ms");
}

#[test]
fn a_run_that_stands_still_costs_nothing() {
    let (mut phone, watch) = Phone::shows(&run("v1", "running"));
    assert_eq!(phone.run.wake_at(), None);
    assert_eq!(phone.waits(3_600 * SECOND), []);
    // Behind another page nothing is watched, and what was read is still there on the return.
    assert_eq!(phone.does(Event::InFront(false)), [Order::Close(watch)]);
    assert_eq!(phone.waits(3_600 * SECOND), []);
    assert_eq!(phone.shown().whole.state, State::Running);
    let next = crate::support::watch(&phone.does(Event::InFront(true)));
    assert!(next > watch);
    // A notice of the old watch is nobody's any more.
    phone.is_told(watch, &snapshot(&run("v0", "failed")));
    assert_eq!(phone.shown().whole.state, State::Running);
}

#[test]
fn an_answer_with_the_same_version_changes_nothing() {
    let (mut phone, watch) = Phone::shows(&run("v1", "running"));
    let before = phone.shown();
    phone.is_told(watch, &snapshot(&run("v1", "failed")));
    assert!(Arc::ptr_eq(&before, &phone.shown()));
    phone.is_told(watch, &snapshot(&run("v2", "failed")));
    assert_eq!(phone.shown().whole.state, State::Failed);
}

#[test]
fn a_large_run_is_read_at_once_and_then_with_a_pause_that_grows_with_it() {
    let (mut phone, watch) = Phone::opens();
    let answers = ["v1", "v2", "v3"].map(|version| large(version, 300_000));
    let call = ask(&phone.is_told(watch, &hint(&answers[0])));
    assert_eq!(phone.is_answered(call, &answers[0]), []);
    // The same digest again, also from a new watch.
    assert_eq!(phone.is_told(watch, &hint(&answers[0])), []);
    phone.does(Event::InFront(false));
    let watch = crate::support::watch(&phone.does(Event::InFront(true)));
    assert_eq!(phone.is_told(watch, &hint(&answers[0])), []);
    // Two changes, and one reading for both.
    phone.waits(4 * SECOND);
    assert_eq!(phone.is_told(watch, &hint(&answers[1])), []);
    phone.waits(3 * SECOND);
    assert_eq!(phone.is_told(watch, &hint(&answers[2])), []);
    let (after, orders) = next_order(&mut phone, 60 * SECOND);
    assert_eq!(after, 23 * SECOND);
    phone.is_answered(ask(&orders), &answers[2]);
    assert_eq!(phone.waits(600 * SECOND), []);
}

#[test]
fn an_answer_that_is_newer_than_its_hint_isnt_read_twice() {
    let (mut phone, watch) = Phone::opens();
    let [old, new] = ["v1", "v2"].map(|version| large(version, 200_000));
    let call = ask(&phone.is_told(watch, &hint(&old)));
    phone.is_answered(call, &new);
    phone.waits(3 * SECOND);
    assert_eq!(phone.is_told(watch, &hint(&new)), []);
    assert_eq!(phone.waits(600 * SECOND), []);
}

/// Without this the picture would say for ever what was true for a moment.
#[test]
fn a_run_that_has_gone_back_to_what_the_hint_has_named_is_read_once_more() {
    let (mut phone, watch) = Phone::opens();
    let [old, new] = ["v1", "v2"].map(|version| large(version, 200_000));
    let call = ask(&phone.is_told(watch, &hint(&old)));
    phone.is_answered(call, &new);
    let (after, orders) = next_order(&mut phone, 60 * SECOND);
    assert_eq!(after, 20 * SECOND);
    phone.is_answered(ask(&orders), &old);
    assert_eq!(phone.waits(600 * SECOND), []);
}

#[test]
fn a_computer_that_counts_other_bytes_isnt_asked_without_an_end() {
    let (mut phone, watch) = Phone::opens();
    let answer = large("v1", 200_000);
    let other = json!({"frame": "hint", "digest": "other bytes"});
    let call = ask(&phone.is_told(watch, &other));
    phone.is_answered(call, &answer);
    let (_, orders) = next_order(&mut phone, 60 * SECOND);
    phone.is_answered(ask(&orders), &answer);
    assert_eq!(phone.waits(600 * SECOND), []);
    assert_eq!(phone.is_told(watch, &other), []);
    assert_eq!(phone.waits(600 * SECOND), []);
}

#[test]
fn a_hint_during_a_reading_leads_to_another_one_unless_the_answer_is_what_it_names() {
    let [first, second] = ["v1", "v2"].map(|version| large(version, 200_000));
    for (answer, reads_again) in [(&first, true), (&second, false)] {
        let (mut phone, watch) = Phone::opens();
        let call = ask(&phone.is_told(watch, &hint(&first)));
        assert_eq!(phone.is_told(watch, &hint(&second)), []);
        phone.is_answered(call, answer);
        let orders = phone.waits(29 * SECOND);
        assert_eq!(orders.len(), usize::from(reads_again), "{orders:?}");
        if let Some((at, order)) = orders.into_iter().next() {
            assert_eq!(at, 21 * SECOND);
            ask(&[order]);
        }
    }
}

/// Going back and forth between two pages would load it each time otherwise.
#[test]
fn a_large_run_that_was_left_while_it_was_read_is_paid_for_too() {
    let (mut phone, watch) = Phone::opens();
    let [first, second] = ["v1", "v2"].map(|version| large(version, 200_000));
    let call = ask(&phone.is_told(watch, &hint(&first)));
    phone.is_answered(call, &first);
    phone.is_told(watch, &hint(&second));
    let (_, orders) = next_order(&mut phone, 60 * SECOND);
    let call = ask(&orders);
    let orders = phone.does(Event::InFront(false));
    assert_eq!(orders, [Order::Close(watch), Order::Forget(call)]);
    let watch = crate::support::watch(&phone.does(Event::InFront(true)));
    assert_eq!(phone.is_told(watch, &hint(&second)), []);
    assert_eq!(next_order(&mut phone, 60 * SECOND).0, 20 * SECOND);
}

/// The app for the iPhone has the same test, `aLateReplyToAnOlderReadIsDropped`.
#[test]
fn a_snapshot_makes_an_older_question_useless() {
    let (mut phone, watch) = Phone::opens();
    let call = ask(&phone.is_told(watch, &hint(&large("v1", 200_000))));
    let orders = phone.is_told(watch, &snapshot(&run("v2", "done")));
    assert_eq!(orders, [Order::Forget(call)]);
    phone.is_answered(call, &run("v1", "running"));
    phone.does(Event::Failed(call));
    assert_eq!(
        (phone.shown().whole.state, phone.stands()),
        (State::Done, Stands::Good)
    );
}

#[test]
fn an_unreadable_notice_during_a_reading_requires_another_read() {
    let (mut phone, watch) = Phone::shows(&run("v1", "running"));
    let odd = json!({"frame": "future"});
    let call = ask(&phone.is_told(watch, &odd));
    assert_eq!(phone.is_told(watch, &odd), []);
    phone.is_answered(call, &run("v2", "running"));
    let orders = phone.waits(3 * SECOND);
    assert_eq!(
        orders.len(),
        1,
        "The run can stay out of date after the second notice"
    );
    let (_, order) = orders.into_iter().next().unwrap();
    phone.is_answered(ask(&[order]), &run("v3", "done"));
    assert_eq!(phone.shown().whole.state, State::Done);
}

#[test]
fn a_notice_that_cant_be_read_says_that_something_has_changed() {
    for odd in [
        json!("hello"),
        json!({"frame": "future"}),
        json!({"frame": "snapshot", "digest": "d", "body": {"id": "ct_1"}}),
        json!({"frame": "snapshot", "body": run("v2", "done")}),
    ] {
        let (mut phone, watch) = Phone::shows(&run("v1", "running"));
        let call = ask(&phone.is_told(watch, &odd));
        phone.is_answered(call, &run("v2", "done"));
        assert_eq!(
            (phone.shown().whole.state, phone.stands()),
            (State::Done, Stands::Good),
            "{odd}"
        );
    }
}

/// The app for the iPhone has the same test, `theLoopPollsEveryThreeSecondsUntilTheRunEnds`.
#[test]
fn without_a_watch_a_run_is_read_every_three_seconds_until_it_is_over() {
    let (mut phone, mut call) = Phone::without_a_watch();
    for (version, state) in [
        ("v1", "running"),
        ("v2", "pending"),
        ("v3", "delivered"),
        ("v4", "paused"),
        ("v5", "thinking"),
    ] {
        assert_eq!(phone.is_answered(call, &run(version, state)), []);
        let (after, orders) = next_order(&mut phone, 3 * SECOND);
        assert_eq!(after, 3 * SECOND, "{state}");
        call = ask(&orders);
    }
    for state in ["done", "failed", "cancelled", "skipped"] {
        let (mut phone, call) = Phone::without_a_watch();
        phone.is_answered(call, &run("v6", state));
        assert_eq!(phone.waits(600 * SECOND), [], "{state}");
    }
}

#[test]
fn without_a_watch_a_large_run_is_read_less_often_also_when_it_stands_still() {
    let (mut phone, mut call) = Phone::without_a_watch();
    for _ in 0..3 {
        phone.is_answered(call, &large("v1", 100_000));
        let (after, orders) = next_order(&mut phone, 10 * SECOND);
        assert_eq!(after, 10 * SECOND);
        call = ask(&orders);
    }
    // Going away and coming back doesn't make it cheaper.
    phone.is_answered(call, &large("v1", 100_000));
    phone.does(Event::InFront(false));
    assert_eq!(phone.does(Event::InFront(true)), []);
    assert_eq!(next_order(&mut phone, 10 * SECOND).0, 10 * SECOND);
}

#[test]
fn what_the_service_refuses_for_good_ends_the_reading() {
    let refusals = [
        ("work_not_found", Over::NoRecord),
        ("operator_carrier_required", Over::NotThisPhone),
        ("invalid_request", Over::NotUnderstood),
    ];
    for (code, over) in refusals {
        let (mut phone, watch) = Phone::shows(&run("v1", "running"));
        let end = Event::WatchEnded {
            number: watch,
            end: WatchEnd::NotNow,
            code: Some(code.into()),
        };
        assert_eq!(phone.does(end), []);
        assert_eq!(phone.waits(600 * SECOND), []);
        assert_eq!(phone.stands(), Stands::Over(over));
        assert!(phone.page().shown.is_some(), "what was read stays");

        let (mut phone, call) = Phone::without_a_watch();
        assert_eq!(phone.does(refused(call, Refusal::NotNow, code)), []);
        assert_eq!(phone.waits(600 * SECOND), []);
        assert_eq!(phone.stands(), Stands::Over(over));

        // A run that is gone stays gone. The rest can be different in a new session.
        phone.does(Event::SessionDown);
        let orders = phone.does(Event::SessionUp);
        assert_eq!(orders.is_empty(), over == Over::NoRecord, "{code}");
    }
}

#[test]
fn an_older_computer_is_asked_once_and_again_when_it_offers_something_else() {
    let (mut phone, call) = Phone::without_a_watch();
    assert_eq!(
        phone.does(refused(call, Refusal::NotAllowed, "fed_not_exposed")),
        []
    );
    assert_eq!(phone.stands(), Stands::Over(Over::NotOffered));
    assert_eq!(phone.waits(600 * SECOND), []);
    watch(&phone.does(Event::OperationsChanged));
    assert_eq!(phone.stands(), Stands::Good);
}

#[test]
fn a_watch_that_ends_without_a_word_leaves_the_picture_and_is_opened_anew() {
    let (mut phone, mut number) = Phone::shows(&run("v1", "running"));
    phone.waits(100 * SECOND);
    let before = phone.shown();
    let mut waits = Vec::new();
    for _ in 0..7 {
        assert_eq!(phone.does(ended(number, WatchEnd::NotNow)), []);
        assert_eq!(phone.stands(), Stands::NotRefreshed);
        assert!(Arc::ptr_eq(&before, &phone.shown()));
        let (after, orders) = next_order(&mut phone, 60 * SECOND);
        number = watch(&orders);
        waits.push(after / SECOND);
    }
    assert_eq!(waits, [3, 6, 12, 24, 48, 60, 60]);
    phone.is_told(number, &snapshot(&run("v1", "running")));
    assert_eq!(phone.stands(), Stands::Good);
    // The return of the person ends any wait.
    phone.does(ended(number, WatchEnd::NotNow));
    phone.does(Event::InFront(false));
    watch(&phone.does(Event::InFront(true)));
}

#[test]
fn a_service_that_has_started_anew_is_watched_again_at_once_but_not_without_an_end() {
    let (mut phone, number) = Phone::shows(&run("v1", "running"));
    let number = watch(&phone.does(ended(number, WatchEnd::Restarted)));
    assert_eq!(phone.stands(), Stands::Good);
    assert_eq!(phone.does(ended(number, WatchEnd::Restarted)), []);
    assert_eq!(phone.stands(), Stands::NotRefreshed);
    let number = watch(&next_order(&mut phone, 6 * SECOND).1);
    phone.is_told(number, &snapshot(&run("v1", "running")));
    // One that has lasted has made it good.
    phone.waits(60 * SECOND);
    watch(&phone.does(ended(number, WatchEnd::Moved)));
}

#[test]
fn a_watch_that_says_nothing_at_first_is_given_up() {
    let (mut phone, number) = Phone::opens();
    assert_eq!(phone.stands(), Stands::Good);
    let from = phone.now;
    let orders = phone.waits(20 * SECOND);
    let expected = [
        (from + 10 * SECOND, Order::CheckLink),
        (from + 20 * SECOND, Order::Close(number)),
    ];
    assert_eq!(orders, expected);
    assert_eq!(
        (phone.stands(), phone.page().shown),
        (Stands::NotRefreshed, None)
    );
    watch(&next_order(&mut phone, 3 * SECOND).1);
}

#[test]
fn a_session_that_is_gone_for_a_moment_doesnt_show() {
    let (mut phone, _) = Phone::shows(&run("v1", "running"));
    assert_eq!(phone.does(Event::SessionDown), []);
    phone.waits(9 * SECOND);
    assert_eq!(phone.stands(), Stands::Good);
    phone.waits(SECOND);
    assert_eq!(phone.stands(), Stands::NotRefreshed);
    let number = watch(&phone.does(Event::SessionUp));
    assert_eq!(
        phone.stands(),
        Stands::NotRefreshed,
        "nothing has been said yet"
    );
    phone.is_told(number, &snapshot(&run("v1", "running")));
    assert_eq!(phone.stands(), Stands::Good);
    // A page that is opened without a session says so after the same time.
    let mut phone = Phone {
        run: phone_run::Run::new("ct_1"),
        now: 0,
    };
    assert_eq!(phone.does(Event::InFront(true)), []);
    phone.waits(10 * SECOND);
    assert_eq!(
        (phone.stands(), phone.page().shown),
        (Stands::NotRefreshed, None)
    );
}

/// The app for the iPhone has the same test, `aFailedPollKeepsTheLastGraphAndSaysSo`.
#[test]
fn a_reading_that_fails_leaves_the_picture_and_is_tried_again() {
    let (mut phone, call) = Phone::without_a_watch();
    phone.is_answered(call, &run("v1", "running"));
    let before = phone.shown();
    let mut call = ask(&next_order(&mut phone, 3 * SECOND).1);
    type Ends = fn(Number) -> Event;
    let ends: [Ends; 4] = [
        Event::Failed,
        |number| refused(number, Refusal::Updating, "fed_target_unavailable"),
        |number| Event::Answered {
            number,
            body: b"{".to_vec(),
        },
        |number| refused(number, Refusal::TooLarge, "fed_body_too_large"),
    ];
    for (end, wait) in ends.into_iter().zip([3, 6, 12, 24]) {
        assert_eq!(phone.does(end(call)), []);
        assert_eq!(phone.stands(), Stands::NotRefreshed);
        assert!(Arc::ptr_eq(&before, &phone.shown()));
        let (after, orders) = next_order(&mut phone, wait * SECOND);
        assert_eq!(after, wait * SECOND);
        call = ask(&orders);
    }
    // An answer without anything new still shows that it can be read.
    phone.is_answered(call, &run("v1", "running"));
    assert_eq!(phone.stands(), Stands::Good);
}

#[test]
fn a_computer_that_needs_longer_gets_more_time() {
    let (mut phone, call) = Phone::without_a_watch();
    let from = phone.now;
    let looks = phone.waits(20 * SECOND);
    let expected = [10, 20].map(|after| (from + after * SECOND, Order::CheckLink));
    assert_eq!(looks, expected);
    phone.does(Event::TooSlow(call));
    let orders = phone.waits(3 * SECOND);
    let [
        (
            _,
            Order::Ask {
                patience: 40_000, ..
            },
        ),
    ] = orders[..]
    else {
        panic!("{orders:?}");
    };
}

#[test]
fn a_new_picture_waits_for_the_finger_but_not_for_long() {
    let (mut phone, watch) = Phone::shows(&run("v1", "running"));
    let version = |phone: &Phone| phone.shown().whole.state;
    phone.does(Event::Finger(true));
    phone.is_told(watch, &snapshot(&run("v2", "paused")));
    phone.waits(1_500);
    assert_eq!(version(&phone), State::Running);
    // A newer one takes the place of the one that waits, and waits no longer than that would have.
    phone.is_told(watch, &snapshot(&run("v3", "failed")));
    phone.waits(499);
    assert_eq!(version(&phone), State::Running);
    phone.waits(1);
    assert_eq!(version(&phone), State::Failed);
    phone.is_told(watch, &snapshot(&run("v4", "done")));
    phone.does(Event::Finger(false));
    assert_eq!(version(&phone), State::Done);
    // The first picture of all has nothing to disturb.
    let (mut phone, watch) = Phone::opens();
    phone.does(Event::Finger(true));
    phone.is_told(watch, &snapshot(&run("v1", "running")));
    assert_eq!(version(&phone), State::Running);
}
