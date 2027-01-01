//! "Last seen": a computer was there when something came from it, and as long as its session surely lived.

use phone_core::{Kind, Millis, Reach, WatchEnd};

use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::World;

#[test]
fn one_computers_answer_never_dates_another_computers_first_attempt() {
    let reach = |world: &World, at| {
        world
            .screens
            .app
            .as_ref()
            .unwrap()
            .computers
            .iter()
            .find(|row| row.key.as_str() == crate::truth::key_of(at))
            .unwrap()
            .reach
    };
    for silent in [0, 1] {
        let mut world = World::new(2, 1);
        world.is_asked = true;
        world.vanish(silent, 0);
        world.open();
        world.run(SECOND);
        assert_eq!(reach(&world, 1 - silent), Reach::Answering);
        assert_eq!(
            reach(&world, silent),
            Reach::Connecting { last_answer: None }
        );
        world.run(MINUTE);
        assert_eq!(reach(&world, silent), Reach::silent(None));

        world.come_back(silent);
        world.run(MINUTE);
        assert_eq!(reach(&world, silent), Reach::Answering);
        let last = world.real();
        world.vanish(silent, 0);
        world.run(MINUTE);
        assert_eq!(reach(&world, silent), Reach::silent(Some(last)));
    }
}

/// An app that is in front and at rest, and whose loop is asked now and then whether it still runs.
fn at_rest(fonsos: usize) -> World {
    let mut world = crate::world::at_rest(fonsos);
    world.is_asked = true;
    world
}

/// What the page says about the computer, which doesn't answer or just begins to be connected.
fn last_seen(world: &World) -> Option<Millis> {
    match world.screens.home.rows[0].reach {
        Some(Reach::Silent { last_answer, .. } | Reach::Connecting { last_answer }) => last_answer,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_computer_whose_session_ends_after_a_quiet_hour_in_front_was_there_until_then() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let end = world.real();
    world.vanish(0, 0);
    world.run(MINUTE);
    assert_eq!(last_seen(&world), Some(end));
}

#[test]
fn what_a_computer_says_after_the_keys_have_taken_long_is_from_now() {
    let mut world = at_rest(1);
    world.end_core();
    world.screens.answers_by_hand = true;
    world.open();
    world.run(2 * MINUTE);
    let question = world.screens.questions.remove(0);
    let answer = world.screens.answer(&question.ask);
    world.command(Kind::Answer(question.number, answer));
    world.run(10 * SECOND);
    let end = world.real();
    world.vanish(0, 0);
    world.run(MINUTE);
    assert_eq!(last_seen(&world), Some(end));
}

#[test]
fn a_computer_that_never_comes_back_from_a_restart_was_there_until_it_went() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let end = world.real();
    world.restarts_as_a_whole(0, 0);
    world.run(MINUTE);
    let reach = world.screens.home.rows[0].reach;
    assert_eq!(reach, Some(Reach::Updating));
    world.run(MINUTE);
    assert_eq!(last_seen(&world), Some(end));
}

/// The phone was asleep when the computer said it, and reads it an hour later.
#[test]
fn a_restart_that_is_read_late_says_nothing_about_the_time_before() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let left = world.real();
    world.go_back();
    world.run(5 * SECOND);
    world.stop(true);
    world.restarts_as_a_whole(0, 0);
    world.run(HOUR);
    world.stop(false);
    world.go_front();
    world.run(3 * MINUTE);
    assert_eq!(last_seen(&world), Some(left));
}

/// A watch can be the first to say that the session is over. The report about the session itself comes a while later.
#[test]
fn the_first_word_of_the_end_counts() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let end = world.real();
    let (watch, _, _) = world.last_numbers();
    world.say_late(
        phone_core::Report::WatchEnded(watch, WatchEnd::SessionGone),
        0,
    );
    world.run(0);
    world.vanish(0, 5 * SECOND);
    world.run(MINUTE);
    assert_eq!(last_seen(&world), Some(end));
}

#[test]
fn an_end_that_is_found_after_an_hour_in_the_pocket_says_nothing_about_that_hour() {
    for told_first in ["the end", "the return"] {
        let mut world = at_rest(1);
        world.run(HOUR);
        let left = world.real();
        world.go_back();
        world.run(5 * SECOND);
        world.stop(true);
        if told_first == "the end" {
            world.vanish(0, 0);
            world.run(HOUR);
            world.stop(false);
            world.settle();
            world.go_front();
        } else {
            world.run(HOUR);
            world.stop(false);
            world.go_front();
            world.settle();
            world.vanish(0, 0);
        }
        world.run(MINUTE);
        assert_eq!(last_seen(&world), Some(left), "{told_first} comes first");
    }
}

/// The app looks into an old session for a moment and is put away again before it has found out that it's dead.
#[test]
fn a_short_look_after_an_hour_in_the_pocket_proves_nothing() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let left = world.real();
    world.go_back();
    world.run(5 * SECOND);
    world.stop(true);
    // The session is dead, and the phone will hear of it long after.
    world.vanish(0, 2 * HOUR);
    world.run(HOUR);
    world.stop(false);
    world.go_front();
    // Without the check that a return makes, which would find it at once.
    world.core().turn();
    world.go_back();
    world.run(MINUTE);
    world.go_front();
    world.run(MINUTE);
    assert_eq!(last_seen(&world), Some(left));
}

#[test]
fn a_session_that_the_app_ends_itself_lived_until_then() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let left = world.real();
    world.go_back();
    world.run(HOUR);
    world.vanish(0, 0);
    world.go_front();
    world.run(MINUTE);
    // Half a minute after it has left the front, the app closes everything.
    assert_eq!(last_seen(&world), Some(left + 30 * SECOND));
}

/// Android has stopped the app before it could close anything, and lets it go on an hour later without the person.
#[test]
fn a_session_that_is_closed_an_hour_too_late_proves_nothing() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let left = world.real();
    world.go_back();
    world.run(5 * SECOND);
    world.stop(true);
    world.run(HOUR);
    world.stop(false);
    world.run(MINUTE);
    world.vanish(0, 0);
    world.go_front();
    world.run(MINUTE);
    assert_eq!(last_seen(&world), Some(left));
}

#[test]
fn the_moment_outlasts_the_app() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let left = world.real();
    world.go_back();
    world.settle();
    world.end_core();
    world.vanish(0, 0);
    world.run(HOUR);
    world.go_front_unopened();
    world.open();
    world.settle();
    assert_eq!(last_seen(&world), Some(left));
}

/// Android has stopped the app before it has heard that it left the front, so it looks as if it had been in front all the
/// time. What waited is handled an hour later, and the computer was last heard before that hour.
#[test]
fn a_word_that_has_waited_for_an_hour_is_not_from_now() {
    for in_front in [true, false] {
        let mut world = at_rest(1);
        world.run(HOUR);
        let left = world.real();
        if !in_front {
            world.go_back();
        }
        world.settle();
        world.stop(true);
        // A last word is on its way, and then the computer is gone for good.
        world.change_truth(|truth| {
            truth.fonsos.values_mut().next().expect("one").words = Some("a last word".into());
        });
        world.run(SECOND);
        world.vanish(0, HOUR / 2);
        world.run(HOUR);
        world.stop(false);
        world.settle();
        world.go_front();
        world.run(MINUTE);
        let seen = last_seen(&world).expect("it was seen");
        // The loop is asked every 20 seconds, so nothing older than that is all that is known.
        assert!(seen <= left + SECOND, "{} too new", seen - left);
        assert!(seen >= left - 20 * SECOND, "{} too old", left - seen);
    }
}

/// The pages have the moment written with what they have heard, and mustn't write a newer one than they show.
#[test]
fn the_moment_on_the_storage_is_no_newer_than_the_one_on_the_page() {
    let mut world = at_rest(1);
    world.run(HOUR);
    let left = world.real();
    world.settle();
    world.stop(true);
    world.change_truth(|truth| {
        truth.fonsos.values_mut().next().expect("one").words = Some("a last word".into());
    });
    world.run(HOUR);
    world.stop(false);
    world.settle();
    // The process ends before it has heard that the app is in the back.
    world.end_core();
    world.vanish(0, 0);
    world.open();
    world.settle();
    let seen = last_seen(&world).expect("it was seen");
    assert!(seen <= left + SECOND, "{} too new", seen - left);
}
