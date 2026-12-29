use phone_call::{Answer, Event, Outcome, Why};
use phone_causes::{Language, Leads, Piece, View};
use serde_json::{Value, json};

use crate::support::{CALL, Phone, refused, says, watch_says};

fn show() -> View<'static> {
    View {
        module: "colliculus",
        computer: "studio",
        computer_id: Some("pc"),
        clock_ahead: None,
        app_version: "1.2.3",
        language: Language::English,
        names: &(),
        fonso: None,
        may_unlock: false,
        may_install: false,
        changes: true,
        same_again: false,
    }
}

fn key_refused() -> Value {
    // Keep the shape of the recorded token refusal but supply a key refusal, which has not been recorded yet.
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/cause-refusals-v1/before/phone-gpt-live-v1/token_offer_invalid.json"
    ))
    .unwrap();
    let mut detail = sample["answer"]["detail"].clone();
    detail["field"] = Value::Null;
    detail["class"] = json!("permanent");
    detail["causes"] = json!([{
        "code": "key_refused", "group": "sign_in", "started": "unknown",
        "values": {"provider": {"id": "openai"}}
    }]);
    detail
}

#[test]
fn causes_of_a_refused_key_do_not_change_how_either_provider_starts() {
    for mut phone in [Phone::asks(), Phone::asks_for_google()] {
        phone.answers("realtime.token", refused("key_refused", &key_refused()));
        assert_eq!(phone.over(), (Why::CouldNotStart, false));
        let page = phone.page();
        assert!(!page.closes_by_itself && page.can_try_again);
        let trouble = page.trouble(&show()).unwrap();
        assert_eq!(
            trouble.step,
            Some(Leads::SignIns {
                provider: Some("openai".into())
            })
        );
        assert!(trouble.help.is_some() && trouble.doubt.is_none());
        assert_eq!(
            page.trouble(&View {
                language: Language::German,
                ..show()
            })
            .unwrap()
            .says
            .language,
            Language::German
        );
    }
    let mut google = Phone::asks_for_google();
    google.gets_a_pass();
    google.connects();
    google.answers(
        "realtime.call_started",
        refused("key_refused", &key_refused()),
    );
    assert_eq!(google.over(), (Why::CouldNotStart, false));
    assert!(google.page().trouble(&show()).is_some());
}

#[test]
fn causes_of_a_recorded_end_keep_the_spending_card_for_both_providers() {
    let cases = [
        (
            Phone::runs as fn() -> Phone,
            "event",
            [
                include_str!(
                    "../../fixtures/causes-v1-failures-pretag/before/samples/spend-limit-v1.1/call-ended.json"
                ),
                include_str!(
                    "../../fixtures/causes-v1-failures-pretag/after/samples/spend-limit-v1.1/call-ended.json"
                ),
            ],
        ),
        (
            Phone::runs_with_google as fn() -> Phone,
            "answer",
            [
                include_str!(
                    "../../fixtures/causes-v1-failures-pretag/before/samples/phone-gemini-live-v1/watch_ended_spend_limit_reached.json"
                ),
                include_str!(
                    "../../fixtures/causes-v1-failures-pretag/after/samples/phone-gemini-live-v1/watch_ended_spend_limit_reached.json"
                ),
            ],
        ),
    ];
    for (running, entry, samples) in cases {
        for (index, sample) in samples.iter().enumerate() {
            let mut phone = running();
            let sample: Value = serde_json::from_str(sample).unwrap();
            let mut end = sample[entry].clone();
            end["call_id"] = json!(CALL.id());
            let event = watch_says(CALL, &end);
            phone.does(Event::Watched(phone.watch.unwrap(), event));
            assert_eq!(
                phone.over(),
                (
                    Why::SpendLimit {
                        card: Some("example-card".into())
                    },
                    true
                )
            );
            assert!(!phone.page().closes_by_itself);
            assert_eq!(phone.page().trouble(&show()).is_some(), index == 1);
        }
    }
}

#[test]
fn causes_accompany_a_better_reason_in_the_answer_to_our_end() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/spend-limit-v1.3/call-ended.json"
    ))
    .unwrap();
    let mut answer = sample["ended_answer"].clone();
    answer["call_id"] = json!(CALL.id());
    // The recorded idempotent answer supplies the failure; add a typed spending limit with its reset time.
    answer["causes"] = json!([{
        "code": "key_spending_limit_reached", "group": "limit", "started": "yes",
        "values": {"resets_at": 2_000_000_000_000_i64}
    }]);
    let mut phone = Phone::runs();
    phone.does(Event::HangUp(CALL));
    assert_eq!(phone.over(), (Why::HungUp, true));
    phone.answers(
        "realtime.call_ended",
        Outcome::Ran(Answer::Body(serde_json::to_vec(&answer).unwrap())),
    );
    assert_eq!(
        phone.over(),
        (
            Why::SpendLimit {
                card: Some("example-card".into())
            },
            true
        )
    );
    let page = phone.page();
    assert!(page.can_try_again && !page.closes_by_itself);
    let trouble = page.trouble(&show()).unwrap();
    assert!(trouble.doubt.is_none());
    assert!(trouble.help.unwrap().pieces.iter().any(|piece| matches!(
        piece,
        Piece::Time {
            at: 2_000_000_000_000,
            ..
        }
    )));
}

#[test]
fn causes_can_explain_a_generic_failed_end_but_not_a_clean_end_or_native_message() {
    let mut event = json!({"type": "ended", "causes": key_refused()["causes"]});
    let mut clean = Phone::runs();
    clean.does(Event::Watched(
        clean.watch.unwrap(),
        watch_says(CALL, &event),
    ));
    assert_eq!(clean.over(), (Why::ComputerEnded, true));
    assert!(clean.page().trouble(&show()).is_none());

    event["failure"] = json!({"code": "key_refused"});
    let mut failed = Phone::runs();
    failed.does(Event::Watched(
        failed.watch.unwrap(),
        watch_says(CALL, &event),
    ));
    assert_eq!(failed.over(), (Why::ComputerEnded, true));
    assert!(failed.page().trouble(&show()).is_some());

    let mut native = Phone::runs();
    native.does(Event::Provider(
        CALL,
        says(&json!({"type": "session.closed", "causes": event["causes"]})),
    ));
    assert_eq!(native.over(), (Why::ProviderLost, true));
    assert!(native.page().causes.is_none());
}
