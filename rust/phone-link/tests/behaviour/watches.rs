//! How a watch ends, and what comes next. And hints, which only say that something has to be read.

use phone_link::{Action, Millis, Refusal, RefusalDetail, Thing, WatchEnd};

use crate::links::ONE;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, OnWatch, World};

fn watch(watch: OnWatch) -> Conduct {
    Conduct { watch, ..GOOD }
}

fn read(read: OnRead) -> Conduct {
    Conduct { read, ..GOOD }
}

/// How often a thing was watched and read since the last look.
fn asked(world: &mut World, thing: Thing) -> (u32, u32) {
    let count = |of: &std::collections::BTreeMap<Thing, u32>| of.get(&thing).copied().unwrap_or(0);
    let asked = (count(&world.tally.watches), count(&world.tally.readings));
    world.forget_the_past();
    asked
}

/// Whether each watch of a thing that was opened since the last look began from nothing.
fn from_nothing(world: &World, of: Thing) -> Vec<bool> {
    let opened = world.log.iter().filter_map(|(_, action)| match action {
        Action::OpenWatch {
            thing,
            from_nothing,
            ..
        } if *thing == of => Some(*from_nothing),
        _ => None,
    });
    opened.collect()
}

/// Every word that a computer says, line by line.
#[test]
fn the_words_of_the_computers_have_their_meaning() {
    use {Refusal as R, WatchEnd as W};
    let ends = [
        ("module_restarted", W::Restarted),
        ("rotating", W::Moved),
        ("draining", W::Moved),
        ("not_exposed", W::NotAllowed),
        ("revoked", W::NotAllowed),
        ("lagged", W::NotNow),
        ("completed", W::NotNow),
        // The service has ended it with an error. If there is a code in the body, that is asked instead.
        ("module_error", W::NotNow),
        ("reply_too_large", W::TooLarge),
        ("watch_capacity", W::NotNow),
        ("a word of tomorrow", W::NotNow),
        ("", W::NotNow),
    ];
    for (word, end) in ends {
        assert_eq!(W::from_word(word), end, "{word}");
    }

    // With the same codes a watch or a call is refused.
    let refusals = [
        ("fed_not_exposed", R::NotAllowed, W::NotAllowed),
        ("fed_unknown_module", R::NotAllowed, W::NotAllowed),
        ("fed_subscription_unsupported", R::NotAllowed, W::NotAllowed),
        ("fed_bad_call", R::NotAllowed, W::NotAllowed),
        ("fed_mutability_stale", R::NotAllowed, W::NotAllowed),
        ("fed_body_too_large", R::TooLarge, W::TooLarge),
        ("reply_too_large", R::TooLarge, W::TooLarge),
        ("fed_target_unavailable", R::NotNow, W::NotNow),
        ("fed_not_ready", R::NotNow, W::NotNow),
        ("fed_busy", R::NotNow, W::NotNow),
        ("fed_subscription_limit", R::NotNow, W::NotNow),
        ("fed_a_word_of_tomorrow", R::NotNow, W::NotNow),
        // The answer of a service in its own words.
        ("unknown_agent", R::NotNow, W::NotNow),
        ("", R::NotNow, W::NotNow),
    ];
    for (code, call, watch) in refusals {
        assert_eq!(R::from_word(code, RefusalDetail::default()), call, "{code}");
        assert_eq!(W::from_refusal(code), watch, "{code}");
    }

    // Only a call that is refused comes with details, and only with this code do they matter.
    let details = [
        (Some("module_reloading"), None, R::Updating),
        (Some("module_warming"), None, R::Updating),
        (
            Some("module_warming"),
            Some("declared_not_ready"),
            R::Updating,
        ),
        (
            Some("module_warming"),
            Some("required_capability_unprovided"),
            R::NotNow,
        ),
        (Some("target_unavailable"), None, R::NotNow),
        // A computer that is being brought back from a backup says so in one word, and only that word counts.
        (Some("target_unavailable"), Some("restoring"), R::Restoring),
        (None, Some("restoring"), R::Restoring),
        (Some("target_unavailable"), Some("a_later_one"), R::NotNow),
        (Some("module_timeout"), None, R::NotNow),
        (Some("a word of tomorrow"), None, R::NotNow),
    ];
    for (host_refusal, host_reason, refusal) in details {
        let detail = RefusalDetail {
            host_refusal,
            host_reason,
        };
        let code = "fed_target_unavailable";
        assert_eq!(R::from_word(code, detail), refusal, "{detail:?}");
        assert_eq!(R::from_word("fed_busy", detail), R::NotNow, "{detail:?}");
    }
}

#[test]
fn after_a_lost_session_the_watch_goes_on_in_the_next_one_where_it_stopped() {
    let mut world = World::at_rest();
    world.vanish(ONE, 0);
    world.run(MINUTE);
    assert_eq!(asked(&mut world, Thing::Questions), (0, 0));
    world.come_back(ONE);
    world.run(MINUTE);
    assert_eq!(asked(&mut world, Thing::Questions), (1, 0));
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_service_that_starts_anew_or_moves_is_watched_again_at_once() {
    for end in [WatchEnd::Restarted, WatchEnd::Moved] {
        let mut world = World::at_rest();
        world.end_watch(ONE, Thing::Questions, end);
        world.run(100);
        assert_eq!(asked(&mut world, Thing::Questions), (1, 0), "{end:?}");
    }
}

#[test]
fn for_any_other_word_the_watch_rests_twice_as_long_each_time_up_to_a_minute() {
    for end in [WatchEnd::NotNow, WatchEnd::NotSent] {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Fleet, watch(OnWatch::Refuse(end)));
        world.end_watch(ONE, Thing::Fleet, end);
        // On the way to the phone.
        world.run(100);
        let mut rests = Vec::new();
        for _ in 0..9 {
            let begun = world.now;
            while asked(&mut world, Thing::Fleet).0 == 0 {
                world.run(10);
            }
            rests.push(world.now - begun);
            world.run(200);
        }
        for (rest, seconds) in rests.iter().zip([1, 2, 4, 8, 16, 32, 60, 60, 60]) {
            let least = seconds * SECOND * 9 / 10;
            let most = (seconds * SECOND * 11 / 10).min(MINUTE) + 10;
            assert!((least..=most).contains(rest), "{end:?}: {rests:?}");
        }
        let different: std::collections::BTreeSet<&Millis> = rests.iter().collect();
        assert!(different.len() > 6, "chance has no part in {rests:?}");
    }
}

#[test]
fn a_thing_that_is_too_large_is_only_read_until_the_next_session() {
    let mut world = World::at_rest();
    world.end_watch(ONE, Thing::Questions, WatchEnd::TooLarge);
    world.run(HOUR);
    let (watches, readings) = asked(&mut world, Thing::Questions);
    assert_eq!(watches, 0);
    assert!((118..=121).contains(&readings), "{readings}");

    // Neither the person nor a new network makes it smaller.
    world.back();
    world.run(SECOND);
    world.front();
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Questions).0, 0);
    world.offer(ONE);
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Questions).0, 0);
    world.break_session(ONE, 0);
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Questions).0, 1);
}

#[test]
fn what_the_computer_doesnt_offer_isnt_asked_for_until_it_offers_something_else() {
    let mut world = World::at_rest();
    world.end_watch(ONE, Thing::Questions, WatchEnd::NotAllowed);
    world.run(HOUR);
    assert_eq!(asked(&mut world, Thing::Questions), (0, 0));
    assert_eq!(world.wake_at(), None);

    // A return within half a minute still costs one check.
    world.back();
    world.run(SECOND);
    world.front();
    world.run(SECOND);
    assert_eq!(world.tally.checks, 1);
    assert_eq!(asked(&mut world, Thing::Questions), (0, 0));

    world.offer(ONE);
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Questions), (1, 0));
    world.end_watch(ONE, Thing::Questions, WatchEnd::NotAllowed);
    world.run(SECOND);
    world.break_session(ONE, 0);
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Questions), (1, 0));
}

#[test]
fn a_watch_that_ends_early_twice_in_a_row_rests_whatever_it_says() {
    let mut world = World::at_rest();
    world.behave_for(
        ONE,
        Thing::Fleet,
        watch(OnWatch::EndAfter(10 * SECOND, WatchEnd::Restarted)),
    );
    world.end_watch(ONE, Thing::Fleet, WatchEnd::Restarted);
    // At once, because the first one had lasted.
    world.run(200);
    assert_eq!(asked(&mut world, Thing::Fleet).0, 1);
    // At once again after the first early end, and with a rest after the second.
    world.run(10 * SECOND + 200);
    assert_eq!(asked(&mut world, Thing::Fleet).0, 1);
    world.run(10 * SECOND + 200);
    assert_eq!(asked(&mut world, Thing::Fleet).0, 0);
    world.run(1_100);
    assert_eq!(asked(&mut world, Thing::Fleet).0, 1);
}

#[test]
fn a_watch_that_lasted_a_minute_sets_the_wait_back() {
    let mut world = World::at_rest();
    world.behave_for(ONE, Thing::Fleet, watch(OnWatch::Refuse(WatchEnd::NotNow)));
    world.end_watch(ONE, Thing::Fleet, WatchEnd::NotNow);
    world.run(5 * MINUTE);
    world.behave(ONE, GOOD);
    world.run(3 * MINUTE);
    world.end_watch(ONE, Thing::Fleet, WatchEnd::NotNow);
    world.run(100);
    world.forget_the_past();
    world.run(1_100);
    assert_eq!(asked(&mut world, Thing::Fleet).0, 1);
}

#[test]
fn the_person_a_new_network_and_a_new_session_end_every_rest_and_set_the_wait_back() {
    let changes: [fn(&mut World); 3] = [
        |world| {
            world.back();
            world.front();
        },
        |world| world.change_network(MINUTE),
        |world| world.break_session(ONE, 0),
    ];
    for change in changes {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Fleet, watch(OnWatch::Refuse(WatchEnd::NotNow)));
        world.end_watch(ONE, Thing::Fleet, WatchEnd::NotNow);
        world.run(10 * MINUTE);
        while asked(&mut world, Thing::Fleet).0 == 0 {
            world.run(10);
        }
        world.run(SECOND);
        change(&mut world);
        // At once, and then after one, two and four seconds.
        world.run(9 * SECOND);
        assert_eq!(asked(&mut world, Thing::Fleet).0, 4);
    }
}

#[test]
fn a_thing_whose_watch_rests_is_read_every_half_minute() {
    let mut world = World::at_rest();
    let bad = watch(OnWatch::Refuse(WatchEnd::NotNow));
    world.behave_for(ONE, Thing::Names, bad);
    world.end_watch(ONE, Thing::Names, WatchEnd::NotNow);
    for _ in 0..10 {
        world.run(20 * SECOND);
        world.change(ONE, Thing::Names);
        world.run(31 * SECOND);
        assert_eq!(world.behind(), []);
    }
}

#[test]
fn a_watch_that_has_lasted_leaves_a_thing_up_to_date_for_half_a_minute() {
    let mut world = World::at_rest();
    let bad = watch(OnWatch::Refuse(WatchEnd::NotNow));
    world.behave_for(ONE, Thing::Names, bad);
    world.end_watch(ONE, Thing::Names, WatchEnd::NotNow);
    world.run(30 * SECOND);
    assert_eq!(asked(&mut world, Thing::Names).1, 0);
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Names).1, 1);
}

#[test]
fn a_reading_that_was_cut_off_begins_again_as_soon_as_there_is_a_session() {
    let mut world = World::at_rest();
    world.change(ONE, Thing::Names);
    world.run(150);
    assert_eq!(asked(&mut world, Thing::Names), (0, 1));
    world.break_session(ONE, 0);
    world.run(400);
    assert_eq!(asked(&mut world, Thing::Names).1, 1);
}

#[test]
fn an_answer_sets_the_wait_after_failures_back() {
    let mut world = World::at_rest();
    let bad = read(OnRead::Fail);
    world.behave_for(ONE, Thing::Names, bad);
    world.change(ONE, Thing::Names);
    world.run(MINUTE);
    world.behave(ONE, GOOD);
    world.run(MINUTE);
    world.behave_for(ONE, Thing::Names, bad);
    world.change(ONE, Thing::Names);
    asked(&mut world, Thing::Names);
    world.run(3 * SECOND);
    assert_eq!(asked(&mut world, Thing::Names), (0, 2));
}

#[test]
fn a_thing_that_was_never_read_is_read_at_once_when_its_watch_is_refused() {
    let mut world = World::new(1, 1);
    let bad = watch(OnWatch::Refuse(WatchEnd::NotNow));
    world.behave_for(ONE, Thing::Questions, bad);
    world.front();
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Questions), (1, 1));
}

#[test]
fn the_first_hint_is_read_at_once_and_the_next_ones_share_a_reading() {
    let mut world = World::at_rest();
    for _ in 0..19 {
        world.change(ONE, Thing::Names);
        world.run(100);
    }
    assert_eq!(asked(&mut world, Thing::Names), (0, 1));
    world.run(10 * SECOND);
    assert_eq!(asked(&mut world, Thing::Names), (0, 1));
    assert_eq!(world.behind(), []);
}

#[test]
fn a_reading_doesnt_pay_for_a_hint_that_comes_while_it_is_under_way() {
    let mut world = World::at_rest();
    world.behave_for(ONE, Thing::Names, read(OnRead::Answer(5 * SECOND)));
    world.change(ONE, Thing::Names);
    world.run(3 * SECOND);
    // The answer has been made already, without this change.
    world.change(ONE, Thing::Names);
    world.run(3 * SECOND);
    assert_eq!(asked(&mut world, Thing::Names), (0, 2));
    world.run(5 * SECOND);
    assert_eq!(world.behind(), []);
    assert_eq!(asked(&mut world, Thing::Names), (0, 0));
}

#[test]
fn a_list_that_has_to_be_read_again_and_again_is_read_every_two_seconds_at_most() {
    let mut world = World::at_rest();
    world.behave_for(
        ONE,
        Thing::Questions,
        Conduct {
            garbled: true,
            ..GOOD
        },
    );
    world.change(ONE, Thing::Questions);
    world.run(500);
    world.change(ONE, Thing::Questions);
    world.run(1_000);
    assert_eq!(asked(&mut world, Thing::Questions), (0, 1));
    world.run(1_000);
    assert_eq!(asked(&mut world, Thing::Questions), (0, 1));
}

#[test]
fn a_notice_that_cant_be_read_leads_to_a_reading_and_three_of_them_close_the_watch() {
    let mut world = World::at_rest();
    let garbled = Conduct {
        garbled: true,
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, garbled);
    for _ in 0..2 {
        world.change(ONE, Thing::Names);
        world.run(10 * SECOND);
        assert_eq!(world.behind(), []);
        assert_eq!(asked(&mut world, Thing::Names), (0, 1));
        assert!(world.open_watches().contains(&Thing::Names));
    }
    world.change(ONE, Thing::Names);
    world.run(100);
    assert!(!world.open_watches().contains(&Thing::Names));
    world.run(200);
    assert_eq!(world.behind(), []);

    // Far apart they do no harm.
    let mut world = World::at_rest();
    world.behave_for(ONE, Thing::Names, garbled);
    for _ in 0..10 {
        world.change(ONE, Thing::Names);
        world.run(31 * SECOND);
    }
    assert_eq!(asked(&mut world, Thing::Names), (0, 10));
}

#[test]
fn while_the_fleet_is_watched_it_isnt_read_but_watched_again_from_nothing() {
    let mut world = World::at_rest();
    let garbled = Conduct {
        garbled: true,
        ..GOOD
    };
    world.behave_for(ONE, Thing::Fleet, garbled);
    world.change(ONE, Thing::Fleet);
    world.behave(ONE, GOOD);
    world.run(SECOND);
    assert_eq!(asked(&mut world, Thing::Fleet), (1, 0));
    assert_eq!(world.behind(), []);

    // The next one goes on where this one stopped.
    world.break_session(ONE, 0);
    world.run(MINUTE);
    assert_eq!(from_nothing(&world, Thing::Fleet), [false]);
    world.forget_the_past();

    // When the new watch begins with an unreadable notice, too, the next ones are opened after growing waits.
    world.behave_for(ONE, Thing::Fleet, garbled);
    world.change(ONE, Thing::Fleet);
    world.run(HOUR);
    let (watches, readings) = asked(&mut world, Thing::Fleet);
    assert!(watches < 70, "{watches}");
    // It's read during the waits, as any other thing.
    assert!((115..=185).contains(&readings), "{readings}");
}

#[test]
fn the_fleet_is_read_while_its_watch_rests_and_then_watched_from_nothing() {
    let mut world = World::at_rest();
    let bad = watch(OnWatch::Refuse(WatchEnd::NotNow));
    world.behave_for(ONE, Thing::Fleet, bad);
    world.end_watch(ONE, Thing::Fleet, WatchEnd::NotNow);
    for _ in 0..10 {
        world.run(20 * SECOND);
        world.change(ONE, Thing::Fleet);
        world.run(31 * SECOND);
        assert_eq!(world.behind(), []);
    }
    // The first ones went on where the last good watch had stopped. After the first reading none could.
    let opened = from_nothing(&world, Thing::Fleet);
    let first = opened.iter().position(|from_nothing| *from_nothing);
    let read = world.log.iter().position(|(_, action)| {
        matches!(
            action,
            Action::Read {
                thing: Thing::Fleet,
                ..
            }
        )
    });
    let before = world.log[..read.expect("it was read")].iter();
    let before = before.filter(|(_, action)| matches!(action, Action::OpenWatch { .. }));
    assert_eq!(first, Some(before.count()));
    assert!(opened[first.unwrap()..].iter().all(|it| *it), "{opened:?}");

    // As soon as a watch stands, it's enough.
    world.behave(ONE, GOOD);
    world.run(MINUTE);
    world.forget_the_past();
    world.change(ONE, Thing::Fleet);
    world.run(HOUR);
    assert_eq!(world.behind(), []);
    assert_eq!(asked(&mut world, Thing::Fleet), (0, 0));
    world.break_session(ONE, 0);
    world.run(MINUTE);
    assert_eq!(from_nothing(&world, Thing::Fleet), [false]);
}

#[test]
fn a_fleet_that_is_too_large_to_watch_is_read_until_the_next_session() {
    let mut world = World::at_rest();
    world.end_watch(ONE, Thing::Fleet, WatchEnd::TooLarge);
    world.run(HOUR);
    let (watches, readings) = asked(&mut world, Thing::Fleet);
    assert_eq!(watches, 0);
    assert!((118..=121).contains(&readings), "{readings}");
    world.break_session(ONE, 0);
    world.run(MINUTE);
    assert_eq!(from_nothing(&world, Thing::Fleet), [true]);
    assert_eq!(asked(&mut world, Thing::Fleet), (1, 0));
}

#[test]
fn what_the_computer_doesnt_offer_of_the_fleet_isnt_read_either() {
    let mut world = World::at_rest();
    world.end_watch(ONE, Thing::Fleet, WatchEnd::NotAllowed);
    world.run(HOUR);
    assert_eq!(asked(&mut world, Thing::Fleet), (0, 0));
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_slow_reading_of_the_fleet_goes_on_until_its_new_watch_says_something() {
    let slow = |watch| Conduct {
        watch,
        read: OnRead::Answer(5 * SECOND),
        ..GOOD
    };
    let mut world = World::new(1, 1);
    let bad = OnWatch::Refuse(WatchEnd::NotNow);
    world.behave_for(ONE, Thing::Fleet, slow(bad));
    world.front();
    // It has been asked for once, and the watch three times: at 300 ms, and one and three seconds after a refusal.
    world.run(5 * SECOND);
    assert_eq!(asked(&mut world, Thing::Fleet), (3, 1));
    world.run(SECOND);
    assert_eq!(world.behind(), []);

    // The next one is overtaken by the watch, which brings more than the answer that has been made already.
    world.run(24 * SECOND + 500);
    assert_eq!(world.open_readings(), [Thing::Fleet]);
    world.behave_for(ONE, Thing::Fleet, slow(OnWatch::Serve));
    world.change(ONE, Thing::Fleet);
    world.back();
    world.front();
    world.run(300);
    assert_eq!(world.open_readings(), []);
    assert_eq!(world.behind(), []);
    world.run(MINUTE);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_reading_that_failed_is_tried_again_while_the_watch_stands() {
    let refused = |refusal| read(OnRead::Refuse(refusal));
    for bad in [
        refused(Refusal::NotNow),
        refused(Refusal::Updating),
        read(OnRead::Fail),
    ] {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Places, bad);
        world.change(ONE, Thing::Places);
        // At first, and after about 2 (never closer than that), 2, 4, 8 and 16 seconds.
        world.run(29 * SECOND);
        let (watches, readings) = asked(&mut world, Thing::Places);
        assert_eq!(watches, 0);
        assert!((5..=6).contains(&readings), "{bad:?}: {readings}");
        world.behave(ONE, GOOD);
        world.run(31 * SECOND);
        assert_eq!(world.behind(), []);
        assert_eq!(world.wake_at(), None);
    }
}

#[test]
fn a_reading_that_is_refused_for_good_waits_for_a_change() {
    for (refusal, change) in [
        (Refusal::NotAllowed, World::offer as fn(&mut World, _)),
        (Refusal::TooLarge, |world, computer| {
            world.break_session(computer, 0);
        }),
    ] {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Places, read(OnRead::Refuse(refusal)));
        world.change(ONE, Thing::Places);
        world.run(HOUR);
        assert_eq!(asked(&mut world, Thing::Places), (0, 1));
        assert_eq!(world.wake_at(), None);
        world.behave(ONE, GOOD);
        change(&mut world, ONE);
        world.run(5 * SECOND);
        assert_eq!(world.behind(), []);
    }
}
