//! Messages to a Fonso: where they go, and what becomes of them when the Fonso isn't there.

use chat_outbox::{
    Address, ChatShows, ForNow, MessageId, PausedBy, Shows, State as Stands, WaitsFor, Why,
};
use phone_store::Field;
use phone_views::{ChatOf, ComputerKey};

use super::*;
use crate::doing::{Number, SeenChat};
use crate::kotlin::Refused;
use crate::pages::{OnMessage, ToFonso, Unarrived};
use crate::replies::text_of;

const WORKSHOP: &str = "workshop";

fn at(computer: &str) -> SeenChat {
    SeenChat {
        fonso: "ada".into(),
        chat: ChatOf::At {
            computer: computer.into(),
            harness: "opencode".into(),
            session: format!("ses-{computer}"),
        },
        place_was_read: true,
        on: Some(computer.into()),
        sleep: crate::doing::Sleep::Unknown,
    }
}

fn without_address(chat: ChatOf, on: Option<&str>) -> SeenChat {
    SeenChat {
        fonso: "ada".into(),
        chat,
        place_was_read: true,
        on: on.map(Into::into),
        sleep: crate::doing::Sleep::Unknown,
    }
}

/// From now on the lists of the computers say that the Fonso's chat is here.
fn is_at(bench: &mut Bench, chat: SeenChat) {
    bench.seen.chats = vec![chat];
    bench.sees();
}

fn sends(bench: &mut Bench, id: CommandId, chat: &SeenChat) {
    let to = ToFonso {
        edition: 0,
        fonso: "ada".into(),
        text: format!("Hello {id}"),
        files: Vec::new(),
    };
    bench.seen.chats = vec![chat.clone()];
    let chat = chat.clone();
    bench.does(|doing, now| doing.writes_to_a_fonso(id, to, chat, false, now));
}

fn does_with(bench: &mut Bench, id: CommandId, message: CommandId, what: OnMessage) {
    let message = MessageId::new(text_of(message));
    bench.does(|doing, now| doing.on_message(id, message, what, now));
}

fn stands(bench: &Bench) -> Vec<Stands> {
    let messages: Vec<Unarrived> = bench.doing.messages_of(&"ada".into());
    messages.into_iter().map(|its| its.message.state).collect()
}

fn refused(code: &str) -> ChangeEnd {
    ChangeEnd::Ran(Answer::Refused {
        code: code.into(),
        detail: None,
        message: None,
    })
}

fn two_computers() -> Bench {
    let mut bench = Bench::new();
    bench.hear(Fact::Paired(vec![(1, STUDIO.into()), (2, WORKSHOP.into())]));
    bench.hear(Fact::SessionUp(2));
    bench.said();
    bench
}

fn is_stopped(bench: &Bench, reason: &Why) -> bool {
    let stands = stands(bench);
    matches!(&stands[..], [Stands::Stopped { why, .. }] if why == reason)
}

const FOREIGN_REFUSAL: &str = "other-device-quota";

fn retry_address() -> Address {
    Address {
        computer: chat_outbox::ComputerId::new(STUDIO),
        harness: "opencode".into(),
        session: "ses-studio".into(),
    }
}

fn offers_retry(bench: &mut Bench, model: Option<&str>) {
    let key = ComputerKey::from(STUDIO);
    let at = phone_chat::Address {
        computer: Some(phone_link::ComputerId(1)),
        harness: "opencode".into(),
        session: "ses-studio".into(),
    };
    let selection = model.map(|model| phone_chat::RetrySelection {
        provider: "provider",
        model,
        variant: Some("explicit"),
        service_tier: Some("fast"),
    });
    bench.does(|doing, now| {
        doing.sync_retry_offers(
            || selection.into_iter().map(|model| (&key, &at, model)),
            now,
        );
    });
}

fn quota_refusal() -> chat_outbox::Unsent {
    let entry =
        json!({"state":"unsent", "reason": "error", "runnerCode": "account_limit_exhausted"});
    let Shows::Refused(refusal) = Shows::read("refused", entry.as_object().unwrap()) else {
        panic!("the entry must be a quota refusal");
    };
    refusal
}

fn presses_retry(bench: &mut Bench, id: CommandId) {
    bench.does(|doing, now| {
        doing.on_message_of_another_device(
            id,
            crate::chatting::RefusedElsewhere {
                id: MessageId::new(FOREIGN_REFUSAL),
                fonso: "ada".into(),
                chat: Some(retry_address()),
                refusal: quota_refusal(),
                edit: None,
                written: None,
            },
            OnMessage::SendAgain,
            now,
        );
    });
}

fn foreign_retry() -> Bench {
    let mut bench = Bench::new();
    is_at(&mut bench, at(STUDIO));
    bench.doing.take_settled_messages();
    bench
}

#[test]
fn a_manual_retry_identifies_the_messages_and_requires_a_matching_receipt() {
    let mut bench = foreign_retry();
    offers_retry(&mut bench, Some("next"));
    presses_retry(&mut bench, 2);
    assert!(
        bench.changes.is_empty(),
        "the granted ticket hasn't been checked yet"
    );
    bench.does(Doing::dispatch_granted_retries);
    let [(_, operation, params)] = bench.changes.as_slice() else {
        panic!("one guarded retry should leave, not {:?}", bench.changes);
    };
    let replacement = text_of(2);
    assert_eq!(operation, chat_outbox::RETRY_UNSENT);
    assert_eq!(
        *params,
        json!({
            "harness": "opencode", "session": "ses-studio",
            "previousClientMessageId": FOREIGN_REFUSAL, "clientMessageId": replacement,
        })
    );
    assert!(
        bench.replies.is_empty(),
        "only the matching receipt answers the press"
    );
    bench.change_ends(ran(
        &json!({"ok": true, "clientMessageId": replacement, "held": true, "duplicate": false}),
    ));
    assert_eq!(bench.replies, [(2, End::Done)]);
    assert_eq!(
        bench.doing.take_retry_reads(),
        [(
            retry_address(),
            MessageId::new(FOREIGN_REFUSAL),
            MessageId::new(replacement),
        )]
    );
    assert!(bench.doing.take_retry_reads().is_empty());
    assert!(
        bench.doing.take_settled_messages().is_none(),
        "a guarded predecessor must never be taken back"
    );
    assert!(bench.changes.is_empty());
}

#[test]
fn retry_ticket_is_refused_when_the_offer_disappears_or_the_selection_changes() {
    for changed in [None, Some("other")] {
        let mut bench = foreign_retry();
        offers_retry(&mut bench, Some("next"));
        presses_retry(&mut bench, 2);
        assert!(bench.doing.has_granted_retries());
        offers_retry(&mut bench, changed);
        bench.does(Doing::dispatch_granted_retries);
        assert!(!bench.doing.has_granted_retries());
        assert_eq!(bench.replies, [(2, End::Refused(Refused::NotNow))]);
        assert!(
            bench.changes.is_empty(),
            "no wake, enqueue, or guarded request may leave"
        );
        assert!(bench.doing.take_settled_messages().is_none());
        assert!(bench.doing.take_retry_reads().is_empty());
    }
}

#[test]
fn retry_ticket_is_refused_after_its_dispatch_window_without_a_tick() {
    let mut bench = foreign_retry();
    offers_retry(&mut bench, Some("next"));
    presses_retry(&mut bench, 2);
    assert!(bench.doing.has_granted_retries());
    // Let the dispatch boundary see the new time first, before any outbox event advances its clock.
    bench.now.steady += 600 * SECOND;
    bench.now.real += 600 * SECOND;
    bench.does(Doing::dispatch_granted_retries);
    assert_eq!(bench.replies, [(2, End::Refused(Refused::NotNow))]);
    assert!(bench.changes.is_empty());
    assert!(!bench.doing.has_granted_retries());
}

#[test]
fn retry_republishes_an_unchanged_offer_after_the_outbox_hears_here_again() {
    let mut bench = foreign_retry();
    offers_retry(&mut bench, Some("next"));
    bench.does(|doing, now| doing.stands(&STUDIO.into(), chat_outbox::Standing::Here, now));
    offers_retry(&mut bench, Some("next"));
    presses_retry(&mut bench, 2);
    bench.does(Doing::dispatch_granted_retries);
    assert_eq!(bench.changes.len(), 1);
    assert_eq!(bench.changes[0].1, chat_outbox::RETRY_UNSENT);
}

#[test]
fn retry_ticket_is_discarded_when_its_session_drops() {
    let mut bench = foreign_retry();
    offers_retry(&mut bench, Some("next"));
    presses_retry(&mut bench, 2);
    assert!(bench.doing.has_granted_retries());
    bench.hear(Fact::SessionDown(1));
    assert!(!bench.doing.has_granted_retries());
    bench.hear(Fact::SessionUp(1));
    offers_retry(&mut bench, Some("next"));
    bench.does(Doing::dispatch_granted_retries);
    assert_eq!(bench.replies, [(2, End::Refused(Refused::NotNow))]);
    assert!(bench.changes.is_empty());
}

#[test]
fn retry_without_an_offer_does_not_send() {
    let mut bench = foreign_retry();
    offers_retry(&mut bench, None);
    presses_retry(&mut bench, 2);
    assert!(!bench.doing.has_granted_retries());
    assert_eq!(bench.replies, [(2, End::Refused(Refused::NotNow))]);
    assert!(bench.changes.is_empty());
    assert!(bench.doing.take_settled_messages().is_none());
}

#[test]
fn the_computer_cannot_recover_the_whole_original() {
    let mut bench = foreign_retry();
    offers_retry(&mut bench, Some("next"));
    presses_retry(&mut bench, 2);
    bench.does(Doing::dispatch_granted_retries);
    bench.change_ends(refused("retry_incomplete"));
    assert_eq!(bench.replies, [(2, End::Refused(Refused::RetryIncomplete))]);
    assert!(bench.changes.is_empty());
    assert!(bench.doing.take_settled_messages().is_none());
}

#[test]
fn retry_that_loses_the_claim_reads_the_original_address_without_dismissing_the_refusal() {
    let mut bench = foreign_retry();
    offers_retry(&mut bench, Some("next"));
    presses_retry(&mut bench, 2);
    bench.does(Doing::dispatch_granted_retries);
    is_at(&mut bench, at(WORKSHOP));
    bench.change_ends(refused("retry_claimed"));
    assert_eq!(bench.replies, [(2, End::Refused(Refused::NotTakenBack))]);
    assert_eq!(
        bench.doing.take_retry_reads(),
        [(
            retry_address(),
            MessageId::new(FOREIGN_REFUSAL),
            MessageId::new(text_of(2)),
        )]
    );
    assert!(
        bench.doing.take_settled_messages().is_none(),
        "the claim did not settle the old id here"
    );
    assert!(
        bench.changes.is_empty(),
        "neither enqueue nor take-back may follow a lost claim"
    );
}

#[test]
fn retry_keeps_an_ordinary_offline_edit_and_reports_its_settled_id() {
    let mut bench = Bench::new();
    bench.doing.take_settled_messages();
    bench.hear(Fact::SessionDown(1));
    sends(&mut bench, 1, &at(STUDIO));
    bench.waits(7 * SECOND);
    assert!(matches!(
        stands(&bench).as_slice(),
        [Stands::Waiting { .. }]
    ));
    does_with(&mut bench, 2, 1, OnMessage::Edit);
    assert_eq!(bench.replies, [(1, End::Done), (2, End::Done)]);
    assert!(bench.changes.is_empty());
    assert!(stands(&bench).is_empty());
    let settled: std::collections::BTreeSet<_> = bench
        .doing
        .take_settled_messages()
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(settled, [MessageId::new(text_of(1))].into());
}

#[test]
fn a_message_goes_to_the_chat_of_its_fonso_once_it_is_stored() {
    let mut bench = Bench::new();
    bench.stores = false;
    sends(&mut bench, 1, &at(STUDIO));
    assert_eq!(bench.said(), ["outbox: begin with the draft"]);
    let is_of_ada = |job: &Job| {
        matches!(
            job,
            Job::Outbox(_, changes) if matches!(
                &changes[..],
                [OfMessage::Begin { field: Some(Field::Fonso(fonso)), .. }] if fonso.as_str() == "ada"
            )
        )
    };
    assert!(bench.jobs.iter().all(is_of_ada));
    // Its place was known, so the same write says that it may have left.
    bench.storage_says(&Ok(()));
    assert_eq!(bench.replies, [(1, End::Done)]);
    let (_, operation, params) = &bench.changes[0];
    assert_eq!(operation, "session.enqueue_user_message");
    assert_eq!(params["session"], "ses-studio");
    assert_eq!(params["harness"], "opencode");
    assert_eq!(params["clientMessageId"], text_of(1));
    assert_eq!(params.get("mode"), None, "nobody has said that it's known");
    bench.stores = true;
    bench.change_ends(ran(&json!({ "ok": true })));
    bench.waits(60 * SECOND);
    assert!(bench.changes.is_empty(), "once is enough");

    // It stays until its chat shows it, and is nothing that waits in a room.
    assert_eq!(stands(&bench), [Stands::Taken { awaits: None }]);
    assert_eq!(
        bench.doing.take_posts(&Default::default(), |_| None).posts,
        []
    );
    assert_eq!(bench.doing.take_news_of_messages(), ["ada".into()].into());
    let shows = ChatShows {
        chat: Address {
            computer: chat_outbox::ComputerId::new(STUDIO),
            harness: "opencode".into(),
            session: "ses-studio".into(),
        },
        messages: vec![(MessageId::new(text_of(1)), Shows::Arrived)],
    };
    bench.does(|doing, now| doing.chat_shows(shows, now));
    assert!(stands(&bench).is_empty());
    assert_eq!(bench.doing.take_news_of_messages(), ["ada".into()].into());
}

#[test]
fn a_message_wake_uses_the_first_fleet_list_even_after_the_message_has_arrived() {
    let mut bench = Bench::new();
    let mut chat = at(STUDIO);
    sends(&mut bench, 1, &chat);
    assert_eq!(bench.changes.len(), 1);
    assert_eq!(bench.changes[0].1, "session.enqueue_user_message");
    bench.change_ends(ran(&json!({"ok": true})));
    bench.does(|doing, now| {
        doing.chat_shows(
            ChatShows {
                chat: Address {
                    computer: chat_outbox::ComputerId::new(STUDIO),
                    harness: "opencode".into(),
                    session: "ses-studio".into(),
                },
                messages: vec![(MessageId::new(text_of(1)), Shows::Arrived)],
            },
            now,
        )
    });
    assert!(stands(&bench).is_empty());

    chat.sleep = crate::doing::Sleep::Person;
    is_at(&mut bench, chat.clone());
    assert_eq!(bench.changes.len(), 1);
    assert_eq!(bench.changes[0].1, "dnd.clear");
    assert_eq!(
        bench.changes[0].2,
        json!({"scope": {"kind": "agent_move", "agent_id": "ada"}})
    );
    is_at(&mut bench, chat);
    assert_eq!(bench.changes.len(), 1);
}

#[test]
fn it_waits_until_the_lists_say_where_the_fonso_is_and_goes_along_when_it_moves() {
    let mut bench = two_computers();
    let unknown = without_address(ChatOf::Unknown, None);
    sends(&mut bench, 1, &unknown);
    bench.waits(7 * SECOND);
    assert!(bench.changes.is_empty());
    let what = WaitsFor::Place;
    let waits = stands(&bench);
    assert!(
        matches!(&waits[..], [Stands::Waiting { what: its, .. }] if *its == what),
        "{waits:?}"
    );
    is_at(&mut bench, without_address(ChatOf::Moving, Some(STUDIO)));
    bench.waits(7 * SECOND);
    assert!(bench.changes.is_empty());
    is_at(&mut bench, at(WORKSHOP));
    let (_, _, params) = &bench.changes[0];
    assert_eq!(params["session"], "ses-workshop");
    assert_eq!(params["clientMessageId"], text_of(1));
}

#[test]
fn a_chat_that_says_so_takes_a_message_into_its_turn() {
    let mut bench = Bench::new();
    bench.does(|doing, _| doing.chat_takes(&"ada".into(), true));
    sends(&mut bench, 1, &at(STUDIO));
    assert_eq!(bench.changes[0].2["mode"], "steer");
}

/// The lists aren't read with each try of a message, however often a computer says that they are old.
#[test]
fn a_computer_that_has_not_got_the_fonso_any_more_has_the_lists_read_again() {
    let mut bench = two_computers();
    sends(&mut bench, 1, &at(STUDIO));
    bench.said();
    bench.change_ends(refused("session_moving"));
    assert_eq!(bench.said(), ["outbox: keep", "where is ada"]);
    let mut again = 0;
    for _ in 0..30 {
        bench.waits(SECOND);
        if !bench.changes.is_empty() {
            bench.change_ends(refused("session_moving"));
        }
        let said = bench.said();
        again += said.iter().filter(|word| *word == "where is ada").count();
    }
    assert_eq!(again, 3, "every ten seconds");
    is_at(&mut bench, at(WORKSHOP));
    assert_eq!(bench.changes[0].2["session"], "ses-workshop");
}

#[test]
fn what_will_never_go_stops_and_the_words_come_back() {
    for (what, happens, why) in [
        ("archived", 0, Why::Archived),
        ("not paired any more", 1, Why::NotPaired),
        ("moved out of reach", 2, Why::Moved),
    ] {
        let mut bench = two_computers();
        bench.hear(Fact::SessionDown(1));
        sends(&mut bench, 1, &at(STUDIO));
        match happens {
            0 => is_at(&mut bench, without_address(ChatOf::Archived, None)),
            1 => {
                bench.hear(Fact::Paired(vec![(2, WORKSHOP.into())]));
                is_at(&mut bench, without_address(ChatOf::Unknown, None));
            }
            _ => is_at(&mut bench, without_address(ChatOf::OutOfReach, None)),
        }
        assert!(is_stopped(&bench, &why), "{what}: {:?}", stands(&bench));
        assert_eq!(bench.doing.unsent_messages().len(), 1);
        bench.said();
        bench.stores = false;
        does_with(&mut bench, 2, 1, OnMessage::Edit);
        assert_eq!(bench.said(), ["outbox: hand back"], "{what}");
        let Some(Job::Outbox(_, changes)) = bench.jobs.first() else {
            panic!("it's stored");
        };
        let [OfMessage::HandBack { field, text, .. }] = &changes[..] else {
            panic!("only the words go back");
        };
        assert_eq!((field, &**text), (&Field::Fonso("ada".into()), "Hello 1"));
        bench.storage_says(&Ok(()));
        assert_eq!(bench.replies.last(), Some(&(2, End::Done)));
        assert!(stands(&bench).is_empty());
    }
}

/// A computer that is paired again isn't the one from before, and nothing is held against it.
#[test]
fn a_computer_that_is_paired_again_gets_messages() {
    let mut bench = two_computers();
    bench.hear(Fact::Paired(vec![(2, WORKSHOP.into())]));
    bench.hear(Fact::Paired(vec![(2, WORKSHOP.into()), (3, STUDIO.into())]));
    sends(&mut bench, 1, &at(STUDIO));
    bench.waits(7 * SECOND);
    let waits = stands(&bench);
    assert!(matches!(waits[..], [Stands::Waiting { .. }]), "{waits:?}");
    bench.hear(Fact::SessionUp(3));
    assert_eq!(bench.changes.len(), 1);
}

#[test]
fn nothing_is_no_message() {
    let mut bench = Bench::new();
    let to = ToFonso {
        edition: 0,
        fonso: "ada".into(),
        text: " \n".into(),
        files: Vec::new(),
    };
    bench.does(|doing, now| doing.writes_to_a_fonso(1, to, at(STUDIO), false, now));
    assert_eq!(bench.replies, [(1, End::Refused(Refused::Malformed))]);
}

/// Every computer says that the Fonso is on the next one. That goes on three times in a job, and a computer that has been asked
/// isn't asked again.
#[test]
fn a_job_follows_a_fonso_three_times_and_asks_nobody_twice() {
    let name = |number: Number| format!("computer-{number}");
    // Behind so many the first one comes again.
    for (all, asked) in [(6, vec![1, 2, 3, 4]), (2, vec![1, 2])] {
        let mut bench = Bench::new();
        let paired = (1..=all).map(|number| (number, name(number).as_str().into()));
        bench.hear(Fact::Paired(paired.collect()));
        let is_on = |number: Number| without_address(ChatOf::Unknown, Some(&name(number)));
        sends(&mut bench, 1, &is_on(1));
        bench.does(|doing, now| _ = doing.back(now));
        bench.waits(31 * SECOND);
        bench.hear(Fact::SessionDown(1));
        bench.does(Doing::look_what_is_left);
        assert_eq!(
            bench.app().waits.expect("it waits").computers[0].0,
            name(1).as_str().into()
        );
        bench.said();

        let mut seen = Vec::new();
        bench.does(Doing::sends_what_waits);
        for number in (1..=all).cycle() {
            let asks = format!("stay with [{number}], ask [{number}]");
            if !bench.said().contains(&asks) {
                break;
            }
            seen.push(number);
            bench.hear(Fact::SessionUp(number));
            assert!(!bench.doing.here.contains(&number), "nobody uses it yet");
            bench.hear(Fact::WereFound(number, true));
            is_at(&mut bench, is_on(number % all + 1));
            bench.does(Doing::look_what_is_left);
        }
        assert_eq!(seen, asked);
        assert!(bench.doing.has_sent_what_waits());
        assert!(bench.changes.is_empty());
        bench.does(Doing::sends_no_longer);
        assert!(bench.app().waits.is_some(), "the next job begins anew");
    }
}

fn runner_refuses(bench: &mut Bench, detail: serde_json::Value) {
    bench.change_ends(ChangeEnd::Ran(Answer::Refused {
        code: "runner_refused".into(),
        detail: Some(detail.to_string().into_bytes()),
        message: None,
    }));
    assert!(bench.changes.is_empty());
}

#[test]
fn spend_check_outbox_distinguishes_a_pause_a_refusal_and_an_unsent_message() {
    let mut behind = Bench::new();
    sends(&mut behind, 1, &at(STUDIO));
    runner_refuses(
        &mut behind,
        json!({"class":"transient", "runnerCode":"run_paused", "cause":"spend_check", "retryAfterMs":900_000}),
    );
    behind.waits(601 * SECOND);
    assert!(matches!(
        stands(&behind).as_slice(),
        [Stands::Waiting {
            what: WaitsFor::Refusal {
                by: ForNow::ReplyPaused(PausedBy::SpendCheck),
                until: None,
                ..
            },
            ..
        }]
    ));

    let mut refused = Bench::new();
    sends(&mut refused, 1, &at(STUDIO));
    runner_refuses(
        &mut refused,
        json!({"class":"transient", "runnerCode":"spend_check_unavailable", "retryAfterMs":900_000}),
    );
    refused.waits(7 * SECOND);
    assert!(matches!(
        stands(&refused).as_slice(),
        [Stands::Waiting {
            what: WaitsFor::Refusal {
                by: ForNow::SpendCheck,
                until: Some(_),
                ..
            },
            ..
        }]
    ));

    for (receipt, unsent) in [
        (
            r#"{"ok":false,"code":"not_delivered","reason":"spend_check_unavailable"}"#,
            true,
        ),
        (
            r#"{"ok":true,"runId":"r1","error":{"providerCode":"spend_check_unavailable"}}"#,
            false,
        ),
    ] {
        let mut bench = Bench::new();
        sends(&mut bench, 1, &at(STUDIO));
        bench.change_ends(ChangeEnd::Ran(Answer::Body(receipt.as_bytes().to_vec())));
        assert_eq!(is_stopped(&bench, &Why::SpendCheckUnavailable), unsent);
        offers_retry(&mut bench, Some("next"));
        let can_retry = |bench: &Bench| {
            bench
                .doing
                .messages_of(&"ada".into())
                .iter()
                .any(|one| one.message.offers.send_again)
        };
        assert!(!can_retry(&bench), "a receipt is not a live refusal");
        if unsent {
            let refusal = chat_outbox::Unsent {
                reason: Some("spend_check_unavailable".into()),
                ..Default::default()
            };
            bench.does(|doing, now| {
                doing.chat_shows(
                    ChatShows {
                        chat: retry_address(),
                        messages: vec![(MessageId::new(text_of(1)), Shows::Refused(refusal))],
                    },
                    now,
                )
            });
            assert!(can_retry(&bench), "the chat has confirmed the refusal");
        }
    }
}

/// Somebody may have opened the Credential Vault while the person was away, and the session with the computer has stayed.
#[test]
fn a_message_that_waits_for_a_vault_is_tried_when_the_person_comes_back() {
    let mut bench = Bench::new();
    sends(&mut bench, 1, &at(STUDIO));
    let locked = json!({"class": "transient", "cause": "key_unavailable", "retryAfterMs": 300_000});
    runner_refuses(&mut bench, locked);
    bench.does(|doing, now| drop(doing.back(now)));
    bench.waits(7 * SECOND);
    assert!(bench.changes.is_empty());
    bench.does(|doing, now| doing.front(now));
    assert_eq!(bench.changes.len(), 1, "it goes at once");
}

#[test]
fn a_message_that_waits_for_an_account_is_tried_when_its_chat_says_another_model() {
    let mut bench = Bench::new();
    let says = |bench: &mut Bench, model: &str| {
        bench.does(|doing, now| doing.chat_answers_with(&"ada".into(), model.into(), now));
    };
    says(&mut bench, "openai/luna");
    sends(&mut bench, 1, &at(STUDIO));
    let at_limit = json!({
        "class": "transient", "runnerCode": "account_limit_exhausted", "retryAfterMs": 10_800_000,
    });
    runner_refuses(&mut bench, at_limit);
    says(&mut bench, "openai/luna");
    assert!(bench.changes.is_empty());
    says(&mut bench, "openai/sol");
    assert_eq!(bench.changes.len(), 1);
}
