//! The keys that a computer signs its alerts with: read once in each session, and only when an alert could be shown.

use phone_link::{Action, FonsoNumber, Rank, Refusal, Thing, Wanted};

use crate::links::ONE;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, World};

const KEYS: Thing = Thing::SenderKeys;

/// How often they were read since the last look.
fn readings(world: &mut World) -> u32 {
    let readings = world.tally.readings.get(&KEYS).copied();
    world.forget_the_past();
    readings.unwrap_or(0)
}

fn with_alerts() -> World {
    let mut world = World::new(1, 1);
    world.may_alert(true);
    world.front();
    world.run(MINUTE);
    world
}

fn refuses(refusal: Refusal) -> Conduct {
    Conduct {
        read: OnRead::Refuse(refusal),
        ..GOOD
    }
}

#[test]
fn everything_else_goes_first() {
    let mut world = World::at_rest();
    world.back();
    world.may_alert(true);
    let slow = Conduct {
        read: OnRead::Answer(8 * SECOND),
        ..GOOD
    };
    world.behave(ONE, slow);
    let next = |fonso| Wanted {
        computer: ONE,
        thing: Thing::NextBoard(FonsoNumber(fonso)),
        rank: Rank::Rest,
    };
    // They are owed for longer than the boards, and still come behind them.
    world.show((1..=4).map(next).collect());
    world.front();
    world.run(MINUTE);
    let read = world.log.iter().filter_map(|(_, action)| match action {
        Action::Read { thing, .. } => Some(*thing),
        _ => None,
    });
    let read: Vec<Thing> = read.collect();
    assert_eq!((read.len(), read[4]), (5, KEYS), "{read:?}");
}

#[test]
fn they_are_read_once_in_each_session() {
    let mut world = with_alerts();
    assert_eq!(readings(&mut world), 1);
    world.run(24 * HOUR);
    assert_eq!(readings(&mut world), 0);
    assert_eq!(world.wake_at(), None);
    world.break_session(ONE, 0);
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 1);
    // The same session lives on through a short absence.
    world.back();
    world.run(10 * SECOND);
    world.front();
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 0);
}

#[test]
fn without_notifications_they_are_never_read_and_with_them_at_once() {
    let mut world = World::at_rest();
    world.break_session(ONE, 0);
    world.run(HOUR);
    assert_eq!(readings(&mut world), 0);
    assert_eq!(world.wake_at(), None, "nothing waits for it either");
    world.may_alert(true);
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 1);
    // The person switches them off and on again. The keys are still those of this session.
    world.may_alert(false);
    world.run(MINUTE);
    world.may_alert(true);
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 0);
}

#[test]
fn a_reading_for_nobody_is_given_up_and_still_owed() {
    let mut world = World::at_rest();
    let slow = Conduct {
        read: OnRead::Answer(5 * SECOND),
        ..GOOD
    };
    world.behave_for(ONE, KEYS, slow);
    world.may_alert(true);
    assert_eq!(world.open_readings(), [KEYS]);
    world.may_alert(false);
    assert_eq!(world.open_readings(), []);
    world.run(MINUTE);
    world.may_alert(true);
    world.run(MINUTE);
    assert_eq!(world.behind(), []);
    assert_eq!(readings(&mut world), 2);
}

#[test]
fn in_the_back_none_begins_and_one_that_is_under_way_ends() {
    let mut world = World::at_rest();
    world.back();
    world.may_alert(true);
    world.run(20 * SECOND);
    assert_eq!(readings(&mut world), 0);
    world.front();
    assert_eq!(world.open_readings(), [KEYS]);
    world.back();
    assert_eq!(world.open_readings(), [KEYS]);
    world.run(SECOND);
    world.front();
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 1);
}

/// A computer whose link is kept in the back, for a file on its way, is asked for nothing there.
#[test]
fn a_kept_link_in_the_back_brings_no_keys() {
    let mut world = World::new(1, 1);
    world.may_alert(true);
    world.front();
    world.back_with(vec![ONE]);
    world.run(HOUR);
    assert_eq!(readings(&mut world), 0);
}

#[test]
fn a_refusal_ends_it_for_this_session() {
    for refusal in [Refusal::NotNow, Refusal::TooLarge, Refusal::NotAllowed] {
        let mut world = World::at_rest();
        world.behave_for(ONE, KEYS, refuses(refusal));
        world.may_alert(true);
        world.run(HOUR);
        world.has_other_keys(ONE);
        world.run(HOUR);
        assert_eq!(readings(&mut world), 1, "{refusal:?}");
        world.behave(ONE, GOOD);
        world.break_session(ONE, 0);
        world.run(MINUTE);
        assert_eq!(readings(&mut world), 1, "{refusal:?}");
    }
}

/// Nobody has said no: the service starts anew, the connection has swallowed the question, or the answer takes too long.
#[test]
fn without_an_answer_they_are_read_again() {
    for read in [
        OnRead::Refuse(Refusal::Updating),
        OnRead::Refuse(Refusal::Restoring),
        OnRead::Fail,
        OnRead::Hang,
    ] {
        let mut world = World::at_rest();
        world.behave_for(ONE, KEYS, Conduct { read, ..GOOD });
        world.may_alert(true);
        world.run(10 * SECOND);
        world.behave(ONE, GOOD);
        world.run(MINUTE);
        assert_eq!(world.behind(), [], "{read:?}");
        assert!(readings(&mut world) >= 2, "{read:?}");
    }
}

#[test]
fn after_a_refused_acknowledgement_they_are_read_once_more_and_not_in_a_circle() {
    let mut world = with_alerts();
    assert_eq!(readings(&mut world), 1);
    for expected in [1, 0, 0] {
        world.has_other_keys(ONE);
        world.run(MINUTE);
        assert_eq!(readings(&mut world), expected);
    }
    world.break_session(ONE, 0);
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 1);
    world.has_other_keys(ONE);
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 1, "the next session has its own");
}

/// The caller hears of the refusal of an earlier session before the first reading of this one has begun.
#[test]
fn a_reading_that_hasnt_begun_is_enough() {
    let mut world = World::at_rest();
    world.back();
    world.may_alert(true);
    world.has_other_keys(ONE);
    world.front();
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 1);
    world.has_other_keys(ONE);
    world.run(MINUTE);
    assert_eq!(readings(&mut world), 1, "it wasn't used up");
}
