use phone_approval::{Line, SignedLine, State};
use phone_approval_fakes::sample;
use phone_signed::Facts;
use serde_json::{Value, json};

use crate::signed_support::recorded;
use crate::support::{Phone, with};

/// Which cards are answered with a signature is told in two places: by the page, and by the row in the list, which mustn't
/// show the title of such a card.
#[test]
fn the_row_in_the_list_knows_the_same_cards_as_signed() {
    fn collect(value: &Value, found: &mut Vec<Value>) {
        match value {
            Value::Object(members) => {
                if members.contains_key("elicitationId") && members.contains_key("options") {
                    found.push(value.clone());
                }
                members.values().for_each(|value| collect(value, found));
            }
            Value::Array(entries) => entries.iter().for_each(|entry| collect(entry, found)),
            _ => {}
        }
    }
    let mut cards = Vec::new();
    for path in [
        "grant-card-v2.3/cases.json",
        "grant-card-alternatives-v1/cases.json",
        "flow-install-grants-v1/fleet-mixed-flow-and-connection-batch.json",
        "flow-install-entry-statements-v1/connect-phone.json",
        "secret-use-approval-v1/batch-phone-get.json",
        "secret-use-fleet-statements-v1/v4-get.json",
        "vault-access-cards-served-v1/enroll-four-grants-get-reply.json",
        "config-plan-files-v1/phone-approve.json",
        "config-plan-v5/desktop-key-removed-get-reply.json",
    ] {
        collect(&recorded(path), &mut cards);
    }
    assert!(cards.len() > 50, "{}", cards.len());
    let mut asked_again = 0;
    for card in cards {
        let card = with(card, |card| card["state"] = json!("pending"));
        let row = phone_wire::read_approval(&serde_json::value::to_raw_value(&card).unwrap());
        assert!(row.unwrap().signed, "{card}");
        let page = Phone::with(&card).page();
        let signed = page.signed.as_ref().expect("the page says it, too");
        assert_eq!(page.state, State::Open { without: None });
        // One of them was filed again, because the last approval of its settings couldn't be checked, and says so from the start.
        let facts = signed.facts.as_deref();
        let is_again =
            matches!(facts, Some(Facts::Settings(settings)) if settings.unverified.is_some());
        asked_again += usize::from(is_again);
        let line = is_again.then_some(Line::Signed(SignedLine::NotVerified));
        assert_eq!(page.line, line);
        // No word that nobody has signed is on the page.
        let what = page.what.as_ref().unwrap();
        assert_eq!(
            (&what.title, &what.prompt, what.facts.len()),
            (&None, &None, 0)
        );
        assert_eq!(page.options[0].label.text, "");
        let is_install = matches!(signed.facts.as_deref(), Some(Facts::Install(_)));
        assert_eq!(signed.says_itself.is_some(), is_install);
    }
    assert_eq!(asked_again, 1);
    // An automation that asks for nothing to sign is an ordinary card on both.
    let plain = sample("consent-card-text-v1/flow-install-phone-get.json");
    let raw = serde_json::value::to_raw_value(&plain["result"]).unwrap();
    assert!(!phone_wire::read_approval(&raw).unwrap().signed);
    assert_eq!(Phone::with(&plain["result"]).page().signed, None);
}
