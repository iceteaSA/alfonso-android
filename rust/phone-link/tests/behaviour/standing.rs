//! How a computer stands, as the person sees it.

use phone_link::{Action, Event, Millis, Refusal, Standing, Thing, WatchEnd};

use crate::links::{ONE, TWO};
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, OnWatch, World};

use Standing::{Answering, Connecting, Silent, Updating};

/// What the person was told about the first computer, and how long after `begun`.
fn told(world: &World, begun: Millis) -> Vec<(Millis, Standing)> {
    let told = world
        .told
        .iter()
        .filter(|(_, computer, _)| *computer == ONE);
    told.map(|(at, _, standing)| (at - begun, *standing))
        .collect()
}

#[test]
fn a_start_says_connecting_until_the_first_answer() {
    let mut world = World::new(1, 1);
    assert_eq!(world.standing(ONE), Connecting);
    world.front();
    let begun = world.now;
    world.forget_the_past();
    world.run(MINUTE);
    // A word takes 100 ms in one direction. The session takes three of them, the first reading and its answer two.
    assert_eq!(told(&world, begun), [(500, Answering)]);
}

#[test]
fn a_start_never_says_silent_before_ten_seconds_are_over() {
    let mut world = World::new(1, 1);
    world.vanish(ONE, 0);
    world.run(HOUR);
    world.front();
    let begun = world.now;
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(told(&world, begun), [(10 * SECOND, Silent)]);
    assert_eq!(world.wake_at(), None, "the library tries again by itself");
}

/// How long after `begun` the links were checked.
fn checks(world: &World, begun: Millis) -> Vec<Millis> {
    let checks = world
        .log
        .iter()
        .filter(|(_, action)| matches!(action, Action::Check(_)));
    checks.map(|(at, _)| at - begun).collect()
}

#[test]
fn neither_a_session_nor_an_answered_check_is_an_answer() {
    let mut world = World::new(1, 1);
    let mute = Conduct {
        watch: OnWatch::Hang,
        read: OnRead::Hang,
        ..GOOD
    };
    world.behave(ONE, mute);
    world.front();
    world.forget_the_past();
    world.run(HOUR);
    // It's there, so it isn't silent, but nobody knows what its Fonsos do.
    assert_eq!(world.told, []);
    assert_eq!(world.standing(ONE), Connecting);

    // An answered check ends the silence, and nothing more.
    world.vanish(ONE, 0);
    world.run(MINUTE);
    assert_eq!(world.standing(ONE), Silent);
    world.forget_the_past();
    world.come_back(ONE);
    let begun = world.now;
    world.run(MINUTE);
    // The session is there after 300 ms, and the first reading begins. The check goes there and back.
    assert_eq!(told(&world, begun), [(10_500, Connecting)]);
    world.behave(ONE, GOOD);
    world.run(3 * MINUTE);
    assert_eq!(world.standing(ONE), Answering);
}

#[test]
fn in_a_new_session_whose_services_say_nothing_the_page_is_old_after_ten_seconds() {
    let mut world = World::at_rest();
    let mute = Conduct {
        watch: OnWatch::Hang,
        read: OnRead::Hang,
        ..GOOD
    };
    world.behave(ONE, mute);
    world.break_session(ONE, 0);
    let begun = world.now;
    world.run(HOUR);
    assert_eq!(told(&world, begun), [(10_500, Connecting)]);

    // A change of the network never shows, also when the check is answered sooner than the first question.
    let mut world = World::at_rest();
    let slow = Conduct {
        read: OnRead::Answer(5 * SECOND),
        ..mute
    };
    world.behave(ONE, slow);
    world.change_network(0);
    world.run(2 * SECOND);
    assert_eq!(world.tally.checks, 1);
    world.run(MINUTE);
    assert_eq!(world.told, []);
}

#[test]
fn a_computer_whose_new_session_takes_nothing_in_is_silent_after_ten_seconds() {
    let mut world = World::at_rest();
    let stuck = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotSent),
        read: OnRead::Fail,
        ..GOOD
    };
    world.behave(ONE, stuck);
    world.break_session(ONE, 0);
    let begun = world.now;
    world.run(HOUR);
    // Nothing is ever open for long enough to be a question that could be checked.
    assert_eq!(told(&world, begun), [(10_300, Silent)]);
    assert_eq!(world.tally.checks, 0);
}

#[test]
fn a_session_that_dies_before_the_first_answer_is_silence() {
    let mut world = World::new(1, 1);
    world.front();
    let begun = world.now;
    world.forget_the_past();
    // The session is there, and nothing that was asked for in it arrives any more.
    world.run(300);
    world.vanish(ONE, HOUR);
    world.run(MINUTE);
    assert_eq!(told(&world, begun), [(10_300, Silent)]);
}

#[test]
fn a_hop_of_two_seconds_never_shows() {
    let mut world = World::at_rest();
    world.vanish(ONE, 0);
    world.run(2 * SECOND);
    world.come_back(ONE);
    world.run(MINUTE);
    world.change_network(2 * SECOND);
    world.run(MINUTE);
    assert_eq!(world.told, []);
}

#[test]
fn ten_seconds_without_a_session_are_silence() {
    let mut world = World::at_rest();
    world.vanish(ONE, 0);
    let begun = world.now;
    world.run(MINUTE);
    assert_eq!(told(&world, begun), [(10 * SECOND, Silent)]);
    world.come_back(ONE);
    world.run(MINUTE);
    assert_eq!(told(&world, begun)[1..], [(60_500, Answering)]);
}

#[test]
fn a_reading_that_is_open_for_ten_seconds_isnt_silence_and_the_link_is_checked() {
    let mut world = World::at_rest();
    let slow = Conduct {
        read: OnRead::Answer(15 * SECOND),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, slow);
    world.change(ONE, Thing::Names);
    let begun = world.now + 100;
    world.run(MINUTE);
    assert_eq!(world.told, []);
    assert_eq!(checks(&world, begun), [10 * SECOND]);
}

#[test]
fn a_long_answer_on_a_slow_network_is_read_once_and_the_computer_never_looks_silent() {
    let mut world = World::at_rest();
    let long = Conduct {
        arrives: 90 * SECOND,
        ..GOOD
    };
    // It isn't this one's fault either that it's asked just then.
    let slow = Conduct {
        read: OnRead::Answer(25 * SECOND),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, long);
    world.behave_for(ONE, Thing::Places, slow);
    world.change(ONE, Thing::Names);
    world.run(SECOND);
    world.change(ONE, Thing::Places);
    world.run(88 * SECOND);
    assert_eq!(world.open_readings(), [Thing::Names]);
    world.run(2 * SECOND);
    assert_eq!(world.behind(), []);
    assert_eq!(world.tally.readings[&Thing::Names], 1);
    assert_eq!(world.tally.readings[&Thing::Places], 1);
    assert_eq!(world.told, []);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_service_that_hangs_never_makes_its_computer_silent() {
    let mut world = World::at_rest();
    let hangs = Conduct {
        read: OnRead::Hang,
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, hangs);
    world.change(ONE, Thing::Names);
    world.run(HOUR);
    assert_eq!(world.told, []);
    let patience = world.log.iter().filter_map(|(_, action)| match action {
        Action::Read { patience, .. } => Some(patience / SECOND),
        _ => None,
    });
    let patience: Vec<Millis> = patience.collect();
    assert_eq!(patience[..6], [20, 40, 80, 160, 160, 160]);
}

#[test]
fn a_dead_connection_with_an_open_reading_is_silent_as_soon_as_the_check_has_said_so() {
    // The slowest check ends together with the reading. The next reading begins before the end of the session is told,
    // and doesn't start the ten seconds anew.
    for check_takes in [0, 1_500, 10 * SECOND] {
        let mut world = World::at_rest();
        world.check_takes = check_takes;
        world.change(ONE, Thing::Names);
        let begun = world.now + 100;
        world.run(100);
        world.vanish(ONE, HOUR);
        world.run(MINUTE);
        assert_eq!(checks(&world, begun)[0], 10 * SECOND);
        assert_eq!(told(&world, begun), [(10 * SECOND + check_takes, Silent)]);
    }
}

#[test]
fn a_session_that_ends_with_a_young_question_leaves_ten_seconds() {
    let mut world = World::at_rest();
    world.change(ONE, Thing::Names);
    let begun = world.now + 100;
    world.run(100);
    world.vanish(ONE, 9 * SECOND);
    world.run(MINUTE);
    assert_eq!(told(&world, begun), [(19 * SECOND, Silent)]);
}

#[test]
fn the_link_is_checked_every_ten_seconds_while_a_reading_is_open_and_never_otherwise() {
    let mut world = World::at_rest();
    let hangs = Conduct {
        read: OnRead::Hang,
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, hangs);
    world.change(ONE, Thing::Names);
    let begun = world.now + 100;
    world.run(5 * MINUTE);
    // The answer to a check takes 200 ms, and the next ten seconds begin with it.
    let expected: Vec<Millis> = (0..29).map(|nth| 10_000 + nth * 10_200).collect();
    assert_eq!(checks(&world, begun), expected);
    world.behave(ONE, GOOD);
    world.run(3 * MINUTE);
    assert_eq!(world.open_readings(), []);
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(world.log, []);

    // They don't wait for the answer to the last one. Here the first one comes after 34 seconds. So does that of the
    // reading, which is too late, and the second reading gets one.
    world.delay(ONE, 17 * SECOND);
    world.change(ONE, Thing::Names);
    let begun = world.now + 17 * SECOND;
    world.run(MINUTE);
    assert_eq!(checks(&world, begun), [10_000, 20_000, 30_000, 40_000]);
}

#[test]
fn an_open_reading_wakes_nobody_in_the_back() {
    let mut world = World::at_rest();
    let hangs = Conduct {
        read: OnRead::Hang,
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, hangs);
    world.change(ONE, Thing::Names);
    world.run(SECOND);
    world.back();
    let closes = world.now + 30 * SECOND;
    for _ in 0..29 {
        assert_eq!(world.wake_at(), Some(closes));
        world.run(SECOND);
    }
    assert_eq!(world.tally.checks, 0);
    // The return checks the link, and the next check comes ten seconds after its answer.
    world.front();
    let begun = world.now;
    world.run(11 * SECOND);
    assert_eq!(checks(&world, begun), [0, 10_200]);
    assert_eq!(world.told, []);
}

#[test]
fn the_question_that_has_waited_longest_decides() {
    let mut world = World::at_rest();
    let read = |read| Conduct { read, ..GOOD };
    world.behave_for(ONE, Thing::Names, read(OnRead::Hang));
    world.behave_for(ONE, Thing::Places, read(OnRead::Fail));
    world.change(ONE, Thing::Names);
    world.change(ONE, Thing::Places);
    let begun = world.now + 100;
    world.run(SECOND);
    // This one is tried again after two seconds, and isn't answered then either.
    world.behave_for(ONE, Thing::Places, read(OnRead::Hang));
    world.run(15 * SECOND);
    assert_eq!(checks(&world, begun), [10 * SECOND]);
}

#[test]
fn a_slow_reading_isnt_silence_while_other_things_arrive() {
    let mut world = World::at_rest();
    let hangs = Conduct {
        read: OnRead::Hang,
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, hangs);
    world.change(ONE, Thing::Names);
    for _ in 0..10 {
        world.run(9 * SECOND);
        world.change(ONE, Thing::Fleet);
    }
    assert_eq!(world.told, []);
    assert_eq!(world.tally.checks, 0, "it's clear that it's there");
}

#[test]
fn an_answer_with_an_error_is_an_answer() {
    let mut world = World::new(1, 1);
    let refuses = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        read: OnRead::Refuse(Refusal::NotAllowed),
        ..GOOD
    };
    world.behave(ONE, refuses);
    world.front();
    world.run(HOUR);
    assert_eq!(world.standing(ONE), Answering);
}

#[test]
fn what_never_left_the_phone_is_no_answer() {
    let mut world = World::new(1, 1);
    let stuck = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotSent),
        read: OnRead::Fail,
        ..GOOD
    };
    world.behave(ONE, stuck);
    world.front();
    world.run(HOUR);
    assert_eq!(world.standing(ONE), Silent);
}

#[test]
fn a_busy_word_from_yesterday_is_never_shown_as_todays() {
    let mut world = World::at_rest();
    world.back();
    world.run(24 * HOUR);
    world.front();
    let begun = world.now;
    assert_eq!(told(&world, begun), [(0, Connecting)]);
    world.run(MINUTE);
    assert_eq!(told(&world, begun)[1..], [(500, Answering)]);

    // Everything older than five minutes is from yesterday.
    world.back();
    world.run(5 * MINUTE + 1);
    world.forget_the_past();
    world.front();
    assert_eq!(world.standing(ONE), Connecting);
}

#[test]
fn after_a_short_absence_the_page_stays_as_it_was() {
    let mut world = World::at_rest();
    world.back();
    world.run(5 * MINUTE);
    world.front();
    world.run(MINUTE);
    assert_eq!(world.told, []);

    // Also when the computer has gone meanwhile. It gets its ten seconds.
    world.back();
    world.run(MINUTE);
    world.vanish(ONE, 0);
    world.front();
    let begun = world.now;
    world.run(MINUTE);
    assert_eq!(told(&world, begun), [(10 * SECOND, Silent)]);
}

#[test]
fn a_silent_computer_is_still_silent_after_a_short_absence() {
    let mut world = World::at_rest();
    world.vanish(ONE, 0);
    world.run(MINUTE);
    world.forget_the_past();
    world.back();
    world.run(MINUTE);
    world.front();
    world.run(MINUTE);
    assert_eq!(world.told, []);
}

#[test]
fn a_moment_without_a_network_between_two_networks_is_not_told() {
    let mut world = World::new(2, 1);
    world.front();
    world.run(MINUTE);
    world.forget_the_past();
    world.lose_network();
    world.run(SECOND - 1);
    world.change_network(0);
    world.run(MINUTE);
    assert_eq!(world.offline_told, []);
    assert_eq!(world.told, []);
}

#[test]
fn a_network_that_is_gone_is_told_after_a_second() {
    let mut world = World::new(2, 1);
    world.front();
    world.run(MINUTE);
    world.forget_the_past();
    world.lose_network();
    world.run(SECOND - 1);
    assert_eq!(world.offline_told, []);
    world.run(1);
    assert_eq!(world.offline_told, [true]);
}

#[test]
fn without_a_network_every_computer_becomes_silent_and_gets_ten_new_seconds_afterwards() {
    let mut world = World::new(2, 1);
    world.front();
    world.run(MINUTE);
    world.forget_the_past();
    let begun = world.now;
    world.lose_network();
    world.lose_network();
    world.run(HOUR);
    assert_eq!(world.offline_told, [true], "it's told once");
    assert_eq!(world.wake_at(), None);
    let silent = [ONE, TWO].map(|computer| (begun + 10 * SECOND, computer, Silent));
    assert_eq!(world.told, silent);

    world.forget_the_past();
    world.vanish(TWO, 0);
    let begun = world.now;
    world.change_network(0);
    assert_eq!(world.offline_told, [false]);
    let connecting = [ONE, TWO].map(|computer| (begun, computer, Connecting));
    assert_eq!(world.told, connecting);
    world.run(MINUTE);
    assert_eq!(world.standing(ONE), Answering);
    let last = world.told.last();
    assert_eq!(last, Some(&(begun + 10 * SECOND, TWO, Silent)));
}

#[test]
fn a_computer_that_answers_has_ten_seconds_again_when_the_network_is_back() {
    let mut world = World::at_rest();
    world.lose_network();
    world.run(9 * SECOND);
    world.delay(ONE, SECOND);
    world.change_network(0);
    world.run(MINUTE);
    assert_eq!(world.told, []);
}

#[test]
fn a_service_that_is_back_within_two_seconds_never_shows() {
    let mut world = World::at_rest();
    for thing in [Thing::Names, Thing::Fleet, Thing::Questions] {
        world.end_watch(ONE, thing, WatchEnd::Restarted);
        world.run(MINUTE);
    }
    assert_eq!(world.told, []);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_service_that_is_being_updated_shows_until_it_works_again() {
    let mut world = World::at_rest();
    let away = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        read: OnRead::Refuse(Refusal::Updating),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Places, away);
    world.end_watch(ONE, Thing::Places, WatchEnd::Restarted);
    let begun = world.now + 100;
    world.run(20 * SECOND);
    assert_eq!(told(&world, begun), [(2 * SECOND, Updating)]);
    world.behave(ONE, GOOD);
    world.run(MINUTE);
    assert_eq!(world.standing(ONE), Answering);
    assert_eq!(world.told.len(), 2, "it doesn't flicker");
    assert_eq!(world.wake_at(), None);
}

/// It takes hours. So nobody reads that it's an update, which would be over in two minutes, and it isn't asked in vain every few seconds.
#[test]
fn a_computer_that_is_being_brought_back_is_asked_with_the_longest_pause() {
    let mut world = World::at_rest();
    let away = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        read: OnRead::Refuse(Refusal::Restoring),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Places, away);
    world.end_watch(ONE, Thing::Places, WatchEnd::NotNow);
    world.change(ONE, Thing::Places);
    world.run(MINUTE);
    world.forget_the_past();
    world.run(3 * HOUR);
    assert!(world.told.is_empty(), "{:?}", world.told);
    assert_eq!(world.standing(ONE), Answering);
    let readings = world.tally.readings.get(&Thing::Places).copied();
    // Each 27 to 30 seconds, and the way there and back.
    let expected = 3 * 120..=3 * 134;
    assert!(
        readings.is_some_and(|count| expected.contains(&count)),
        "{readings:?}"
    );

    // Already the first pause is the longest one.
    let mut world = World::at_rest();
    world.behave_for(ONE, Thing::Places, away);
    world.end_watch(ONE, Thing::Places, WatchEnd::NotNow);
    world.change(ONE, Thing::Places);
    // The first reading in place of the watch comes after half a minute, and the one after it could come within a second.
    world.run(50 * SECOND);
    let readings = world.tally.readings.get(&Thing::Places).copied();
    assert_eq!(readings, Some(1));
}

#[test]
fn an_update_ends_with_the_first_notice() {
    let mut world = World::at_rest();
    let away = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        read: OnRead::Refuse(Refusal::Updating),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Fleet, away);
    world.end_watch(ONE, Thing::Fleet, WatchEnd::Restarted);
    world.change(ONE, Thing::Fleet);
    world.run(10 * SECOND);
    world.behave(ONE, GOOD);
    world.forget_the_past();
    world.run(30 * SECOND);
    let opened = world.log[0].0;
    // One way there and one back.
    assert_eq!(told(&world, opened), [(200, Answering)]);
}

#[test]
fn an_update_an_hour_later_is_another_one() {
    let mut world = World::at_rest();
    let away = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        read: OnRead::Refuse(Refusal::Updating),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Fleet, away);
    world.end_watch(ONE, Thing::Fleet, WatchEnd::Restarted);
    world.run(5 * MINUTE);
    assert_eq!(world.standing(ONE), Answering);
    world.back();
    world.run(HOUR);
    world.front();
    world.run(10 * SECOND);
    assert_eq!(world.standing(ONE), Updating);
}

#[test]
fn an_update_ends_when_the_new_watch_stands_although_nothing_has_changed() {
    let mut world = World::at_rest();
    let away = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Questions, away);
    world.end_watch(ONE, Thing::Questions, WatchEnd::Restarted);
    world.run(6 * SECOND);
    world.behave(ONE, GOOD);
    world.run(30 * SECOND);
    let standings: Vec<Standing> = world.told.iter().map(|(.., standing)| *standing).collect();
    assert_eq!(standings, [Updating, Answering]);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_computer_that_starts_anew_for_an_update_never_looks_silent_in_between() {
    let mut world = World::at_rest();
    let away = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Questions, away);
    world.end_watch(ONE, Thing::Questions, WatchEnd::Restarted);
    world.run(3 * SECOND);
    world.vanish(ONE, 0);
    world.run(MINUTE);
    world.behave(ONE, GOOD);
    // So far away that its new watches stand for a while before the first word comes back.
    world.delay(ONE, 3 * SECOND);
    world.come_back(ONE);
    world.run(MINUTE);
    let standings: Vec<Standing> = world.told.iter().map(|(.., standing)| *standing).collect();
    assert_eq!(standings, [Updating, Answering]);
}

#[test]
fn an_update_shows_for_two_minutes_at_most_and_covers_a_lost_session() {
    let mut world = World::at_rest();
    let refuses = Conduct {
        read: OnRead::Refuse(Refusal::Updating),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, refuses);
    world.change(ONE, Thing::Names);
    let begun = world.now + 300;
    world.run(10 * SECOND);
    world.vanish(ONE, 0);
    world.run(HOUR);
    let expected = [(2 * SECOND, Updating), (2 * MINUTE, Silent)];
    assert_eq!(told(&world, begun), expected);
}

#[test]
fn a_restart_that_is_over_within_two_seconds_never_shows() {
    let mut world = World::at_rest();
    for _ in 0..5 {
        world.restart(ONE, 0);
        world.run(SECOND);
        world.come_back(ONE);
        world.run(MINUTE);
    }
    assert_eq!(world.told, []);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_computer_that_restarts_is_updating_until_its_first_answer() {
    // The announcement comes sooner than the end of the session, or later.
    for seed in 0..8 {
        let mut world = World::new(1, seed);
        world.front();
        world.run(MINUTE);
        world.forget_the_past();
        world.restart(ONE, 0);
        let begun = world.now;
        world.run(40 * SECOND);
        world.come_back(ONE);
        world.run(MINUTE);
        // Three words for the session, one there with the first reading, and one back.
        let expected = [(2 * SECOND, Updating), (40_500, Answering)];
        assert_eq!(told(&world, begun), expected);
        assert_eq!(world.wake_at(), None);
    }
}

#[test]
fn a_computer_that_never_comes_back_from_a_restart_is_silent_after_two_minutes() {
    let mut world = World::at_rest();
    world.restart(ONE, 0);
    let begun = world.now;
    world.run(HOUR);
    let expected = [(2 * SECOND, Updating), (2 * MINUTE, Silent)];
    assert_eq!(told(&world, begun), expected);
    assert_eq!(world.wake_at(), None);

    // The same when it's gone again before it has said anything in its new session.
    let mut world = World::at_rest();
    world.restart(ONE, 0);
    let begun = world.now;
    world.run(SECOND);
    world.come_back(ONE);
    world.run(300);
    world.vanish(ONE, HOUR);
    world.run(HOUR);
    assert_eq!(told(&world, begun), expected);

    // When the computer is back and its services aren't, it isn't silent. But they get no more than the two minutes.
    let mute = Conduct {
        watch: OnWatch::Hang,
        read: OnRead::Hang,
        ..GOOD
    };
    let mut world = World::at_rest();
    world.behave(ONE, mute);
    world.restart(ONE, 0);
    let begun = world.now;
    world.run(SECOND);
    world.come_back(ONE);
    world.run(HOUR);
    let expected = [(2 * SECOND, Updating), (2 * MINUTE, Connecting)];
    assert_eq!(told(&world, begun), expected);
}

/// The computer still finishes what it has begun.
#[test]
fn what_comes_between_the_announcement_and_the_restart_doesnt_end_it() {
    let mut world = World::at_rest();
    world.announce_restart(ONE, 0);
    let begun = world.now;
    for _ in 0..5 {
        world.run(SECOND);
        world.change(ONE, Thing::Names);
    }
    world.vanish(ONE, SECOND);
    world.run(MINUTE);
    assert_eq!(told(&world, begun), [(2 * SECOND, Updating)]);
}

#[test]
fn a_computer_that_refuses_after_its_restart_has_answered() {
    let mut world = World::at_rest();
    let warming = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        read: OnRead::Refuse(Refusal::Updating),
        ..GOOD
    };
    world.restart(ONE, 0);
    world.behave(ONE, warming);
    let begun = world.now;
    world.run(20 * SECOND);
    world.come_back(ONE);
    world.run(10 * SECOND);
    let answered = 20_500;
    let expected = [
        (2 * SECOND, Updating),
        (answered, Answering),
        // Now it's the services that say so.
        (answered + 2 * SECOND, Updating),
    ];
    assert_eq!(told(&world, begun), expected);
}

#[test]
fn two_restarts_without_a_word_in_between_are_one() {
    let mut world = World::at_rest();
    let mute = Conduct {
        watch: OnWatch::Hang,
        read: OnRead::Hang,
        ..GOOD
    };
    world.behave(ONE, mute);
    world.restart(ONE, 0);
    let begun = world.now;
    for _ in 0..2 {
        world.run(30 * SECOND);
        world.come_back(ONE);
        world.run(SECOND);
        world.restart(ONE, 0);
    }
    world.run(HOUR);
    let expected = [(2 * SECOND, Updating), (2 * MINUTE, Silent)];
    assert_eq!(told(&world, begun), expected);

    // One that comes later is a new one.
    world.come_back(ONE);
    world.run(SECOND);
    world.restart(ONE, 0);
    world.run(3 * SECOND);
    assert_eq!(world.standing(ONE), Updating);
}

#[test]
fn a_restart_goes_on_while_nobody_looks_and_wakes_nobody() {
    let mut world = World::at_rest();
    world.restart(ONE, 0);
    let begun = world.now;
    world.run(SECOND);
    world.back();
    world.run(30 * SECOND);
    assert_eq!(world.links(), 0);
    assert_eq!(world.wake_at(), None);
    world.run(19 * SECOND);
    world.front();
    world.run(HOUR);
    let expected = [(2 * SECOND, Updating), (2 * MINUTE, Silent)];
    assert_eq!(told(&world, begun), expected);

    // The two minutes were over before the person returned. Then the computer has ten seconds to answer, as after any
    // other return.
    let mut world = World::at_rest();
    world.restart(ONE, 0);
    world.back();
    world.run(3 * MINUTE);
    world.forget_the_past();
    let begun = world.now;
    world.front();
    world.run(MINUTE);
    let expected = [(0, Answering), (10 * SECOND, Silent)];
    assert_eq!(told(&world, begun), expected);
}

#[test]
fn a_restart_of_a_computer_that_is_needed_in_the_back_wakes_nobody_either() {
    let mut world = World::at_rest();
    world.back_with(vec![ONE]);
    world.run(MINUTE);
    world.restart(ONE, 0);
    world.run(SECOND);
    assert_eq!(world.links(), 1);
    assert_eq!(world.wake_at(), None);
    world.run(20 * SECOND);
    assert_eq!(world.told, []);
    world.front();
    assert_eq!(world.standing(ONE), Updating);
}

#[test]
fn a_computer_that_refuses_the_phone_for_good_isnt_updating() {
    let mut world = World::at_rest();
    world.announce_restart(ONE, 0);
    world.run(3 * SECOND);
    assert_eq!(world.standing(ONE), Updating);
    world.refuse_for_good(ONE);
    world.run(HOUR);
    assert_eq!(world.standing(ONE), Standing::Refused);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_question_of_somebody_else_has_the_link_checked_until_something_comes() {
    let mut world = World::at_rest();
    let begun = world.now;
    world.tell(Event::Waits(ONE));
    world.run(5 * SECOND);
    // It has waited for ten seconds already, so the link is checked at once. The answer to that ends the wait.
    assert_eq!(checks(&world, begun), [0]);
    world.run(MINUTE);
    assert_eq!(checks(&world, begun), [0]);

    // A computer that is gone is silent as soon as the check has said so, and not ten seconds later.
    world.vanish(ONE, HOUR);
    let begun = world.now;
    world.forget_the_past();
    world.tell(Event::Waits(ONE));
    world.run(MINUTE);
    assert_eq!(told(&world, begun), [(world.check_takes, Silent)]);
    // A late word of the last session changes nothing.
    world.tell(Event::Heard(ONE));
    assert_eq!(world.standing(ONE), Silent);
}
