//! Every sample that Connected Devices has recorded, through the crate's own entrance.
//!
//! The phone gets the notice as it was recorded, says yes, and is given the signature that was recorded. Then its answer has to be
//! the recorded one, letter by letter.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use phone_approval::phone_signed::PublicKey;
use phone_approval::{Now, SignEnd};
use phone_verify::{Approve, Asks, Body, Event, Said, Scope, Touch};
use sentences::Language;
use serde_json::{Value, json};

use crate::support::{Phone, hex, refused, signs, taken};

pub fn folder(name: &str) -> Value {
    let path = format!("{}/fixtures/{name}/cases.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_slice(&std::fs::read(path).expect("the samples")).expect("JSON")
}

pub fn facts_in(notice: &Value) -> [String; 3] {
    ["computer", "device_fingerprint", "pairing_id"]
        .map(|name| notice[name].as_str().expect("a fact").to_owned())
}

pub fn public(file: &Value, name: &str) -> PublicKey {
    let digits = file[name].as_str().expect("a key").as_bytes();
    let digit = |digit: u8| char::from(digit).to_digit(16).expect("hex") as u8;
    let bytes: Vec<u8> = (digits.chunks(2))
        .map(|two| digit(two[0]) << 4 | digit(two[1]))
        .collect();
    PublicKey::new(&bytes).expect("a key")
}

/// The phone that was asked, 290 seconds before the end by a right clock.
pub fn asked(key: PublicKey, notice: &Value) -> Phone {
    let real = notice["expires_at_ms"].as_i64().expect("an end") - 290_000;
    let mut phone = Phone::starts(Vec::new(), Now { steady: 5, real });
    let facts = facts_in(notice);
    phone.session(&facts[0], &["presence-review-v1"]);
    phone.does(Event::Key(facts[0].clone(), signs(key, &facts)));
    phone.watches(&facts[0]);
    phone.hears(&facts[0], notice);
    phone
}

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    value[name].as_str().expect("a text")
}

fn error(reply: &Value) -> phone_verify::AnswerEnd {
    refused(text(reply, "code"), reply["detail"]["reason"].as_str())
}

/// Says yes to this notice with the recorded signature, and compares the answer.
fn approves(key: PublicKey, notice: &Value, params: &Value) -> Phone {
    let mut phone = asked(key, notice);
    if notice.get("review").is_some() {
        phone.does(Event::WasRead(phone.sheet().id));
    }
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    assert_eq!(
        std::str::from_utf8(&to_sign.bytes).unwrap(),
        text(params, "statement")
    );
    let signature = STANDARD.decode(text(params, "signature")).unwrap();
    phone.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
    let sent = phone.sent();
    let [(id, call)] = sent.as_slice() else {
        panic!("one answer")
    };
    assert_eq!(call.operation, "callosum.presence_answer");
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        *params
    );
    let mut again = phone;
    again.is_answered(*id, taken());
    assert!(again.verify.sheet().is_none());
    assert!(again.said().is_empty());
    again
}

/// This phone never signs a no. So its yes is compared but for that one word, and the recorded signature is held against it.
fn declines_as_signed(key: PublicKey, notice: &Value, params: &Value) {
    let mut phone = asked(key.clone(), notice);
    phone.does(Event::WasRead(phone.sheet().id));
    phone.touches(Touch::Approve);
    let bytes = phone.is_to_sign().bytes;
    let ours = std::str::from_utf8(&bytes).unwrap();
    let ours = ours.replacen(r#""answer":"approve""#, r#""answer":"decline""#, 1);
    assert_eq!(ours, text(params, "statement"));
    let signature = STANDARD.decode(text(params, "signature")).unwrap();
    assert!(key.has_signed(ours.as_bytes(), &signature));
}

fn declines(key: PublicKey, notice: &Value, params: &Value) {
    let mut phone = asked(key, notice);
    phone.touches(Touch::Decline);
    let (id, sent) = phone.sent_once();
    assert_eq!(sent, *params);
    phone.is_answered(id, taken());
    assert!(phone.verify.sheet().is_none());
}

#[test]
fn the_samples_are_unchanged() {
    let folders = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures")).unwrap();
    let mut count = 0;
    for folder in folders
        .map(|folder| folder.unwrap().path())
        .filter(|path| path.is_dir())
    {
        let sums = std::fs::read_to_string(folder.join("SHA256SUMS")).unwrap();
        for line in sums.lines() {
            let (sum, name) = line.split_once("  ").unwrap();
            assert_eq!(
                hex(&std::fs::read(folder.join(name)).unwrap()),
                sum,
                "{name}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 12);
}

/// Two of the phrases are real questions and come in the language of the app. The others are invented, so no list of words has them, and
/// the question stays as it was asked. Whatever is shown, the same bytes are signed.
#[test]
fn a_phrase_beside_the_question_changes_what_is_shown_and_nothing_that_is_signed() {
    let file = folder("presence-words-v1");
    let (with, without) = (&file["words_watch"], &file["plain_watch"]);
    let notices = |watch: &Value| watch["notices"].as_array().expect("a list").clone();
    let (with_words, plain) = (notices(with), notices(without));
    assert_eq!(with_words.len(), plain.len());
    let mut in_german = Vec::new();
    for (notice, plain) in with_words.iter().zip(&plain) {
        let facts = facts_in(notice);
        let opens = |notice: &Value| {
            let real = notice["expires_at_ms"].as_i64().expect("an end") - 290_000;
            let mut phone = Phone::starts(Vec::new(), Now { steady: 5, real });
            phone.session(&facts[0], &["presence-review-v1", "presence-words-v1"]);
            let key = public(&folder("presence-v1"), "approval_public_key_sec1_hex");
            phone.does(Event::Key(facts[0].clone(), signs(key, &facts)));
            phone.watches(&facts[0]);
            phone.hears(&facts[0], notice);
            phone
        };
        let (mut phone, mut as_before) = (opens(notice), opens(plain));
        assert_ne!(phone.sheet().asks, Asks::CannotBeShown);
        assert_eq!(phone.sheet(), as_before.sheet());

        let shown = |language| {
            (phone.verify)
                .sheet_with_words(language, |_| Some("Studio"))
                .expect("a sheet")
        };
        match shown(Language::German).asks {
            Asks::Words(paragraphs) => {
                let lines = paragraphs.iter().flat_map(|paragraph| &paragraph.lines);
                in_german.push(lines.map(sentences::text).collect::<String>());
            }
            _ => {
                for language in Language::ALL {
                    assert_eq!(shown(language), phone.sheet(), "{language:?}: {notice}");
                }
            }
        }

        let mut signed = Vec::new();
        for phone in [&mut phone, &mut as_before] {
            if notice.get("review").is_some() {
                phone.does(Event::WasRead(phone.sheet().id));
            }
            phone.touches(Touch::Approve);
            signed.push(phone.is_to_sign().bytes);
        }
        assert_eq!(signed[0], signed[1]);
    }
    assert_eq!(
        in_german,
        [
            "Darf Alfonso auf Studio Genehmigungsanfragen von „Studio“ beantworten?",
            "Die Berechtigungen für alle deine Computer auf Studio wieder nutzen? Berechtigungen, die \
             du inzwischen auf einem anderen Computer widerrufen hast, würden auf Studio wieder gelten, \
             bis der Computer, auf dem du sie widerrufen hast, eingeschaltet ist.",
        ]
    );
}

/// The folder has one notice and answers to four ids. The others were asked with the same words.
fn with_id(notice: &Value, params: &Value) -> Value {
    let mut notice = notice.clone();
    notice["request_id"] = params["request_id"].clone();
    notice
}

#[test]
fn requests_for_this_phone() {
    let file = folder("presence-v1");
    let key = || public(&file, "approval_public_key_sec1_hex");
    let notice = &file["notice"];
    approves(key(), notice, &file["approve"]);
    let signed = &file["signed_decline"];
    declines_as_signed(key(), &signed["notice"], &signed["params"]);
    let params = &file["unsigned_decline"];
    declines(key(), &with_id(notice, params), params);

    let mut phone = asked(key(), notice);
    let sheet = phone.sheet();
    assert_eq!(sheet.scope, Scope::ThisDevice);
    assert_eq!(sheet.asked_by.as_deref(), Some("example-module"));
    assert_eq!(sheet.ends_at, Some(5 + 290_000));
    let computer = facts_in(notice)[0].clone();
    // The watch is opened anew and sends the same once more.
    let watch = phone.watch(&computer);
    phone.does(Event::WatchEnded(computer.clone(), watch));
    phone.watches(&computer);
    phone.hears(&computer, &file["reopened_watch"]["notices"][0]);
    assert_eq!(phone.sheet().id, sheet.id);
    phone.hears(&computer, &file["end_notice"]);
    assert!(phone.verify.sheet().is_none());
}

#[test]
fn every_refusal_of_an_answer() {
    let file = folder("presence-v1");
    let key = || public(&file, "approval_public_key_sec1_hex");
    let refusals = file["answer_refusals"].as_object().unwrap();
    for (name, refusal) in refusals {
        let mut phone = asked(key(), &with_id(&file["notice"], &refusal["params"]));
        phone.touches(Touch::Approve);
        let to_sign = phone.is_to_sign();
        // The one signature of the folder that fits belongs to the request with this id.
        let mut end = SignEnd::Cancelled;
        if refusal["params"]["request_id"] == file["approve"]["request_id"] {
            let signature = STANDARD
                .decode(text(&file["approve"], "signature"))
                .unwrap();
            end = SignEnd::Signature(signature);
        }
        let is_signed = matches!(end, SignEnd::Signature(_));
        phone.does(Event::Signed(to_sign.id, end));
        if !is_signed {
            phone.touches(Touch::Decline);
        }
        let (id, _) = phone.sent_once();
        phone.is_answered(id, error(&refusal["error"]));
        match name.as_str() {
            "expired" => assert_eq!(phone.said(), [Said::Expired]),
            "unknown" => assert_eq!(phone.said(), [Said::AnsweredOrNoLongerOpen]),
            _ => {
                let sheet = phone.sheet();
                assert_eq!(
                    sheet.failure,
                    Some(phone_verify::Failure::BadStatement),
                    "{name}"
                );
                assert_eq!(sheet.approve, Approve::Not, "{name}");
                assert_eq!(sheet.decline, phone_verify::Decline::Works, "{name}");
            }
        }
    }
    assert_eq!(refusals.len(), 6);
}

#[test]
fn requests_for_all_devices() {
    let file = folder("presence-any-v1");
    let phones = || public(&file, "phone_public_key_sec1_hex");
    let desktops = || public(&file, "desktop_public_key_sec1_hex");
    let story = &file["opt_in_and_approve"];
    let params = |exchange: &Value| exchange["request"]["params"].clone();
    let notice = &story["phone_watch"]["notices"][0];
    let its = params(&story["approve"]);
    let phone = approves(phones(), notice, &its);
    // The answered one doesn't come back, however late its notice is.
    let mut phone = phone;
    phone.hears(&facts_in(notice)[0], notice);
    assert!(phone.verify.sheet().is_none());
    let watch = phone.verify.watch(&facts_in(notice)[0]).unwrap();
    assert_eq!(watch.params, r#"{"any_device":true,"reviews":true}"#);

    // The other device is a desktop, and what it does is the same.
    let notices = &story["desktop_watch"]["notices"];
    approves(desktops(), &notices[0], &params(&story["late_approve"]));
    let mut late = asked(desktops(), &notices[0]);
    late.touches(Touch::Decline);
    let (id, _) = late.sent_once();
    late.is_answered(id, error(&story["late_approve"]["error"]));
    assert_eq!(late.said(), [Said::AnsweredOrNoLongerOpen]);
    let mut other = asked(desktops(), &notices[0]);
    other.hears(&facts_in(&notices[0])[0], &notices[1]);
    assert_eq!(other.said(), [Said::NoLongerOpen]);

    let story = &file["decline"];
    declines(
        desktops(),
        &story["desktop_notices"][0],
        &params(&story["answer"]),
    );

    let story = &file["cancel_and_reconnect"];
    assert_eq!(story["phone_notices"][0], story["replayed"][0]);
    for (whose, key) in [("phone_notices", phones()), ("desktop_notices", desktops())] {
        let mut phone = asked(key, &story[whose][0]);
        assert_eq!(phone.sheet().scope, Scope::AllDevices);
        phone.hears(&facts_in(&story[whose][0])[0], &story[whose][1]);
        assert_eq!(phone.said(), [Said::NoLongerOpen]);
    }
    let story = &file["expiry"];
    let mut phone = asked(phones(), &story["phone_notices"][0]);
    phone.hears(
        &facts_in(&story["phone_notices"][0])[0],
        &story["phone_notices"][1],
    );
    assert_eq!(phone.said(), [Said::Expired]);
    let mut phone = asked(phones(), &story["phone_notices"][0]);
    phone.touches(Touch::Decline);
    let (id, _) = phone.sent_once();
    phone.is_answered(id, error(&story["late_error"]));
    assert_eq!(phone.said(), [Said::Expired]);
}

/// These two were signed for the other purpose on purpose, and the computer has refused them. This phone doesn't sign that.
#[test]
fn the_purposes_are_never_mixed_up() {
    let file = folder("presence-any-v1");
    let its = &file["purpose_mismatch"];
    let review = folder("presence-review-vectors-v1.0");
    let beside = &review["review_statement_on_any_device"];
    let desktops = || public(&file, "desktop_public_key_sec1_hex");
    let phones = public(&review, "phone_public_key_sec1_hex");
    for (key, notice, wrong, right) in [
        (
            desktops(),
            &its["group"]["desktop_notice"],
            &its["group"]["params"],
            "presence-any-v1",
        ),
        (
            desktops(),
            &its["targeted"]["notice"],
            &its["targeted"]["params"],
            "operator-presence-v1",
        ),
        (
            phones,
            &beside["notice"],
            &beside["answer"]["request"]["params"],
            "presence-any-v1",
        ),
    ] {
        let mut phone = asked(key, notice);
        phone.touches(Touch::Approve);
        let bytes = phone.is_to_sign().bytes;
        let ours = std::str::from_utf8(&bytes).unwrap();
        assert_ne!(ours, text(wrong, "statement"));
        assert!(ours.contains(right), "{ours}");
    }
}

/// The signature with the wrong key: this phone finds it before the computer does.
#[test]
fn a_signature_that_isnt_ours_is_never_sent() {
    let file = folder("presence-any-v1");
    let story = &file["bad_statement_then_decline"];
    let params = &story["bad_answer"]["request"]["params"];
    let mut phone = asked(
        public(&file, "phone_public_key_sec1_hex"),
        &story["phone_notices"][0],
    );
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    assert_eq!(
        std::str::from_utf8(&to_sign.bytes).unwrap(),
        text(params, "statement")
    );
    let signature = STANDARD.decode(text(params, "signature")).unwrap();
    phone.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
    assert!(phone.sent().is_empty());
    assert_eq!(
        phone.sheet().failure,
        Some(phone_verify::Failure::NothingSent)
    );
    phone.touches(Touch::Decline);
    let (_, sent) = phone.sent_once();
    assert_eq!(sent, story["decline"]["request"]["params"]);
}

/// A desktop's RSA key. A phone never has one, and nothing here can check such a signature. The bytes are the same all the same.
#[test]
fn the_statement_of_a_desktop_with_an_rsa_key() {
    let file = folder("presence-any-v1");
    let story = &file["rsa_approve"];
    let key = public(&file, "desktop_public_key_sec1_hex");
    let mut phone = asked(key, &story["desktop_notices"][0]);
    phone.touches(Touch::Approve);
    let bytes = phone.is_to_sign().bytes;
    let params = &story["answer"]["request"]["params"];
    assert_eq!(
        std::str::from_utf8(&bytes).unwrap(),
        text(params, "statement")
    );
}

#[test]
fn a_watch_that_comes_late_and_the_question_for_the_status() {
    let file = folder("presence-any-v1.1");
    let key = || public(&file, "phone_public_key_sec1_hex");
    let story = &file["answered_by_late_watch"];
    let notices = &story["watch"]["notices"];
    approves(key(), &notices[0], &story["answer"]["request"]["params"]);
    let mut phone = asked(key(), &notices[0]);
    let computer = facts_in(&notices[0])[0].clone();
    phone.hears(&computer, &notices[1]);
    assert!(phone.verify.sheet().is_none() && phone.said().is_empty());

    let asked_for = |index: usize| &file["status"][index]["request"]["params"]["request_ref"];
    let end = notices[0]["expires_at_ms"].as_i64().unwrap();
    for (index, said) in [
        (0, None),
        (1, Some(Said::AlertIsOver)),
        (2, Some(Said::AlertNotChecked)),
    ] {
        let mut phone = asked(key(), &notices[0]);
        phone.hears(&computer, &notices[1]);
        phone.does(Event::AlertTapped {
            computer: computer.clone(),
            reference: asked_for(index).as_str().unwrap().to_owned(),
            expires_at_ms: end,
        });
        phone.passes(2_000);
        let questions = phone.asked();
        let [(id, call)] = questions.as_slice() else {
            panic!("one question")
        };
        let request = &file["status"][index]["request"];
        assert_eq!(call.operation, request["method"]);
        assert_eq!(
            serde_json::from_str::<Value>(&call.params).unwrap(),
            request["params"]
        );
        let body = Body(file["status"][index]["reply"].to_string().into_bytes());
        phone.does(Event::Status(*id, phone_verify::StatusEnd::Replied(body)));
        assert_eq!(phone.said(), Vec::from_iter(said));
    }
    // The phone was paired anew, so it hears nothing of the old request.
    let story = &file["repaired_device_not_replayed"];
    assert_eq!(story["watch_params"], json!({"any_device": true}));
    assert_eq!(story["status"]["reply"], file["status"][2]["reply"]);
}

#[test]
fn full_reviews() {
    let file = folder("presence-review-vectors-v1.0");
    let key = || public(&file, "phone_public_key_sec1_hex");
    let story = &file["any_approve"];
    approves(
        key(),
        &story["notice"],
        &story["answer"]["request"]["params"],
    );

    let mut phone = asked(key(), &story["notice"]);
    let sheet = phone.sheet();
    let Asks::Review(review) = &sheet.asks else {
        panic!("a review")
    };
    assert_eq!(review.title, "Enable example settings");
    assert_eq!(review.check_code, "D40-B2D");
    assert_eq!(review.sections[0].heading, "Example settings");
    assert_eq!(review.sections[0].entries[0].label, "Sample setting");
    assert_eq!(
        review.sections[0].entries[0].detail.as_deref(),
        Some("Example only")
    );
    assert_eq!(sheet.ends_at, Some(5 + 290_000));
    // On a new watch less time is left, and it's the same sheet.
    let computer = facts_in(&story["notice"])[0].clone();
    phone.watches(&computer);
    phone.hears(&computer, &story["replayed"]);
    assert_eq!(phone.sheet().id, sheet.id);
    assert_eq!(phone.sheet().ends_at, Some(5 + 277_655));
    phone.hears(&computer, &story["ended"]);
    assert!(phone.verify.sheet().is_none() && phone.said().is_empty());
    let other = &story["other_device"];
    let mut phone = asked(key(), &other["notice"]);
    phone.hears(&computer, &other["ended"]);
    assert_eq!(phone.said(), [Said::NoLongerOpen]);

    let decisions = file["signed_decisions"].as_array().unwrap();
    for decision in decisions {
        let params = &decision["answer"]["request"]["params"];
        if text(params, "statement").contains(r#""answer":"approve""#) {
            approves(key(), &decision["notice"], params);
        } else {
            declines_as_signed(key(), &decision["notice"], params);
        }
    }
    assert_eq!(decisions.len(), 3);
    let story = &file["unsigned_decline"];
    declines(
        key(),
        &story["notice"],
        &story["answer"]["request"]["params"],
    );

    let story = &file["expired"];
    let params = &story["answer"]["request"]["params"];
    let mut phone = asked(key(), &story["notice"]);
    phone.does(Event::WasRead(phone.sheet().id));
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    assert_eq!(
        std::str::from_utf8(&to_sign.bytes).unwrap(),
        text(params, "statement")
    );
    let signature = STANDARD.decode(text(params, "signature")).unwrap();
    phone.does(Event::Signed(to_sign.id, SignEnd::Signature(signature)));
    let (id, _) = phone.sent_once();
    phone.is_answered(id, error(&story["answer"]["reply"]));
    assert_eq!(phone.said(), [Said::Expired]);
}

/// The computer refuses these before any phone sees them. If one came all the same, it could only be declined.
#[test]
fn reviews_that_contradict_themselves() {
    let file = folder("presence-review-vectors-v1.0");
    let facts = &file["any_approve"]["notice"];
    let requests = file["request_refusals"].as_array().unwrap();
    for case in requests {
        let mut notice = case["request"].clone();
        for name in [
            "computer",
            "device_fingerprint",
            "pairing_id",
            "request_ref",
            "remaining_ms",
            "scope",
        ] {
            notice[name] = facts[name].clone();
        }
        let phone = asked(public(&file, "phone_public_key_sec1_hex"), &notice);
        assert_eq!(phone.sheet().asks, Asks::CannotBeShown, "{}", case["case"]);
        assert_eq!(phone.sheet().approve, Approve::Not);
    }
    assert_eq!(requests.len(), 2);

    // This one is only too large for the watch of its test. The phone can read it.
    let mut notice = file["cap_too_small"]["request"].clone();
    for name in [
        "computer",
        "device_fingerprint",
        "pairing_id",
        "remaining_ms",
    ] {
        notice[name] = facts[name].clone();
    }
    notice["scope"] = "device".into();
    let phone = asked(public(&file, "phone_public_key_sec1_hex"), &notice);
    assert!(matches!(phone.sheet().asks, Asks::Review(_)));
}
