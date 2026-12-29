//! Messages to Fonsos, with photos and files, from the tap to the computer.

use std::collections::BTreeMap;
use std::sync::Mutex;

use phone_core::chat_outbox::{ComputerId, State, WaitsFor, Why};
use phone_core::{Away, Error, Kind, NotRun, OnMessage, Refusal, Report, View};

use crate::changing::Manner;
use crate::computer::Service;
use crate::support::{HOUR, MINUTE, Random, SECOND, cases};
use crate::truth::{Doing, key_of};
use crate::world::{Conduct, World};

const KIB: u64 = 1024;

/// The person has the app open and writes to so many Fonsos on the first computer.
pub fn writing(computers: usize, fonsos: usize, case: u64) -> World {
    writing_with(computers, fonsos, case, |_| {})
}

fn writing_with(
    computers: usize,
    fonsos: usize,
    case: u64,
    before: impl FnOnce(&mut World),
) -> World {
    let mut world = World::new(computers, case);
    before(&mut world);
    world.carries = Some(1024 * KIB);
    world.change_truth(|truth| {
        for _ in 0..fonsos {
            truth.hire(0);
        }
    });
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    for id in ids {
        world.writes_with(&id);
    }
    world.open();
    world.run(10 * SECOND);
    world
}

#[test]
fn server_wake_needs_both_service_words_and_only_queued_messages_have_an_age() {
    use phone_wire::services::{OCCIPITAL, PERSON_WROTE, PREFRONTAL, ServiceWords, WAKES_SLEEPING};

    for seed in 0..12 {
        let occipital = seed & 1 != 0;
        let prefrontal = seed & 2 != 0;
        let both = occipital && prefrontal;
        let mut words = ServiceWords::new();
        for (service, word, offered) in [
            (OCCIPITAL, WAKES_SLEEPING, occipital),
            (PREFRONTAL, PERSON_WROTE, prefrontal),
        ] {
            if offered {
                words.entry(service.into()).or_default().insert(word.into());
            }
        }
        let mut world = writing_with(1, 1, seed, |world| {
            world.truth.service_words.insert(0, words);
        });
        let key = (0, world.writer.fonsos[0].clone());
        world.change_truth(|truth| {
            truth.asked.asleep.insert(key.clone(), vec!["person"]);
        });
        world.run(SECOND);
        world.sends(0, "Now".into(), Vec::new());
        world.run(30 * SECOND);
        assert_eq!(world.writer.enqueue_handoffs.len(), 1, "seed {seed}");
        assert_eq!(
            world.writer.enqueue_handoffs[0].1, None,
            "immediate seed {seed}"
        );
        assert_eq!(
            world.writer.handoffs.contains(&"dnd.clear"),
            !both,
            "seed {seed}"
        );

        world.lose_network();
        world.run(SECOND);
        world.sends(0, "After a wait".into(), Vec::new());
        world.run(5 * SECOND);
        world.manners.insert(0, Manner::Vanishes);
        world.change_network(0);
        world.run(3 * SECOND);
        world.manners.clear();
        world.run(2 * MINUTE);
        let tries = &world.writer.enqueue_handoffs[1..];
        assert!(tries.len() >= 2, "queued seed {seed}: {tries:?}");
        assert!(
            tries
                .iter()
                .all(|(id, age)| id == &tries[0].0 && age.is_some() == both),
            "seed {seed}: {tries:?}"
        );
        if both {
            assert!(tries[0].1.unwrap() >= 5 * SECOND, "seed {seed}: {tries:?}");
            assert!(
                tries.windows(2).all(|pair| pair[0].1 < pair[1].1),
                "seed {seed}: {tries:?}"
            );
            assert!(!world.writer.handoffs.contains(&"dnd.clear"), "seed {seed}");
        }
    }
}

/// The chats have shown everything that they have, and the phone has read them.
pub fn everybody_reads(world: &mut World) {
    for to in 0..world.writer.fonsos.len() {
        for _ in 0..100 {
            world.writer.views.goes_on(to, None);
        }
        world.reads_the_chat(to);
    }
    world.run(10 * SECOND);
}

fn any_manner(random: &mut Random) -> Manner {
    match random.below(9) {
        0 => Manner::DoesNotRun(NotRun::NoConnection),
        1 => Manner::DoesNotRun(random.one_of(&[NotRun::Updating, NotRun::Restoring])),
        2 => Manner::DoesNotRun(NotRun::NotReady),
        3 => Manner::Vanishes,
        4 | 5 => Manner::LosesTheAnswer,
        6 => Manner::Refuses("provider_unavailable"),
        7 => Manner::Slow(random.between(0, 15 * SECOND)),
        _ => Manner::Late(random.between(0, 15 * SECOND)),
    }
}

/// The app ends in the middle of whatever it has to do, and is opened again after a while.
pub fn ends_and_opens(world: &mut World) {
    let steps = world.random.below(10);
    world.half_settle(steps);
    let open: Vec<u64> = world.screens.open.keys().copied().collect();
    world.writer.given_again.extend(open);
    world.end_core();
    let away = match world.random.below(6) {
        0 => world.random.between(0, 30 * HOUR),
        1 | 2 => world.random.between(0, 2 * HOUR),
        _ => 0,
    };
    world.run(away);
    world.go_front_unopened();
    world.open();
    world.asks_a_new_core_about_the_sheet();
    let steps = world.random.below(10);
    world.half_settle(steps);
}

/// A Fonso that is at a computer begins to move, and one that is moving arrives: at a computer, now and then at one that the
/// phone isn't paired with, or in another program on the same computer.
pub fn moves(world: &mut World, to: usize) {
    let everywhere = world.computers.len() + usize::from(world.random.once_in(4));
    let (goal, switches) = (world.random.below(everywhere), world.random.once_in(2));
    let id = world.writer.fonsos[to].clone();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&id).expect("it stays");
        if !fonso.is_moving {
            fonso.is_moving = true;
            return;
        }
        fonso.is_moving = false;
        fonso.goes_to = None;
        fonso.epoch += 1;
        if switches {
            let is_opencode = fonso.harness == "opencode";
            fonso.harness = if is_opencode { "broca" } else { "opencode" };
        } else {
            fonso.at = goal;
        }
    });
    if !world.is_paired(world.truth.fonsos[&id].at) {
        world.saw("a chat at an unpaired computer");
    }
}

pub fn something(world: &mut World) {
    let computers = world.computers.len();
    let at = world.random.below(computers);
    let to = world.random.below(world.writer.fonsos.len());
    let known_after = world.random.between(0, 2 * SECOND);
    match world.random.below(40) {
        0..9 => world.writes_a_letter(to),
        9..14 => world.does_something_with_a_letter(),
        14 | 15 => world.makes_smaller(),
        16..19 => {
            let ends = world.random.once_in(4).then_some("runner_unavailable");
            world.writer.views.goes_on(to, ends);
        }
        19..22 => world.reads_the_chat(to),
        22..24 => {
            // Most often just when a piece is on its way, if there is one soon.
            let mut looks = if world.random.once_in(4) { 1 } else { 50 };
            let flies = |world: &World| {
                let mut flying = world.flying.values();
                flying.any(|its| its.at == at && !its.bytes.is_empty())
            };
            while looks > 0 && !flies(world) {
                world.run(100);
                looks -= 1;
            }
            if flies(world) && world.living_session(at).is_some() {
                world.saw("a break in the middle of a piece");
            }
            world.break_session(at, known_after);
        }
        24 => world.vanish(at, known_after),
        25 | 26 => world.come_back(at),
        27 if world.has_network() => world.lose_network(),
        27 | 28 => world.change_network(known_after),
        29 => {
            if world.random.once_in(2) {
                world.manners.remove(&at);
            } else {
                let manner = any_manner(&mut world.random);
                world.manners.insert(at, manner);
            }
        }
        30 | 31 => {
            moves(world, to);
            let id = world.writer.fonsos[to].clone();
            if world.truth.fonsos[&id].is_moving && world.random.once_in(5) {
                world.change_truth(|truth| {
                    let fonso = truth.fonsos.get_mut(&id).expect("it stays");
                    fonso.goes_to = Some((fonso.at + 1) % computers);
                });
                world.saw("a move lasting hours");
                let span = world.random.between(2 * HOUR, 10 * HOUR);
                world.run(span / 2);
                ends_and_opens(world);
                world.run(span - span / 2);
            }
        }
        32 => {
            let id = world.writer.fonsos[to].clone();
            let runs = world.random.once_in(2);
            let doing = if runs { Doing::Busy } else { Doing::NotRunning };
            world.change_truth(|truth| {
                truth.fonsos.get_mut(&id).expect("it stays").doing = doing;
            });
        }
        33 => {
            let is_full = world.random.once_in(2);
            world.core().storage_fails(is_full.then_some(Error::Full));
            if is_full {
                world.saw("a full phone");
            }
        }
        34 => world.writer.views.finds_out_late ^= true,
        35 => world.delay = world.random.between(1, 3 * SECOND),
        36 => world.go_back(),
        37 => world.go_front(),
        _ => ends_and_opens(world),
    }
}

/// Everything works again, the person lets all messages go, and the app is opened once more after this time.
pub fn ends_well(world: &mut World, closed: phone_core::Millis) {
    world.writer.views.finds_out_late = false;
    let fonsos = world.writer.fonsos.clone();
    world.change_truth(|truth| {
        for id in &fonsos {
            let fonso = truth.fonsos.get_mut(id).expect("it stays");
            fonso.is_moving = false;
            fonso.goes_to = None;
            fonso.doing = Doing::Busy;
            if fonso.at != 0 {
                fonso.at = 0;
                fonso.epoch += 1;
            }
        }
    });
    world.core().storage_fails(None);
    world.is_well();
    for _ in 0..5 {
        for _ in 0..24 {
            world.run(10 * SECOND);
            while !world.screens.smaller.is_empty() {
                world.makes_smaller();
            }
        }
        everybody_reads(world);
    }
    // What was copied and never told goes at the next start, when it's older than an hour.
    world.end_core();
    world.run(closed);
    world.go_front_unopened();
    world.open();
    world.run(2 * MINUTE);
    everybody_reads(world);
    // That the words and files of a message aren't needed any more waits so long for another write.
    world.run(6 * MINUTE);
    world.check_the_letters();
}

#[test]
fn whatever_happens_each_message_arrives_once_with_its_files_or_stays_with_the_person() {
    let seen = Mutex::new(BTreeMap::<String, u32>::new());
    cases("whatever_happens_each_message_arrives_once", 60, |case| {
        let mut world = writing(2, 2, case);
        for _ in 0..120 {
            something(&mut world);
            let span = match world.random.below(6) {
                0 => 0,
                1..4 => world.random.between(0, 5 * SECOND),
                4 => world.random.between(0, MINUTE),
                _ => world.random.between(0, 10 * MINUTE),
            };
            world.run(span);
        }
        ends_well(&mut world, 2 * HOUR);
        let mut seen = seen.lock().expect("nobody panics with it");
        for (what, count) in &world.writer.seen {
            *seen.entry(what.clone()).or_default() += count;
        }
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    // A world in which none of this happens would prove nothing.
    for what in [
        "arrived without files",
        "arrived with files",
        "arrived with paths",
        "files without words",
        "a break in the middle of a piece",
        "a full phone",
        "a smaller photo",
        "a chat somewhere else",
        "a chat at an unpaired computer",
        "a move lasting hours",
        "session_moving",
        "session_on_other_machine",
        "media_unsupported",
        "stopped: MayHaveArrived",
    ] {
        assert!(seen.contains_key(what), "{what} never came up");
    }
}

/// Nothing of the computer answers for hours. The message says what it waits for, also after a start of the app, and goes out once.
#[test]
fn a_message_waits_until_its_computer_is_back_from_a_backup() {
    let mut world = writing(1, 1, 7);
    let is_brought_back = |world: &mut World| {
        world
            .manners
            .insert(0, Manner::DoesNotRun(NotRun::Restoring));
        for service in [Service::Fleet, Service::Questions, Service::Board] {
            world.behave(0, service, Conduct::RefusesReadings(Refusal::Restoring));
        }
    };
    let waits_for = |world: &mut World| {
        let pending = world.unarrived();
        let [one] = &pending[..] else {
            panic!("{pending:?}")
        };
        match &one.message.state {
            State::Waiting { what, .. } => what.clone(),
            other => panic!("{other:?}"),
        }
    };
    let studio = || ComputerId::new(key_of(0));
    is_brought_back(&mut world);
    let message = world.sends(0, "Hello".into(), Vec::new());
    for hour in 0..3 {
        world.run(HOUR);
        assert_eq!(waits_for(&mut world), WaitsFor::Restore(studio()), "{hour}");
        if hour == 1 {
            world.end_core();
            world.go_front_unopened();
            world.open();
        }
    }
    assert!(world.writer.views.arrived.is_empty());

    // The same refusal without that word is a service that isn't there, whatever it was a moment ago.
    world
        .manners
        .insert(0, Manner::DoesNotRun(NotRun::NotReady));
    world.run(3 * MINUTE);
    assert_eq!(waits_for(&mut world), WaitsFor::Service(studio()));

    world.is_well();
    world.run(5 * MINUTE);
    let arrived = &world.writer.views.arrived;
    assert_eq!(arrived.len(), 1);
    assert_eq!(arrived[0].id, message.as_str());
}

#[test]
fn a_message_waits_for_a_move_even_when_the_phone_restarts_offline() {
    let mut world = writing(2, 1, 1);
    let id = world.writer.fonsos[0].clone();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&id).expect("it stays");
        fonso.is_moving = true;
        fonso.goes_to = Some(1);
    });
    world.run(MINUTE);
    let message = world.sends(0, "Hello".into(), Vec::new());
    let waits_for = |world: &mut World, what| {
        let pending = world.unarrived();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].message.id, message);
        assert!(
            matches!(&pending[0].message.state, State::Waiting { what: its, .. } if *its == what),
            "{pending:?}"
        );
        assert!(world.writer.views.arrived.is_empty());
    };

    world.run(3 * HOUR);
    waits_for(&mut world, WaitsFor::Move);
    world.lose_network();
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.run(2 * HOUR);
    waits_for(&mut world, WaitsFor::Place);

    world.change_network(0);
    world.run(2 * HOUR);
    waits_for(&mut world, WaitsFor::Move);
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.run(3 * HOUR);
    waits_for(&mut world, WaitsFor::Move);

    world.change_truth(|truth| {
        truth.fonsos.get_mut(&id).expect("it stays").is_moving = false;
        truth.arrives(&id, 1);
    });
    world.run(MINUTE);
    let pending = world.unarrived();
    assert_eq!(pending.len(), 1);
    let taken = &pending[0].message;
    assert_eq!(taken.id, message);
    assert!(matches!(taken.state, State::Taken { .. }), "{taken:?}");
    assert_eq!(taken.went_to.as_ref().unwrap().computer.as_str(), key_of(1));
    let arrived = &world.writer.views.arrived;
    assert_eq!(arrived.len(), 1);
    assert_eq!(arrived[0].id, message.as_str());
}

#[test]
fn a_phone_refused_live_stops_the_message_but_keeps_its_id_for_a_retry() {
    let mut world = writing(1, 1, 1);
    world
        .manners
        .insert(0, Manner::DoesNotRun(NotRun::NotReady));
    let message = world.sends(0, "Hello".into(), Vec::new());
    world.run(10 * SECOND);
    assert!(matches!(
        world.unarrived()[0].message.state,
        State::Waiting { .. }
    ));
    let link = world.last_numbers_of_links().unwrap();
    world.refuses_phone.insert(0, Away::RemovedByComputer);
    world.report(Report::LinkAway(link, Some(Away::RemovedByComputer)));
    world.break_session(0, 0);
    world.run(SECOND);
    let pending = world.unarrived();
    assert!(
        matches!(
            pending[0].message.state,
            State::Stopped {
                why: Why::NotPaired,
                ..
            }
        ),
        "{pending:?}"
    );
    world.refuses_phone.clear();
    world.manners.clear();
    world.change_network(0);
    world.run(10 * SECOND);
    assert!(world.writer.views.arrived.is_empty());
    world.does_with_own(&message, OnMessage::SendAgain);
    world.run(MINUTE);
    assert_eq!(world.writer.views.arrived.len(), 1);
    assert_eq!(world.writer.views.arrived[0].id, message.as_str());
}

#[test]
fn a_phone_refused_at_the_handshake_stops_the_message_that_waited_offline() {
    let mut world = writing(1, 1, 1);
    world.lose_network();
    let message = world.sends(0, "Hello".into(), Vec::new());
    world.run(10 * SECOND);
    assert!(matches!(
        world.unarrived()[0].message.state,
        State::Waiting { .. }
    ));
    world.refuses_phone.insert(0, Away::NotPaired);
    world.change_network(0);
    world.run(10 * SECOND);
    let pending = world.unarrived();
    assert_eq!(pending[0].message.id, message);
    assert!(
        matches!(
            pending[0].message.state,
            State::Stopped {
                why: Why::NotPaired,
                ..
            }
        ),
        "{pending:?}"
    );
}

#[test]
fn a_phone_refused_after_a_start_still_says_the_message_may_have_arrived() {
    let mut world = writing(1, 1, 1);
    world.manners.insert(0, Manner::LosesTheAnswer);
    let message = world.sends(0, "Hello".into(), Vec::new());
    world.run(3 * SECOND);
    assert!(!world.writer.enqueue_handoffs.is_empty());
    world.end_core();
    world.refuses_phone.insert(0, Away::RemovedByComputer);
    world.go_front_unopened();
    world.open();
    world.run(10 * SECOND);
    let pending = world.unarrived();
    assert_eq!(pending[0].message.id, message);
    assert!(
        matches!(
            pending[0].message.state,
            State::Stopped {
                why: Why::MayHaveArrived,
                ..
            }
        ),
        "{pending:?}"
    );
}

#[test]
fn a_photo_without_words_wakes_a_sleeping_fonso_before_it_is_sent() {
    let mut world = writing(1, 1, 1);
    let id = world.writer.fonsos[0].clone();
    let key = (0, id.clone());
    world.change_truth(|truth| {
        truth.asked.asleep.insert(key.clone(), vec!["person"]);
    });
    let photo = world.attaches(0, 5 * KIB, true);
    world.run(SECOND);
    world.sends(0, String::new(), vec![photo]);
    world.run(30 * SECOND);
    assert_eq!(world.writer.views.arrived.len(), 1);
    assert_eq!(
        world.writer.handoffs,
        ["dnd.clear", "session.enqueue_user_message"]
    );
    assert!(world.truth.asked.asleep[&key].is_empty());
    let clears: Vec<_> = world
        .truth
        .asked
        .done
        .iter()
        .filter(|(_, op, _)| *op == "dnd.clear")
        .collect();
    assert_eq!(clears.len(), 1);
    assert_eq!(
        clears[0].2["scope"],
        serde_json::json!({"kind": "agent_move", "agent_id": id})
    );
}

#[test]
fn a_message_wakes_a_fonso_that_sleeps_for_a_restart() {
    let mut world = writing(1, 1, 1);
    let key = (0, world.writer.fonsos[0].clone());
    world.change_truth(|truth| {
        truth
            .asked
            .asleep
            .insert(key.clone(), vec!["restart", "move"]);
    });
    world.run(SECOND);
    world.sends(0, "Hello".into(), Vec::new());
    world.run(30 * SECOND);
    assert_eq!(world.writer.views.arrived.len(), 1);
    assert_eq!(world.truth.asked.asleep[&key], ["move"]);
}

#[test]
fn a_message_wakes_only_once_even_when_its_answer_is_lost_and_the_core_restarts() {
    let mut world = writing(1, 1, 1);
    let key = (0, world.writer.fonsos[0].clone());
    world.change_truth(|truth| {
        truth.asked.asleep.insert(key.clone(), vec!["person"]);
    });
    world.run(SECOND);
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.sends(0, "Hello".into(), Vec::new());
    world.run(3 * SECOND);
    assert_eq!(world.tally.operations.get("dnd.clear"), Some(&1));
    world.end_core();
    world.go_front_unopened();
    world.manners.clear();
    world.open();
    world.run(MINUTE);
    assert_eq!(world.tally.operations.get("dnd.clear"), Some(&1));
    assert_eq!(world.writer.views.arrived.len(), 1);
    assert!(world.truth.asked.asleep[&key].is_empty());
}

#[test]
fn a_message_wakes_on_an_explicit_send_again() {
    let (mut world, fonsos) = crate::chats::talking(1, 1, 1);
    let fonso = &fonsos[0];
    let key = (0, fonso.clone());
    world.in_the_chat(fonso, |chat| chat.sends.refuses_next = true);
    world.says(fonso);
    world.run(30 * SECOND);
    let message = world.core().messages_of(&fonso.as_str().into())[0]
        .message
        .clone();
    assert!(message.offers.send_again);
    assert_eq!(world.tally.operations.get("dnd.clear"), None);

    world.change_truth(|truth| {
        truth.asked.asleep.insert(key.clone(), vec!["person"]);
    });
    world.run(SECOND);
    world.does_with_own(&message.id, OnMessage::SendAgain);
    world.run(30 * SECOND);
    assert_eq!(
        world.writer.handoffs,
        [
            "session.enqueue_user_message",
            "dnd.clear",
            "session.enqueue_user_message"
        ]
    );
    assert!(world.truth.asked.asleep[&key].is_empty());
}

#[test]
fn a_message_wake_does_not_override_a_newer_sleep_tap() {
    use phone_core::phone_changes::{SetDnd, Tap, Whom};
    let mut world = writing(1, 1, 1);
    let key = (0, world.writer.fonsos[0].clone());
    world.change_truth(|truth| {
        truth.asked.asleep.insert(key.clone(), vec!["person"]);
    });
    world.run(SECOND);
    world.lose_network();
    world.run(SECOND);
    world.sends(0, "Hello".into(), Vec::new());
    world.run(SECOND);
    let whom = Whom::Asleep(key.1.clone());
    world.command_at(0, Kind::Tap(Tap::SetDnd(SetDnd { whom, until: None })));
    world.run(SECOND);
    assert!(world.writer.handoffs.is_empty());
    world.change_network(0);
    world.run(MINUTE);
    assert_eq!(world.writer.views.arrived.len(), 1);
    assert_eq!(world.tally.operations.get("dnd.clear"), None);
    assert_eq!(world.truth.asked.asleep[&key], ["person"]);
}

#[test]
fn a_message_wake_failure_only_shows_while_the_list_says_the_person_holds_it() {
    let (mut world, fonsos) = crate::chats::talking(1, 1, 1);
    let key = (0, fonsos[0].clone());
    world.change_truth(|truth| {
        truth.asked.asleep.insert(key.clone(), vec!["person"]);
        truth.asked.refuse_wake = true;
    });
    world.opens_the_chat(&key.1);
    world.run(SECOND);
    world.says(&key.1);
    world.run(30 * SECOND);
    let still = |world: &World| world.screens.chat.as_ref().unwrap().facts.still_asleep;
    assert_eq!(world.speaker.arrived.len(), 1);
    assert!(still(&world));
    world.change_truth(|truth| {
        truth.asked.asleep.insert(key.clone(), Vec::new());
    });
    world.run(5 * SECOND);
    assert!(!still(&world));
}

#[test]
fn a_message_wake_matches_the_world_even_if_a_clear_fails_or_sleep_is_set_again() {
    cases("a_message_wake_matches_the_world", 24, |case| {
        let mut world = writing(1, 1, case);
        let key = (0, world.writer.fonsos[0].clone());
        let fails = world.random.once_in(4);
        let sleeps_again = world.random.once_in(3);
        let from_restart = world.random.once_in(2);
        let claim = if from_restart { "restart" } else { "person" };
        world.change_truth(|truth| {
            truth.asked.asleep.insert(key.clone(), vec![claim]);
            truth.asked.refuse_wake = fails;
        });
        world.delay = world.random.between(20, SECOND);
        world.run(5 * SECOND);
        let copies = world.random.below(3) + 1;
        for nth in 0..copies {
            world.sends(0, format!("Message {nth}"), Vec::new());
            world.run(10 * SECOND);
        }
        assert_eq!(world.writer.views.arrived.len(), copies);
        assert_eq!(world.truth.asked.asleep[&key].is_empty(), !fails);
        if sleeps_again {
            world.change_truth(|truth| {
                truth.asked.asleep.insert(key.clone(), vec!["person"]);
            });
            world.run(10 * SECOND);
        }
        assert_eq!(
            !world.truth.asked.asleep[&key].is_empty(),
            fails || sleeps_again
        );
    });
}

/// A photo of two megabytes from the tap to the message, counted at the edges of the core.
#[test]
fn what_a_photo_of_two_megabytes_costs() {
    let mut world = writing(1, 1, 1);
    let photo = world.attaches(0, 2 * KIB * KIB, true);
    world.run(SECOND);
    // What the phone writes in such a minute when nobody does anything.
    let jobs = world.jobs;
    world.run(2 * MINUTE);
    let idle = world.jobs - jobs;
    let _ = world.core().news_of_messages();
    world.forget_the_past();
    let (jobs, began) = (world.jobs, world.now());
    let message = world.sends(0, "Look".into(), vec![photo]);
    let mut news = 0;
    while world.writer.views.arrived.is_empty() {
        world.run(20);
        news += u32::from(!world.core().news_of_messages().is_empty());
        assert!(world.now() < began + MINUTE, "it never arrives");
    }
    let took = world.now() - began;
    world.run(MINUTE);
    let tally = &world.tally;
    let read: u64 = tally.pieces.iter().sum();
    println!(
        "{:?}, looks {:?}, pieces {:?}, {read} bytes read, {} jobs of the storage, {idle} without it, {news} times news in {took} ms",
        tally.operations,
        tally.looks,
        tally.pieces,
        world.jobs - jobs,
    );
    assert_eq!(read, 2 * KIB * KIB, "no byte is read twice");
    let sizes = [128, 256, 512, 1024, 128].map(|size| size * KIB);
    assert_eq!(tally.pieces, sizes);
    assert_eq!(
        tally.changes,
        5 + 3,
        "one begins, one ends, one is the message"
    );
    assert_eq!(tally.looks["session.details"], 1);
    // Four before it goes: the message, the upload, its end, and that it may have left. One after.
    assert_eq!(world.jobs - jobs, 5);
    let messages = world.unarrived();
    assert_eq!(messages[0].message.id, message);
    assert!(matches!(messages[0].message.state, State::Taken { .. }));
    // For six seconds it looks like any other message.
    assert!(news <= 1, "{news} times");
}

#[test]
fn a_message_with_a_photo_survives_a_break_and_the_end_of_the_app() {
    let mut world = writing(1, 1, 2);
    world.delay = SECOND;
    let photo = world.attaches(0, 900 * KIB, true);
    world.run(SECOND);
    world.sends(0, "Look".into(), vec![photo]);
    world.run(7 * SECOND);
    assert!(!world.tally.pieces.is_empty());
    let is_flying = |world: &World| world.flying.values().any(|it| !it.bytes.is_empty());
    while !is_flying(&world) {
        world.run(100);
    }
    world.break_session(0, 0);
    world.run(10 * SECOND);
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.run(2 * MINUTE);
    assert_eq!(world.writer.views.arrived.len(), 1);
    assert_eq!(world.tally.operations["upload.begin"], 1, "it goes on");
    assert_eq!(world.outgoing_files().len(), 1, "until the chat shows it");
    everybody_reads(&mut world);
    assert!(world.unarrived().is_empty());
    world.run(10 * MINUTE);
    assert!(world.outgoing_files().is_empty());
}

#[test]
fn an_edited_message_has_its_words_and_files_in_the_field_after_the_next_start() {
    let mut world = writing(1, 1, 3);
    world.vanish(0, 0);
    let files = vec![world.attaches(0, 100, true), world.attaches(0, 200, false)];
    world.run(SECOND);
    let message = world.sends(0, "Look".into(), files.clone());
    world.run(10 * SECOND);
    assert_eq!(world.unarrived().len(), 1);
    world.does_with(&message, OnMessage::Edit);
    world.run(SECOND);
    assert!(world.unarrived().is_empty());
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.run(SECOND);
    let field = world.opens_the_field(0, SECOND).expect("the storage works");
    assert_eq!(field.text, "Look");
    let ids: Vec<_> = field.files.into_iter().map(|file| file.id).collect();
    assert_eq!(ids, files);
    world.come_back(0);
    world.run(MINUTE);
    assert!(world.writer.views.arrived.is_empty());
}

/// Nothing of the old account stays on the phone.
#[test]
fn the_files_go_when_the_phone_signs_out() {
    let mut world = writing(1, 1, 4);
    world.attaches(0, 100, true);
    world.run(SECOND);
    assert_eq!(world.outgoing_files().len(), 1);
    world.command(phone_core::Kind::Leave(phone_core::OnLeaving::Ask));
    world.run(SECOND);
    world.command(phone_core::Kind::Leave(phone_core::OnLeaving::Yes));
    world.run(5 * MINUTE);
    assert_eq!(world.started_over, 1);
    assert_eq!(world.view, View::Home);
    assert!(world.outgoing_files().is_empty());
}
