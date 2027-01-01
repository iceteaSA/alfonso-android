//! The page of an open chat, all the way from the computer to the screen and back.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use phone_chat::fakes::{BEGAN, Chat, ToAWish};
use phone_chat::{Aim, Change, Edge, Goal, Level, Looking, Says, Shows, Window};
use phone_core::chat_outbox::{Command, MessageId, State, TakingBack, Why};
use phone_core::{
    Away, CommandId, End, Error, Field, Kind, NotRun, OnChat, OnMessage, OnQuestion, OpenChat,
    OpenPage, Refused, Report, Stage, Unarrived, Unsent, View, WritingField,
};
use serde_json::json;

use crate::changing::Manner;
use crate::support::{HOUR, MINUTE, Random, SECOND, cases};
use crate::truth::key_of;
use crate::world::World;

/// The person has the app open. So many Fonsos are on the first computer, each with a chat of a few words.
pub fn talking(computers: usize, fonsos: usize, case: u64) -> (World, Vec<String>) {
    let (mut world, ids) = about_to_talk(computers, fonsos, case);
    world.open();
    world.run(10 * SECOND);
    (world, ids)
}

/// The same before the person opens the app, for a phone that has already kept something.
pub fn about_to_talk(computers: usize, fonsos: usize, case: u64) -> (World, Vec<String>) {
    let mut world = World::new(computers, case);
    world.change_truth(|truth| {
        for _ in 0..fonsos {
            truth.hire(0);
        }
    });
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    for id in &ids {
        world.talks(id);
        let (asked, said) = (world.new_word(), world.new_word());
        world.in_the_chat(id, |chat| {
            chat.person(&asked);
            chat.words(&said);
            chat.rest();
        });
    }
    (world, ids)
}

pub fn ends_and_opens(world: &mut World) {
    world.end_core();
    world.go_front_unopened();
    world.open();
}

#[test]
fn a_foreign_refused_photo_cannot_be_retried_as_only_its_caption() {
    for reason in ["account_limit_exhausted", "provider_not_signed_in"] {
        let (mut world, ids) = talking(1, 1, 53);
        let ada = &ids[0];
        let previous = MessageId::new("foreign-photo");
        world.in_the_chat(ada, |chat| {
            chat.takes(&json!({"clientMessageId":"foreign-photo", "text":"Look at this",
                "parts":[{"type":"file", "filename":"photo.jpg", "mime":"image/jpeg", "byteCount":677,
                           "sha256":"ab".repeat(32), "partIndex":1}]}));
            assert!(chat.gives_up_because(json!({"reason":"error","runnerCode":reason})));
        });
        world.opens_the_chat(ada);
        world.run(SECOND);
        let check = |world: &World| {
            let rows = &world.screens.chat.as_ref().unwrap().rows;
            let person = rows
                .iter()
                .find_map(|row| match &row.says {
                    Says::Person(person) if person.id.as_ref() == Some(&previous) => Some(person),
                    _ => None,
                })
                .expect("original foreign refusal still visible");
            assert!(!person.offers.contains(&phone_chat::OnRefused::SendAgain));
        };
        check(&world);
        let counts = |world: &World| {
            [
                "session.enqueue_user_message",
                "session.retry_unsent",
                "session.chat_take_back",
            ]
            .map(|op| world.tally.operations.get(op).copied().unwrap_or_default())
        };
        let before = counts(&world);
        // Force a stale button press even though the row didn't offer one.
        let press = world.command(Kind::OnMessage(previous.clone(), OnMessage::SendAgain));
        world.run(5 * SECOND);
        assert_eq!(counts(&world), before);
        assert!(matches!(
            world.screens.ends.get(&press),
            Some(End::Refused(Refused::NotNow))
        ));
        check(&world);
    }
}

/// A person can have two keys of one provider, and only the name says whose limit to raise. The vault of the computer knows it.
#[test]
fn a_chat_paused_at_the_limit_of_a_sign_in_names_it_once_the_vault_has_said_the_name() {
    const ID: &str = "apikey:openai:second";
    let (mut world, ids) = talking(1, 1, 97);
    let ada = ids[0].as_str();
    let resets_at = world.real() + HOUR;
    world.in_the_chat(ada, |chat| {
        let run = json!({
            "runId": "r1", "state": "paused", "reason": "spend_limit",
            "spendLimit": {
                "scope": "sign_in", "id": ID, "period": "day", "limitNanos": 1_000_000_000,
                "spentNanos": 1_000_000_000, "resetsAtMs": resets_at,
            },
        });
        chat.says.insert("lastRun".into(), run);
    });
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    let line = |world: &World| {
        let page = world.screens.chat.as_ref().expect("the page");
        let mut said = page.rows.iter().filter_map(|row| match &row.says {
            Says::Note(note) => Some(note.text.clone()),
            _ => None,
        });
        let line = said.find(|text| text.starts_with("Paused: "));
        let line = line.expect("it says so");
        assert!(!line.contains("apikey"), "{line}");
        line
    };
    let nameless = "Paused: the Fonso’s sign-in reached its $1.00 daily spending limit.";
    assert!(line(&world).starts_with(nameless), "{}", line(&world));

    let key = json!({
        "id": ID, "incarnation": "fixture", "kind": "api_key", "name": "OpenAI", "label": "Second key", "status": {"state": "ok"},
    });
    (world.truth.asked.names).insert("connectors.list", json!({ "rows": [key] }));
    let session = world.living_session(0).expect("it answers");
    let offers = phone_core::Announced {
        offers: phone_feature::Offers::new([("claustrum", "connectors.list")], true),
        ..Default::default()
    };
    world.report(Report::Offers(session, offers));
    world.run(2 * SECOND);
    let named = "Paused: the sign-in “Second key” reached its $1.00 daily spending limit.";
    assert!(line(&world).starts_with(named), "{}", line(&world));
    assert_eq!(world.truth.asked.vault_lists_read, 1);

    // It's known now, also for the next time that the chat is opened.
    world.show(View::Home);
    world.run(SECOND);
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    assert!(line(&world).starts_with(named), "{}", line(&world));
    assert_eq!(world.truth.asked.vault_lists_read, 1);
}

#[test]
fn a_foreign_retry_preserves_every_attachment_in_order_with_or_without_a_caption() {
    for (text, code) in [
        ("", "account_limit_exhausted"),
        ("Compare these.", "model_unknown"),
    ] {
        let (mut world, ids) = talking(1, 1, 61);
        let ada = &ids[0];
        let files = ["ab", "cd"].map(|pair| {
            json!({
                "type":"file", "filename":format!("{pair}.jpg"), "mime":"image/jpeg",
                "byteCount":677, "sha256":pair.repeat(32)
            })
        });
        world.in_the_chat(ada, |chat| {
            chat.takes(&json!({"clientMessageId":"tablet", "text":text, "parts":files}));
            assert!(chat.gives_up_because(json!({"reason":"error","runnerCode":code})));
        });
        world.opens_the_chat(ada);
        world.run(SECOND);
        retry_offered(&mut world, ada);
        types(&mut world, ada, "Keep this draft");
        let entry = MessageId::new("tablet");
        let row = world
            .screens
            .chat
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .find_map(|row| match &row.says {
                Says::Person(person) if person.id.as_ref() == Some(&entry) => Some(person),
                _ => None,
            })
            .unwrap();
        assert_eq!(row.files.len(), 2);
        assert!(
            row.offers.contains(&phone_chat::OnRefused::SendAgain),
            "{code}: {row:?}"
        );
        let press = world.does_with_own(&entry, OnMessage::SendAgain);
        world.run(10 * SECOND);
        assert_eq!(end(&world, press), Some(&End::Done));
        assert_eq!(reads_the_field(&mut world, ada), "Keep this draft");
        world.in_the_chat(ada, |chat| {
            let [accepted] = chat.sends.waiting.as_slice() else {
                panic!("expected one replacement")
            };
            assert_ne!(accepted.id, "tablet");
            assert_eq!(accepted.text, text);
            assert_eq!(accepted.parts, files);
        });
        for (operation, expected) in [
            ("session.retry_unsent", 1),
            ("session.enqueue_user_message", 0),
            ("session.chat_take_back", 0),
            ("session.media_read", 0),
        ] {
            assert_eq!(
                world
                    .tally
                    .operations
                    .get(operation)
                    .copied()
                    .unwrap_or_default(),
                expected,
                "{operation}"
            );
        }
    }
}

#[test]
fn guarded_retry_uses_the_current_catalog_and_sends_when_storage_is_the_last_event() {
    use phone_core::{Announced, SessionId};
    use phone_feature::Offers;

    let (mut world, ids) = talking(1, 1, 53);
    let ada = &ids[0];
    let at = world.truth.fonsos[ada].at;
    let session = world.living_session(at).expect("session");
    let previous = "quota-from-another-device";
    let words = "  The original text.\n";
    world.in_the_chat(ada, |chat| {
        chat.says.insert("sender".into(), json!({"retryUnsent": true, "takeBack": true}));
        chat.says.insert("model".into(), json!({"provider": "sample", "model": "green", "variant": "high", "defaultVariant": "low"}));
        chat.says.insert("serviceTier".into(), json!("fast"));
        chat.takes(&json!({"clientMessageId": previous, "text": words}));
        assert!(chat.gives_up_because(json!({"reason": "error", "runnerCode": "account_limit_exhausted"})));
    });
    world.opens_the_chat(ada);
    world.run(SECOND);

    let announce = |world: &mut World, session, both: bool| {
        let operations = ["session.enqueue_user_message", "session.retry_unsent"];
        world.report(Report::Offers(
            session,
            Announced {
                offers: Offers::new(
                    operations
                        .into_iter()
                        .skip(usize::from(!both))
                        .map(|op| ("occipital", op)),
                    true,
                ),
                ..Announced::default()
            },
        ));
        world.run(SECOND);
    };
    let presses = |world: &mut World| {
        let command = world.command(Kind::OnMessage(
            MessageId::new(previous),
            OnMessage::SendAgain,
        ));
        world.run(SECOND);
        command
    };
    let total =
        |world: &World, op: &str| world.tally.operations.get(op).copied().unwrap_or_default();
    let ordinary_sends = total(&world, "session.enqueue_user_message");
    let ordinary_cleanups = total(&world, "session.chat_take_back");
    for (catalog_session, both) in [(SessionId(session.0 + 1_000), true), (session, false)] {
        announce(&mut world, catalog_session, both);
        presses(&mut world);
        assert_eq!(total(&world, "session.retry_unsent"), 0);
        assert_eq!(
            total(&world, "session.enqueue_user_message"),
            ordinary_sends
        );
        assert_eq!(total(&world, "session.chat_take_back"), ordinary_cleanups);
    }

    announce(&mut world, session, true);
    announce(&mut world, session, false);
    presses(&mut world);
    assert_eq!(total(&world, "session.retry_unsent"), 0);

    announce(&mut world, session, true);
    for offered in [false, true] {
        world.in_the_chat(ada, |chat| {
            chat.says.insert(
                "sender".into(),
                json!({"retryUnsent": offered, "takeBack": true}),
            );
        });
        world.run(SECOND);
        if !offered {
            presses(&mut world);
            assert_eq!(total(&world, "session.retry_unsent"), 0);
        }
    }
    assert_eq!(
        total(&world, "session.retry_unsent"),
        0,
        "an offer alone never sends"
    );
    let rows = &world.screens.chat.as_ref().unwrap().rows;
    let person = rows
        .iter()
        .find_map(|row| match &row.says {
            Says::Person(person) if person.id.as_ref() == Some(&MessageId::new(previous)) => {
                Some(person)
            }
            _ => None,
        })
        .expect("the foreign refusal is visible");
    assert!(person.offers.contains(&phone_chat::OnRefused::SendAgain));
    world.manners.insert(at, Manner::Late(10 * SECOND));
    let press = presses(&mut world);
    assert_eq!(
        total(&world, "session.retry_unsent"),
        1,
        "press ended with {:?}",
        world.screens.ends.get(&press)
    );
    let (&number, retry) = world
        .flying
        .iter()
        .find(|(_, request)| request.call.operation == "session.retry_unsent")
        .unwrap();
    let retry: serde_json::Value = serde_json::from_str(&retry.call.params).unwrap();
    assert_eq!(retry["previousClientMessageId"], previous);
    let params = retry.as_object().unwrap();
    assert_eq!(params.len(), 4);
    assert!(retry["session"].is_string() && retry["harness"].is_string());
    assert!(!params.contains_key("model") && !params.contains_key("text"));
    assert!(!params.contains_key("parts"));
    assert_ne!(retry["clientMessageId"].as_str().unwrap(), previous);

    let before = world.talks.asked.len();
    world.change_ends(
        number,
        phone_core::ChangeEnd::Ran(phone_core::phone_changes::Answer::Refused {
            code: "retry_claimed".into(),
            detail: None,
            message: None,
        }),
        0,
    );
    world.run(SECOND);
    assert!(
        world.talks.asked[before..]
            .iter()
            .any(|(_, op)| *op == "session.chat_read"),
        "a lost claim asks about the two ids"
    );
    assert_eq!(total(&world, "session.retry_unsent"), 1);
    assert_eq!(
        total(&world, "session.enqueue_user_message"),
        ordinary_sends
    );
    assert_eq!(total(&world, "session.chat_take_back"), ordinary_cleanups);
}

#[test]
fn chat_levels_are_kept_by_fonso_and_rows_say_when_they_happened() {
    let (mut world, ids) = talking(1, 2, 1);
    let opens = |world: &mut World, fonso: &str| {
        world.open_page(OpenPage::Chat(OpenChat {
            fonso: fonso.into(),
            aim: Aim::Usual,
        }));
        world.run(2 * SECOND);
    };
    let level = |world: &World| world.screens.chat.as_ref().unwrap().facts.level;
    opens(&mut world, &ids[0]);
    assert_eq!(level(&world), Level::Conversation);
    let page = world.screens.chat.as_ref().unwrap();
    assert_eq!(page.rows[0].at, Some(BEGAN + 60_000));
    assert_eq!(page.rows[1].at, Some(BEGAN + 120_000));
    world.does_in_the_chat(OnChat::Shows(Level::Work));
    world.run(SECOND);
    assert_eq!(level(&world), Level::Work);

    ends_and_opens(&mut world);
    opens(&mut world, &ids[1]);
    assert_eq!(level(&world), Level::Conversation);
    opens(&mut world, &ids[0]);
    assert_eq!(level(&world), Level::Work);
}

#[test]
fn admission_with_no_session_is_newer_than_an_old_deletion() {
    use crate::truth::Doing;
    use phone_core::Standing;
    let recorded: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../phone-wire/fixtures/not-confirmed-here-0111/samples.json"
    ))
    .unwrap();
    let row = &recorded["fleet-chat-missing"]["reply"]["result"]["agents"][0];
    assert_eq!(row["releasedHere"]["reason"], "deleted");
    assert_eq!(row.get("residence"), Some(&serde_json::Value::Null));
    for already_open in [true, false] {
        let (mut world, ids) = talking(1, 1, 1);
        let ada = ids[0].as_str();
        if already_open {
            world.opens_the_chat(ada);
            world.run(2 * SECOND);
        }
        world.change_truth(|truth| {
            let fonso = truth.fonsos.get_mut(ada).unwrap();
            fonso.doing = Doing::NotRunning;
            fonso.released_here = Some(row["releasedHere"].clone());
            fonso.status = Some(row["status"].clone());
        });
        world.run(3 * SECOND);
        assert_eq!(
            world.screens.home.rows[0].standing,
            Standing::Admission { temporary: false }
        );
        if !already_open {
            world.opens_the_chat(ada);
            world.run(2 * SECOND);
        }
        let facts = &world.screens.chat.as_ref().unwrap().facts;
        assert!(matches!(
            facts.admission.as_deref(),
            Some(phone_chat::Admission::Explained { opens: None, .. })
        ));
        if already_open {
            assert_eq!(world.lines(), ["w1", "w2"]);
        }
        world.change_truth(|truth| truth.fonsos.get_mut(ada).unwrap().status = None);
        world.run(3 * SECOND);
        assert!(
            world
                .screens
                .chat
                .as_ref()
                .unwrap()
                .facts
                .admission
                .is_none()
        );
        assert!(matches!(
            world.screens.home.rows[0].standing,
            Standing::NotRunning { .. }
        ));
    }
}

#[test]
fn admission_changes_without_reopening_the_chat_or_replacing_older_messages() {
    use phone_chat::AdmissionPage;
    use phone_core::Standing;
    let (mut world, ids) = talking(1, 1, 1);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    let change = |world: &mut World, status| {
        world.change_truth(|truth| truth.fonsos.get_mut(ada).unwrap().status = status);
        world.run(3 * SECOND);
        assert_eq!(world.lines(), ["w1", "w2"]);
        world.screens.chat.as_ref().unwrap().facts.admission.clone()
    };
    let recorded: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../phone-wire/fixtures/not-confirmed-here-0111/samples.json"
    ))
    .unwrap();
    let status = |case: &str| {
        recorded[format!("fleet-{case}")]["reply"]["result"]["agents"][0]["status"].clone()
    };
    for (reason, temporary, opens) in [
        ("computer_replaced", false, Some(AdmissionPage::Computers)),
        ("residence_pending", true, None),
        ("replacement_summary_pending", true, None),
        ("restored_chat_pending", true, None),
        ("restored_chat_missing", false, None),
        (
            "folder_not_approved",
            true,
            Some(AdmissionPage::Folders {
                computer: world.screens.home.rows[0]
                    .on
                    .as_ref()
                    .unwrap()
                    .as_str()
                    .to_owned(),
            }),
        ),
    ] {
        let mut held = status(if temporary {
            "residence-pending"
        } else {
            "computer-replaced"
        });
        held["code"] = json!(reason);
        held["causes"][0]["values"]["reason"] = json!(reason);
        held["text"] = json!("Not the words on the screen");
        let shown = change(&mut world, Some(held)).unwrap_or_else(|| panic!("{reason}"));
        let phone_chat::Admission::Explained {
            opens: destination,
            says,
            help,
        } = &*shown
        else {
            panic!("{reason}")
        };
        assert_eq!(destination, &opens, "{reason}");
        assert_ne!(says, help);
        assert_eq!(
            world.screens.home.rows[0].standing,
            Standing::Admission { temporary }
        );
    }
    for (state, temporary) in [("waiting", true), ("failed", false)] {
        let held = json!({"code":"from_a_newer_computer","state":state,"text":"Do not show this.",
            "causes":[{"code":"fonso_admission_wait","group":"other","values":{"reason":"from_a_newer_computer"}}]});
        assert_eq!(
            change(&mut world, Some(held)).as_deref(),
            Some(&phone_chat::Admission::Status { temporary })
        );
        assert_eq!(
            world.screens.home.rows[0].standing,
            Standing::Admission { temporary }
        );
    }
    assert!(change(&mut world, None).is_none());
    assert!(!matches!(
        world.screens.home.rows[0].standing,
        Standing::Admission { .. }
    ));
    for causes in [
        json!([{"code":"hire_folder_not_approved","group":"other","values":{"reason":"folder_not_approved"}}]),
        json!(null),
        json!([{"code":"fonso_admission_wait","group":"other","values":{"reason":"computer_replaced"}}]),
    ] {
        let held = json!({"code":"folder_not_approved","state":"waiting","text":"Still starting", "causes": causes});
        assert!(change(&mut world, Some(held)).is_none());
        assert!(matches!(
            world.screens.home.rows[0].standing,
            Standing::Held { .. }
        ));
    }
}

#[test]
fn a_failed_turn_is_marked_until_its_chat_is_seen() {
    use crate::truth::Doing;
    use phone_core::{Mood, Standing};

    let (mut world, ids) = talking(1, 1, 53);
    let ada = ids[0].as_str();
    let failed = |world: &mut World, at, doing| {
        world.change_truth(|truth| {
            let fonso = truth.fonsos.get_mut(ada).unwrap();
            fonso.last_failed = Some(at);
            fonso.doing = doing;
        });
        world.run(3 * SECOND);
    };
    failed(&mut world, BEGAN, Doing::Busy);
    assert_eq!(world.screens.home.rows[0].standing, Standing::Working);
    failed(&mut world, BEGAN, Doing::Idle(BEGAN));
    assert_eq!(
        world.screens.home.rows[0].standing,
        Standing::Failed { at: BEGAN }
    );
    assert_eq!(world.screens.home.rows[0].mood, Mood::Neutral);
    world.opens_the_chat(ada);
    world.run(3 * SECOND);
    assert_eq!(
        world.screens.home.rows[0].standing,
        Standing::Idle { since: Some(BEGAN) }
    );
    world.show(View::Home);
    world.run(SECOND);
    ends_and_opens(&mut world);
    world.run(10 * SECOND);
    assert_eq!(
        world.screens.home.rows[0].standing,
        Standing::Idle { since: Some(BEGAN) }
    );
    failed(&mut world, BEGAN + 1, Doing::Idle(BEGAN + 1));
    assert_eq!(
        world.screens.home.rows[0].standing,
        Standing::Failed { at: BEGAN + 1 }
    );
    world.opens_the_chat(ada);
    world.run(SECOND);
    failed(&mut world, BEGAN + 2, Doing::Idle(BEGAN + 2));
    world.show(View::Home);
    world.run(SECOND);
    assert_eq!(
        world.screens.home.rows[0].standing,
        Standing::Idle {
            since: Some(BEGAN + 2)
        }
    );
}

#[test]
fn a_chat_waits_for_the_message_named_by_an_earlier_alert() {
    for already_open in [false, true] {
        let (mut world, ids) = talking(1, 1, 1);
        let ada = &ids[0];
        let call = "sent-the-notes";
        let goal = Goal::Call {
            key: call.to_owned(),
        };
        let sent = Some(BEGAN + 150_000);
        let opens = |world: &mut World, aim| {
            world.open_page(OpenPage::Chat(OpenChat {
                fonso: ada.as_str().into(),
                aim,
            }));
            world.run(3 * SECOND);
        };
        if already_open {
            opens(&mut world, Aim::Usual);
            world.does_in_the_chat(OnChat::LookFor { goal, sent });
            world.run(3 * SECOND);
        } else {
            opens(&mut world, Aim::At { goal, sent });
        }
        assert_eq!(
            world.screens.chat.as_ref().unwrap().facts.looking,
            Looking::Looks
        );
        world.in_the_chat(ada, |chat| {
            chat.message(
                "assistant",
                json!([{
                    "type": "message", "text": "The notes are ready.", "callKey": call,
                    "partIndex": 0, "partKey": "0",
                }]),
            );
        });
        world.run(3 * SECOND);
        let page = world.screens.chat.as_ref().unwrap();
        assert_eq!(page.facts.looking, Looking::No);
        let place = page
            .batches
            .iter()
            .rev()
            .find_map(|batch| batch.opens.as_ref())
            .unwrap();
        let phone_chat::Place::Row { key, .. } = &place.at else {
            panic!("{place:?}")
        };
        let row = page.rows.iter().find(|row| row.key == *key).unwrap();
        assert_eq!(row.at, Some(BEGAN + 180_000));
    }
}

#[test]
fn a_chat_opens_and_a_reply_flows_in() {
    let (mut world, ids) = talking(1, 1, 1);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    assert_eq!(world.lines(), ["w1", "w2"]);
    let page = world.screens.chat.as_ref().expect("the page");
    assert_eq!(page.facts.shows, Shows::Chat);
    assert!(page.batches[0].is_new);
    world.in_the_chat(ada, |chat| chat.person("w3"));
    world.in_the_chat(ada, |chat| chat.words("w4 "));
    world.run(SECOND);
    let before = world.screens.chat.as_ref().expect("the page").batches.len();
    world.in_the_chat(ada, |chat| chat.words("w5 "));
    world.run(SECOND);
    assert_eq!(world.lines(), ["w1", "w2", "w3", "w4 w5"]);
    // One word is one step, and nothing else is sent again.
    let page = world.screens.chat.as_ref().expect("the page");
    let steps: Vec<&Change> = (page.batches[before..].iter())
        .flat_map(|batch| &batch.changes)
        .collect();
    assert!(matches!(steps[..], [Change::Words { .. }]), "{steps:?}");
}

#[test]
fn a_message_stands_there_from_the_tap_to_its_place_in_the_chat() {
    use phone_feature::causes::outbox::MessageLook;
    let (mut world, ids) = talking(1, 1, 2);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    world.says(ada);
    // Not a millisecond has passed.
    world.run(0);
    assert_eq!(world.lines(), ["w1", "w2", "w3"]);
    let state = |world: &World| {
        let page = world.screens.chat.as_ref().expect("the page");
        let mut own = page.rows.iter().filter_map(|row| match &row.says {
            Says::Own(own) => Some(own.standing.stands),
            _ => None,
        });
        own.next()
    };
    assert_eq!(state(&world), Some(MessageLook::OnItsWay));
    world.run(SECOND);
    assert_eq!(state(&world), Some(MessageLook::Taken));
    let before = world.screens.chat.as_ref().expect("the page").batches.len();
    world.in_the_chat(ada, Chat::takes_the_next);
    world.run(SECOND);
    assert_eq!(state(&world), None);
    assert_eq!(world.lines(), ["w1", "w2", "w3"]);
    let page = world.screens.chat.as_ref().expect("the page");
    let changes = page.batches[before..]
        .iter()
        .flat_map(|batch| &batch.changes);
    let puts = changes.filter(
        |change| matches!(change, Change::Put { row, .. } if !matches!(row.says, Says::Now { .. })),
    );
    assert_eq!(
        puts.count(),
        0,
        "its row stays, and only says something else"
    );
    assert!(world.core().messages_of(&ada.into()).is_empty());
}

/// The computer still has the entry of a refused message, and shows it on every device until it's told to take it back. That
/// changes something there, so it goes out as a change. A real computer never lets such a call through as a question.
#[test]
fn a_refused_message_that_is_deleted_goes_from_its_computer_as_a_change() {
    for ends_before in [false, true] {
        let (mut world, ids) = talking(1, 1, 9);
        let ada = ids[0].as_str();
        world.opens_the_chat(ada);
        world.says(ada);
        world.run(2 * SECOND);
        world.in_the_chat(ada, Chat::gives_up);
        world.run(2 * SECOND);
        let message = world.core().messages_of(&ada.into())[0].message.clone();
        assert!(matches!(message.state, State::Stopped { .. }));
        if ends_before {
            world.vanish(0, 0);
        }
        world.does_with_own(&message.id, OnMessage::Delete);
        world.run(SECOND);
        if ends_before {
            // The computer hears of it from the next app.
            ends_and_opens(&mut world);
            world.opens_the_chat(ada);
            world.come_back(0);
        }
        world.run(MINUTE);
        assert_eq!(world.lines(), ["w1", "w2"]);
        let waits = world.in_the_chat(ada, |chat| chat.sends.waiting.len());
        assert_eq!(waits, 0, "the app has ended before: {ends_before}");
        let asked = world.talks.asked.iter();
        let asked = asked.filter(|(_, operation)| *operation == "session.chat_take_back");
        assert_eq!(asked.count(), 0, "it's no question");
    }
}

fn refused_photo() -> (World, String, MessageId, String, serde_json::Value) {
    let (mut world, ids) = talking(1, 1, 27);
    let ada = ids[0].as_str();
    world.writes_with(ada);
    world.opens_the_chat(ada);
    world.run(3 * SECOND);
    let photo = world.attaches(0, 20 * 1024, true);
    world.run(SECOND);
    let refused = world.sends(0, "Look at the garden.".into(), vec![photo]);
    world.run(10 * SECOND);
    let (old_harness, old_part) = world.in_the_chat(ada, |chat| {
        assert!(
            chat.gives_up_because(json!({"reason":"error","runnerCode":"account_limit_exhausted"}))
        );
        let queued = chat
            .sends
            .waiting
            .iter()
            .find(|it| it.id == refused.as_str())
            .unwrap();
        (chat.key.0.clone(), queued.parts[0].clone())
    });
    world.run(3 * SECOND);
    (world, ada.to_owned(), refused, old_harness, old_part)
}

#[test]
fn the_original_chat_retries_a_refused_photo_without_a_new_upload() {
    let (mut world, ada, refused, _, old_part) = refused_photo();
    retry_offered(&mut world, &ada);
    let began = world.tally.operations["upload.begin"];
    let press = world.does_with_own(&refused, OnMessage::SendAgain);
    world.run(30 * SECOND);
    assert_eq!(end(&world, press), Some(&End::Done));
    assert_eq!(world.tally.operations["upload.begin"], began);
    assert_eq!(world.tally.operations["session.retry_unsent"], 1);
    assert!(
        !world
            .tally
            .operations
            .contains_key("session.chat_take_back")
    );
    world.in_the_chat(&ada, |chat| {
        assert!(chat.sends.taken_back.contains(refused.as_str()));
        let [sent] = chat.sends.waiting.as_slice() else {
            panic!("expected one replacement")
        };
        assert_eq!(sent.text, "Look at the garden.");
        assert_eq!(old_part["attachment_id"], "up1");
        assert_eq!(sent.parts, [old_part]);
        assert_ne!(sent.id, refused.as_str());
    });
}

#[test]
fn a_switched_chat_cannot_retry_a_photo_refused_by_another_program() {
    let (mut world, ada, refused, old_harness, old_part) = refused_photo();
    let ada = ada.as_str();
    world.says(ada);
    world.run(4 * SECOND);
    world.in_the_chat(ada, |chat| assert!(chat.loses_sight()));
    world.run(3 * SECOND);
    let unknown = world
        .core()
        .messages_of(&ada.into())
        .into_iter()
        .find(|it| it.message.id != refused)
        .unwrap()
        .message
        .id;

    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(ada).unwrap();
        fonso.harness = if old_harness == "opencode" {
            "broca"
        } else {
            "opencode"
        };
        fonso.epoch += 1;
    });
    world.run(30 * SECOND);
    let new_harness = world.in_the_chat(ada, |chat| {
        for (id, state) in [(&refused, "refused"), (&unknown, "unknown")] {
            assert!(
                chat.entries()
                    .iter()
                    .any(|entry| entry.id == id.as_str() && entry.state == state)
            );
        }
        chat.key.0.clone()
    });
    assert_ne!(old_harness, new_harness);
    let own = world.core().messages_of(&ada.into());
    // A copy in the new chat does not transfer the right to retry the original upload.
    for (id, message, harness) in [
        (&refused, "Look at the garden.", &old_harness),
        (&unknown, "", &new_harness),
    ] {
        let ours = &own.iter().find(|it| it.message.id == *id).unwrap().message;
        assert!(ours.text.starts_with(message));
        assert_eq!(&ours.went_to.as_ref().unwrap().harness, harness);
    }

    world.does_with_own(&unknown, OnMessage::Delete);
    world.run(10 * SECOND);
    retry_offered(&mut world, ada);
    let counts = |world: &World| {
        [
            "upload.begin",
            "session.retry_unsent",
            "session.enqueue_user_message",
            "session.chat_take_back",
        ]
        .map(|op| world.tally.operations.get(op).copied().unwrap_or_default())
    };
    let before = counts(&world);
    let press = world.does_with_own(&refused, OnMessage::SendAgain);
    world.run(30 * SECOND);
    assert_eq!(end(&world, press), Some(&End::Refused(Refused::NotNow)));
    assert_eq!(counts(&world), before);
    world.in_the_chat(ada, |chat| {
        assert!(chat.sends.taken_back.contains(unknown.as_str()));
        assert!(!chat.sends.taken_back.contains(refused.as_str()));
        assert_eq!(chat.sends.waiting.len(), 1);
        let sent = &chat.sends.waiting[0];
        assert_eq!(sent.text, "Look at the garden.");
        assert_eq!(sent.parts, [old_part]);
        assert_eq!(sent.id, refused.as_str());
    });
}

/// Ada works, and the person's next message waits in her chat, which can give it back.
fn with_one_that_waits(case: u64) -> (World, String) {
    let (mut world, ids) = talking(1, 1, case);
    let ada = ids[0].clone();
    world.in_the_chat(&ada, |chat| chat.gives_back = true);
    world.opens_the_chat(&ada);
    world.run(2 * SECOND);
    world.says(&ada);
    world.run(2 * SECOND);
    let offers = own(&mut world, &ada).message.offers;
    assert!(offers.edit && offers.delete);
    (world, ada)
}

/// The only message that the outbox has.
fn own(world: &mut World, fonso: &str) -> Unarrived {
    world.core().messages_of(&fonso.into()).remove(0)
}

fn end(world: &World, command: CommandId) -> Option<&End> {
    world.screens.ends.get(&command)
}

/// What stands in the field.
fn reads_the_field(world: &mut World, fonso: &str) -> String {
    let read = world.command(Kind::ReadDraft(Field::Fonso(fonso.into())));
    world.run(SECOND);
    match end(world, read) {
        Some(End::Draft(field)) => field.text.clone(),
        other => panic!("{other:?}"),
    }
}

/// The person goes on typing while the first message is being taken back. What they type stays as it is, and the words come
/// before it when the screen asks for them.
#[test]
fn an_edited_message_comes_into_the_field_when_the_screen_wants_it() {
    let (mut world, ada) = with_one_that_waits(21);
    let message = own(&mut world, &ada).message.id;
    world.delay = 2 * SECOND;
    let first = world.does_with_own(&message, OnMessage::Edit);
    world.run(SECOND);
    assert_eq!(
        own(&mut world, &ada).message.taking_back,
        Some(TakingBack::Edit)
    );
    assert_eq!(end(&world, first), None, "nobody knows yet");
    let typed = Kind::Draft {
        edition: 0,
        cursor: None,
        answers: None,
        urgent: false,
        field: Field::Fonso(ada.as_str().into()),
        text: "w9".into(),
    };
    world.command_at(0, typed);
    world.run(10 * SECOND);
    assert_eq!(end(&world, first), Some(&End::Done));
    let own_now = own(&mut world, &ada).message;
    let is_taken_back =
        |state: &State| matches!(state, State::Stopped { why, .. } if *why == Why::TakenBack);
    assert!(is_taken_back(&own_now.state));
    assert_eq!(world.lines(), ["w1", "w2", "w3"], "its row stays");
    assert_eq!(reads_the_field(&mut world, &ada), "w9");

    let second = world.does_with_own(&message, OnMessage::Edit);
    world.run(SECOND);
    assert_eq!(end(&world, second), Some(&End::Done));
    assert_eq!(reads_the_field(&mut world, &ada), "w3\n\nw9");
    assert_eq!(world.lines(), ["w1", "w2"]);
    world.in_the_chat(&ada, |chat| assert!(chat.sends.waiting.is_empty()));
}

/// The screen still has the words from before the edit, and the person goes on in them. Without an edition the last one to write
/// would win, and the words that came back would be nowhere any more.
#[test]
fn words_that_have_come_back_are_not_written_over_by_a_screen_that_does_not_know_them() {
    let (mut world, ada) = with_one_that_waits(21);
    let field = Field::Fonso(ada.as_str().into());
    let edition = |world: &World| match &world.screens.fields.fields[..] {
        [its] if its.field == WritingField::Message(field.clone()) => its.edition,
        others => panic!("{others:?}"),
    };
    let types = |world: &mut World, text: &str| {
        let typed = Kind::Draft {
            edition: 0,
            cursor: Some(2),
            answers: None,
            urgent: false,
            field: field.clone(),
            text: text.into(),
        };
        let typed = world.command_at(0, typed);
        world.run(SECOND);
        end(world, typed).cloned()
    };
    assert_eq!(types(&mut world, "w9"), Some(End::Done));
    assert_eq!(edition(&world), 0, "typing changes nothing");
    let message = own(&mut world, &ada).message.id;
    for _ in 0..2 {
        world.does_with_own(&message, OnMessage::Edit);
        world.run(10 * SECOND);
    }
    assert_eq!(edition(&world), 1);
    for late in ["w9 and more", ""] {
        let changed = Some(End::Refused(Refused::Changed));
        assert_eq!(types(&mut world, late), changed, "{late:?}");
    }
    let sent = world.says(&ada);
    world.run(SECOND);
    assert_eq!(
        end(&world, sent),
        Some(&End::Refused(Refused::Changed)),
        "the message would have ended the draft"
    );
    assert_eq!(reads_the_field(&mut world, &ada), "w3\n\nw9");
    assert_eq!(types(&mut world, "w3 w9"), Some(End::Done));
    assert_eq!(edition(&world), 1);
    assert_eq!(reads_the_field(&mut world, &ada), "w3 w9");
}

/// The app ends while nobody knows. At the next start the computer is asked again, although nobody opens the chat.
#[test]
fn a_wish_goes_on_after_the_end_of_the_app_without_its_page() {
    let (mut world, ada) = with_one_that_waits(22);
    let message = own(&mut world, &ada).message.id;
    world.show(View::Home);
    // The call is on its way when the app ends.
    world.delay = 2 * SECOND;
    world.does_with_own(&message, OnMessage::Edit);
    world.run(SECOND);
    assert!(own(&mut world, &ada).message.taking_back.is_some());
    ends_and_opens(&mut world);
    world.run(MINUTE);
    let own_now = own(&mut world, &ada).message;
    assert_eq!(own_now.taking_back, None);
    assert!(matches!(own_now.state, State::Stopped { why, .. } if why == Why::TakenBack));
    assert_eq!(
        reads_the_field(&mut world, &ada),
        "",
        "nobody has asked for it"
    );
    world.opens_the_chat(&ada);
    world.run(2 * SECOND);
    assert_eq!(world.lines(), ["w1", "w2", "w3"]);
    world.does_with_own(&message, OnMessage::Edit);
    world.run(SECOND);
    assert_eq!(reads_the_field(&mut world, &ada), "w3");
}

#[test]
fn the_fonso_can_be_faster_than_a_wish() {
    let (mut world, ada) = with_one_that_waits(23);
    let message = own(&mut world, &ada).message.id;
    world.delay = SECOND;
    world.in_the_chat(&ada, Chat::takes_the_next);
    let edit = world.does_with_own(&message, OnMessage::Edit);
    world.run(10 * SECOND);
    let too_late = End::Refused(Refused::HasArrived);
    assert_eq!(end(&world, edit), Some(&too_late));
    assert_eq!(world.lines(), ["w1", "w2", "w3"]);
    assert_eq!(reads_the_field(&mut world, &ada), "");
}

#[test]
fn when_no_call_has_run_for_half_a_minute_the_message_goes_on_waiting() {
    for is_from_here in [true, false] {
        let (mut world, ada) = with_one_that_waits(24);
        if !is_from_here {
            let message = own(&mut world, &ada).message.id;
            world.does_with_own(&message, OnMessage::Delete);
            world.run(5 * SECOND);
            let send = json!({"clientMessageId": "tablet", "text": "w4"});
            world.in_the_chat(&ada, |chat| chat.takes(&send));
            world.run(2 * SECOND);
            assert_eq!(world.lines(), ["w1", "w2", "w4"]);
        }
        world
            .manners
            .insert(0, Manner::DoesNotRun(NotRun::NotReady));
        let of_the_tablet = |world: &World| {
            let page = world.screens.chat.as_ref().expect("the page");
            let mut rows = page.rows.iter();
            rows.find_map(|row| match &row.says {
                Says::Person(person) if person.text == "w4" => {
                    Some((row.key.clone(), person.clone()))
                }
                _ => None,
            })
        };
        if is_from_here {
            let message = own(&mut world, &ada).message.id;
            let delete = world.does_with_own(&message, OnMessage::Delete);
            world.run(20 * SECOND);
            assert_eq!(end(&world, delete), None);
            world.run(20 * SECOND);
            let not_now = End::Refused(Refused::NotTakenBack);
            assert_eq!(end(&world, delete), Some(&not_now));
            assert!(own(&mut world, &ada).message.offers.delete);
        } else {
            let (key, person) = of_the_tablet(&world).expect("it waits");
            assert!(person.offers_delete);
            world.does_in_the_chat(OnChat::TakesBack(key));
            world.run(20 * SECOND);
            assert!(of_the_tablet(&world).expect("it stays").1.is_taken_back);
            world.run(20 * SECOND);
            let (_, person) = of_the_tablet(&world).expect("it stays");
            assert_eq!(person.stays, Some(phone_chat::Stays::StillWaits));
            assert!(person.offers_delete && !person.is_taken_back);
        }
    }
}

#[test]
fn the_home_page_says_that_a_message_has_not_left() {
    let (mut world, ids) = talking(1, 1, 3);
    let ada = ids[0].as_str();
    let says = |world: &World| world.screens.home.rows[0].unsent;
    assert_eq!(says(&world), None);
    world.vanish(0, 0);
    world.run(SECOND);
    world.says(ada);
    world.run(SECOND);
    assert_eq!(says(&world), Some(Unsent::Waits));
    // Also after the next start, before anybody has opened the chat.
    ends_and_opens(&mut world);
    world.run(SECOND);
    assert_eq!(says(&world), Some(Unsent::Waits));
    world.in_the_chat(ada, |chat| chat.sends.refuses_next = true);
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(says(&world), Some(Unsent::Stopped));
    let message = world.core().messages_of(&ada.into())[0].message.id.clone();
    world.does_with_own(&message, OnMessage::SendAgain);
    world.run(MINUTE);
    assert_eq!(says(&world), None, "the computer has it");
}

/// The account of the old model is free again in three hours, and the one of the new model may be free now.
#[test]
fn a_message_that_waits_for_an_account_goes_when_the_open_chat_says_another_model() {
    let (mut world, ids) = talking(1, 1, 5);
    let ada = ids[0].as_str();
    let answers_with = |world: &mut World, model: &str| {
        world.in_the_chat(ada, |chat| {
            let its = json!({"provider": "openai", "model": model});
            chat.says.insert("model".to_owned(), its);
        });
    };
    answers_with(&mut world, "luna");
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    let at_limit = json!({
        "class": "transient", "runnerCode": "account_limit_exhausted", "retryAfterMs": 10_800_000,
    });
    world.in_the_chat(ada, |chat| chat.sends.runner_refuses = Some(at_limit));
    world.says(ada);
    world.run(SECOND);
    world.in_the_chat(ada, |chat| chat.sends.runner_refuses = None);
    world.run(MINUTE);
    world.in_the_chat(ada, |chat| assert!(chat.sends.waiting.is_empty()));
    answers_with(&mut world, "sol");
    world.run(2 * SECOND);
    world.in_the_chat(ada, |chat| assert_eq!(chat.sends.waiting.len(), 1));
}

#[test]
fn a_kept_chat_is_there_at_once_without_any_computer() {
    let (mut world, ids) = talking(1, 1, 4);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    world.go_back();
    world.run(SECOND);
    world.vanish(0, 0);
    ends_and_opens(&mut world);
    world.says(ada);
    world.run(0);
    let page = world.screens.chat.as_ref().expect("the page");
    let first = &page.batches[0];
    assert!(first.is_new);
    assert_eq!(
        world.lines(),
        ["w1", "w2", "w3"],
        "with the message, in one batch"
    );
    assert_eq!(first.changes.len(), 3);
    // The computer is there again, and only what is new comes.
    let asked = world.talks.asked.len();
    world.in_the_chat(ada, |chat| chat.words("w9 "));
    world.come_back(0);
    world.run(MINUTE);
    // What waits stands under everything that the computer has.
    assert_eq!(world.lines(), ["w1", "w2", "w9", "w3"]);
    let operations: Vec<&str> = (world.talks.asked[asked..].iter())
        .map(|(_, operation)| *operation)
        .collect();
    // One watch, which goes on from the kept copy. Nothing is read anew.
    assert_eq!(operations, ["session.chat_watch"]);
    let steps = world.screens.chat.as_ref().expect("the page").batches[1..].iter();
    let steps: usize = steps
        .flat_map(|batch| &batch.changes)
        .filter(|step| matches!(step, Change::Put { .. }))
        .count();
    assert!(
        steps <= 2,
        "the new words and the line that says that it works: {steps}"
    );
}

#[test]
fn a_computer_that_goes_takes_its_chats_along() {
    let (mut world, ids) = talking(2, 1, 5);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.show(View::Home);
    let mut membership = world.membership.clone();
    membership.computers.remove(0);
    world.join(membership);
    world.run(MINUTE);
    world.end_core();
    let kept = phone_store::open(phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    });
    assert_eq!(kept.expect("the files are free").chats, []);
}

/// A Fonso has asked the person something, and its chat is open.
fn ada_asks(seed: u64) -> (World, String, String) {
    let (mut world, ids) = talking(1, 1, seed);
    let ada = ids[0].clone();
    let mut question = String::new();
    world.change_truth(|truth| question = truth.ask(&ada));
    world.in_the_chat(&ada, |chat| {
        chat.records
            .insert("ck1".into(), json!({"askId": question}));
        let asks = json!({"action": "create", "question": "w3"});
        chat.message(
            "assistant",
            json!([{
                "type": "tool", "tool": "ask", "callId": "c1", "callKey": "ck1", "partIndex": 0, "partKey": "0",
                "input": asks, "inputTruncatedFields": [], "arguments": asks.to_string(),
                "argumentsTruncated": false, "startedAtMs": 1, "finishedAtMs": 2, "outputBytes": 3,
            }]),
        );
    });
    world.opens_the_chat(&ada);
    world.run(3 * SECOND);
    (world, ada, question)
}

fn asked_in_the_chat(world: &World) -> phone_chat::Question {
    let page = world.screens.chat.as_ref().expect("the page");
    let mut asked = page.rows.iter().filter_map(|row| match &row.says {
        Says::Question(question) => Some(question.clone()),
        _ => None,
    });
    asked.next().expect("the question is there")
}

fn readings_of_questions(world: &World) -> usize {
    let asked = world.talks.asked.iter();
    asked.filter(|(_, its)| *its == "ask.get").count()
}

#[test]
fn a_question_that_is_answered_on_the_computer_says_so_in_the_open_chat() {
    use phone_core::phone_question::{Settled, State};
    let (mut world, _, question) = ada_asks(6);
    let card = asked_in_the_chat(&world);
    assert_eq!(
        (card.waits, card.id.as_ref()),
        (Some(true), Some(&question))
    );
    assert_eq!(card.heading, "Asks you");
    // The entry has the record of the call with it, and the list says that it waits.
    let mut asked = world.talks.asked.iter().map(|(_, its)| *its);
    assert!(asked.all(|its| its == "session.chat_watch"));

    let answer = crate::asked::How::Answered("Staging".into());
    world.change_truth(|truth| truth.end_question(&question, answer));
    world.run(3 * SECOND);
    let card = asked_in_the_chat(&world);
    assert_eq!(
        (card.waits, card.id.as_ref()),
        (Some(false), Some(&question))
    );
    assert_eq!(card.heading, "Asked you");
    assert_eq!(card.stands, "You answered \u{b7} Staging");
    assert_eq!(card.answers, [(None, "Staging".to_owned())]);
    world.run(5 * MINUTE);
    assert_eq!(readings_of_questions(&world), 1);

    world.open_page(OpenPage::Question {
        question: question.as_str().into(),
        sender: None,
    });
    world.run(3 * SECOND);
    let state = &world.question().state;
    assert!(
        matches!(state, State::Settled(Settled::Answered { .. })),
        "{state:?}"
    );
}

/// The computer takes the question out of its list before the phone knows that its answer has arrived. Nobody asks how it ended until then.
#[test]
fn a_question_that_is_answered_here_is_read_when_the_answer_has_arrived() {
    let (mut world, ada, question) = ada_asks(46);
    world.open_page(OpenPage::Question {
        question: question.as_str().into(),
        sender: None,
    });
    world.run(3 * SECOND);
    let words = world.type_answer();
    world.run(SECOND);
    world.send_the_answer();
    world.opens_the_chat(&ada);
    let has_arrived = |world: &World| {
        world
            .truth
            .asked
            .answers
            .iter()
            .any(|its| its.0 == question)
    };
    let mut stood = Vec::new();
    for _ in 0..300 {
        world.run(20);
        let stands = asked_in_the_chat(&world).stands;
        if stood.last() != Some(&stands) {
            stood.push(stands);
        }
        assert!(readings_of_questions(&world) == 0 || has_arrived(&world));
    }
    assert!(has_arrived(&world), "{words}");
    assert_eq!(
        stood.first().map(String::as_str),
        Some("Waiting for your answer")
    );
    assert_eq!(stood.last().map(String::as_str), Some("You answered"));
    assert_eq!(asked_in_the_chat(&world).answers, [(None, words)]);
    assert_eq!(readings_of_questions(&world), 1);
}

#[test]
fn a_service_that_says_nothing_shows_after_ten_seconds() {
    let (mut world, ids) = talking(1, 1, 7);
    let ada = ids[0].as_str();
    world.talks.hangs = true;
    world.opens_the_chat(ada);
    world.run(9 * SECOND);
    let facts = |world: &World| world.screens.chat.as_ref().expect("the page").facts.clone();
    assert!(!facts(&world).not_answering);
    let checks = world.tally.checks;
    world.run(2 * SECOND);
    assert!(facts(&world).not_answering);
    assert_eq!(world.tally.checks, checks + 1, "the link is checked");
    world.talks.hangs = false;
    world.run(2 * MINUTE);
    assert!(!facts(&world).not_answering);
    assert_eq!(world.lines(), ["w1", "w2"]);
}

/// A connection that breaks for a moment is no news of the Fonso. A computer that is silent is: the home page says so at the same
/// time.
#[test]
fn a_fonso_looks_busy_until_its_computer_is_silent() {
    let (mut world, ids) = talking(1, 1, 11);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    let stands = |world: &World| {
        let facts = &world.screens.chat.as_ref().expect("the page").facts;
        (facts.works, facts.is_current)
    };
    assert_eq!(stands(&world), (false, true));
    world.in_the_chat(ada, |chat| chat.person("w3"));
    world.run(2 * SECOND);
    assert_eq!(stands(&world), (true, true));
    world.break_session(0, 0);
    world.run(0);
    assert_eq!(stands(&world), (true, false));
    world.run(5 * SECOND);
    assert_eq!(stands(&world), (true, true), "it's back");
    world.vanish(0, 0);
    world.run(SECOND);
    assert_eq!(stands(&world), (true, false));
    world.run(30 * SECOND);
    assert_eq!(stands(&world), (false, false));
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(stands(&world), (true, true));
}

/// What one more word costs from the driver's report to the batch.
#[test]
fn a_word_makes_no_row_writes_nothing_and_asks_nobody() {
    for messages in [100, 1_000] {
        let (mut world, ids) = talking(1, 1, 8);
        let ada = ids[0].as_str();
        world.in_the_chat(ada, |chat| {
            chat.fill(messages, || "word".into());
            chat.person("word");
            chat.words("word ");
        });
        world.opens_the_chat(ada);
        world.run(MINUTE + 5 * SECOND);
        world.forget_the_past();
        let (jobs, asked) = (world.jobs, world.talks.asked.len());
        let before = world.core().work_of_the_chat();
        let batches = world.screens.chat.as_ref().expect("the page").batches.len();
        for _ in 0..20 {
            world.in_the_chat(ada, |chat| chat.words("word "));
            world.run(300);
        }
        // The last ones appear at the page's own pace.
        world.run(SECOND);
        let after = world.core().work_of_the_chat();
        assert_eq!(after.made, before.made, "no row is made anew");
        assert_eq!(after.named - before.named, 20, "one row is named by each");
        assert_eq!(
            after.letters - before.letters,
            20 * 5,
            "each letter is copied once"
        );
        assert_eq!(world.jobs, jobs, "nothing is written");
        assert_eq!(world.talks.asked.len(), asked, "nothing is asked");
        assert_eq!(world.tally.requests(), 0);
        let page = world.screens.chat.as_ref().expect("the page");
        assert_eq!(page.batches.len() - batches, 20);
    }
}

#[test]
fn nothing_happens_at_rest() {
    let (mut world, ids) = talking(1, 1, 9);
    world.opens_the_chat(&ids[0]);
    world.run(2 * MINUTE);
    world.forget_the_past();
    let (jobs, asked) = (world.jobs, world.talks.asked.len());
    let batches = world.screens.chat.as_ref().expect("the page").batches.len();
    world.run(HOUR);
    assert_eq!((world.jobs, world.talks.asked.len()), (jobs, asked));
    assert_eq!(
        world.screens.chat.as_ref().expect("the page").batches.len(),
        batches
    );
}

/// Where the time goes from the tap to the first batch of a kept chat. It proves nothing and only prints:
///
/// `cargo test --release -p phone-core --test app measure_a_kept -- --ignored --nocapture`
#[test]
#[ignore = "it only measures"]
fn measure_a_kept_chat_from_the_tap_to_its_first_batch() {
    for count in [100, 1_000] {
        let (mut world, ids) = talking(1, 1, 10);
        let ada = ids[0].as_str();
        let words = "The parser keeps the place where a block began. ".repeat(3);
        world.in_the_chat(ada, |chat| chat.fill(count, || words.clone()));
        world.opens_the_chat(ada);
        world.run(5 * SECOND);
        // Up to the beginning of the chat, so that all of it is kept.
        while world.screens.chat.as_ref().expect("the page").facts.above != Edge::Whole {
            sees_the_first_row(&mut world);
            world.run(2 * SECOND);
        }
        let mut times = [const { Vec::new() }; 4];
        let mut rows = 0;
        for _ in 0..31 {
            world.show(View::Home);
            world.go_back();
            world.run(SECOND);
            world.end_core();
            world.go_front_unopened();
            world.open();
            world.run(10 * SECOND);
            world.screens.chat = None;
            world.opens_the_chat(ada);
            let core = world.core();
            let mut begun = Instant::now();
            let mut lap = |place: usize| {
                times[place].push(begun.elapsed());
                begun = Instant::now();
            };
            assert!(core.turn());
            lap(0);
            assert!(core.store());
            lap(1);
            core.turn();
            lap(2);
            let mut given = Vec::new();
            while let Some(next) = core.next(None) {
                given.push(next);
            }
            lap(3);
            for given in given {
                world.screens.take(given);
            }
            let page = world
                .screens
                .chat
                .as_ref()
                .expect("the first batch is there");
            rows = page.rows.len();
            assert!(rows > 0, "the kept rows come first");
            world.run(5 * SECOND);
        }
        let [opened, stored, made, fetched] = times.map(|mut times| {
            times.sort();
            times[times.len() / 2]
        });
        println!(
            "{count} messages: the tap {opened:?}, read and made into rows {stored:?}, the first batch of {rows} rows \
             {made:?}, fetched {fetched:?}"
        );
    }
}

pub fn sees_the_first_row(world: &mut World) {
    let page = world.screens.chat.as_ref().expect("the page");
    let first = page.rows[0].key.clone();
    let window = Window {
        first: first.clone(),
        offset: 0,
        last: first,
        is_at_end: false,
        by_hand: true,
    };
    world.does_in_the_chat(OnChat::Sees(window));
}

/// The reader goes up until the chat begins, and then down past every row.
///
/// Both are needed. After a long absence the watch brings only the newest entries, and what the phone has kept stands above them as
/// it was. What is missing between the two, or has changed, is read when the reader comes near it and not before.
pub fn reads_the_whole_chat(world: &mut World) {
    for _ in 0..50 {
        let page = world.screens.chat.as_ref().expect("the page");
        if page.facts.above == Edge::Whole {
            break;
        }
        sees_the_first_row(world);
        world.run(2 * SECOND);
    }
    let mut from = 0;
    loop {
        let page = world.screens.chat.as_ref().expect("the page");
        let Some(first) = page.rows.get(from) else {
            break;
        };
        let last = (from + 5).min(page.rows.len() - 1);
        let window = Window {
            first: first.key.clone(),
            offset: 0,
            last: page.rows[last].key.clone(),
            is_at_end: last == page.rows.len() - 1,
            by_hand: true,
        };
        world.does_in_the_chat(OnChat::Sees(window));
        world.run(2 * SECOND);
        from += 5;
    }
}

fn any_manner(random: &mut Random) -> Manner {
    match random.below(6) {
        0 => Manner::DoesNotRun(NotRun::NoConnection),
        1 => Manner::DoesNotRun(NotRun::NotReady),
        2 => Manner::Vanishes,
        3 => Manner::LosesTheAnswer,
        4 => Manner::Slow(random.between(0, 15 * SECOND)),
        _ => Manner::Late(random.between(0, 15 * SECOND)),
    }
}

/// The app ends in the middle of whatever it has to do, and is opened again.
pub fn is_killed(world: &mut World) {
    let steps = world.random.below(10);
    world.half_settle(steps);
    world.end_core();
    world.screens.chat = None;
    if world.random.once_in(3) {
        let away = world.random.between(0, 2 * HOUR);
        world.run(away);
    }
    world.go_front_unopened();
    world.open();
    let steps = world.random.below(10);
    world.half_settle(steps);
}

pub fn something(world: &mut World, ids: &[String]) {
    let computers = world.computers.len();
    let at = world.random.below(computers);
    let id = world.random.one_of(ids);
    let known_after = world.random.between(0, 2 * SECOND);
    let what = world.random.below(66);
    world.trace(&format!("DOES {what} with {id}, {at}"));
    match what {
        0..5 => world.opens_the_chat(&id),
        5 => world.show(View::Home),
        58 => {
            let id = world.chat_on_the_screen().unwrap_or(id);
            let nth = world.random.between(1, 9);
            let input = if world.random.once_in(3) {
                OnChat::ToEnd
            } else {
                OnChat::LookFor {
                    goal: phone_chat::Goal::Message {
                        message: format!("m{nth}"),
                    },
                    sent: None,
                }
            };
            world.trace(&format!("GOES in {id}: {input:?}"));
            world.does_in_the_chat(input);
        }
        6..14 => {
            let shown = world.chat_on_the_screen().unwrap_or(id);
            if !world.waits_for_the_field(&shown) {
                world.says(&shown);
            }
        }
        14..24 => {
            let word = world.new_word();
            world.in_the_chat(&id, |chat| chat.words(&word));
        }
        24..27 => {
            world.in_the_chat(&id, |chat| {
                chat.store_step();
            });
        }
        27 => {
            world.in_the_chat(&id, |chat| {
                chat.call("a.rs");
            });
        }
        28..30 => world.in_the_chat(&id, Chat::rest),
        30..34 => {
            world.in_the_chat(&id, Chat::takes_the_next);
        }
        34 => {
            world.in_the_chat(&id, Chat::gives_up);
        }
        35 => {
            let word = world.new_word();
            world.in_the_chat(&id, |chat| chat.person(&word));
        }
        36 | 37 => does_something_with_a_message(world, &id),
        38..40 => world.break_session(at, known_after),
        40 => world.vanish(at, known_after),
        41 | 42 => world.come_back(at),
        43 if world.has_network() => world.lose_network(),
        43 | 44 => world.change_network(known_after),
        45 => {
            let loses = world.random.once_in(2);
            world.chats_restart(at, loses);
        }
        46 => world.talks.hangs ^= true,
        47 => {
            if world.random.once_in(2) {
                world.manners.remove(&at);
            } else {
                let manner = any_manner(&mut world.random);
                world.manners.insert(at, manner);
            }
        }
        48 | 49 => {
            let (goal, switches) = (at, world.random.once_in(2));
            world.change_truth(|truth| {
                let fonso = truth.fonsos.get_mut(&id).expect("it stays");
                if !fonso.is_moving {
                    fonso.is_moving = true;
                    return;
                }
                fonso.is_moving = false;
                fonso.epoch += 1;
                if switches {
                    let is_opencode = fonso.harness == "opencode";
                    fonso.harness = if is_opencode { "broca" } else { "opencode" };
                } else {
                    fonso.at = goal;
                }
            });
        }
        50 => world.delay = world.random.between(1, 3 * SECOND),
        51 => world.go_back(),
        52 => world.go_front(),
        53 => world.is_slow ^= true,
        57 => {
            let is_full = world.random.once_in(2);
            world.core().storage_fails(is_full.then_some(Error::Full));
        }
        60..63 => does_something_with_a_message(world, &id),
        63 | 64 => {
            use ToAWish::{GoneUnsaid, Stays};
            let answers = [
                GoneUnsaid,
                Stays("unknown"),
                Stays("unavailable"),
                Stays("unsupported"),
            ];
            let answer = world.random.one_of(&answers);
            world.in_the_chat(&id, |chat| chat.sends.to_wishes.push_back(answer));
        }
        65 => world.in_the_chat(&id, |chat| chat.gives_back = !chat.gives_back),
        54 | 55 => scrolls(world),
        56 => {
            // The history is written anew, and what stood at its end is gone.
            let before: BTreeSet<u64> = world.words_in_the_chat(&id).into_iter().collect();
            let (back, word) = (world.random.below(3), world.new_word());
            world.in_the_chat(&id, |chat| chat.rewrite(back, &word));
            let after: BTreeSet<u64> = world.words_in_the_chat(&id).into_iter().collect();
            world.talks.gone.extend(before.difference(&after));
        }
        _ => is_killed(world),
    }
}

/// What has come up in a world, so that one in which nothing happens proves nothing.
fn looks_around(world: &mut World, seen: &mut BTreeSet<&'static str>) {
    use phone_feature::causes::outbox::MessageLook;
    let Some(fonso) = world.chat_on_the_screen().filter(|_| world.has_a_core()) else {
        return;
    };
    let Some(page) = world.screens.chat.as_ref() else {
        return;
    };
    let waits_at = |kind| {
        page.rows
            .iter()
            .any(|row| matches!(&row.says, Says::Own(own) if kind == own.standing.stands))
    };
    let has_arrived = page.batches.iter().flat_map(|batch| &batch.changes).any(
        |change| matches!(change, Change::Replace { row } if matches!(row.says, Says::Person(_))),
    );
    for (what, is_so) in [
        ("a message on its way", waits_at(MessageLook::OnItsWay)),
        ("a message that waits", waits_at(MessageLook::Waiting)),
        ("a message that was taken", waits_at(MessageLook::Taken)),
        ("a message that has stopped", waits_at(MessageLook::Stopped)),
        (
            "a message that is being taken back",
            page.rows
                .iter()
                .any(|row| matches!(&row.says, Says::Own(own) if own.taking_back.is_some())),
        ),
        (
            "a message that was taken back",
            page.rows
                .iter()
                .any(|row| matches!(&row.says, Says::Own(own) if own.finish_edit)),
        ),
        (
            "words that are in the field again",
            !world.talks.back.is_empty(),
        ),
        ("a message that has arrived", has_arrived),
        ("a silent service", page.facts.not_answering),
        ("a kept chat without its computer", {
            let at = world.truth.fonsos[&fonso].at;
            !page.rows.is_empty() && page.batches.len() == 1 && world.living_session(at).is_none()
        }),
        (
            "words that are being written",
            page.rows
                .iter()
                .any(|row| row.flow().is_some_and(|flow| flow.grows)),
        ),
    ] {
        if is_so {
            seen.insert(what);
        }
    }
}

fn does_something_with_a_message(world: &mut World, id: &str) {
    if !world.has_a_core() {
        return;
    }
    let messages = world.core().messages_of(&id.into());
    let mut stopped = messages.iter().filter(|its| its.message.offers.delete);
    let Some(own) = stopped.next() else {
        return;
    };
    let message = own.message.clone();
    if world.waits_for_the_field(id) {
        return;
    }
    let waits = matches!(message.state, State::Taken { .. });
    let was_taken_back = matches!(
        &message.state,
        State::Stopped { why, .. } if *why == Why::TakenBack
    );
    if was_taken_back || waits && world.random.once_in(2) {
        world.edits_own(id, &message.id);
    } else if message.offers.send_again && !world.random.once_in(3) {
        world.does_with_own(&message.id, OnMessage::SendAgain);
    } else {
        world.deletes_own(id, &message);
    }
}

fn scrolls(world: &mut World) {
    let Some(page) = world
        .screens
        .chat
        .as_ref()
        .filter(|page| !page.rows.is_empty())
    else {
        return;
    };
    let rows = page.rows.len();
    let first = world.random.below(rows);
    let keys: Vec<Arc<str>> = page.rows.iter().map(|row| row.key.clone()).collect();
    let last = (first + 10).min(rows - 1);
    let window = Window {
        first: keys[first].clone(),
        offset: 0,
        last: keys[last].clone(),
        is_at_end: last == rows - 1,
        by_hand: true,
    };
    world.does_in_the_chat(OnChat::Sees(window));
}

/// Everything works again, every message gets its turn, and the person settles what has stopped.
pub fn ends_well(world: &mut World, ids: &[String]) {
    world.talks.hangs = false;
    if world.has_a_core() {
        world.core().storage_fails(None);
    }
    world.change_truth(|truth| {
        for id in ids {
            truth.fonsos.get_mut(id).expect("it stays").is_moving = false;
        }
    });
    world.is_well();
    world.run(5 * MINUTE);
    if let Stage::CantOpen { .. } = world.stage() {
        // A slow app hasn't opened the keys in time, and the page offers to try it again.
        world.command(Kind::KeysAgain);
        world.run(5 * MINUTE);
    }
    assert_eq!(world.stage(), Stage::Ready);
    for _ in 0..40 {
        let mut is_over = true;
        for id in ids {
            world.opens_the_chat(id);
            world.run(10 * SECOND);
            world.check_the_chat();
            world.in_the_chat(id, |chat| {
                while chat.takes_the_next().is_some() {}
                chat.rest();
            });
            world.run(20 * SECOND);
            does_something_with_a_message(world, id);
            for _ in 0..4 {
                world.run(3 * SECOND);
                world.goes_on_with_edits();
            }
            world.settles_what_was_deleted();
            let messages = world.core().messages_of(&id.as_str().into());
            is_over &= messages.is_empty();
        }
        if is_over {
            break;
        }
    }
    for id in ids {
        world.opens_the_chat(id);
        world.run(20 * SECOND);
        reads_the_whole_chat(world);
        let left = world.core().messages_of(&id.as_str().into());
        assert!(left.is_empty(), "never settled: {left:#?}");
        let facts = &world.screens.chat.as_ref().expect("the page").facts;
        assert!(facts.is_current && !facts.works, "{facts:?}");
        assert_eq!(world.words_on_the_page(), world.words_in_the_chat(id));
    }
    // Everything that the person has sent is in its chat, once.
    for (word, (fonso, command)) in &world.talks.sent {
        let is_sent = world.screens.ends.get(command) == Some(&phone_core::End::Done);
        let all = ids.iter().flat_map(|id| world.words_in_the_chat(id));
        let count = all.filter(|its| its == word).count();
        assert!(count <= 1, "w{word} has arrived {count} times");
        if is_sent && !world.talks.gone.contains(word) {
            assert!(
                world.words_in_the_chat(fonso).contains(word),
                "w{word} is lost"
            );
        }
        if world.talks.back.contains(word) {
            assert_eq!(count, 0, "w{word} is in the field and in the chat");
        }
    }
}

#[test]
fn whatever_happens_nothing_is_lost_or_there_twice() {
    let seen = Mutex::new(BTreeMap::<&str, u32>::new());
    cases(
        "whatever_happens_nothing_is_lost_or_there_twice",
        60,
        |case| {
            let mut here = BTreeSet::new();
            let (mut world, ids) = talking(2, 2, case);
            for id in &ids {
                world.in_the_chat(id, |chat| chat.gives_back = true);
            }
            world.opens_the_chat(&ids[0]);
            for _ in 0..150 {
                something(&mut world, &ids);
                let span = match world.random.below(6) {
                    0 => 0,
                    1..5 => world.random.between(0, 3 * SECOND),
                    _ => world.random.between(0, 2 * MINUTE),
                };
                world.run(span);
                world.settles_what_was_deleted();
                world.goes_on_with_edits();
                world.check_the_chat();
                looks_around(&mut world, &mut here);
            }
            ends_well(&mut world, &ids);
            let mut seen = seen.lock().expect("nobody panics with it");
            for what in here {
                *seen.entry(what).or_default() += 1;
            }
        },
    );
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_none() {
        assert_eq!(seen.len(), 11, "not everything has come up: {seen:?}");
    }
}

/// A person who only reads a chat sends nothing that could stop with a reason. So the chat itself says why nothing new comes.
#[test]
fn an_open_chat_says_that_its_computer_does_not_know_this_phone_any_more() {
    let (mut world, ids) = talking(1, 1, 12);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    let shows = |world: &World| {
        let page = world.screens.chat.as_ref().expect("the page");
        page.facts.shows.clone()
    };
    assert_eq!(shows(&world), Shows::Chat);
    let link = world.last_numbers_of_links().unwrap();
    world.refuses_phone.insert(0, Away::RemovedByComputer);
    world.report(Report::LinkAway(link, Some(Away::RemovedByComputer)));
    world.break_session(0, 0);
    world.run(SECOND);
    let refused = Shows::Closed(phone_chat::Why::RefusesPhone);
    assert_eq!(shows(&world), refused);
    world.run(60 * SECOND);
    assert_eq!(shows(&world), refused);
    // Paired again.
    world.refuses_phone.clear();
    world.change_network(0);
    world.run(10 * SECOND);
    assert_eq!(shows(&world), Shows::Chat);
}

/// The chat says that its computer is being brought back from a backup when that computer has said so, in either of its two ways. A service
/// that just isn't there says nothing of a backup, and the phone doesn't ask once more to find out.
#[test]
fn a_chat_says_that_its_computer_is_being_brought_back_only_when_that_computer_says_so() {
    use phone_chat::{Why, refused};
    let bringing = "Bringing computer 0 back. You can go on writing when it\u{2019}s done.";
    let restoring = || Why::Restoring(bringing.into());
    let mut calls = BTreeSet::new();
    for (code, detail, why) in [
        (
            "fed_target_unavailable",
            Some(json!({"host_reason": "restoring", "host_refusal": "target_unavailable"})),
            restoring(),
        ),
        (
            "target_unavailable",
            Some(json!({"reason": "restoring", "expected_back": false})),
            restoring(),
        ),
        ("fed_target_unavailable", None, Why::Unreachable),
        (
            "fed_target_unavailable",
            Some(json!({"host_refusal": "target_unavailable"})),
            Why::Unreachable,
        ),
        ("target_unavailable", None, Why::Failed),
    ] {
        let (mut world, ids) = talking(1, 1, 12);
        let ada = ids[0].as_str();
        world.opens_the_chat(ada);
        world.run(2 * SECOND);
        let facts = |world: &World| {
            let page = world.screens.chat.as_ref().expect("the page");
            (page.facts.shows.clone(), page.facts.trouble.clone())
        };
        assert_eq!(facts(&world), (Shows::Chat, None));
        world.in_the_chat(ada, |chat| {
            chat.is_closed = Some(refused(code, "Written for the log.", detail.clone()));
        });
        world.break_session(0, 0);
        world.run(20 * MINUTE);
        let case = format!("{code} {detail:?}");
        assert_eq!(facts(&world), (Shows::Trouble(why), None), "{case}");
        assert_eq!(world.lines(), ["w1", "w2"], "what was read stays: {case}");
        calls.insert(format!("{:?}", world.talks.computers[&0].calls));
        world.in_the_chat(ada, |chat| chat.is_closed = None);
        world.run(2 * MINUTE);
        assert_eq!(facts(&world), (Shows::Chat, None), "{case}");
    }
    assert_eq!(calls.len(), 1, "no refusal costs a call: {calls:?}");
}

/// The message waits for as long as the restore takes, and the mark beside it and its card say so with the shared words. When the same
/// computer and the same chat are back, it goes there once.
#[test]
fn a_message_waits_in_its_chat_until_the_computer_is_brought_back_and_arrives_there_once() {
    use phone_feature::causes::outbox::MessageLook;
    type Standing = (MessageLook, Option<(String, Option<String>)>, Vec<Command>);
    let standing = |world: &World| -> Standing {
        let page = world.screens.chat.as_ref().expect("the page");
        let mut own = page.rows.iter().filter_map(|row| match &row.says {
            Says::Own(own) => Some(own),
            _ => None,
        });
        let row = own.next().expect("the message");
        assert!(own.next().is_none(), "it stands there once");
        // It has the mark beside it, and nothing below it.
        assert!(!row.shows_wait_strip && !row.shows_wait_summary && row.shows_state);
        let its = &row.standing;
        let says = its.says.as_ref().map(|says| {
            let text = says.text.as_ref().map(sentences::text);
            (sentences::text(&says.title), text)
        });
        let buttons = its.buttons.iter().map(|(command, _)| *command);
        (its.stands, says, buttons.collect())
    };
    let waits_for = |title: &str, text: &str| -> Standing {
        let says = Some((title.to_owned(), Some(text.to_owned())));
        let can = vec![Command::TryNow, Command::Edit, Command::Delete];
        (MessageLook::Waiting, says, can)
    };
    let is_brought_back = waits_for(
        "computer 0 is being brought back from a backup",
        "Your message goes out when that\u{2019}s done.",
    );
    for refusal in [
        Manner::DoesNotRun(NotRun::Restoring),
        Manner::RefusesWith(
            "target_unavailable",
            r#"{"reason":"restoring","expected_back":true}"#,
        ),
    ] {
        let (mut world, ids) = talking(2, 1, 14);
        let ada = ids[0].as_str();
        world.opens_the_chat(ada);
        world.run(2 * SECOND);
        world.manners.insert(0, refusal);
        world.says(ada);
        world.run(0);
        let id = world.core().messages_of(&ada.into())[0].message.id.clone();
        // Other refusals end after ten minutes.
        for passed in [10 * SECOND, 11 * MINUTE, 5 * HOUR] {
            world.run(passed);
            assert_eq!(standing(&world), is_brought_back, "{refusal:?}");
        }
        assert!(world.writer.enqueue_handoffs.len() > 1, "it goes on trying");

        // Without a network the phone can't hear that word, and the message waits for the connection like any other.
        world.lose_network();
        world.run(MINUTE);
        let offline = waits_for(
            "No internet connection",
            "This phone is offline. The message sends when you\u{2019}re back online.",
        );
        assert_eq!(standing(&world), offline, "{refusal:?}");
        world.change_network(0);
        world.run(2 * MINUTE);
        assert_eq!(standing(&world), is_brought_back, "{refusal:?}");

        let home = world.talks.homes[ada].clone();
        world.is_well();
        world.run(5 * MINUTE);
        assert_eq!(world.talks.homes[ada], home, "the same chat");
        let message = world.core().messages_of(&ada.into())[0].message.clone();
        assert_eq!(message.id, id);
        assert!(matches!(message.state, State::Taken { .. }), "{message:?}");
        let went_to = message.went_to.expect("it has arrived");
        assert_eq!(went_to.computer.as_str(), key_of(0));
        assert_eq!((went_to.harness, went_to.session), home.1);
        let tries = &world.writer.enqueue_handoffs;
        assert!(tries.iter().all(|(its, _)| its == id.as_str()), "{tries:?}");
        assert_eq!(world.chat_of(ada).sends.waiting.len(), 1, "it's there once");
        world.in_the_chat(ada, Chat::takes_the_next);
        world.run(2 * SECOND);
        assert_eq!(world.lines(), ["w1", "w2", "w3"]);
        assert!(world.core().messages_of(&ada.into()).is_empty());
    }
}

/// The program that runs the chat is off. The page says so after ten seconds, and it doesn't take the person's message along: that one
/// was given up meanwhile, and they can send it again.
#[test]
fn a_chat_says_that_its_program_is_off_and_a_message_can_be_sent_again() {
    let (mut world, ids) = talking(1, 1, 12);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    let shows = |world: &World| {
        let page = world.screens.chat.as_ref().expect("the page");
        page.facts.shows.clone()
    };
    let is_off = Shows::Trouble(phone_chat::Why::ProgramIsOff("Model Runner".into()));
    world.in_the_chat(ada, |chat| chat.turns_off("broca"));
    world.says(ada);
    world.run(9 * SECOND);
    assert_eq!(shows(&world), Shows::Chat);
    world.run(2 * SECOND);
    assert_eq!(shows(&world), is_off);
    // The app is away for a while. Its computer lets go of the chat and gives the message up.
    world.go_back();
    world.run(SECOND);
    world.in_the_chat(ada, |chat| {
        assert!(chat.gives_up());
        chat.is_let_go("broca");
    });
    world.run(MINUTE);
    world.go_front();
    world.run(3 * SECOND);
    assert_eq!(shows(&world), is_off, "it was off before that");
    assert_eq!(world.lines(), ["w1", "w2", "w3"]);
    let message = world.core().messages_of(&ada.into())[0].message.clone();
    assert!(matches!(message.state, State::Stopped { .. }));
    assert!(!message.offers.send_again);
    world.in_the_chat(ada, Chat::turns_on);
    retry_offered(&mut world, ada);
    world.run(2 * MINUTE);
    assert!(
        world.core().messages_of(&ada.into())[0]
            .message
            .offers
            .send_again
    );
    world.does_with_own(&message.id, OnMessage::SendAgain);
    world.run(2 * MINUTE);
    assert_eq!(shows(&world), Shows::Chat);
    world.in_the_chat(ada, Chat::takes_the_next);
    world.run(SECOND);
    assert!(world.core().messages_of(&ada.into()).is_empty());
}

/// Another device has sent "w3", and it couldn't be delivered. Gives the Fonso and the message.
fn refused_elsewhere(seed: u64) -> (World, String, MessageId) {
    let (mut world, ids) = talking(1, 1, seed);
    let ada = ids[0].clone();
    world.opens_the_chat(&ada);
    world.run(2 * SECOND);
    world.in_the_chat(&ada, |chat| {
        chat.takes(&json!({"clientMessageId": "tablet", "text": "w3"}));
        assert!(chat.gives_up());
    });
    world.run(2 * SECOND);
    let page = world.screens.chat.as_ref().expect("the page");
    let row = page.rows.last().expect("its row");
    let Says::Person(person) = &row.says else {
        panic!("{row:?}");
    };
    let id = person.id.clone().expect("something can be done about it");
    (world, ada, id)
}

fn types(world: &mut World, fonso: &str, text: &str) {
    world.command_at(
        0,
        Kind::Draft {
            edition: 0,
            cursor: None,
            answers: None,
            urgent: false,
            field: Field::Fonso(fonso.into()),
            text: text.into(),
        },
    );
    world.run(SECOND);
}

#[test]
fn a_refused_message_of_another_device_is_edited_like_one_of_this_phone() {
    let (mut world, ada, message) = refused_elsewhere(31);
    types(&mut world, &ada, "w9");
    world.delay = 2 * SECOND;
    let first = world.does_with_own(&message, OnMessage::Edit);
    world.run(SECOND);
    let what = own(&mut world, &ada).message.taking_back;
    assert_eq!(what, Some(TakingBack::Edit));
    assert_eq!(end(&world, first), None, "nobody knows yet");
    world.run(10 * SECOND);
    assert_eq!(end(&world, first), Some(&End::Done));
    assert_eq!(world.lines(), ["w1", "w2", "w3"], "its row stays");
    let second = world.does_with_own(&message, OnMessage::Edit);
    world.run(SECOND);
    assert_eq!(end(&world, second), Some(&End::Done));
    assert_eq!(reads_the_field(&mut world, &ada), "w3\n\nw9");
    assert_eq!(world.lines(), ["w1", "w2"]);
    world.in_the_chat(&ada, |chat| assert!(chat.sends.waiting.is_empty()));
}

fn retry_offered(world: &mut World, ada: &str) {
    let session = world.living_session(world.truth.fonsos[ada].at).unwrap();
    world.in_the_chat(ada, |chat| {
        chat.says.insert(
            "sender".into(),
            json!({"retryUnsent":true, "takeBack":true}),
        );
        chat.says.insert(
            "model".into(),
            json!({"provider":"sample", "model":"green"}),
        );
    });
    world.report(Report::Offers(
        session,
        phone_core::Announced {
            offers: phone_feature::Offers::new(
                [
                    ("occipital", "session.enqueue_user_message"),
                    ("occipital", "session.retry_unsent"),
                ],
                true,
            ),
            ..Default::default()
        },
    ));
    world.run(SECOND);
}

/// A restart during the request must not turn it into a second message.
#[test]
fn a_refused_message_of_another_device_is_sent_again_also_after_the_end_of_the_app() {
    for ends in [false, true] {
        let (mut world, ada, message) = refused_elsewhere(32);
        retry_offered(&mut world, &ada);
        world.delay = 2 * SECOND;
        let again = world.does_with_own(&message, OnMessage::SendAgain);
        world.run(SECOND);
        assert!(world.core().messages_of(&ada.as_str().into()).is_empty());
        assert_eq!(world.lines(), ["w1", "w2", "w3"]);
        let last = world.screens.chat.as_ref().unwrap().rows.last().unwrap();
        assert!(
            matches!(&last.says, Says::Person(person) if person.offers.is_empty()),
            "{last:?}"
        );
        let duplicate = world.does_with_own(&message, OnMessage::SendAgain);
        world.run(SECOND / 4);
        assert_eq!(end(&world, duplicate), Some(&End::Refused(Refused::NotNow)));
        assert_eq!(
            end(&world, again),
            None,
            "the first press still awaits its own answer"
        );
        if ends {
            ends_and_opens(&mut world);
            world.run(10 * SECOND);
            world.opens_the_chat(&ada);
            retry_offered(&mut world, &ada);
        }
        world.run(MINUTE);
        if !ends {
            assert_eq!(end(&world, again), Some(&End::Done));
            assert_eq!(world.lines(), ["w1", "w2", "w3"]);
        }
        world.in_the_chat(&ada, |chat| {
            let waiting: Vec<_> = chat.sends.waiting.iter().collect();
            assert_eq!(waiting.len(), 1);
            assert_eq!(
                (waiting[0].text.as_str(), waiting[0].state),
                ("w3", "queued")
            );
            assert_ne!(waiting[0].id, "tablet");
        });
        assert_eq!(reads_the_field(&mut world, &ada), "");
        for operation in ["session.enqueue_user_message", "session.chat_take_back"] {
            assert_eq!(
                world
                    .tally
                    .operations
                    .get(operation)
                    .copied()
                    .unwrap_or_default(),
                0
            );
        }
    }
}

#[test]
fn when_its_computer_is_away_a_refused_message_of_another_device_stays_and_the_person_hears_it() {
    for what in [OnMessage::Edit, OnMessage::SendAgain] {
        let (mut world, ada, message) = refused_elsewhere(33);
        world
            .manners
            .insert(0, Manner::DoesNotRun(NotRun::NotReady));
        let command = world.does_with_own(&message, what);
        world.run(20 * SECOND);
        if what == OnMessage::Edit {
            assert_eq!(end(&world, command), None);
        } else {
            assert_eq!(end(&world, command), Some(&End::Refused(Refused::NotNow)));
        }
        world.run(20 * SECOND);
        let not_now = End::Refused(if what == OnMessage::Edit {
            Refused::NotTakenBack
        } else {
            Refused::NotNow
        });
        assert_eq!(end(&world, command), Some(&not_now));
        assert_eq!(world.lines(), ["w1", "w2", "w3"]);
        assert!(world.core().messages_of(&ada.as_str().into()).is_empty());
        assert_eq!(reads_the_field(&mut world, &ada), "");
        let page = world.screens.chat.as_ref().expect("the page");
        let last = page.rows.last().expect("its row");
        assert!(matches!(&last.says, Says::Person(person) if !person.offers.is_empty()));
    }
}

/// Birch was hired by Ada, and asks her and not the person. The person opens the question from Birch's chat.
fn birch_asks_ada(seed: u64) -> (World, String, String) {
    let (mut world, ids) = talking(1, 2, seed);
    let (birch, ada) = (ids[0].clone(), ids[1].clone());
    let question = "ask_9001".to_owned();
    world.change_truth(|truth| {
        let mut record = truth.asked.record("ask_9001", 1, &birch);
        record["recipient"] = json!({"kind": "agent", "agentId": ada, "name": "Ada as she was"});
        truth
            .asked
            .for_others
            .insert("ask_9001".into(), (0, record));
    });
    world.in_the_chat(&birch, |chat| {
        let record = json!({
            "askId": "ask_9001", "action": "create", "recipientAgent": ada, "outcome": "success",
        });
        chat.records.insert("ck1".into(), record);
        let asks = json!({"action": "create", "question": "w5"});
        chat.message(
            "assistant",
            json!([{
                "type": "tool", "tool": "ask", "callId": "c1", "callKey": "ck1", "partIndex": 0, "partKey": "0",
                "input": asks, "inputTruncatedFields": [], "arguments": asks.to_string(),
                "argumentsTruncated": false, "startedAtMs": 1, "finishedAtMs": 2, "outputBytes": 3,
            }]),
        );
    });
    world.opens_the_chat(&birch);
    world.run(3 * SECOND);
    let page = world.screens.chat.as_ref().expect("the page");
    let asked = page.rows.iter().find_map(|row| match &row.says {
        Says::Question(question) => Some(question.clone()),
        _ => None,
    });
    let asked = asked.expect("the question is there");
    assert_eq!(asked.id.as_ref(), Some(&question));
    assert_eq!(asked.waits, Some(false), "it doesn't wait for the person");
    // The name that the phone knows, and not the one in the record.
    let name = asked.heading.strip_prefix("Asked ").expect("a name");
    assert!(
        name != "another Fonso" && name != "Ada as she was",
        "{name}"
    );
    assert_eq!(asked.stands, format!("Waits for {name}"));
    world.open_page(OpenPage::Question {
        question: question.as_str().into(),
        sender: None,
    });
    world.run(3 * SECOND);
    (world, birch, ada)
}

/// Neither the bell nor the home page nor Android has heard of a question, and the pages are as the computers have it.
fn nothing_waits(world: &World) {
    assert_eq!(world.screens.bell.rows, []);
    assert!(world.screens.own_alerts.is_empty() && world.screens.on_screen.is_empty());
    world.check_pages();
}

#[test]
fn a_question_that_went_to_another_fonso_is_read_and_answered_there() {
    use phone_core::phone_question::{AnsweredBy, NotYet, Settled, State};
    let (mut world, _, ada) = birch_asks_ada(41);
    let page = world.question();
    assert_eq!(page.state, State::Open);
    assert_eq!(page.can.send, Err(NotYet::ForAnotherFonso));
    let recipient = page.recipient.clone().expect("it went to Ada");
    let her = recipient.fonso.expect("this phone knows her");
    assert_eq!(her.fonso.as_str(), ada);
    assert_ne!(recipient.name.as_deref(), Some("Ada as she was"));
    assert_eq!(recipient.name, her.name);
    nothing_waits(&world);

    // Whatever the person taps, nothing leaves the phone.
    let done = world.truth.asked.done.len();
    let number = world.question().number;
    for input in [
        OnQuestion::Chose {
            question: None,
            option: "Staging".into(),
        },
        OnQuestion::Send { page: number },
        OnQuestion::Dismiss { page: number },
        OnQuestion::Keep,
    ] {
        world.on_question(input);
        world.run(SECOND);
    }
    assert_eq!(world.truth.asked.done.len(), done);

    // Ada answers it while the page is open. No list says so.
    world.change_truth(|truth| {
        let (_, record) = truth
            .asked
            .for_others
            .get_mut("ask_9001")
            .expect("it's there");
        record["answer"] = "Staging".into();
        record["answeredAt"] = 5.into();
        record["answeredBy"] = json!(ada);
    });
    world.run(2 * MINUTE);
    let page = world.question();
    assert!(
        matches!(
            page.state,
            State::Settled(Settled::Answered {
                by: Some(AnsweredBy::AnotherFonso),
                ..
            })
        ),
        "{:?}",
        page.state
    );
    nothing_waits(&world);
}

#[test]
fn a_question_that_another_fonso_passes_on_becomes_the_persons_on_the_open_page() {
    use phone_core::phone_question::State;
    let (mut world, birch, _) = birch_asks_ada(42);
    nothing_waits(&world);
    world.change_truth(|truth| {
        truth.asked.for_others.remove("ask_9001");
        let birch = truth.fonsos.get_mut(&birch).expect("it's there");
        birch.questions.insert("ask_9001".into(), 2);
    });
    world.run(5 * SECOND);
    let page = world.question();
    assert_eq!((&page.state, &page.recipient), (&State::Open, &None));
    assert_eq!(page.can.dismiss, Ok(()));
    assert_eq!(
        world.screens.bell.rows.len(),
        1,
        "now it waits for the person"
    );
    world.check_pages();
    let words = world.type_answer();
    world.run(SECOND);
    let number = world.question().number;
    world.on_question(OnQuestion::Send { page: number });
    world.run(SECOND);
    let number = world.question().number;
    world.on_question(OnQuestion::Send { page: number });
    world.run(5 * SECOND);
    let answers = &world.truth.asked.answers;
    assert!(
        answers
            .iter()
            .any(|(id, _, its, _)| id == "ask_9001" && *its == words)
    );
}
