//! The person answers, allows, posts and taps in a world in which anything can happen, and the app is ended at any point.

use std::collections::BTreeMap;
use std::sync::Mutex;

use phone_core::NotRun;

use crate::agree::{any_time, anything};
use crate::changing::Manner;
use crate::support::{MINUTE, Random, SECOND, cases};
use crate::talks::the_person_is_in_a_room;
use crate::world::{World, member_of};

pub fn any_manner(random: &mut Random) -> Manner {
    match random.below(12) {
        0 => Manner::DoesNotRun(NotRun::NoConnection),
        1 => Manner::DoesNotRun(random.one_of(&[NotRun::Updating, NotRun::Restoring])),
        2 => Manner::DoesNotRun(NotRun::NotReady),
        3 => Manner::DoesNotRun(NotRun::NotOffered),
        4 => Manner::DoesNotRun(NotRun::TooLarge),
        5 => Manner::Vanishes,
        6 | 7 => Manner::LosesTheAnswer,
        8 => Manner::Refuses("store_busy"),
        9 => Manner::Slow(random.between(0, 15 * SECOND)),
        10 => Manner::Late(random.between(0, 15 * SECOND)),
        _ => Manner::FindsOut,
    }
}

/// One thing that happens, most often one that the person does.
fn something(world: &mut World) {
    if world.is_stopped() || world.random.once_in(3) {
        return anything(world);
    }
    if world.truth.notes && world.random.once_in(5) {
        return world.somebody_else_writes();
    }
    match world.random.below(15) {
        12 | 13 => world.asks_for_a_signature(),
        14 => world.meddles_with_a_guard(),
        0 => {
            let at = world.random.below(world.computers.len());
            if world.random.once_in(3) {
                world.manners.remove(&at);
            } else {
                let manner = any_manner(&mut world.random);
                world.manners.insert(at, manner);
            }
        }
        1 if world.random.once_in(3) => world.looks_get_lost ^= true,
        1 => {
            // A Fonso opens an answered question again.
            let ids: Vec<String> = world.truth.asked.ended.keys().cloned().collect();
            if !ids.is_empty() {
                let id = ids[world.random.below(ids.len())].clone();
                world.truth.reopen(&id);
                world.tell_truth();
            }
        }
        2 => {
            // The app ends in the middle of whatever it has to do.
            let steps = world.random.below(8);
            world.half_settle(steps);
            world.end_core();
            world.go_front_unopened();
            world.open();
            let steps = world.random.below(8);
            world.half_settle(steps);
        }
        3 | 4 => the_person_is_in_a_room(world),
        _ => world.does_something(),
    }
}

/// Everything works again, and after a while the computers have recorded what the app has promised, and nothing twice.
pub fn ends_well(world: &mut World) {
    world.clock.takes_back_the_stop();
    world.the_guards_are_well();
    world.is_well();
    world.join(member_of(0..world.computers.len()));
    world.run(4 * MINUTE);
    world.check_pages();
    // What nobody has answered is no question of the world being well. The person answers now, or never.
    world.show(phone_core::View::Home);
    world.run(4 * MINUTE);
    world.check_what_was_done();
    // An open room stays at its computer although another one may have come further.
    world.change_truth(crate::truth::Truth::rooms_come_together);
    for room in 0..4 {
        let room = format!("rm_{room}");
        world.show_room(&room);
        world.run(30 * SECOND);
        world.check_room();
    }
}

#[test]
fn whatever_happens_nothing_is_done_twice_nothing_is_lost_and_no_page_says_otherwise() {
    // What the computers have done, and how often.
    let seen = Mutex::new(BTreeMap::<&'static str, u32>::new());
    cases("whatever_happens_nothing_is_done_twice", 120, |case| {
        let mut world = World::new(1 + (case % 2) as usize, case);
        let computers = world.computers.len();
        world.change_truth(|truth| {
            truth.moves_take_time = true;
            for at in 0..4 {
                let id = truth.hire(at % computers);
                truth.ask(&id);
                let card = truth.file_card(at % computers, &id, None);
                let key = (at % computers, card);
                truth.cards.get_mut(&key).expect("it's there").needs_check = at % 2 == 0;
            }
        });
        world.open();
        world.run(5 * SECOND);
        for _ in 0..120 {
            something(&mut world);
            let span = any_time(&mut world.random).min(3 * MINUTE);
            world.run(span);
        }
        ends_well(&mut world);
        let mut seen = seen.lock().expect("nobody panics with it");
        for (_, operation) in &world.truth.guards.calls {
            *seen.entry(operation).or_insert(0) += 1;
        }
        for (_, operation, params) in &world.truth.asked.done {
            let is_checked = params.get("userPresence").is_some();
            let what = if params.get("grantListSignature").is_some() {
                "one signature for several things"
            } else if params.get("signature_b64url").is_some() && *operation == "consent.answer" {
                "a signed yes for the card alone"
            } else if is_checked {
                "a yes behind a check"
            } else {
                operation
            };
            *seen.entry(what).or_insert(0) += 1;
        }
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    // A world in which nothing ever succeeds would prove nothing.
    for what in [
        "ask.persist_answer",
        "ask.request_clarification",
        "ask.resolve_user_ask_checked",
        "ask.keep_for_later",
        "consent.answer",
        "a yes behind a check",
        "callosum.consent_key_register",
        "secret.phone_keys_register",
        "dnd.set",
        "notice.unmute",
        "rooms.create",
        "rooms.post",
        "rooms.signal",
        "rooms.mark_read",
        "notice.read",
        "session.stop",
    ] {
        assert!(seen.contains_key(what), "{what} never ran");
    }
}

/// The same with documents, on which the person writes most of the time.
#[test]
fn whatever_happens_each_note_arrives_once_and_none_is_lost() {
    let seen = Mutex::new((0, BTreeMap::<&'static str, u32>::new()));
    cases("whatever_happens_each_note", 80, |case| {
        let mut world = World::new(1 + (case % 2) as usize, case);
        let computers = world.computers.len();
        world.change_truth(|truth| {
            truth.notes = true;
            for at in 0..3 {
                let id = truth.hire(at % computers);
                truth.ask(&id);
            }
        });
        world.open();
        world.run(5 * SECOND);
        for _ in 0..200 {
            if world.is_stopped() || world.random.once_in(2) {
                something(&mut world);
            } else {
                world.goes_on_with_the_notes();
            }
            let span = any_time(&mut world.random).min(3 * MINUTE);
            world.run(span);
        }
        for paper in world.truth.papers.values_mut() {
            paper.service.is_moving = false;
        }
        ends_well(&mut world);
        let looked_for = world.check_what_was_written();
        let mut seen = seen.lock().expect("nobody panics with it");
        seen.0 += looked_for;
        for (_, operation, params) in &world.truth.asked.done {
            let what = match *operation {
                "review.create" | "review.round" => operation,
                "ask.persist_answer" if params.get("reviewRound").is_some() => "with an answer",
                _ => continue,
            };
            *seen.1.entry(what).or_insert(0) += 1;
        }
    });
    let (looked_for, seen) = seen.into_inner().expect("nobody panics with it");
    println!("{looked_for} notes, {seen:?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    assert!(looked_for > 100, "{looked_for}");
    for what in ["review.create", "review.round", "with an answer"] {
        assert!(seen.contains_key(what), "{what} never ran");
    }
}
