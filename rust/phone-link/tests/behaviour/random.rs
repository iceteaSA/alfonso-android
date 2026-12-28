//! Everything at once: random worlds, with the rules of [`World`] looked at after every event.

use std::sync::atomic::{AtomicU64, Ordering};

use phone_link::{ComputerId, FonsoNumber, Refusal, RoomNumber, Thing, WatchEnd};

use crate::support::{HOUR, MINUTE, Random, SECOND, cases};
use crate::world::{ALWAYS, Conduct, GOOD, OnRead, OnWatch, World, board, on_screen};

const ENDS: [WatchEnd; 6] = [
    WatchEnd::Restarted,
    WatchEnd::Moved,
    WatchEnd::NotNow,
    WatchEnd::TooLarge,
    WatchEnd::NotAllowed,
    WatchEnd::NotSent,
];

const REFUSALS: [Refusal; 6] = [
    Refusal::Updating,
    Refusal::Restoring,
    Refusal::TooLarge,
    Refusal::NotAllowed,
    Refusal::NotUnderstood,
    Refusal::NotNow,
];

fn any_thing(random: &mut Random) -> Thing {
    match random.below(10) {
        0..6 if random.once_in(8) => Thing::SenderKeys,
        0..6 => ALWAYS[random.below(7)],
        6..8 => Thing::Room(RoomNumber(random.below(3) as u32)),
        8 if random.once_in(2) => Thing::NextBoard(FonsoNumber(random.below(5) as u32)),
        9 if random.once_in(3) => Thing::Permissions,
        _ => board(random.below(5) as u32),
    }
}

fn any_conduct(random: &mut Random) -> Conduct {
    let end = random.one_of(&ENDS);
    Conduct {
        watch: match random.below(6) {
            0 | 1 => OnWatch::Serve,
            2 => OnWatch::Refuse(end),
            3 => OnWatch::EndAfter(0, end),
            4 => OnWatch::EndAfter(random.between(0, 2 * MINUTE), end),
            _ => OnWatch::Hang,
        },
        read: match random.below(6) {
            0 | 1 => OnRead::Answer(random.between(0, 3 * SECOND)),
            2 => OnRead::Answer(random.between(0, 40 * SECOND)),
            3 => OnRead::Refuse(random.one_of(&REFUSALS)),
            4 => OnRead::Fail,
            _ => OnRead::Hang,
        },
        garbled: random.once_in(4),
        pages: match random.below(16) {
            // It never comes to an end.
            0 => u32::MAX,
            _ => 1 + random.below(3) as u32,
        },
        arrives: match random.below(6) {
            0 => random.between(1, 100 * SECOND),
            _ => 0,
        },
    }
}

/// One thing that happens in the world or that the person does.
fn anything(world: &mut World) {
    let paired = world.paired().to_vec();
    if world.is_stopped() {
        // Only the world goes on, or the app does.
        if world.random.once_in(3) {
            let waiting = world.waiting_in_the_inbox() + 2;
            let front = world.random.below(waiting);
            let timer = world.random.below(waiting);
            let returns = !world.random.once_in(4);
            return world.go_on(returns.then_some(front), timer);
        }
    } else {
        match world.random.below(12) {
            0 | 1 => return world.front(),
            2 => return world.back(),
            3 => {
                let keep = paired.first().copied().into_iter().collect();
                return world.back_with(keep);
            }
            4 => {
                world.back();
                let time = world.random.between(0, 35 * SECOND);
                world.run(time);
                return world.stop();
            }
            5 | 6 => {
                let count = world.random.below(6);
                let list = (0..count).map(|_| {
                    let computer = ComputerId(1 + world.random.below(3) as u32);
                    on_screen(computer, any_thing(&mut world.random))
                });
                let list = list.collect();
                return world.show(list);
            }
            8 => {
                let computer = ComputerId(1 + world.random.below(3) as u32);
                if world.random.once_in(2) {
                    world.knows_no_names(computer);
                } else if paired.contains(&computer) {
                    world.learns_names(computer);
                }
                return;
            }
            9 if !world.is_signed_in() || world.random.once_in(6) => {
                let signed_in = !world.is_signed_in();
                return world.sign_in(signed_in);
            }
            10 => {
                let alerts = !world.random.once_in(3);
                return world.may_alert(alerts);
            }
            7 if world.random.once_in(8) => {
                let count = world.random.below(4) as u32;
                return world.pair((1..=count).map(ComputerId).collect());
            }
            _ => {}
        }
    }
    let Some(computer) = (!paired.is_empty()).then(|| world.random.one_of(&paired)) else {
        return;
    };
    if !world.is_stopped() && world.random.once_in(40) {
        return world.connect_anew(computer);
    }
    let thing = any_thing(&mut world.random);
    let known_after = world.random.between(0, 2 * SECOND);
    match world.random.below(16) {
        0..5 => world.change(computer, thing),
        5 => {
            let conduct = any_conduct(&mut world.random);
            world.behave(computer, conduct);
        }
        6 | 7 => {
            let conduct = any_conduct(&mut world.random);
            world.behave_for(computer, thing, conduct);
        }
        8 => world.behave(computer, GOOD),
        // While the app is stopped, nobody is there to say it.
        9 if !world.is_stopped() && world.random.once_in(3) => world.has_other_keys(computer),
        9 if world.random.once_in(2) => world.restart(computer, known_after),
        9 => world.vanish(computer, known_after),
        10 => world.come_back(computer),
        11 => world.break_session(computer, known_after),
        12 if world.has_network() => world.lose_network(),
        12 | 13 => world.change_network(known_after),
        14 => {
            let end = world.random.one_of(&ENDS);
            world.end_watch(computer, thing, end);
        }
        _ => {
            let delay = world.random.between(1, 3 * SECOND);
            world.delay(computer, delay);
            if world.random.once_in(4) {
                world.offer(computer);
            }
            if world.random.once_in(20) && !world.is_stopped() {
                world.refuse_for_good(computer);
            }
        }
    }
}

fn any_time(random: &mut Random) -> i64 {
    match random.below(20) {
        0..6 => 0,
        6..12 => random.between(0, SECOND),
        12..16 => random.between(0, 20 * SECOND),
        16..19 => random.between(0, 3 * MINUTE),
        _ => random.between(0, 3 * HOUR),
    }
}

#[test]
fn whatever_happens_the_rules_hold_and_a_world_that_is_well_comes_to_rest() {
    let handled = AtomicU64::new(0);
    let begun = std::time::Instant::now();
    cases("whatever_happens", 200, |case| {
        let mut world = World::new(1 + (case % 3) as u32, case);
        world.check_takes = world.random.between(0, 10 * SECOND);
        for _ in 0..100 {
            anything(&mut world);
            let time = any_time(&mut world.random);
            world.run(time);
            // Only what comes after the last change helps to understand a failure.
            world.log.clear();
        }

        world.is_well();
        // A word that a computer had sent before can still say that something doesn't work.
        world.run(3 * SECOND);
        // A computer that has kept the phone waiting again and again may have lost the last readings, too. Only the
        // longest patience ends the wait for them, and they keep their places in the queue until then. It doesn't run
        // while the long answers arrive that were already on their way.
        let well = world.now;
        let latest = world.arriving_until().unwrap_or(well) + 160 * SECOND;
        while world.open_since().is_some_and(|asked| asked < well) {
            world.run(SECOND);
            assert!(world.now <= latest, "it waits too long");
        }
        // A minute, and the time for the last answers.
        world.run(MINUTE + SECOND);
        assert_eq!(
            world.behind(),
            [],
            "not up to date after a minute: {}",
            world.story()
        );
        // This page is read as long as somebody looks at it.
        world.leave_the_permissions();
        // A page that was left just now is still open, and a service that was updated has to stand for a moment.
        world.run(15 * SECOND);
        assert_eq!(world.wake_at(), None, "it waits: {}", world.story());
        world.log.clear();
        world.run(5 * HOUR);
        assert_eq!(world.log, [], "something happens at rest");
        handled.fetch_add(world.handled, Ordering::Relaxed);
    });
    println!("{} events in {:?}", handled.into_inner(), begun.elapsed());
}
