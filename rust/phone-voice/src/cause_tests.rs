use chat_outbox::ComputerId;
use phone_causes::{Language, Leads, Piece, View};
use serde_json::{Value, json};

use crate::recording::{Kept, Step, read, record};
use crate::wire::{JobIs, Refusal, read_job_status};
use crate::{Failure, Record, Why};

fn show() -> View<'static> {
    View {
        module: "colliculus",
        computer: "studio",
        computer_id: Some("computer-1"),
        clock_ahead: Some(0),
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

fn saved_before_causes() -> Kept {
    let bytes = b"\x01{\"field\":\"fonso:mila\",\"fonso\":\"mila\",\"home\":\"computer-1\",\"began\":1800000000000,\"step\":{\"failed\":{\"why\":\"refused\",\"code\":\"key_refused\"}},\"ended_jobs\":0}";
    read(&Record::new(bytes.to_vec())).unwrap()
}

#[test]
fn causes_are_optional_in_an_older_recording() {
    let Step::Failed(failure) = saved_before_causes().step else {
        panic!("the recording should still be marked failed");
    };
    assert_eq!(failure.why, Why::Refused);
    assert_eq!(failure.code.as_deref(), Some("key_refused"));
    assert!(failure.offers().try_again);
    assert!(failure.trouble(&show()).is_none());
}

#[test]
fn causes_from_a_failed_job_keep_their_facts_across_a_restart() {
    let before = include_str!(
        "../fixtures/causes-v1-failures-pretag/before/samples/spend-limit-v1.1/voice-message-key-limit.json"
    );
    let after = include_str!(
        "../fixtures/causes-v1-failures-pretag/after/samples/spend-limit-v1.1/voice-message-key-limit.json"
    );
    let failure = |sample| {
        let sample: Value = serde_json::from_str(sample).unwrap();
        let JobIs::Failed(refusal) = read_job_status(&sample["answer"].to_string()).unwrap() else {
            panic!("the job should have failed");
        };
        Failure::of(&refusal, &ComputerId::new("computer-2"))
    };
    let before = failure(before);
    let after = failure(after);
    assert_eq!(before.why, Why::SpendingLimit { card: None });
    assert_eq!(before.why, after.why);
    assert_eq!(before.offers(), after.offers());
    assert!(before.trouble(&show()).is_none());

    let mut old = saved_before_causes();
    old.step = Step::Failed(after);
    let restored: Kept = read(&record(&old)).unwrap();
    assert_eq!(restored, old);
    let Step::Failed(failure) = restored.step else {
        panic!("the stored recording should have failed");
    };
    assert_eq!(failure.answered_on.as_ref().unwrap().as_str(), "computer-2");
    assert_eq!(
        failure.causes.as_ref().unwrap()[0]["values"]["resets_at"],
        2_000_000_000_000_i64
    );
    let trouble = failure.trouble(&show()).unwrap();
    assert_eq!(
        sentences_text(&trouble.says),
        "The spending limit for this key is reached."
    );
    assert!(trouble.help.unwrap().pieces.iter().any(|piece| matches!(
        piece,
        Piece::Time {
            at: 2_000_000_000_000,
            ..
        } | Piece::Countdown {
            until: 2_000_000_000_000
        }
    )));
}

fn sentences_text(sentence: &phone_causes::Sentence) -> String {
    sentence
        .pieces
        .iter()
        .fold(String::new(), |mut text, piece| {
            match piece {
                Piece::Words(words) | Piece::Name { text: words, .. } => text.push_str(words),
                other => panic!("unexpected piece in a plain sentence: {other:?}"),
            }
            text
        })
}

#[test]
fn causes_on_a_refusal_use_the_current_language_without_changing_why() {
    let failure = with_causes(json!([{
        "code": "key_refused", "group": "sign_in", "started": "unknown",
        "values": {"provider": {"id": "openai"}}, "future_fact": true
    }]));
    assert_eq!(failure.why, Why::Refused);
    assert!(failure.is_engine_fault());
    assert!(failure.offers().try_again);
    assert_eq!(failure.causes.as_ref().unwrap()[0]["future_fact"], true);
    let mut view = show();
    let english = failure.trouble(&view).unwrap();
    assert_eq!(
        english.step,
        Some(Leads::SignIns {
            provider: Some("openai".into())
        })
    );
    assert!(english.doubt.is_none());
    view.language = Language::German;
    let german = failure.trouble(&view).unwrap();
    assert_eq!(
        sentences_text(&english.says),
        "OpenAI doesn’t accept the saved key."
    );
    assert_eq!(
        sentences_text(&german.says),
        "OpenAI akzeptiert den gespeicherten Schlüssel nicht."
    );

    for why in [Why::NoEngine, Why::NoEngineForThis] {
        assert!(
            Failure {
                why,
                ..failure.clone()
            }
            .trouble(&view)
            .is_some()
        );
    }
    assert!(
        Failure {
            why: Why::TooLarge,
            ..failure
        }
        .trouble(&view)
        .is_none()
    );
}

#[test]
fn causes_use_the_forwarding_modules_words_or_leave_the_existing_sentence() {
    for code in ["key_not_for_this", "keys_unreadable"] {
        assert!(
            with_causes(json!([{"code": code, "group": "sign_in"}]))
                .trouble(&show())
                .is_some()
        );
    }
    for code in [
        "database_damaged",
        "database_foreign",
        "database_in_use",
        "database_internal",
        "database_newer",
        "database_unavailable",
        "deletions_unreadable",
        "disk_full",
    ] {
        let failure = with_causes(
            json!([{"code": code, "group": "internal", "module": "cortexkit-store", "values": {"module": {"id": "colliculus"}}}]),
        );
        let trouble = failure
            .trouble(&show())
            .unwrap_or_else(|| panic!("no words for {code}"));
        assert!(trouble.help.is_some(), "{code}");
        if code == "disk_full" {
            assert!(sentences_text(&trouble.says).contains("Voice and Media"));
        }
    }
    for causes in [
        json!([{"code": "future", "group": "limit"}]),
        json!([{"code": "key_refused", "group": "sign_in"}, false]),
        json!({}),
    ] {
        let failure = with_causes(causes);
        assert_eq!(failure.why, Why::Refused);
        assert!(failure.trouble(&show()).is_none());
    }
}

fn with_causes(causes: Value) -> Failure {
    // The sample supplies the refusal shape; these causes do not have recordings of their own yet.
    let mut sample: Value = serde_json::from_str(include_str!(
        "../fixtures/cause-refusals-v1/before/phone-voice-message/submit_routing_refused.json"
    ))
    .unwrap();
    sample["answer"]["code"] = json!("engine_unavailable");
    sample["answer"]["detail"]
        .as_object_mut()
        .unwrap()
        .remove("routing_code");
    sample["answer"]["detail"]["causes"] = causes;
    let answer = &sample["answer"];
    let refusal = Refusal::read(
        answer["code"].as_str().unwrap(),
        Some(&answer["detail"].to_string()),
    );
    Failure::of(&refusal, &ComputerId::new("computer-1"))
}
