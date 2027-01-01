//! Calls with a Fonso all the way: from the tap through Android, the storage and the computer to the end that the computer has taken,
//! whatever happens in between.

use std::collections::BTreeMap;
use std::sync::Mutex;

use phone_core::phone_call::{State, Why};
use phone_core::phone_voice::{Stopped, Strip};
use phone_core::{
    ApprovalKey, CallNumber, CallOrder, CallReport, End, Kind, Mood, OnCall, OnLeaving, OnVoice,
    OpenPage, Order, Refused, Report, Signal, View,
};
use phone_wire::services::{COLLICULUS, PREFRONTAL};
use serde_json::json;

use crate::caller::SECRET;
use crate::changing::Manner;
use crate::chats::about_to_talk;
use crate::consent;
use crate::paintings::{Painting, is_whole};
use crate::support::{DAY, HOUR, MINUTE, SECOND, cases};
use crate::truth::{Doing, key_of};
use crate::world::World;

/// A phone whose Fonsos can be called. The chat of the first one is open, and the person has agreed to where their voice goes long ago.
pub fn with_calls(
    computers: usize,
    fonsos: usize,
    is_google: bool,
    case: u64,
) -> (World, Vec<String>) {
    let kept = Some(consent::AGREED);
    with_kept_consent(kept, (computers, fonsos), is_google, case)
}

/// The same with this in the place of the person's yes. With `None` nobody has been asked yet.
pub fn with_kept_consent(
    kept: Option<&[u8]>,
    (computers, fonsos): (usize, usize),
    is_google: bool,
    case: u64,
) -> (World, Vec<String>) {
    let (mut world, ids) = about_to_talk(computers, fonsos, 9_000 + case);
    if let Some(value) = kept {
        consent::keeps(&world, value);
    }
    world.open();
    world.run(10 * SECOND);
    world.speaks_with(1);
    world.caller.offers = true;
    world.caller.is_google = is_google;
    // From the next session on the computers say what they offer.
    world.break_sessions(0);
    world.looks_into(&ids[0]);
    goes_on(&mut world, 5);
    (world, ids)
}

pub fn goes_on(world: &mut World, seconds: i64) {
    for _ in 0..seconds {
        world.run(SECOND);
        world.screens_follow();
    }
}

/// Time goes on while both sides say something every 20 seconds. A minute without a word would end the call.
pub fn talks_on(world: &mut World, seconds: i64) {
    for _ in 0..seconds / 20 {
        world.they_talk();
        world.run(20 * SECOND);
    }
}

/// A call that runs.
pub fn on_a_call(world: &mut World, fonso: &str) -> CallNumber {
    let (call, command) = world.calls_a_fonso(fonso);
    goes_on(world, 5);
    assert_eq!(world.screens.ends.get(&command), Some(&End::Done));
    assert!(
        world.is_on_a_call(),
        "{:?}\n{}",
        world.call_page(),
        world.caller.story.join("\n")
    );
    call
}

fn why(world: &World) -> Option<Why> {
    match &world.call_page()?.state {
        State::Over { why, .. } => Some(why.clone()),
        _ => None,
    }
}

fn can_be_called(world: &World) -> Vec<&str> {
    let all = world.screens.calls_facts.can_be_called.iter();
    all.map(|fonso| fonso.as_str()).collect()
}

fn has_a_button_to_speak(world: &World) -> bool {
    let fields = &world.screens.fields.fields;
    fields.iter().any(|field| field.has_button)
}

#[test]
fn there_is_no_button_to_speak_where_the_computer_turns_no_speech_into_text() {
    let (mut world, _) = with_calls(1, 1, false, 7);
    assert!(has_a_button_to_speak(&world));
    world.caller.hears_no_speech = true;
    world.break_sessions(0);
    goes_on(&mut world, 5);
    assert!(!has_a_button_to_speak(&world));
    // It would come and go each time somebody opens the app, if a new session began without what the last one has said.
    world.lose_network();
    for _ in 0..20 {
        goes_on(&mut world, 1);
        assert!(!has_a_button_to_speak(&world));
    }
    world.change_network(0);
    for _ in 0..20 {
        goes_on(&mut world, 1);
        assert!(!has_a_button_to_speak(&world));
    }
    // Somebody installs Voice and Media, and the computer says so in the next session.
    world.caller.hears_no_speech = false;
    world.break_sessions(0);
    goes_on(&mut world, 5);
    assert!(has_a_button_to_speak(&world));
}

#[test]
fn call_language_needs_the_word_from_voice_and_media_on_the_target_session() {
    for is_google in [false, true] {
        for service in [None, Some(PREFRONTAL), Some(COLLICULUS)] {
            let (mut world, ids) = with_calls(1, 1, is_google, 6);
            let session = world.living_session(0).expect("the computer is online");
            if let Some(service) = service {
                world.report(Report::ServiceWords(
                    session,
                    [(service.into(), ["realtime-languages/v1".into()].into())].into(),
                ));
                world.run(0);
            }
            world.orders = Some(Vec::new());
            let (call, command) = world.calls_in(&ids[0], Some("zh-Hant-TW"));
            goes_on(&mut world, 5);
            assert_eq!(world.screens.ends.get(&command), Some(&End::Done));
            assert!(
                world.is_on_a_call(),
                "a missing catalog word does not delay a call"
            );

            let token = world
                .caller
                .requests
                .iter()
                .find(|call| call.operation == "realtime.token")
                .unwrap();
            let protocol = if is_google {
                "gemini_live"
            } else {
                "openai_live"
            };
            let mut expected = json!({
                "agent_id": ids[0],
                "call_id": format!("phone-call-{:016x}{:016x}", call.high, call.low),
                "decision_id": "d1",
                "model": "voices-1",
                "protocols": [protocol],
                "purpose": "voice_front",
            });
            if !is_google {
                expected["offer_sdp"] = json!(
                    "v=0\r\ns=phone\r\nc=IN IP4 192.0.2.77\r\nm=audio 9 X 111\r\na=sendrecv\r\nm=video 9 X 96\r\na=recvonly\r\n"
                );
            }
            if service == Some(COLLICULUS) {
                expected["languages"] = json!(["zh-Hant"]);
            }
            assert_eq!(token.service, COLLICULUS);
            assert_eq!(token.params, expected.to_string());
            assert!(!format!("{token:?}").contains("zh-Hant"));
            assert_eq!(
                world
                    .orders
                    .as_ref()
                    .unwrap()
                    .iter()
                    .find_map(|order| match order {
                        Order::LookInSession { session, call, .. }
                            if call.operation == "realtime.token" =>
                            Some(*session),
                        _ => None,
                    }),
                (service == Some(COLLICULUS)).then_some(session)
            );
        }
    }
}

#[test]
fn call_language_is_rechecked_if_the_token_session_is_gone_before_send() {
    let (mut world, ids) = with_calls(1, 1, false, 8);
    let old = world.living_session(0).expect("the computer is online");
    world.report(Report::ServiceWords(
        old,
        [(COLLICULUS.into(), ["realtime-languages/v1".into()].into())].into(),
    ));
    world.run(0);
    world.orders = Some(Vec::new());
    world.caller.loses_token_session = true;

    world.calls_in(&ids[0], Some("tr-TR"));
    goes_on(&mut world, 5);
    assert!(
        world.is_on_a_call(),
        "losing the token before send should not end the call"
    );
    assert_ne!(world.living_session(0), Some(old));
    let orders = world.orders.as_ref().unwrap();
    assert!(orders.iter().any(|order| matches!(order, Order::LookInSession { session, call, .. }
        if *session == old && call.operation == "realtime.token" && call.params.contains(r#""languages":["tr"]"#))));
    let tokens: Vec<_> = world
        .caller
        .requests
        .iter()
        .filter(|call| call.operation == "realtime.token")
        .collect();
    assert_eq!(tokens.len(), 1);
    assert!(!tokens[0].params.contains("languages"));
}

#[test]
fn call_language_does_not_change_after_the_token_may_have_reached_the_computer() {
    for began_with_language in [false, true] {
        let (mut world, ids) = with_calls(1, 1, false, 9);
        let old = world.living_session(0).expect("the computer is online");
        let words = || [(COLLICULUS.into(), ["realtime-languages/v1".into()].into())].into();
        if began_with_language {
            world.report(Report::ServiceWords(old, words()));
            world.run(0);
        } else {
            // Only the replacement session advertises support.
            world.truth.service_words.insert(0, words());
        }
        world.caller.loses_token_answer = true;

        world.calls_in(&ids[0], Some("tr-TR"));
        goes_on(&mut world, 5);
        assert_ne!(world.living_session(0), Some(old));
        let params: Vec<_> = world
            .caller
            .requests
            .iter()
            .filter(|call| call.operation == "realtime.token")
            .map(|call| &call.params)
            .collect();
        if began_with_language {
            assert_eq!(
                params.len(),
                1,
                "the older replacement must not receive the token"
            );
            assert!(params[0].contains(r#""languages":["tr"]"#));
            assert_eq!(why(&world), Some(Why::CouldNotStart));
        } else {
            assert_eq!(params.len(), 2);
            assert_eq!(params[0], params[1]);
            assert!(!params[0].contains("languages"));
            assert!(world.is_on_a_call());
        }
    }
}

#[test]
fn a_call_goes_from_the_tap_to_the_end_that_the_computer_has_taken() {
    for is_google in [false, true] {
        let (mut world, ids) = with_calls(1, 2, is_google, 1);
        assert_eq!(can_be_called(&world).len(), 2);
        assert!(has_a_button_to_speak(&world));
        let call = on_a_call(&mut world, &ids[0]);
        assert_eq!(can_be_called(&world), [""; 0], "there's one call at a time");
        assert!(!has_a_button_to_speak(&world), "and one microphone");
        world.they_talk();
        goes_on(&mut world, 3);
        let page = world.call_page().expect("it runs");
        assert_eq!((page.call, page.fonso.as_str()), (call, &*ids[0]));
        assert!(page.said.as_ref().unwrap().text.contains(SECRET));
        assert_eq!(world.caller.board.questions.is_empty(), !is_google);
        // The call goes on while the person looks at something else.
        world.show(View::Home);
        let (_, another) = world.calls_a_fonso(&ids[1]);
        talks_on(&mut world, 5 * 60);
        assert!(world.is_on_a_call(), "its permission is renewed");
        let not_now = End::Refused(Refused::NotNow);
        assert_eq!(world.screens.ends.get(&another), Some(&not_now));

        world.about_the_call(call, OnCall::HangUp);
        world.run(0);
        assert_eq!(why(&world), Some(Why::HungUp));
        goes_on(&mut world, 10);
        world.no_call_is_open();
        assert_eq!(world.call_page(), None, "it goes away by itself");
        assert_eq!(can_be_called(&world).len(), 2);
        world.nothing_of_a_call_is_kept();
    }
}

/// Somebody has tapped the phone, and this much has happened since: so many steps of the threads, the network and Android.
fn somewhere_in_a_call(is_google: bool, steps: u64) -> World {
    let (mut world, ids) = with_calls(1, 1, is_google, 100 + steps);
    world.calls_a_fonso(&ids[0]);
    for step in 0..steps {
        world.half_settle(1);
        world.android_calls();
        world.run_the_world(40);
        if step > 90 {
            world.they_talk();
        }
    }
    world
}

/// An open call costs money. So whatever the app has written or sent by the moment in which it ends, the next core tells the computer that
/// the call is over.
#[test]
fn every_call_has_its_end_wherever_the_core_ends() {
    for is_google in [false, true] {
        let mut begun = 0;
        for steps in 0..160 {
            let mut world = somewhere_in_a_call(is_google, steps);
            world.end_core();
            world.open();
            goes_on(&mut world, 60);
            world.no_call_is_open();
            world.nothing_of_a_call_is_kept();
            begun += world.caller.board.begun.len();
        }
        assert!(
            (20..150).contains(&begun),
            "{begun} of 160 have reached the computer"
        );
    }
}

/// The app is still there, and with it whatever Android does. The new core can't read its storage yet, and the old one may not have written
/// down that there is a call.
#[test]
fn after_an_end_of_the_core_the_phone_is_silent_before_anything_else() {
    let mut talked = 0;
    for steps in 0..160 {
        let mut world = somewhere_in_a_call(steps % 2 == 0, steps);
        talked += u32::from(world.caller.line.is_some());
        world.end_core();
        world.caller.orders.clear();
        world.storage_hangs = true;
        world.open();
        world.run(0);
        assert!(world.caller.line.is_none(), "after {steps} steps");
        assert_eq!(world.caller.orders[..], [CallOrder::HangUpAll]);
    }
    assert!(talked > 80, "Android had a call {talked} times");
}

#[test]
fn an_end_that_nobody_takes_is_owed_for_days() {
    let (mut world, ids) = with_calls(1, 1, false, 2);
    let call = on_a_call(&mut world, &ids[0]);
    world.vanish(0, 0);
    world.about_the_call(call, OnCall::HangUp);
    goes_on(&mut world, 5);
    assert!(
        world.caller.line.is_none(),
        "the phone never waits for a computer"
    );
    for _ in 0..3 {
        world.end_core();
        world.run_the_world(DAY);
        world.go_front_unopened();
        world.open();
        world.run(MINUTE);
        assert_eq!(world.caller.board.open().len(), 1);
    }
    world.come_back(0);
    goes_on(&mut world, 60);
    world.no_call_is_open();
    // Nobody says it again, not even after another start.
    world.end_core();
    world.open();
    goes_on(&mut world, 60);
    assert!(world.caller.board.ended.values().all(|times| *times == 1));
}

#[test]
fn a_clock_set_ahead_does_not_forget_a_fresh_call_end() {
    let (mut world, ids) = with_calls(1, 1, false, 2);
    let call = on_a_call(&mut world, &ids[0]);
    world.vanish(0, 0);
    world.about_the_call(call, OnCall::HangUp);
    goes_on(&mut world, 5);
    world.end_core();
    world.clock.set_real(world.real() + 8 * DAY);
    world.go_front_unopened();
    world.open();
    world.come_back(0);
    goes_on(&mut world, 60);
    world.no_call_is_open();
    assert_eq!(world.caller.board.ended.len(), 1);
}

/// There's one microphone. What was being said isn't lost by the call, and Android gets the call only when the recorder is off.
#[test]
fn a_call_ends_a_recording_and_what_was_said_is_offered() {
    let (mut world, ids) = with_calls(1, 1, false, 3);
    let said = world.holds_the_button().expect("there's a button");
    goes_on(&mut world, 2);
    // The recorder takes a while to close its file.
    world.speaker.recorder_is_deaf = true;
    let (call, _) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 2);
    let stopped = Strip::Stopped {
        id: said.clone(),
        why: Stopped::CutOff,
    };
    assert_eq!(world.strip(&ids[0]), Some(stopped));
    assert!(world.caller.line.is_none(), "the recorder isn't off yet");
    assert_eq!(
        world.call_page().map(|page| page.state.clone()),
        Some(State::Connecting)
    );
    world.speaker.recorder_is_deaf = false;
    world.recorder_goes_off(&said);
    goes_on(&mut world, 5);
    assert!(world.is_on_a_call());

    // Nothing is recorded now, also for a finger that has seen the button a moment ago.
    let (field, recording) = (world.screens.fields.fields[0].field.clone(), "too-late");
    let late = world.command(Kind::Voice(OnVoice::Begin {
        recording: phone_core::phone_voice::RecordingId::new(recording),
        field,
        cursor: None,
    }));
    world.run(0);
    let not_now = End::Refused(Refused::NotNow);
    assert_eq!(world.screens.ends.get(&late), Some(&not_now));

    world.about_the_call(call, OnCall::HangUp);
    goes_on(&mut world, 5);
    world.command(Kind::Voice(OnVoice::Use(said)));
    goes_on(&mut world, 20);
    assert_eq!(world.in_the_field(&ids[0]), "spoken1");
    world.no_call_is_open();
}

/// A recorder that never says that it's off mustn't keep somebody from calling for ever.
#[test]
fn a_call_waits_five_seconds_for_the_recorder_at_most() {
    let (mut world, ids) = with_calls(1, 1, false, 4);
    let said = world.holds_the_button().expect("there's a button");
    goes_on(&mut world, 2);
    world.speaker.recorder_is_deaf = true;
    let (call, _) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 4);
    assert!(world.caller.line.is_none());
    // It has closed its file, and only the word about it is lost.
    world.closes_the_file(&said);
    goes_on(&mut world, 5);
    assert!(world.is_on_a_call());
    world.about_the_call(call, OnCall::HangUp);
    goes_on(&mut world, 5);
    world.no_call_is_open();
}

/// Somebody who hangs up before Android has heard of the call hears nothing of it any more.
#[test]
fn a_call_that_is_over_before_the_recorder_is_off_never_reaches_android() {
    let (mut world, ids) = with_calls(1, 1, false, 5);
    let said = world.holds_the_button().expect("there's a button");
    goes_on(&mut world, 2);
    world.speaker.recorder_is_deaf = true;
    let (call, _) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 1);
    world.about_the_call(call, OnCall::HangUp);
    goes_on(&mut world, 1);
    world.speaker.recorder_is_deaf = false;
    world.recorder_goes_off(&said);
    goes_on(&mut world, 10);
    let prepared = |order: &CallOrder| matches!(order, CallOrder::Prepare { .. });
    assert!(!world.caller.orders.iter().any(prepared));
    assert_eq!(world.caller.board.begun.len(), 0);
}

/// Nobody looks at the pages of the other computers, and an hour of calling in a pocket would cost battery for nothing.
#[test]
fn in_the_back_only_the_computer_of_the_call_stays_connected() {
    let (mut world, ids) = with_calls(2, 1, false, 6);
    let call = on_a_call(&mut world, &ids[0]);
    world.go_back();
    talks_on(&mut world, 2 * 60);
    assert!(world.living_session(0).is_some());
    assert!(world.living_session(1).is_none(), "nobody needs it");
    // A new network ends the session, and the call needs the next one.
    world.break_sessions(0);
    talks_on(&mut world, 3 * 60);
    assert!(world.living_session(0).is_some());
    assert!(world.is_on_a_call(), "{:?}", world.call_page());

    world.about_the_call(call, OnCall::HangUp);
    world.run(5 * SECOND);
    world.no_call_is_open();
    world.run(MINUTE);
    assert!(world.living_session(0).is_none(), "its end is out");
    let app = world.screens.app.as_ref().expect("it's there");
    assert_eq!(app.waits, None);
}

/// Android gives the app no time for it in the back, so the job that brings unsent messages out later brings the end, too.
#[test]
fn an_end_that_does_not_get_out_in_the_back_is_told_to_the_app() {
    let (mut world, ids) = with_calls(1, 1, false, 7);
    let call = on_a_call(&mut world, &ids[0]);
    world.go_back();
    talks_on(&mut world, 2 * 60);
    world.vanish(0, 0);
    world.about_the_call(call, OnCall::HangUp);
    world.run(10 * SECOND);
    let waits = |world: &World| {
        world
            .screens
            .app
            .as_ref()
            .expect("it's there")
            .waits
            .clone()
    };
    // It may still get out by itself, but Android can end the app before that.
    let early = waits(&world).expect("the end waits");
    assert!(early.computers[0].1 > world.real(), "not yet for a job");
    world.run(MINUTE);
    let waits = waits(&world).expect("the end waits");
    assert_eq!(waits, early, "that time has passed is no news");
    assert_eq!(waits.computers.len(), 1);
    world.come_back(0);
    world.go_front();
    goes_on(&mut world, 30);
    world.no_call_is_open();
}

#[test]
fn the_camera_ends_when_nobody_sees_the_page_of_the_call() {
    let (mut world, ids) = with_calls(1, 1, false, 8);
    let call = on_a_call(&mut world, &ids[0]);
    world.shows_the_call(true);
    world.about_the_call(call, OnCall::Camera(true));
    goes_on(&mut world, 1);
    let is_on = |world: &World| {
        let page = world.call_page().expect("it runs");
        matches!(page.camera, phone_core::phone_call::CameraPage::On(_))
    };
    assert!(is_on(&world));
    // The app says only that it isn't in front any more, and nothing about the page.
    world.go_back();
    world.run(SECOND);
    assert!(!is_on(&world));
    let last = world.caller.orders.last();
    assert!(matches!(last, Some(CallOrder::StopCamera(its)) if *its == call));
}

#[test]
fn removing_the_computer_and_signing_out_hang_up() {
    for signs_out in [false, true] {
        let (mut world, ids) = with_calls(1, 1, true, 9);
        on_a_call(&mut world, &ids[0]);
        let says = |world: &mut World, step| match signs_out {
            true => world.command(Kind::Leave(step)),
            false => world.command_at(0, Kind::Unpair(step)),
        };
        says(&mut world, OnLeaving::Ask);
        world.run(0);
        assert!(world.is_on_a_call(), "nothing is decided yet");
        if signs_out {
            world.remove_phone();
        } else {
            says(&mut world, OnLeaving::Yes);
        }
        world.run(5 * SECOND);
        assert!(world.caller.line.is_none());
        world.run(MINUTE);
        assert_eq!(world.call_page(), None);
        assert_eq!(world.started_over, u32::from(signs_out));
    }
}

/// What Android has said to an earlier core, and taps that an earlier core has got, mean nothing to the next one.
#[test]
fn a_tap_that_is_given_to_the_next_core_begins_no_call() {
    let (mut world, ids) = with_calls(1, 1, false, 10);
    let (call, command) = world.calls_a_fonso(&ids[0]);
    world.end_core();
    world.open();
    world.signal(Signal::Call(CallReport::Ready(call)));
    goes_on(&mut world, 20);
    assert_eq!(world.screens.ends.get(&command), Some(&End::NotSent));
    assert_eq!(world.call_page(), None);
    assert_eq!(world.caller.board.begun.len(), 0);
}

fn something(world: &mut World, ids: &[String]) {
    let running = world.caller.line.as_ref().map(|line| line.call);
    match world.random.below(48) {
        0..8 => {
            // Which voices a Fonso has, its computer says for each call anew.
            if running.is_none() {
                world.caller.is_google = world.random.once_in(2);
            }
            let fonso = ids[world.random.below(ids.len())].clone();
            world.calls_a_fonso(&fonso);
        }
        8..12 => {
            if let Some(call) = running {
                world.about_the_call(call, OnCall::HangUp);
                world.saw_a_call("hung up");
            }
        }
        12..18 => world.they_talk(),
        18 => {
            let hangs_up = running.map(CallReport::HangUp);
            if let Some(report) = hangs_up {
                world.signal(Signal::Call(report));
                world.saw_a_call("hung up in a car");
            }
        }
        19 => {
            if let Some(call) = running {
                world.signal(Signal::Call(CallReport::OnHold(call)));
            }
        }
        20 => {
            if let Some(call) = running {
                world.about_the_call(call, OnCall::Resume);
            }
        }
        21 => {
            let is_muted = world.random.once_in(2);
            if let Some(call) = running {
                world.about_the_call(call, OnCall::Mute(is_muted));
            }
        }
        22 => {
            let is_on = world.random.once_in(2);
            world.shows_the_call(is_on);
            if let Some(call) = running {
                world.about_the_call(call, OnCall::Camera(true));
            }
        }
        23 => {
            world.the_connection_is_lost();
        }
        24 => world.the_computer_says(&json!({ "type": "ended", "reason": "idle" })),
        25 => world.a_watch_of_a_call_breaks(),
        26 | 27 => {
            if world.front {
                world.go_back();
                world.saw_a_call("in the back");
            } else {
                world.go_front();
            }
        }
        28 => {
            let known_after = world.random.between(0, 2 * SECOND);
            world.break_sessions(known_after);
        }
        29..31 => {
            let manner = match world.random.below(5) {
                0 => Some(Manner::LosesTheAnswer),
                1 => Some(Manner::Vanishes),
                2 => Some(Manner::FindsOut),
                _ => None,
            };
            world.manners.remove(&0);
            world.manners.extend(manner.map(|manner| (0, manner)));
        }
        31 => world.looks_get_lost = world.random.once_in(2),
        32 if world.has_network() => world.lose_network(),
        32 => world.change_network(0),
        33 => {
            let is_full = world.random.once_in(3);
            world.storage_is_full(is_full);
        }
        34..42 => world.does_something_about_speech(),
        42 => {
            let fonso = ids[world.random.below(ids.len())].clone();
            world.looks_into(&fonso);
        }
        43 => {
            world.caller.asks_for_the_microphone = world.random.once_in(3);
        }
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

/// A person who calls, talks, hangs up, goes to the back and comes back, and speaks into fields in between, while computers, networks and
/// the app itself come and go. No call stays open, none runs beside a recording, and nothing of what was said is in a file.
#[test]
fn whatever_happens_every_call_ends_and_nothing_said_is_kept() {
    let seen = Mutex::new(BTreeMap::<&str, u32>::new());
    cases("whatever_happens_every_call_ends", 80, |case| {
        let (mut world, ids) = with_calls(1, 2, case % 2 == 0, 5_000 + case);
        for _ in 0..120 {
            something(&mut world, &ids);
            let span = match world.random.below(8) {
                0 => 0,
                1..6 => world.random.between(0, 3 * SECOND),
                6 => world.random.between(0, 20 * SECOND),
                _ => world.random.between(0, 3 * MINUTE),
            };
            world.run(span);
            world.screens_follow();
        }
        assert!(world.now() < 12 * HOUR, "nothing is too old");
        world.storage_is_full(false);
        world.caller.asks_for_the_microphone = false;
        world.is_well();
        if let Some(page) = world.call_page().cloned() {
            world.about_the_call(page.call, OnCall::HangUp);
        }
        // An end that was refused by a full phone or lost on the way is told again after five minutes at the latest.
        world.run(6 * MINUTE);
        world.no_call_is_open();
        world.nothing_is_lost();
        world.nothing_of_a_call_is_kept();
        let mut seen = seen.lock().expect("nobody panics with it");
        for (what, count) in &world.caller.seen {
            *seen.entry(what).or_default() += count;
        }
        *seen.entry("begun").or_default() += world.caller.board.begun.len() as u32;
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    // A world in which none of this happens would prove nothing.
    for what in [
        "begun",
        "runs",
        "they have talked",
        "hung up",
        "hung up in a car",
        "in the back",
        "a new core has hung up",
        "Google has said its last count",
    ] {
        assert!(seen.get(what).is_some_and(|count| *count > 20), "{what}");
    }
}

/// A spending limit's card comes on the call's page as an approval key for the call's own computer, which opens that
/// approval. An id that isn't one leaves no card, and then the end asks for nothing the page could link to.
#[test]
fn a_spend_limits_card_on_the_page_opens_its_approval_at_the_calls_computer() {
    let cases = [
        (json!({ "card_id": "card-limit-1" }), Some("card-limit-1")),
        (json!({}), None),
        (json!({ "card_id": "" }), None),
        (json!({ "card_id": "x".repeat(257) }), None),
    ];
    for (is_google, case) in [(false, 1_u64), (true, 2_u64)] {
        for (number, (detail, expected_id)) in cases.iter().enumerate() {
            let seed = 40_000 + case * 10 + number as u64;
            let (mut world, ids) = with_calls(2, 3, is_google, seed);
            on_a_call(&mut world, &ids[0]);

            world.the_computer_says(&json!({
                "type": "ended",
                "failure": {
                    "code": "spend_limit_reached", "class": "transient", "message": "m",
                    "detail": detail,
                },
            }));
            goes_on(&mut world, 2);

            let page = world.call_page().expect("the page of the call");
            let at = world.truth.fonsos[ids[0].as_str()].at;
            let expected_key = expected_id.map(|id| ApprovalKey {
                computer: key_of(at).into(),
                id: id.into(),
            });
            assert_eq!(page.card, expected_key, "{detail}");
            assert_eq!(page.computer.as_ref(), Some(&key_of(at).into()));
            let State::Over {
                why: Why::SpendLimit { card },
                was_running: true,
            } = &page.state
            else {
                panic!("ended at a spending limit: {:?}", page.state);
            };
            assert_eq!(card.as_deref(), *expected_id);
            // It says why the call has ended, so it stays until the person has read it.
            assert!(!page.closes_by_itself);

            if let Some(key) = expected_key {
                let command = world.open_page(OpenPage::Approval(key.clone()));
                goes_on(&mut world, 1);
                assert_eq!(world.screens.ends.get(&command), Some(&End::Done));
                assert!(world.person_is_on(View::Approval), "the card's page opens");
                assert_eq!(
                    world.screens.approval.as_ref().map(|(_, p)| p.id.as_str()),
                    Some(key.id.as_str())
                );
            }
        }
    }
}

/// The creature's large picture is drawn for the call's Fonso alone and only while the call's page is open on screen. It
/// arrives on `CallPage.face` with a smaller picture first, then the large file, and in another mood in the same size when
/// the page's mood changes.
#[test]
fn the_call_page_gets_its_large_creature_only_while_its_page_is_open() {
    let (mut world, ids) = with_calls(1, 3, true, 91_001);
    let now_real = world.real();
    world.change_truth(|truth| {
        truth.paints = true;
        for (number, fonso) in truth.fonsos.values_mut().enumerate() {
            fonso.picture = Some(Painting(number as u64));
            fonso.doing = Doing::Idle(now_real);
        }
    });
    goes_on(&mut world, 5);

    on_a_call(&mut world, &ids[0]);
    let call_px = world.sizes.call;
    // Count only files drawn at the call picture's pixel size, not what an earlier step left in the cache.
    let drawn_of_edge = |drawn: Vec<String>| -> Vec<String> {
        drawn
            .into_iter()
            .filter(|name| {
                name.split('-')
                    .nth(2)
                    .and_then(|part| part.parse::<u32>().ok())
                    == Some(call_px)
            })
            .collect()
    };
    world.brush.work(); // forget what was drawn before the call page opened

    // A call runs and its `CallPage` is there for the bar and notifications, but its page is not on the screen yet.
    assert!(world.call_page().is_some());
    assert!(drawn_of_edge(world.brush.work()).is_empty());

    let painting = world.truth.fonsos[ids[0].as_str()]
        .picture
        .expect("it has a picture");

    // The page opens, but drawing stands still for a moment: a smaller finished picture is on the page at once.
    let first_mood = row_mood(&world, &ids[0]);
    let smaller = painting.file(first_mood, world.sizes.dock);
    world.draws_nothing = true;
    world.shows_the_call(true);
    goes_on(&mut world, 1);
    assert_eq!(
        world.call_page().expect("a call page").face.file.as_deref(),
        Some(smaller.as_str()),
        "the smaller picture serves until the large one is drawn"
    );
    assert!(is_whole(&world.pictures(), &smaller));
    assert!(world.brush.work().is_empty(), "nothing drawn while paused");

    // Once drawing goes on, the large file replaces it, and only this one Fonso got a picture in this size.
    world.draws_nothing = false;
    goes_on(&mut world, 2);
    let large = painting.file(first_mood, call_px);
    assert_eq!(
        world.call_page().expect("a call page").face.file.as_deref(),
        Some(large.as_str())
    );
    assert!(is_whole(&world.pictures(), &large));
    assert_eq!(drawn_of_edge(world.brush.work()), vec![large.clone()]);

    // A different mood of the same creature is drawn in this size too, and never leaves the page empty meanwhile.
    let now_real = world.real();
    let next_doing = if first_mood == Mood::Working {
        Doing::Idle(now_real)
    } else {
        Doing::Busy
    };
    world.draws_nothing = true;
    world.change_truth(|truth| {
        truth
            .fonsos
            .get_mut(ids[0].as_str())
            .expect("it's one")
            .doing = next_doing;
    });
    goes_on(&mut world, 2);
    assert!(world.call_page().expect("a call page").face.file.is_some());
    world.draws_nothing = false;
    goes_on(&mut world, 2);
    let next_mood = row_mood(&world, &ids[0]);
    assert_ne!(next_mood, first_mood, "the page's mood changed");
    let next_large = painting.file(next_mood, call_px);
    assert_eq!(
        world.call_page().expect("a call page").face.file.as_deref(),
        Some(next_large.as_str())
    );
    assert!(is_whole(&world.pictures(), &next_large));
    assert_eq!(drawn_of_edge(world.brush.work()), vec![next_large.clone()]);

    // Once the page is no longer open on screen, the row lets the picture go and no new large one is drawn for it.
    world.shows_the_call(false);
    goes_on(&mut world, 1);
    assert_eq!(
        world.call_page().expect("a call page").face,
        phone_core::Face::default()
    );
    world.brush.work();
    let now_real = world.real();
    let third_doing = if next_mood == Mood::Working {
        Doing::Idle(now_real)
    } else {
        Doing::Busy
    };
    world.change_truth(|truth| {
        truth
            .fonsos
            .get_mut(ids[0].as_str())
            .expect("it's one")
            .doing = third_doing;
    });
    goes_on(&mut world, 2);
    let third_mood = row_mood(&world, &ids[0]);
    assert_ne!(third_mood, next_mood);
    assert!(
        drawn_of_edge(world.brush.work()).is_empty(),
        "nothing large is drawn after the call page closed"
    );
}

fn row_mood(world: &World, fonso: &str) -> Mood {
    world
        .screens
        .home
        .rows
        .iter()
        .find(|row| row.fonso.as_str() == fonso)
        .expect("it has a row")
        .mood
}
