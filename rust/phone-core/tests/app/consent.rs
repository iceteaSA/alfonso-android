//! The question before the first call with a provider. A computer can select a route, but no other preparation happens until the person says
//! yes. `providers` has what is different from one provider to the next.

use phone_core::phone_call::State;
use phone_core::{
    CallConsent, CallNumber, CallOrder, CallReport, ChangeEnd, DockCommand, End, Kind, OnCall,
    OnLeaving, Refused, Report, Said, Signal,
};
use phone_store::{KeptOfFeature, Opening, Sent};
use serde_json::{Value, json};

use crate::calling::{goes_on, on_a_call, with_calls, with_kept_consent};
use crate::changing::Manner;
use crate::support::{MINUTE, SECOND};
use crate::world::World;

/// The yes as phones have kept it, letter by letter. If this or the key changes, everybody is asked once more.
pub const AGREED: &[u8] = b"3";
const FEATURE: &str = "calls";
const KEYS: [&str; 2] = ["voice-agreed-to:OpenAI", "voice-agreed-to:Google"];

pub fn store(world: &World) -> Sent {
    let opening = Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    };
    phone_store::open(opening).expect("no core has it").sent
}

/// Puts this in the place of the yes to each of the two providers, while there's no core.
pub fn keeps(world: &World, value: &[u8]) {
    for key in KEYS {
        keeps_at(world, key, value);
    }
}

pub fn keeps_at(world: &World, key: &str, value: &[u8]) {
    let kept = KeptOfFeature {
        feature: FEATURE.into(),
        key: key.into(),
        computer: None,
        value: value.into(),
    };
    store(world)
        .keep_for_a_feature(&kept)
        .expect("there's room for it");
}

/// What the storage has for calls in the place of a yes, while there's no core: the keys with their values.
pub fn all_kept(world: &World) -> Vec<(String, Vec<u8>)> {
    let all = store(world).kept_for_features().expect("it can be read");
    let ours = all.into_iter().filter(|its| its.feature == FEATURE);
    let mut ours: Vec<_> = ours.map(|its| (its.key, its.value)).collect();
    ours.sort();
    ours
}

/// The yes to the first provider, or that to the second one if there's none.
fn kept(world: &World) -> Option<Vec<u8>> {
    let all = all_kept(world);
    let of = |key: &str| all.iter().find(|(its, _)| its == key);
    KEYS.iter().find_map(|key| of(key)).map(|its| its.1.clone())
}

/// Nobody has been asked yet.
pub fn before_the_first_call(case: u64) -> (World, Vec<String>) {
    with_kept_consent(None, (2, 2), case.is_multiple_of(2), case)
}

pub fn question(world: &World) -> Option<&CallConsent> {
    world.screens.calls_facts.asks.as_ref()
}

pub fn end(world: &World, command: u64) -> Option<&End> {
    world.screens.ends.get(&command)
}

fn signs_out(world: &mut World) {
    world.command(Kind::Leave(OnLeaving::Ask));
    world.run(0);
    assert_eq!(world.remove_phone(), Some(End::Done));
}

pub fn prepared(world: &World) -> Vec<CallNumber> {
    let orders = world.caller.orders.iter();
    orders
        .filter_map(|order| match order {
            CallOrder::Prepare { call, .. } => Some(*call),
            _ => None,
        })
        .collect()
}

/// The company whose voices the person has set, by its name.
pub fn provider(world: &World) -> &'static str {
    if world.caller.is_google {
        "Google"
    } else {
        "OpenAI"
    }
}

/// "Agree and call" on the notice about that one.
pub fn yes(world: &World) -> OnCall {
    OnCall::Agree(provider(world).into())
}

/// The person taps the phone beside the name, and the question stands there.
pub fn is_asked(world: &mut World, fonso: &str) -> CallNumber {
    let (call, command) = world.calls_a_fonso(fonso);
    goes_on(world, 1);
    assert_eq!(end(world, command), Some(&End::Done));
    let expected = CallConsent {
        call,
        fonso: fonso.into(),
        provider: provider(world).into(),
        gets_updates: !world.caller.is_google,
    };
    assert_eq!(question(world), Some(&expected));
    call
}

pub fn answers(world: &mut World, call: CallNumber, what: OnCall) -> u64 {
    let command = world.command(Kind::Call(call, what));
    goes_on(world, 5);
    command
}

pub fn agrees(world: &mut World, call: CallNumber) -> u64 {
    let yes = yes(world);
    answers(world, call, yes)
}

/// No Android call or storage line exists, and the computer has seen only the provider lookup.
pub fn only_routing(world: &World) {
    let of_a_call = |order: &&CallOrder| !matches!(order, CallOrder::HangUpAll);
    let orders: Vec<_> = world.caller.orders.iter().filter(of_a_call).collect();
    assert!(orders.is_empty(), "{orders:?}");
    for request in &world.caller.requests {
        assert_eq!(
            (request.service, request.operation),
            ("striatum", "route.select")
        );
        assert_eq!(
            serde_json::from_str::<Value>(&request.params).unwrap(),
            json!({
                "consumer": "colliculus.voice_front_token", "kind": "realtime", "privacy": "remote_allowed", "requirements": {},
            })
        );
    }
    assert!(world.caller.board.begun.is_empty());
    assert!(world.caller.line.is_none());
}

#[test]
fn before_the_first_yes_only_the_route_leaves_and_after_it_a_new_decision_starts_the_call() {
    for case in 0..2 {
        let (mut world, ids) = before_the_first_call(20 + case);
        let said = world.holds_the_button().expect("there's a button");
        goes_on(&mut world, 2);
        let strip = world.strip(&ids[0]);
        let call = is_asked(&mut world, &ids[0]);
        world.signal(Signal::Call(CallReport::Shown(true)));
        goes_on(&mut world, 60);
        assert!(question(&world).is_some(), "it waits for the person");
        assert_eq!(world.strip(&ids[0]), strip, "{said:?} still records");
        only_routing(&world);
        assert_eq!(world.caller.requests.len(), 1);

        let yes = agrees(&mut world, call);
        assert_eq!(end(&world, yes), Some(&End::Done));
        assert_eq!(question(&world), None);
        assert_ne!(world.strip(&ids[0]), strip, "one microphone");
        assert_eq!(prepared(&world), [call]);
        assert!(world.is_on_a_call(), "{:?}", world.call_page());
        let requests = &world.caller.requests;
        let names: Vec<_> = requests.iter().map(|request| request.operation).collect();
        // The computer's setting can have changed below the notice, so it chooses once more.
        assert_eq!(
            names[..4],
            [
                "route.select",
                "route.select",
                "head_reader.grant",
                "realtime.token"
            ]
        );
        assert_eq!(
            names.iter().filter(|name| **name == "route.select").count(),
            2
        );
        let token: Value = serde_json::from_str(&requests[3].params).unwrap();
        assert_eq!(token["decision_id"], "d2");
    }
}

/// Whatever ends the question ends it without a call, and a late yes changes nothing.
#[test]
fn without_a_yes_there_is_no_call_and_the_next_one_asks_again() {
    type Way = (&'static str, fn(&mut World, CallNumber));
    let ways: [Way; 8] = [
        ("not now", |world, call| {
            world.about_the_call(call, OnCall::NotNow);
        }),
        ("hung up", |world, call| {
            world.about_the_call(call, OnCall::HangUp);
        }),
        ("the app leaves the screen", |world, _| {
            world.go_back();
            world.run(0);
            world.go_front();
        }),
        ("another session with the computer", |world, _| {
            world.break_sessions(0);
        }),
        ("no network", |world, _| {
            world.lose_network();
            world.run(SECOND);
            world.change_network(0);
        }),
        ("the computer is gone", |world, _| world.vanish(0, 0)),
        ("the person begins to take the computer off", |world, _| {
            world.command_at(0, Kind::Unpair(OnLeaving::Ask));
            world.run(0);
            world.command_at(0, Kind::Unpair(OnLeaving::Yes));
        }),
        ("left account", |world, _| signs_out(world)),
    ];
    for (number, (name, way)) in ways.into_iter().enumerate() {
        let (mut world, ids) = before_the_first_call(30 + number as u64);
        let call = is_asked(&mut world, &ids[0]);
        way(&mut world, call);
        goes_on(&mut world, 5);
        if name == "left account" {
            assert_eq!(world.started_over, 1);
        }
        assert_eq!(question(&world), None, "{name}");
        agrees(&mut world, call);
        assert_eq!(question(&world), None, "{name}");
        only_routing(&world);
        assert_eq!(world.call_page(), None, "{name}");
        if number < 5 {
            goes_on(&mut world, 20);
            is_asked(&mut world, &ids[0]);
            only_routing(&world);
        }
        world.end_core();
        assert_eq!(kept(&world), None, "{name}");
    }
}

#[test]
fn a_foreground_return_in_the_same_turn_does_not_restore_the_question() {
    let (mut world, ids) = before_the_first_call(39);
    let old = is_asked(&mut world, &ids[0]);
    world.signal(Signal::Back);
    world.signal(Signal::Front(Vec::new()));
    agrees(&mut world, old);
    assert_eq!(question(&world), None);
    only_routing(&world);
    assert_eq!(world.call_page(), None);
}

#[test]
fn a_route_reply_after_the_place_changed_cannot_open_the_notice_or_prepare_a_call() {
    for (case, name) in [
        "cancel",
        "app left",
        "different Fonso",
        "new computer session",
        "left account",
    ]
    .into_iter()
    .enumerate()
    {
        let (mut world, ids) = before_the_first_call(120 + case as u64);
        world.command(Kind::Dock(DockCommand::Chosen(ids[0].as_str().into())));
        goes_on(&mut world, 1);
        let on = world.truth.fonsos[&ids[0]].at;
        world.manners.insert(on, Manner::Slow(10 * SECOND));
        let (call, command) = world.calls_a_fonso(&ids[0]);
        goes_on(&mut world, 1);
        assert_eq!(end(&world, command), Some(&End::Done));
        assert_eq!(
            world.call_page().map(|page| (page.call, &page.state)),
            Some((call, &State::Connecting))
        );
        assert_eq!(question(&world), None);
        only_routing(&world);
        let (&request, _) = world
            .flying
            .iter()
            .find(|(_, flying)| flying.call.operation == "route.select")
            .expect("route is out");
        world.manners.remove(&on);

        match name {
            "cancel" => {
                world.about_the_call(call, OnCall::HangUp);
            }
            "app left" => {
                world.signal(Signal::Back);
                world.signal(Signal::Front(Vec::new()));
            }
            "different Fonso" => {
                world.command(Kind::Dock(DockCommand::Chosen(ids[1].as_str().into())));
            }
            "new computer session" => world.break_sessions(0),
            "left account" => signs_out(&mut world),
            _ => unreachable!(),
        }
        goes_on(&mut world, 3);
        if name == "left account" {
            assert_eq!(world.started_over, 1);
        }
        assert_eq!(world.call_page(), None, "{name}");
        // Even if a successful answer that was already on its way is delivered, it belongs to the discarded call.
        let answer = json!({"result": {"decision_id": "late", "engine": {"provider": "openai", "module": "colliculus", "model": "voices-1"}}});
        world.report(Report::ChangeEnded(
            request,
            ChangeEnd::Ran(Said::Body(answer.to_string().into_bytes())),
        ));
        goes_on(&mut world, 10);
        assert_eq!(question(&world), None, "{name}");
        assert_eq!(world.call_page(), None, "{name}");
        only_routing(&world);
        world.end_core();
        assert_eq!(kept(&world), None, "{name}");
    }
}

#[test]
fn only_one_yes_to_the_newest_question_begins_a_call() {
    let (mut world, ids) = before_the_first_call(40);
    let old = is_asked(&mut world, &ids[0]);
    let new = is_asked(&mut world, &ids[1]);
    let late = agrees(&mut world, old);
    assert_eq!(end(&world, late), Some(&End::Done));
    answers(&mut world, old, OnCall::NotNow);
    assert_eq!(question(&world).map(|its| its.call), Some(new));
    only_routing(&world);

    // Both taps are there before the core looks at the first one.
    let first = world.command(Kind::Call(new, yes(&world)));
    let second = world.command(Kind::Call(new, yes(&world)));
    goes_on(&mut world, 5);
    assert_eq!(end(&world, first), Some(&End::Done));
    assert_eq!(end(&world, second), Some(&End::Done));
    assert_eq!(prepared(&world), [new]);
    assert_eq!(world.caller.board.begun.len(), 1);
    let page = world.call_page().expect("it runs");
    assert_eq!((page.call, page.fonso.as_str()), (new, &*ids[1]));

    // After the end of the call its number is still used up.
    world.about_the_call(new, OnCall::HangUp);
    goes_on(&mut world, 10);
    agrees(&mut world, new);
    assert_eq!(prepared(&world), [new]);
    world.no_call_is_open();
}

#[test]
fn the_yes_lasts_for_other_fonsos_and_the_next_cores_until_the_phone_signs_out() {
    let (mut world, ids) = before_the_first_call(50);
    let call = is_asked(&mut world, &ids[0]);
    agrees(&mut world, call);
    world.about_the_call(call, OnCall::HangUp);
    goes_on(&mut world, 10);
    let next = on_a_call(&mut world, &ids[1]);
    world.about_the_call(next, OnCall::HangUp);
    goes_on(&mut world, 10);

    world.end_core();
    assert_eq!(kept(&world).as_deref(), Some(AGREED));
    world.open();
    world.looks_into(&ids[0]);
    goes_on(&mut world, 10);
    on_a_call(&mut world, &ids[0]);

    signs_out(&mut world);
    world.run(MINUTE);
    assert_eq!(world.started_over, 1);
    assert_eq!(question(&world), None);
    assert_eq!(world.call_page(), None);
    world.no_call_is_open();
    world.end_core();
    assert_eq!(kept(&world), None, "another account is asked again");
}

/// Android can end the app while the question stands there.
#[test]
fn another_core_neither_shows_an_old_question_nor_takes_its_answer() {
    let (mut world, ids) = before_the_first_call(60);
    let call = is_asked(&mut world, &ids[0]);
    let unheard = world.command(Kind::Call(call, yes(&world)));
    world.end_core();
    world.open();
    goes_on(&mut world, 10);
    assert_eq!(end(&world, unheard), Some(&End::NotSent));
    assert_eq!(question(&world), None);
    agrees(&mut world, call);
    only_routing(&world);
    is_asked(&mut world, &ids[0]);
}

/// The person has agreed to this call, so it begins. But a yes that isn't on the storage says nothing about the next one.
#[test]
fn a_yes_that_could_not_be_written_counts_for_its_own_call_only() {
    let (mut world, ids) = before_the_first_call(70);
    let call = is_asked(&mut world, &ids[0]);
    world.storage_is_full(true);
    let yes = agrees(&mut world, call);
    assert_eq!(end(&world, yes), Some(&End::Done));
    assert_eq!(prepared(&world), [call]);
    // A call needs the storage for its own end, so this one couldn't go on, and the person tries again.
    assert!(!world.has_a_call());
    world.storage_is_full(false);
    goes_on(&mut world, 5);
    let again = is_asked(&mut world, &ids[0]);
    assert_eq!(prepared(&world), [call]);
    agrees(&mut world, again);
    assert!(world.is_on_a_call());
    world.the_connection_is_lost();
    goes_on(&mut world, 5);
    world.about_the_call(again, OnCall::HangUp);
    goes_on(&mut world, 10);
    let third = on_a_call(&mut world, &ids[0]);
    assert_eq!(prepared(&world), [call, again, third]);
}

#[test]
fn what_is_no_yes_to_the_text_of_today_asks_again() {
    let others: [&[u8]; 4] = [b"2", b"", b"33", b"\xff\x00"];
    for (number, value) in others.into_iter().enumerate() {
        let case = 80 + number as u64;
        let (mut world, ids) = with_kept_consent(Some(value), (1, 1), false, case);
        let call = is_asked(&mut world, &ids[0]);
        only_routing(&world);
        agrees(&mut world, call);
        world.end_core();
        assert_eq!(kept(&world).as_deref(), Some(AGREED));
    }
}

/// Android's permission for the microphone is another question. It comes after this one, and its no doesn't take the yes back.
#[test]
fn the_microphone_is_asked_for_after_the_yes_and_apart_from_it() {
    let (mut world, ids) = with_kept_consent(None, (1, 1), false, 90);
    world.caller.asks_for_the_microphone = true;
    let call = is_asked(&mut world, &ids[0]);
    assert_eq!(prepared(&world), []);
    agrees(&mut world, call);
    assert_eq!(prepared(&world), [call]);
    let hindrance = phone_core::phone_call::Hindrance::Microphone;
    world.signal(Signal::Call(phone_core::CallReport::NotReady(
        call, hindrance,
    )));
    goes_on(&mut world, 1);
    world.about_the_call(call, OnCall::Close);
    world.caller.asks_for_the_microphone = false;
    goes_on(&mut world, 1);
    on_a_call(&mut world, &ids[0]);
}

/// A call that cannot be made is refused immediately, without asking for consent.
#[test]
fn a_call_that_cannot_be_made_is_refused_without_a_question() {
    let (mut world, ids) = with_calls(1, 1, false, 95);
    on_a_call(&mut world, &ids[0]);
    let (_, second) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 1);
    assert_eq!(end(&world, second), Some(&End::Refused(Refused::NotNow)));
    assert_eq!(question(&world), None);

    let (mut world, _) = before_the_first_call(96);
    let (_, nobody) = world.calls_a_fonso("nobody");
    goes_on(&mut world, 1);
    assert!(matches!(end(&world, nobody), Some(End::Refused(_))));
    assert_eq!(question(&world), None);
}
