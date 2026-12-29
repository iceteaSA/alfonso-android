//! Whatever arrives, nothing panics.

use phone_alerts::{Action, Message};
use serde_json::{Value, json};

use crate::support::*;
use crate::system::runs_faster;

fn bytes(random: &mut Random) -> Vec<u8> {
    (0..random.below(80))
        .map(|_| random.below(256) as u8)
        .collect()
}

fn look_at(action: Action) {
    if let Action::Show(show) = action {
        let title = english(&show.title);
        assert!(!title.is_empty() && !english(&show.text).is_empty() && !show.tag.is_empty());
        assert!(!title.contains('\n') && show.tag.len() <= 64);
    }
}

#[test]
fn random_bytes_in_any_member() {
    let mut random = Random(2);
    let mut phone = Phone::new();
    let whole = [
        ("v", "1".into()),
        ("kind", "delivery".into()),
        ("id", "a".into()),
        (
            "cks",
            base64(&FIRST.seal(question("a", 5, "Which?").to_string().as_bytes())),
        ),
        ("server_notice", String::new()),
    ];
    for _ in 0..1_500 {
        let mut data: Vec<(&str, String)> = whole[..4 + random.below(8) / 7].to_vec();
        let at = random.below(data.len());
        let noise = bytes(&mut random);
        data[at].1 = match random.below(3) {
            0 => String::from_utf8_lossy(&noise).into_owned(),
            1 => base64(&noise),
            _ => base64(&[&[2], &from_hex(&FIRST.id())[..], &noise].concat()),
        };
        look_at(phone.get(&Message::new(data)));
        phone.alerts.tap(&String::from_utf8_lossy(&noise));
    }
}

/// Texts that a good key has sealed, with something wrong in them.
#[test]
fn random_changes_inside_the_seal() {
    if runs_faster("chaos::random_changes_inside_the_seal") {
        return;
    }
    let mut random = Random(3);
    let samples = samples();
    let mut phone = Phone::new();
    phone.pair(LAPTOP, None, &[FIRST]);
    for _ in 0..1_500 {
        let sample = &samples[random.below(samples.len())];
        let mut text = sample.text.clone();
        let names: Vec<String> = text.as_object().unwrap().keys().cloned().collect();
        let mut sealed = if random.below(3) == 0 {
            text.to_string().into_bytes()
        } else {
            let other = &samples[random.below(samples.len())].text;
            let value = match random.below(6) {
                0 => json!(String::from_utf8_lossy(&bytes(&mut random))),
                1 => json!(-(random.below(1 << 40) as i64)),
                2 => json!(f64::MAX),
                3 => json!([[{"kind": null}]]),
                4 => other.clone(),
                _ => other.as_object().unwrap().values().next().unwrap().clone(),
            };
            text[&names[random.below(names.len())]] = value;
            text.to_string().into_bytes()
        };
        if random.below(3) == 0 {
            let at = random.below(sealed.len());
            sealed[at] = random.below(256) as u8;
        }
        sealed.truncate(2048);
        let sealed = base64(&FIRST.seal(&sealed));
        look_at(phone.get(&envelope(&sample.outer, &sample.id, &sealed)));
        if random.below(4) == 0 {
            phone.screen.clear();
        }
    }
}

#[test]
fn a_text_with_a_thousand_levels_ends() {
    let mut phone = Phone::new();
    for part in ["[", "{\"a\":"] {
        let sealed = base64(&FIRST.seal(part.repeat(2048 / part.len()).as_bytes()));
        look_at(phone.get(&envelope("delivery", "a", &sealed)));
    }
    let stars = |mark: &str| mark.repeat(900 / mark.len());
    for mark in ["[", "*", "`", "[a](", "\u{301}", "🇩"] {
        let text = json!({"kind": "agent_message", "eventAtMs": 5, "agentId": "a", "callKey": "c", "sessionId": "s",
            "runner": "broca", "harness": "h", "excerpt": stars(mark), "sender": {"kind": "agent", "id": "a", "name": stars(mark)}});
        let text: Value = text;
        phone.screen.clear();
        look_at(phone.hear("notice", "m:90b3143fc36080027afe9f269bfa5eb0", &text));
    }
}
