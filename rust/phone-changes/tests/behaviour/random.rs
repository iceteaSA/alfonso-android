//! Everything at once: random worlds, with the rules of [`World`] looked at after every event.

use std::collections::BTreeSet;
use std::sync::Mutex;

use phone_changes::{
    AgreeToPost, AllRead, AnswerQuestion, Answers, ApplyPlan, Approve, Call, Clarify, ClearDnd,
    ComputerId, CreateRoom, Dismiss, EarlierMove, End, EndRoom, HowRead, Invite, Keep,
    KeepForLater, Kind, Leave, Member, Model, MuteScope, MuteTime, NotBrought, OfAFeature, Order,
    Owed, Photo, PublishPermission, Remove, Revoke, RunCommand, SavedReset, SetDnd, StartMove,
    Stop, StopMove, Tap, Unmute, UseSavedReset, When, Whom, Why,
};
use serde_json::json;

use crate::samples::raw;
use crate::server::{Meddling, Of, TRAVELLER, fonso};
use crate::support::{HOUR, MINUTE, REAL, Random, SECOND, cases};
use crate::world::{FATES, Fate, World};

/// Any tap that makes sense at this computer. The number is a part of its words, so that no two are the same.
fn any_tap(world: &mut World, computer: ComputerId) {
    // The list on the page can be old, and then the question is somewhere else by now.
    let paired = world.paired();
    let lists = match world.random.once_in(4) {
        true => world.random.one_of(&paired),
        false => computer,
    };
    let open = world.computer_server(lists).open();
    let (question, revision) = open[world.random.below(open.len())].clone();
    // What a worker has asked never moves, so no page has it anywhere else.
    let of = world.computer_server(lists).questions[&question].of;
    let computer = match of {
        Of::ItsWorker => lists,
        Of::AtHome | Of::Traveller => computer,
    };
    // This world starts each question open. Reopening's own tests drive the closed revision and its lost reply.
    let kinds: Vec<_> = Kind::ALL
        .iter()
        .copied()
        .filter(|kind| !matches!(kind, Kind::OpenAgain | Kind::ParkClosed))
        .collect();
    let kind = world.random.one_of(&kinds);
    if world.random.once_in(12) {
        // The page still has it.
        let server = world.computer_server(lists);
        server.meddle(&question, Meddling::Delete, "");
    }
    let chance = world.random.once_in(2);
    let which = world.random.below(40);
    let id = match world.random.once_in(2) {
        true => TRAVELLER.to_owned(),
        false => fonso(which),
    };
    let whom = match which % 5 {
        0 => Whom::All,
        1 | 2 => Whom::Asleep(id),
        _ => Whom::Fonso(id),
    };
    let server = world.computer_server(computer);
    // Now and then another plan or another move has taken its place since the page was read.
    let plan = server.plan.number();
    let switch = server.switch.as_ref().map(|switch| switch.id.clone());
    let room = "rm_1".to_owned();
    let member = Member::Id(fonso(which));
    let photos = if world.random.once_in(4) {
        which % 3
    } else {
        0
    };
    let photos = (0..photos).map(|number| Photo {
        file: format!("file {number}"),
        name: format!("{number}.jpg"),
    });
    let photos: Vec<Photo> = photos.collect();
    world.tap(computer, |number| {
        let words = format!("words {number}");
        match kind {
            Kind::Answer => Tap::Answer(AnswerQuestion {
                question,
                revision,
                answer: Answers::One(if chance { "Yes".into() } else { words.into() }),
                photos,
                notes: None,
            }),
            Kind::Clarify => Tap::Clarify(Clarify {
                question,
                text: words.into(),
                photos,
            }),
            Kind::KeepForLater => Tap::KeepForLater(KeepForLater {
                question,
                keep: match which % 3 {
                    0 => Keep::No,
                    1 => Keep::Yes(None),
                    _ => Keep::Yes(Some(words.into())),
                },
            }),
            Kind::Dismiss => Tap::Dismiss(Dismiss {
                question,
                revision,
                words: chance.then(|| words.into()),
            }),
            Kind::OpenAgain | Kind::ParkClosed => unreachable!(),
            Kind::Stop => Tap::Stop(Stop {
                harness: "broca".into(),
                session: "ses_1".into(),
                run: words,
            }),
            Kind::SetDnd => Tap::SetDnd(SetDnd {
                whom,
                until: chance.then_some(REAL + HOUR + number as i64),
            }),
            Kind::ClearDnd => Tap::ClearDnd(ClearDnd { whom }),
            Kind::CreateRoom => Tap::CreateRoom(CreateRoom {
                title: words.into(),
                members: vec![member],
                open: chance,
            }),
            Kind::Invite => Tap::Invite(Invite { room, member }),
            Kind::Remove => Tap::Remove(Remove { room, member }),
            Kind::Leave => Tap::Leave(Leave { room }),
            Kind::EndRoom => Tap::EndRoom(EndRoom { room }),
            Kind::AgreeToPost => Tap::AgreeToPost(AgreeToPost {
                room,
                post: which as u64,
            }),
            Kind::Approve => Tap::Approve(Approve {
                params: raw(&json!({"elicitationId": words, "choiceId": "allow_once"})),
            }),
            Kind::RunCommand => Tap::RunCommand(RunCommand {
                module: "magic-context".into(),
                command: "flush".into(),
                subject: raw(&json!({"kind": "session"})),
                args: raw(&json!({})),
                preview: words,
            }),
            Kind::ApplyPlan => Tap::ApplyPlan(ApplyPlan {
                fonso: fonso(0),
                generation: if which.is_multiple_of(8) {
                    plan / 2
                } else {
                    plan
                },
                when: match chance {
                    true => When::Now,
                    false => When::NextReduction,
                },
            }),
            Kind::StartMove => Tap::StartMove(StartMove {
                fonso: fonso(0),
                harness: "pi".into(),
                model: Model {
                    provider: "anthropic".into(),
                    model: words,
                    variant: None,
                },
                notice_shown: chance,
                before: switch.map(|switch| EarlierMove {
                    switch,
                    is_stuck: false,
                }),
            }),
            Kind::StopMove => Tap::StopMove(StopMove {
                fonso: fonso(0),
                switch: switch.unwrap_or_else(|| "an old one".into()),
            }),
            Kind::Unmute => Tap::Unmute(Unmute { mute: which as i64 }),
            Kind::Revoke => Tap::Revoke(Revoke {
                params: raw(&json!({"module": "claustrum", "id": words})),
            }),
            Kind::PublishPermission => Tap::PublishPermission(PublishPermission {
                params: raw(&json!({"containers_b64url": [words]})),
            }),
            // Each is about an account of its own. How several get on with each other is played in `phone-quotas`, whose page offers them.
            Kind::UseSavedReset => {
                let reset = SavedReset {
                    provider: "claude".into(),
                    account: words,
                    person: chance.then(|| "person".into()),
                    kind: Some("weekly".into()),
                };
                Tap::UseSavedReset(UseSavedReset::new(reset, None))
            }
            Kind::OfAFeature => Tap::OfAFeature(OfAFeature {
                call: Call {
                    service: "prefrontal",
                    operation: if chance {
                        "feature.checked"
                    } else {
                        "feature.tap"
                    },
                    params: json!({"words": words}).to_string(),
                },
                order: match which % 3 {
                    0 => Order::Now,
                    lane => Order::feature("small", &lane.to_string()),
                },
                check: chance.then_some(120 * SECOND),
                once: false,
            }),
        }
    });
}

fn any_owed(random: &mut Random) -> Owed {
    let notice = random.below(15) as i64;
    match random.below(7) {
        // A later moment has all that an earlier one has.
        6 => Owed::NoticesRead(AllRead {
            through: notice,
            unread: (0..=notice).rev().collect(),
            how: HowRead::AtOnce,
        }),
        0 => Owed::NoticeDismissed { notice },
        3 => Owed::PostSettled {
            room: "rm_0".into(),
            post: format!("post-{notice}"),
        },
        1 => Owed::NoticeMuted {
            notice,
            scope: MuteScope::Kind,
            time: random.one_of(&[MuteTime::Day, MuteTime::Forever]),
        },
        2 => Owed::RoomRead {
            room: format!("rm_{}", random.below(2)),
            through: random.below(50) as u64,
        },
        _ => Owed::NoticeRead { notice },
    }
}

/// One thing that happens in the world or that the person does.
fn anything(world: &mut World) {
    if world.is_stopped() && world.random.once_in(3) {
        return world.go_on();
    }
    let paired = world.paired();
    let computer = world.random.one_of(&paired);
    match world.random.below(41) {
        37.. => world.a_program_goes_on(computer),
        31..35 => world.the_traveller_goes_on(),
        35 if !world.is_stopped() => world.takes_something_back(),
        36 => world.computer_server(computer).uploads.clear(),
        26..29 if !world.is_stopped() => world.say_yes(),
        29 | 30 => world.meddle_with_a_vault(),
        // A person can't tap on an app that is stopped.
        0..9 if !world.is_stopped() => any_tap(world, computer),
        9 | 10 if !world.is_stopped() => {
            for _ in 0..world.random.below(14) {
                let owed = any_owed(&mut world.random);
                world.owe(computer, owed);
            }
            if world.random.once_in(2) {
                world.has_new_keys_of(computer);
            }
            for _ in 0..world.random.below(4) {
                world.person_moves(computer);
            }
        }
        11..13 if !world.is_stopped() => world.queue(computer),
        13..17 => world.up(computer),
        17 | 18 => world.down(computer),
        19 => {
            let is_updating = world.random.once_in(2);
            world.update(computer, is_updating);
        }
        20 | 21 => {
            let meddling = world.random.one_of(&[
                Meddling::Answer,
                Meddling::Silence,
                Meddling::Change,
                Meddling::Withdraw,
                Meddling::Dismiss,
                Meddling::Delete,
            ]);
            let words = world.random.one_of(&["Yes", "No"]);
            let server = world.computer_server(computer);
            let open = server.open();
            server.meddle(&open[0].0, meddling, words);
            world.look_whether_it_is_true();
        }
        22 => {
            let fate = world.random.one_of(&FATES);
            world.behave(computer, Some(fate));
        }
        23 => world.behave(computer, None),
        24 => {
            if world.random.once_in(3) {
                world.stop();
            }
        }
        25 if world.random.once_in(8) => {
            world.unpair(computer);
            world.pair();
        }
        _ => world.read_what_is_told(),
    }
}

fn any_time(random: &mut Random) -> i64 {
    match random.below(20) {
        0..7 => 0,
        7..13 => random.between(0, SECOND),
        13..17 => random.between(0, 10 * SECOND),
        17..19 => random.between(0, 2 * MINUTE),
        _ => random.between(0, 3 * HOUR),
    }
}

fn step(world: &mut World) {
    anything(world);
    let time = any_time(&mut world.random);
    world.run(time);
}

#[test]
fn whatever_happens_the_promises_hold() {
    let seen = Mutex::new(BTreeSet::new());
    cases("whatever_happens", 1_200, |case| {
        let mut world = World::new(1 + (case % 2) as u32, case);
        if case % 3 == 0 {
            // The Fonso can move to a computer that the phone isn't paired with.
            world.pair();
            let last = *world.paired().last().expect("it was just paired");
            world.unpair(last);
        }
        for _ in 0..120 {
            step(&mut world);
            if world.random.once_in(40) {
                world.start_anew();
            }
        }
        world.comes_to_rest();
        let ends = world.ends().map(|(kind, end)| {
            let end = match end {
                End::Done(_) => 0,
                End::Refused(refused) => match &refused.why {
                    Why::Moving => 10,
                    Why::MovedAway => 11,
                    Why::Photos(NotBrought::TookTooLong) => 12,
                    Why::Photos(NotBrought::NotPossible) => 13,
                    Why::Photos(NotBrought::Code(_)) => 14,
                    Why::Code(code) if code.ends_with("not_found") => 15,
                    _ => 1,
                },
                End::NotSent => 2,
                End::Restoring => 5,
                End::MaybeArrived { .. } => 3,
                End::TakenBack => 4,
            };
            (kind, end)
        });
        seen.lock().expect("no other thread panicked").extend(ends);
    });
    // A world in which something never happens proves nothing about it.
    if std::env::var("PHONE_CHANGES_CASE").is_err() {
        let seen = seen.into_inner().expect("no thread panicked");
        for kind in Kind::ALL {
            if matches!(kind, Kind::OpenAgain | Kind::ParkClosed) {
                continue;
            }
            let goes_along = matches!(
                kind,
                Kind::Answer | Kind::Clarify | Kind::KeepForLater | Kind::Dismiss
            );
            let is_quiet = matches!(kind, Kind::SetDnd | Kind::ClearDnd);
            let mut ends = vec![0, 1, 2, 3];
            if goes_along || is_quiet {
                ends.extend([10, 11]);
            }
            if goes_along {
                ends.push(15);
            }
            if goes_along && *kind != Kind::KeepForLater {
                ends.push(4);
            }
            if matches!(kind, Kind::Answer | Kind::Clarify) {
                ends.extend([12, 13, 14]);
            }
            for end in ends {
                assert!(seen.contains(&(*kind, end)), "never seen: {kind:?} {end}");
            }
        }
    }
}

/// One thing that has to do with a yes to a vault.
fn anything_about_a_yes(world: &mut World) {
    if world.is_stopped() && world.random.once_in(3) {
        return world.go_on();
    }
    let paired = world.paired();
    let computer = world.random.one_of(&paired);
    match world.random.below(25) {
        24 if !world.is_stopped() => world.is_locked(),
        0..8 if !world.is_stopped() => world.say_yes(),
        8..11 => world.meddle_with_a_vault(),
        11..16 => world.up(computer),
        16 => world.down(computer),
        17 => {
            let fate = world.random.one_of(&FATES);
            world.behave(computer, Some(fate));
        }
        18 | 19 => world.behave(computer, None),
        20 if !world.is_stopped() => world.queue(computer),
        21 if world.random.once_in(3) => world.stop(),
        22 if world.random.once_in(12) => {
            world.unpair(computer);
            world.pair();
        }
        _ => any_owed_things(world, computer),
    }
}

fn any_owed_things(world: &mut World, computer: ComputerId) {
    if !world.is_stopped() {
        let owed = any_owed(&mut world.random);
        world.owe(computer, owed);
    }
}

#[test]
fn whatever_happens_to_a_yes_nothing_untrue_is_said_of_it() {
    let seen = Mutex::new(BTreeSet::new());
    cases("whatever_happens_to_a_yes", 600, |case| {
        let mut world = World::new(1 + (case % 3) as u32, case);
        for _ in 0..80 {
            anything_about_a_yes(&mut world);
            let time = any_time(&mut world.random);
            world.run(time);
            if world.random.once_in(25) {
                world.start_anew();
            }
        }
        world.comes_to_rest();
        let mut seen = seen.lock().expect("no other thread panicked");
        seen.extend(world.yes_ends.iter().copied());
    });
    // Seven ends, at both kinds of vaults.
    if std::env::var("PHONE_CHANGES_CASE").is_err() {
        let seen = seen.into_inner().expect("no thread panicked");
        assert_eq!(seen.len(), 14, "{seen:?}");
    }
}

#[test]
fn the_app_can_end_at_every_single_step_of_a_yes() {
    cases(
        "the_app_can_end_at_every_single_step_of_a_yes",
        32,
        |case| {
            let play = |ends_at: Option<u64>| {
                let mut world = World::new(2, case);
                let fates = [Fate::AnswerLost, Fate::Good, Fate::DoneLate, Fate::Lost];
                for id in [1, 2] {
                    world.behave(ComputerId(id), Some(fates[case as usize % 4]));
                    world.up(ComputerId(id));
                }
                world.ends_at = ends_at.map(|step| world.handled + step);
                let before = world.handled;
                for _ in 0..25 {
                    anything_about_a_yes(&mut world);
                    let time = any_time(&mut world.random);
                    world.run(time);
                }
                let handled = world.handled - before;
                world.comes_to_rest();
                handled
            };
            for step in 1..=play(None) {
                play(Some(step));
            }
        },
    );
}

#[test]
fn the_app_can_end_at_every_single_step() {
    cases("the_app_can_end", 24, |case| {
        let play = |ends_at: Option<u64>| {
            let mut world = World::new(1, case);
            // Doubts are what this is about.
            let fates = [Fate::AnswerLost, Fate::Good, Fate::DoneLate, Fate::Lost];
            world.behave(ComputerId(1), Some(fates[case as usize % 4]));
            world.up(ComputerId(1));
            world.ends_at = ends_at;
            for _ in 0..25 {
                step(&mut world);
            }
            let handled = world.handled;
            world.comes_to_rest();
            handled
        };
        for step in 1..=play(None) {
            play(Some(step));
        }
    });
}
