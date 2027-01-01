//! Sharing from another app: one tap, one message for each target, all of them kept or none, and every file for as long as
//! somebody needs it.

use std::collections::BTreeMap;
use std::sync::Mutex;

use phone_core::chat_outbox::FileId;
use phone_core::{
    Became, End, Error, Field, InShare, Kind, Membership, OnLeaving, OnMessage, Refused,
    ShareFacts, ShareNumber, ShareTo, Shared, ToShare, View,
};

use crate::asked::STRICT_ROOM;
use crate::sharer::id_in;
use crate::support::{HOUR, MINUTE, SECOND, cases};
use crate::truth::{Doing, key_of};
use crate::world::{World, member_of};
use crate::writing::{ends_well, moves, something, writing};

const SHARE: ShareNumber = 0x1234_5678_3f9a_12bc;
const DAY: i64 = 24 * HOUR;

/// The person has the app behind another one, writes to so many Fonsos on the first computer, and has two rooms there, one of
/// which refuses every post.
fn sharing(computers: usize, fonsos: usize, case: u64) -> World {
    let mut world = writing(computers, fonsos, case);
    world.change_truth(|truth| {
        truth.rooms.insert((0, "rm_1".into()), 5);
        truth.rooms.insert((0, STRICT_ROOM.into()), 3);
    });
    opens(&mut world);
    world.run(5 * SECOND);
    world
}

fn opens(world: &mut World) {
    world.show(View::Share {
        query: String::new(),
    });
}

fn facts(world: &World) -> &ShareFacts {
    world.screens.share.as_ref().expect("the sheet is there")
}

fn fonso(world: &World, to: usize) -> ShareTo {
    ShareTo::Fonso(world.writer.fonsos[to].as_str().into())
}

fn room(id: &str) -> ShareTo {
    ShareTo::Room {
        room: id.into(),
        on: key_of(0).as_str().into(),
    }
}

/// One photo is copied, and the core hears of it.
fn stages(world: &mut World) -> FileId {
    let file = world.copies(1_000, true);
    let id = file.id.clone();
    world.command(Kind::Stage {
        staged: SHARE,
        file,
    });
    id
}

fn share(note: &str, files: &[FileId], to: &[ShareTo]) -> Kind {
    Kind::Share(Box::new(ToShare {
        staged: SHARE,
        note: note.into(),
        given: Shared {
            files: files.to_vec(),
            ..Shared::default()
        },
        to: to.to_vec(),
    }))
}

/// Taps "Send" and notes what each Fonso has to get.
fn sends(world: &mut World, note: &str, files: &[FileId], to: &[ShareTo]) -> u64 {
    let command = world.command(share(note, files, to));
    for (place, to) in to.iter().enumerate() {
        let ShareTo::Fonso(fonso) = to else { continue };
        let fonsos = &world.writer.fonsos;
        let to = fonsos.iter().position(|its| its == fonso.as_str());
        let files = files
            .iter()
            .map(|file| (file.clone(), FileId::new(format!("{file}-s{place}"))));
        let letter = (to.expect("it's known"), note.to_owned());
        world.expects(id_in(SHARE, place), letter, files.collect(), command);
    }
    command
}

fn end(world: &World, command: u64) -> Option<&End> {
    world.screens.ends.get(&command)
}

fn became(world: &World) -> Vec<Became> {
    let sent = facts(world).sent.as_ref().expect("it was sent");
    assert_eq!(sent.staged, SHARE);
    sent.to.iter().map(|(_, became)| became.clone()).collect()
}

/// The chat with this Fonso shows everything that it has got, and the phone reads it.
fn shows_all(world: &mut World, to: usize) {
    for _ in 0..100 {
        world.writer.views.goes_on(to, None);
    }
    world.reads_the_chat(to);
    // That the words and files of a message aren't needed any more waits so long for another write.
    world.run(6 * MINUTE);
}

fn reads(world: &mut World) -> InShare {
    let read = world.command(Kind::ReadStaged { staged: SHARE });
    world.run(0);
    match end(world, read) {
        Some(End::Staged(its)) => (**its).clone(),
        other => panic!("not what is there: {other:?}"),
    }
}

#[test]
fn each_target_gets_its_own_message_and_the_sheet_says_what_became_of_it() {
    let mut world = sharing(2, 3, 1);
    // The third Fonso lives on the other computer, which is away.
    let third = world.writer.fonsos[2].clone();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&third).expect("it's there");
        (fonso.at, fonso.epoch) = (1, 2);
    });
    world.run(5 * SECOND);
    world.vanish(1, 0);
    world.run(5 * SECOND);
    // Something half written stands in the chat with the first one.
    let field = Field::Fonso(world.writer.fonsos[0].as_str().into());
    let text = "Half a word".to_owned();
    world.command_at(
        0,
        Kind::Draft {
            field,
            text,
            edition: 0,
            cursor: None,
            answers: None,
            urgent: false,
        },
    );

    let photo = stages(&mut world);
    world.run(SECOND);
    let to = [0, 1, 2].map(|to| fonso(&world, to));
    world.delay = 500;
    let command = sends(&mut world, "Look at this!", &[photo], &to);
    world.run(0);
    assert_eq!(end(&world, command), Some(&End::Done), "it's on the disk");
    assert_eq!(
        became(&world),
        [Became::Sending, Became::Sending, Became::Sending]
    );
    // One file for all of them, and nothing of it is copied.
    assert_eq!(world.outgoing_files().len(), 1);
    world.run(2_999);
    assert_eq!(became(&world)[2], Became::Sending);
    world.run(1);
    let Became::Later {
        computer: Some(computer),
    } = &became(&world)[2]
    else {
        panic!("{:?}", became(&world));
    };
    let computers = &world.screens.app.as_ref().expect("it's there").computers;
    assert_eq!(computer.name, computers[1].name.name);
    world.run(20 * SECOND);
    assert_eq!(became(&world)[..2], [Became::Sent, Became::Sent]);

    // The two have shown it, and the file stays for the third.
    for to in 0..2 {
        shows_all(&mut world, to);
    }
    assert_eq!(world.unarrived().len(), 1);
    assert_eq!(world.outgoing_files().len(), 1);
    world.come_back(1);
    world.run(MINUTE);
    assert_eq!(became(&world), [Became::Sent, Became::Sent, Became::Sent]);
    assert_eq!(world.writer.views.arrived.len(), 3);
    shows_all(&mut world, 2);
    assert!(
        world.outgoing_files().is_empty(),
        "nobody needs it any more"
    );
    // Gone from the phone means that it has arrived.
    assert_eq!(became(&world), [Became::Sent, Became::Sent, Became::Sent]);
    let field = world.opens_the_field(0, SECOND).expect("the storage works");
    assert_eq!(field.text, "Half a word");
}

#[test]
fn a_room_takes_words_and_says_no_in_its_own_line() {
    let mut world = sharing(1, 1, 2);
    let rooms: Vec<&str> = facts(&world)
        .rooms
        .iter()
        .map(|its| its.room.as_str())
        .collect();
    assert_eq!(rooms, ["rm_1", STRICT_ROOM]);
    let to = [room("rm_1"), room(STRICT_ROOM), fonso(&world, 0)];
    let command = sends(&mut world, "Look", &[], &to);
    world.run(5 * SECOND);
    assert_eq!(end(&world, command), Some(&End::Done));
    let [
        Became::Sent,
        Became::Refused {
            why: Some(why),
            room_has_ended: false,
        },
        Became::Sent,
    ] = &became(&world)[..]
    else {
        panic!("{:?}", became(&world));
    };
    assert!(!why.pieces.is_empty());
    let posts: Vec<_> = world
        .truth
        .asked
        .posts
        .iter()
        .map(|post| (&*post.1, &*post.3))
        .collect();
    assert_eq!(posts, [("rm_1", "Look")]);
    // The refused one stands on the page of the rooms until the person has seen to it.
    let waits = &world.screens.rooms.posts;
    let waits: Vec<_> = waits.iter().map(|post| post.id.as_str()).collect();
    assert!(waits.contains(&&*id_in(SHARE, 1)));

    // The last one who was written to stands first, and a message from the chat counts, too.
    opens(&mut world);
    world.run(SECOND);
    let rooms: Vec<&str> = facts(&world)
        .rooms
        .iter()
        .map(|its| its.room.as_str())
        .collect();
    assert_eq!(rooms, [STRICT_ROOM, "rm_1"]);
}

#[test]
fn those_who_were_written_to_last_stand_first_also_after_a_start_without_a_network() {
    let mut world = sharing(1, 5, 3);
    let ids = |world: &World| -> Vec<String> {
        let fonsos = facts(world).fonsos.iter();
        fonsos.map(|its| its.fonso.as_str().to_owned()).collect()
    };
    let before = ids(&world);
    let (third, last) = (before[3].clone(), before[4].clone());
    let place = |world: &World, id: &str| {
        let fonsos = &world.writer.fonsos;
        fonsos.iter().position(|its| its == id).expect("it's known")
    };
    let to = place(&world, &last);
    world.sends(to, "From its chat".into(), Vec::new());
    world.run(SECOND);
    let to = [fonso(&world, place(&world, &third))];
    sends(&mut world, "Shared", &[], &to);
    world.run(5 * SECOND);
    let expected = [&[third, last][..], &before[..3]].concat();
    assert_eq!(ids(&world), expected);
    let names: Vec<_> = facts(&world)
        .fonsos
        .iter()
        .map(|its| its.name.clone())
        .collect();
    let shortcuts = world.screens.shortcuts.clone().expect("Android has them");
    let first: Vec<_> = shortcuts.iter().map(|its| its.name.clone()).collect();
    assert_eq!(first, names[..4]);

    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.lose_network();
    world.go_front_unopened();
    world.screens.share = None;
    world.open();
    world.run(0);
    assert_eq!(ids(&world), expected);
    assert_eq!(facts(&world).sent, None);
    // The search knows names, and nothing is asked for it.
    let query = names[2].to_lowercase();
    world.show(View::Share { query });
    world.run(0);
    assert_eq!(ids(&world), expected[2..3]);
}

#[test]
fn when_the_phone_is_full_nothing_is_kept_and_the_sheet_still_has_everything() {
    let mut world = sharing(1, 2, 4);
    let photo = stages(&mut world);
    world.run(SECOND);
    world.core().storage_fails(Some(Error::Full));
    let to = [fonso(&world, 0), fonso(&world, 1)];
    let command = sends(&mut world, "Look", std::slice::from_ref(&photo), &to);
    world.run(10 * SECOND);
    assert_eq!(
        end(&world, command),
        Some(&End::Refused(Refused::StorageFull))
    );
    assert_eq!(facts(&world).sent, None);
    assert!(world.unarrived().is_empty() && world.writer.views.arrived.is_empty());
    world.core().storage_fails(None);
    let there = reads(&mut world);
    assert!(!there.was_sent);
    assert_eq!(there.files.len(), 1);
    assert_eq!(world.outgoing_files().len(), 1);

    let command = sends(&mut world, "Look, now it fits", &[photo], &to);
    world.run(10 * SECOND);
    assert_eq!(end(&world, command), Some(&End::Done));
    assert_eq!(world.writer.views.arrived.len(), 2);
    let there = reads(&mut world);
    assert_eq!((there.files.len(), there.was_sent), (0, true));
}

#[test]
fn a_second_tap_sends_nothing_whatever_it_says() {
    let mut world = sharing(1, 3, 5);
    let to = [fonso(&world, 0), fonso(&world, 1)];
    world.storage_hangs = true;
    let first = sends(&mut world, "Look", &[], &to);
    world.run(SECOND);
    // Twice before the storage has answered, once to somebody else.
    let others = [fonso(&world, 2)];
    let second = world.command(share("Look, too", &[], &others));
    world.run(SECOND);
    assert_eq!((end(&world, first), end(&world, second)), (None, None));
    world.storage_hangs = false;
    world.run(5 * SECOND);
    let third = world.command(share("Look once more", &[], &others));
    world.run(5 * SECOND);
    for command in [first, second, third] {
        assert_eq!(end(&world, command), Some(&End::Done));
    }
    assert_eq!(became(&world), [Became::Sent, Became::Sent]);
    let shown: Vec<_> = facts(&world)
        .sent
        .iter()
        .flat_map(|sent| &sent.to)
        .collect();
    assert_eq!(shown[0].0, to[0], "the results are those of the first tap");
    // The next sheet begins with nothing of this one.
    world.show(View::Home);
    opens(&mut world);
    world.run(0);
    assert_eq!(facts(&world).sent, None);
    assert_eq!(world.writer.views.arrived.len(), 2);
}

/// **The process ends after each single thing that happens,** from the tap until the sheet has said "sent" three times, and with
/// it goes everything that Kotlin knew but the number of the share, the note and the targets. The person sees the sheet come back and taps
/// "Send" once more.
#[test]
fn wherever_the_app_ends_each_message_is_there_once() {
    let mut were_sent = Vec::new();
    let mut is_over = false;
    while !is_over {
        let mut world = sharing(1, 3, 6);
        let photo = stages(&mut world);
        world.run(SECOND);
        let to = [0, 1, 2].map(|to| fonso(&world, to));
        sends(&mut world, "Look", std::slice::from_ref(&photo), &to);
        let steps = were_sent.len();
        for _ in 0..steps {
            world.does_one_thing();
        }
        let sent = facts(&world).sent.as_ref();
        is_over = sent.is_some_and(|sent| sent.to.iter().all(|(_, it)| *it == Became::Sent));
        world.end_core();
        world.forgets_the_commands_of_the_sheet();
        world.go_front_unopened();
        world.open();
        let there = reads(&mut world);
        were_sent.push(there.was_sent);
        assert_eq!(there.files.len(), usize::from(!there.was_sent));
        world.check_the_shares();
        if there.was_sent {
            assert_eq!(became(&world).len(), 3);
        }
        let again = sends(&mut world, "Look", &[photo], &to);
        world.run(MINUTE);
        assert_eq!(end(&world, again), Some(&End::Done), "after {steps} steps");
        assert_eq!(became(&world), [Became::Sent, Became::Sent, Became::Sent]);
        assert_eq!(world.writer.views.arrived.len(), 3);
        for to in 0..3 {
            shows_all(&mut world, to);
        }
        assert!(world.outgoing_files().is_empty());
        assert!(steps < 500, "it never comes to an end");
    }
    // Before the write there are at least two moments: nobody has read the tap yet, and the storage hasn't got to it yet.
    let before = were_sent.iter().take_while(|was_sent| !**was_sent).count();
    println!("{before} of {} ends before the write", were_sent.len());
    assert!(before >= 2, "{were_sent:?}");
    assert!(were_sent[before..].iter().all(|was_sent| *was_sent));
}

#[test]
fn what_was_never_sent_goes_after_a_day_and_what_was_cancelled_at_once() {
    let mut world = sharing(1, 1, 7);
    stages(&mut world);
    let mut nameless = world.copies(500, true);
    nameless.name = " \u{200f}".into();
    world.command(Kind::Stage {
        staged: SHARE,
        file: nameless,
    });
    world.run(SECOND);
    let starts = |world: &mut World, after: i64| {
        world.end_core();
        world.run(after);
        world.go_front_unopened();
        world.open();
        world.run(SECOND);
    };
    starts(&mut world, DAY - MINUTE);
    let names: Vec<_> = reads(&mut world)
        .files
        .into_iter()
        .map(|file| file.name)
        .collect();
    assert_eq!(names[1], "Shared photo 3f9a12bc-2.jpg");
    assert_eq!(world.outgoing_files().len(), 2);
    starts(&mut world, 2 * MINUTE);
    assert_eq!(reads(&mut world), InShare::default());
    assert!(world.outgoing_files().is_empty());

    let photo = stages(&mut world);
    world.run(SECOND);
    world.command(Kind::Unstage { staged: SHARE });
    world.run(SECOND);
    assert!(world.outgoing_files().is_empty());
    // It never goes as words alone.
    let to = [fonso(&world, 0)];
    let command = world.command(share("Look", &[photo], &to));
    world.run(SECOND);
    assert!(matches!(end(&world, command), Some(End::Refused(_))));
    assert!(world.unarrived().is_empty());
}

#[test]
fn a_target_that_no_computer_has_any_more_keeps_back_the_whole_share() {
    let mut world = sharing(2, 1, 8);
    let gone = ShareTo::Room {
        room: "rm_9".into(),
        on: key_of(1).as_str().into(),
    };
    world.join(member_of([0]));
    world.run(5 * SECOND);
    let to = [fonso(&world, 0), gone];
    let command = world.command(share("Look", &[], &to));
    world.run(5 * SECOND);
    assert_eq!(
        end(&world, command),
        Some(&End::Refused(Refused::NotPaired))
    );
    assert!(world.writer.views.arrived.is_empty());
    // One that has stopped since it was chosen gets its message all the same, and its computer says what becomes of it.
    let id = world.writer.fonsos[0].clone();
    world.change_truth(|truth| {
        truth.fonsos.get_mut(&id).expect("it's there").doing = Doing::NotRunning;
    });
    world.run(5 * SECOND);
    assert!(facts(&world).fonsos.is_empty(), "it isn't offered any more");
    let command = sends(&mut world, "Look", &[], &to[..1]);
    world.run(5 * SECOND);
    assert_eq!(end(&world, command), Some(&End::Done));
    assert_eq!(world.unarrived().len(), 1);
}

#[test]
fn what_the_person_ends_in_the_chat_is_never_called_sent() {
    let mut world = sharing(1, 2, 9);
    world.vanish(0, 0);
    let to = [fonso(&world, 0), fonso(&world, 1)];
    sends(&mut world, "Look", &[], &to);
    world.run(10 * SECOND);
    let message = world.unarrived()[0].message.id.clone();
    world.does_with(&message, OnMessage::Delete);
    world.run(SECOND);
    let ends = became(&world);
    assert_eq!(ends.iter().filter(|it| **it == Became::Gone).count(), 1);
    assert!(!ends.contains(&Became::Sent));
}

#[test]
fn android_gets_other_shortcuts_only_when_there_are_others_and_none_after_signing_out() {
    let mut world = sharing(1, 6, 10);
    let shortcuts = |world: &World| world.screens.shortcuts.clone().expect("Android has them");
    let count = |world: &World| world.screens.batches[&View::Shortcuts];
    assert_eq!(shortcuts(&world).len(), 4);
    let before = count(&world);
    // The lists say something new of everybody, and nothing of it is a name or a face.
    world.change_truth(|truth| {
        for fonso in truth.fonsos.values_mut() {
            fonso.words = Some("Something new".into());
        }
    });
    world.run(10 * SECOND);
    assert_eq!(count(&world), before);
    let gone = shortcuts(&world)[1].fonso.clone();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(gone.as_str()).expect("it's there");
        fonso.doing = Doing::NotRunning;
    });
    world.run(5 * SECOND);
    assert_eq!(count(&world), before + 1);
    assert_eq!(shortcuts(&world).len(), 4);
    assert!(shortcuts(&world).iter().all(|its| its.fonso != gone));

    let photo = stages(&mut world);
    world.run(SECOND);
    assert!(!photo.as_str().is_empty() && !world.outgoing_files().is_empty());
    world.command(Kind::Leave(OnLeaving::Ask));
    world.run(SECOND);
    world.remove_phone();
    let mut waits = 0;
    while world.started_over == 0 {
        world.run(SECOND);
        waits += 1;
        assert!(waits < 600, "it never signs out");
    }
    world.run(0);
    assert_eq!(shortcuts(&world), []);
    assert!(world.outgoing_files().is_empty());
    assert_eq!(world.membership, Membership::default());
}

/// A computer that is unpaired takes its Fonsos out of Android's sheet at once.
#[test]
fn the_shortcuts_of_an_unpaired_computer_go_with_it() {
    let mut world = sharing(1, 2, 11);
    assert_eq!(world.screens.shortcuts.as_ref().map(Vec::len), Some(2));
    world.join(member_of([]));
    world.run(SECOND);
    assert_eq!(world.screens.shortcuts, Some(Vec::new()));
}

/// The app ends in the middle of whatever it has to do. Half of the time Kotlin still knows its commands, because only the core
/// has ended. Otherwise the window comes back.
fn ends_with_an_open_sheet(world: &mut World) {
    let steps = world.random.below(12);
    world.half_settle(steps);
    let open: Vec<u64> = world.screens.open.keys().copied().collect();
    world.writer.given_again.extend(open);
    world.end_core();
    let is_new = world.random.once_in(2);
    if is_new {
        world.forgets_the_commands_of_the_sheet();
    }
    let away = match world.random.below(6) {
        0 => world.random.between(0, 30 * HOUR),
        1 => world.random.between(0, 2 * HOUR),
        _ => 0,
    };
    world.run(away);
    world.go_front_unopened();
    world.open();
    if is_new {
        let steps = world.random.below(10);
        world.half_settle(steps);
        world.the_sheet_comes_back();
    } else {
        world.asks_a_new_core_about_the_sheet();
    }
}

#[test]
fn whatever_happens_each_share_goes_to_each_of_its_targets_once_with_its_files() {
    // How often each thing came up, and in how many worlds.
    let seen = Mutex::new(BTreeMap::<String, (u32, u32)>::new());
    cases("whatever_happens_each_share_goes", 60, |case| {
        let mut world = sharing(2, 8, 1_000 + case);
        world.chats_take_different_things();
        for _ in 0..120 {
            match world.random.below(13) {
                0..6 => world.shares_something(),
                6 | 7 => ends_with_an_open_sheet(&mut world),
                8 => {
                    // Whoever is on the way arrives at some time, so that not all of them are on the way in the end.
                    let is_moving = |id: &String| world.truth.fonsos[id].is_moving;
                    let on_the_way = world.writer.fonsos.iter().position(is_moving);
                    let to = on_the_way.unwrap_or_else(|| world.random.below(8));
                    moves(&mut world, to);
                }
                9 => world.makes_smaller(),
                10 => {
                    // The phone is full just while the person does something with the sheet, and has room again after that.
                    world.core().storage_fails(Some(Error::Full));
                    world.saw("a full phone");
                    world.shares_something();
                    world.run(SECOND);
                    world.check_the_shares();
                    world.core().storage_fails(None);
                }
                _ => something(&mut world),
            }
            let span = match world.random.below(6) {
                0 | 1 => 0,
                2..5 => world.random.between(0, 5 * SECOND),
                _ => world.random.between(0, 5 * MINUTE),
            };
            world.run(span);
            world.check_the_shares();
        }
        // The last sheet is left as it is, and nobody comes back to it.
        world.forgets_the_sheet();
        ends_well(&mut world, 25 * HOUR);
        world.check_the_posts_of_shares();
        world.notes_the_forms_of_shared_files();
        let mut seen = seen.lock().expect("nobody panics with it");
        for (what, count) in &world.writer.seen {
            let its = seen.entry(what.clone()).or_default();
            *its = (its.0 + count, its.1 + 1);
        }
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    // A world in which none of this happens would prove nothing.
    for what in [
        "a share for one",
        "a share for eight",
        "a share for a room",
        "a share that was refused",
        "sent twice",
        "cancelled",
        "a sheet that just went away",
        "the sheet came back",
        "the sheet came back and was sent",
        "arrived with files",
        "arrived with paths",
        "a full phone",
        "a smaller photo",
        "a file whole for one and smaller for another",
        "a file whole for one and in the project of another",
        "a chat somewhere else",
        "session_moving",
    ] {
        assert!(seen.contains_key(what), "{what} never came up");
    }
}
