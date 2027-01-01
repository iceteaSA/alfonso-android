use chat_outbox::{
    Awaits, Causes, ForNow, MessageId, ModelEnd, NotBack, Offers, PausedBy, WaitsFor, Why,
    WithoutEnd,
};
use outbox_words::Step;
use serde_json::{Value, json};

use super::*;

fn words() -> Words {
    Words {
        computers: Arc::new([(ComputerId::new("c1"), Arc::from("Studio"))].into()),
        fonsos: Arc::new(
            [(
                FonsoId::new("cedar"),
                FonsoName {
                    name: Some("Cedar".into()),
                    on: Some(ComputerId::new("c1")),
                },
            )]
            .into(),
        ),
        models: Arc::new(
            [(
                Arc::from("anthropic/claude-opus-5-6"),
                Arc::from("Claude Opus 5.6"),
            )]
            .into(),
        ),
        ..Words::default()
    }
}

fn message(state: State) -> Message {
    Message {
        id: MessageId::new("message"),
        first_id: MessageId::new("message"),
        to: To::Fonso {
            fonso: FonsoId::new("cedar"),
            mode: None,
        },
        went_to: None,
        refused_by: None,
        text: "The map is ready.".into(),
        files: Vec::new(),
        written: 0,
        state,
        has_left_unanswered: false,
        taking_back: None,
        offers: Offers::default(),
    }
}

fn wait(by: ForNow, in_doubt: bool) -> State {
    State::Waiting {
        account_reset_at_ms: None,
        what: WaitsFor::Refusal {
            by,
            next: None,
            until: None,
        },
        since: 0,
        may_have_arrived: in_doubt,
        causes: None,
    }
}

fn held(by: WithoutEnd) -> State {
    State::Taken {
        awaits: Some(Awaits {
            party: "runner".into(),
            reason: "waiting".into(),
            without_end: Some(by),
            ..Awaits::default()
        }),
    }
}

fn stop(why: Why) -> State {
    State::Stopped {
        account_reset_at_ms: None,
        why,
        code: None,
        since: 0,
        causes: None,
    }
}

fn reason(words: &Words, state: State) -> (String, Option<Help>) {
    let says = words.show(&message(state), None).says.unwrap();
    let words = sentences::text(says.text.as_ref().unwrap_or(&says.title));
    (words.replace(['\u{2068}', '\u{2069}'], ""), says.helps)
}

#[test]
fn chat_waiting_words_keep_uncertain_delivery_distinct_from_a_held_message() {
    let words = words();
    for state in [
        wait(ForNow::VaultNotOpen, false),
        held(WithoutEnd::Refusal(ForNow::VaultNotOpen)),
    ] {
        assert_eq!(reason(&words, state), (
            "The Credential Vault on Studio is locked or still starting. Your message goes out when the vault is ready.".into(),
            Some(Help::Step(Step::UnlockVault)),
        ));
    }
    let (dropped, help) = reason(&words, wait(ForNow::VaultNotOpen, true));
    assert_eq!(
        dropped,
        "It may have arrived already. This phone keeps trying, and the Fonso won’t get it twice."
    );
    assert_eq!(help, None);
    assert_eq!(
        reason(&words, held(WithoutEnd::Asleep)).0,
        "This waits until Cedar wakes up."
    );
}

#[test]
fn chat_waiting_words_name_the_folder_only_when_given_and_never_name_a_time_for_a_held_reply() {
    let words = words();
    let restore = |reason, path| ForNow::Restoring { reason, path };
    let path = Some("/home/mila/meadow".into());
    let (body, help) = reason(
        &words,
        wait(restore(NotBack::NeedsFolder, path.clone()), false),
    );
    assert_eq!(
        body,
        "This chat comes back once its folder is chosen on Studio. It was /home/mila/meadow. Your message goes out when the chat is back."
    );
    assert_eq!(help, Some(Help::ChooseFolder(path)));
    let (body, help) = reason(
        &words,
        held(WithoutEnd::Refusal(restore(NotBack::NeedsFolder, None))),
    );
    assert_eq!(
        body,
        "This chat comes back once its folder is chosen on Studio. Your message goes out when the chat is back."
    );
    assert_eq!(help, Some(Help::ChooseFolder(None)));
    for why in [NotBack::Underway, NotBack::StillUsed, NotBack::Failing] {
        assert!(
            reason(&words, held(WithoutEnd::Refusal(restore(why, None))))
                .0
                .ends_with("Your message goes out when the chat is back.")
        );
    }
    for (by, body, help) in [
        (
            PausedBy::SignIn,
            "Cedar’s last reply is paused until its sign-in or key works again. Your message goes out when the reply goes on.",
            Some(Help::Step(Step::OpenSignIns)),
        ),
        (
            PausedBy::AccountLimit,
            "Cedar’s last reply is paused until a model account has room. Your message goes out when the reply goes on.",
            None,
        ),
        (
            PausedBy::SpendLimit,
            "A spending limit pauses Cedar’s last reply. Your message goes out when the reply goes on.",
            Some(Help::Step(Step::RaiseLimit)),
        ),
        (
            PausedBy::SpendCheck,
            "This Fonso’s last reply waits until your spending can be checked. Your message goes out when the reply goes on.",
            None,
        ),
        (
            PausedBy::HeldTool,
            "Cedar’s last reply waits for an approval. Your message goes out when the reply goes on.",
            Some(Help::Step(Step::OpenApprovals)),
        ),
        (
            PausedBy::Restart,
            "Cedar’s last reply goes on after a restart.",
            None,
        ),
        (
            PausedBy::Other(Some("new code".into())),
            "Cedar’s last reply is paused.",
            None,
        ),
    ] {
        let outbox = reason(&words, wait(ForNow::ReplyPaused(by.clone()), false));
        let at_computer = reason(&words, held(WithoutEnd::Refusal(ForNow::ReplyPaused(by))));
        assert_eq!(outbox, at_computer);
        assert_eq!(outbox, (body.into(), help));
    }
}

#[test]
fn chat_waiting_words_distinguish_a_spending_check_from_a_limit() {
    let words = words();
    assert_eq!(
        reason(&words, wait(ForNow::SpendCheck, false)).0,
        "Waiting: your spending can’t be checked right now."
    );
    assert_eq!(
        reason(&words, stop(Why::SpendCheckUnavailable)).0,
        "Your spending couldn’t be checked, so this wasn’t sent."
    );
    assert_eq!(
        reason(&words, stop(Why::SpendingPlacementChanged)).0,
        "The spending check was for a different key or cost. Send it again to check the current cost."
    );
    assert_eq!(
        reason(&words, stop(Why::CostDeclined)).0,
        "You didn’t allow what this message costs, so it wasn’t sent."
    );
}

#[test]
fn chat_waiting_words_for_a_stopped_message_only_name_known_models_and_providers() {
    let words = words();
    let model = |end, provider: &str, model: &str| Why::ModelGone {
        end,
        provider: Some(provider.into()),
        model: Some(model.into()),
    };
    let stopped = |why| reason(&words, stop(why)).0;
    assert_eq!(
        stopped(Why::NotRestored {
            reason: NotBack::NeedsOwner,
            path: None
        }),
        "This chat can be read here, but nobody on Studio answers for its account yet."
    );
    assert_eq!(
        stopped(Why::NotBackedUp),
        "This chat’s messages are missing on Studio, and the backup doesn’t hold them."
    );
    assert_eq!(
        stopped(Why::WasMoving),
        "This Fonso was still moving or changing its program."
    );
    assert_eq!(
        stopped(model(ModelEnd::NotSignedIn, "anthropic", "claude-opus-5-6")),
        "No key or sign-in for Claude is left on Studio. Add one there or choose another model, then send again."
    );
    assert_eq!(
        stopped(model(ModelEnd::NotSignedIn, "unknown-provider", "raw-id")),
        "No key or sign-in is left for this Fonso’s model. Add one on Studio or choose another model, then send again."
    );
    assert_eq!(
        stopped(model(ModelEnd::Unknown, "anthropic", "claude-opus-5-6")),
        "Claude Opus 5.6 isn’t available on Studio any more. Choose another model, then send again."
    );
    assert_eq!(
        stopped(model(ModelEnd::Unknown, "anthropic", "raw-id")),
        "This Fonso’s model isn’t available any more. Choose another model, then send again."
    );
}

#[test]
fn chat_waiting_words_keep_the_retry_time_of_a_message_held_by_the_runner() {
    let words = words();
    let next = 1_800_000_060_000;
    for (reason, expected) in [
        ("account_limit", "Usage limit reached. Next try:"),
        (
            "spend_check",
            "Waiting: your spending can’t be checked right now. Next try:",
        ),
        (
            "spending_unsettled",
            "Waiting: your spending can’t be checked right now. Next try:",
        ),
    ] {
        let message = message(State::Taken {
            awaits: Some(Awaits {
                party: "runner".into(),
                reason: reason.into(),
                next: Some(next),
                ..Awaits::default()
            }),
        });
        let standing = words.show(&message, None);
        assert_eq!(standing.stands, MessageLook::Taken);
        let says = standing.says.expect("the runner named a time");
        let text = if reason == "account_limit" {
            assert!(says.text.is_none());
            says.title
        } else {
            says.text.expect("the time follows the spending warning")
        };
        assert!(sentences::text(&text).starts_with(expected));
        assert!(
            text.pieces
                .iter()
                .any(|piece| matches!(piece, sentences::Piece::Time { at, .. } if *at == next))
        );
    }
}

#[test]
fn chat_waiting_words_keep_the_computers_reason_time_action_and_details() {
    let words = words();
    let causes =
        |value: Value| serde_json::from_value::<Causes>(Value::String(value.to_string())).unwrap();
    let key = causes(
        json!([{"module":"llm-runner", "code":"key_refused", "group":"sign_in", "values":{"provider":{"id":"anthropic"}}}]),
    );
    let now = 1_800_000_000_000;
    let mut message = message(State::Waiting {
        account_reset_at_ms: None,
        what: WaitsFor::Refusal {
            by: ForNow::AccountLimit,
            next: Some(now + 60_000),
            until: Some(now + 120_000),
        },
        since: now,
        may_have_arrived: false,
        causes: Some(key),
    });
    message.offers = Offers {
        try_now: true,
        edit: true,
        delete: true,
        ..Offers::default()
    };
    let standing = words.show(&message, None);
    assert_eq!(standing.stands, MessageLook::Waiting);
    assert_eq!(
        standing
            .buttons
            .iter()
            .map(|(command, label)| (*command, sentences::text(label)))
            .collect::<Vec<_>>(),
        [
            (Command::TryNow, "Try now".into()),
            (Command::Edit, "Edit".into()),
            (Command::Delete, "Delete".into()),
        ]
    );
    let says = standing.says.unwrap();
    assert_eq!(says.helps, Some(Help::Step(Step::OpenSignIns)));
    let text = says.text.unwrap();
    assert!(sentences::text(&text).contains("Anthropic doesn’t accept your key. Save a new key."));
    assert!(
        text.pieces
            .iter()
            .any(|piece| matches!(piece, sentences::Piece::Time { .. }))
    );

    message.state = State::Stopped {
        account_reset_at_ms: None,
        why: Why::Unknown,
        since: now,
        code: Some("could_not_send".into()),
        causes: Some(causes(
            json!([{"module":"occipital", "code":"moon_is_full", "group":"permission", "values":{"phase":"full"}}]),
        )),
    };
    let standing = words.show(&message, None);
    assert_eq!(standing.stands, MessageLook::Stopped);
    assert_eq!(standing.code.as_deref(), Some("could_not_send"));
    let says = standing.says.unwrap();
    assert_eq!(
        says.details.as_deref(),
        Some("occipital: moon_is_full (permission)\nphase: \"full\"")
    );
}
