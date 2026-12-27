//! Every recorded answer of Usage Limits is read, and what the page makes of it is checked.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use phone_quotas::{
    AccountKey, Age, Button, Charge, Event, HoldEnd, LimitName, OpenResets, Order, PageState,
    Person, ProviderRefusal, ResetKind, ResetOutcome, ResetUse, Shows, Tone, WhyNoReading,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::support::{MINUTE, Phone, REAL, account, usage, with};

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn text(file: &str) -> String {
    fs::read_to_string(folder().join(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
}

fn json_of(file: &str) -> Value {
    serde_json::from_str(&text(file)).expect("it's JSON")
}

/// The files that these tests read. One that is added or missing fails [`they_are_the_recorded_ones`].
const READ: [&str; 25] = [
    "quota-phone-v3.1/error-invalid_request.json",
    "quota-phone-v3.1/error-provider_refused.json",
    "quota-phone-v3.1/error-recently_reset.json",
    "quota-phone-v3.1/success-replay.json",
    "quota-phone-v3.1/success-reset.json",
    "quota-phone-v3.1/usage-get-row-saved-resets.json",
    "quota-phone-v3.1/use-saved-reset-request.json",
    "quota-wire-v4/error-person_required.json",
    "quota-wire-v4/error-unknown_account.json",
    "quota-wire-v4/success-replay.json",
    "quota-wire-v4/success-reset.json",
    "quota-wire-v4/usage-get-merged.json",
    "quota-wire-v4/usage-get-seats.json",
    "quota-wire-v4/use-saved-reset-request.json",
    "quota-wire-v5/usage-get-unknown-charge.json",
    "quota-wire-v5/usage-get-unmetered.json",
    "quota-wire-v6/usage-get-two-keys.json",
    "quota-wire-v6-each-key/usage-get-one-failing.json",
    "quota-wire-v6-each-key/usage-get-other-computer.json",
    "quota-wire-v6-each-key/usage-get-two-keys.json",
    "quota-wire-v6-each-key/usage-get-unnamed-sign-in.json",
    "saved-reset-v1/usage-get-by-hand.json",
    "saved-reset-v1/usage-get-each-its-own.json",
    "saved-reset-v1/usage-get-without-member.json",
    "README.md",
];

#[test]
fn they_are_the_recorded_ones() {
    let mut listed = BTreeSet::new();
    for line in text("SHA256SUMS").lines() {
        let (sum, file) = line.split_once("  ").expect("a sum and a name");
        let digest = Sha256::digest(fs::read(folder().join(file)).expect("it's there"));
        let digest: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(digest, sum, "{file}");
        if file.ends_with(".json") {
            listed.insert(file.to_owned());
        }
    }
    let read: BTreeSet<String> = READ[..24].iter().map(|file| (*file).to_owned()).collect();
    assert_eq!(listed, read, "each has a test here");
    let mut there = BTreeSet::new();
    for entry in fs::read_dir(folder()).expect("a folder").flatten() {
        if entry.path().is_dir() {
            for file in fs::read_dir(entry.path()).expect("a folder").flatten() {
                let name = format!(
                    "{}/{}",
                    entry.file_name().display(),
                    file.file_name().display()
                );
                if name.ends_with(".json") && !name.starts_with("quota-wire-v7/") {
                    there.insert(name);
                }
            }
        }
    }
    assert_eq!(there, listed);
}

#[test]
fn two_people_of_one_workspace_are_two_rows() {
    let phone = Phone::that_has_read(&[json_of("quota-wire-v4/usage-get-seats.json")]);
    let page = phone.page();
    assert_eq!(page.state, PageState::Ready);
    let card = &page.cards[0];
    assert_eq!((&*card.provider, &*card.name), ("codex", "Codex"));
    let rows: Vec<_> = (card.accounts.iter())
        .map(|row| {
            (
                row.name.as_deref().expect("a name"),
                row.limits[0].used_percent,
            )
        })
        .collect();
    assert_eq!(
        rows,
        [("first@example.com", 40.0), ("second@example.com", 75.0)]
    );
    for row in &card.accounts {
        assert_eq!(row.person, None, "their names say who they are");
        assert_eq!((row.saved_resets, &row.age), (1, &Age::Fresh));
        assert_eq!(row.point, Some(Tone::Plenty));
        assert_eq!(row.limits[0].name, LimitName::Hours(5));
        assert_eq!(row.limits[0].resets_at, Some(REAL + 300 * MINUTE));
    }
    let [together] = &card.together[..] else {
        panic!("{:?}", card.together);
    };
    assert_eq!((together.accounts, together.tone), (2, Tone::Plenty));
    assert!((together.left - 0.85).abs() < 1e-9);
    assert_eq!(together.used, [0.75, 0.4]);
    let Shows::Limit { left, .. } = page.tiles[0].shows else {
        panic!("a number");
    };
    assert!((left - 0.425).abs() < 1e-9);
}

#[test]
fn area_a_an_unreadable_cause_does_not_remove_the_account() {
    let mut answer = json_of("quota-wire-v4/usage-get-seats.json");
    answer["result"][0]["causes"] = json!([{
        "code": "future_cause", "group": "other", "values": {"amount": 1}
    }]);
    let mut phone = Phone::with(1);
    phone.answers(phone.read(), &answer);
    assert_eq!(phone.rows().len(), 2, "both accounts have readable limits");

    let wire = answer
        .to_string()
        .replace("\"amount\":1", "\"amount\":1e400");
    assert!(wire.contains("1e400"));
    phone.event(Event::Refresh);
    phone.event(Event::Read(
        phone.read(),
        phone_quotas::Came::Answer(wire.into_bytes()),
    ));
    assert_eq!(
        phone.rows().len(),
        2,
        "an optional cause cannot remove an account"
    );
}

#[test]
fn area_a_a_clock_correction_does_not_make_a_cached_quota_newer() {
    use phone_quotas::{Blocked, OpenReset, ResetState, SavedReset};

    let mut phone = Phone::that_has_read(&[json_of("quota-wire-v4/usage-get-seats.json")]);
    let key = phone.rows()[0].key.clone();
    phone.open(&key);
    let sent = REAL + MINUTE;
    let until = sent + 30 * MINUTE;
    let guard = OpenResets(vec![OpenReset {
        computer: None,
        reset: SavedReset {
            provider: "codex".into(),
            account: "workspace-synthetic-shared".into(),
            person: Some("person-synthetic-first".into()),
            kind: None,
        },
        state: ResetState::Guarded {
            last_sent_at: sent,
            last_sent_lasting: sent,
            is_untold: false,
        },
    }]);
    let button = |phone: &Phone| {
        phone.quotas.account().unwrap().resets.unwrap().rows[0]
            .button
            .clone()
    };
    phone.now = 31 * MINUTE;
    phone.event(Event::Resets(guard));
    let blocked = Some(Button::Blocked(Blocked::Until { at: until }));
    assert_eq!(
        button(&phone),
        blocked,
        "the cached figures predate the send"
    );

    phone.computers[0].clock_ahead = Some(REAL - 35 * MINUTE);
    phone.tells_its_computers();
    assert_eq!(
        button(&phone),
        blocked,
        "a corrected clock is not a new quota reading"
    );
}

#[test]
fn a_workspace_whose_people_are_not_known_is_one_row() {
    let phone = Phone::that_has_read(&[json_of("quota-wire-v4/usage-get-merged.json")]);
    let rows = phone.rows();
    assert_eq!(rows.len(), 1);
    assert!(
        matches!(&rows[0].key, AccountKey::Own { person: None, .. }),
        "it can be both of them, so it's never joined"
    );
    let page = phone.page();
    assert_eq!(page.cards[0].together, []);
    let Shows::Limit { left, .. } = page.tiles[0].shows else {
        panic!("a number");
    };
    assert!((left - 0.6).abs() < 1e-9);
}

#[test]
fn pools_that_nobody_measures_have_no_number() {
    let mut phone = Phone::that_has_read(&[json_of("quota-wire-v5/usage-get-unmetered.json")]);
    let page = phone.page();
    let [company, personal] = &page.cards[0].accounts[..] else {
        panic!("two accounts");
    };
    let pools: Vec<_> = (company.unmetered.iter())
        .map(|pool| (pool.title.as_deref().expect("a title"), pool.charge))
        .collect();
    assert_eq!(
        pools,
        [
            ("Gemini Models", Charge::Included),
            ("Third-Party Models", Charge::PayAsYouGo)
        ]
    );
    assert_eq!(
        (&company.limits[..], company.point),
        (&[][..], Some(Tone::Unknown))
    );
    assert_eq!(company.age, Age::Fresh, "it's a reading like any other");
    let limit = &personal.limits[0];
    assert_eq!(limit.name, LimitName::Named("Gemini Models weekly".into()));
    assert_eq!(limit.used_percent, 42.0);
    // The one that is measured decides about the tile.
    assert!(matches!(
        page.tiles[0].shows,
        Shows::Limit {
            tone: Tone::Plenty,
            ..
        }
    ));
    assert_eq!(page.cards[0].together, []);

    // Without it there's no number.
    let key = company.key.clone();
    let mut only = json_of("quota-wire-v5/usage-get-unmetered.json");
    only["result"].as_array_mut().expect("a list").pop();
    phone.event(Event::Refresh);
    phone.answers(phone.read(), &only);
    assert_eq!(phone.page().tiles[0].shows, Shows::QuotaUnknown);
    let page = phone.open(&key);
    assert_eq!((page.row.unmetered.len(), page.resets), (2, None));
}

#[test]
fn a_word_for_the_price_that_is_not_known_costs_money() {
    let phone = Phone::that_has_read(&[json_of("quota-wire-v5/usage-get-unknown-charge.json")]);
    assert_eq!(phone.rows()[0].unmetered[0].charge, Charge::PayAsYouGo);
    assert_eq!(phone.page().tiles[0].shows, Shows::PayAsYouGo);
}

#[test]
fn two_keys_that_nobody_can_tell_apart_are_one_row_with_the_computers_words() {
    let two_keys = json_of("quota-wire-v6/usage-get-two-keys.json");
    // Until then the computer had one key there, and read it.
    let mut before = two_keys.clone();
    before["result"][0] = account("openrouter", "harbour", 12.0, 0);
    let mut phone = Phone::that_has_read(&[before]);
    phone.event(Event::Refresh);
    phone.answers(phone.read(), &two_keys);

    let page = phone.page();
    let card = (page.cards.iter())
        .find(|card| &*card.provider == "openrouter")
        .expect("it stays on the page");
    let [says, stays] = &card.accounts[..] else {
        panic!(
            "the words, and the account from before: {:?}",
            card.accounts
        );
    };
    let words = two_keys["result"][0]["error"].as_str().expect("a text");
    assert_eq!(says.age, Age::NoReading(WhyNoReading::Says(words.into())));
    assert_eq!((&says.limits[..], says.point), (&[][..], None));
    assert_eq!(stays.limits[0].used_percent, 12.0);
    assert_eq!(page.cards.len(), 2, "and the other provider");
}

/// Two computers. Both have the first key, each under its own word, and only one has the key of the server.
#[test]
fn each_recorded_key_has_a_line_of_its_own() {
    let of = |file: &str| json_of(&format!("quota-wire-v6-each-key/usage-get-{file}.json"));
    let mut phone = Phone::that_has_read(&[of("two-keys"), of("other-computer")]);
    let names = |phone: &Phone| {
        let rows = phone.rows().into_iter();
        rows.map(|row| row.name.map(|name| name.to_string()))
            .collect::<Vec<_>>()
    };
    let both = [
        Some("Deepseek · desktop-copy".to_owned()),
        Some("Deepseek · server".to_owned()),
    ];
    assert_eq!(names(&phone), both);
    let card = phone.page().cards.remove(0);
    assert_eq!((card.known, card.keys, card.together), (0, 2, vec![]));
    let used: Vec<f64> = card
        .accounts
        .iter()
        .map(|row| row.limits[0].used_percent)
        .collect();
    assert_eq!(used[1], 70.0);
    let page = phone.open(&card.accounts[0].key);
    assert_eq!(page.computers.len(), 2);

    // One of them is refused. The other one goes on.
    phone.event(Event::Refresh);
    let first = phone.reads()[0].0;
    phone.answers(first, &of("one-failing"));
    let rows = phone.rows();
    assert_eq!(names(&phone), both);
    assert!(matches!(rows[1].age, Age::NoReading(_)), "{:?}", rows[1]);
    assert_eq!(rows[0].limits.len(), 1);
}

#[test]
fn a_recorded_sign_in_without_a_name_is_neither_an_account_nor_a_key() {
    let file = "quota-wire-v6-each-key/usage-get-unnamed-sign-in.json";
    let phone = Phone::that_has_read(&[json_of(file)]);
    let page = phone.page();
    let card = &page.cards[0];
    assert_eq!((card.known, card.keys, card.accounts.len()), (0, 0, 1));
}

#[test]
fn a_computer_says_when_it_uses_saved_resets_by_itself() {
    let uses = [
        ("by-hand", ResetUse::ByHand, ResetUse::ByHand),
        (
            "each-its-own",
            ResetUse::WhenWorkStops,
            ResetUse::BeforeExpiry,
        ),
        ("without-member", ResetUse::ByHand, ResetUse::ByHand),
    ];
    for (file, claude, codex) in uses {
        let mut answer = json_of(&format!("saved-reset-v1/usage-get-{file}.json"));
        let phone = Phone::that_has_read(std::slice::from_ref(&answer));
        assert_eq!(
            phone.page().state,
            PageState::NotRead,
            "it names no provider"
        );

        let saved = json!({"savedResets": {"availableCount": 1}, "personId": "p"});
        answer["result"] = json!([
            with(account("claude", "c", 1.0, 0), saved.clone()),
            with(account("codex", "o", 1.0, 0), saved)
        ]);
        let mut phone = Phone::that_has_read(&[answer]);
        for row in phone.rows() {
            let page = phone.open(&row.key);
            let expected = if &*page.provider == "claude" {
                claude
            } else {
                codex
            };
            assert_eq!(page.resets.expect("one").by_itself, expected, "{file}");
        }
    }
}

/// The Claude account whose saved resets were recorded, on one computer.
fn with_claude() -> (Phone, AccountKey) {
    let row = with(
        account("claude", "synthetic-claude-account", 90.0, 0),
        json!({"savedResets": json_of("quota-phone-v3.1/usage-get-row-saved-resets.json")}),
    );
    let mut phone = Phone::that_has_read(&[usage(&[row])]);
    let key = phone.rows()[0].key.clone();
    phone.open(&key);
    (phone, key)
}

#[test]
fn the_kinds_of_saved_resets_stand_apart() {
    let (phone, _) = with_claude();
    let resets = phone.quotas.account().and_then(|page| page.resets);
    let resets = resets.expect("there are some");
    assert_eq!((resets.available, resets.expiries.len()), (4, 4));
    assert!(resets.expiries.is_sorted());
    let rows: Vec<_> = (resets.rows.iter())
        .map(|row| (row.kind.clone().expect("a kind"), row.available))
        .collect();
    assert_eq!(
        rows,
        [
            (ResetKind::Session, 1),
            (ResetKind::Weekly, 1),
            (ResetKind::ModelWeekly, 2)
        ]
    );
    assert!(
        (resets.rows.iter())
            .all(|row| row.button == Some(Button::Hold) && row.expires_at.is_some())
    );
}

/// Holds a button and gives the recorded answer to it.
fn hold(phone: &mut Phone, key: &AccountKey, kind: Option<ResetKind>, file: &str) -> Value {
    hold_answer(phone, key, kind, json_of(file))
}

fn hold_answer(
    phone: &mut Phone,
    key: &AccountKey,
    kind: Option<ResetKind>,
    answer: Value,
) -> Value {
    let account = key.clone();
    phone.event(Event::Held { account, kind });
    let [Order::UseReset { id, tap, .. }] = &phone.orders[..] else {
        panic!("{:?}", phone.orders);
    };
    let request = json!({"provider": tap.reset.provider, "account": tap.reset.account,
        "person_id": tap.reset.person, "kind": tap.reset.kind});
    let id = *id;
    let end = match answer.get("code").and_then(Value::as_str) {
        Some(code) => HoldEnd::Refused {
            code: code.into(),
            detail: answer.get("detail").map(|it| it.to_string().into_bytes()),
            message: answer
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_owned),
        },
        None => HoldEnd::Answer(serde_json::to_vec(&answer).expect("an answer")),
    };
    let open = OpenResets::default();
    phone.event(Event::HoldEnded { id, end, open });
    request
}

#[test]
fn recorded_v7_causes_only_add_words_to_the_page() {
    use std::fmt::Write as _;

    const SET: &str = "quota-wire-v7";
    fn remove_causes(value: &mut Value) {
        match value {
            Value::Object(object) => {
                object.remove("causes");
                object.values_mut().for_each(remove_causes);
            }
            Value::Array(values) => values.iter_mut().for_each(remove_causes),
            _ => {}
        }
    }
    fn words(out: &mut String, file: &str, trouble: phone_causes::Trouble) {
        use approval_words::text;
        writeln!(out, "{file}: {}", text(&trouble.says)).unwrap();
        for line in [trouble.short, trouble.help, trouble.reason, trouble.doubt]
            .into_iter()
            .flatten()
        {
            writeln!(out, "  {}", text(&line)).unwrap();
        }
        for quote in trouble.quotes {
            writeln!(out, "  \"{}\"", quote.text).unwrap();
        }
    }

    let mut pages = String::new();
    for line in text(&format!("{SET}/SHA256SUMS")).lines() {
        let (sum, file) = line.split_once("  ").unwrap();
        let path = format!("{SET}/{file}");
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(fs::read(folder().join(&path)).unwrap())
            ),
            sum,
            "{file}"
        );
        if !file.ends_with(".json") {
            continue;
        }
        let mut answer = json_of(&path);
        if let Some(body) = answer.get("body") {
            // The watch wakes a read; the sample's body is the entry in that read.
            answer = usage(std::slice::from_ref(body));
        }
        let mut stripped = answer.clone();
        remove_causes(&mut stripped);
        if file.starts_with("error-") || file == "nothing-to-reset.json" {
            let draw = |answer| {
                let (mut phone, key) = with_claude();
                hold_answer(&mut phone, &key, Some(ResetKind::Session), answer);
                phone.quotas.account().unwrap()
            };
            let mut shown = draw(answer);
            let row = &mut shown.resets.as_mut().unwrap().rows[0];
            let trouble = row.trouble.take().expect(file);
            if file == "error-reset_answer_missing.json" {
                assert!(!trouble.can_try_again && trouble.doubt.is_some());
            }
            words(&mut pages, file, trouble);
            assert_eq!(shown, draw(stripped), "{file}");
        } else {
            let mut shown = Phone::that_has_read(&[answer]).page();
            let mut count = 0;
            for row in shown.cards.iter_mut().flat_map(|card| &mut card.accounts) {
                if let Some(trouble) = row.trouble.take() {
                    words(&mut pages, file, trouble);
                    count += 1;
                }
            }
            assert_eq!(
                count,
                if file == "usage-get.json" { 2 } else { 1 },
                "{file}"
            );
            assert_eq!(shown, Phone::that_has_read(&[stripped]).page(), "{file}");
        }
    }
    assert_eq!(pages, include_str!("pages.txt"));
}

fn outcome(phone: &Phone, kind: Option<&ResetKind>) -> ResetOutcome {
    let resets = phone.quotas.account().and_then(|page| page.resets);
    let rows = resets.expect("something to say").rows;
    let row = rows.into_iter().find(|row| row.kind.as_ref() == kind);
    row.and_then(|row| row.outcome).expect("an outcome")
}

#[test]
fn each_answer_to_a_hold_for_claude_has_its_code() {
    let session = Some(ResetKind::Session);
    let until = phone_wire::read_moment("2099-01-01T05:00:00Z");
    let earlier = phone_wire::read_moment("2026-07-01T12:00:05Z").expect("a moment");
    let cases = [
        ("error-invalid_request", ResetOutcome::RequestRefused),
        (
            "error-provider_refused",
            ResetOutcome::ProviderRefused {
                why: ProviderRefusal::NotWithThisPlan,
                said: None,
                result: Some("ineligible".into()),
                reason: Some("tier".into()),
            },
        ),
        (
            "error-recently_reset",
            ResetOutcome::RecentlyReset {
                last_reset_at: None,
                cooldown_until: until,
                again_at: until,
            },
        ),
        (
            "success-replay",
            ResetOutcome::AnEarlierOne {
                redeemed_at: earlier,
            },
        ),
        ("success-reset", ResetOutcome::Reset),
    ];
    for (file, expected) in cases {
        let (mut phone, key) = with_claude();
        let file = format!("quota-phone-v3.1/{file}.json");
        let mut request = hold(&mut phone, &key, session.clone(), &file);
        assert_eq!(outcome(&phone, session.as_ref()), expected);

        let recorded = json_of("quota-phone-v3.1/use-saved-reset-request.json");
        request["request_id"] = recorded["params"]["request_id"].clone();
        request
            .as_object_mut()
            .expect("an object")
            .remove("person_id");
        assert_eq!(request, recorded["params"]);
        // After a use the button is gone, and after an earlier one the person can still use one.
        let page = phone.quotas.account().and_then(|page| page.resets);
        let button = &page.expect("resets").rows[0].button;
        assert_eq!(button.is_none(), expected == ResetOutcome::Reset, "{file}");
    }
}

#[test]
fn each_answer_to_a_hold_for_one_person_has_its_code() {
    for (file, expected) in [
        ("success-reset", ResetOutcome::Reset),
        ("success-replay", ResetOutcome::Reset),
        ("error-unknown_account", ResetOutcome::AccountGone),
    ] {
        let mut phone = Phone::that_has_read(&[json_of("quota-wire-v4/usage-get-seats.json")]);
        let key = phone.rows()[0].key.clone();
        phone.open(&key);
        let mut request = hold(
            &mut phone,
            &key,
            None,
            &format!("quota-wire-v4/{file}.json"),
        );
        assert_eq!(outcome(&phone, None), expected);
        let recorded = json_of("quota-wire-v4/use-saved-reset-request.json");
        request["request_id"] = recorded["params"]["request_id"].clone();
        request.as_object_mut().expect("an object").remove("kind");
        assert_eq!(
            request, recorded["params"],
            "the first one, and nobody else"
        );
    }
}

/// `person_required`: the computer knows the people by now, and the row on the page is one of nobody.
#[test]
fn a_row_of_nobody_makes_way_for_its_people() {
    let mut phone = Phone::that_has_read(&[json_of("quota-wire-v4/usage-get-merged.json")]);
    let key = phone.rows()[0].key.clone();
    phone.open(&key);
    hold(
        &mut phone,
        &key,
        None,
        "quota-wire-v4/error-person_required.json",
    );
    let read = phone.read();
    let page = phone.quotas.account().expect("it's still open");
    assert_eq!(page.standing, phone_quotas::Standing::ChooseAgain);
    assert_eq!(outcome(&phone, None), ResetOutcome::PersonNeeded);
    assert_eq!(page.resets.expect("the outcome").rows[0].button, None);

    phone.answers(read, &json_of("quota-wire-v4/usage-get-seats.json"));
    assert_eq!(phone.rows().len(), 2);
    let page = phone.quotas.account().expect("it's still open");
    assert_eq!(page.standing, phone_quotas::Standing::ChooseAgain);
    phone.event(Event::Held {
        account: key,
        kind: None,
    });
    assert_eq!(phone.orders, [], "it names nobody");
}

#[test]
fn people_with_the_same_name_are_told_apart() {
    let mut seats = json_of("quota-wire-v4/usage-get-seats.json");
    for (at, name) in ["Ada@example.com ", "ada@example.com"]
        .into_iter()
        .enumerate()
    {
        seats["result"][at]["accountInfo"]["email"] = name.into();
    }
    let mut third = json_of("quota-wire-v4/usage-get-merged.json")["result"][0].take();
    third["accountInfo"]["email"] = "ada@example.com".into();
    seats["result"].as_array_mut().expect("a list").push(third);
    let phone = Phone::that_has_read(&[seats]);
    let people: Vec<_> = phone.rows().into_iter().map(|row| row.person).collect();
    let known = |id: &str| Some(Person::Known(id.into()));
    assert_eq!(
        people,
        [
            known("person-synthetic-first"),
            known("person-synthetic-second"),
            Some(Person::NotKnown)
        ]
    );
}
