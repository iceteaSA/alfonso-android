//! Every recorded sample, through the crate's own entrance.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use phone_approval::Now;
use phone_recovery::opening::{self, ChooseEnd, Opening};
use phone_recovery::{
    Code, End, Event, Gave, Kept, LockingValue, Make, NoMake, PasskeyEnd, Refusal, SEAL, SendEnd,
    Served, Stage, Touch, Which,
};
use serde_json::{Value, json};

use crate::support::{MINUTE, Phone, REAL, b64, json_of, studio, unhex};

const SERVED: &str = "vault-recovery-passkey-served-v1";
const NEWER: &str = "vault-recovery-passkey-served-v1.1";
const SEALED: &str = "recovery-passkey-phone-v2";
const ANDROID: &str = "recovery-passkey-phone-android-v1";
/// The computer that the recorded statement names.
const VAULT: &str = "fed-computer:9a2db2e23f1504cd056606553ac049c5";
const KEY: &str = "98eb754175c8f03265af4994858466a0";

fn folder(name: &str) -> String {
    format!("{}/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn sample(folder_: &str, name: &str) -> Value {
    let path = format!("{}/{name}.json", folder(folder_));
    serde_json::from_slice(&std::fs::read(path).expect("the sample")).expect("JSON")
}

fn served(card: &Value) -> Served {
    Served {
        computer: studio(),
        vault: Some(VAULT.to_owned()),
        card: json_of(card),
    }
}

/// The phone at the time of the samples.
fn phone() -> Phone {
    let mut phone = Phone::new();
    phone.may_sign(&studio());
    phone
}

fn sends(phone: &mut Phone, reply: &Value) -> Value {
    let (id, call) = phone.sent_once();
    let request = json!({"method": call.operation, "params": serde_json::from_str::<Value>(&call.params).unwrap()});
    match reply.get("result") {
        Some(_) => phone.is_answered(id, reply),
        None => {
            let code = reply["code"].as_str().expect("a code").to_owned();
            phone.does(Event::Sent(id, SendEnd::Refused(code, None)));
        }
    }
    request
}

#[test]
fn a_card_shows_what_its_statement_says() {
    let from_a_list = &sample(SERVED, "phone-list-reply")["result"]["records"][0];
    let cards = [
        sample(SERVED, "phone-get-reply")["result"].clone(),
        from_a_list.clone(),
        sample(SERVED, "recovery-passkey-watch-created")["card"].clone(),
        sample(NEWER, "desktop-get-reply")["result"].clone(),
        sample(NEWER, "desktop-list-reply")["result"]["records"][0].clone(),
        sample(NEWER, "desktop-watch-created")["card"].clone(),
    ];
    for card in cards {
        let mut phone = phone();
        phone.does(Event::Open(served(&card)));
        let page = phone.page();
        let facts = page.facts.expect("it can be read");
        assert_eq!((page.card.as_str(), &page.stage), ("el_1", &Stage::Asked));
        assert_eq!((facts.key.as_str(), facts.asked_at_ms), (KEY, REAL));
        assert_eq!(facts.short_key(), "98eb 7541");
        assert_eq!(facts.passkey(), "CortexKit recovery 98eb7541");
        assert_eq!(page.ends_at, Some(phone.now.steady + 10 * MINUTE));
        assert_eq!((page.make, page.declines), (Make::Works, true));
        // The same card once more is nothing new.
        phone.does(Event::Came(served(&card)));
        assert_eq!(phone.stage(), Stage::Asked);
    }
}

#[test]
fn an_ended_card_shows_its_end() {
    for (sample_, end) in [
        ("expired-phone-get-reply", End::Expired),
        ("withdrawn-phone-get-reply", End::Withdrawn),
        ("recovery-passkey-watch-expired", End::Expired),
        ("recovery-passkey-watch-withdrawn", End::Withdrawn),
    ] {
        let mut card = sample(SERVED, sample_);
        let its = if sample_.contains("watch") {
            "card"
        } else {
            "result"
        };
        let mut phone = phone();
        phone.does(Event::Open(served(&card[its].take())));
        let page = phone.page();
        assert_eq!(page.stage, Stage::Over(end), "{sample_}");
        assert!(!page.declines && page.make == Make::Past, "{sample_}");
    }
    let reply = sample(NEWER, "requester-withdraw-reply");
    assert!(reply.to_string().contains(r#""state":"withdrawn""#));
    // Answered by another device.
    for name in [
        "answer-paired-desktop-allow-reply",
        "answer-paired-desktop-decline-reply",
    ] {
        let mut phone = phone();
        let card = sample(SERVED, "phone-get-reply")["result"].clone();
        phone.does(Event::Open(served(&card)));
        let answered = sample(NEWER, name)["result"]["elicitation"].clone();
        phone.does(Event::Came(served(&answered)));
        assert_eq!(phone.stage(), Stage::Over(End::AnsweredElsewhere), "{name}");
    }
}

#[test]
fn a_no_is_the_recorded_one() {
    let nothing = sample(SERVED, "answer-refused-phone-no-feature-reply");
    let expired = sample(SERVED, "answer-after-expired-allow-reply");
    for (reply, stage) in [
        (
            sample(SERVED, "answer-phone-decline-reply"),
            Stage::Over(End::Declined),
        ),
        (
            sample(SERVED, "answer-after-withdrawn-decline-reply"),
            Stage::Over(End::Withdrawn),
        ),
        (expired, Stage::Over(End::Expired)),
        (
            sample(SERVED, "phone-no-feature-get-reply"),
            Stage::Over(End::NoLongerOpen),
        ),
        (nothing, Stage::Asked),
        (
            sample(SERVED, "answer-refused-simulator-reply"),
            Stage::Asked,
        ),
    ] {
        let mut phone = phone();
        let card = sample(SERVED, "phone-get-reply")["result"].clone();
        phone.does(Event::Open(served(&card)));
        phone.touches(Touch::Decline);
        assert_eq!(phone.stage(), Stage::Declining);
        let request = sends(&mut phone, &reply);
        assert_eq!(request, sample(SERVED, "answer-phone-decline-request"));
        assert_eq!(phone.stage(), stage, "{reply}");
        // A refusal says for certain that the no hasn't counted, so both ways are open again.
        assert_eq!(phone.page().declines, stage == Stage::Asked);
    }
}

/// The phone as it is when the app was ended right after the recorded request had been written down. So what goes out is the
/// recorded one, and the recorded passkey opens the recorded file.
fn after_a_restart(folder: &str) -> (Phone, Value) {
    let recorded = sample(folder, "seal.request");
    let content = json!({
        "card": "el_1", "key": KEY, "expires": REAL + 10 * MINUTE, "written": REAL, "aged": REAL,
        "params": recorded["params"].to_string(), "file": null,
    });
    let kept = Kept {
        computer: studio(),
        request: "00112233445566778899aabbccddeeff".to_owned(),
        content: content.to_string(),
    };
    let place = (studio(), kept.request.clone());
    let now = Now {
        steady: 0,
        real: REAL + 30_000,
    };
    let mut phone = Phone::starts([(place, kept)].into(), now);
    phone.may_sign(&studio());
    phone.does(Event::GoOn {
        computer: studio(),
        card: "el_1".to_owned(),
    });
    (phone, recorded)
}

fn transport(name: &str) -> Vec<u8> {
    unhex(
        sample(SEALED, "transport-vector")[name]
            .as_str()
            .expect("hex"),
    )
}

#[test]
fn the_recorded_request_brings_the_recorded_file() {
    for folder in [SEALED, ANDROID] {
        let (mut phone, recorded) = after_a_restart(folder);
        assert_eq!(phone.stage(), Stage::Sealing);
        let reply = sample(folder, "seal.success");
        assert_eq!(sends(&mut phone, &reply), recorded);
        // What the passkey had given is gone with the old run. So the file isn't offered before it was asked once more.
        assert_eq!(phone.stage(), Stage::NeedsPasskey);
        phone.take();
        phone.touches(Touch::TryAgain);
        let ask = phone.asked_for();
        let credential = transport("credential_id_hex");
        let which = Which::This {
            credential: credential.clone(),
            only_here: true,
        };
        assert_eq!(ask.which, which);
        assert_eq!(ask.input.to_vec(), transport("evaluated_prf_input_hex"));
        let gave = Gave::Value(LockingValue::new(transport("prf_output_hex")));
        phone.answers(ask.id, PasskeyEnd::Passkey { credential, gave });
        let (name, file) = phone.saves();
        assert_eq!(name, "cortexkit-recovery-98eb7541-a03e290b.ckrec");
        assert_eq!(b64(file.bytes()), reply["result"]["file_b64url"]);
        assert_eq!(phone.stage(), Stage::Saved { name });
    }
}

#[test]
fn the_passkey_is_asked_with_the_recorded_input() {
    let mut phone = phone();
    let card = sample(SERVED, "phone-get-reply")["result"].clone();
    phone.does(Event::Open(served(&card)));
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    assert_eq!(look.input.to_vec(), transport("evaluated_prf_input_hex"));
    let credential = transport("credential_id_hex");
    let gave = Gave::Value(LockingValue::new(transport("prf_output_hex")));
    phone.answers(look.id, PasskeyEnd::Passkey { credential, gave });
    // Only the digest of the payload differs from the recorded envelope: each locking takes new random numbers.
    let sign = phone.is_to_sign();
    let mut envelope: Value = serde_json::from_slice(&sign.bytes).expect("JSON");
    let mut recorded = sample(ANDROID, "envelope");
    let time = envelope["issued_at_ms"].take();
    assert_eq!(time, REAL + phone.now.steady - 5 * MINUTE);
    recorded["issued_at_ms"] = Value::Null;
    envelope["payload_sha256"] = recorded["payload_sha256"].clone();
    assert_eq!(envelope, recorded);
}

#[test]
fn every_recorded_refusal_has_a_result_of_its_own() {
    let mut read = 0;
    for folder_ in [SEALED, ANDROID] {
        for entry in std::fs::read_dir(folder(folder_)).expect("the folder") {
            let name = entry
                .expect("a file")
                .file_name()
                .into_string()
                .expect("a name");
            let Some(code) =
                (name.strip_prefix("seal.")).and_then(|name| name.strip_suffix(".json"))
            else {
                continue;
            };
            if matches!(code, "request" | "success" | "audit") {
                continue;
            }
            read += 1;
            let reply = sample(folder_, &format!("seal.{code}"));
            let remedy = reply["result"]["error"]["remedy_member"].as_str();
            let code = code.split('.').next().expect("a code");
            assert!(!matches!(Code::from(code), Code::Other(_)), "{code}");
            let (mut phone, _) = after_a_restart(folder_);
            let refusal = Refusal {
                code: Code::from(code),
                remedy: remedy.map(str::to_owned),
            };
            sends(&mut phone, &reply);
            let page = phone.page();
            match code {
                "phone_not_registered" | "approval_key_unproven" => {
                    assert!(
                        phone
                            .take()
                            .contains(&phone_recovery::Action::Register(studio()))
                    );
                    phone.does(Event::Registered(studio(), true));
                    let again = phone.sent_once().1;
                    assert_eq!(again.operation, SEAL);
                }
                "request_in_progress" | "pairing_unavailable" | "store_error" => {
                    assert_eq!(page.stage, Stage::Sealing);
                    phone.passes(1_000);
                    phone.sent_once();
                }
                "transport_invalid"
                | "recovery_change_unfinished"
                | "no_recovery_key"
                | "recovery_key_changed"
                | "recovery_key_unreadable" => {
                    assert_eq!(page.stage, Stage::Over(End::Refused(refusal)));
                    assert!(!page.may_exist, "the vault says that it has failed");
                }
                "request_unknown" => {
                    assert_eq!(page.stage, Stage::Over(End::Refused(refusal)));
                    // An earlier sending may have arrived, and its answer may be forgotten.
                    assert!(page.may_exist);
                }
                _ => {
                    // The vault says it before it looks for the request, so nothing is said about an earlier sending.
                    assert_eq!(page.stage, Stage::Again, "{code}");
                    let line = phone_recovery::Line::NoFileYet(Some(refusal));
                    assert_eq!(page.line, Some(line));
                }
            }
        }
    }
    assert_eq!(read, 17 + 2, "every sample was read");
}

#[test]
fn vault_causes_keep_the_reason_for_a_recovery_refusal() {
    for code in ["approval_declined", "approval_unavailable"] {
        let after = |version| {
            let reply = sample(
                &format!("vault-causes-v1/{version}"),
                &format!("seal.{code}"),
            );
            let (mut phone, _) = after_a_restart(ANDROID);
            sends(&mut phone, &reply);
            let page = phone.page();
            let view = phone_causes::View {
                module: "claustrum",
                computer: "studio",
                computer_id: Some("computer-1"),
                clock_ahead: None,
                app_version: "1",
                language: phone_causes::app_language("de"),
                names: &(),
                fonso: None,
                may_unlock: false,
                may_install: false,
                changes: true,
                same_again: false,
            };
            let explanation = phone.making.explanation(&view);
            (page, explanation)
        };
        let before = after("0.7.0");
        assert_eq!(
            before.0.stage,
            Stage::Over(End::Refused(Refusal {
                code: Code::Other(code.into()),
                remedy: None
            })),
            "{code}"
        );
        let (old, legacy) = before;
        let (new, explanation) = after("next");
        assert_eq!(old, new, "{code}");
        assert!(legacy.is_none());
        let explanation =
            explanation.expect("the vault's known cause replaces the general sentence");
        assert!(explanation.code.is_none());
        assert!(!explanation.can_try_again);
    }
}

#[test]
fn a_statement_that_is_wrong_can_only_be_declined() {
    let cases = sample("vault-recovery-passkey-synthetic-v1", "cases");
    let right = &cases["statement"];
    let refusals = cases["refusals"].as_array().expect("a list");
    assert_eq!(refusals.len(), 18);
    // One more, which the service can't see: the key has the right length, and no such key exists.
    let no_key = json!({"kem_public_b64url": URL_SAFE_NO_PAD.encode([0xff; 1_184])});
    let all = refusals
        .iter()
        .map(|case| &case["set"])
        .chain([&no_key, &Value::Null]);
    for set in all {
        let mut statement: std::collections::BTreeMap<String, Value> =
            serde_json::from_value(right.clone()).expect("an object");
        for (name, value) in set.as_object().into_iter().flatten() {
            statement.insert(name.clone(), value.clone());
        }
        let bytes = serde_json::to_vec(&statement).expect("JSON");
        let mut card = sample(SERVED, "phone-get-reply")["result"].clone();
        card["vaultRecoveryPasskey"]["statement_b64url"] = URL_SAFE_NO_PAD.encode(bytes).into();
        let mut phone = phone();
        phone.does(Event::Open(Served {
            vault: Some("fed-computer:0123abcdaaaaaaaaaaaaaaaaaaaaaaaa".to_owned()),
            ..served(&card)
        }));
        let page = phone.page();
        assert!(page.declines);
        if set.is_null() {
            // The right one is from the year 2096, and otherwise fine.
            assert!(page.facts.is_some());
            continue;
        }
        assert_eq!(page.make, Make::Not(NoMake::CannotBeRead), "{set}");
        assert!(page.facts.is_none());
    }
}

#[test]
fn the_recorded_files_open_or_not_as_recorded() {
    let vectors = sample("recovery-passkey-v1", "vectors");
    let words = sample("recovery-key-v1", "vectors");
    let right = &vectors["inputs"]["prf_output_hex"];
    let cases = vectors["reader_cases"].as_object().expect("cases");
    assert_eq!(cases.len(), 11);
    for (name, case) in cases {
        let bytes = unhex(case["file_hex"].as_str().expect("hex"));
        let now = Now {
            steady: 0,
            real: REAL,
        };
        let mut opening = Opening::new(now);
        let opening::Action::ChooseFile(id) = opening.handle(opening::Event::Choose, now).remove(0)
        else {
            panic!("a dialog");
        };
        let chosen = opening::Event::Chosen(id, ChooseEnd::File(bytes));
        let mut actions = opening.handle(chosen, now);
        if case["outcome"] == "recovery_file_invalid" {
            assert!(actions.is_empty(), "{name}: nobody is asked for a passkey");
            let opening::Page::Start { trouble, .. } = opening.page() else {
                panic!("{name}");
            };
            assert_eq!(trouble, Some(opening::Trouble::NotAFile), "{name}");
            continue;
        }
        let opening::Action::AskPasskey(ask) = actions.remove(0) else {
            panic!("{name}: a passkey");
        };
        let Which::This { credential, .. } = ask.which else {
            panic!("{name}: exactly this one");
        };
        let value = case.get("prf_output_hex").unwrap_or(right);
        let value = LockingValue::new(unhex(value.as_str().expect("hex")));
        let gave = Gave::Value(value);
        let end = PasskeyEnd::Passkey { credential, gave };
        opening.handle(opening::Event::Passkey(ask.id, end), now);
        match opening.page() {
            opening::Page::Words {
                words: its,
                short_key,
            } => {
                assert_eq!(case["outcome"], "opened", "{name}");
                let all: Vec<&str> = its.list().collect();
                assert_eq!(all.len(), 24);
                assert_eq!(all.join(" "), words["outputs"]["words"]);
                assert_eq!(short_key, "98eb 7541");
            }
            opening::Page::Start { trouble, .. } => {
                assert_eq!(case["outcome"], "recovery_input_invalid", "{name}");
                let why = opening::NotOpened::WrongValue;
                assert_eq!(trouble, Some(opening::Trouble::NotOpened(why)), "{name}");
            }
        }
    }
}
