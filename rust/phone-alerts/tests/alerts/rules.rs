//! One test for each rule. It fails when the rule is taken out.

use phone_alerts::{Action, Group, Message, NotOpened, Target, Tells, Ticket, Why};
use serde_json::{Value, json};

use crate::support::*;

fn tap(phone: &Phone, action: Action) -> Option<Target> {
    phone.alerts.tap(&shown(action).ticket?.to_hex())
}

fn why_fixed(action: Action) -> NotOpened {
    let show = shown(action);
    assert_eq!(show.title, "Alfonso");
    show.not_opened.expect("a fixed text")
}

#[test]
fn another_version_of_the_message_is_ignored() {
    let mut phone = Phone::new();
    for version in [Some("2"), Some("01"), Some(""), None] {
        let mut data = vec![("kind", "delivery"), ("id", "a"), ("server_notice", "x")];
        data.extend(version.map(|version| ("v", version)));
        assert_eq!(nothing(phone.get(&Message::new(data))), Why::OtherVersion);
    }
}

#[test]
fn a_notice_of_the_service_has_one_text_and_opens_the_account() {
    let mut phone = Phone::new();
    let from_service =
        |kind: &str, id: &str| Message::new([("v", "1"), ("server_notice", kind), ("id", id)]);
    for (id, kind) in [("n1", "device-approval-v1"), ("n2", "a-new-kind")] {
        let action = phone.get(&from_service(kind, id));
        let show = shown(action.clone());
        assert_eq!(
            (&*show.title, &*show.text),
            ("Alfonso", "A security action is waiting for review")
        );
        assert_eq!(
            (show.group, show.public_text),
            (Group::Approvals, &*show.text)
        );
        assert!(tap(&phone, action) == Some(Target::Account));
    }
    // Its id isn't sealed, so it can't hide what is there.
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    assert_eq!(
        nothing(phone.get(&from_service("device-approval-v1", "a"))),
        Why::IsThere(None)
    );
}

/// The service has recorded this one. A stranger who knows the phone's address can send the same with other values, and it says no more.
#[test]
fn an_alert_about_a_new_computer_has_its_own_text_and_no_other_word() {
    let recorded = include_str!("../../../phone-net/fixtures/add-computer-v1/notices.json");
    let recorded: serde_json::Value = serde_json::from_str(recorded).unwrap();
    let body = recorded["alerts"][1]["body"].as_str().unwrap();
    let body: serde_json::Value = serde_json::from_str(body).unwrap();
    let data = body["message"]["data"].as_object().unwrap();
    let data = || {
        data.iter()
            .map(|(name, value)| (name.as_str(), value.as_str().unwrap()))
    };
    let forged = [
        ("name", "Planted"),
        ("title", "Planted"),
        ("computer", "Planted"),
        ("request_id", "01J00000000000000000000010"),
    ];
    for message in [
        Message::new(data()),
        Message::new(data().chain(forged)),
        Message::new([("v", "1"), ("server_notice", "computer-added-v1")]),
    ] {
        let mut phone = Phone::new();
        let answer = phone.ask(&message);
        assert_eq!(answer.tells, Some(Tells::Additions));
        phone.act(&answer.action);
        phone.alerts.done(answer.receipt).unwrap();
        let show = shown(answer.action.clone());
        let text = "A computer was added to your account";
        // It's over as soon as the list was read after it and nothing waits. The other alerts of the account aren't.
        let now = phone.time().steady;
        assert_eq!(phone.alerts.of_additions(now + 1).unwrap().len(), 1);
        assert!(phone.alerts.of_additions(now).unwrap().is_empty());
        assert!(phone.alerts.of_the_account(now + 1).unwrap().is_empty());
        assert_eq!(
            (&*show.title, &*show.text, show.public_text, show.group),
            ("Alfonso", text, text, Group::Approvals)
        );
        assert!(tap(&phone, answer.action) == Some(Target::Additions));
    }
}

#[test]
fn nothing_beside_the_seal_reaches_the_person_or_a_target() {
    let mut phone = Phone::new();
    let sealed = base64(&FIRST.seal(question("a", 5, "Which?").to_string().as_bytes()));
    let planted = |sealed: &str, id: &str| {
        Message::new([
            ("v", "1"),
            ("kind", "delivery"),
            ("id", id),
            ("cks", sealed),
            ("title", "Planted"),
            ("body", "Planted"),
            ("askId", "planted"),
            ("computer", LAPTOP),
            ("machineId", "planted"),
            ("ticket", "planted"),
        ])
    };
    let action = phone.get(&planted(&sealed, "a"));
    let show = shown(action.clone());
    assert_eq!((&*show.title, &*show.text), ("Alfonso", "Which?"));
    let target = Target::Question {
        computer: computer(STUDIO),
        id: "a".into(),
    };
    assert!(tap(&phone, action) == Some(target));

    let action = phone.get(&planted("", "b"));
    let show = shown(action.clone());
    assert_eq!(
        (&*show.title, &*show.text),
        ("Alfonso", "A decision needs you")
    );
    assert!(tap(&phone, action) == Some(Target::Bell));
}

#[test]
fn an_id_that_the_service_would_never_send_names_nothing() {
    let mut phone = Phone::new();
    for id in ["", "a\nb", "ä", &"a".repeat(65)] {
        phone.screen.clear();
        let show = shown(phone.hear("delivery", id, &question(id, 5, "Which?")));
        assert_eq!(
            (&*show.tag, show.not_opened),
            (
                "alert",
                Some(if id.is_empty() || id.contains('\n') {
                    NotOpened::NotOneThing
                } else {
                    NotOpened::OtherId
                })
            )
        );
    }
}

#[test]
fn only_an_envelope_with_a_paired_computers_key_opens() {
    let mut phone = Phone::new();
    let text = question("a", 5, "Which?");
    let good = FIRST.seal(text.to_string().as_bytes());
    let phone_public = from_hex("0faa684ed28867b97f4a6a2dee5df8ce974e76b7018e3f22a1c4cf2678570f20");
    let unsigned = cortexkit_push_seal::seal(&phone_public, text.to_string().as_bytes()).unwrap();
    let mut broken = good.clone();
    *broken.last_mut().unwrap() ^= 1;
    let mut claims = SECOND.seal(text.to_string().as_bytes());
    claims[1..9].copy_from_slice(&good[1..9]);
    let mut of_version_3 = good.clone();
    of_version_3[0] = 3;
    for (bytes, why) in [
        (unsigned, NotOpened::OtherEnvelope),
        // It says that it's sealed with a secret, and there's none. It isn't tried without one.
        (of_version_3, NotOpened::NoSecret),
        (good[..5].to_vec(), NotOpened::NoEnvelope),
        // Too short for any envelope.
        (good[..30].to_vec(), NotOpened::NoEnvelope),
        (
            SECOND.seal(text.to_string().as_bytes()),
            NotOpened::UnknownSender,
        ),
        (claims, NotOpened::Broken),
        (broken, NotOpened::Broken),
        (FIRST.seal(b"[1]"), NotOpened::NoText),
    ] {
        phone.screen.clear();
        assert_eq!(
            why_fixed(phone.get(&envelope("delivery", "a", &base64(&bytes)))),
            why
        );
    }
    phone.screen.clear();
    assert_eq!(
        why_fixed(phone.get(&envelope("delivery", "a", "no base64"))),
        NotOpened::NoEnvelope
    );
    assert_eq!(phone.get(&envelope("delivery", "a", &base64(&good))), {
        Action::Show(Box::new(phone.screen["a"].clone()))
    });
    assert_eq!(phone.texts(), [("a", "Which?".to_owned())]);
}

#[test]
fn without_the_key_the_fixed_text_shows_and_opens_the_bell() {
    let mut phone = Phone::new();
    let sent = message("delivery", "a", &question("a", 5, "Which?"));
    let wrong = phone_alerts::Alerts::new_key().unwrap();
    for key in [None, Some(&wrong)] {
        let answer = phone.alerts.alert(&sent, key, &["b"], THEN);
        phone.alerts.done(answer.receipt).unwrap();
        assert!(tap(&phone, answer.action.clone()) == Some(Target::Bell));
        assert_eq!(why_fixed(answer.action), NotOpened::NoKey);
    }
    // It wasn't remembered as seen.
    assert_eq!(shown(phone.get(&sent)).text, "Which?");
}

#[test]
fn a_text_that_names_another_computer_isnt_opened() {
    let mut phone = Phone::new();
    let text = |machine: &str| with(&question("a", 5, "Which?"), json!({"machineId": machine}));
    let refused = phone.hear("delivery", "a", &text("other"));
    assert_eq!(why_fixed(refused), NotOpened::OtherComputer);
    phone.screen.clear();
    assert_eq!(
        shown(phone.hear("delivery", "a", &text("MACHINE-from-Hello"))).text,
        "Which?"
    );
    let waiting = with(&confirmation(5, NOW + 1), json!({"computer": LAPTOP}));
    assert_eq!(
        why_fixed(phone.hear("confirmation_waiting", "c1", &waiting)),
        NotOpened::OtherComputer
    );
}

#[test]
fn two_computers_with_one_key_are_told_apart_by_their_name() {
    let mut phone = Phone::unpaired();
    phone.pair(STUDIO, Some(MACHINE), &[FIRST]);
    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[FIRST]);
    let at = |phone: &mut Phone, id: &str, machine: Value| {
        let text = with(&question(id, 5, "Which?"), json!({"machineId": machine}));
        let action = phone.hear("delivery", id, &text);
        tap(phone, action)
    };
    let of = |name: &str, id: &str| Target::Question {
        computer: computer(name),
        id: id.into(),
    };
    assert!(at(&mut phone, "a", json!(MACHINE)) == Some(of(STUDIO, "a")));
    assert!(at(&mut phone, "b", json!(OTHER_MACHINE)) == Some(of(LAPTOP, "b")));
    // The text doesn't say which one it was. It shows, and the bell has the things of both.
    assert!(at(&mut phone, "c", Value::Null) == Some(Target::Bell));
    assert_eq!(english(&phone.screen["c"].text), "Which?");
    let refused = phone.hear(
        "delivery",
        "d",
        &with(&question("d", 5, "?"), json!({"machineId": "third"})),
    );
    assert_eq!(why_fixed(refused), NotOpened::OtherComputer);
    // One whose name isn't known yet can be the third.
    let third = "00000000000000000000000000000000000000000000000000000000000000bb";
    phone.pair(third, None, &[FIRST]);
    assert!(at(&mut phone, "e", json!("third")) == Some(of(third, "e")));
}

#[test]
fn a_text_names_exactly_one_thing_that_fits_to_its_kind() {
    let mut phone = Phone::new();
    let text = question("a", 5, "Which?");
    for more in [
        json!({"askId": null}),
        json!({"elicitationId": "el_1"}),
        json!({"noticeIds": []}),
        json!({"postSeq": 5}),
        json!({"request_ref": 7}),
        json!({"kind": "elicitation"}),
        json!({"kind": "agent_message"}),
        json!({"askId": null, "elicitationId": "a"}),
    ] {
        phone.screen.clear();
        let action = phone.hear("delivery", "a", &with(&text, more.clone()));
        assert_eq!(why_fixed(action), NotOpened::NotOneThing, "{more}");
    }
    phone.screen.clear();
    let action = phone.hear("delivery", "a", &with(&text, json!({"kind": null})));
    assert_eq!(why_fixed(action), NotOpened::NoKind);
}

/// The ids that carry a part of their own for each computer: approvals have it already, and notices get it.
#[test]
fn the_part_of_an_id_that_is_for_one_computer_has_to_be_that_computers() {
    let sample = fixture("elicitation-push-scope-v1/refusal-notification-id-mismatch.json");
    assert_eq!(sample["refusal"], "notification_id_mismatch");
    let mut phone = Phone::new();
    let id = sample["collapse_id"].as_str().unwrap();
    let action = phone.hear("delivery", id, &sample["plaintext"]);
    assert_eq!(why_fixed(action), NotOpened::NotOneThing);

    let notice = json!({"kind": "notice", "noticeId": 5, "title": "Done", "eventAtMs": 5, "machineId": MACHINE,
        "sender": {"kind": "system", "id": "system", "name": "Alfonso"}});
    let summary = json!({"kind": "notice_summary", "noticeIds": [5], "count": 1, "eventAtMs": 5, "machineId": MACHINE});
    for (outer, text, plain) in [
        ("notice", notice, "notice-5"),
        ("notice_summary", summary, "notice-summary"),
    ] {
        let of_this = format!("{plain}.a033b79e34025474");
        let of_another = format!("{plain}.90451b107c8addc2");
        let scoped = |id: &str| with(&text, json!({"notificationId": id}));
        for (id, sealed, opens) in [
            (plain, text.clone(), true),
            (&*of_this, scoped(&of_this), true),
            // The id of the message is the same as inside, but it isn't this computer's.
            (&*of_another, scoped(&of_another), false),
            // The message must have the whole id, or a withdrawal of one could miss the other.
            (&*format!("{plain}x"), scoped(&of_this), false),
            (
                &*of_this,
                with(&scoped(&of_this), json!({"machineId": null})),
                false,
            ),
            (&*of_this, with(&text, json!({"notificationId": 5})), false),
        ] {
            phone.screen.clear();
            let show = shown(phone.hear(outer, id, &sealed));
            assert_eq!(show.not_opened.is_none(), opens, "{id} {sealed}");
        }
    }
}

#[test]
fn what_cant_be_opened_never_hides_what_is_there() {
    let mut phone = Phone::new();
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let broken = envelope("delivery", "a", "");
    assert_eq!(
        nothing(phone.get(&broken)),
        Why::IsThere(Some(NotOpened::NoEnvelope))
    );
    let other = message("delivery", "a", &question("b", 6, "Planted?"));
    assert_eq!(
        nothing(phone.get(&other)),
        Why::IsThere(Some(NotOpened::OtherId))
    );
    assert_eq!(phone.texts(), [("a", "Which?".to_owned())]);
    // A text about something else mustn't silence that either.
    assert_eq!(
        shown(phone.hear("delivery", "b", &question("b", 6, "Right?"))).text,
        "Right?"
    );
}

#[test]
fn a_withdrawal_that_cant_be_used_does_nothing() {
    let mut phone = Phone::new();
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let gone = |id: &str| json!({"kind": "retraction", "askId": id, "eventAtMs": 6});
    for (outer, sent) in [
        ("retraction", envelope("retraction", "a", "")),
        ("resolved", envelope("resolved", "x", "")),
        ("delivery", message("delivery", "a", &gone("b"))),
        ("delivery", message("delivery", "x", &gone("b"))),
        (
            "resolved",
            message(
                "resolved",
                "a",
                &with(&gone("a"), json!({"eventAtMs": null})),
            ),
        ),
    ] {
        assert!(
            matches!(nothing(phone.get(&sent)), Why::NotOpened(_)),
            "{outer}"
        );
    }
    assert_eq!(phone.texts(), [("a", "Which?".to_owned())]);
}

#[test]
fn a_text_without_a_time_isnt_opened() {
    let mut phone = Phone::new();
    let too_large = json!(u64::MAX);
    for time in [
        Value::Null,
        json!(0),
        json!(-5),
        json!(5.5),
        json!("5"),
        json!(true),
        too_large,
    ] {
        phone.screen.clear();
        let text = with(&question("a", 5, "Which?"), json!({"eventAtMs": time}));
        assert_eq!(
            why_fixed(phone.hear("delivery", "a", &text)),
            NotOpened::NoTime
        );
    }
    phone.screen.clear();
    let text = with(&question("a", 5, "Which?"), json!({"eventAtMs": 5.0}));
    assert_eq!(shown(phone.hear("delivery", "a", &text)).text, "Which?");
}

#[test]
fn only_something_newer_counts() {
    let mut phone = Phone::new();
    let ask = |at| question("a", at, &format!("At {at}?"));
    phone.hear("delivery", "a", &ask(5));
    for old in [5, 4] {
        assert_eq!(
            nothing(phone.hear("delivery", "a", &ask(old))),
            Why::NotNewer
        );
        phone.restart();
    }
    let old = json!({"kind": "retraction", "askId": "a", "eventAtMs": 4});
    assert_eq!(nothing(phone.hear("retraction", "a", &old)), Why::NotNewer);
    phone.hear("delivery", "a", &ask(6));
    assert_eq!(phone.texts(), [("a", "At 6?".to_owned())]);
    // Swiped away, it stays away.
    phone.screen.clear();
    assert_eq!(nothing(phone.hear("delivery", "a", &ask(6))), Why::NotNewer);
}

#[test]
fn a_time_is_forgotten_after_thirty_days_and_not_before() {
    let mut phone = Phone::new();
    let day = 24 * 60 * 60 * 1_000;
    let ask = |id: &str| question(id, 5, "Which?");
    phone.hear("delivery", "a", &ask("a"));
    phone.screen.clear();
    phone.now += 30 * day;
    phone.hear("delivery", "b", &ask("b"));
    assert_eq!(
        nothing(phone.hear("delivery", "a", &ask("a"))),
        Why::NotNewer
    );
    phone.now += 1;
    phone.hear("delivery", "c", &ask("c"));
    shown(phone.hear("delivery", "a", &ask("a")));
}

#[test]
fn a_withdrawal_takes_away_and_counts_before_its_alert() {
    let mut phone = Phone::new();
    for (number, kind) in ["retraction", "ask_resolved", "resolved"]
        .into_iter()
        .enumerate()
    {
        let id = format!("a{number}");
        let gone = json!({"kind": kind, "askId": id, "eventAtMs": 6});
        phone.hear("delivery", &id, &question(&id, 5, "Which?"));
        assert!(phone.hear("resolved", &id, &gone) == Action::Remove { tag: id });
        let id = format!("b{number}");
        let gone = json!({"kind": kind, "askId": id, "eventAtMs": 6});
        assert_eq!(
            nothing(phone.hear("resolved", &id, &gone)),
            Why::NothingThere
        );
        let late = phone.hear("delivery", &id, &question(&id, 5, "Which?"));
        assert_eq!(nothing(late), Why::NotNewer);
    }
}

#[test]
fn recorded_retraction_and_resolution_remove_one_question_in_either_order() {
    let delivery = fixture("push-plaintext-v1/ask-delivery.json");
    let retraction = fixture("push-plaintext-v1/ask-retraction.json");
    let resolved = fixture("push-plaintext-v1/ask-resolved.json");
    let id = delivery["askId"].as_str().unwrap();
    let take = |phone: &mut Phone, (outer, text): (&str, &Value)| phone.hear(outer, id, text);

    for (first, later) in [
        (
            ("retraction", &retraction),
            Some((("resolved", &resolved), Why::NothingThere)),
        ),
        (
            ("resolved", &resolved),
            Some((("retraction", &retraction), Why::NotNewer)),
        ),
        (("resolved", &resolved), None),
    ] {
        let mut phone = Phone::unpaired();
        phone.pair(STUDIO, delivery["machineId"].as_str(), &[FIRST]);
        shown(phone.hear("delivery", id, &delivery));
        assert_eq!(
            take(&mut phone, first),
            Action::Remove { tag: id.to_owned() }
        );
        if let Some((later, why)) = later {
            assert_eq!(nothing(take(&mut phone, later)), why);
        }
        let late = phone.hear("delivery", id, &delivery);
        assert_eq!(nothing(late), Why::NotNewer);
    }
}

#[test]
fn the_other_things_can_be_withdrawn_too() {
    let mut phone = Phone::new();
    for (id, names) in [
        (
            "el_1.a033b79e34025474",
            json!({"elicitationId": "el_1", "notificationId": "el_1.a033b79e34025474"}),
        ),
        (
            "m:k:f927131a1dd494e1482b2c09de6eab0d",
            json!({"agentMessageId": "m:k:f927131a1dd494e1482b2c09de6eab0d", "agentId": "x"}),
        ),
        ("rv_1", json!({"reviewId": "rv_1"})),
        ("rm_1:4", json!({"roomId": "rm_1", "postSeq": 4})),
        ("notice-5", json!({"noticeId": 5})),
    ] {
        phone.get(&envelope("notice", id, ""));
        let gone = with(
            &names,
            json!({"kind": "retraction", "eventAtMs": 6, "machineId": MACHINE}),
        );
        assert!(
            matches!(phone.hear("retraction", id, &gone), Action::Remove { .. }),
            "{id}"
        );
    }
    // Only what looks like the id of a message can be one.
    phone.get(&envelope("delivery", "el_2", ""));
    let gone =
        json!({"kind": "retraction", "eventAtMs": 6, "agentMessageId": "el_2", "agentId": "x"});
    assert_eq!(
        nothing(phone.hear("retraction", "el_2", &gone)),
        Why::NotOpened(NotOpened::NotOneThing)
    );
}

fn confirmation(at: i64, until: i64) -> Value {
    json!({"kind": "confirmation_waiting", "computer": STUDIO, "computer_name": "Studio", "request_ref": "ref",
        "notificationId": "c1", "eventAtMs": at, "expires_at_ms": until})
}

#[test]
fn a_confirmation_that_has_ended_stays_ended_for_ten_steady_minutes() {
    let ended = |at: i64| json!({"kind": "retraction", "computer": STUDIO, "request_ref": "ref", "notificationId": "c1", "eventAtMs": at});
    let until = NOW + 1_000;
    // The end has an older time than the beginning, because it comes from another clock.
    let mut phone = Phone::new();
    let show = shown(phone.hear("confirmation_waiting", "c1", &confirmation(50, until)));
    assert_eq!(
        (&*show.title, &*show.text),
        ("Alfonso", "A confirmation is waiting")
    );
    assert_eq!(show.timeout, Some(5 * 60 * 1_000));
    assert!(matches!(
        phone.hear("retraction", "c1", &ended(3)),
        Action::Remove { .. }
    ));
    phone.restart();
    phone.now += 60 * 24 * 60 * 60 * 1_000;
    phone.steady += 10 * 60 * 1_000 - 1;
    assert_eq!(
        nothing(phone.hear("confirmation_waiting", "c1", &confirmation(60, until))),
        Why::Ended
    );
    // A request under the same id can arrive again after the guard has elapsed.
    phone.steady += 1;
    shown(phone.hear(
        "confirmation_waiting",
        "c1",
        &confirmation(70, until + 1_000),
    ));

    // The end comes first, and nobody knows yet until when it counts.
    let mut phone = Phone::new();
    assert_eq!(
        nothing(phone.hear("retraction", "c1", &ended(3))),
        Why::NothingThere
    );
    for at in [50, 60] {
        assert_eq!(
            nothing(phone.hear("confirmation_waiting", "c1", &confirmation(at, until))),
            Why::Ended
        );
    }
    // A reboot puts the steady clock before the end that was remembered.
    phone.restart();
    phone.steady = 0;
    shown(phone.hear(
        "confirmation_waiting",
        "c1",
        &confirmation(70, until + 1_000),
    ));
}

#[test]
fn a_confirmation_without_the_computers_deadline_uses_fixed_text() {
    let mut phone = Phone::new();
    let without = with(&confirmation(6, NOW + 1), json!({"expires_at_ms": null}));
    assert_eq!(
        why_fixed(phone.hear("confirmation_waiting", "c1", &without)),
        NotOpened::NoTime
    );
}

#[test]
fn a_confirmation_shows_even_if_the_phone_date_is_past_its_deadline() {
    let mut phone = Phone::new();
    let waiting = confirmation(NOW, NOW + 120_000);
    phone.now = NOW + 600_000;
    let show = shown(phone.hear("confirmation_waiting", "c1", &waiting));
    assert_eq!(show.timeout, Some(120_000));
}

#[test]
fn a_kind_from_the_future_shows_that_there_is_something() {
    let mut phone = Phone::new();
    let text = |at: i64| json!({"kind": "new_kind", "new_id": "n", "eventAtMs": at, "title": "What?", "askId": "a"});
    let show = shown(phone.hear("delivery", "a", &text(50)));
    assert_eq!(
        (&*show.title, &*show.text),
        ("Alfonso", "Something new in Alfonso")
    );
    assert_eq!(
        (show.public_text, show.group, show.ticket),
        ("You have a new notice", Group::Asks, None)
    );
    assert_eq!(
        nothing(phone.hear("delivery", "a", &text(50))),
        Why::NotNewer
    );
    // Its id isn't sealed. So it can't silence the question with the same id, and can't take its place.
    assert_eq!(
        shown(phone.hear("delivery", "a", &question("a", 5, "Which?"))).text,
        "Which?"
    );
    assert_eq!(
        nothing(phone.hear("delivery", "a", &text(60))),
        Why::UnknownKind
    );
    // Sent without a sound, it's nothing, and it never takes anything away.
    for outer in ["retraction", "resolved"] {
        for id in ["a", "b"] {
            assert_eq!(nothing(phone.hear(outer, id, &text(70))), Why::UnknownKind);
        }
    }
    assert_eq!(phone.texts(), [("a", "Which?".to_owned())]);
}

#[test]
fn the_inside_decides_and_not_the_outside() {
    let mut phone = Phone::new();
    let show = shown(phone.hear("retraction", "a", &question("a", 5, "Which?")));
    assert_eq!((&*show.text, show.group), ("Which?", Group::Asks));
    let gone = json!({"kind": "retraction", "askId": "a", "eventAtMs": 6});
    assert!(matches!(
        phone.hear("delivery", "a", &gone),
        Action::Remove { .. }
    ));
    // The public text comes from the inside, too.
    let review = json!({"kind": "review_reply", "reviewId": "r", "fileName": "plan.md", "repliedNotes": 1, "eventAtMs": 5});
    assert_eq!(
        shown(phone.hear("delivery", "r", &review)).public_text,
        "You have a new notice"
    );
    let action = phone.get(&envelope("delivery", "r2", ""));
    assert_eq!(shown(action).text, "A decision needs you");
}

#[test]
fn a_fixed_text_has_the_group_of_what_stands_outside() {
    let mut phone = Phone::new();
    for (number, (outer, text, group)) in [
        ("delivery", "A decision needs you", Group::Asks),
        ("thread_update", "An ask has an update", Group::Asks),
        (
            "confirmation_waiting",
            "A confirmation is waiting",
            Group::Approvals,
        ),
        (
            "room_mention",
            "You were mentioned in a room",
            Group::Notices,
        ),
        ("notice", "You have a new notice", Group::Notices),
        ("notice_summary", "You have new notices", Group::Notices),
        ("anything", "You have a new notice", Group::Notices),
    ]
    .into_iter()
    .enumerate()
    {
        let show = shown(phone.get(&envelope(outer, &number.to_string(), "")));
        assert_eq!(
            (&*show.text, show.public_text, show.group),
            (text, text, group)
        );
        // Nobody can answer a confirmation after five minutes, whatever it was about.
        let timeout = (outer == "confirmation_waiting").then_some(5 * 60 * 1000);
        assert_eq!(show.timeout, timeout, "{outer}");
    }
}

/// The old form of an approval's id is the same for the first card of every computer.
#[test]
fn two_computers_with_the_same_number_are_never_mixed() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[SECOND]);
    let card = |machine: &str, at: i64| json!({"kind": "elicitation", "elicitationId": "el_1", "eventAtMs": at, "machineId": machine});
    let gone = |machine: &str, at: i64| with(&card(machine, at), json!({"kind": "retraction"}));
    let from_laptop = |outer: &str, text: &Value| signed(SECOND, outer, "el_1", text);

    phone.hear("delivery", "el_1", &card(MACHINE, 50));
    let other = phone.get(&from_laptop("retraction", &gone(OTHER_MACHINE, 90)));
    assert_eq!(nothing(other), Why::OfAnother);
    assert_eq!(phone.screen.len(), 1);
    assert!(matches!(
        phone.hear("retraction", "el_1", &gone(MACHINE, 51)),
        Action::Remove { .. }
    ));

    // Their times are apart as well: 95 on the one is nothing old for the other, which was at 51.
    let earlier = phone.get(&from_laptop("delivery", &card(OTHER_MACHINE, 95)));
    let action = phone.hear("delivery", "el_1", &card(MACHINE, 60));
    assert_eq!(
        phone.screen.len(),
        2,
        "the second computer's approval replaced the first notification"
    );
    assert!(
        tap(&phone, earlier)
            == Some(Target::Approval {
                computer: computer(LAPTOP),
                id: "el_1".into(),
                round: 0,
            })
    );
    let target = Target::Approval {
        computer: computer(STUDIO),
        id: "el_1".into(),
        round: 0,
    };
    assert!(tap(&phone, action) == Some(target));
}

/// A question moves with its Fonso. The computer where it was answered may be another one than the one that has asked.
#[test]
fn a_question_can_be_settled_by_the_computer_it_has_moved_to() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[SECOND]);
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let gone =
        json!({"kind": "ask_resolved", "askId": "a", "eventAtMs": 6, "machineId": OTHER_MACHINE});
    assert!(matches!(
        phone.get(&signed(SECOND, "resolved", "a", &gone)),
        Action::Remove { .. }
    ));
}

#[test]
fn a_withdrawal_of_one_thing_never_takes_away_another() {
    let mut phone = Phone::new();
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let gone = json!({"kind": "retraction", "reviewId": "a", "eventAtMs": 60});
    assert_eq!(
        nothing(phone.hear("retraction", "a", &gone)),
        Why::OfAnother
    );
    let _: Option<Ticket> = phone.screen["a"].ticket;
    assert_eq!(phone.texts(), [("a", "Which?".to_owned())]);
}
