//! The Fonsos' pictures at the places where the parts meet: with the library that really draws, a real folder and a real
//! store. What is decided about them has its own tests in `phone-pictures`.
//!
//! Each step of [`World`] looks whether every name in a row is a whole file. The first tests here are the list of what that
//! crate asks of its caller, line by line.

use std::collections::BTreeSet;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use phone_core::phone_alerts::{Action, Now, Unsent};
use phone_core::{
    ApprovalKey, Change, Content, DockCommand, Face, Given, HomeRow, Kind, Library, ListChange,
    Note, OpenPage, Painter, Report, Signal, Sizes, View,
};
use phone_pictures::{Color, Drawing};

use crate::bridge::{Gate, OnBoard, Test, until};
use crate::computer::Service;
use crate::paintings::{Painting, SIZES, is_whole};
use crate::support::{DAY, HOUR, MINUTE, SECOND};
use crate::truth::{Doing, Truth, key_of};
use crate::world::{Conduct, World};

/// So many Fonsos with a picture each, on one computer. The app isn't open yet.
fn painted(fonsos: usize) -> World {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        truth.paints = true;
        for _ in 0..fonsos {
            truth.hire(0);
        }
    });
    world
}

/// The same with the app open, and every picture that can be drawn is there.
fn painted_and_at_rest(fonsos: usize) -> World {
    let mut world = painted(fonsos);
    world.comes_to_rest();
    world.check_pages();
    world.check_faces();
    world.brush.work();
    world
}

fn first(world: &World) -> String {
    let mut ids = world.truth.fonsos.keys();
    ids.next().expect("there is one").clone()
}

fn face(world: &World, id: &str) -> Face {
    let mut rows = world.screens.home.rows.iter();
    let row = rows.find(|row| row.fonso.as_str() == id);
    row.expect("it has a row").face.clone()
}

fn named(face: &Face) -> &str {
    face.file.as_deref().expect("it has a face")
}

fn choose(world: &mut World, id: &str) {
    world.command(Kind::Dock(DockCommand::Chosen(id.into())));
}

fn notes(world: &World) -> Vec<Note> {
    world.notes.lock().expect("nobody panics with it").clone()
}

// The list of what the caller has to do

/// An alert can't draw one, so it's told of a picture for each Fonso that is there as a file, whatever the Fonso's mood is by then.
#[test]
fn each_fonso_has_a_picture_for_its_alerts() {
    let mut world = painted_and_at_rest(5);
    for doing in [Doing::Busy, Doing::NotRunning, Doing::Busy] {
        world.change_truth(|truth| {
            for fonso in truth.fonsos.values_mut() {
                fonso.doing = doing;
            }
        });
        world.run(MINUTE);
        let now = Now {
            steady: world.now(),
            real: world.real(),
        };
        let folder = world.pictures();
        for row in &world.screens.home.rows {
            // What it says is no matter here.
            let unsent = Unsent {
                fonso: &row.fonso,
                name: "Somebody",
                messages: &[(row.fonso.to_string(), now.real)],
            };
            let answer = world.alerting.alerts.unsent(&unsent, now);
            let answer = answer.expect("it's read").expect("it was never done");
            let Action::Show(show) = answer.action else {
                panic!("it shows");
            };
            let file = show.face.expect("it has a picture");
            assert!(is_whole(&folder, &file), "{file}");
            assert!(phone_pictures::are_of_the_same_creature(
                &file,
                named(&row.face)
            ));
        }
    }
}

/// "The rows": the names come from nowhere else, and each row gets its own.
#[test]
fn a_new_fonso_gets_its_face_as_one_changed_row_and_nothing_else_moves() {
    let mut world = painted_and_at_rest(5);
    let before = world.screens.home.rows.clone();
    world.draws_nothing = true;
    world.change_truth(|truth| {
        truth.hire(0);
    });
    world.run(MINUTE);
    let new = world.truth.fonsos.keys().next_back().expect("it's there");
    let new = new.clone();
    assert_eq!(face(&world, &new), Face::default(), "a quiet circle");

    world.is_slow = true;
    world.draws_nothing = false;
    world.run(0);
    let given = world.core().next(None).expect("a batch");
    let Given::Batch(batch) = given.clone() else {
        panic!("{given:?}");
    };
    let Content::Home(ListChange::Changes(steps), _) = batch.content else {
        panic!("only what has changed");
    };
    let [Change::Replace(row)] = &steps[..] else {
        panic!("one row, and not {steps:?}");
    };
    assert_eq!(row.fonso.as_str(), new);
    world.screens.take(given);
    assert_eq!(world.core().next(None), None, "one batch");
    world.is_slow = false;
    world.check_faces();
    let others = |rows: &[HomeRow]| {
        let mut rows = rows.to_vec();
        rows.retain(|row| row.fonso.as_str() != new);
        rows
    };
    assert_eq!(others(&world.screens.home.rows), before);
}

/// "The wants": the whole list whenever a row has changed. When a computer has sent new names, the new wants are told
/// before that. The other way round, the old picture would be asked for once more.
#[test]
fn a_new_picture_is_asked_for_once_and_the_old_one_never_again() {
    let mut world = painted_and_at_rest(1);
    let id = first(&world);
    let old = face(&world, &id);
    world.change_truth(|truth| {
        truth.fonsos.get_mut(&id).expect("it's there").picture = Some(Painting(40));
        truth.names_changed += 1;
    });
    world.draws_nothing = true;
    world.run(MINUTE);
    assert_eq!(world.asked_for_pictures(), 1);
    assert_eq!(face(&world, &id), old, "the last face stays meanwhile");
    world.draws_nothing = false;
    world.run(MINUTE);
    world.check_faces();
    assert_eq!(
        face(&world, &id).color,
        Some(Painting(40).color()),
        "the color changes with the picture"
    );
    assert_eq!(world.asked_for_pictures(), 1);
}

/// "The start": the folder and the store are read before the first batch goes out.
#[test]
fn after_a_start_the_first_rows_have_their_faces_and_nothing_is_drawn_or_asked_for() {
    let mut world = painted_and_at_rest(8);
    let home = |world: &World| {
        let rows = world.screens.home.rows.iter();
        rows.map(|row| (row.fonso.clone(), row.face.clone()))
            .collect::<Vec<_>>()
    };
    let faces = home(&world);
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.go_front_unopened();
    // No computer answers for the whole time.
    world.vanish(0, 0);
    world.screens.home.rows.clear();
    world.open();
    while world.screens.home.rows.is_empty() {
        world.core().store();
        world.core().turn();
        world.fetch();
    }
    assert_eq!(world.screens.batches[&View::Home], 1);
    assert_eq!(home(&world), faces);
    world.run(HOUR);
    world.come_back(0);
    world.run(MINUTE);
    world.check_faces();
    assert_eq!(world.brush.work(), [""; 0]);
    assert_eq!(world.asked_for_pictures(), 0);
}

/// "The folder": what isn't a finished picture goes at the start, and the folder is made if it isn't there.
#[test]
fn what_an_interrupted_app_has_left_in_the_folder_goes_at_the_next_start() {
    let mut world = painted(1);
    assert!(!world.pictures().exists());
    world.comes_to_rest();
    world.check_faces();
    let good = world.files();
    assert_eq!(good.len(), 1);
    world.end_core();
    let folder = world.pictures();
    let whole = named(&face(&world, &first(&world))).to_owned();
    // The app was ended while it wrote, the battery was empty before the phone had written all, and something strange.
    let short = Painting(3).file(phone_core::Mood::Neutral, SIZES.dock);
    for (name, bytes) in [
        (format!("{whole}.new"), 100),
        (short, 9),
        ("notes.txt".into(), 5),
    ] {
        fs::write(folder.join(name), vec![0; bytes]).expect("it's written");
    }
    world.open();
    world.run(MINUTE);
    assert_eq!(world.files(), good);
    world.check_faces();
}

/// "The drawing thread": it's there only while there is something to draw.
#[test]
fn there_is_a_drawing_thread_only_while_something_is_to_be_drawn() {
    let mut world = painted(3);
    world.draws_nothing = true;
    world.open();
    world.run(MINUTE);
    for left in (0..3).rev() {
        assert!(world.core().has_drawing_thread());
        assert!(world.core().draw(), "there is a picture to draw");
        assert!(!world.core().draw(), "one after the other");
        world.run(0);
        let rows = world.screens.home.rows.iter();
        let without = rows.filter(|row| row.face.file.is_none()).count();
        assert_eq!(without, left);
    }
    assert!(!world.core().has_drawing_thread());
    world.check_faces();
}

/// "The drawing thread": a panic costs one picture, and the record names the kind and nothing else.
#[test]
fn a_panic_in_the_library_costs_one_picture() {
    let mut world = painted(5);
    let id = first(&world);
    let bad = world.truth.fonsos[&id].picture.expect("it has one");
    let panics = &world.brush.panics;
    (panics.lock().expect("nobody panics with it")).insert(bad.fingerprint());
    world.comes_to_rest();
    world.check_pages();
    let without = |world: &World| {
        let rows = world.screens.home.rows.iter();
        let without = rows.filter(|row| row.face.file.is_none());
        without.map(|row| row.fonso.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(without(&world), [id.as_str()]);
    // Its color is known all the same.
    assert_eq!(face(&world, &id).color, Some(bad.color()));
    let (kind, version) = bad.kind();
    let note = Note::CannotBeDrawn {
        kind: kind.into(),
        version,
    };
    let count = |world: &World| notes(world).iter().filter(|its| **its == note).count();
    assert_eq!(count(&world), 1);
    // It isn't tried again, whatever the person does.
    world.go_back();
    world.run(MINUTE);
    world.go_front();
    world.run(HOUR);
    assert_eq!(count(&world), 1);
    // The next version of the library may have learned it.
    (world.brush.panics.lock().expect("nobody panics with it")).clear();
    world.end_core();
    world.open();
    world.run(MINUTE);
    assert_eq!(without(&world), [""; 0]);
}

/// "The store": a new mood is drawn from what `cache.db` has kept, also after a start, and no computer is asked.
#[test]
fn a_new_mood_is_drawn_from_the_store_and_the_old_face_stays_until_then() {
    let mut world = painted_and_at_rest(2);
    let id = first(&world);
    world.end_core();
    world.open();
    world.run(MINUTE);
    let calm = face(&world, &id);
    world.draws_nothing = true;
    world.change_truth(|truth| {
        truth.fonsos.get_mut(&id).expect("it's there").doing = Doing::Busy;
    });
    world.run(MINUTE);
    assert_eq!(face(&world, &id), calm, "it keeps its calm face");
    world.draws_nothing = false;
    world.run(0);
    world.check_faces();
    let busy = face(&world, &id);
    assert!(named(&busy).contains("-working-"));
    assert_eq!(busy.color, calm.color);
    assert_eq!(world.brush.work(), [named(&busy)]);
    assert_eq!(world.asked_for_pictures(), 0);

    // Android has thrown the store away. Then a computer is asked once more.
    world.end_core();
    let mut config = world.config();
    config.fresh_cache = true;
    world.open_with(config);
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&id).expect("it's there");
        fonso.doing = Doing::Idle(world_start());
    });
    world.run(MINUTE);
    world.check_faces();
    assert!(world.asked_for_pictures() > 0);
}

/// A moment that makes nobody sleepy.
fn world_start() -> i64 {
    crate::support::START
}

/// "The order": a file is gone before one with the same name is written.
#[test]
fn a_picture_that_had_to_go_and_is_needed_again_at_once_is_there() {
    let mut world = painted_and_at_rest(40);
    let ids: Vec<String> = (world.screens.home.rows.iter())
        .map(|row| row.fonso.to_string())
        .collect();
    // From one end of the dock to the other, so that the first ones are only shown and not made.
    choose(&mut world, &ids[0]);
    world.run(MINUTE);
    choose(&mut world, &ids[39]);
    world.run(MINUTE);
    let old = named(&face(&world, &ids[0])).to_owned();
    assert!(world.files().contains(&old));
    world.run(15 * DAY);
    // It goes when the app leaves, and in the same moment the person is back and looks for it.
    world.draws_nothing = true;
    world.go_back();
    world.run(0);
    world.go_front();
    choose(&mut world, &ids[0]);
    world.run(0);
    world.draws_nothing = false;
    world.run(MINUTE);
    assert!(world.brush.work().contains(&old), "it was drawn again");
    assert!(world.files().contains(&old));
    assert_eq!(named(&face(&world, &ids[0])), old);
}

/// "The computers": each new session counts, and a refusal is no answer.
#[test]
fn a_computer_that_has_refused_three_times_is_asked_again_in_its_next_session() {
    let mut world = painted(2);
    let refuses = Conduct::RefusesReadings(phone_core::Refusal::NotNow);
    world.behave(0, Service::Pictures, refuses);
    world.open();
    world.run(HOUR);
    assert_eq!(
        world.asked_for_pictures(),
        3,
        "at once, after 5 s and after 30 s"
    );
    world.break_session(0, 0);
    world.is_good_at(0, Service::Pictures);
    world.run(MINUTE);
    assert_eq!(world.asked_for_pictures(), 4);
    world.check_faces();
}

/// A service that was away for an update comes back without a new session.
#[test]
fn a_computer_that_offers_its_services_again_is_asked_again() {
    let mut world = painted(2);
    let refuses = Conduct::RefusesReadings(phone_core::Refusal::Updating);
    world.behave(0, Service::Pictures, refuses);
    world.open();
    world.run(HOUR);
    let (_, _, link) = world.last_numbers();
    world.is_good_at(0, Service::Pictures);
    world.say_late(Report::OperationsChanged(link), 0);
    world.run(MINUTE);
    assert_eq!(world.asked_for_pictures(), 4);
    world.check_faces();

    // While it's just being asked, the call goes on, and no second one follows.
    world.change_truth(|truth| {
        truth.hire(0);
    });
    world.delay = 5 * SECOND;
    while world.asked_for_pictures() == 4 {
        world.run(SECOND);
    }
    world.say_late(Report::OperationsChanged(link), 0);
    world.run(MINUTE);
    assert_eq!(world.asked_for_pictures(), 5);
    world.check_faces();
}

/// "The computers": a call that the end of a session has swallowed goes out again in the next one.
#[test]
fn a_call_that_ends_with_its_session_is_made_again_in_the_next() {
    let mut world = painted(1);
    world.behave(0, Service::Pictures, Conduct::Hangs);
    world.open();
    world.run(5 * SECOND);
    assert_eq!(world.asked_for_pictures(), 1);
    world.is_good_at(0, Service::Pictures);
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert_eq!(world.asked_for_pictures(), 2);
    // The library gives the first one up only now.
    world.run(MINUTE);
    assert_eq!(world.asked_for_pictures(), 2);
    world.check_faces();
}

/// "A file that can't be read": it's drawn once, however often the loss is told.
#[test]
fn a_file_that_cant_be_read_is_drawn_once_however_often_the_app_says_so() {
    let mut world = painted_and_at_rest(2);
    let id = first(&world);
    let name = named(&face(&world, &id)).to_owned();
    let says = |world: &mut World| world.signal(Signal::PictureGone(name.as_str().into()));
    // The file is as it should be.
    says(&mut world);
    world.run(0);
    assert_eq!(world.brush.work(), [""; 0]);

    let path = world.pictures().join(&name);
    fs::write(&path, b"not a picture").expect("it's written");
    world.is_slow = true;
    says(&mut world);
    says(&mut world);
    world.run(0);
    // By now it's drawn again, and a third view has just found the old one.
    says(&mut world);
    world.run(0);
    world.is_slow = false;
    world.run(0);
    assert_eq!(world.brush.work(), [name.as_str()]);
    assert!(is_whole(&world.pictures(), &name));
    world.check_faces();
}

/// A name from outside never becomes a path by itself.
#[test]
fn a_name_that_isnt_one_of_a_picture_here_touches_no_file() {
    let mut world = painted_and_at_rest(1);
    let strange = world.cache.path().join("strange");
    fs::write(&strange, b"something else").expect("it's written");
    let unknown = Painting(4).file(phone_core::Mood::Neutral, SIZES.dock);
    for name in ["../strange", "", "..", "/", &unknown] {
        world.signal(Signal::PictureGone(name.into()));
    }
    let turns = world.core_turns();
    world.run(MINUTE);
    assert_eq!(world.core_turns(), turns + 1, "nobody had to look");
    assert!(strange.exists());
    assert_eq!(world.brush.work(), [""; 0]);
}

// More than the list

/// The row has the same name before and after. In one batch, both changes together would be none, and the app would never
/// read the file again.
#[test]
fn an_app_that_is_slow_hears_of_the_loss_before_it_hears_of_the_new_picture() {
    let mut world = painted_and_at_rest(1);
    let id = first(&world);
    let name = named(&face(&world, &id)).to_owned();
    world.is_slow = true;
    // A batch waits, and another change behind it.
    for words in ["one", "two"] {
        world.change_truth(|truth| {
            truth.fonsos.get_mut(&id).expect("it's there").words = Some(words.into());
        });
        world.run(MINUTE);
    }
    fs::remove_file(world.pictures().join(&name)).expect("it was there");
    world.signal(Signal::PictureGone(name.as_str().into()));
    world.run(MINUTE);
    // Each batch that the app takes now, with the face in it.
    let mut faces = Vec::new();
    while let Some(given) = world.core().next(None) {
        world.screens.take(given);
        faces.push(face(&world, &id).file.as_deref() == Some(&*name));
        world.run(0);
    }
    assert_eq!(faces.first(), Some(&true));
    assert_eq!(faces.last(), Some(&true));
    assert!(faces.contains(&false), "nothing told it to read again");
}

#[test]
fn a_folder_that_is_emptied_while_the_app_runs_is_filled_again() {
    let mut world = painted_and_at_rest(5);
    let files = world.files();
    let looks = world.asked_for_pictures();
    world.loses_pictures(true);
    assert!(!world.pictures().exists());
    world.run(0);
    assert_eq!(world.files(), files);
    world.check_faces();
    assert_eq!(
        world.asked_for_pictures(),
        looks,
        "the genomes are in the store"
    );
}

/// The folder can't be made, because a file is in its place. A phone without any room says the same.
#[test]
fn on_a_full_storage_the_page_works_without_new_faces_and_gets_them_later() {
    let mut world = painted(3);
    fs::write(world.pictures(), b"in the way").expect("it's written");
    world.open();
    world.run(HOUR);
    world.check_pages();
    assert!(world.faces().iter().all(|face| face.file.is_none()));
    assert_eq!(world.brush.work().len(), 1, "one try is enough");
    let refusals = notes(&world).into_iter();
    let refusals = refusals.filter(|note| matches!(note, Note::PictureNotWritten(_)));
    assert_eq!(refusals.count(), 1);
    let is_full = world.screens.app.as_ref().map(|app| app.storage_full);
    assert_eq!(is_full, Some(false), "the person has lost nothing");

    fs::remove_file(world.pictures()).expect("it was there");
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(MINUTE);
    world.check_faces();
}

#[test]
fn a_store_that_takes_nothing_costs_no_face() {
    let mut world = painted(3);
    world.open();
    world.core().storage_fails(None);
    world.run(300);
    world.core().storage_fails(Some(phone_core::Error::Full));
    world.run(MINUTE);
    world.check_faces();
    // What couldn't be kept is fetched once more when it's needed.
    let id = first(&world);
    world.core().storage_fails(None);
    let looks = world.asked_for_pictures();
    world.change_truth(|truth| {
        truth.fonsos.get_mut(&id).expect("it's there").doing = Doing::Busy;
    });
    world.run(MINUTE);
    world.check_faces();
    assert_eq!(world.asked_for_pictures(), looks + 1);
}

#[test]
fn other_sizes_are_drawn_from_the_store_and_every_row_keeps_a_face() {
    let mut world = painted_and_at_rest(4);
    let looks = world.asked_for_pictures();
    world.draws_nothing = true;
    world.sizes = Sizes { dock: 31, ..SIZES };
    world.signal(Signal::Sizes(world.sizes));
    world.run(MINUTE);
    assert!(world.faces().iter().all(|face| face.file.is_some()));
    assert_eq!(world.screens.batches.get(&View::Home), None);
    world.draws_nothing = false;
    world.run(0);
    world.check_faces();
    assert_eq!(world.brush.work().len(), 4);
    assert_eq!(world.asked_for_pictures(), looks);
}

#[test]
fn whoever_asks_has_a_face_in_the_bell_and_on_its_page() {
    let mut world = painted_and_at_rest(2);
    let id = first(&world);
    world.change_truth(|truth| {
        truth.ask(&id);
    });
    world.show_fonso(&id);
    world.run(MINUTE);
    world.check_pages();
    world.check_faces();
    let names: BTreeSet<String> = (world.faces().iter())
        .map(|face| named(face).to_owned())
        .collect();
    let of_bell = |name: &&String| name.ends_with(&format!("-{}", SIZES.list));
    assert_eq!(names.iter().filter(of_bell).count(), 1);
}

/// The head of an open question has a size of its own, and nobody waits for it.
#[test]
fn an_open_question_and_an_open_approval_show_the_face_of_their_fonso() {
    let mut world = painted_and_at_rest(3);
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    let (mut question, mut card) = (String::new(), String::new());
    world.change_truth(|truth| {
        question = truth.ask(&ids[0]);
        card = truth.file_card(0, &ids[1], None);
    });
    world.run(MINUTE);
    world.brush.work();
    for (page, id) in [
        (
            OpenPage::Question {
                question: question.as_str().into(),
                sender: None,
            },
            &ids[0],
        ),
        (
            OpenPage::Approval(ApprovalKey {
                computer: key_of(0).as_str().into(),
                id: card.as_str().into(),
            }),
            &ids[1],
        ),
    ] {
        world.draws_nothing = true;
        world.open_page(page);
        world.run(MINUTE);
        let small = world.face_of_the_open_page().expect("a page is open");
        let name = named(&small);
        assert!(name.ends_with("-26") || name.ends_with("-20"), "{name}");
        world.draws_nothing = false;
        world.run(0);
        let right = world.face_of_the_open_page().expect("a page is open");
        let picture = world.truth.fonsos[id].picture.expect("it has one");
        let file = picture.file(phone_core::Mood::Waiting, SIZES.sheet);
        assert_eq!(named(&right), file);
        assert_eq!(right.color, Some(picture.color()));
        assert_eq!(world.brush.work(), [file]);
    }
    world.check_faces();
}

// Counted

#[test]
fn a_dock_that_moves_draws_nothing_twice_and_asks_for_nothing_twice() {
    let mut world = painted_and_at_rest(80);
    let ids: Vec<String> = (world.screens.home.rows.iter())
        .map(|row| row.fonso.to_string())
        .collect();
    let at_first = world.files();
    let mut drawn = Vec::new();
    for _ in 0..2 {
        for id in ids.iter().chain(ids.iter().rev()).step_by(3) {
            choose(&mut world, id);
            world.run(300);
            drawn.extend(world.brush.work());
        }
    }
    let files = world.files();
    let distinct: BTreeSet<String> = drawn.iter().cloned().collect();
    assert_eq!(distinct.len(), drawn.len(), "something was drawn twice");
    assert_eq!(at_first.len() + drawn.len(), files.len());
    let can_be_drawn = |truth: &Truth| {
        let pictures = truth.fonsos.values().filter_map(|fonso| fonso.picture);
        pictures.filter(|picture| picture.can_be_drawn()).count()
    };
    assert_eq!(files.len(), can_be_drawn(&world.truth), "one for each");
    let looks = world.asked_for_pictures();
    choose(&mut world, &ids[40]);
    world.run(HOUR);
    assert_eq!(world.asked_for_pictures(), looks);
}

#[test]
fn of_nine_new_fonsos_the_eight_that_can_be_drawn_are_two_calls_and_eight_pictures() {
    let mut world = painted(9);
    world.comes_to_rest_with_its_tally();
    // One of the nine is of a kind that can't be drawn here, so nobody asks for it.
    assert_eq!(world.asked_for_pictures(), 2);
    assert_eq!(world.brush.work().len(), 8);
}

// With real threads

/// Draws like the library, but stops at a gate first. Tells whether two ever drew at once.
struct Slow {
    gate: Arc<Gate>,
    draws: AtomicBool,
    threads: Mutex<BTreeSet<String>>,
}

impl Painter for Slow {
    fn draw(&self, drawing: &Drawing) -> Option<Vec<u8>> {
        assert!(!self.draws.swap(true, Ordering::SeqCst), "two at once");
        let name = std::thread::current().name().map(str::to_owned);
        (self.threads.lock().expect("nobody panics with it")).extend(name);
        self.gate.hang();
        let pixels = Library.draw(drawing);
        self.draws.store(false, Ordering::SeqCst);
        pixels
    }

    fn color(&self, genome: &[u8], kind: &str, version: u32) -> Option<Color> {
        Library.color(genome, kind, version)
    }
}

fn with_a_slow_library() -> (Test, Arc<Slow>) {
    let mut test = Test::new();
    test.paints = true;
    let slow = Arc::new(Slow {
        gate: test.gate.clone(),
        draws: AtomicBool::new(false),
        threads: Mutex::default(),
    });
    test.painter = slow.clone();
    (test, slow)
}

#[test]
fn a_whole_app_with_real_threads_draws_beside_its_loop_and_the_thread_goes() {
    let (mut test, slow) = with_a_slow_library();
    let handle = test.open(OnBoard::Serves);
    while test.screens.home.rows.len() < 3 {
        test.take_one(handle);
    }
    slow.gate.reached();
    // While a picture is being drawn, everything else goes on.
    let id = test.command(handle, Kind::Show(View::Bell));
    test.end_of(handle, id);
    // The look into the folder of the documents at the start has a thread, too, which can still be there on a slow machine.
    until("only the one that draws is left beside the loop", || {
        test.look(handle).threads == 3
    });
    slow.gate.open();
    let all_faces = |test: &Test| {
        let mut rows = test.screens.home.rows.iter();
        rows.all(|row| row.face.file.is_some())
    };
    while !all_faces(&test) {
        test.take_one(handle);
    }
    until("the thread goes", || test.look(handle).threads == 2);
    test.cores.close(handle);
    let threads = slow.threads.lock().expect("nobody panics with it");
    assert_eq!(*threads, BTreeSet::from(["core-pictures".to_owned()]));
    let folder = test.cache.path().join("pictures");
    for row in &test.screens.home.rows {
        assert!(is_whole(&folder, named(&row.face)));
    }
    let priority = |note: &Note| matches!(note, Note::DrawsAmongTheOthers(_));
    let notes = test.notes.lock().expect("nobody panics with it");
    assert!(!notes.iter().any(priority), "it stands behind the others");
}

/// The core ends while the library draws. The thread ends its picture, and what it has drawn isn't written any more: the
/// next core may have read the folder already.
#[test]
fn the_end_of_the_core_in_the_middle_of_a_drawing_leaves_no_thread_and_no_file() {
    let (mut test, slow) = with_a_slow_library();
    let handle = test.open(OnBoard::Serves);
    while test.screens.home.rows.len() < 3 {
        test.take_one(handle);
    }
    slow.gate.reached();
    let cores = test.cores.clone();
    let closes = std::thread::spawn(move || cores.close(handle));
    until("the core is closed for everybody else", || {
        test.cores.look(handle).is_none()
    });
    assert!(!closes.is_finished(), "a thread is still there");
    slow.gate.open();
    closes.join().expect("no panic");
    assert!(!test.cache.path().join("pictures").exists());
}

/// A library that never comes back can't be ended from outside. The core ends all the same.
#[test]
fn a_library_that_hangs_holds_up_the_end_for_two_seconds_at_most() {
    let (mut test, slow) = with_a_slow_library();
    let handle = test.open(OnBoard::Serves);
    while test.screens.home.rows.len() < 3 {
        test.take_one(handle);
    }
    slow.gate.reached();
    let cores = test.cores.clone();
    let closes = std::thread::spawn(move || cores.close(handle));
    until("the time that a core gets to go is over", || {
        test.clock.advance(SECOND / 10);
        closes.is_finished()
    });
    closes.join().expect("no panic");
    // Whoever opens the next one gets it, and the thread of the first does no harm when it wakes up at last.
    test.painter = Arc::new(Library);
    let next = test.open(OnBoard::Serves);
    let all_faces = |test: &Test| {
        let rows = &test.screens.home.rows;
        test.screens.home.facts.is_some()
            && rows.len() == 3
            && rows.iter().all(|row| row.face.file.is_some())
    };
    while !all_faces(&test) {
        if test.cant_open() {
            // The other threads of the first core may need a moment to give the store back.
            test.command(next, Kind::KeysAgain);
        }
        test.take_later(next);
    }
    slow.gate.open();
    test.cores.close(next);
}
