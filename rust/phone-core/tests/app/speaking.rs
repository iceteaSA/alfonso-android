//! Voice messages all the way: from the held button through the recorder, the storage and the computer into the field, whatever happens
//! in between.

mod form;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use phone_core::phone_feature::Offers;
use phone_core::phone_notes::{Document, Draft, DraftId, Field as NoteField, Writes};
use phone_core::phone_question::{Answering, Field as Words};
use phone_core::phone_voice::{Stopped, Strip, Why};
use phone_core::{
    Announced, Away, Field, Kind, NotRun, OnLeaving, OnNotes, OnQuestion, OnVoice, Order, Report,
    Said, Selected, Sequence, View, WhySignedOut, WritingField,
};
use serde_json::json;

use crate::asked::How;
use crate::changing::Manner;
use crate::chats::talking;
use crate::photographing::on_a_question;
use crate::speaker::Ends;
use crate::support::{HOUR, MINUTE, SECOND, cases};
use crate::talks::{ROOM, with_a_room};
use crate::truth::{Written, key_of};
use crate::world::World;

/// The person has the chat of the first Fonso open.
fn speaking(case: u64) -> (World, String) {
    let (mut world, ids) = talking(1, 1, case);
    let ada = ids[0].clone();
    world.speaks_with(1);
    world.looks_into(&ada);
    goes_on(&mut world, 5);
    (world, ada)
}

/// So many seconds go by, and the screens do what they do by themselves.
fn goes_on(world: &mut World, seconds: i64) {
    for _ in 0..seconds {
        world.run(SECOND);
        world.screens_follow();
    }
}

/// The person says one word, for two seconds.
fn says(world: &mut World) -> phone_core::phone_voice::RecordingId {
    let id = world.holds_the_button().expect("there's a button");
    goes_on(world, 2);
    world.command(Kind::Voice(OnVoice::LetGo(id.clone())));
    id
}

fn warm_ups(world: &World) -> u32 {
    *world.tally.looks.get("media.prepare").unwrap_or(&0)
}

#[test]
fn media_prepare_answers_do_not_affect_recording_or_transcription() {
    for (case, refusal) in [
        None,
        Some("busy"),
        Some("unknown_method"),
        Some("late"),
        Some("silent"),
    ]
    .into_iter()
    .enumerate()
    {
        let (mut world, ada) = speaking(40 + case as u64);
        let session = world
            .living_session(0)
            .expect("the Fonso's computer is here");
        world.orders = Some(Vec::new());
        world.looks_get_lost = refusal.is_some();
        let id = world.holds_the_button().expect("there's a button");
        world.settle();
        world.screens_follow();
        world.looks_get_lost = false;
        assert!(matches!(world.strip(&ada), Some(Strip::Recording { .. })));
        assert_eq!(warm_ups(&world), 1);
        assert_eq!(world.jobs(), 0);
        let look = world
            .orders
            .as_ref()
            .unwrap()
            .iter()
            .find_map(|order| match order {
                Order::LookInSession {
                    look,
                    computer,
                    session: used,
                    call,
                    time,
                } if call.operation == "media.prepare" => {
                    assert_eq!(computer.as_str(), key_of(0));
                    assert_eq!((*used, *time), (session, 5 * SECOND));
                    assert_eq!(call.service, "colliculus");
                    assert_eq!(call.params, r#"{"kind":"transcribe"}"#);
                    Some(*look)
                }
                _ => None,
            })
            .expect("the warm-up is a query pinned to the current session");

        match refusal {
            Some("late" | "silent") => assert!(world.looks.remove(&look)),
            Some(code) => world.has_looked(
                look,
                Some(Said::Refused {
                    code: code.into(),
                    detail: None,
                    message: None,
                }),
                Some(session),
            ),
            None => {}
        }
        goes_on(&mut world, 2);
        assert!(matches!(world.strip(&ada), Some(Strip::Recording { .. })));
        world.command(Kind::Voice(OnVoice::LetGo(id)));
        goes_on(&mut world, 10);
        assert_eq!(world.in_the_field(&ada), "spoken1");
        if refusal == Some("late") {
            world.report(Report::Looked(
                look,
                Some(Said::Body(b"{}".to_vec())),
                Some(session),
            ));
            goes_on(&mut world, 1);
        }
        assert_eq!(world.strip(&ada), None);
        assert_eq!(world.in_the_field(&ada), "spoken1");
        assert_eq!(world.jobs(), 1);
        assert_eq!(world.speaker.studios[&0].choices, 1);
        assert_eq!(warm_ups(&world), 1);
    }
}

#[test]
fn media_prepare_is_not_sent_offline_or_when_known_absent() {
    for offline in [false, true] {
        let (mut world, ada) = speaking(48);
        let old = world.living_session(0).unwrap();
        if offline {
            world.vanish(0, 0);
        } else {
            world.report(Report::Offers(
                old,
                Announced {
                    offers: Offers::new(phone_core::phone_voice::NEEDED, true),
                    ..Announced::default()
                },
            ));
        }
        goes_on(&mut world, 1);
        assert_eq!(world.living_session(0), (!offline).then_some(old));
        world.orders = Some(Vec::new());
        let id = world
            .holds_the_button()
            .expect("the microphone is still offered");
        goes_on(&mut world, 2);
        assert!(matches!(world.strip(&ada), Some(Strip::Recording { .. })));
        if offline {
            world.come_back(0);
        }
        goes_on(&mut world, 5);
        assert!(world.living_session(0).is_some());
        world.command(Kind::Voice(OnVoice::LetGo(id)));
        goes_on(&mut world, 10);
        assert_eq!(world.in_the_field(&ada), "spoken1");
        assert_eq!(world.jobs(), 1);
        assert_eq!(warm_ups(&world), 0);
        assert!(!world.orders.as_ref().unwrap().iter().any(|order| {
            matches!(order, Order::LookInSession { call, .. } if call.operation == "media.prepare")
        }), "no query was ordered, even one the driver would drop");
    }
}

#[test]
fn spelling_hints_follow_the_question_but_not_its_draft_or_follow_up() {
    let mut world = World::new(1, 21);
    let mut id = String::new();
    world.change_truth(|truth| {
        let fonso = truth.hire(0);
        id = truth.ask(&fonso);
        let mut record = truth.asked.record(&id, 1, &fonso);
        record["question"] = json!("What should fonso run? PrivateQuestionSentinel");
        record["context"] = json!("Use Basalt for the sample.");
        record["options"][0]["description"] = json!("Includes CortexKit");
        record["thread"] = json!([{"who": "user", "text": "Claude", "atMs": 5}]);
        truth.asked.for_others.insert(id.clone(), (0, record));
    });
    world.speaks_with(1);
    world.speaker.studios.get_mut(&0).unwrap().terms = Some(json!([
        {"text": "Atlas", "weight": 1},
        {"text": "Basalt", "weight": 0.1}
    ]));
    world.open();
    goes_on(&mut world, 5);
    world.open_question(&id);
    goes_on(&mut world, 5);
    let Some(Answering::Plain { words, .. }) = &world.question().answering else {
        panic!("the question should have an answer field");
    };
    world.on_question(OnQuestion::Typed {
        field: Words::Words,
        number: words.number,
        text: "Alfonso and Atlas".into(),
    });
    goes_on(&mut world, 1);
    world.says_into(
        WritingField::Question(id.as_str().into(), Words::Words),
        None,
    );
    goes_on(&mut world, 10);
    let jobs = &world.speaker.studios[&0].jobs;
    assert_eq!(jobs.len(), 1);
    assert_eq!(warm_ups(&world), 1, "a question's recording warms up");
    assert_eq!(
        jobs.values().next().unwrap().bias["terms"],
        json!([
            {"text": "Basalt", "weight": 0.1},
            {"text": "Fonso", "weight": 1.0},
            {"text": "CortexKit", "weight": 1.0},
            {"text": "Atlas", "weight": 1}
        ])
    );
}

#[test]
fn spelling_hints_do_not_use_a_changed_room_reply_or_its_draft() {
    let mut world = with_a_room(&[8]);
    world.change_truth(|truth| {
        for (seq, words) in [(7, "Fonso"), (8, "CortexKit")] {
            truth.written.insert(
                (ROOM.into(), seq),
                Written {
                    by: None,
                    on: None,
                    words: words.into(),
                },
            );
        }
    });
    world.speaks_with(1);
    world.show_room(ROOM);
    goes_on(&mut world, 5);
    let field = Field::Room(ROOM.into());
    for (answers, text) in [(7, ""), (8, "Alfonso")] {
        let draft = world.command_at(
            0,
            Kind::Draft {
                field: field.clone(),
                text: text.into(),
                edition: 0,
                cursor: None,
                answers: Some(answers),
                urgent: false,
            },
        );
        goes_on(&mut world, 1);
        assert_eq!(world.screens.ends.get(&draft), Some(&phone_core::End::Done));
        assert_eq!(
            world.room().facts().answers.as_ref().map(|reply| reply.seq),
            Some(answers)
        );
    }
    world.says_into(WritingField::Message(field), None);
    goes_on(&mut world, 10);
    let jobs = &world.speaker.studios[&0].jobs;
    assert_eq!(jobs.len(), 1);
    assert_eq!(warm_ups(&world), 1, "a room's recording warms up");
    assert_eq!(
        jobs.values().next().unwrap().bias["terms"],
        json!([{"text": "Mila", "weight": 1}])
    );
}

#[test]
fn what_was_said_stands_in_the_field_and_goes_with_the_message() {
    let (mut world, ada) = speaking(1);
    let id = says(&mut world);
    goes_on(&mut world, 1);
    assert_eq!(world.strip(&ada), Some(Strip::Working(id)));
    goes_on(&mut world, 10);
    assert_eq!(world.strip(&ada), None);
    assert_eq!(world.in_the_field(&ada), "spoken1");
    assert_eq!(world.recordings_on_the_disk().len(), 1, "until it's sent");
    // The person says some more, and it comes behind the first words.
    says(&mut world);
    goes_on(&mut world, 10);
    assert_eq!(world.in_the_field(&ada), "spoken1 spoken2");
    world.sends_the_words();
    goes_on(&mut world, 10);
    assert_eq!(world.in_the_field(&ada), "");
    assert!(world.recordings_on_the_disk().is_empty());
    assert_eq!(world.jobs(), 2);
    world.nothing_is_lost();
}

#[test]
fn a_phone_refused_live_keeps_its_voice_recording_with_the_failure() {
    let (mut world, ada) = speaking(1);
    world.speaker.studios.get_mut(&0).unwrap().takes = MINUTE;
    let id = says(&mut world);
    goes_on(&mut world, 10);
    assert_eq!(world.strip(&ada), Some(Strip::Working(id.clone())));
    let link = world.last_numbers_of_links().unwrap();
    world.refuses_phone.insert(0, Away::RemovedByComputer);
    world.report(Report::LinkAway(link, Some(Away::RemovedByComputer)));
    world.break_session(0, 0);
    goes_on(&mut world, 2);
    assert!(
        matches!(world.strip(&ada), Some(Strip::Failed { id: its, failure }) if its == id && failure.why == Why::NotPaired)
    );
    assert_eq!(world.recordings_on_the_disk().len(), 1);
}

#[test]
fn a_computer_without_an_open_page_can_turn_speech_into_text_while_another_is_slow() {
    let (mut world, ids) = talking(3, 1, 567);
    world.speaks_with(3);
    world.speaker.studios.get_mut(&0).unwrap().prefers_local = true;
    world.speaker.studios.get_mut(&2).unwrap().has_local_model = true;
    let fonso = &ids[0];
    world.looks_into(fonso);
    goes_on(&mut world, 5);
    assert!(world.living_session(1).is_some() && world.living_session(2).is_some());
    world.manners.insert(1, Manner::Slow(20 * SECOND));
    says(&mut world);
    goes_on(&mut world, 8);
    assert_eq!(world.in_the_field(fonso), "spoken1");
    for (at, studio) in &world.speaker.studios {
        assert_eq!(studio.choices, 1, "computer {at}");
        assert_eq!(studio.jobs.len(), usize::from(*at == 2), "computer {at}");
        if *at != 0 {
            assert_eq!(studio.word_lists, 0, "computer {at}");
        }
    }
}

/// The recording is all that there is of these words.
#[test]
fn what_isnt_text_yet_when_the_phone_leaves_is_counted_as_lost() {
    let (mut world, ada) = speaking(1);
    let id = says(&mut world);
    goes_on(&mut world, 1);
    assert_eq!(world.strip(&ada), Some(Strip::Working(id)));
    world.command(Kind::Leave(OnLeaving::Ask));
    world.settle();
    world.remove_phone();
    world.run(SECOND);
    let app = world.screens.app.as_ref().expect("the first page");
    let told = app.signed_out.expect("the person has to know");
    assert_eq!((told.why, told.recordings), (WhySignedOut::ByThePerson, 1));
    assert!(world.recordings_on_the_disk().is_empty());
}

/// Pulled away, or cancelled while it's turned into text: then nobody has said anything.
#[test]
fn what_is_thrown_away_leaves_nothing_behind() {
    let (mut world, ada) = speaking(2);
    let id = world.holds_the_button().expect("there's a button");
    goes_on(&mut world, 2);
    world.command(Kind::Voice(OnVoice::Discard(id)));
    goes_on(&mut world, 5);
    assert_eq!(world.strip(&ada), None);
    assert_eq!(world.jobs(), 0);

    world.speaker.studios.get_mut(&0).expect("it's there").takes = MINUTE;
    let id = says(&mut world);
    goes_on(&mut world, 10);
    world.command(Kind::Voice(OnVoice::Discard(id)));
    goes_on(&mut world, 5);
    assert_eq!(world.strip(&ada), None);
    let ends = world.speaker.studios[&0].jobs.values().map(|its| its.end);
    assert_eq!(ends.collect::<Vec<_>>(), [Ends::Cancelled]);
    goes_on(&mut world, 60);
    assert_eq!(world.in_the_field(&ada), "");
    assert!(world.recordings_on_the_disk().is_empty());
}

/// The words come into the field of their chat, although the person has left it long ago.
#[test]
fn leaving_the_chat_changes_nothing() {
    let (mut world, ids) = talking(1, 2, 3);
    world.speaks_with(1);
    world.looks_into(&ids[0]);
    goes_on(&mut world, 5);
    says(&mut world);
    world.looks_into(&ids[1]);
    goes_on(&mut world, 15);
    assert_eq!(world.strip(&ids[1]), None);
    world.looks_into(&ids[0]);
    goes_on(&mut world, 3);
    assert_eq!(world.in_the_field(&ids[0]), "spoken1");
}

/// Every single moment at which the app can end: it's cut off after so many steps of the loop and of the storage. What was said is
/// text in the end, and it's paid for once.
#[test]
fn whenever_the_app_ends_the_words_come_and_are_paid_for_once() {
    for steps in (0..120).step_by(3) {
        let (mut world, ada) = speaking(100 + steps);
        let id = world.holds_the_button().expect("there's a button");
        goes_on(&mut world, 2);
        world.command(Kind::Voice(OnVoice::LetGo(id)));
        for _ in 0..steps {
            world.half_settle(1);
            world.screens_follow();
            world.run_the_world(200);
        }
        world.the_app_ends();
        world.go_front_unopened();
        world.open();
        world.looks_into(&ada);
        goes_on(&mut world, 3);
        world.nothing_is_lost();
        assert_eq!(world.jobs(), 1, "after {steps} steps");
        assert_eq!(world.in_the_field(&ada), "spoken1", "after {steps} steps");
    }
}

/// The app ends while the person still speaks. What was said until then is offered, and nothing goes out before they want it.
#[test]
fn what_was_said_before_the_app_has_ended_is_offered() {
    let (mut world, ada) = speaking(4);
    let id = world.holds_the_button().expect("there's a button");
    goes_on(&mut world, 3);
    world.the_app_ends();
    world.go_front_unopened();
    world.open();
    world.looks_into(&ada);
    goes_on(&mut world, 5);
    let why = Stopped::AppEnded;
    let stopped = Strip::Stopped {
        id: id.clone(),
        why,
    };
    assert_eq!(world.strip(&ada), Some(stopped));
    assert_eq!(world.jobs(), 0);
    world.command(Kind::Voice(OnVoice::Use(id)));
    goes_on(&mut world, 10);
    assert_eq!(world.in_the_field(&ada), "spoken1");
}

#[test]
fn a_clock_set_ahead_does_not_erase_a_fresh_recording() {
    let (mut world, ada) = speaking(4);
    let id = world.holds_the_button().expect("there's a button");
    goes_on(&mut world, 3);
    world.the_app_ends();
    let files = world.recordings_on_the_disk();
    assert!(!files.is_empty(), "the stopped app left a recording");
    world.clock.set_real(world.real() + 2 * 24 * HOUR);
    world.go_front_unopened();
    world.open();
    world.looks_into(&ada);
    goes_on(&mut world, 5);
    assert_eq!(
        world.strip(&ada),
        Some(Strip::Stopped {
            id,
            why: Stopped::AppEnded
        })
    );
    assert_eq!(world.recordings_on_the_disk(), files);
}

#[test]
fn a_young_recording_survives_random_date_changes_between_app_starts() {
    for seed in 0..16 {
        let (mut world, ada) = speaking(9_000 + seed);
        let id = world.holds_the_button().expect("there's a button");
        goes_on(&mut world, 3);
        world.the_app_ends();
        for _ in 0..3 {
            let jump = world.random.between(2 * 24 * HOUR, 3 * 24 * HOUR);
            world.sets_the_clock_ahead(jump);
            world.go_front_unopened();
            world.open();
            world.looks_into(&ada);
            goes_on(&mut world, 5);
            assert_eq!(
                world.strip(&ada),
                Some(Strip::Stopped {
                    id: id.clone(),
                    why: Stopped::AppEnded
                })
            );
            world.the_app_ends();
        }
        if world.random.once_in(2) {
            world.starts += 1;
            // A boot makes the new date count; unlike an app restart, it can put the recording past its day.
            world.clock.reboot(1_000, world.real() + SECOND);
            world.go_front_unopened();
            world.open();
            world.looks_into(&ada);
            goes_on(&mut world, 5);
            assert!(world.strip(&ada).is_none());
        }
    }
}

/// Everything on the page of the storage is cleared again and again, from the first sound to the words in the field.
#[test]
fn clearing_the_storage_takes_no_recording() {
    let (mut world, ada) = speaking(6);
    let clears = |world: &mut World| {
        world.command(Kind::Clear(crate::settings::clearable()));
    };
    let id = world.holds_the_button().expect("there's a button");
    goes_on(&mut world, 2);
    clears(&mut world);
    goes_on(&mut world, 1);
    world.command(Kind::Voice(OnVoice::LetGo(id)));
    for _ in 0..100 {
        clears(&mut world);
        world.half_settle(1);
        world.screens_follow();
        world.run_the_world(200);
    }
    goes_on(&mut world, 3);
    world.nothing_is_lost();
    assert_eq!(world.in_the_field(&ada), "spoken1");
}

/// Whichever answer gets lost, the same recording never costs twice. The toy computer refuses to begin a second job for it.
#[test]
fn a_lost_answer_costs_nothing() {
    for manner in [
        Manner::LosesTheAnswer,
        Manner::Vanishes,
        Manner::DoesNotRun(NotRun::NoConnection),
    ] {
        for operation in [
            "route.select",
            "media.upload_begin",
            "media.upload_append",
            "media.upload_commit",
            "media.submit",
            "media.status",
            "media.result",
        ] {
            let (mut world, ada) = speaking(200);
            world.next_one = Some((operation, manner));
            says(&mut world);
            goes_on(&mut world, 90);
            assert_eq!(world.next_one, None, "{operation} was never called");
            world.nothing_is_lost();
            assert_eq!(
                world.in_the_field(&ada),
                "spoken1",
                "{operation}: {manner:?}"
            );
            assert_eq!(world.jobs(), 1, "{operation}: {manner:?}");
        }
    }
}

#[test]
fn speech_that_may_not_leave_the_computer_is_not_even_uploaded() {
    let (mut world, ada) = speaking(5);
    world
        .speaker
        .studios
        .get_mut(&0)
        .expect("it's there")
        .is_strict = true;
    // The app has read the setting of the computer already, together with the word list. After a start it reads both anew.
    world.the_app_ends();
    world.go_front_unopened();
    world.open();
    world.looks_into(&ada);
    goes_on(&mut world, 5);
    says(&mut world);
    goes_on(&mut world, 10);
    let Some(Strip::Failed { failure, .. }) = world.strip(&ada) else {
        panic!("{:?}", world.strip(&ada));
    };
    assert_eq!(failure.why, Why::StaysOnDevices);
    let begun = world.tally.operations.get("media.upload_begin");
    assert_eq!(begun, None);
}

/// Everything about a recording hangs, and a message goes all the same. The other way round, a long video keeps nobody's words.
#[test]
fn speech_messages_and_files_do_not_wait_for_each_other() {
    let (mut world, ids) = talking(1, 2, 6);
    world.speaks_with(1);
    world.stuck = Some(Sequence::VOICE);
    world.looks_into(&ids[0]);
    goes_on(&mut world, 5);
    let id = says(&mut world);
    world.looks_into(&ids[1]);
    goes_on(&mut world, 3);
    world.types_a_word();
    goes_on(&mut world, 1);
    world.sends_the_words();
    goes_on(&mut world, 5);
    assert_eq!(world.speaker.arrived.len(), 1, "the message is there");
    assert_eq!(world.jobs(), 0);
    world.looks_into(&ids[0]);
    goes_on(&mut world, 1);
    assert_eq!(world.strip(&ids[0]), Some(Strip::Working(id)));

    world.stuck = Some(Sequence::UPLOADS);
    goes_on(&mut world, 60);
    assert_eq!(world.in_the_field(&ids[0]), "spoken1");
    // The library lets three names run at once for one computer. With one for all speech and one for all files, a message always finds a
    // place.
    let is_voice = |call: &(&str, &str)| ["colliculus", "striatum"].contains(&call.0);
    let all = world.sequences.iter().filter(|(call, _)| is_voice(call));
    let names: BTreeSet<_> = all.map(|(_, name)| name).collect();
    assert_eq!(names, [&Sequence::VOICE].into());
}

/// Into the answer to a question: with its page open, with its page closed while the words are on their way, and after an end of the app.
#[test]
fn what_is_said_into_an_answer_goes_with_it() {
    let (mut world, _, id) = on_a_question();
    world.speaks_with(1);
    let words = Words::Words;
    let field = WritingField::Question(id.as_str().into(), words.clone());
    let text = |world: &World| match &world.question().answering {
        Some(Answering::Plain { words, .. }) => (words.text.to_string(), words.number),
        other => panic!("{other:?}"),
    };
    world.on_question(OnQuestion::Typed {
        field: words,
        number: text(&world).1,
        text: "typed".into(),
    });
    goes_on(&mut world, 1);
    world.says_into(field.clone(), Some(0));
    goes_on(&mut world, 10);
    let facts = world.facts_of(&field).expect("it's on the screen");
    assert_eq!(facts.strip, None);
    assert_eq!(text(&world), ("spoken1 typed".to_owned(), facts.edition));

    world.speaker.studios.get_mut(&0).expect("it's there").takes = 5 * SECOND;
    world.says_into(field.clone(), None);
    goes_on(&mut world, 2);
    world.show(View::Home);
    goes_on(&mut world, 20);
    assert_eq!(world.jobs(), 2);
    world.the_app_ends();
    world.go_front_unopened();
    world.open();
    world.open_question(&id);
    goes_on(&mut world, 10);
    assert_eq!(text(&world).0, "spoken1 typed spoken2");
    assert_eq!(world.recordings_on_the_disk().len(), 2);
    let all = text(&world).0;
    world.person.words.insert(all);
    world.send_the_answer();
    goes_on(&mut world, 10);
    let how = &world.truth.asked.ended[&id].how;
    assert_eq!(*how, How::Answered("spoken1 typed spoken2".to_owned()));
    assert!(world.recordings_on_the_disk().is_empty());
}

#[test]
fn a_send_while_an_answer_is_being_transcribed_never_sends_only_the_typed_part() {
    let (mut world, _, id) = on_a_question();
    world.speaks_with(1);
    world.speaker.studios.get_mut(&0).unwrap().takes = 10 * SECOND;
    let typed = world.type_answer();
    goes_on(&mut world, 1);
    let field = WritingField::Question(id.as_str().into(), Words::Words);
    world.says_into(field.clone(), None);
    goes_on(&mut world, 1);
    assert!(world.facts_of(&field).unwrap().strip.is_some());
    world.send_the_answer();
    goes_on(&mut world, 4);
    assert!(
        !world.truth.asked.ended.contains_key(&id),
        "sent before transcription"
    );
    goes_on(&mut world, 15);
    assert!(
        !world.truth.asked.ended.contains_key(&id),
        "sent automatically"
    );
    let all = format!("{typed} spoken1");
    world.person.words.insert(all.clone());
    world.send_the_answer();
    goes_on(&mut world, 10);
    assert_eq!(world.truth.asked.ended[&id].how, How::Answered(all));
}

/// The same for a note on a document.
#[test]
fn what_is_said_into_a_note_stands_in_it() {
    let mut world = World::new(1, 9);
    let mut fonso = String::new();
    world.change_truth(|truth| {
        truth.notes = true;
        fonso = truth.hire(0);
    });
    world.speaks_with(1);
    world.open();
    world.run(10 * SECOND);
    world.open_notes(&fonso);
    goes_on(&mut world, 2);
    world.shows_the_document(true);
    goes_on(&mut world, 1);
    world.writes_a_note(Writes::Comment, Selected::Whole);
    goes_on(&mut world, 1);
    let note = |world: &World| {
        let page = world.screens.notes.as_ref().expect("the page");
        let row = page.rows.values().next().expect("the note");
        (
            row.row.key.clone(),
            row.row.text.to_string(),
            row.row.edition,
        )
    };
    let (key, typed, _) = note(&world);
    let document = Document::File {
        fonso: fonso.as_str().into(),
        path: crate::noting::path_of(&fonso),
    };
    let field = WritingField::Note(document, NoteField::Words(key.clone()));
    world.says_into(field.clone(), None);
    goes_on(&mut world, 10);
    let facts = world.facts_of(&field).expect("it's on the screen");
    assert_eq!(facts.strip, None);
    let one = format!("{typed} spoken1");
    assert_eq!(note(&world), (key.clone(), one.clone(), facts.edition));
    assert_eq!(warm_ups(&world), 1, "a note's recording warms up");

    world.speaker.studios.get_mut(&0).expect("it's there").takes = 5 * SECOND;
    world.says_into(field, None);
    goes_on(&mut world, 2);
    world.show(View::Home);
    goes_on(&mut world, 20);
    world.the_app_ends();
    world.go_front_unopened();
    world.open();
    world.open_notes(&fonso);
    goes_on(&mut world, 10);
    assert_eq!(note(&world).1, format!("{one} spoken2"));
    assert_eq!(world.recordings_on_the_disk().len(), 2);
    world.on_notes(OnNotes::Discard(Draft::Note(key)));
    goes_on(&mut world, 5);
    assert!(world.recordings_on_the_disk().is_empty());
}

/// A screen begins the answer to a note before its first word, because only the field of a draft has a button. Without words it goes nowhere,
/// and the spoken ones stand in it.
#[test]
fn an_answer_to_a_note_can_begin_with_spoken_words() {
    let mut world = World::new(1, 9);
    let mut fonso = String::new();
    world.change_truth(|truth| {
        truth.notes = true;
        fonso = truth.hire(0);
    });
    world.speaks_with(1);
    world.open();
    world.run(10 * SECOND);
    world.open_notes(&fonso);
    goes_on(&mut world, 2);
    world.shows_the_document(true);
    goes_on(&mut world, 1);
    let note = world.writes_a_note(Writes::Comment, Selected::Whole);
    let note = note.expect("the note is there");
    goes_on(&mut world, 1);
    world.sends_the_notes();
    goes_on(&mut world, 5);
    let id = DraftId::from("the answer");
    let document = Document::File {
        fonso: fonso.as_str().into(),
        path: crate::noting::path_of(&fonso),
    };
    let field = WritingField::Note(document, NoteField::Answer(id.clone()));
    let text = |world: &World| {
        let page = world.screens.notes.as_ref().expect("the page");
        let mut answers = page.rows.values().flat_map(|row| &row.row.answers);
        let its = answers.find(|answer| answer.draft.as_ref() == Some(&id));
        its.map(|answer| answer.text.to_string())
    };
    assert_eq!(world.facts_of(&field), None);
    world.on_notes(OnNotes::Answer {
        id: id.clone(),
        note,
    });
    goes_on(&mut world, 1);
    assert!(world.facts_of(&field).is_some_and(|facts| facts.has_button));
    world.on_notes(OnNotes::Send);
    goes_on(&mut world, 5);
    assert_eq!(text(&world).as_deref(), Some(""), "it's still a draft");
    world.says_into(field.clone(), Some(0));
    // The sheet closes, and the draft stays for its words.
    world.on_notes(OnNotes::SheetClosed);
    goes_on(&mut world, 10);
    let said = text(&world).expect("the draft is there");
    assert!(said.starts_with("spoken"), "{said}");
    let facts = world.facts_of(&field).expect("it's on the screen");
    assert_eq!((facts.strip, facts.edition), (None, 1));
}

/// The phone is full from any moment on, also from the one in which the words go into the field. They come once there's room.
#[test]
fn words_that_the_storage_does_not_take_come_later() {
    for steps in 0..150 {
        let (mut world, ada) = speaking(300 + steps);
        world.speaker.studios.get_mut(&0).expect("it's there").takes = 0;
        says(&mut world);
        for _ in 0..steps {
            world.half_settle(1);
            world.screens_follow();
            world.run_the_world(100);
        }
        world.storage_is_full(true);
        goes_on(&mut world, 30);
        world.storage_is_full(false);
        goes_on(&mut world, 60);
        world.nothing_is_lost();
        assert_eq!(world.in_the_field(&ada), "spoken1", "after {steps} steps");
        assert_eq!(world.jobs(), 1, "after {steps} steps");
    }
}

fn something(world: &mut World, ids: &[String]) {
    match world.random.below(40) {
        0..10 => world.types_a_word(),
        10..24 => world.does_something_about_speech(),
        24..27 => world.sends_the_words(),
        27 | 28 => world.takes_a_message_back(),
        29..31 => {
            let fonso = ids[world.random.below(ids.len())].clone();
            world.looks_into(&fonso);
        }
        31 => {
            let known_after = world.random.between(0, 2 * SECOND);
            world.break_sessions(known_after);
        }
        32 => {
            let studio = world.speaker.studios.get_mut(&0).expect("it's there");
            studio.fails ^= true;
        }
        33 => {
            let takes = world.random.between(0, 20 * SECOND);
            world.speaker.studios.get_mut(&0).expect("it's there").takes = takes;
        }
        34 => {
            let manner = match world.random.below(4) {
                0 => Some(Manner::LosesTheAnswer),
                1 => Some(Manner::Vanishes),
                2 => Some(Manner::FindsOut),
                _ => None,
            };
            world.manners.remove(&0);
            world.manners.extend(manner.map(|manner| (0, manner)));
        }
        35 => {
            let is_full = world.random.once_in(3);
            world.storage_is_full(is_full);
        }
        36 if world.has_network() => world.lose_network(),
        36 => world.change_network(0),
        _ => {
            // After any write, and between any two steps.
            let steps = world.random.below(12);
            world.half_settle(steps);
            world.the_app_ends();
            world.go_front_unopened();
            world.open();
            let fonso = ids[world.random.below(ids.len())].clone();
            world.looks_into(&fonso);
        }
    }
}

/// Keep the computer offline so the spoken words stay in the outbox and can be taken back before delivery.
fn takes_dictation_back_before_delivery() -> BTreeMap<&'static str, u32> {
    let (mut world, ada) = speaking(5_080);
    says(&mut world);
    goes_on(&mut world, 10);
    assert_eq!(world.in_the_field(&ada), "spoken1");
    world.lose_network();
    goes_on(&mut world, 1);
    world.sends_the_words();
    let can_take_back = |world: &mut World| {
        let waiting = world.core().messages_of(&ada.as_str().into());
        matches!(waiting.as_slice(), [its] if its.message.offers.edit && its.message.went_to.is_none())
    };
    for _ in 0..60 {
        goes_on(&mut world, 1);
        if can_take_back(&mut world) {
            break;
        }
    }
    assert_eq!(world.in_the_field(&ada), "");
    assert!(
        can_take_back(&mut world),
        "{:?}",
        world.core().messages_of(&ada.as_str().into()),
    );
    world.takes_a_message_back();
    goes_on(&mut world, 3);
    assert_eq!(
        world.in_the_field(&ada),
        "spoken1",
        "{:?}",
        world.speaker.story
    );
    world.nothing_is_lost();
    world.speaker.seen
}

/// A person who records, cancels, leaves, types and sends, and an app that ends after any write. Whatever they have typed or said and not
/// deleted is in a field, in a message, or offered by a strip, and nothing is there twice.
#[test]
fn whatever_happens_no_word_is_lost_and_no_recording_is_paid_for_twice() {
    let only_one = std::env::var_os("PHONE_CORE_CASE").is_some();
    let fixed = if only_one {
        BTreeMap::new()
    } else {
        takes_dictation_back_before_delivery()
    };
    let seen = Mutex::new(fixed);
    cases("whatever_happens_no_word_is_lost", 80, |case| {
        let (mut world, ids) = talking(1, 2, 5_000 + case);
        world.speaks_with(1);
        world.looks_into(&ids[0]);
        goes_on(&mut world, 3);
        for _ in 0..120 {
            something(&mut world, &ids);
            let span = match world.random.below(6) {
                0 => 0,
                1..5 => world.random.between(0, 3 * SECOND),
                _ => world.random.between(0, MINUTE),
            };
            world.run(span);
            world.screens_follow();
            if let Some(facts) = world.screens.fields.fields.first() {
                world.tells(format!("  {facts:?}"));
            }
        }
        assert!(world.now() < 12 * HOUR, "nothing is too old");
        world.nothing_is_lost();
        let mut seen = seen.lock().expect("nobody panics with it");
        for (what, count) in &world.speaker.seen {
            *seen.entry(what).or_default() += count;
        }
        *seen.entry("jobs").or_default() += world.jobs() as u32;
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if only_one {
        return;
    }

    // A world in which none of this happens would prove nothing.
    for what in [
        "sent",
        "taken back",
        "too short",
        "cancelled",
        "discarded",
        "used after all",
        "thrown away while recording",
        "the app has ended while it was recorded",
        "jobs",
    ] {
        assert!(seen.contains_key(what), "{what} never came up");
    }
}
