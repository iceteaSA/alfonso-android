//! Photos with an answer and with a question back, from the chosen photo to what a computer has recorded.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use phone_core::phone_question::{
    Field, NoPhoto, Notice, PhotoProblem, PhotosOf, State, What, Why,
};
use phone_core::{End, Error, NotRun, OnQuestion, Refused, View};

use crate::asked::How;
use crate::changing::Manner;
use crate::person::answer_on;
use crate::support::{DAY, HOUR, MINUTE, Random, SECOND, cases};
use crate::world::{World, member_of};

const KIB: u64 = 1024;

/// A phone that is paired with the first two of three computers. A Fonso on the first one has asked something, and the page
/// of that is open.
pub fn on_a_question() -> (World, String, String) {
    let mut world = World::new(3, 1);
    world.truth.asked.takes_photos = true;
    world.join(member_of(0..2));
    let (mut fonso, mut id) = (String::new(), String::new());
    world.change_truth(|truth| {
        fonso = truth.hire(0);
        truth.hire(1);
        id = truth.ask(&fonso);
    });
    world.open();
    world.run(MINUTE);
    world.open_question(&id);
    world.run(MINUTE);
    assert_eq!(world.question().state, State::Open);
    (world, fonso, id)
}

/// Goes on until a piece of a photo is on its way.
#[track_caller]
fn until_a_piece_flies(world: &mut World) {
    for _ in 0..200 {
        if (world.flying.values()).any(|flying| flying.call.operation == "attachment.append") {
            return;
        }
        world.run(20);
    }
    panic!("no piece has left");
}

/// The photos of the only answer or question back that a computer has recorded.
#[track_caller]
fn recorded(world: &World) -> &[String] {
    let [said] = &world.truth.asked.said[..] else {
        panic!("{:?}", world.truth.asked.said);
    };
    world.check_the_recorded_photos();
    &said.photos
}

fn types_a_question_back(world: &mut World) {
    let number = world.question().back.as_ref().expect("a field").number;
    let text = world.new_words("Back");
    world.on_question(OnQuestion::Typed {
        field: Field::Back,
        number,
        text,
    });
}

fn asks_back(world: &mut World) {
    types_a_question_back(world);
    let page = world.question().number;
    world.on_question(OnQuestion::AskBack { page });
}

#[test]
fn an_answer_takes_its_photos_along_to_a_new_computer_and_to_an_older_one() {
    for is_old in [false, true] {
        let (mut world, _, id) = on_a_question();
        if is_old {
            world.truth.asked.photos.old.insert("0".to_owned());
            // A computer says how it takes photos when a session begins.
            world.break_sessions(0);
            world.run(10 * SECOND);
        }
        let photos = [200, 60, 1].map(|kib| world.adds_a_photo(PhotosOf::Answer, kib * KIB));
        world.run(SECOND);
        assert_eq!(world.ids_on_the_page(PhotosOf::Answer), photos);
        let words = world.type_answer();
        world.send_the_answer();
        until_a_piece_flies(&mut world);
        let sending = world.question().sending.expect("it's on its way");
        assert_eq!(sending.brings_photos.expect("photos").of, 3);
        assert!(sending.can_be_taken_back);
        assert!(world.truth.asked.said.is_empty());
        world.run(20 * SECOND);
        assert_eq!(world.question().notice, Some(Notice::AnswerSent));
        let sent = photos.map(|photo| world.digest_of_photo(&photo));
        assert_eq!(recorded(&world), sent);
        assert_eq!(world.truth.asked.ended[&id].how, How::Answered(words));
        world.check_all_photos();
        assert!(world.outgoing_files().is_empty());
    }
}

#[test]
fn a_question_back_takes_its_own_photos_and_leaves_those_of_the_answer() {
    let (mut world, ..) = on_a_question();
    let of_answer = world.adds_a_photo(PhotosOf::Answer, 30 * KIB);
    let of_back = world.adds_a_photo(PhotosOf::Back, 30 * KIB);
    world.run(SECOND);
    asks_back(&mut world);
    world.run(20 * SECOND);
    assert_eq!(recorded(&world), [world.digest_of_photo(&of_back)]);
    assert_eq!(world.ids_on_the_page(PhotosOf::Back), []);
    assert_eq!(world.ids_on_the_page(PhotosOf::Answer), [of_answer]);
    world.check_all_photos();
    assert_eq!(world.outgoing_files().len(), 1);
}

#[test]
fn a_tap_on_a_page_without_the_last_photo_asks_nothing() {
    let (mut world, ..) = on_a_question();
    types_a_question_back(&mut world);
    world.settle();
    world.asks_from_the_page_before(30 * KIB);
    world.run(20 * SECOND);
    assert!(world.truth.asked.said.is_empty());
    let page = world.question();
    assert_eq!((&page.state, page.sending), (&State::Open, None));
    assert_eq!(world.ids_on_the_page(PhotosOf::Back).len(), 1);
    let number = world.question().number;
    world.on_question(OnQuestion::AskBack { page: number });
    world.run(20 * SECOND);
    assert_eq!(recorded(&world).len(), 1);
}

/// The page opens without what is half written, because nobody can wait for a storage for ever. As long as the person does
/// nothing there, everything is still on the storage.
#[test]
fn a_page_that_could_not_read_its_words_writes_nothing_over_them() {
    let (mut world, _, id) = on_a_question();
    let photo = world.adds_a_photo(PhotosOf::Answer, 30 * KIB);
    let words = world.type_answer();
    world.run(5 * SECOND);
    world.show(View::Home);
    world.run(SECOND);
    world.end_core();
    world.open();
    world.run(SECOND);
    world
        .core()
        .storage_fails(Some(Error::System("broken".into())));
    world.open_question(&id);
    world.run(10 * SECOND);
    assert_eq!(world.question().state, State::Open);
    assert_eq!(answer_on(world.question()), None);
    // From now on it could write.
    world.core().storage_fails(None);
    world.change_truth(|_| {});
    world.go_back();
    world.run(MINUTE);
    world.go_front();
    world.show(View::Home);
    world.run(MINUTE);
    world.open_question(&id);
    world.run(5 * SECOND);
    assert_eq!(answer_on(world.question()), Some(words));
    assert_eq!(world.ids_on_the_page(PhotosOf::Answer), [photo]);
}

#[test]
fn photos_go_to_the_new_computer_when_the_fonso_moves_meanwhile() {
    let (mut world, fonso, id) = on_a_question();
    let photo = world.adds_a_photo(PhotosOf::Answer, 300 * KIB);
    let words = world.type_answer();
    world.run(SECOND);
    world.send_the_answer();
    until_a_piece_flies(&mut world);
    world.change_truth(|truth| truth.moves_on(&fonso, 1, false));
    world.run(20 * SECOND);
    assert!(world.truth.asked.said.is_empty(), "the Fonso is held back");
    world.change_truth(|truth| truth.moves_on(&fonso, 1, false));
    world.run(30 * SECOND);
    assert_eq!(recorded(&world), [world.digest_of_photo(&photo)]);
    let ended = &world.truth.asked.ended[&id];
    assert_eq!((ended.at, &ended.how), (1, &How::Answered(words)));
    world.check_all_photos();
}

#[test]
fn as_long_as_the_photos_are_on_their_way_the_answer_can_be_taken_back() {
    let (mut world, ..) = on_a_question();
    let photo = world.adds_a_photo(PhotosOf::Answer, 300 * KIB);
    let words = world.type_answer();
    world.run(SECOND);
    world.send_the_answer();
    until_a_piece_flies(&mut world);
    let beside = world.photos_on_the_page(PhotosOf::Answer).expect("photos");
    assert_eq!(beside.can_add, Err(NoPhoto::OnItsWay));
    let command = world.takes_the_photo_out(PhotosOf::Answer, &photo);
    world.settle();
    let not_now = End::Refused(Refused::NotNow);
    assert_eq!(world.screens.ends.get(&command), Some(&not_now));

    world.on_question(OnQuestion::Recall);
    world.settle();
    let page = world.question();
    assert_eq!((&page.state, &page.notice), (&State::Open, &None));
    assert_eq!(answer_on(page), Some(words));
    assert_eq!(world.ids_on_the_page(PhotosOf::Answer), [photo]);
    let calls = |world: &World| world.truth.asked.photos.calls;
    world.run(SECOND);
    let before = calls(&world);
    world.run(10 * MINUTE);
    assert_eq!(calls(&world), before, "nobody waits for the photos");
    assert!(world.truth.asked.said.is_empty());

    // What is there of them is still good.
    world.send_the_answer();
    world.run(20 * SECOND);
    assert_eq!(recorded(&world).len(), 1);
}

#[test]
fn without_all_photos_nothing_is_answered_and_everything_stands_in_its_field() {
    let (mut world, ..) = on_a_question();
    let photos = [20, 30].map(|kib| world.adds_a_photo(PhotosOf::Answer, kib * KIB));
    let words = world.type_answer();
    world.run(SECOND);
    let second = world.photos_on_the_page(PhotosOf::Answer).expect("photos");
    let name = second.photos[1].stored_as.to_string();
    std::fs::remove_file(world.outgoing.path().join(name)).expect("it was there");
    world.send_the_answer();
    world.run(20 * SECOND);
    assert!(world.truth.asked.said.is_empty());
    let page = world.question();
    let without = Notice::NotDone(What::Answer, Why::WithoutPhotos);
    assert_eq!((&page.state, &page.notice), (&State::Open, &Some(without)));
    assert_eq!(answer_on(page), Some(words));
    let beside = world.photos_on_the_page(PhotosOf::Answer).expect("photos");
    let problems: Vec<_> = beside
        .photos
        .iter()
        .map(|its| its.problem.clone())
        .collect();
    assert_eq!(problems, [None, Some(PhotoProblem::NotOnThePhone)]);

    world.takes_the_photo_out(PhotosOf::Answer, &photos[1]);
    world.run(SECOND);
    world.send_the_answer();
    world.run(20 * SECOND);
    assert_eq!(recorded(&world), [world.digest_of_photo(&photos[0])]);
}

#[test]
fn four_are_the_most_and_a_full_phone_takes_none() {
    let (mut world, ..) = on_a_question();
    world.core().storage_fails(Some(Error::Full));
    let lost = world.adds_a_photo(PhotosOf::Answer, KIB);
    world.settle();
    assert_eq!(
        world.end_of_photo(&lost),
        Some(&End::Refused(Refused::StorageFull))
    );
    assert_eq!(world.ids_on_the_page(PhotosOf::Answer), []);
    world.core().storage_fails(None);
    let photos = [1; 5].map(|kib| world.adds_a_photo(PhotosOf::Answer, kib * KIB));
    world.settle();
    for photo in &photos[..4] {
        assert_eq!(world.end_of_photo(photo), Some(&End::Done));
    }
    let enough = End::Refused(Refused::Photo(NoPhoto::Enough));
    assert_eq!(world.end_of_photo(&photos[4]), Some(&enough));
    assert_eq!(world.ids_on_the_page(PhotosOf::Answer), photos[..4]);
}

/// Its computer is there and never answers for the question. That's how a page looks for longest.
#[test]
fn a_page_that_looks_for_its_question_asks_nobody_in_the_back_and_seldom_in_front() {
    let (mut world, ..) = on_a_question();
    world.looks_get_lost = true;
    world.open_question("ask_9999");
    world.run(HOUR);
    let before = world.asked_for_questions();
    world.run(HOUR);
    let in_front = world.asked_for_questions() - before;
    // Two computers, each about once a minute.
    assert!((100..=125).contains(&in_front), "{in_front}");

    world.go_back();
    let before = world.asked_for_questions();
    world.run(DAY);
    assert_eq!(world.asked_for_questions(), before);
    world.looks_get_lost = false;
    world.go_front();
    world.run(3 * SECOND);
    let asked = world.asked_for_questions() - before;
    assert!((1..=4).contains(&asked), "{asked} at the return");
    assert!(matches!(world.question().state, State::Gone { .. }));
}

/// The app ends at one point after the other. The answer is recorded with both photos, or everything stands in its field.
#[test]
fn the_app_can_end_at_every_point_of_the_way() {
    let (mut was_taken, mut was_kept) = (0, 0);
    for steps in 0..90 {
        let (mut world, _, id) = on_a_question();
        let photos = [150, 20].map(|kib| world.adds_a_photo(PhotosOf::Answer, kib * KIB));
        let words = world.type_answer();
        world.run(SECOND);
        world.send_the_answer();
        for _ in 0..steps / 3 {
            world.run(SECOND / 10);
        }
        world.half_settle(steps % 3 * 4);
        world.end_core();
        world.open();
        world.run(MINUTE);
        if world.truth.asked.ended.contains_key(&id) {
            assert_eq!(recorded(&world).len(), 2, "after {steps}");
            was_taken += 1;
        } else {
            assert_eq!(world.question().state, State::Open, "after {steps}");
            assert_eq!(answer_on(world.question()), Some(words), "after {steps}");
            assert_eq!(
                world.ids_on_the_page(PhotosOf::Answer),
                photos,
                "after {steps}"
            );
            was_kept += 1;
        }
        world.check_all_photos();
    }
    assert!(was_taken > 0 && was_kept > 0, "{was_taken}, {was_kept}");
}

fn any_manner(random: &mut Random) -> Manner {
    match random.below(9) {
        0 => Manner::DoesNotRun(NotRun::NoConnection),
        1 => Manner::Vanishes,
        2..5 => Manner::LosesTheAnswer,
        5 => Manner::Slow(random.between(0, 15 * SECOND)),
        6 => Manner::Late(random.between(0, 15 * SECOND)),
        7 => Manner::Refuses("provider_unavailable"),
        _ => Manner::FindsOut,
    }
}

/// The person does something with the photos of the open question.
fn does_something_with_photos(world: &mut World) {
    let of = world
        .random
        .one_of(&[PhotosOf::Answer, PhotosOf::Answer, PhotosOf::Back]);
    match world.random.below(16) {
        0..5 => {
            for _ in 0..1 + world.random.below(4) {
                let size = match world.random.below(5) {
                    0 => 1 + world.random.below(1_000),
                    // Just one piece of an older computer, or a byte more or less.
                    1 => 47_612 + world.random.below(3),
                    2 | 3 => world.random.below(200 * 1024) + 1,
                    _ => world.random.below(300 * 1024) + 1,
                };
                let photo = world.adds_a_photo(of, size as u64);
                if world.random.once_in(8) {
                    world.adds_the_same_photo(of, &photo);
                }
            }
        }
        5..8 => {
            // Mostly one that stands there already, and then both go.
            let there = world.ids_on_the_page(of).into_iter().next();
            let there = there.filter(|_| !world.random.once_in(8));
            if let Some(photo) = there.or_else(|| world.any_earlier_photo()) {
                world.adds_the_same_photo(of, &photo);
                if of == PhotosOf::Answer {
                    world.run(SECOND);
                    world.type_answer();
                    world.send_the_answer();
                }
            }
        }
        8 => {
            let there = world.ids_on_the_page(of);
            if !there.is_empty() {
                let photo = there[world.random.below(there.len())].clone();
                world.takes_the_photo_out(of, &photo);
            }
        }
        9..12 => {
            if answer_on(world.question()).is_none() || world.random.once_in(4) {
                world.type_answer();
            }
            let span = world.random.between(0, SECOND);
            world.run(span);
            world.send_the_answer();
        }
        12 | 13 => {
            world.settle();
            let has_field = |world: &World| {
                let page = world.screens.question.as_ref();
                page.is_some_and(|(_, page)| page.back.is_some())
            };
            if has_field(world) && !world.random.once_in(3) {
                for _ in 0..1 + world.random.below(3) {
                    world.adds_a_photo(PhotosOf::Back, 5_000);
                }
                world.run(SECOND);
            }
            if has_field(world) {
                if world.random.once_in(3) {
                    types_a_question_back(world);
                    world.settle();
                    return world.asks_from_the_page_before(10_000);
                }
                asks_back(world);
            }
        }
        _ => world.on_question(OnQuestion::Recall),
    }
}

/// The person has read a document and written on it, and now answers the question about it, with a photo.
fn answers_about_the_document(world: &mut World) {
    let open: Vec<String> = (world.truth.open_questions())
        .map(|(id, ..)| id.clone())
        .collect();
    let reviews = &world.truth.asked.reviews;
    let Some(id) = open.into_iter().find(|id| reviews.contains_key(id)) else {
        return;
    };
    world.open_question(&id);
    world.run(2 * SECOND);
    if world.person_is_on(View::Question) {
        world.adds_a_photo(PhotosOf::Answer, 20_000);
        world.run(SECOND);
        world.type_answer();
        world.send_the_answer();
    }
}

/// One thing that happens while somebody answers with photos.
fn anything(world: &mut World) {
    let at = world.random.below(2);
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    let fonso = ids[world.random.below(ids.len())].clone();
    // Whoever has opened a document mostly stays there for a while.
    let is_at_notes = world.view == View::Notes && !world.random.once_in(6);
    if world.truth.notes && (is_at_notes || world.random.once_in(8)) && !world.is_stopped() {
        if is_at_notes && world.random.once_in(5) {
            return answers_about_the_document(world);
        }
        return world.goes_on_with_the_notes();
    }
    match world.random.below(40) {
        0..3 => {
            let goals = if world.random.once_in(5) { 3 } else { 2 };
            let to = world.random.below(goals);
            let stays = world.random.once_in(3);
            world.change_truth(|truth| truth.moves_on(&fonso, to, stays));
            // Now and then a move takes longer than anybody waits with an answer.
            let id = world.truth.fonsos[&fonso].questions.keys().next().cloned();
            let is_moving = world.truth.fonsos[&fonso].goes_to.is_some();
            if let Some(id) = id.filter(|_| is_moving)
                && world.random.once_in(3)
            {
                world.open_question(&id);
                world.run(2 * SECOND);
                if world.person_is_on(View::Question) {
                    world.type_answer();
                    world.send_the_answer();
                    world.run(4 * MINUTE);
                }
            }
        }
        3 => {
            let is_frozen = world.truth.fonsos[&fonso].goes_to.is_some();
            let open = world.truth.fonsos[&fonso].questions.keys().next().cloned();
            if let Some(id) = open.filter(|_| !is_frozen) {
                let how = How::Answered(format!("Somebody else says {}", world.truth.number()));
                world.notes_about_photos(format!("somebody answers {id}"));
                world.change_truth(|truth| truth.end_question(&id, how));
            }
        }
        4 | 5 => {
            world.change_truth(|truth| {
                if truth.open_questions().count() < 6 {
                    truth.ask(&fonso);
                }
            });
        }
        6 | 7 => {
            let manner = any_manner(&mut world.random);
            world.manners.insert(at, manner);
        }
        8..11 => {
            world.manners.remove(&at);
        }
        11 => {
            let after = world.random.between(0, 10 * SECOND);
            world.break_session(at, after);
        }
        12 => world.vanish(at, 0),
        13..15 => world.come_back(at),
        15 | 16 => {
            let steps = world.random.below(8);
            world.half_settle(steps);
            world.notes_about_photos("the app ends".to_owned());
            world.end_core();
            world.open();
        }
        17 => world.looks_get_lost ^= true,
        18 => {
            // Nothing can be written for a while. The page is there already, because this switch fails readings, too, and a full
            // disk doesn't do that.
            if world.person_is_on(View::Question) {
                world.notes_about_photos("the app has a full phone".to_owned());
                world.core().storage_fails(Some(Error::Full));
                for _ in 0..3 {
                    if world.person_is_on(View::Question) {
                        does_something_with_photos(world);
                    }
                    let span = world.random.between(0, 3 * SECOND);
                    world.run(span);
                }
                world.core().storage_fails(None);
                world.notes_about_photos("the app has room again".to_owned());
            }
        }
        19 if world.random.once_in(2) => world.truth.asked.photos.loses_the_next = true,
        19 => world.truth.asked.photos.are_full ^= true,
        20 => world.truth.asked.photos.damages_the_next = true,
        21 if world.random.once_in(4) => {
            // What is there of a photo is gone after a day. Often a tap was taken back just before, in the middle of its photos.
            let has_photos = world.person_is_on(View::Question)
                && (world.photos_on_the_page(PhotosOf::Answer))
                    .is_some_and(|its| its.can_add.is_ok());
            if has_photos {
                world.adds_a_photo(PhotosOf::Answer, 300_000);
                world.run(SECOND);
                world.type_answer();
                world.send_the_answer();
                let span = world.random.between(100, SECOND);
                world.run(span);
                world.on_question(OnQuestion::Recall);
                world.run(SECOND);
            }
            let question = has_photos.then(|| world.question().question.to_string());
            // Now and then a page stays open, whatever it waits for.
            if world.random.once_in(2) {
                world.show(View::Home);
            }
            world.go_back();
            world.run(MINUTE);
            let asked = world.asked_for_questions();
            let span = if world.random.once_in(2) {
                DAY + HOUR
            } else {
                world.truth.asked.photos.lose_all();
                HOUR
            };
            world.run(span);
            assert_eq!(world.asked_for_questions(), asked, "nobody looks at a page");
            world.go_front();
            if let Some(question) = question {
                world.open_question(&question);
            }
            world.run(5 * SECOND);
            if has_photos && world.person_is_on(View::Question) {
                world.send_the_answer();
            }
        }
        _ => {
            let is_on_a_page = world.person_is_on(View::Question) && world.view == View::Question;
            if is_on_a_page && !world.random.once_in(7) {
                return does_something_with_photos(world);
            }
            let open: Vec<String> = (world.truth.open_questions())
                .map(|(id, ..)| id.clone())
                .collect();
            if !open.is_empty() {
                let id = open[world.random.below(open.len())].clone();
                world.open_question(&id);
                // Now and then the person is quicker than the storage.
                if !world.random.once_in(4) {
                    world.run(2 * SECOND);
                }
            }
        }
    }
}

#[test]
fn whatever_happens_each_recorded_answer_has_the_photos_that_the_person_saw() {
    // In how many worlds each thing has come up.
    let seen = Mutex::new(BTreeMap::<String, u32>::new());
    cases("each_recorded_answer_has_the_photos", 80, |case| {
        let mut world = World::new(3, case);
        world.join(member_of(0..2));
        world.truth.asked.takes_photos = true;
        if case % 3 == 0 {
            world.truth.asked.photos.old.insert("1".to_owned());
        }
        world.change_truth(|truth| {
            truth.notes = case % 2 == 0;
            for at in 0..2 {
                let fonso = truth.hire(at);
                truth.ask(&fonso);
                truth.ask(&fonso);
            }
        });
        world.open();
        world.run(5 * SECOND);
        let mut here = BTreeSet::new();
        for _ in 0..150 {
            anything(&mut world);
            let span = match world.random.below(10) {
                0..5 => world.random.between(0, SECOND),
                5..9 => world.random.between(0, 15 * SECOND),
                _ => world.random.between(0, 4 * MINUTE),
            };
            world.run(span);
            world.follows_the_photos("goes on");
            world.check_the_recorded_photos();
            if let Some((_, page)) = &world.screens.question {
                if page.sending.is_some_and(|its| its.brings_photos.is_some()) {
                    here.insert("photos on their way".to_owned());
                }
                if let Some(Notice::NotDone(what, why)) = &page.notice {
                    here.insert(format!("{what:?}: {why:?}"));
                }
            }
        }
        world.truth.asked.photos.are_full = false;
        world.is_well();
        world.run(12 * MINUTE);
        world.follows_the_photos("is well");
        // What was copied and never told goes at the next start, when it's older than an hour.
        world.end_core();
        world.run(2 * HOUR);
        world.go_front_unopened();
        world.open();
        world.run(2 * MINUTE);
        world.change_truth(|truth| {
            let away = truth.fonsos.iter().filter(|(_, its)| its.at == 2);
            let away: Vec<String> = away.map(|(id, _)| id.clone()).collect();
            for id in away {
                truth.arrives(&id, 0);
            }
        });
        world.run(MINUTE);
        world.check_that_no_answer_was_taken_twice();
        world.check_all_photos();

        for said in &world.truth.asked.said {
            let what = if said.is_answer { "answer" } else { "back" };
            let count = said.photos.len();
            here.insert(format!("{what} with {count}"));
            if count > 0 {
                here.insert(format!("{what} with photos"));
            }
            let each: BTreeSet<_> = said.photos.iter().collect();
            if each.len() < count {
                here.insert("the same twice".to_owned());
            }
        }
        let with_notes = world.truth.asked.done.iter().any(|(_, _, params)| {
            params.get("reviewRound").is_some() && params.get("attachments").is_some()
        });
        if with_notes {
            here.insert("a verdict with notes and photos".to_owned());
        }
        here.extend(world.truth.asked.photos.seen.iter().cloned());
        let mut seen = seen.lock().expect("nobody panics with it");
        for what in here {
            *seen.entry(what).or_default() += 1;
        }
    });
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    let seen = seen.into_inner().expect("nobody panics with it");
    // Each of these comes up in at least ten of the 80 worlds, so that another order of the random steps can't take it away. What is
    // rarer needs a situation of its own here, or the world of another crate that asks for it.
    println!("{seen:#?}");
    // That an upload has expired or is unknown on the way is said too rarely here to be asked for. The world of `chat-files` asks for
    // both.
    for what in [
        "photos on their way",
        "answer with 0",
        "answer with 1",
        "answer with 4",
        "back with photos",
        "the same twice",
        "a verdict with notes and photos",
        "goes on",
        "attachment_digest_mismatch",
        "answer attachment_unknown",
        "Answer: Moving",
        "Answer: WithoutPhotos",
    ] {
        assert!(seen.contains_key(what), "never seen: {what} in {seen:?}");
    }
}
