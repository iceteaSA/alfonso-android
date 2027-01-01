//! To which provider the person has agreed: each has a notice and a yes of its own, and every call looks at its own route first.

use phone_core::phone_call::{State, Why};
use phone_core::{CallConsent, CallNumber, CallOrder, End, Kind, OnCall, OnLeaving, Signal};
use serde_json::{Value, json};

use crate::calling::{goes_on, on_a_call, with_calls};
use crate::changing::Manner;
use crate::consent::{
    AGREED, agrees, all_kept, answers, before_the_first_call, end, is_asked, keeps_at,
    only_routing, prepared, question,
};
use crate::support::{MINUTE, SECOND};
use crate::world::World;

const OPENAI: &str = "voice-agreed-to:OpenAI";
const GOOGLE: &str = "voice-agreed-to:Google";

fn kept_keys(world: &World) -> Vec<String> {
    let all = all_kept(world).into_iter();
    all.map(|(key, value)| {
        assert_eq!(value, AGREED, "{key}");
        key
    })
    .collect()
}

/// Hangs up and waits until nothing of the call is left.
fn hangs_up(world: &mut World, call: CallNumber) {
    world.about_the_call(call, OnCall::HangUp);
    goes_on(world, 10);
}

/// The kinds of calls for which the computer was asked for a token, in their order.
fn tokens(world: &World) -> Vec<Value> {
    let requests = world.caller.requests.iter();
    let tokens = requests.filter(|its| its.operation == "realtime.token");
    tokens
        .map(|its| serde_json::from_str::<Value>(&its.params).unwrap()["protocols"].clone())
        .collect()
}

fn asked_about(world: &World) -> Option<(CallNumber, &str, bool)> {
    let its = question(world)?;
    Some((its.call, &its.provider, its.gets_updates))
}

#[test]
fn the_notice_names_the_company_of_the_chosen_route() {
    let ids = [
        (false, None, "OpenAI", true),
        (false, Some("openai-platform"), "OpenAI", true),
        (true, None, "Google", false),
    ];
    for (case, (is_google, named, provider, gets_updates)) in ids.into_iter().enumerate() {
        let (mut world, ids) = before_the_first_call(200 + case as u64);
        world.caller.is_google = is_google;
        world.caller.named = named;
        let call = is_asked(&mut world, &ids[0]);
        let expected = CallConsent {
            call,
            fonso: ids[0].as_str().into(),
            provider: provider.into(),
            gets_updates,
        };
        assert_eq!(question(&world), Some(&expected));
        only_routing(&world);
    }
}

#[test]
fn both_ids_of_a_company_share_one_yes() {
    let (mut world, ids) = before_the_first_call(210);
    world.caller.is_google = false;
    world.caller.named = Some("openai-platform");
    let call = is_asked(&mut world, &ids[0]);
    agrees(&mut world, call);
    assert!(world.is_on_a_call());
    hangs_up(&mut world, call);
    world.caller.named = None;
    on_a_call(&mut world, &ids[0]);
}

#[test]
fn another_provider_asks_again_and_the_earlier_yes_stays() {
    let (mut world, ids) = before_the_first_call(220);
    world.caller.is_google = false;
    let first = is_asked(&mut world, &ids[0]);
    agrees(&mut world, first);
    assert!(world.is_on_a_call());
    hangs_up(&mut world, first);

    // The person sets another voice on the computer between two calls.
    world.caller.is_google = true;
    world.caller.requests.clear();
    let android_had = prepared(&world);
    let second = is_asked(&mut world, &ids[0]);
    assert_eq!(asked_about(&world), Some((second, "Google", false)));
    goes_on(&mut world, 30);
    assert_eq!(
        world.caller.requests.len(),
        1,
        "only the route was asked for"
    );
    assert_eq!(prepared(&world), android_had);
    agrees(&mut world, second);
    assert!(world.is_on_a_call());
    hangs_up(&mut world, second);

    // Nobody is asked about either of them any more, also not by the next core.
    for is_google in [false, true] {
        world.caller.is_google = is_google;
        let call = on_a_call(&mut world, &ids[1]);
        hangs_up(&mut world, call);
    }
    world.end_core();
    assert_eq!(kept_keys(&world), [GOOGLE, OPENAI]);
    world.open();
    world.looks_into(&ids[0]);
    goes_on(&mut world, 10);
    for is_google in [true, false] {
        world.caller.is_google = is_google;
        let call = on_a_call(&mut world, &ids[0]);
        hangs_up(&mut world, call);
    }
    world.no_call_is_open();

    world.command(Kind::Leave(OnLeaving::Ask));
    world.run(SECOND);
    world.remove_phone();
    world.run(MINUTE);
    assert_eq!(world.started_over, 1);
    world.end_core();
    assert!(
        all_kept(&world).is_empty(),
        "another account is asked again"
    );
}

#[test]
fn a_setting_that_changes_below_the_notice_brings_the_next_one_and_nothing_was_sent() {
    let (mut world, ids) = before_the_first_call(230);
    world.caller.is_google = false;
    let call = is_asked(&mut world, &ids[0]);
    world.caller.is_google = true;
    let agree_to_openai = OnCall::Agree("OpenAI".into());
    let first = answers(&mut world, call, agree_to_openai.clone());
    assert_eq!(end(&world, first), Some(&End::Done));
    assert_eq!(asked_about(&world), Some((call, "Google", false)));
    only_routing(&world);
    assert_eq!(world.caller.requests.len(), 2);

    // Neither button of the first notice, and none of another call, says anything about the second one.
    let another = CallNumber { high: 1, ..call };
    for (number, what) in [
        (call, agree_to_openai),
        (call, OnCall::Decline("OpenAI".into())),
        (another, OnCall::Agree("Google".into())),
        (another, OnCall::Decline("Google".into())),
    ] {
        let late = answers(&mut world, number, what);
        assert_eq!(end(&world, late), Some(&End::Done));
        assert_eq!(asked_about(&world), Some((call, "Google", false)));
        only_routing(&world);
        assert_eq!(world.caller.requests.len(), 2);
    }
    agrees(&mut world, call);
    assert!(world.is_on_a_call());
    assert_eq!(tokens(&world), [json!(["gemini_live"])]);
    hangs_up(&mut world, call);
    world.end_core();
    assert_eq!(kept_keys(&world), [GOOGLE, OPENAI]);
}

#[test]
fn not_now_takes_the_question_away_without_a_trace() {
    let (mut world, ids) = before_the_first_call(240);
    let call = is_asked(&mut world, &ids[0]);
    let decline = OnCall::Decline(crate::consent::provider(&world).into());
    answers(&mut world, call, decline);
    assert_eq!(question(&world), None);
    assert_eq!(world.call_page(), None);
    only_routing(&world);
    world.end_core();
    assert!(all_kept(&world).is_empty());
}

/// Builds that asked about all providers at once have kept this. It's no yes to the text of today, and no error either.
#[test]
fn a_yes_that_an_older_build_has_kept_does_not_count() {
    let old = "voice-providers-agreed";
    for (case, value) in [&b"openai google"[..], b"2: openai google"]
        .into_iter()
        .enumerate()
    {
        let (mut world, ids) = before_the_first_call(250 + case as u64);
        world.end_core();
        keeps_at(&world, old, value);
        world.open();
        world.looks_into(&ids[0]);
        goes_on(&mut world, 10);
        let call = is_asked(&mut world, &ids[0]);
        only_routing(&world);
        agrees(&mut world, call);
        assert!(world.is_on_a_call());
        hangs_up(&mut world, call);
        on_a_call(&mut world, &ids[0]);
    }
}

/// With a yes to a provider the call is one from the tap on. So it goes on when the app leaves the screen before the route is known.
#[test]
fn a_call_with_a_yes_goes_on_behind_another_app() {
    let (mut world, ids) = with_calls(1, 1, false, 260);
    let on = world.truth.fonsos[&ids[0]].at;
    world.manners.insert(on, Manner::Slow(3 * SECOND));
    let (call, _) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 1);
    assert_eq!(prepared(&world), []);
    world.manners.remove(&on);
    world.signal(Signal::Back);
    goes_on(&mut world, 10);
    assert_eq!(prepared(&world), [call]);

    // But nobody can be asked there. The question is gone before anybody could see it.
    let (mut world, ids) = with_calls(1, 1, false, 261);
    world.end_core();
    let google = consent_store_without_google(&world);
    assert_eq!(google, [OPENAI]);
    world.open();
    world.looks_into(&ids[0]);
    goes_on(&mut world, 10);
    world.caller.is_google = true;
    world.manners.insert(on, Manner::Slow(3 * SECOND));
    world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 1);
    world.manners.remove(&on);
    world.signal(Signal::Back);
    goes_on(&mut world, 10);
    assert_eq!(question(&world), None);
    only_routing(&world);
}

/// Leaves only the yes to the first provider there. Says which are left.
fn consent_store_without_google(world: &World) -> Vec<String> {
    keeps_at(world, GOOGLE, b"none");
    let all = all_kept(world).into_iter();
    all.filter(|(_, value)| value == AGREED)
        .map(|(key, _)| key)
        .collect()
}

#[test]
fn a_route_that_does_not_come_is_said_by_the_call_itself() {
    let (mut world, ids) = before_the_first_call(270);
    let on = world.truth.fonsos[&ids[0]].at;
    world.manners.insert(on, Manner::LosesTheAnswer);
    let (call, _) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 25);
    let page = world.call_page().expect("it says what's wrong");
    let expected = State::Over {
        why: Why::CouldNotStart,
        was_running: false,
    };
    assert_eq!((page.call, &page.state), (call, &expected));
    assert_eq!(question(&world), None);
}

/// The computer names one provider and then wants to talk like another one. Android has the call by then, and has to let go of it before
/// the person is asked.
#[test]
fn a_kind_that_is_corrected_at_the_token_goes_back_to_the_notice() {
    let (mut world, ids) = before_the_first_call(280);
    world.caller.is_google = true;
    world.caller.named = Some("openai");
    world.caller.corrects_the_kind = true;
    let (call, _) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 1);
    assert_eq!(asked_about(&world), Some((call, "OpenAI", true)));
    let route = answers(&mut world, call, OnCall::Agree("OpenAI".into()));
    assert_eq!(end(&world, route), Some(&End::Done));
    // It has named the same provider once more, so nobody can say who would hear the person.
    let page = world.call_page().expect("it says so");
    assert!(matches!(
        page.state,
        State::Over {
            why: Why::NotThisMoment,
            ..
        }
    ));
    world.about_the_call(call, OnCall::Close);
    goes_on(&mut world, 5);

    // The next time the setting changes at just that moment.
    world.caller.is_google = false;
    world.caller.named = None;
    world.caller.orders.clear();
    world.caller.asks_for_the_microphone = true;
    let (call, _) = world.calls_a_fonso(&ids[0]);
    goes_on(&mut world, 3);
    assert_eq!(prepared(&world), [call]);
    world.caller.is_google = true;
    world.caller.asks_for_the_microphone = false;
    world.signal(Signal::Call(phone_core::CallReport::Ready(call)));
    goes_on(&mut world, 5);
    assert_eq!(asked_about(&world), Some((call, "Google", false)));
    assert!(world.caller.line.is_none(), "Android has let go of it");
    let opens = |order: &CallOrder| {
        matches!(
            order,
            CallOrder::Connect(..)
                | CallOrder::Activate(_)
                | CallOrder::Say { .. }
                | CallOrder::Gate { sound: true, .. }
                | CallOrder::Gate { picture: true, .. }
        )
    };
    assert!(!world.caller.orders.iter().any(opens));
    answers(&mut world, call, OnCall::Agree("Google".into()));
    assert!(world.is_on_a_call(), "{}", world.caller.story.join("\n"));
    assert_eq!(prepared(&world), [call, call]);
    hangs_up(&mut world, call);
    world.no_call_is_open();
    world.nothing_of_a_call_is_kept();
}
