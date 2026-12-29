//! Google keeps no order, sends some messages twice, and others arrive broken.

use std::collections::BTreeMap;

use phone_alerts::{Action, Message, NotOpened};
use serde_json::{Value, json};

use crate::support::*;
use crate::system::runs_faster;

struct Item {
    id: &'static str,
    signer: Signer,
    names: Value,
    alert: &'static str,
    /// A confirmation, for which the end counts whatever its time is.
    ends_for_good: bool,
}

fn items() -> Vec<Item> {
    let item = |id, signer, names, alert| Item {
        id,
        signer,
        names,
        alert,
        ends_for_good: false,
    };
    let card = |id: &str, machine: &str| json!({"elicitationId": "el_1", "notificationId": id, "machineId": machine});
    let [first, second] = ["el_1.a033b79e34025474", "el_1.90451b107c8addc2"];
    vec![
        item(
            "a",
            FIRST,
            json!({"askId": "a", "machineId": MACHINE}),
            "delivery",
        ),
        item(
            "b",
            SECOND,
            json!({"askId": "b", "machineId": OTHER_MACHINE}),
            "thread_update",
        ),
        item(first, FIRST, card(first, MACHINE), "elicitation"),
        item(second, SECOND, card(second, OTHER_MACHINE), "elicitation"),
        Item {
            ends_for_good: true,
            ..item(
                "c",
                FIRST,
                json!({"request_ref": "r", "notificationId": "c", "computer": STUDIO, "expires_at_ms": NOW + 1}),
                "confirmation_waiting",
            )
        },
    ]
}

/// The newest event decides, whatever order the messages come in.
#[test]
fn any_order_of_the_same_messages_ends_the_same() {
    if runs_faster("order::any_order_of_the_same_messages_ends_the_same") {
        return;
    }
    let mut random = Random(1);
    let mut seen = BTreeMap::<&str, u32>::new();
    for _ in 0..40 {
        let mut phone = Phone::new();
        phone.pair(LAPTOP, Some(OTHER_MACHINE), &[SECOND]);
        let mut messages: Vec<Message> = Vec::new();
        let mut expected: Vec<(&str, Option<String>)> = Vec::new();
        for item in items() {
            let mut newest = None;
            let mut has_ended = false;
            for at in 1..=1 + random.below(4) as i64 {
                let is_end = random.below(3) == 0;
                has_ended |= is_end;
                let kind = if is_end { "retraction" } else { item.alert };
                let words = json!({"kind": kind, "eventAtMs": at, "question": "Q", "excerpt": "E", "agentName": format!("Ada {at}")});
                let text = with(&item.names, words);
                newest = (!is_end).then(|| format!("Ada {at}"));
                for _ in 0..1 + random.below(2) {
                    messages.push(signed(
                        item.signer,
                        if is_end { "retraction" } else { "delivery" },
                        item.id,
                        &text,
                    ));
                }
            }
            for _ in 0..random.below(3) {
                messages.push(envelope(
                    ["delivery", "retraction"][random.below(2)],
                    item.id,
                    "AAAA",
                ));
            }
            if item.ends_for_good {
                newest = (!has_ended).then(|| "Alfonso".into());
            }
            expected.push((item.id, newest));
        }
        for at in (1..messages.len()).rev() {
            messages.swap(at, random.below(at + 1));
        }
        for message in &messages {
            if random.below(6) == 0 {
                phone.restart();
            }
            if let Action::Show(show) = phone.get(message) {
                *seen
                    .entry(if show.not_opened.is_some() {
                        "fixed"
                    } else {
                        "sealed"
                    })
                    .or_default() += 1;
            }
        }
        for (id, title) in expected {
            let there = phone.screen.get(id);
            match title {
                Some(title) => {
                    assert_eq!(there.map(|show| english(&show.title)), Some(title), "{id}")
                }
                // A broken alert that came after the end shows that there was something. Nobody can know better.
                None => assert!(
                    there.is_none_or(|show| show.not_opened == Some(NotOpened::OtherEnvelope)),
                    "{id}"
                ),
            }
        }
    }
    assert!(seen["fixed"] > 15 && seen["sealed"] > 80, "{seen:?}");
}
