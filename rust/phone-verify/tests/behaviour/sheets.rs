//! One sheet at a time: in which order, what works on it, and how the person gets out of it.

use phone_approval::{NoCheck, NotHere, SignEnd, SigningHere};
use phone_verify::{
    Action, Approve, Asks, Back, Close, Decline, Event, Failure, Said, Scope, Stage, Touch,
};

use crate::support::{
    LASTS, NEW, Phone, REAL, SECOND, any, attic, facts, id, key, plain, public, review, sign,
    signs, studio,
};

#[test]
fn one_sheet_after_the_other_in_the_order_in_which_they_came() {
    let mut phone = Phone::ready();
    phone.connects(&attic(), &[]);
    phone.hears(&attic(), &plain(&attic(), &id(2), "Second, by its number"));
    phone.hears(&studio(), &plain(&studio(), &id(1), "Then this one"));
    let first = phone.sheet();
    assert_eq!(first.computer, attic());
    phone.hears_the_end(&attic(), &id(2), "answered");
    let next = phone.sheet();
    assert_eq!(next.computer, studio());
    assert_ne!(next.id, first.id);
    // A tap that was meant for the first one does nothing to the second.
    phone.passes(NEW);
    phone.does(Event::Tap(first.id, Touch::Decline));
    assert!(phone.sent().is_empty());
}

#[test]
fn a_new_sheet_takes_no_touch_at_first() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    let sheet = phone.sheet();
    phone.passes(NEW - 1);
    for touch in [Touch::Approve, Touch::Decline, Touch::Back, Touch::Close] {
        phone.does(Event::Tap(sheet.id, touch));
    }
    assert!(phone.take().is_empty());
    assert_eq!(phone.sheet().stage, Stage::Open);
    phone.passes(1);
    phone.does(Event::Tap(sheet.id, Touch::Approve));
    assert_eq!(phone.sheet().stage, Stage::Checking);
}

#[test]
fn going_back_declines_only_what_no_other_device_can_answer() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    assert_eq!(phone.sheet().back, Back::Declines);
    assert_eq!(phone.sheet().close, None);
    phone.touches(Touch::Beside);
    assert_eq!(phone.sheet().stage, Stage::Open);
    phone.touches(Touch::Back);
    assert_eq!(phone.sent_once().1["answer"], "decline");

    for touch in [Touch::Back, Touch::Beside] {
        let mut phone = Phone::ready();
        phone.hears(&studio(), &any(&studio(), &id(1), "Delete a key"));
        assert_eq!(phone.sheet().back, Back::Closes);
        phone.touches(touch);
        assert!(phone.verify.sheet().is_none());
        assert!(phone.sent().is_empty());
        // Another device can still answer it. Here it doesn't come again.
        phone.watches(&studio());
        phone.hears(&studio(), &any(&studio(), &id(1), "Delete a key"));
        assert!(phone.verify.sheet().is_none());
    }
}

#[test]
fn a_check_that_was_cancelled_leaves_the_sheet() {
    for (end, failure) in [
        (SignEnd::Cancelled, Failure::NotVerified),
        (
            SignEnd::NotPossible(NoCheck::NoScreenLock),
            Failure::CheckNotPossible(NoCheck::NoScreenLock),
        ),
        (SignEnd::KeyGone, Failure::NotVerified),
        (SignEnd::Signature(vec![1, 2, 3]), Failure::NothingSent),
    ] {
        let is_gone = end == SignEnd::KeyGone;
        let mut phone = Phone::ready();
        phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
        phone.touches(Touch::Approve);
        assert_eq!(phone.sheet().back, Back::IsTheChecks);
        let sign = phone.is_to_sign();
        phone.does(Event::Signed(sign.id, end));
        let sheet = phone.sheet();
        assert_eq!(sheet.stage, Stage::Open);
        assert_eq!(sheet.failure, Some(failure));
        assert_eq!(sheet.close, Some(Close::WithoutAnswering));
        assert_eq!(sheet.back, Back::Closes);
        assert_eq!(sheet.decline, Decline::Works);
        let approve = if is_gone {
            Approve::GettingReady
        } else {
            Approve::Works
        };
        assert_eq!(sheet.approve, approve);
        assert!(phone.sent().is_empty());
        phone.touches(Touch::Close);
        assert!(phone.verify.sheet().is_none());
    }
}

#[test]
fn approval_key_standing_closes_a_check_and_leaves_only_close() {
    use approval_standing::Standing;

    for standing in [Standing::Waits, Standing::NotListed] {
        let mut phone = Phone::ready();
        phone.connects(&attic(), &[]);
        phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
        phone.touches(Touch::Approve);
        let to_sign = phone.is_to_sign();
        phone.does(Event::Standing(attic(), standing));
        assert!(phone.take().is_empty());
        assert_eq!(phone.sheet().stage, Stage::Checking);

        phone.does(Event::Standing(studio(), standing));
        assert_eq!(phone.take(), [Action::EndSign(to_sign.id)]);
        let sheet = phone.sheet();
        assert_eq!(
            (sheet.stage, sheet.approve, sheet.decline),
            (Stage::Open, Approve::Not, Decline::Not)
        );
        assert_eq!(
            (sheet.close, sheet.back),
            (Some(Close::WithoutAnswering), Back::Closes)
        );
        let signature = sign(&phone.key, &to_sign.bytes);
        phone.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
        phone.touches(Touch::Approve);
        phone.touches(Touch::Decline);
        assert!(phone.take().is_empty());

        phone.does(Event::Standing(studio(), Standing::NotKnown));
        assert_eq!(phone.sheet().approve, Approve::Works);
        phone.does(Event::Standing(studio(), standing));
        phone.touches(Touch::Close);
        assert!(phone.verify.sheet().is_none());
    }
}

#[test]
fn a_signature_that_comes_too_late_is_thrown_away() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    phone.passes(LASTS);
    assert_eq!(phone.take(), [Action::EndSign(to_sign.id)]);
    let signature = sign(&phone.key, &to_sign.bytes);
    phone.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
    assert!(phone.sent().is_empty());
    let sheet = phone.sheet();
    assert_eq!(sheet.stage, Stage::Over);
    assert_eq!(
        (sheet.approve, sheet.decline),
        (Approve::Waits, Decline::Waits)
    );
    assert_eq!(sheet.back, Back::Closes);
    phone.passes(10 * SECOND);
    assert!(phone.verify.sheet().is_none());
    assert_eq!(phone.said(), [Said::Expired]);
}

#[test]
fn a_review_is_read_to_its_end_first() {
    let mut phone = Phone::ready();
    phone.hears(
        &studio(),
        &review(&studio(), &id(1), "any", "Change the lamp"),
    );
    assert_eq!(phone.sheet().approve, Approve::ReadFirst);
    phone.touches(Touch::Approve);
    assert!(phone.take().is_empty());
    phone.does(Event::WasRead(phone.sheet().id));
    assert_eq!(phone.sheet().approve, Approve::Works);
    // Another one takes its place, with the same id. That one has to be read, too.
    let old = phone.sheet();
    phone.hears(
        &studio(),
        &review(&studio(), &id(1), "any", "Change the door"),
    );
    let new = phone.sheet();
    assert_ne!(new.id, old.id);
    assert_eq!(new.approve, Approve::ReadFirst);
    phone.does(Event::WasRead(old.id));
    assert_eq!(phone.sheet().approve, Approve::ReadFirst);
}

#[test]
fn a_review_that_takes_the_place_ends_the_check_of_the_old_one() {
    let mut phone = Phone::ready();
    phone.hears(
        &studio(),
        &review(&studio(), &id(1), "any", "Change the lamp"),
    );
    phone.does(Event::WasRead(phone.sheet().id));
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    phone.hears(
        &studio(),
        &review(&studio(), &id(1), "any", "Change the door"),
    );
    assert_eq!(phone.take(), [Action::EndSign(to_sign.id)]);
    let signature = sign(&phone.key, &to_sign.bytes);
    phone.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
    assert!(phone.sent().is_empty());
    assert_eq!(phone.sheet().stage, Stage::Open);
}

#[test]
fn the_key_decides_only_about_the_yes() {
    let mut phone = Phone::new();
    phone.session(&studio(), &[]);
    phone.passes(20 * SECOND);
    phone.watches(&studio());
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    assert_eq!(phone.sheet().approve, Approve::GettingReady);
    assert_eq!(phone.sheet().decline, Decline::Works);
    assert_eq!(phone.sheet().back, Back::Declines);
    let not = SigningHere::Not(NotHere::NotAccepted);
    phone.does(Event::Key(studio(), not));
    let sheet = phone.sheet();
    assert_eq!(sheet.approve, Approve::NotHere(NotHere::NotAccepted));
    assert_eq!(sheet.decline, Decline::Works);
    assert_eq!(sheet.close, Some(Close::WithoutAnswering));
    phone.does(Event::Key(
        studio(),
        signs(public(&phone.key), &facts(&studio())),
    ));
    assert_eq!(phone.sheet().approve, Approve::Works);
}

#[test]
fn another_key_ends_the_check() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    // The same once more changes nothing.
    phone.does(Event::Key(
        studio(),
        signs(public(&phone.key), &facts(&studio())),
    ));
    assert!(phone.take().is_empty());
    phone.does(Event::Key(
        studio(),
        signs(public(&key(9)), &facts(&studio())),
    ));
    assert_eq!(phone.take(), [Action::EndSign(to_sign.id)]);
    assert_eq!(phone.sheet().failure, Some(Failure::NothingSent));
}

#[test]
fn nothing_is_signed_when_the_digest_isnt_that_of_the_text() {
    let mut phone = Phone::ready();
    let mut notice = plain(&studio(), &id(1), "Delete all keys");
    notice["summary_sha256"] = plain(&studio(), &id(1), "Turn on Sleep")["summary_sha256"].clone();
    phone.hears(&studio(), &notice);
    phone.touches(Touch::Approve);
    assert!(phone.take().is_empty(), "nothing is given out to sign");
    let sheet = phone.sheet();
    assert_eq!(sheet.failure, Some(Failure::CouldNotCheckRequest));
    assert_eq!(sheet.approve, Approve::Not);
    assert_eq!(sheet.close, Some(Close::WithoutAnswering));
    phone.touches(Touch::Decline);
    assert_eq!(phone.sent_once().1["answer"], "decline");
}

#[test]
fn nothing_is_signed_when_one_of_the_three_facts_is_another() {
    for (name, other) in [
        ("computer", attic()),
        (
            "device_fingerprint",
            "9f4fb68f3e1dac82202f9aa581ce0bbf".to_owned(),
        ),
        ("pairing_id", "01010101:2".to_owned()),
        ("pairing_id", String::new()),
    ] {
        let mut phone = Phone::ready();
        let mut notice = plain(&studio(), &id(1), "Turn on Sleep");
        notice[name] = other.into();
        phone.hears(&studio(), &notice);
        phone.touches(Touch::Approve);
        assert!(
            phone.take().is_empty(),
            "nothing is given out to sign: {name}"
        );
        assert_eq!(phone.sheet().failure, Some(Failure::CouldNotCheckRequest));
        assert_eq!(phone.sheet().decline, Decline::Works);
    }
}

#[test]
fn a_check_for_something_else_comes_first() {
    let mut phone = Phone::ready();
    phone.does(Event::CheckElsewhere(true));
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    assert!(phone.verify.sheet().is_none());
    phone.does(Event::CheckElsewhere(false));
    let sheet = phone.sheet();
    assert_eq!(sheet.works_from, phone.now.steady + NEW);
    phone.does(Event::CheckElsewhere(true));
    assert_eq!(phone.sheet().approve, Approve::Waits);
    assert_eq!(phone.sheet().decline, Decline::Works);
}

#[test]
fn a_locked_phone_takes_the_check_back() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    let sheet = phone.sheet();
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    phone.does(Event::Locked(true));
    assert_eq!(phone.take(), [Action::EndSign(to_sign.id)]);
    let signature = sign(&phone.key, &to_sign.bytes);
    phone.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
    phone.does(Event::Locked(false));
    assert!(phone.sent().is_empty());
    assert_eq!(phone.sheet().id, sheet.id);
    assert_eq!(phone.sheet().failure, Some(Failure::NotVerified));
}

#[test]
fn no_sheet_opens_behind_the_lock_screen() {
    let mut phone = Phone::ready();
    phone.does(Event::Locked(true));
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    assert!(phone.verify.sheet().is_none());
    phone.does(Event::Locked(false));
    assert_eq!(phone.sheet().works_from, phone.now.steady + NEW);
}

#[test]
fn what_was_closed_stays_closed_after_a_new_start() {
    let notice = any(&studio(), &id(1), "Delete a key");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    phone.passes(100 * SECOND);
    phone.touches(Touch::Back);
    let kept = phone.kept.clone();
    let [closed] = kept.as_slice() else {
        panic!("one is kept")
    };
    // Longer than the phone thinks that it's open, because its clock may be wrong. Counted from when it came.
    assert_eq!(closed.until, REAL + 310 * SECOND);
    assert!(!format!("{kept:?}").contains(&id(1)), "only a digest");

    let mut now = phone.now;
    now.steady = 3;
    let mut phone = Phone::starts(kept.clone(), now);
    phone.connects(&studio(), &[]);
    phone.hears(&studio(), &notice);
    assert!(phone.verify.sheet().is_none());
    // The same id with another text is another request.
    phone.hears(&studio(), &any(&studio(), &id(1), "Delete all keys"));
    assert_eq!(phone.sheet().scope, Scope::AllDevices);

    phone.passes(210 * SECOND);
    assert!(phone.kept.is_empty(), "it's forgotten after its time");
    now.real += 210 * SECOND;
    let mut phone = Phone::starts(kept, now);
    phone.connects(&studio(), &[]);
    assert!(
        phone.kept.is_empty(),
        "and the old list goes at the next start"
    );
    phone.hears(&studio(), &notice);
    assert!(phone.verify.sheet().is_some());
}

#[test]
fn a_text_that_ended_before_anybody_saw_it_says_nothing() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    phone.hears(&studio(), &plain(&studio(), &id(2), "Turn off Sleep"));
    phone.hears_the_end(&studio(), &id(2), "withdrawn");
    assert!(phone.said().is_empty());
    phone.hears_the_end(&studio(), &id(1), "withdrawn");
    assert_eq!(phone.said(), [Said::Withdrawn]);
}

#[test]
fn an_unreadable_request_is_only_declined() {
    let mut phone = Phone::ready();
    let mut notice = review(&studio(), &id(1), "device", "Change the lamp");
    notice["review_digest"] = "0".repeat(64).into();
    phone.hears(&studio(), &notice);
    let sheet = phone.sheet();
    assert_eq!(sheet.asks, Asks::CannotBeShown);
    assert_eq!(
        (sheet.approve, sheet.decline),
        (Approve::Not, Decline::Works)
    );
    phone.touches(Touch::Approve);
    assert!(phone.take().is_empty());
    phone.touches(Touch::Decline);
    assert_eq!(phone.sent_once().1["answer"], "decline");
}

#[test]
fn a_wrong_clock_shows_no_time_and_ends_nothing() {
    let notice = plain(&studio(), &id(1), "Turn on Sleep");
    // The phone's clock is an hour ahead.
    let mut phone = Phone::new();
    phone.now.real += 3_600 * SECOND;
    phone.connects(&studio(), &[]);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().ends_at, None);
    assert_eq!(phone.sheet().approve, Approve::Works);
    // The computer's own clock is found out, and it counts from then on.
    phone.does(Event::Clock(studio(), REAL));
    assert_eq!(phone.sheet().ends_at, Some(LASTS));

    // The phone's clock is an hour behind. Nothing is ever open for longer than five minutes.
    let mut phone = Phone::new();
    phone.now.real -= 3_600 * SECOND;
    phone.connects(&studio(), &[]);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().ends_at, Some(300 * SECOND));
}
