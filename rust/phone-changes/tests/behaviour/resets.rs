//! Using saved resets: one hold uses at most one, whatever becomes of the answer.

use phone_changes::{
    Action, Answer, Call, ChangeId, Command, CommandId, ComputerId, End, Event, Found, Given, Gone,
    MayUse, Millis, Order, Outcome, OwedLine, Refused, ResetState, SavedReset, StorageTrouble, Tap,
    UseSavedReset, Why,
};
use serde_json::{Value, json};

use crate::support::{
    DAY, DID_NOT_RUN, HOUR, LOST, MAC, MAYBE, MINUTE, Phone, REAL, SECOND, orders, ran, refused,
    sends,
};

const PC: ComputerId = ComputerId(2);
const THIRD: ComputerId = ComputerId(3);

fn reset(person: Option<&str>, kind: Option<&str>) -> SavedReset {
    SavedReset {
        provider: "claude".into(),
        account: "an account".into(),
        person: person.map(Into::into),
        kind: kind.map(Into::into),
    }
}

fn weekly() -> SavedReset {
    reset(None, Some("weekly"))
}

/// The person holds the button. The numbers beside it are from this moment.
fn hold(phone: &mut Phone, id: u64, computer: ComputerId, reset: SavedReset, read_at: Millis) {
    phone.event(Event::Tap(Command {
        id: CommandId(id),
        computer,
        given: Given::First,
        tap: Tap::UseSavedReset(UseSavedReset::new(reset, Some(read_at))),
        until: None,
    }));
}

/// The same with the button that asks about an open one.
fn hold_again(phone: &mut Phone, id: u64, computer: ComputerId, read_at: Millis) {
    phone.event(Event::Tap(Command {
        id: CommandId(id),
        computer,
        given: Given::First,
        tap: Tap::UseSavedReset(UseSavedReset::again(weekly(), Some(read_at))),
        until: None,
    }));
}

const IN_DOUBT: ResetState = ResetState::InDoubt {
    repeat_until: REAL + DAY,
};

fn guarded(last_sent_at: Millis, is_untold: bool) -> ResetState {
    ResetState::Guarded {
        last_sent_at,
        last_sent_lasting: last_sent_at,
        is_untold,
    }
}

fn state(phone: &Phone) -> ResetState {
    let open = phone.changes.resets();
    assert_eq!(open.0.len(), 1, "{open:?}");
    open.0[0].state
}

/// What a new core finds.
fn only(owed: Vec<(ComputerId, OwedLine)>) -> Found {
    Found {
        lines: Vec::new(),
        owed,
    }
}

fn connected() -> Phone {
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(PC));
    phone
}

fn request(call: &Call) -> String {
    let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    params["request_id"].as_str().expect("an id").to_owned()
}

/// What is written and deleted of the lines of resets, as the store does it.
fn stored(said: &[Action]) -> Vec<(ComputerId, OwedLine)> {
    let mut lines: Vec<(ComputerId, OwedLine)> = Vec::new();
    for action in said {
        match action {
            Action::StoreOwed(computer, line) => {
                lines.retain(|(its, old)| (its, &old.key) != (computer, &line.key));
                lines.push((*computer, line.clone()));
            }
            Action::DeleteOwed { computer, key, .. } => {
                lines.retain(|(its, old)| (its, &old.key) != (computer, key));
            }
            _ => {}
        }
    }
    lines
}

fn is_nothing_sent(phone: &Phone) -> bool {
    sends(&phone.said).is_empty() && phone.reply() == Some(End::NotSent)
}

/// One that got lost at the first computer.
fn lost(phone: &mut Phone) -> (Call, Vec<(ComputerId, OwedLine)>) {
    hold(phone, 1, MAC, weekly(), REAL);
    let lines = stored(&phone.said);
    let (change, call, time) = phone.sent();
    assert_eq!(time, 30 * SECOND);
    phone.ends(change, LOST);
    assert_eq!(phone.replied(), MAYBE);
    assert_eq!(phone.wait(5 * MINUTE), [], "never again by itself");
    (call, lines)
}

#[test]
fn the_request_is_on_the_storage_with_its_computer_before_anything_leaves() {
    let mut phone = connected();
    phone.stores = false;
    hold(&mut phone, 7, MAC, weekly(), REAL);
    let [Action::StoreOwed(MAC, line), Action::StoreLine { id, .. }] = &phone.said[..] else {
        panic!("{:?}", phone.said);
    };
    assert_eq!((id.0, line.since), (7, REAL));
    let line = line.clone();
    phone.event(Event::LineStored(CommandId(7)));
    let (_, call, _) = phone.sent();
    assert!(line.content.contains(&request(&call)));
    let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    assert_eq!(
        params,
        json!({"provider": "claude", "account": "an account", "kind": "weekly",
            "request_id": "0000000000000007"})
    );
    assert_eq!(
        (call.service, call.operation),
        ("insula", "usage.use_saved_reset")
    );
}

#[test]
fn a_repeat_has_the_same_bytes_and_goes_only_to_the_same_computer() {
    let mut phone = connected();
    let (first, _) = lost(&mut phone);
    assert_eq!(state(&phone), IN_DOUBT);
    // Neither another computer nor another kind.
    hold(&mut phone, 2, PC, weekly(), REAL + 6 * MINUTE);
    assert!(is_nothing_sent(&phone));
    hold(&mut phone, 3, MAC, reset(None, Some("session")), REAL);
    assert!(is_nothing_sent(&phone));
    hold(&mut phone, 4, MAC, weekly(), REAL);
    let (change, again, _) = phone.sent();
    assert_eq!(again, first);
    // And none beside it while it's out.
    hold(&mut phone, 5, MAC, weekly(), REAL);
    assert!(is_nothing_sent(&phone));
    phone.ends(change, ran(r#"{"outcome":"reset"}"#));
    assert!(matches!(phone.replied(), End::Done(_)));
    assert!(phone.changes.resets().0.is_empty());
    // Now it's a new one, wherever it goes.
    hold(&mut phone, 6, PC, weekly(), REAL);
    assert_ne!(request(&phone.sent().1), request(&first));
}

#[test]
fn a_new_core_knows_the_request_and_sends_nothing_by_itself() {
    let (first, lines) = lost(&mut connected());
    let found = Found {
        lines: Vec::new(),
        owed: lines,
    };
    let (mut phone, said) = Phone::found(found);
    assert_eq!(said, []);
    phone.event(Event::SessionUp(MAC));
    phone.event(Event::SessionUp(PC));
    assert_eq!(phone.wait(DAY - 1), []);
    hold(&mut phone, 20, PC, weekly(), REAL + DAY);
    assert!(is_nothing_sent(&phone));
    hold(&mut phone, 21, MAC, weekly(), REAL + DAY);
    assert_eq!(phone.sent().1, first);
}

#[test]
fn only_an_answer_about_the_request_settles_it_after_a_doubt() {
    for (outcome, is_open) in [
        (ran(r#"{"outcome":"no_credit"}"#), false),
        (ran(r#"{"outcome":"nothing_to_reset"}"#), false),
        (ran(r#"{"outcome":"a new word"}"#), false),
        (refused("recently_reset"), false),
        (refused("provider_refused"), false),
        (refused("provider_unavailable"), true),
        (ran(r#"{"what":1}"#), true),
        (DID_NOT_RUN, true),
        (LOST, true),
        (Outcome::LeftOut, true),
    ] {
        let mut phone = connected();
        let (first, _) = lost(&mut phone);
        hold(&mut phone, 2, MAC, weekly(), REAL);
        let mut change = phone.sent().0;
        while phone.reply().is_none() {
            phone.ends(change, outcome.clone());
            if phone.reply().is_none() {
                phone.wait(5 * SECOND);
                if let Some((next, call, _)) = sends(&phone.said).pop() {
                    assert_eq!(call, first);
                    change = next;
                }
            }
        }
        assert_eq!(!phone.changes.resets().0.is_empty(), is_open, "{outcome:?}");
        hold(&mut phone, 3, PC, weekly(), REAL);
        assert_eq!(is_nothing_sent(&phone), is_open, "{outcome:?}");
    }
}

#[test]
fn a_refusal_that_says_nothing_about_the_first_try_keeps_the_others_waiting() {
    let ends = [
        "unknown_account",
        "person_required",
        "forbidden",
        "a new code",
    ];
    for code in ends {
        let mut phone = connected();
        lost(&mut phone);
        hold(&mut phone, 2, MAC, weekly(), REAL);
        let change = phone.sent().0;
        phone.ends(change, refused(code));
        assert_eq!(phone.replied(), End::Refused(Refused::with_code(code)));
        // The refused one counts, too: every send that has left does.
        let last = REAL + 5 * MINUTE;
        assert_eq!(state(&phone), guarded(last, false));
        let now = phone_changes::Now {
            steady: phone.now,
            real: REAL + phone.now,
            lasting: REAL + phone.now,
        };
        assert_eq!(state(&phone).guarded_until(now), Some(last + 30 * MINUTE));

        // Half an hour alone isn't enough, and neither are new numbers.
        phone.wait(30 * MINUTE - 1);
        hold(&mut phone, 3, PC, weekly(), last + MINUTE);
        assert!(is_nothing_sent(&phone), "{code}");
        phone.wait(1);
        hold(&mut phone, 4, PC, weekly(), last);
        assert!(is_nothing_sent(&phone), "{code}");
        hold(&mut phone, 5, PC, weekly(), last + 1);
        phone.sent();
    }
}

/// The first hold has never arrived, and the second one two hours later has used the reset. Only its answer was lost.
#[test]
fn a_repeat_can_be_the_one_that_has_used_it() {
    let second = REAL + 2 * HOUR;
    for is_unpaired in [true, false] {
        for has_ended in [true, false] {
            let mut phone = connected();
            let (_, mut lines) = lost(&mut phone);
            phone.wait(2 * HOUR - 5 * MINUTE);
            hold_again(&mut phone, 2, MAC, REAL);
            let written = stored(&phone.said);
            assert_eq!((written.len(), written[0].1.since), (1, second));
            let change = phone.sent().0;
            if has_ended {
                // The app ends while it's out, and only the storage knows of it.
                lines = written;
                phone = Phone::found_after(only(lines), 2 * HOUR + SECOND, 0).0;
                phone.event(Event::SessionUp(MAC));
                phone.event(Event::SessionUp(PC));
            } else {
                assert_eq!(lines[0].1.key, written[0].1.key);
                phone.ends(change, LOST);
            }
            assert_eq!(state(&phone), IN_DOUBT);
            let mut last = second;
            if is_unpaired {
                phone.event(Event::Unpaired(MAC));
            } else {
                last = REAL + phone.now;
                hold_again(&mut phone, 23, MAC, REAL);
                let change = phone.sent().0;
                phone.ends(change, refused("unknown_account"));
            }
            assert_eq!(state(&phone), guarded(last, false));

            // Numbers from between the two can't show it.
            hold(&mut phone, 24, PC, weekly(), REAL + HOUR);
            assert!(is_nothing_sent(&phone));
            phone.wait(20 * MINUTE);
            hold(&mut phone, 25, PC, weekly(), last + MINUTE);
            assert!(is_nothing_sent(&phone));
            phone.wait(10 * MINUTE);
            hold(&mut phone, 26, PC, weekly(), REAL + HOUR);
            assert!(is_nothing_sent(&phone));
            hold(&mut phone, 27, PC, weekly(), last + 1);
            phone.sent();
        }
    }
}

#[test]
fn a_repeat_is_on_the_storage_before_it_leaves() {
    let mut phone = connected();
    lost(&mut phone);
    phone.stores = false;
    hold_again(&mut phone, 2, MAC, REAL);
    let [Action::StoreOwed(MAC, line), Action::StoreLine { id, .. }] = &phone.said[..] else {
        panic!("{:?}", phone.said);
    };
    assert_eq!((id.0, line.since), (2, REAL + 5 * MINUTE));
    phone.event(Event::LineStored(CommandId(2)));
    phone.sent();
}

#[test]
fn a_repeat_that_surely_has_not_left_changes_nothing() {
    for did_not_run in [true, false] {
        let mut phone = connected();
        lost(&mut phone);
        phone.wait(2 * HOUR);
        if !did_not_run {
            phone.event(Event::SessionDown(MAC));
        }
        hold_again(&mut phone, 2, MAC, REAL);
        while phone.reply().is_none() {
            if let Some((change, ..)) = sends(&phone.said).pop() {
                phone.ends(change, DID_NOT_RUN);
            }
            if phone.reply().is_none() {
                phone.wait(5 * SECOND);
            }
        }
        assert_eq!(phone.replied(), End::NotSent);
        phone.event(Event::Unpaired(MAC));
        assert_eq!(state(&phone), guarded(REAL, false));
        hold(&mut phone, 3, PC, weekly(), REAL + 1);
        phone.sent();
    }
}

#[test]
fn a_request_is_repeated_for_one_day_after_the_first_hold() {
    let mut phone = connected();
    let (first, _) = lost(&mut phone);
    phone.wait(DAY - 5 * MINUTE - 1);
    hold_again(&mut phone, 2, MAC, REAL);
    let (change, again, _) = phone.sent();
    assert_eq!(again, first);
    phone.ends(change, LOST);
    assert_eq!(state(&phone), IN_DOUBT);
    assert_eq!(phone.changes.wake_at(), Some(DAY));

    // Nothing else happens, and nobody looks at a page.
    let said = phone.wait(1);
    let last = REAL + DAY - 1;
    assert_eq!(state(&phone), guarded(last, true));
    assert_eq!(phone.changes.resets().0[0].computer, None);
    assert_eq!(stored(&said).len(), 2, "both computers have a line");

    // Its own computer may have forgotten it, so it waits like the others. And who wanted to ask gets no new one.
    hold(&mut phone, 3, MAC, weekly(), last + 1);
    assert!(is_nothing_sent(&phone));
    phone.wait(30 * MINUTE);
    hold(&mut phone, 4, MAC, weekly(), last);
    assert!(is_nothing_sent(&phone));
    hold_again(&mut phone, 5, MAC, last + 1);
    assert!(is_nothing_sent(&phone));
    hold(&mut phone, 6, MAC, weekly(), last + 1);
    assert_ne!(request(&phone.sent().1), request(&first));
}

#[test]
fn a_hold_that_is_out_when_the_day_ends_still_gets_its_answer() {
    for is_lost in [true, false] {
        let mut phone = connected();
        lost(&mut phone);
        phone.wait(DAY - 5 * MINUTE - 1);
        hold_again(&mut phone, 2, MAC, REAL);
        let change = phone.sent().0;
        phone.wait(SECOND);
        assert_eq!(state(&phone), ResetState::Running);
        if is_lost {
            phone.ends(change, LOST);
            assert_eq!(state(&phone), guarded(REAL + DAY - 1, true));
        } else {
            phone.ends(change, ran(r#"{"outcome":"already_redeemed"}"#));
            assert!(phone.changes.resets().0.is_empty());
        }
    }
}

#[test]
fn the_day_ends_while_the_app_is_closed_and_the_person_hears_of_it_once() {
    let (_, lines) = lost(&mut connected());
    // Also after more than a week, when everything else would be forgotten.
    for after in [DAY, 10 * DAY] {
        let (mut phone, said) = Phone::found_after(only(lines.clone()), after, 0);
        assert_eq!(state(&phone), guarded(REAL, true));
        let lines = stored(&said);
        phone.event(Event::SessionUp(MAC));
        let (mut phone, _) = Phone::found_after(only(lines), after, 0);
        assert_eq!(state(&phone), guarded(REAL, true), "nobody has read it yet");

        phone.event(Event::ResetIsRead(reset(None, Some("another"))));
        assert_eq!(state(&phone), guarded(REAL, true));
        let said = phone.event(Event::ResetIsRead(weekly())).to_vec();
        if after == DAY {
            assert_eq!(state(&phone), guarded(REAL, false));
            let (phone, _) = Phone::found_after(only(stored(&said)), after, 0);
            assert_eq!(state(&phone), guarded(REAL, false));
        } else {
            assert_eq!(stored(&said), []);
            assert!(phone.changes.resets().0.is_empty());
        }
    }
}

#[test]
fn a_clock_that_was_set_back_makes_the_day_no_longer() {
    // While the app runs, the other clock counts.
    let mut phone = connected();
    let (_, mut lines) = lost(&mut phone);
    phone.clock = -365 * DAY;
    phone.wait(DAY - 5 * MINUTE - 1);
    assert!(matches!(state(&phone), ResetState::InDoubt { .. }));
    phone.wait(1);
    let ResetState::Guarded { last_sent_at, .. } = state(&phone) else {
        panic!("the day is over");
    };
    assert!(last_sent_at <= REAL + phone.now + phone.clock);

    // An app that begins anew every twelve hours counts from its first start with the other time.
    for (after, is_repeated) in [(HOUR, true), (13 * HOUR, true), (25 * HOUR, false)] {
        let (phone, said) = Phone::found_after(only(lines.clone()), after, -365 * DAY);
        let is_in_doubt = matches!(state(&phone), ResetState::InDoubt { .. });
        assert_eq!(is_in_doubt, is_repeated, "{after}");
        if after == HOUR {
            lines = stored(&said);
        }
    }
}

#[test]
fn the_computer_that_has_ended_it_is_free_at_once() {
    let mut phone = connected();
    let (first, _) = lost(&mut phone);
    hold(&mut phone, 2, MAC, weekly(), REAL);
    let change = phone.sent().0;
    phone.ends(change, refused("unknown_account"));
    hold(&mut phone, 3, MAC, weekly(), REAL);
    assert_ne!(request(&phone.sent().1), request(&first));
}

#[test]
fn without_an_earlier_try_a_refusal_is_the_end() {
    for code in [
        "unknown_account",
        "person_required",
        "forbidden",
        "a new code",
    ] {
        let mut phone = connected();
        hold(&mut phone, 1, MAC, weekly(), REAL);
        let change = phone.sent().0;
        phone.ends(change, refused(code));
        assert!(phone.changes.resets().0.is_empty(), "{code}");
        hold(&mut phone, 2, PC, weekly(), REAL);
        phone.sent();
    }
}

#[test]
fn a_provider_that_does_not_answer_leaves_a_doubt() {
    let mut phone = connected();
    hold(&mut phone, 1, MAC, weekly(), REAL);
    let (change, first, _) = phone.sent();
    phone.ends(change, refused("provider_unavailable"));
    let end = End::Refused(Refused::with_code("provider_unavailable"));
    assert_eq!(phone.replied(), end, "the person hears of it at once");
    assert_eq!(phone.wait(5 * MINUTE), []);
    hold(&mut phone, 2, MAC, weekly(), REAL);
    assert_eq!(phone.sent().1, first);
}

/// The lines of a computer go when it's unpaired. So what the others have to know must not lie under it alone.
#[test]
fn a_computer_that_is_unpaired_leaves_a_guard_that_outlives_the_app() {
    let mut phone = connected();
    lost(&mut phone);
    let said = phone.event(Event::Unpaired(MAC)).to_vec();
    let lines = stored(&said);
    assert_eq!(lines.len(), 1, "{said:?}");
    assert_eq!((lines[0].0, lines[0].1.since), (PC, REAL));

    let found = Found {
        lines: Vec::new(),
        owed: lines,
    };
    let (mut phone, _) = Phone::found(found);
    phone.event(Event::SessionUp(PC));
    // One that is paired later gets a line, too, and not only when it's there.
    phone.event(Event::Paired(THIRD));
    assert!(matches!(phone.said[..], [Action::StoreOwed(THIRD, _)]));
    phone.event(Event::SessionUp(THIRD));
    assert_eq!(phone.said, []);
    hold(&mut phone, 20, PC, weekly(), REAL + 6 * MINUTE);
    assert!(is_nothing_sent(&phone));
    phone.wait(30 * MINUTE);
    hold(&mut phone, 21, THIRD, weekly(), REAL + 6 * MINUTE);
    phone.sent();
}

#[test]
fn a_guard_ends_after_a_week() {
    let mut phone = connected();
    lost(&mut phone);
    phone.event(Event::Unpaired(MAC));
    phone.wait(7 * DAY);
    phone.event(Event::SessionUp(PC));
    let settled = |action: &Action| {
        matches!(
            action,
            Action::DeleteOwed {
                computer: PC,
                gone: Gone::ResetSettled,
                ..
            }
        )
    };
    assert!(phone.said.iter().any(settled), "{:?}", phone.said);
    assert!(phone.changes.resets().0.is_empty());
}

#[test]
fn unpairing_a_computer_that_was_never_asked_leaves_nothing() {
    let mut phone = Phone::new();
    hold(&mut phone, 1, MAC, weekly(), REAL);
    phone.event(Event::Unpaired(MAC));
    assert_eq!(phone.replied(), End::NotSent);
    assert!(phone.changes.resets().0.is_empty());
}

#[test]
fn two_known_people_of_one_account_do_not_hold_each_other_up() {
    let mut phone = connected();
    let of = |person| reset(person, None);
    hold(&mut phone, 1, MAC, of(Some("one")), REAL);
    let change = phone.sent().0;
    phone.ends(change, LOST);
    hold(&mut phone, 2, MAC, of(Some("two")), REAL);
    let change = phone.sent().0;
    // Without a person it can be either of them.
    hold(&mut phone, 3, PC, of(None), REAL);
    assert!(is_nothing_sent(&phone));
    let echo = r#"{"outcome":"reset","person_id":"one"}"#;
    phone.ends(change, ran(echo));
    assert_eq!(phone.replied(), MAYBE, "the answer is about another person");
    assert_eq!(phone.changes.resets().0.len(), 2);
}

#[test]
fn what_surely_has_not_left_leaves_nothing() {
    // No session, and then a storage that is full.
    let mut phone = Phone::new();
    hold(&mut phone, 1, MAC, weekly(), REAL);
    assert_eq!(phone.said, [], "no line before there's a session");
    let said = phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
    assert_eq!(said.len(), 1);
    assert!(phone.changes.resets().0.is_empty());

    let mut phone = connected();
    phone.stores = false;
    hold(&mut phone, 1, MAC, weekly(), REAL);
    let mut said = phone.said.clone();
    phone.event(Event::LineNotStored(CommandId(1), StorageTrouble::Full));
    assert_eq!(phone.replied(), End::Refused(Why::StorageFull.into()));
    said.append(&mut phone.said.clone());
    assert_eq!(stored(&said), []);
    assert!(phone.changes.resets().0.is_empty());
}

#[test]
fn a_line_that_cannot_be_read_is_deleted() {
    let line = OwedLine {
        key: "reset:1".into(),
        content: "{}".into(),
        since: REAL,
    };
    let (_, said) = Phone::found(Found {
        lines: Vec::new(),
        owed: vec![(MAC, line)],
    });
    assert!(matches!(
        said[..],
        [Action::DeleteOwed {
            gone: Gone::Unreadable,
            ..
        }]
    ));
}

#[test]
fn a_clock_that_was_set_back_makes_no_guard_longer() {
    let mut phone = connected();
    lost(&mut phone);
    let mut lines = stored(phone.event(Event::Unpaired(MAC)));
    lines[0].1.since = REAL + 90 * DAY;
    let mut legacy: serde_json::Value = serde_json::from_str(&lines[0].1.content).unwrap();
    assert!(
        legacy
            .as_object_mut()
            .unwrap()
            .remove("last_sent_lasting")
            .is_some()
    );
    lines[0].1.content = legacy.to_string();
    let (phone, _) = Phone::found(Found {
        lines: Vec::new(),
        owed: lines,
    });
    let now = REAL + 30 * MINUTE;
    let open = phone.changes.resets();
    let clocks = phone_changes::Now {
        steady: 30 * MINUTE,
        real: now,
        lasting: now,
    };
    let before = phone_changes::Now {
        lasting: clocks.lasting - 1,
        ..clocks
    };
    assert!(matches!(
        open.may_use(PC, &weekly(), Some(clocks.lasting), before),
        MayUse::No(_)
    ));
    assert_eq!(open.may_use(PC, &weekly(), Some(now), clocks), MayUse::New);
}

#[test]
fn a_saved_reset_guard_uses_the_question_time_on_a_slow_and_fast_phone() {
    for difference in [-2 * HOUR, 2 * HOUR] {
        let mut phone = connected();
        phone.clock = difference;
        lost(&mut phone);
        let lines = stored(phone.event(Event::Unpaired(MAC)));
        let (after, _) = Phone::found_after(only(lines), 31 * MINUTE, -difference);
        let open = after.changes.resets();
        let now = phone_changes::Now {
            steady: 31 * MINUTE,
            real: REAL + 31 * MINUTE - difference,
            lasting: REAL + 31 * MINUTE,
        };
        let from = |asked| Some(phone_changes::reading_after_question(asked));
        assert!(matches!(
            open.may_use(PC, &weekly(), from(REAL + 29 * MINUTE), now),
            MayUse::No(_)
        ));
        assert_eq!(
            open.may_use(PC, &weekly(), from(REAL + 31 * MINUTE), now),
            MayUse::New
        );
    }
}

#[test]
fn a_repeat_waits_in_the_library_until_the_first_has_really_ended() {
    let mut phone = connected();
    hold(&mut phone, 1, MAC, weekly(), REAL);
    let first = orders(&phone.said);
    let change: ChangeId = phone.sent().0;
    phone.ends(change, LOST);
    hold(&mut phone, 2, MAC, weekly(), REAL);
    assert_eq!(orders(&phone.said), first);
    assert!(matches!(first[..], [Order::InTurn(_)]));
}

#[test]
fn an_answer_with_numbers_is_left_to_the_page() {
    let mut phone = connected();
    hold(&mut phone, 1, MAC, weekly(), REAL);
    let change = phone.sent().0;
    let refused = Outcome::Ran(Answer::Refused {
        code: "recently_reset".into(),
        detail: Some(br#"{"retry_after_ms":1000}"#.to_vec()),
        message: None,
    });
    phone.ends(change, refused);
    // A wait that it names doesn't make it go again by itself.
    let end = End::Refused(Refused::with_code("recently_reset"));
    assert_eq!(phone.replied(), end);
}
