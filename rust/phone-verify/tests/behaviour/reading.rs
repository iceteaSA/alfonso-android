//! Notices as no sound computer writes them.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use phone_approval::{Paragraph, Part};
use phone_verify::{Approve, Asks, Body, Decline, Event, Scope, Sheet, Touch};
use sentences::{Language, text};
use serde_json::{Value, json};

use crate::support::{
    Phone, any, document, head_of, hex, id, plain, review, review_of, studio, with_head,
};

fn shown(notice: &Value) -> Sheet {
    let mut phone = Phone::ready();
    phone.hears(&studio(), notice);
    phone.sheet()
}

#[track_caller]
fn is_only_declined(notice: &Value, why: &str) {
    let sheet = shown(notice);
    assert_eq!(sheet.asks, Asks::CannotBeShown, "{why}");
    assert_eq!(
        (sheet.approve, sheet.decline),
        (Approve::Not, Decline::Works),
        "{why}"
    );
}

#[track_caller]
fn is_readable(notice: &Value) {
    assert_ne!(shown(notice).asks, Asks::CannotBeShown, "{notice}");
}

fn made_up_presence_words_notice() -> Value {
    // The question and phrase code are from the shared Callosum English catalog.
    let mut notice = plain(
        &studio(),
        &id(1),
        "Use the permissions for all your computers again?",
    );
    notice["asked_by"] = "Connected Devices".into();
    notice["words"] = json!({"module": "callosum", "code": "use_permissions_again"});
    notice
}

#[test]
fn display_words_follow_the_language_but_the_same_original_summary_is_signed_byte_for_byte() {
    let notice = made_up_presence_words_notice();
    let mut phone = Phone::new();
    phone.connects(&studio(), &["presence-words-v1"]);
    phone.hears(&studio(), &notice);
    let open = phone.sheet();
    for (language, expected) in [
        (
            Language::German,
            "Die Berechtigungen für alle deine Computer wieder nutzen?",
        ),
        (
            Language::French,
            "Utiliser à nouveau les autorisations pour tous vos ordinateurs ?",
        ),
    ] {
        let shown = phone
            .verify
            .sheet_with_words(language, |_| Some("Studio"))
            .unwrap();
        assert_eq!(shown.id, open.id);
        assert_eq!(shown.works_from, open.works_from);
        let Asks::Words(paragraphs) = shown.asks else {
            panic!("the question should be shown in {language:?}");
        };
        assert_eq!(text(&paragraphs[0].lines[0]), expected);
    }

    let mut as_written = notice.clone();
    as_written.as_object_mut().unwrap().remove("words");
    let mut old = Phone::ready();
    old.hears(&studio(), &as_written);
    old.touches(Touch::Approve);
    phone.touches(Touch::Approve);
    let signed = phone.is_to_sign().bytes;
    assert_eq!(signed, old.is_to_sign().bytes);
    let signed: Value = serde_json::from_slice(&signed).unwrap();
    let original = notice["summary"].as_str().unwrap();
    assert_eq!(
        signed["summary_sha256"],
        format!("sha256:{}", hex(original.as_bytes()))
    );
}

#[test]
fn untrusted_words_leave_the_original_question_as_written() {
    for words in [
        Value::Null,
        json!({"module": "callosum", "code": "from_next_year"}),
        json!({"module": "callosum", "code": "computer_removed"}),
    ] {
        let mut notice = made_up_presence_words_notice();
        notice["words"] = words;
        let mut phone = Phone::ready();
        phone.hears(&studio(), &notice);
        assert_eq!(
            phone.verify.sheet_with_words(Language::German, |_| None),
            Some(phone.sheet())
        );
        assert_eq!(phone.sheet().approve, Approve::Works);
    }
    let mut notice = made_up_presence_words_notice();
    let another = "Do not use the permissions for all your computers again?";
    notice["summary"] = another.into();
    notice["summary_sha256"] = format!("sha256:{}", hex(another.as_bytes())).into();
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    assert_eq!(
        phone.verify.sheet_with_words(Language::German, |_| None),
        Some(phone.sheet())
    );
    assert_eq!(phone.sheet().approve, Approve::Works);
}

#[test]
fn a_text_is_shown_word_for_word_with_codes_for_what_cannot_be_seen() {
    let sheet = shown(&plain(
        &studio(),
        &id(1),
        "**Delete** \u{202e}key\n[all](x)",
    ));
    let words = |text: &str| Part::Words(text.to_owned());
    let Asks::Text(text) = sheet.asks else {
        panic!("a text")
    };
    let first = vec![
        words("**Delete** "),
        Part::Code("\\u202e".to_owned()),
        words("key"),
    ];
    let expected = [
        Paragraph { parts: first },
        Paragraph {
            parts: vec![words("[all](x)")],
        },
    ];
    assert!(*text == expected);
    assert_eq!(sheet.approve, Approve::Works);

    let mut notice = plain(&studio(), &id(1), "Turn on Sleep");
    notice["asked_by"] = "Agents\nand\u{200b} Projects".into();
    assert_eq!(
        shown(&notice).asked_by.as_deref(),
        Some("Agents and\\u200b Projects")
    );
}

#[test]
fn what_names_no_request_is_only_counted() {
    let mut phone = Phone::ready();
    let number = phone.watch(&studio());
    let sound = plain(&studio(), &id(1), "Turn on Sleep").to_string();
    let twice = sound.replacen('{', &format!(r#"{{"request_id":"{}","#, id(2)), 1);
    let bodies = [
        "",
        "{",
        "[]",
        "7",
        "{}",
        r#"{"replayed":false}"#,
        r#"{"request_id":"12"}"#,
        r#"{"request_id":null,"ended":"answered"}"#,
        r#"{"request_id":"0000000000000000000000000000000G"}"#,
        &twice,
    ];
    for body in bodies {
        phone.does(Event::Notice(
            studio(),
            number,
            Body(body.as_bytes().to_vec()),
        ));
        assert!(phone.verify.sheet().is_none(), "{body}");
    }
    assert_eq!(phone.verify.unreadable(), bodies.len() as u64);
}

#[test]
fn a_request_that_lacks_something_can_be_declined() {
    for name in [
        "asked_by",
        "summary",
        "summary_sha256",
        "expires_at_ms",
        "computer",
        "device_fingerprint",
        "pairing_id",
    ] {
        let mut notice = plain(&studio(), &id(1), "Turn on Sleep");
        notice[name] = Value::Null;
        is_only_declined(&notice, name);
        notice.as_object_mut().unwrap().remove(name);
        is_only_declined(&notice, name);
    }
    for time in [
        json!("1800000290000"),
        json!(-1),
        json!(1.5),
        json!(9_007_199_254_740_992_u64),
    ] {
        let mut notice = plain(&studio(), &id(1), "Turn on Sleep");
        notice["expires_at_ms"] = time;
        is_only_declined(&notice, "the time");
    }
    is_only_declined(&plain(&studio(), &id(1), " \n\t"), "nothing to see");
}

#[test]
fn a_request_that_is_half_for_all_devices_counts_as_one_for_all() {
    let sound = any(&studio(), &id(1), "Delete a key");
    is_readable(&sound);
    for (name, value) in [
        ("any_device", Value::Null),
        ("any_device", json!(false)),
        ("any_device", json!("true")),
        ("computer_name", Value::Null),
        ("computer_name", json!(" ")),
    ] {
        let mut notice = sound.clone();
        notice[name] = value;
        is_only_declined(&notice, name);
        assert_eq!(shown(&notice).scope, Scope::AllDevices);
        notice.as_object_mut().unwrap().remove(name);
        is_only_declined(&notice, name);
        assert_eq!(shown(&notice).scope, Scope::AllDevices);
    }
    // Older computers send no reference, and a wrong one only can't be found by an alert.
    let mut notice = sound.clone();
    notice["request_ref"] = "short".into();
    is_readable(&notice);
    notice.as_object_mut().unwrap().remove("request_ref");
    is_readable(&notice);
}

#[test]
fn a_review_says_the_same_as_its_notice() {
    for scope in ["any", "device"] {
        is_readable(&review(&studio(), &id(1), scope, "Change the lamp"));
    }
    // Something else in the notice, or in the head that would be signed.
    for (name, value) in [
        ("computer_name", json!("Another computer")),
        ("asked_by", json!("Another module")),
        ("opened_by", json!("Another app")),
        ("expires_at_ms", json!(1_800_000_290_001_u64)),
        ("summary", json!("Change the door")),
    ] {
        let sound = review(&studio(), &id(1), "any", "Change the lamp");
        let mut notice = sound.clone();
        notice[name] = value.clone();
        is_only_declined(&notice, name);
        let mut head = head_of(&sound);
        head[name] = value;
        is_only_declined(&with_head(sound, &head), name);
    }
    let sound = review(&studio(), &id(1), "any", "Change the lamp");
    let mut head = head_of(&sound);
    head["request_id"] = id(2).into();
    is_only_declined(&with_head(sound.clone(), &head), "request_id");
    let mut head = head_of(&sound);
    head["review"]["title"] = "Change the door".into();
    is_only_declined(&with_head(sound, &head), "the title of the document");
}

#[test]
fn the_scope_of_a_review_has_to_be_certain() {
    let device = review(&studio(), &id(1), "device", "Change the lamp");
    let any = review(&studio(), &id(1), "any", "Change the lamp");
    for (notice, name, value, scope) in [
        (&any, "scope", json!("device"), Scope::AllDevices),
        (&any, "scope", json!("some"), Scope::AllDevices),
        (&any, "any_device", json!(false), Scope::AllDevices),
        (&device, "any_device", json!(true), Scope::AllDevices),
        (
            &device,
            "request_ref",
            json!("0".repeat(32)),
            Scope::AllDevices,
        ),
        (&device, "scope", json!("some"), Scope::ThisDevice),
        (&device, "scope", json!("any"), Scope::AllDevices),
        (&any, "remaining_ms", Value::Null, Scope::AllDevices),
        (&any, "remaining_ms", json!(-1), Scope::AllDevices),
    ] {
        let mut notice = notice.clone();
        notice[name] = value;
        is_only_declined(&notice, name);
        assert_eq!(shown(&notice).scope, scope, "{name}");
    }
}

/// A review whose bytes are these.
fn with_bytes(bytes: &[u8]) -> Value {
    let mut notice = review(&studio(), &id(1), "any", "Change the lamp");
    notice["review"] = URL_SAFE_NO_PAD.encode(bytes).into();
    notice["review_digest"] = hex(bytes).into();
    notice
}

#[test]
fn a_review_has_exactly_the_bytes_that_are_shown() {
    let sound = review(&studio(), &id(1), "any", "Change the lamp");
    let bytes = URL_SAFE_NO_PAD
        .decode(sound["review"].as_str().unwrap())
        .unwrap();
    assert_eq!(with_bytes(&bytes), sound);
    let text = String::from_utf8(bytes.clone()).unwrap();
    for (other, why) in [
        (format!(" {text}"), "a blank"),
        (format!("{text}\n"), "a line break"),
        (
            text.replacen(r#""summary""#, r#""opened_by":"Example App","summary""#, 1),
            "twice",
        ),
        (
            text.replacen("Lamp", "\\u004camp", 1),
            "another form of a letter",
        ),
        (
            text.replacen(r#"operator-review/v1"#, "operator-review/v2", 1),
            "a newer version",
        ),
        (
            text.replacen(r#"canonical/v1"#, "canonical/v2", 1),
            "a newer version of the head",
        ),
        ("{}".to_owned(), "nothing"),
        ("no JSON".to_owned(), "no JSON"),
    ] {
        assert_ne!(other, text, "{why}");
        is_only_declined(&with_bytes(other.as_bytes()), why);
    }
    let encoded = sound["review"].as_str().unwrap();
    let mut notice = sound.clone();
    let padded = format!("{encoded}{}", "=".repeat((4 - encoded.len() % 4) % 4 + 4));
    notice["review"] = padded.into();
    is_only_declined(&notice, "padding");
    let mut notice = sound.clone();
    notice["review_digest"] = sound["review_digest"]
        .as_str()
        .unwrap()
        .to_uppercase()
        .into();
    is_only_declined(&notice, "a digest in capitals");
    let mut notice = sound;
    notice["review_digest"] = "0".repeat(64).into();
    is_only_declined(&notice, "another digest");
}

fn with_document(change: impl FnOnce(&mut Value)) -> Value {
    let mut document = document("Change the lamp");
    change(&mut document);
    review_of(&studio(), &id(1), "any", document)
}

#[test]
fn a_review_that_isnt_wholly_shown_is_only_declined() {
    is_readable(&with_document(|_| ()));
    is_readable(&with_document(|it| {
        it["sections"][0]["entries"] = json!([])
    }));
    is_readable(&with_document(|it| {
        it["sections"][0]["entries"][0]["label"] = "❤\u{fe0f} Zoë".into();
    }));
    let entry = |it: &mut Value, value: Value| it["sections"][0]["entries"][0]["detail"] = value;
    for text in [
        "",
        " blank",
        "blank ",
        "two\nlines",
        "a\ttab",
        "turned \u{202e}round",
        "no\u{200b}width",
        "\u{3164}",
        "\u{0}",
    ] {
        is_only_declined(&with_document(|it| entry(it, text.into())), text);
        is_only_declined(
            &with_document(|it| it["sections"][0]["heading"] = text.into()),
            text,
        );
        is_only_declined(&with_document(|it| it["title"] = text.into()), text);
    }
    is_only_declined(&with_document(|it| entry(it, Value::Null)), "null");
    is_only_declined(
        &with_document(|it| it["sections"] = json!([])),
        "no sections",
    );
    is_only_declined(
        &with_document(|it| it["note"] = "x".into()),
        "an unknown member",
    );
    is_only_declined(
        &with_document(|it| it["sections"][0]["entries"][0]["note"] = "x".into()),
        "an unknown member of an entry",
    );
    let sound = review(&studio(), &id(1), "any", "Change the lamp");
    let mut head = head_of(&sound);
    head["note"] = "x".into();
    is_only_declined(&with_head(sound, &head), "an unknown member of the head");
}

#[test]
fn a_review_is_only_so_large() {
    let sized =
        |text: String| with_document(|it| it["sections"][0]["entries"][0]["detail"] = text.into());
    is_readable(&sized("x".repeat(1_024)));
    is_only_declined(&sized("x".repeat(1_025)), "an entry");
    is_readable(&with_document(|it| {
        it["sections"][0]["heading"] = "é".repeat(200).into()
    }));
    is_only_declined(
        &with_document(|it| it["sections"][0]["heading"] = "é".repeat(201).into()),
        "a heading",
    );

    let section =
        |count: usize| json!({"heading": "Part", "entries": vec![json!({"label": "x"}); count]});
    is_readable(&with_document(|it| {
        it["sections"] = vec![section(1); 64].into()
    }));
    is_only_declined(
        &with_document(|it| it["sections"] = vec![section(1); 65].into()),
        "sections",
    );
    is_readable(&with_document(|it| {
        it["sections"] = vec![section(1_000)].into()
    }));
    is_only_declined(
        &with_document(|it| it["sections"] = vec![section(1_001)].into()),
        "entries",
    );
    is_readable(&with_document(|it| {
        it["sections"] = vec![section(512); 8].into()
    }));
    is_only_declined(
        &with_document(|it| it["sections"] = vec![section(513); 8].into()),
        "all entries",
    );

    // Filled up to exactly the largest size, and one byte more.
    let filled = |size: usize| {
        let full =
            |length: usize| json!({"label": "x".repeat(1_024), "detail": "x".repeat(length)});
        let of = |last: usize| {
            let mut entries = vec![full(1_024); 30];
            entries.push(full(1_024));
            entries.push(json!({"label": "x".repeat(last)}));
            with_document(|it| it["sections"][0]["entries"] = entries.into())
        };
        let length = |notice: &Value| notice["review"].as_str().unwrap().len() * 3 / 4;
        let missing = size - length(&of(1));
        assert!(missing < 1_024, "{missing}");
        let notice = of(1 + missing);
        assert_eq!(length(&notice), size);
        notice
    };
    is_readable(&filled(65_536));
    is_only_declined(&filled(65_537), "the whole");
}

/// The text that is held is never in a text for the record.
#[test]
fn no_word_of_a_request_gets_into_a_record() {
    let mut phone = Phone::ready();
    let notice = review(&studio(), &id(1), "any", "Change the lamp");
    let body = Body(notice.to_string().into_bytes());
    let event = Event::Notice(studio(), 1, body);
    assert!(!format!("{event:?}").contains("lamp"));
    phone.hears(&studio(), &notice);
    let sheet = phone.sheet();
    assert!(!format!("{sheet:?}").contains("lamp"));
    phone.does(Event::WasRead(sheet.id));
    phone.approves();
    let actions = format!("{:?}", phone.actions);
    assert!(
        !actions.contains("signature") && !actions.contains("statement"),
        "{actions}"
    );
}
