//! What a row and the page of one answer make of an entry.

use crate::support::*;

fn row(entry: Value) -> Row {
    (*only(entry).page().rows[0]).clone()
}

fn answer(entry: Value) -> Answer {
    let mut phone = only(entry);
    let key = phone.page().rows[0].key.clone();
    assert!(phone.history.open_answer(&key));
    phone.history.answer().expect("it's open")
}

fn line(text: &str) -> Option<CardText> {
    Some(CardText {
        text: text.into(),
        at: phone_approval::At::AsWritten,
    })
}

fn named(id: &str, name: Option<&str>) -> Named {
    Named {
        id: id.into(),
        name: name.map(Into::into),
    }
}

#[test]
fn a_row_says_who_asked_for_what_and_who_answered_where() {
    let one = row(entry("0-0", NOON));
    assert_eq!(one.at, NOON);
    assert_eq!(one.who, Who::Fonso(named("cedar", Some("Cedar"))));
    assert_eq!(one.what, What::Request(Kind::SandboxEscape));
    assert_eq!(one.asked, line("Run command 0-0"));
    let given = Given {
        effect: Effect::Allowed,
        answer: line("Allowed once"),
    };
    assert_eq!((one.given, one.by), (given, By::You(Device::ThisPhone)));
}

#[test]
fn a_device_is_called_as_its_computer_calls_it() {
    let by = |by: Value| row(with(entry("0-0", NOON), json!({"answeredBy": by}))).by;
    let person = |more: Value| by(with(json!({"kind": "person"}), more));
    let other = |name: &str, kind| {
        let name = name.into();
        By::You(Device::Other { name, kind })
    };
    let tablet = json!({"device": "t", "deviceName": "Tablet"});
    assert_eq!(
        person(tablet.clone()),
        other("Tablet", DeviceKind::NotKnown)
    );
    for (word, kind) in [
        (json!("computer"), DeviceKind::Computer),
        (json!("phone"), DeviceKind::Phone),
        (json!("fridge"), DeviceKind::NotKnown),
        (json!(1), DeviceKind::NotKnown),
    ] {
        let by = person(with(tablet.clone(), json!({"deviceKind": word})));
        assert_eq!(by, other("Tablet", kind));
    }
    let own = json!({"device": "phone-1", "deviceName": "An old name", "deviceRemoved": true});
    assert_eq!(person(own), By::You(Device::ThisPhone));
    let gone = person(json!({"device": "t", "deviceRemoved": true}));
    let (name, kind) = (None, DeviceKind::NotKnown);
    assert_eq!(gone, By::You(Device::NoLongerPaired { name, kind }));
    // A name that is missing says nothing about the pairing.
    assert_eq!(person(json!({"device": "t"})), By::You(Device::NotKnown));
    assert_eq!(person(json!({})), By::You(Device::NotKnown));
    let at_the_computer = person(json!({"surface": "operator_app"}));
    assert_eq!(at_the_computer, By::You(Device::AlfonsoOn("studio".into())));

    let fonso = by(json!({"kind": "fonso", "agentId": "marble"}));
    assert_eq!(fonso, By::Fonso(named("marble", Some("Marble"))));
    // Nothing that isn't understood becomes the person.
    for other in [
        json!({"kind": "rule"}),
        json!({"kind": "fonso"}),
        json!({"device": "phone-1"}),
        json!("person"),
        Value::Null,
    ] {
        assert_eq!(by(other.clone()), By::NotKnown, "{other}");
    }

    // While the phone doesn't know its own id, it's called like any other device.
    let mut phone = only(entry("0-0", NOON));
    phone.history.set_own_device(None);
    assert_eq!(
        phone.page().rows[0].by,
        other("Zoe’s phone", DeviceKind::NotKnown)
    );
}

#[test]
fn a_fonso_has_the_name_that_the_phone_knows() {
    let who = |subject: Value, names: Value| {
        let body = json!({
            "entries": [with(entry("0-0", NOON), json!({"subject": subject}))],
            "names": names, "servedAtMs": NOON,
        });
        answered(body).page().rows[0].who.clone()
    };
    let cedar = json!({"agentId": "cedar", "label": "Old name"});
    let of_the_phone = Who::Fonso(named("cedar", Some("Cedar")));
    assert_eq!(who(cedar, json!({"cedar": "Another"})), of_the_phone);
    let ash = json!({"agentId": "ash", "label": "Ash of old"});
    let of_the_answer = Who::Fonso(named("ash", Some("Ash")));
    assert_eq!(who(ash.clone(), json!({"ash": "Ash"})), of_the_answer);
    assert_eq!(
        who(ash, json!({})),
        Who::Fonso(named("ash", Some("Ash of old")))
    );
    // An id is never a name.
    let unknown = json!({"agentId": "ash", "label": "ash"});
    assert_eq!(
        who(unknown, json!({"ash": "ash"})),
        Who::Fonso(named("ash", None))
    );

    let worker = json!({"agentId": "cedar", "viaWorker": true, "workerTitle": "Repair the import"});
    let of = named("cedar", Some("Cedar"));
    let title = line("Repair the import");
    assert_eq!(who(worker, json!({})), Who::Worker { of, title });
    let quick = json!({"agentId": "", "headAgentId": "", "label": "Quick session"});
    assert_eq!(
        who(quick, json!({})),
        Who::Other(line("Quick session").unwrap())
    );
    assert_eq!(
        who(json!({"label": "reserved:aft"}), json!({})),
        Who::NotNamed
    );
    assert_eq!(who(Value::Null, json!({})), Who::NotNamed);

    // The name changes while the page is open.
    let mut phone = only(entry("0-0", NOON));
    phone
        .history
        .set_fonsos(vec![fonso("cedar", "Cedar the Second")]);
    let new = Who::Fonso(named("cedar", Some("Cedar the Second")));
    assert_eq!(phone.page().rows[0].who, new);
}

#[test]
fn an_answer_that_is_not_understood_is_never_a_yes() {
    let effect = |more: Value| row(with(entry("0-0", NOON), more)).given.effect;
    let choice = |effect: Value| json!({"choice": {"id": "a", "answer": "Yes", "effect": effect}});
    assert_eq!(effect(choice(json!("decline"))), Effect::NotAllowed);
    for other in [json!("escalate"), json!("GRANT"), json!(true), Value::Null] {
        assert_eq!(effect(choice(other)), Effect::NotKnown);
    }
    assert_eq!(effect(json!({"choice": null})), Effect::NotKnown);

    let given = |effect: &str| {
        row(with(
            entry("0-0", NOON),
            json!({"kind": "permission_given", "choice": {"answer": "Always allowed", "effect": effect}}),
        ))
    };
    assert_eq!(given("grant").what, What::PermissionGiven);
    assert_eq!(given("grant").given.effect, Effect::Allowed);
    assert_eq!(given("of tomorrow").given.effect, Effect::NotKnown);

    let removed = row(with(
        entry("0-0", NOON),
        json!({
            "kind": "permission_removed", "choice": {"answer": "Removed", "effect": "remove"},
            "summary": "Email anna@example.com",
        }),
    ));
    assert_eq!(removed.what, What::PermissionRemoved);
    assert_eq!(
        (removed.given.effect, removed.given.answer),
        (Effect::Removed, line("Removed"))
    );

    // A computer that says what it was: a permission is revoked, and a "Don't allow" is removed.
    for (was, effect) in [
        ("allow", Effect::Revoked),
        ("deny", Effect::Removed),
        ("of tomorrow", Effect::Removed),
    ] {
        let entry = with(
            entry("0-0", NOON),
            json!({"kind": "permission_removed", "choice": {"effect": "remove"}, "was": was}),
        );
        assert_eq!(row(entry).given.effect, effect, "{was}");
    }
}

#[test]
fn an_entry_of_an_unknown_kind_keeps_its_words() {
    let later = with(
        entry("0-0", NOON),
        json!({"kind": "tea_ceremony", "summary": "Pour the tea"}),
    );
    let shown = row(later.clone());
    assert_eq!(
        shown.what,
        What::Request(Kind::Other("tea_ceremony".into()))
    );
    assert_eq!(shown.asked, line("Pour the tea"));
    let no_summary = with(later, json!({"summary": null, "title": "Tea"}));
    assert_eq!(row(no_summary).asked, line("Tea"));
}

#[test]
fn one_answer_is_there_in_full() {
    let command =
        "for one in *; do\n  echo \"$one\"\tand more\ndone".to_owned() + &" x".repeat(5_000);
    let full = with(
        entry("0-0", NOON),
        json!({
            "title": "Run outside the sandbox", "prompt": "May I run this?\n\nIt tidies the garden.",
            "target": {"kind": "app", "label": "Terminal"},
            "facts": [{"label": "Folder", "value": "/Users/zoe/garden"}],
            "details": [{"label": "Command", "value": command, "code": true}],
            "refused": [{"label": "Command", "value": "rm -r /"}],
            "answeredBy": {"kind": "person", "device": "phone-1", "verified": true},
            "something_new": {"a": 1},
        }),
    );
    let shown = answer(full);
    assert_eq!(shown.computer.name.as_ref(), "studio");
    assert_eq!(shown.title, line("Run outside the sandbox"));
    assert_eq!(
        text(&shown.prompt),
        "May I run this?\n\nIt tidies the garden."
    );
    let target = shown.target.unwrap();
    assert_eq!((target.label.text.as_str(), target.id), ("Terminal", None));
    let detail = |all: &[Detail]| {
        assert_eq!(all.len(), 1);
        (
            all[0].label.clone().unwrap().text,
            text(&all[0].text),
            all[0].is_command,
        )
    };
    let folder = ("Folder".to_owned(), "/Users/zoe/garden".to_owned(), false);
    assert_eq!(detail(&shown.facts), folder);
    assert_eq!(
        detail(&shown.details),
        ("Command".to_owned(), command, true)
    );
    assert_eq!(detail(&shown.refused).1, "rm -r /");
    assert!(shown.is_verified && !shown.is_shortened && !shown.is_incomplete);
    assert_eq!(shown.permissions_of, []);

    // Neither the kind nor a label makes a command. A mark that can't be read costs no text.
    for code in [json!(false), json!("yes"), Value::Null] {
        let line = json!({"label": "Command", "value": "x", "code": code});
        let plain = answer(with(entry("0-0", NOON), json!({"details": [line]})));
        assert_eq!(text(&plain.details[0].text), "x");
        assert!(!plain.details[0].is_command && !plain.is_verified && !plain.is_incomplete);
    }
}

#[test]
fn the_way_to_the_permissions_is_only_there_after_an_answer_that_lasts() {
    let leads = |standing: Value, more: Value| {
        let choice = json!({"answer": "Allowed in part", "effect": "grant", "standing": standing});
        let lasting = with(entry("0-0", NOON), json!({"choice": choice}));
        answer(with(lasting, more)).permissions_of
    };
    let cedar = [named("cedar", Some("Cedar"))];
    assert_eq!(leads(json!(true), json!({})), cedar);
    let worker = json!({"subject": {"agentId": "cedar", "viaWorker": true}});
    assert_eq!(leads(json!(true), worker), cedar);
    for other in [json!(false), json!("true"), Value::Null] {
        assert_eq!(leads(other, json!({})), []);
    }
    let nobody = json!({"subject": {"label": "Quick session", "quickSession": true}});
    assert_eq!(leads(json!(true), nobody), []);
    // The one that asked comes first, and nobody twice.
    let marble = named("marble", Some("Marble"));
    let both = json!({"about": ["marble", "cedar", "marble"]});
    assert_eq!(
        leads(json!(true), both.clone()),
        [cedar[0].clone(), marble.clone()]
    );
    let vault = with(
        both.clone(),
        json!({"subject": {"label": "Credential Vault"}}),
    );
    assert_eq!(leads(json!(true), vault), [marble, cedar[0].clone()]);
    assert_eq!(leads(Value::Null, both), []);
}

#[test]
fn a_row_says_for_whom_a_service_has_asked() {
    let vault =
        json!({"subject": {"label": "Credential Vault"}, "about": ["marble", "nobody", ""]});
    let one = row(with(entry("0-0", NOON), vault.clone()));
    assert_eq!(one.who, Who::Other(line("Credential Vault").unwrap()));
    let marble = named("marble", Some("Marble"));
    assert_eq!(one.for_whom, [marble, named("nobody", None)]);
    let shown = answer(with(entry("0-0", NOON), vault));
    assert_eq!((shown.for_whom, shown.is_incomplete), (one.for_whom, true));
    // Who asked for itself isn't named a second time.
    let own = row(with(entry("0-0", NOON), json!({"about": ["cedar"]})));
    assert_eq!(own.for_whom, []);
}

/// "Allow once" stands on a button, and an id is for the computer. Neither says what became of it.
#[test]
fn an_answer_without_its_finished_word_has_none() {
    let choice = json!({"id": "allow_once", "label": "Allow once", "effect": "grant"});
    let given = row(with(entry("0-0", NOON), json!({"choice": choice}))).given;
    assert_eq!((given.effect, given.answer), (Effect::Allowed, None));
}

#[test]
fn signs_that_nobody_sees_are_codes() {
    let hidden = with(
        entry("0-0", NOON),
        json!({
            "summary": "Run\u{202e}\nthis", "title": "A\u{200b}B",
            "details": [{"label": "Com\u{202e}mand", "value": "ls\u{202e}x\n\u{200b}"}],
            "choice": {"answer": "Allowed\u{202e}", "effect": "grant"},
        }),
    );
    assert_eq!(row(hidden.clone()).asked, line("Run\\u202e this"));
    let shown = answer(hidden);
    assert_eq!(shown.title, line("A\\u200bB"));
    assert_eq!(shown.given.answer, line("Allowed\\u202e"));
    assert_eq!(shown.details[0].label, line("Com\\u202emand"));
    assert_eq!(text(&shown.details[0].text), "ls<\\u202e>x\n<\\u200b>");
}

#[test]
fn a_summary_that_is_too_long_is_cut_where_one_sees_it() {
    let long = row(with(
        entry("0-0", NOON),
        json!({"summary": "x".repeat(1_000)}),
    ));
    let shown = long.asked.unwrap().text;
    assert_eq!(shown.chars().count(), 301);
    assert!(shown.ends_with('…'));
}

#[test]
fn a_broken_part_of_an_entry_costs_only_itself() {
    let broken = with(
        entry("0-0", NOON),
        json!({
            "prompt": 5, "facts": "none", "target": {"kind": "app"},
            "details": [{"label": "One", "value": "1"}, {"label": "Two"}, 3],
            "choice": {"answer": ["Allowed"], "effect": "grant"},
        }),
    );
    let shown = answer(broken);
    assert!(shown.is_incomplete);
    assert_eq!(
        (shown.details.len(), shown.facts.len(), shown.prompt.len()),
        (1, 0, 0)
    );
    assert_eq!(
        (shown.given.effect, shown.given.answer),
        (Effect::Allowed, None)
    );
}

#[test]
fn an_entry_without_a_place_is_counted_once() {
    let bad = [
        json!({"id": "a"}),
        json!({"id": "", "answeredAtMs": 1}),
        json!(7),
    ];
    let body = json!({
        "entries": [entry("0-1", NOON + 1), bad[0], bad[1], bad[2], entry("0-0", NOON)],
        "servedAtMs": NOON,
    });
    let mut phone = answered(body.clone());
    assert_eq!(phone.ids(), ["0-1", "0-0"]);
    assert_eq!(phone.named(), [(0, Missing::Entries(3))]);
    phone.history.refresh(0);
    let ask = phone.asks().remove(0);
    phone.hears(&ask, &body);
    assert_eq!(phone.named(), [(0, Missing::Entries(3))]);
}

/// What isn't the list that was asked for is no list, and the computer is named.
#[test]
fn an_answer_that_cannot_be_read_is_not_an_empty_one() {
    let bodies = [
        "",
        "{",
        "[]",
        "{}",
        r#"{"entries": {}}"#,
        r#"{"entries": [], "next_before": 5}"#,
        r#"{"entries": [], "next_before": ""}"#,
        r#"{"result": []}"#,
        r#"{"entries": [{"id": "a", "answeredAtMs": 1}, {"id": "b", "answeredAtMs": 2}]}"#,
    ];
    for body in bodies {
        let mut phone = Phone::opened(1);
        let ask = phone.asks().remove(0);
        let came = Came::Answer(body.as_bytes());
        let unexpected = phone.history.heard(ask.id, came, 0);
        assert!(unexpected.is_some(), "{body}");
        assert_eq!(phone.named(), [(0, Missing::Unreadable)], "{body}");
        assert_eq!(phone.page().empty, None, "{body}");
    }
    let mut phone = Phone::opened(1);
    let ask = phone.asks().remove(0);
    let came =
        Came::Answer(br#"{"result": {"entries": [], "next_before": null, "servedAtMs": 1}}"#);
    assert_eq!(phone.history.heard(ask.id, came, 0), None);
    assert_eq!(phone.page().empty, Some(Empty::NothingYet));
}

#[test]
fn a_computer_that_refuses_is_named_with_its_code() {
    for (code, expected) in [("not_for_you", Some("not_for_you")), ("Zoe’s secret", None)] {
        let mut phone = Phone::opened(1);
        let ask = phone.asks().remove(0);
        assert_eq!(phone.history.heard(ask.id, Came::Refused(code), 0), None);
        let code = expected.map(Into::into);
        assert_eq!(phone.named(), [(0, Missing::Refused { code })]);
        assert_eq!(phone.page().empty, None);
    }
}

#[test]
fn an_older_part_has_to_be_older() {
    let mut phone = answered(json!({
        "entries": [entry("0-1", NOON)], "next_before": "a", "servedAtMs": NOON,
    }));
    phone.history.more(0);
    let ask = phone.asks().remove(0);
    let body = json!({"entries": [entry("0-0", NOON + 1)], "servedAtMs": NOON}).to_string();
    let came = Came::Answer(body.as_bytes());
    assert!(phone.history.heard(ask.id, came, 0).is_some());
    assert_eq!(phone.ids(), ["0-1"]);
    assert_eq!(phone.named(), [(0, Missing::Unreadable)]);
}

#[test]
fn the_calls_are_a_question_and_a_change() {
    use phone_wire::{
        operations::{Kind, kind_of},
        services::CINGULATE,
    };
    assert_eq!(kind_of(CINGULATE, HISTORY), Some(Kind::Question));
    assert_eq!(kind_of(CINGULATE, DELETE), Some(Kind::Change));
}
