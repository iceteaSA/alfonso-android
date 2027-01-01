//! A Fonso moves to another computer while something of the person is on its way to it.

use phone_question::{
    Action, Event, Field, NotSent, NotYet, Notice, Progress, Sending, State, TapEnd, TapId, Way,
    What, Why,
};

use crate::support::{MINUTE, Phone, SECOND, plain, refused};

const MOVES: Progress = Progress {
    is_moving: true,
    brings_photos: false,
    can_be_taken_back: true,
};

/// Each thing that can be on its way, on a page where it was just sent.
fn each() -> Vec<(What, Phone, TapId)> {
    let sent = |what, phone: &mut Phone| {
        let (tap, _) = phone.sent();
        (what, tap)
    };
    let mut answer = Phone::at(&plain(1));
    answer.types(Field::Words, "Both");
    let (tap, _) = answer.sends();
    let mut all = vec![(What::Answer, answer, tap)];

    let mut dismiss = Phone::at(&plain(1));
    let (tap, _) = dismiss.dismisses();
    all.push((What::Dismiss, dismiss, tap));

    let mut back = Phone::at(&plain(1));
    back.types(Field::Back, "Why?").asks_back();
    let (what, tap) = sent(What::AskBack, &mut back);
    all.push((what, back, tap));

    let mut keep = Phone::at(&plain(1));
    keep.types(Field::Note, "Friday").does(Event::Keep);
    let (what, tap) = sent(What::Keep, &mut keep);
    all.push((what, keep, tap));
    all
}

#[test]
fn the_page_says_after_three_seconds_that_it_waits_for_a_move() {
    for (what, mut phone, tap) in each() {
        let sending = |waits_for_a_move, can_be_taken_back| {
            Some(Sending {
                what,
                waits_for_a_move,
                brings_photos: None,
                can_be_taken_back,
            })
        };
        assert_eq!(phone.page().sending, sending(false, false));
        phone.does(Event::Progress(tap, MOVES));
        assert_eq!(phone.page().sending, sending(false, true));
        phone.waits(3 * SECOND - 1);
        assert_eq!(phone.page().sending, sending(false, true));
        phone.waits(1);
        assert_eq!(phone.page().sending, sending(true, true));
        assert_eq!(phone.page().can.dismiss, Err(NotYet::Busy), "no second tap");
        // It's out for a moment, and the move still goes on.
        let out = Progress {
            can_be_taken_back: false,
            ..MOVES
        };
        phone.does(Event::Progress(tap, out));
        assert_eq!(phone.page().sending, sending(true, false));
        phone.does(Event::Progress(tap, Progress::default()));
        assert_eq!(phone.page().sending, sending(false, false));
        // A later word about the same move needs no silence any more.
        phone.does(Event::Progress(tap, MOVES));
        assert_eq!(phone.page().sending, sending(true, true));
    }
}

/// What the person has written stands on the page the whole time, and is on the storage.
#[test]
fn nothing_that_was_written_goes_before_it_is_there() {
    for (what, mut phone, tap) in each() {
        phone.does(Event::Progress(tap, MOVES)).waits(MINUTE);
        let page = phone.page();
        let words = match what {
            What::Answer => phone.text(&Field::Words),
            What::Keep => phone.text(&Field::Note),
            What::AskBack => {
                let entry = page.thread.last().expect("it stands in the talk");
                assert_eq!(entry.way, Some(Way::OnItsWay));
                let phone_question::Says::Typed(text) = &entry.says else {
                    panic!("the person has typed it");
                };
                &**text
            }
            What::Dismiss | What::TakeBack | What::OpenAgain | What::ParkAgain => continue,
        };
        assert!(["Both", "Friday", "Why?"].contains(&words), "{words}");
        let stored = phone.stored.as_ref().expect("it's kept");
        assert!(String::from_utf8_lossy(stored.bytes()).contains(words));
    }
}

#[test]
fn a_move_that_takes_too_long_gives_everything_back() {
    for (why, says) in [
        (NotSent::Moving, Why::Moving),
        (NotSent::MovedAway, Why::MovedAway),
        (NotSent::WithoutPhotos, Why::WithoutPhotos),
    ] {
        for (what, mut phone, tap) in each() {
            phone.does(Event::Progress(tap, MOVES)).waits(3 * MINUTE);
            phone.ends(tap, TapEnd::NotSent(why));
            let page = phone.page();
            assert_eq!(page.notice, Some(Notice::NotDone(what, says.clone())));
            assert_eq!((&page.state, page.sending), (&State::Open, None));
            has_its_words(&phone, what);
        }
    }
}

#[track_caller]
fn has_its_words(phone: &Phone, what: What) {
    let (field, words) = match what {
        What::Answer => (Field::Words, "Both"),
        What::AskBack => (Field::Back, "Why?"),
        What::Keep => (Field::Note, "Friday"),
        What::Dismiss | What::TakeBack | What::OpenAgain | What::ParkAgain => return,
    };
    assert_eq!(phone.text(&field), words);
    let field = crate::support::find_field(phone.page(), &field).expect("it's there");
    assert!(!field.locked);
}

#[test]
fn what_is_taken_back_is_in_its_field_again_and_nothing_is_said_about_it() {
    for (what, mut phone, tap) in each() {
        assert_eq!(phone.does(Event::Recall).actions, [], "it's out");
        phone.does(Event::Progress(tap, MOVES)).does(Event::Recall);
        assert_eq!(std::mem::take(&mut phone.actions), [Action::Recall(tap)]);
        phone.ends(tap, TapEnd::NotSent(NotSent::TakenBack));
        let page = phone.page();
        assert_eq!((page.notice.clone(), page.sending), (None, None));
        assert_eq!(page.can.dismiss, Ok(()));
        has_its_words(&phone, what);
    }
}

/// Whoever sends has asked the computer that runs the Fonso, so the question is over.
#[test]
fn not_found_means_that_it_has_ended_for_every_tap() {
    for (what, mut phone, tap) in each() {
        phone.ends(tap, refused("ask_not_found", None));
        let ended = Some(Notice::NotDone(what, Why::Ended));
        assert_eq!(phone.page().notice, ended);
        has_its_words(&phone, what);
    }
}
