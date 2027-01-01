//! Which computer's reply is on the page, and what stands there when none can be read.

use crate::support::*;

#[test]
fn the_reply_that_was_synced_last_counts_whole() {
    let mut phone = Phone::front(3);
    assert!(phone.page().is_reading);
    phone.says(0, &status(Some(200), 11, 12));
    assert_eq!(phone.today(), Some(11), "nobody waits for the others");
    phone.says(1, &status(Some(100), 99, 99));
    assert_eq!(
        phone.today(),
        Some(11),
        "an older one that comes later changes nothing"
    );
    phone.says(2, &status(Some(300), 5, 6));
    let shown = phone.shown();
    assert_eq!((phone.today(), &*shown.computer.name), (Some(5), "attic"));
    assert_eq!((shown.read_at, shown.synced_at), (NOW, Some(300)));
    assert_eq!(shown.read_at_steady, phone.now.steady);
    let events: Vec<usize> = (phone.open.iter())
        .filter(|asked| asked.operation == EVENTS)
        .map(|asked| asked.computer)
        .collect();
    assert_eq!(events, [2], "the events of the others aren't read any more");
}

#[test]
fn of_equals_the_first_paired_counts_and_one_that_was_never_synced_comes_last() {
    let mut phone = Phone::front(3);
    phone.says(2, &status(None, 3, 3));
    phone.says(1, &status(None, 2, 2));
    assert_eq!(phone.today(), Some(2));
    phone.says(0, &status(None, 1, 1));
    assert_eq!(phone.today(), Some(1));
    phone.says_anew(2, &status(Some(0), 4, 4));
    assert_eq!(phone.today(), Some(4));
    phone.says(1, &status(Some(0), 5, 5));
    assert_eq!(phone.today(), Some(5));
}

/// Two computers that never sync are always equal. The first one may have been off for days.
#[test]
fn of_equals_one_that_answers_counts_before_one_that_does_not() {
    let mut phone = Phone::front(2);
    phone.says(0, &status(None, 1, 1));
    phone.says(1, &status(None, 2, 2));
    phone.on(Event::Pulled);
    phone.is_silent(0);
    assert_eq!(phone.today(), Some(2));
    phone.says(1, &status(None, 3, 3));
    assert_eq!(phone.today(), Some(3));
}

#[test]
fn the_newest_reply_stays_when_its_computer_goes_and_that_is_said() {
    let mut phone = Phone::front(2);
    phone.says(0, &status(Some(200), 1, 1));
    phone.says(1, &status(Some(100), 2, 2));
    assert!(phone.shown().answers);
    phone.on(Event::Pulled);
    phone.is_silent(0);
    phone.says(1, &status(Some(150), 3, 3));
    assert_eq!((phone.today(), phone.shown().answers), (Some(1), false));
    assert_eq!(phone.page().cannot_read, None, "one can be read");
    phone.says_anew(1, &status(Some(250), 4, 4));
    assert_eq!((phone.today(), phone.shown().answers), (Some(4), true));
}

/// A Tracker that has begun anew knows better than what it said before.
#[test]
fn a_later_reply_of_the_same_computer_replaces_its_own() {
    let mut phone = Phone::with(&status(Some(200), 1, 1));
    phone.says_anew(0, &status(None, 2, 2));
    assert_eq!((phone.today(), phone.shown().synced_at), (Some(2), None));
}

#[test]
fn an_answer_that_nobody_waits_for_any_more_changes_nothing() {
    let mut phone = Phone::front(1);
    let old = phone.asked(0, STATUS).unwrap();
    phone.on(Event::Session(key(0)));
    assert_ne!(phone.asked(0, STATUS).unwrap().number, old.number);
    phone.on(Event::Ended(old.number, answer(&status(Some(9), 1, 1))));
    assert_eq!(phone.today(), None);
    phone.says(0, &status(Some(1), 2, 2));
    phone.on(Event::Ended(old.number, answer(&status(Some(9), 1, 1))));
    assert_eq!(phone.today(), Some(2));
}

#[test]
fn an_unpaired_computer_takes_its_reply_with_it() {
    let mut phone = Phone::front(2);
    phone.says(0, &status(Some(1), 1, 1));
    phone.says(1, &status(Some(2), 2, 2));
    phone.on(Event::Computers(vec![computer(0)]));
    assert_eq!(phone.today(), Some(1));
    assert!(phone.watches.iter().all(|(_, computer)| *computer == 0));
    phone.on(Event::Computers(vec![computer(0), computer(1)]));
    assert_eq!(phone.today(), Some(1), "paired again, it's a new one");
    phone.on(Event::Computers(Vec::new()));
    let page = phone.page();
    assert!(page.shown.is_none() && page.cannot_read.is_none() && !page.is_reading);
}

#[test]
fn the_reason_comes_from_the_code_and_the_last_amounts_stay() {
    for (code, why) in [
        ("fed_target_unavailable", Why::TrackerDown),
        ("fed_unknown_module", Why::TrackerDown),
        ("fed_busy", Why::TrackerDown),
        ("fed_unknown_operation", Why::Older),
        ("unknown_method", Why::Older),
        ("fed_not_exposed", Why::NotOffered),
        ("not_exposed", Why::NotOffered),
        ("not_permitted", Why::NotOffered),
        ("caller_not_admitted", Why::NotOffered),
        ("forbidden", Why::NotOffered),
        ("unauthorized", Why::NotOffered),
        ("internal", Why::NotAnswering),
        ("", Why::NotAnswering),
    ] {
        let mut phone = Phone::front(1);
        phone.ends(0, STATUS, End::Refused(code.into()));
        let page = phone.page();
        assert!(page.shown.is_none() && !page.is_reading);
        let cannot_read = page.cannot_read.unwrap();
        assert_eq!((cannot_read.why, cannot_read.computers), (why, 1), "{code}");

        let mut phone = Phone::with(&status(Some(1), 7, 7));
        phone.waits(10 * SECOND);
        phone.on(Event::Pulled);
        phone.ends(0, STATUS, End::Refused(code.into()));
        assert_eq!(phone.page().cannot_read.unwrap().why, why);
        assert_eq!(
            (phone.today(), phone.shown().read_at),
            (Some(7), NOW),
            "{code}"
        );
    }
}

#[test]
fn a_reason_that_says_more_than_silence_goes_first_and_only_when_all_have_failed() {
    let mut phone = Phone::front(3);
    phone.is_silent(0);
    phone.ends(1, STATUS, End::Refused("unknown_method".into()));
    assert_eq!(phone.page().cannot_read, None, "the third one may answer");
    phone.ends(2, STATUS, End::Refused("fed_busy".into()));
    let cannot_read = phone.page().cannot_read.unwrap();
    assert_eq!(cannot_read.why, Why::Older);
    assert_eq!(
        (&*cannot_read.computer.name, cannot_read.computers),
        ("mbp", 3)
    );
    phone.says_anew(0, &status(Some(1), 1, 1));
    assert_eq!(phone.page().cannot_read, None);

    let mut phone = Phone::front(2);
    phone.is_silent(1);
    phone.is_silent(0);
    let cannot_read = phone.page().cannot_read.unwrap();
    assert_eq!(
        (cannot_read.why, &*cannot_read.computer.name),
        (Why::NotAnswering, "studio")
    );
}
