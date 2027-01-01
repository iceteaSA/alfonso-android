//! To whom the voice goes: every call looks at its route before anything else, and only a yes to that provider lets it go on.

use phone_call::{Action, AskId, Event, Gate, Kind, Notice, Outcome, State, Why};
use serde_json::json;

use crate::support::{
    CALL, FONSO, MAC, MINUTE, MODEL, Phone, SECOND, body, granted, offer, params, refused,
};

/// A connected phone whose owner has agreed to these.
fn agreed_to(providers: &[&str]) -> Phone {
    let mut phone = Phone::without_a_yes(&[]);
    phone.does(Event::SessionUp(MAC));
    phone.does(Event::CarriesGoogle(MAC, true));
    for provider in providers {
        phone.does(Event::Agreed((*provider).to_owned()));
    }
    phone
}

fn notice(provider: &str, gets_updates: bool) -> Option<Notice> {
    Some(Notice {
        call: CALL,
        provider: provider.to_owned(),
        gets_updates,
    })
}

fn agrees(phone: &mut Phone, provider: &str) -> Vec<Action> {
    phone.does(Event::AgreeToProvider(CALL, provider.to_owned()))
}

/// The computer chooses this provider for the lookup that is out.
fn chooses(phone: &mut Phone, provider: &str) -> Vec<Action> {
    let expiry = phone.now.real + 600 * SECOND;
    phone.answers("route.select", route(provider, "d", expiry, false))
}

fn asks_only_for_the_route(actions: &[Action]) -> bool {
    matches!(actions, [Action::Ask { request, .. }] if request.operation == "route.select")
}

/// Up to the token, which is out, for a call whose route is chosen and whose Android gets ready.
fn asks_for_the_token(phone: &mut Phone) {
    phone.does(Event::Ready(CALL));
    if phone.asked("head_reader.grant").is_some() {
        phone.answers("head_reader.grant", granted(CALL, FONSO));
    }
    phone.does(Event::Offer(CALL, Some(offer())));
    phone.does(Event::LineStored(CALL));
    assert!(phone.asked("realtime.token").is_some());
}

/// Nothing of this lets a voice out: no connection to a provider, no sound and no open gate.
#[track_caller]
fn opens_nothing(actions: &[Action]) {
    let opens = |action: &Action| match action {
        Action::Gate(gate) => *gate != Gate::SHUT,
        Action::Connect(..)
        | Action::Post { .. }
        | Action::Say { .. }
        | Action::Activate(_)
        | Action::StartCamera { .. } => true,
        _ => false,
    };
    assert!(!actions.iter().any(opens), "{actions:?}");
}

fn wants(protocol: &str) -> Outcome {
    refused(
        "protocol_unsupported",
        &json!({ "class": "permanent", "protocol": protocol }),
    )
}

fn route(provider: &str, decision: &str, expiry: i64, local: bool) -> Outcome {
    body(
        &json!({"decision_id": decision, "expires_at_ms": expiry, "engine": {
            "provider": provider, "model": MODEL, "module": "colliculus", "local": local,
        }}),
    )
}

#[test]
fn only_the_recorded_route_request_leaves_before_the_yes_and_once_more_after_it() {
    let recorded: serde_json::Value = serde_json::from_str(include_str!(
        "../../../phone-voice/fixtures/route-select-media-v1/voice-front-token-realtime.json"
    ))
    .unwrap();
    let mut phone = agreed_to(&[]);
    let actions = phone.calls();
    let [
        Action::Ask {
            computer: MAC,
            request,
            ..
        },
    ] = actions.as_slice()
    else {
        panic!("{actions:?}")
    };
    assert_eq!(request.service, "striatum");
    assert_eq!(request.operation, recorded["request"]["method"]);
    assert_eq!(params(request), recorded["request"]["params"]);
    assert_eq!(phone.page().state, State::Connecting);
    assert_eq!(phone.calls.needs_consent(), None);

    let answer = route(
        "openai",
        "chosen-by-the-computer",
        phone.now.real + 600 * SECOND,
        false,
    );
    assert!(phone.answers("route.select", answer).is_empty());
    assert_eq!(phone.calls.needs_consent(), notice("OpenAI", true));
    for event in [
        Event::Seen(true),
        Event::Ready(CALL),
        Event::Camera(CALL, true),
        Event::Offer(CALL, Some(offer())),
    ] {
        assert!(phone.does(event).is_empty());
    }
    assert!(phone.after(60 * SECOND).is_empty());
    assert_eq!(phone.calls.gate(), Gate::SHUT);
    assert!(phone.out.is_empty());
    assert!(phone.lines.is_empty());

    let actions = agrees(&mut phone, "OpenAI");
    assert!(asks_only_for_the_route(&actions), "{actions:?}");
    let Some(Action::Ask { request, .. }) = actions.first() else {
        unreachable!()
    };
    assert_eq!(params(request), recorded["request"]["params"]);
    let answer = route(
        "openai",
        "chosen-once-more",
        phone.now.real + 600 * SECOND,
        false,
    );
    assert_eq!(
        phone.answers("route.select", answer),
        [Action::Prepare(CALL)]
    );
    let actions = phone.does(Event::Ready(CALL));
    assert!(
        matches!(actions.as_slice(), [Action::MakeOffer(CALL, Kind::OpenAi), Action::Ask { request, .. }] if request.operation == "head_reader.grant"),
        "{actions:?}"
    );
    assert!(
        phone
            .answers("head_reader.grant", granted(CALL, FONSO))
            .is_empty()
    );
    assert!(matches!(
        phone.does(Event::Offer(CALL, Some(offer()))).as_slice(),
        [Action::StoreLine(_)]
    ));
    let actions = phone.does(Event::LineStored(CALL));
    assert!(
        matches!(actions.as_slice(), [Action::Ask { request, .. }] if request.operation == "realtime.token"),
        "{actions:?}"
    );
    let token = params(&phone.request("realtime.token"));
    assert_eq!(token["decision_id"], "chosen-once-more");
    assert_eq!(token["protocols"], json!(["openai_live"]));
}

#[test]
fn no_provider_unknown_provider_and_local_engine_never_ask_for_consent() {
    let mut phone = agreed_to(&[]);
    let expires = phone.now.real + SECOND;
    for (outcome, why) in [
        (
            refused("privacy_local_only", &json!({})),
            Why::VoiceStaysHome,
        ),
        (route("unknown", "d", expires, false), Why::NotNow),
        (route("local", "d", expires, true), Why::NotNow),
        (route("openai", "d", expires, true), Why::NotNow),
    ] {
        phone.calls();
        assert!(phone.answers("route.select", outcome).is_empty());
        assert_eq!(phone.over(), (why, false));
        assert_eq!(phone.calls.needs_consent(), None);
        assert!(agrees(&mut phone, "OpenAI").is_empty());
        phone.does(Event::Close(CALL));
    }
}

/// Every id of a company is the same company, and whoever isn't asked about it is asked.
#[test]
fn a_yes_counts_for_its_company_and_for_no_other() {
    for (agreed, id, asks) in [
        (&["OpenAI"][..], "openai", None),
        (&["OpenAI"], "openai-platform", None),
        (&["Google"], "google", None),
        (&["OpenAI", "Google"], "google", None),
        (&["OpenAI"], "google", notice("Google", false)),
        (&["Google"], "openai", notice("OpenAI", true)),
        (&["Google"], "openai-platform", notice("OpenAI", true)),
        (&["openai", "Openai"], "openai", notice("OpenAI", true)),
        (&[], "google", notice("Google", false)),
    ] {
        let mut phone = agreed_to(agreed);
        assert!(asks_only_for_the_route(&phone.calls()));
        let actions = chooses(&mut phone, id);
        assert_eq!(phone.calls.needs_consent(), asks, "{agreed:?}, {id}");
        let prepares: &[Action] = if asks.is_some() {
            &[]
        } else {
            &[Action::Prepare(CALL)]
        };
        assert_eq!(actions, prepares, "{agreed:?}, {id}");
        // Without a yes it can wait for any time, and nothing else leaves.
        if asks.is_some() {
            assert_eq!(phone.after(10 * MINUTE), []);
            assert_eq!(phone.calls.gate(), Gate::SHUT);
        }
    }
}

#[test]
fn a_setting_that_changes_below_the_notice_brings_the_next_one() {
    let mut phone = agreed_to(&[]);
    phone.calls();
    chooses(&mut phone, "openai");
    assert!(asks_only_for_the_route(&agrees(&mut phone, "OpenAI")));
    assert_eq!(phone.calls.needs_consent(), None);
    assert_eq!(chooses(&mut phone, "google"), []);
    assert_eq!(phone.calls.needs_consent(), notice("Google", false));
    // A late press on the first one, and one for another call.
    assert_eq!(agrees(&mut phone, "OpenAI"), []);
    let other = Event::AgreeToProvider(phone_call::CallNumber(9), "Google".to_owned());
    assert_eq!(phone.does(other), []);
    assert_eq!(phone.calls.needs_consent(), notice("Google", false));

    assert!(asks_only_for_the_route(&agrees(&mut phone, "Google")));
    // Now the person has agreed to both for this call, so the way back needs no third notice.
    assert_eq!(chooses(&mut phone, "openai"), [Action::Prepare(CALL)]);
    asks_for_the_token(&mut phone);
    let token = params(&phone.request("realtime.token"));
    assert_eq!(token["protocols"], json!(["openai_live"]));
}

/// The yes to a call is not yet one for good. The caller says that when it's on the storage.
#[test]
fn a_yes_that_was_not_kept_counts_for_its_own_call_only() {
    let mut phone = agreed_to(&[]);
    phone.calls();
    chooses(&mut phone, "openai");
    agrees(&mut phone, "OpenAI");
    assert_eq!(chooses(&mut phone, "openai"), [Action::Prepare(CALL)]);
    phone.does(Event::HangUp(CALL));
    assert!(!phone.calls.has_agreed());
    phone.does(Event::Agreed("OpenAI".to_owned()));
    assert!(phone.calls.has_agreed());
}

/// The question for the microphone can stand longer than the choice counts.
#[test]
fn a_choice_that_is_over_is_replaced_and_looked_at_again() {
    let up_to_a_new_choice = || {
        let mut phone = agreed_to(&["OpenAI"]);
        phone.does(Event::Clock(MAC, phone.now.real - phone.now.steady));
        phone.calls();
        let answer = route("openai", "old", phone.now.real + 5 * SECOND, false);
        assert_eq!(
            phone.answers("route.select", answer),
            [Action::Prepare(CALL)]
        );
        phone.after(5 * SECOND);
        let actions = phone.does(Event::Ready(CALL));
        assert!(
            matches!(&actions[..], [Action::MakeOffer(CALL, Kind::OpenAi), Action::Ask { request, .. }] if request.operation == "route.select"),
            "nobody hears of the Fonso before it's known who speaks: {actions:?}"
        );
        phone
    };
    let mut phone = up_to_a_new_choice();
    let answer = route("openai", "new", phone.now.real + 600 * SECOND, false);
    phone.answers("route.select", answer);
    asks_for_the_token(&mut phone);
    assert_eq!(
        params(&phone.request("realtime.token"))["decision_id"],
        "new"
    );

    let mut phone = up_to_a_new_choice();
    assert_eq!(chooses(&mut phone, "google"), [Action::HangUp(CALL)]);
    assert_eq!(phone.calls.needs_consent(), notice("Google", false));
    assert!(phone.out.is_empty() && phone.lines.is_empty());
    agrees(&mut phone, "Google");
    assert_eq!(chooses(&mut phone, "google"), [Action::Prepare(CALL)]);
    asks_for_the_token(&mut phone);
}

/// Up to the refusal of a token that wants another kind of call than the chosen provider has. Then the route is asked for once more.
fn corrected(agreed: &[&str]) -> Phone {
    let mut phone = agreed_to(agreed);
    phone.calls();
    chooses(&mut phone, "openai");
    asks_for_the_token(&mut phone);
    let first = phone.request("realtime.token");
    assert_eq!(params(&first)["protocols"], json!(["openai_live"]));
    let actions = phone.answers("realtime.token", wants("gemini_live"));
    assert!(asks_only_for_the_route(&actions), "{actions:?}");
    phone
}

#[test]
fn a_corrected_kind_of_another_provider_goes_on_with_a_new_choice_and_a_yes_to_it() {
    let mut phone = corrected(&["OpenAI", "Google"]);
    let actions = chooses(&mut phone, "google");
    assert!(
        matches!(&actions[..], [Action::StoreLine(_)]),
        "{actions:?}"
    );
    assert_eq!(phone.calls.needs_consent(), None);
    phone.does(Event::LineStored(CALL));
    let token = params(&phone.request("realtime.token"));
    assert_eq!(token["protocols"], json!(["gemini_live"]));
    assert_eq!(token["call_id"], json!(CALL.id()));
}

#[test]
fn a_corrected_kind_of_another_provider_brings_the_notice_before_any_media_path() {
    let mut phone = corrected(&["OpenAI"]);
    let actions = chooses(&mut phone, "google");
    assert_eq!(actions, [Action::HangUp(CALL)], "Android lets go of it");
    assert_eq!(phone.calls.needs_consent(), notice("Google", false));
    assert_eq!(phone.page().state, State::Connecting);
    // The permission for the chat, which the computer has given already, is kept alive. Everything else waits.
    for _ in 0..5 {
        let actions = phone.after(MINUTE);
        opens_nothing(&actions);
        assert_eq!(phone.calls.gate(), Gate::SHUT);
        assert_eq!(phone.asked("realtime.token"), None);
        phone.answers("head_reader.grant", granted(CALL, FONSO));
    }
    for event in [
        Event::Ready(CALL),
        Event::Offer(CALL, Some(offer())),
        Event::LineStored(CALL),
        Event::Active(CALL),
    ] {
        assert_eq!(phone.does(event), []);
    }

    assert!(asks_only_for_the_route(&agrees(&mut phone, "Google")));
    assert_eq!(chooses(&mut phone, "google"), [Action::Prepare(CALL)]);
    asks_for_the_token(&mut phone);
    let token = params(&phone.request("realtime.token"));
    assert_eq!(token["protocols"], json!(["gemini_live"]));

    // A no to that notice leaves nothing open at the computer.
    let mut phone = corrected(&["OpenAI"]);
    chooses(&mut phone, "google");
    let actions = phone.does(Event::DiscardSelection(CALL));
    opens_nothing(&actions);
    assert_eq!(phone.over(), (Why::HungUp, false));
    assert!(phone.asked("realtime.call_ended").is_some());
    assert!(phone.asked("head_reader.end").is_some());
}

#[test]
fn a_computer_that_contradicts_itself_about_the_provider_gets_no_call() {
    // Another id of the same company is the same provider.
    for id in ["openai", "openai-platform"] {
        let mut phone = corrected(&["OpenAI", "Google"]);
        let actions = chooses(&mut phone, id);
        opens_nothing(&actions);
        assert!(actions.contains(&Action::HangUp(CALL)));
        assert_eq!(phone.over(), (Why::NotThisMoment, false));
        assert!(phone.page().can_try_again);
        assert_eq!(phone.asked("realtime.token"), None);
        assert!(phone.asked("realtime.call_ended").is_some());
    }
}

/// The page of the call is closed, or the app has gone to another page. A notice would come out of nowhere there.
#[test]
fn whoever_has_left_the_page_gets_no_notice_and_a_call_with_a_yes_goes_on() {
    let mut phone = agreed_to(&["OpenAI"]);
    phone.calls();
    assert_eq!(phone.does(Event::DiscardSelection(CALL)), []);
    assert_eq!(chooses(&mut phone, "openai"), [Action::Prepare(CALL)]);

    let mut phone = agreed_to(&["OpenAI"]);
    phone.calls();
    phone.does(Event::DiscardSelection(CALL));
    assert_eq!(chooses(&mut phone, "google"), []);
    assert_eq!(phone.over(), (Why::NotThisMoment, false));

    // Without any yes there is no call yet that could go on.
    let mut phone = agreed_to(&[]);
    phone.calls();
    let ask: AskId = phone.asked("route.select").unwrap();
    let actions = phone.does(Event::DiscardSelection(CALL));
    assert_eq!(actions, [Action::Forget(ask)]);
    assert_eq!(phone.calls.page(), None);
}

#[test]
fn a_route_that_does_not_come_in_time_ends_the_call_with_its_reason() {
    for agreed in [&[][..], &["OpenAI"]] {
        let mut phone = agreed_to(agreed);
        phone.calls();
        phone.after(20 * SECOND);
        assert_eq!(phone.over(), (Why::CouldNotStart, false));
        assert_eq!(phone.calls.needs_consent(), None);
    }
}
