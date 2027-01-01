//! A Fonso moves to another computer while the person answers its question.
//!
//! The old computer holds the Fonso back, then the new one has it, and all that time the person sees one answer that's on its
//! way. In the end it was taken once, by the computer that runs the Fonso, or the page says that it wasn't.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use phone_core::phone_changes::{Keep, KeepForLater, Tap};
use phone_core::phone_feature::{Boxed, Facts, WhereNow};
use phone_core::phone_question::{AnsweredBy, Field, Notice, Settled, State, What, Why};
use phone_core::{End, Kind, NotRun, OnQuestion, Refusal, View};
use serde_json::Value;

use crate::asked::How;
use crate::changing::Manner;
use crate::computer::Service;
use crate::noting::Listener;
use crate::person::answer_on;
use crate::support::{MINUTE, Random, SECOND, cases};
use crate::truth::{At, box_of, name_of};
use crate::world::{Conduct, World, member_of};

/// A phone that is paired with the first two of three computers. A Fonso on the first one has asked something, and the page
/// of that is open.
fn on_a_question() -> (World, String, String) {
    let mut world = World::new(3, 1);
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

/// The Fonso begins to move to this computer, or comes to the end of its move.
fn moves(world: &mut World, fonso: &str, to: At) {
    world.change_truth(|truth| truth.moves_on(fonso, to, false));
}

fn stays_after_all(world: &mut World, fonso: &str) {
    world.change_truth(|truth| truth.moves_on(fonso, 0, true));
}

fn is_answered(world: &World, by: AnsweredBy) -> bool {
    matches!(
        &world.question().state,
        State::Settled(Settled::Answered { by: Some(its), .. }) if *its == by
    )
}

fn waits_for_a_move(world: &World) -> bool {
    let sending = world.question().sending;
    sending.is_some_and(|sending| sending.waits_for_a_move)
}

/// The answer was taken once, by this computer, and the page says so.
#[track_caller]
fn was_taken_by(world: &World, at: At, id: &str, words: &str) {
    assert!(
        is_answered(world, AnsweredBy::Here),
        "{:?}",
        world.question()
    );
    let ended = &world.truth.asked.ended[id];
    assert_eq!((ended.at, &ended.how), (at, &How::Answered(words.into())));
    assert_eq!(world.truth.asked.answers.len(), 1);
    world.check_what_was_done();
}

#[test]
fn an_answer_gets_through_a_move_by_itself() {
    let (mut world, fonso, id) = on_a_question();
    let words = world.type_answer();
    moves(&mut world, &fonso, 1);
    world.send_the_answer();
    world.run(2 * SECOND);
    assert_eq!(world.question().state, State::Sending);
    assert!(!waits_for_a_move(&world), "most moves are over by then");
    world.run(8 * SECOND);
    assert!(waits_for_a_move(&world));
    assert_eq!(answer_on(world.question()), Some(words.clone()));
    moves(&mut world, &fonso, 1);
    world.run(20 * SECOND);
    was_taken_by(&world, 1, &id, &words);
    assert_eq!(world.question().notice, Some(Notice::AnswerSent));
}

/// The lists don't know the move yet when the answer goes out, because their computer is slow to tell it.
#[test]
fn an_answer_to_a_question_that_has_just_left_finds_it() {
    let (mut world, fonso, id) = on_a_question();
    let words = world.type_answer();
    world.on_question(OnQuestion::Send {
        page: world.question().number,
    });
    world.run(SECOND);
    let page = world.question().number;
    world.truth.arrives(&fonso, 1);
    world.on_question(OnQuestion::Send { page });
    world.settle();
    world.tell_truth();
    world.run(30 * SECOND);
    was_taken_by(&world, 1, &id, &words);
}

#[test]
fn a_move_that_is_given_up_lets_the_old_computer_take_it() {
    let (mut world, fonso, id) = on_a_question();
    let words = world.type_answer();
    moves(&mut world, &fonso, 1);
    world.send_the_answer();
    world.run(10 * SECOND);
    stays_after_all(&mut world, &fonso);
    world.run(10 * SECOND);
    was_taken_by(&world, 0, &id, &words);
}

/// The person moves the Fonso away because they switch the old computer off.
#[test]
fn an_old_computer_that_goes_away_holds_nothing_up() {
    let (mut world, fonso, id) = on_a_question();
    let words = world.type_answer();
    moves(&mut world, &fonso, 1);
    world.send_the_answer();
    world.run(4 * SECOND);
    world.vanish(0, 0);
    moves(&mut world, &fonso, 1);
    world.run(MINUTE);
    was_taken_by(&world, 1, &id, &words);
}

#[test]
fn a_move_that_takes_too_long_gives_the_words_back() {
    let (mut world, fonso, id) = on_a_question();
    let words = world.type_answer();
    moves(&mut world, &fonso, 1);
    world.send_the_answer();
    world.run(170 * SECOND);
    assert_eq!(world.question().state, State::Sending);
    world.run(20 * SECOND);
    let page = world.question();
    assert_eq!(page.state, State::Open);
    let too_long = Notice::NotDone(What::Answer, Why::Moving);
    assert_eq!(page.notice, Some(too_long));
    assert_eq!(answer_on(page), Some(words.clone()));
    // Nothing is still on its way that could surprise them.
    moves(&mut world, &fonso, 1);
    world.run(10 * MINUTE);
    assert!(world.truth.asked.answers.is_empty());
    assert_eq!(world.question().state, State::Open);
    world.send_the_answer();
    world.run(MINUTE);
    was_taken_by(&world, 1, &id, &words);
}

fn moves_to_an_unpaired_computer() -> (World, String) {
    let (mut world, fonso, _) = on_a_question();
    let words = world.type_answer();
    moves(&mut world, &fonso, 2);
    world.send_the_answer();
    world.run(5 * SECOND);
    moves(&mut world, &fonso, 2);
    world.run(20 * SECOND);
    (world, words)
}

#[test]
fn a_fonso_that_goes_where_this_phone_is_not_paired_gives_the_words_back_at_once() {
    let (world, words) = moves_to_an_unpaired_computer();
    let page = world.question();
    let away = Notice::NotDone(What::Answer, Why::MovedAway);
    assert_eq!(page.notice, Some(away), "{page:?}");
    assert!(world.truth.asked.answers.is_empty());
    let stands = answer_on(page).into_iter();
    let own = page.own_words.iter().map(|own| own.text.to_string());
    assert!(stands.chain(own).any(|its| its == words), "{page:?}");
}

/// The computer that took the answer has lost its reply, and then the question moved with it.
#[test]
fn an_answer_that_was_taken_before_the_move_is_never_given_to_the_new_computer() {
    let (mut world, fonso, id) = on_a_question();
    let words = world.type_answer();
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.send_the_answer();
    world.run(SECOND);
    world.change_truth(|truth| truth.arrives(&fonso, 1));
    world.run(MINUTE);
    let ended = &world.truth.asked.ended[&id];
    assert_eq!((ended.at, &ended.how), (1, &How::Answered(words)));
    assert_eq!(world.truth.asked.answers.len(), 1);
    assert!(
        is_answered(&world, AnsweredBy::Here),
        "{:?}",
        world.question()
    );
}

#[test]
fn another_device_that_was_quicker_after_the_move_is_named() {
    let (mut world, fonso, id) = on_a_question();
    world.type_answer();
    moves(&mut world, &fonso, 1);
    world.send_the_answer();
    world.run(5 * SECOND);
    moves(&mut world, &fonso, 1);
    world.change_truth(|truth| truth.end_question(&id, How::Answered("Somebody else".into())));
    world.run(30 * SECOND);
    assert!(is_answered(&world, AnsweredBy::Elsewhere));
    assert_eq!(world.question().notice, Some(Notice::AlreadyAnswered));
    assert!(world.truth.asked.answers.is_empty());
}

/// A worker doesn't move, and its question can be answered where it was asked.
#[test]
fn the_question_of_a_worker_stays_behind() {
    let (mut world, fonso, _) = on_a_question();
    let mut id = String::new();
    world.change_truth(|truth| id = truth.a_worker_asks(&fonso));
    world.run(5 * SECOND);
    world.open_question(&id);
    world.run(5 * SECOND);
    moves(&mut world, &fonso, 1);
    world.run(5 * SECOND);
    let first = world.type_answer();
    moves(&mut world, &fonso, 1);
    world.run(MINUTE);
    assert_eq!(world.question().state, State::Open);
    world.send_the_answer();
    world.run(10 * SECOND);
    was_taken_by(&world, 0, &id, &first);
}

#[test]
fn what_waits_for_a_move_can_be_taken_back() {
    let (mut world, fonso, _) = on_a_question();
    let words = world.type_answer();
    moves(&mut world, &fonso, 1);
    world.send_the_answer();
    world.run(5 * SECOND);
    let sending = world.question().sending.expect("it's on its way");
    assert!(sending.can_be_taken_back && sending.waits_for_a_move);
    world.on_question(OnQuestion::Recall);
    world.run(SECOND);
    let page = world.question();
    assert_eq!((&page.state, &page.notice), (&State::Open, &None));
    assert_eq!(answer_on(page), Some(words));
    moves(&mut world, &fonso, 1);
    world.run(10 * MINUTE);
    assert!(world.truth.asked.answers.is_empty());
}

#[test]
fn asking_back_putting_off_and_dismissing_get_through_as_well() {
    for what in [What::AskBack, What::Keep, What::Dismiss] {
        let (mut world, fonso, id) = on_a_question();
        moves(&mut world, &fonso, 1);
        match what {
            What::AskBack => {
                let number = world.question().back.as_ref().expect("a field").number;
                world.on_question(OnQuestion::Typed {
                    field: Field::Back,
                    number,
                    text: "Why?".into(),
                });
                let page = world.question().number;
                world.on_question(OnQuestion::AskBack { page });
            }
            What::Keep => world.on_question(OnQuestion::Keep),
            _ => {
                for _ in 0..2 {
                    let page = world.question().number;
                    world.on_question(OnQuestion::Dismiss { page });
                    world.run(600);
                }
            }
        }
        world.run(10 * SECOND);
        assert!(waits_for_a_move(&world), "{what:?}");
        moves(&mut world, &fonso, 1);
        world.run(20 * SECOND);
        assert_eq!(world.question().sending, None, "{what:?}");
        assert_eq!(world.question().notice, None, "{what:?}");
        let asked = &world.truth.asked;
        assert_eq!(asked.done.len(), 1, "{what:?}: {:?}", asked.done);
        assert_eq!(asked.done[0].0, 1, "{what:?}");
        match what {
            What::AskBack => assert_eq!(asked.threads[&id].len(), 1),
            What::Keep => assert!(asked.kept.contains_key(&id)),
            _ => assert_eq!(asked.ended[&id].how, How::Dismissed),
        }
    }
}

/// The bell has no page that could show how it stands. Its command only hears the end.
#[test]
fn a_tap_in_the_bell_follows_its_fonso_too() {
    let (mut world, fonso, id) = on_a_question();
    world.show(View::Bell);
    world.run(SECOND);
    moves(&mut world, &fonso, 1);
    let tap = Tap::KeepForLater(KeepForLater {
        question: id.clone(),
        keep: Keep::Yes(None),
    });
    let command = world.command_at(0, Kind::Tap(tap));
    world.run(5 * SECOND);
    moves(&mut world, &fonso, 1);
    world.run(20 * SECOND);
    assert_eq!(world.screens.ends.get(&command), Some(&End::Done));
    assert!(world.truth.asked.kept.contains_key(&id));
}

/// The app ends at one point after the other in the middle of a move, and the answer is taken or it stands in its field.
#[test]
fn the_app_can_end_at_every_point_of_a_move() {
    let (mut was_taken, mut was_kept) = (0, 0);
    for steps in 0..120 {
        let (mut world, fonso, id) = on_a_question();
        let words = world.type_answer();
        world.run(SECOND);
        moves(&mut world, &fonso, 1);
        world.send_the_answer();
        world.run(5 * SECOND);
        moves(&mut world, &fonso, 1);
        // The world goes on by a tenth of a second each time, so that all steps of the way are met.
        for _ in 0..steps / 3 {
            world.run(SECOND / 10);
        }
        world.half_settle(steps % 3 * 4);
        world.end_core();
        world.open();
        world.run(4 * MINUTE);
        match world.truth.asked.ended.get(&id) {
            Some(ended) => {
                assert_eq!((ended.at, &ended.how), (1, &How::Answered(words)));
                // If the last core had heard its end, this page was opened on a closed question and doesn't say who it was.
                let is_elsewhere = is_answered(&world, AnsweredBy::Elsewhere);
                let is_settled = matches!(world.question().state, State::Settled(_));
                assert!(
                    is_settled && !is_elsewhere,
                    "after {steps}: {:?}",
                    world.question()
                );
                was_taken += 1;
            }
            None => {
                assert_eq!(world.question().state, State::Open, "after {steps}");
                assert_eq!(answer_on(world.question()), Some(words), "after {steps}");
                was_kept += 1;
            }
        }
        world.check_what_was_done();
    }
    assert!(was_taken > 0 && was_kept > 0, "{was_taken}, {was_kept}");
}

fn any_manner(random: &mut Random) -> Manner {
    match random.below(8) {
        0 => Manner::DoesNotRun(NotRun::NoConnection),
        1 => Manner::Vanishes,
        2 | 3 => Manner::LosesTheAnswer,
        4 => Manner::Slow(random.between(0, 15 * SECOND)),
        5 => Manner::Late(random.between(0, 15 * SECOND)),
        6 => Manner::DoesNotRun(NotRun::NotReady),
        _ => Manner::FindsOut,
    }
}

/// One thing that happens while Fonsos move and the person is on the page of a question.
fn anything(world: &mut World) {
    let at = world.random.below(2);
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    let fonso = ids[world.random.below(ids.len())].clone();
    if world.truth.notes && world.random.once_in(4) && !world.is_stopped() {
        return world.goes_on_with_the_notes();
    }
    match world.random.below(24) {
        0..7 => {
            // Now and then to the computer that the phone isn't paired with.
            let goals = if world.random.once_in(5) { 3 } else { 2 };
            let to = world.random.below(goals);
            let stays = world.random.once_in(3);
            world.change_truth(|truth| truth.moves_on(&fonso, to, stays));
        }
        7 => {
            let is_frozen = world.truth.fonsos[&fonso].goes_to.is_some();
            let open = world.truth.fonsos[&fonso].questions.keys().next().cloned();
            if let Some(id) = open.filter(|_| !is_frozen) {
                let number = world.truth.number();
                let how = How::Answered(format!("Somebody else says {number}"));
                world.change_truth(|truth| truth.end_question(&id, how));
            }
        }
        8 => {
            world.change_truth(|truth| {
                if truth.open_questions().count() < 6 {
                    truth.ask(&fonso);
                }
            });
        }
        9 if world.random.once_in(2) => {
            world.change_truth(|truth| {
                if truth.of_workers.len() < 2 {
                    truth.a_worker_asks(&fonso);
                }
            });
        }
        9 | 10 => {
            let manner = any_manner(&mut world.random);
            world.manners.insert(at, manner);
        }
        11 | 12 => {
            world.manners.remove(&at);
        }
        13 => {
            let after = world.random.between(0, 10 * SECOND);
            world.break_session(at, after);
        }
        14 => world.vanish(at, 0),
        15 | 16 => world.come_back(at),
        17 => {
            let steps = world.random.below(8);
            world.half_settle(steps);
            world.end_core();
            world.open();
        }
        18 => world.looks_get_lost ^= true,
        _ => {
            let is_on_a_page = world.screens.question.is_some() && world.view == View::Question;
            if is_on_a_page && !world.random.once_in(5) {
                return world.does_something_with_the_question();
            }
            let open: Vec<String> = (world.truth.open_questions())
                .map(|(id, ..)| id.clone())
                .collect();
            if !open.is_empty() {
                let id = open[world.random.below(open.len())].clone();
                world.open_question(&id);
                world.run(2 * SECOND);
            }
        }
    }
}

#[test]
fn whatever_happens_during_moves_each_answer_is_taken_once_or_it_was_not_sent() {
    let seen = Mutex::new(BTreeSet::new());
    let observe = |world: &World| {
        if let Some((_, page)) = &world.screens.question {
            let mut seen = seen.lock().expect("nobody panics with it");
            if page.sending.is_some_and(|sending| sending.waits_for_a_move) {
                seen.insert("waits for a move".to_owned());
            }
            if let Some(Notice::NotDone(What::Answer, why)) = &page.notice {
                seen.insert(format!("{why:?}"));
            }
            if page.notice == Some(Notice::AnswerSent) {
                seen.insert("sent".to_owned());
            }
        }
    };
    cases("whatever_happens_during_moves", 150, |case| {
        let mut world = World::new(3, case);
        world.join(member_of(0..2));
        world.change_truth(|truth| {
            // In every second world each Fonso has a document, and answers go with notes on it.
            truth.notes = case % 2 == 0;
            for at in 0..2 {
                let fonso = truth.hire(at);
                truth.ask(&fonso);
                truth.a_worker_asks(&fonso);
            }
        });
        world.open();
        world.run(5 * SECOND);
        for _ in 0..150 {
            anything(&mut world);
            let span = match world.random.below(10) {
                0..4 => world.random.between(0, SECOND),
                4..9 => world.random.between(0, 15 * SECOND),
                _ => world.random.between(0, 4 * MINUTE),
            };
            world.run(span);
            observe(&world);
        }
        world.is_well();
        world.run(4 * MINUTE);
        world.check_pages();
        world.check_that_no_answer_was_taken_twice();
        // Whatever is open is found where it is by now, and can be answered.
        let open: Vec<_> = (world.truth.open_questions())
            .map(|(id, _, at, _)| (id.clone(), at))
            .collect();
        for (id, at) in open.into_iter().filter(|(_, at)| *at < 2) {
            world.open_question(&id);
            world.run(10 * SECOND);
            assert_eq!(world.question().state, State::Open, "{id}");
            let words = world.type_answer();
            world.send_the_answer();
            world.run(30 * SECOND);
            let ended = &world.truth.asked.ended[&id];
            assert_eq!((ended.at, &ended.how), (at, &How::Answered(words)));
            assert!(is_answered(&world, AnsweredBy::Here), "{id}");
        }
        world.show(View::Home);
        world.run(MINUTE);
        if world.truth.notes {
            world.check_what_was_written();
            let done = &world.truth.asked.done;
            let with_notes = |(_, operation, params): &(At, &str, Value)| {
                *operation == "ask.persist_answer" && params.get("reviewRound").is_some()
            };
            if done.iter().any(with_notes) {
                let mut seen = seen.lock().expect("nobody panics with it");
                seen.insert("sent with notes".to_owned());
            }
        }
        world.check_what_was_done();
    });
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    // The random moves needn't land on an unpaired computer while an answer is on its way.
    observe(&moves_to_an_unpaired_computer().0);
    let seen = seen.into_inner().expect("nobody panics with it");
    for what in [
        "waits for a move",
        "sent",
        "sent with notes",
        "Moving",
        "MovedAway",
    ] {
        assert!(seen.contains(what), "never seen: {what} in {seen:?}");
    }
}

/// A page may say where a Fonso is, or that its move can still be stopped, only as long as a computer says so in its present session.
#[test]
fn the_features_know_where_a_fonso_is_only_as_long_as_a_computer_says_it() {
    let heard: Arc<Mutex<Arc<Facts>>> = Arc::default();
    let its = heard.clone();
    let mut world = World::new(2, 1);
    world.join(member_of(0..1));
    world.features = Arc::new(move || vec![Boxed::new(Listener(its.clone()))]);
    let mut fonso = String::new();
    world.change_truth(|truth| fonso = truth.hire(0));
    world.open();
    world.run(MINUTE);
    let now = |fonso: &str| {
        let facts = heard.lock().expect("nobody panics with it").clone();
        facts.fonso(&fonso.into()).expect("it's known").now.clone()
    };
    let is_at_home = WhereNow {
        on: Some(box_of(0).as_str().into()),
        moves: None,
    };
    assert_eq!(now(&fonso), is_at_home);

    // It moves to a computer that this phone isn't paired with.
    moves(&mut world, &fonso, 1);
    world.run(5 * SECOND);
    let its = now(&fonso);
    assert_eq!(its.on, is_at_home.on);
    let way = its.moves.expect("it moves");
    let name = way.to_name.map(|its| its.name.to_string());
    let expected = (Some(box_of(0)), Some(box_of(1)), Some(name_of(1)));
    let text = |its: Option<Arc<str>>| its.map(|its| its.to_string());
    assert_eq!((text(way.from), text(way.to), name), expected);

    // The computer has something new to say about it, and can't.
    let refuses = Conduct::RefusesReadings(Refusal::NotNow);
    world.behave(0, Service::Places, refuses);
    moves(&mut world, &fonso, 1);
    world.run(5 * SECOND);
    assert_eq!(now(&fonso), WhereNow::default(), "it may have arrived");
    world.is_good_at(0, Service::Places);
    world.run(2 * MINUTE);
    assert_eq!(text(now(&fonso).on), Some(box_of(1)));

    // Nobody answers any more, and then one does again.
    world.vanish(0, SECOND);
    world.run(MINUTE);
    assert_eq!(now(&fonso), WhereNow::default(), "nobody says it now");
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(text(now(&fonso).on), Some(box_of(1)));
}
