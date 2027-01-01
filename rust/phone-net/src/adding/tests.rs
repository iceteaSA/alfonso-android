use std::collections::BTreeMap;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::*;

fn recording() -> Value {
    serde_json::from_str(include_str!(
        "../../fixtures/add-computer-v1/whole-way.json"
    ))
    .unwrap()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn status(step: &Value) -> u16 {
    step["reply"]["status"].as_u64().unwrap() as u16
}

fn number(value: &Value) -> u8 {
    value.as_u64().unwrap().try_into().unwrap()
}

fn signature(value: &Value) -> [u8; 64] {
    let text = text(&value["signature"]);
    std::array::from_fn(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).unwrap())
}

fn frozen<'a>(request: &'a Value, m0: &'a [u8], reference: &'a Value) -> FrozenApproval<'a> {
    let network: ApprovalNetwork = serde_json::from_value(request["network"].clone()).unwrap();
    FrozenApproval {
        request_id: text(&reference["request_id"]),
        account: text(&reference["account"]),
        m0,
        keys: TargetKeys {
            x25519_pubkey_hex: text(&request["x25519_pubkey_hex"]),
            ed25519_pubkey_hex: text(&request["ed25519_pubkey_hex"]),
            machine_ed25519_pubkey_hex: text(&request["machine_ed25519_pubkey_hex"]),
        },
        name: text(&request["name"]),
        platform: serde_json::from_value(request["platform"].clone()).unwrap(),
        network,
        wait_ms: network.wait_ms(),
    }
}

fn phone(reference: &Value) -> PhoneApprover<'_> {
    PhoneApprover {
        device_id: text(&reference["approver_device_id"]),
        actor_key_id: text(&reference["actor_key_id"]),
    }
}

fn reply(value: &Value) -> CallAnswer {
    CallAnswer {
        status: 200,
        retry_after: None,
        clock_ahead: None,
        body: Secret::new(value.to_string()),
    }
}

async fn server() -> (TcpListener, Client) {
    crate::driver::has_a_provider();
    let host = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", host.local_addr().unwrap());
    let mut client = Client::new(&address);
    client.requests = Requests::for_loopback(&address);
    (host, client)
}

async fn receive(host: &TcpListener) -> (TcpStream, String, Vec<u8>) {
    let (mut stream, _) = host.accept().await.unwrap();
    let mut bytes = Vec::new();
    let (head, end, size) = loop {
        let mut chunk = [0; 4096];
        let count = stream.read(&mut chunk).await.unwrap();
        assert!(count > 0);
        bytes.extend_from_slice(&chunk[..count]);
        if let Some(i) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
            let head = String::from_utf8(bytes[..i].to_vec()).unwrap();
            let size = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            break (head, i + 4, size);
        }
    };
    while bytes.len() < end + size {
        let mut chunk = [0; 4096];
        let count = stream.read(&mut chunk).await.unwrap();
        assert!(count > 0);
        bytes.extend_from_slice(&chunk[..count]);
    }
    assert_eq!(bytes.len(), end + size);
    (stream, head, bytes.split_off(end))
}

async fn send(stream: &mut TcpStream, status: u16, retry_after: Option<u64>, body: &str) {
    let retry = retry_after.map_or_else(String::new, |s| format!("Retry-After: {s}\r\n"));
    let response = format!(
        "HTTP/1.1 {status} Result\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n{retry}\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).await.unwrap();
}

#[tokio::test]
async fn adding_driver_sends_the_exact_kept_body_including_its_whitespace() {
    let (host, client) = server().await;
    let request = "01JFK4R20GYTWVX3J0F8A8HNAJ";
    let exact = br#"{ "body" : "Zml4dHVyZQ", "n" : 3 }"#;
    tokio::join!(
        async {
            let (mut stream, head, body) = receive(&host).await;
            assert!(head.starts_with(&format!("POST {ROOT}/{request}/messages ")));
            assert_eq!(body, exact);
            send(&mut stream, 200, None, r#"{"n":3}"#).await;
        },
        async {
            let answer = client
                .execute(
                    &Secret::new("invented-token"),
                    phone_add::Work::SendMessage {
                        request: request.into(),
                        body: phone_add::Bytes::new(exact.to_vec()),
                    },
                )
                .await;
            assert!(matches!(answer, Some(phone_add::Answer::Sent(Ok(())))));
        },
    );
}

#[tokio::test]
async fn each_recorded_mutation_preserves_the_kept_request_bytes_through_the_driver() {
    use phone_add::{Bytes, Work};
    let recording = recording();
    let kept: Vec<_> = recording["runs"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|run| run.as_array().unwrap())
        .filter_map(|step| {
            let req = &step["request"];
            let path = text(&req["path"]);
            let (request, action) = path
                .strip_prefix(ROOT)?
                .strip_prefix('/')?
                .split_once('/')?;
            if req["method"] != "POST"
                || !matches!(action, "messages" | "approve" | "statement" | "cancel")
            {
                return None;
            }
            Some((
                step,
                request,
                action,
                serde_json::to_vec(&req["body"]).unwrap(),
            ))
        })
        .collect();
    assert!(kept.len() >= 20);
    let (host, client) = server().await;
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        tokio::join!(
            async {
                for (step, _, _, expected) in &kept {
                    let (mut stream, head, body) = receive(&host).await;
                    assert!(head.starts_with(&format!("POST {} ", text(&step["request"]["path"]))));
                    assert_eq!(&body, expected, "{}", step["name"]);
                    let reply = &step["reply"]["body"];
                    let reply = if reply.is_null() {
                        String::new()
                    } else {
                        reply.to_string()
                    };
                    send(&mut stream, status(step), None, &reply).await;
                }
            },
            async {
                for (step, request, action, bytes) in &kept {
                    let request = (*request).into();
                    let body = Bytes::new(bytes.clone());
                    let work = match *action {
                        "messages" => Work::SendMessage { request, body },
                        "approve" => Work::Approve { request, body },
                        "statement" => Work::LeaveStatement { request, body },
                        "cancel" => Work::Cancel { request, body },
                        _ => unreachable!(),
                    };
                    let token = Secret::new(text(&step["request"]["authorization"]));
                    assert!(client.execute(&token, work).await.is_some());
                }
            },
        );
    })
    .await
    .expect("every kept request reached the service");
}

async fn serve_recording(host: &TcpListener, steps: &[&Value]) {
    let mut sent = BTreeMap::new();
    for step in steps {
        let (mut stream, head, bytes) = receive(host).await;
        let req = &step["request"];
        let path = text(&req["path"]);
        let line = format!("{} {path} HTTP/1.1", text(&req["method"]));
        assert!(head.starts_with(&line));
        let token = format!("Bearer {}", text(&req["authorization"]));
        assert!(
            head.lines()
                .any(|line| line.split_once(": ").is_some_and(|(key, value)| key
                    .eq_ignore_ascii_case("authorization")
                    && value == token))
        );
        let got: Value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        assert!(got == req["body"], "request differs for {}", step["name"]);
        if path.ends_with("/approve") || path.ends_with("/messages") || path.ends_with("/statement")
        {
            let key = (path, got.to_string());
            if let Some(first) = sent.insert(key, bytes.clone()) {
                assert!(first == bytes);
            }
        }
        let answer = &step["reply"]["body"];
        let answer = if answer.is_null() {
            String::new()
        } else {
            answer.to_string()
        };
        send(
            &mut stream,
            status(step),
            step["reply"]["retry_after"].as_u64(),
            &answer,
        )
        .await;
    }
}

#[tokio::test]
async fn each_recorded_run_replays_all_approver_routes() {
    let recording = recording();
    for steps in recording["runs"].as_object().unwrap().values() {
        let steps: Vec<_> = steps
            .as_array()
            .unwrap()
            .iter()
            .filter(|step| text(&step["request"]["path"]).starts_with(ROOT))
            .collect();
        let reference = steps
            .iter()
            .find(|step| step["request"]["body"]["action"] == "approve" && status(step) == 200)
            .unwrap();
        let reference = &reference["reply"]["body"];
        let combined_statement = steps
            .iter()
            .any(|step| !step["request"]["body"]["statement_sha256"].is_null())
            .then(|| {
                let step = steps
                    .iter()
                    .find(|step| text(&step["request"]["path"]).ends_with("/statement"))
                    .unwrap();
                let bytes =
                    wire::decode(text(&step["request"]["body"]["statement"]), STATEMENT_LIMIT)
                        .unwrap();
                let entries: Value = serde_json::from_slice(&bytes).unwrap();
                entries[0].clone()
            });
        let (host, client) = server().await;
        tokio::join!(serve_recording(&host, &steps), async {
            let mut taken: Option<Taken> = None;
            let mut challenge: Option<ApproveChallenge> = None;
            let mut cancellation: Option<CancelChallenge> = None;
            let mut added: Option<AddView> = None;
            for step in &steps {
                let req = &step["request"];
                let body = &req["body"];
                let token = Secret::new(text(&req["authorization"]));
                let path = text(&req["path"]);
                let answer = &step["reply"]["body"];
                let id = text(&reference["request_id"]);
                if path.ends_with("/take") {
                    let got = client.take(&token, text(&body["find"])).await.unwrap();
                    assert!(got.request_id == text(&answer["request_id"]));
                    assert_eq!(
                        got.expires_at_ms,
                        text(&answer["expires_at_ms"]).parse::<u64>().unwrap()
                    );
                    assert!(*got.m0 == *wire::decode(text(&answer["m0"]), 4096).unwrap());
                    taken = Some(got);
                } else if path.ends_with("/messages") {
                    let raw = wire::decode(text(&body["body"]), M3_LIMIT).unwrap();
                    let finished = match number(&body["n"]) {
                        1 => MessageBody::first(&raw),
                        3 => MessageBody::third(&raw),
                        _ => panic!("a recorded outgoing message number is invalid"),
                    }
                    .unwrap();
                    let restored = MessageBody::from_bytes(finished.as_bytes().to_vec()).unwrap();
                    client.send_message(&token, id, &restored).await.unwrap();
                } else if let Some((_, after)) = path.split_once("?after=") {
                    let got = client
                        .read_messages(&token, id, after.parse().unwrap(), 0)
                        .await
                        .unwrap();
                    let expected = answer["messages"].as_array().unwrap();
                    assert_eq!(got.messages.len(), expected.len());
                    for (got, expected) in got.messages.iter().zip(expected) {
                        assert_eq!(got.number, number(&expected["n"]));
                        assert!(*got.body == *wire::decode(text(&expected["body"]), 4096).unwrap());
                    }
                    match (got.network, text(&answer["network"]["kind"])) {
                        (Some(ObservedNetwork::Same), "same") => (),
                        (Some(ObservedNetwork::Other { city, country }), "other") => {
                            assert_eq!(city.as_deref(), answer["network"]["city"].as_str());
                            assert_eq!(country.as_deref(), answer["network"]["country"].as_str());
                        }
                        _ => panic!("the recorded network did not match"),
                    }
                } else if path.ends_with("/challenge") && body["action"] == "approve" {
                    let facts = frozen(body, &taken.as_ref().unwrap().m0, reference);
                    let end = if reference["actor_key_id"] == "-" {
                        let signer = challenge::Signer::Computer {
                            device_id: text(&reference["approver_device_id"]),
                        };
                        client.approve_challenge_for(&token, &facts, signer).await
                    } else {
                        client
                            .approve_challenge(&token, &facts, phone(reference))
                            .await
                    };
                    if status(step) == 200 {
                        let got = end.unwrap();
                        assert!(got.signing_text() == text(&answer["transcript"]));
                        challenge = Some(got);
                    } else {
                        let refusal = match text(&answer["error"]) {
                            "network_differs" => Refusal::NetworkDiffers,
                            "device_approval_required" => Refusal::DeviceApprovalRequired,
                            other => panic!("a refusal that no run had before: {other}"),
                        };
                        assert_eq!(end.unwrap_err(), CallError::Refused(refusal));
                    }
                } else if path.ends_with("/challenge") && body["action"] == "cancel" {
                    let known = added.as_ref().unwrap();
                    let got = if answer["actor_key_id"] == "-" {
                        let signer = challenge::Signer::Computer {
                            device_id: text(&answer["approver_device_id"]),
                        };
                        client
                            .cancel_challenge_for(&token, known, None, signer)
                            .await
                    } else {
                        client
                            .cancel_challenge(&token, known, None, phone(answer))
                            .await
                    }
                    .unwrap();
                    assert!(got.signing_text() == text(&answer["transcript"]));
                    cancellation = Some(got);
                } else if path.ends_with("/approve") {
                    let checked = challenge.as_ref().unwrap();
                    let statement = combined_statement.as_ref().map(|entry| {
                        let statement = text(&entry["statement"]);
                        let line = both_signature_text(checked.signing_text(), statement);
                        assert!(
                            line.expose()
                                == format!(
                                    "ck-phone-device-add-both-v1|{}|{}",
                                    text(&entry["approval_sha256"]),
                                    text(&body["statement_sha256"])
                                )
                        );
                        statement
                    });
                    let approval = ApproveBody::new(checked, &signature(body), statement).unwrap();
                    let approval = ApproveBody::from_bytes(approval.as_bytes().to_vec()).unwrap();
                    let end = client.approve(&token, id, &approval).await;
                    if status(step) == 200 {
                        let got = end.unwrap();
                        assert!(got.request_id == text(&answer["add"]["request_id"]));
                        assert_eq!(
                            got.state,
                            serde_json::from_value::<AddState>(answer["add"]["state"].clone())
                                .unwrap()
                        );
                        added = Some(got);
                    } else {
                        assert_eq!(end.unwrap_err(), CallError::Refused(Refusal::AddConflict));
                    }
                } else if path.ends_with("/cancel") {
                    let cancel =
                        CancelBody::new(cancellation.as_ref().unwrap(), &signature(body)).unwrap();
                    assert_eq!(
                        client.cancel(&token, id, &cancel).await.unwrap().state,
                        AddState::Cancelled
                    );
                } else if path.ends_with("/statement") {
                    let raw = wire::decode(text(&body["statement"]), STATEMENT_LIMIT).unwrap();
                    let statement = StatementBody::new(&raw).unwrap();
                    let restored =
                        StatementBody::from_bytes(statement.as_bytes().to_vec()).unwrap();
                    client.leave_statement(&token, id, &restored).await.unwrap();
                } else {
                    assert_eq!(path, ROOT);
                    let list = client
                        .list(&token, text(&reference["account"]))
                        .await
                        .map(|(rows, _)| rows)
                        .unwrap();
                    let expected = answer["adds"].as_array().unwrap();
                    assert_eq!(list.len(), expected.len());
                    for (add, want) in list.iter().zip(expected) {
                        let ListedAdd::Readable(add) = add else {
                            panic!("a recorded add was unreadable");
                        };
                        assert!(add.request_id == text(&want["request_id"]));
                        assert_eq!(
                            add.state,
                            serde_json::from_value::<AddState>(want["state"].clone()).unwrap()
                        );
                    }
                }
            }
        });
    }
}

fn phone_run(value: &Value) -> (&Value, &Value, &Value) {
    let steps = value["runs"]["another network, approved on a phone"]
        .as_array()
        .unwrap();
    let take = steps
        .iter()
        .find(|step| text(&step["request"]["path"]).ends_with("/take"))
        .unwrap();
    let challenge = steps
        .iter()
        .find(|step| step["request"]["body"]["action"] == "approve" && status(step) == 200)
        .unwrap();
    (
        &take["reply"]["body"],
        &challenge["request"]["body"],
        &challenge["reply"]["body"],
    )
}

#[test]
fn a_change_to_any_challenge_field_or_transcript_part_gives_no_text() {
    let recording = recording();
    let (taken, request, original) = phone_run(&recording);
    let m0 = wire::decode(text(&taken["m0"]), 4096).unwrap();
    let facts = frozen(request, &m0, original);
    let check = || facts.check(phone(original).into()).unwrap();
    assert!(challenge::approve(&reply(original), check()).is_ok());

    let alternatives = [
        ("challenge_id", "01R0R1N8405GP0RKWJ9BNHVAQ5"),
        ("nonce", "MfhERkpDthMyxRWslkA-LbQx6AHR1Uc_adfjIZi7oaw"),
        ("expires_at_ms", "1924952700000"),
        ("lifecycle_generation", "2"),
        ("account", "01R0R1N840Q8ZQJ9PJ4BEBPP1V"),
        ("request_id", "01R0R1N840Q8ZQJ9PJ4BEBPP25"),
        ("action", "cancel"),
        ("name", "Other computer"),
        ("platform", "linux"),
        ("network", "same"),
        ("wait_ms", "0"),
        (
            "m0_sha256",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        (
            "target_approval_fingerprint",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        (
            "approver_device_id",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        ("approver_generation", "2"),
        ("actor_key_id", "01R0R1N8405GP0RKWJ9BNHVAQ5"),
    ];
    assert_eq!(original.as_object().unwrap().len(), alternatives.len() + 1);
    for (field, changed) in alternatives {
        let mut value = original.clone();
        assert_ne!(value[field], changed);
        value[field] = json!(changed);
        assert_eq!(
            challenge::approve(&reply(&value), check()).unwrap_err(),
            CallError::TranscriptMismatch,
            "{field}"
        );
    }
    let parts: Vec<_> = text(&original["transcript"]).split('|').collect();
    for n in 0..parts.len() {
        let mut changed = parts.clone();
        changed[n] = "unknown";
        let mut value = original.clone();
        value["transcript"] = json!(changed.join("|"));
        assert_eq!(
            challenge::approve(&reply(&value), check()).unwrap_err(),
            CallError::TranscriptMismatch,
            "part {n}"
        );
    }
    // Frozen facts are not replaced even when the response's fields and transcript agree with each other.
    let other = FrozenApproval {
        name: "Another computer",
        ..facts
    };
    assert_eq!(
        challenge::approve(
            &reply(original),
            other.check(phone(original).into()).unwrap()
        )
        .unwrap_err(),
        CallError::TranscriptMismatch
    );
}

#[test]
fn a_cancelling_device_checks_local_exchange_digests_when_it_has_them() {
    let recording = recording();
    let steps = recording["runs"]["taken back with a phone during the ten minutes"]
        .as_array()
        .unwrap();
    let get = |leaf: &str| {
        steps
            .iter()
            .find(|step| text(&step["request"]["path"]).ends_with(leaf) && status(step) == 200)
            .unwrap()
    };
    let original = &get("/cancel")["reply"]["body"]["add"];
    let original: AddView = serde_json::from_value(original.clone()).unwrap();
    let approve = &get("/challenge")["request"]["body"];
    let cancel = &steps
        .iter()
        .find(|step| step["request"]["body"]["action"] == "cancel")
        .unwrap()["reply"]["body"];
    let m0 = wire::decode(text(&get("/take")["reply"]["body"]["m0"]), 4096).unwrap();
    let facts = frozen(approve, &m0, cancel);
    let known = ExchangeDigests::from_exchange(&m0, facts.keys).unwrap();
    let check =
        |digests| challenge::cancel_check(&original, digests, phone(cancel).into()).unwrap();
    assert!(challenge::cancel(&reply(cancel), check(Some(&known))).is_ok());
    let mut changed = cancel.clone();
    let other = "a".repeat(64);
    changed["m0_sha256"] = json!(other);
    changed["transcript"] =
        json!(text(&cancel["transcript"]).replace(text(&cancel["m0_sha256"]), &other));
    assert!(challenge::cancel(&reply(&changed), check(None)).is_ok());
    assert_eq!(
        challenge::cancel(&reply(&changed), check(Some(&known))).unwrap_err(),
        CallError::TranscriptMismatch
    );
}

#[test]
fn combined_approval_example_made_by_hand() {
    // Independent short texts make it possible to spot a hash of the wrong bytes.
    let both = both_signature_text("abc", "hello");
    assert!(
        both.expose()
            == concat!(
                "ck-phone-device-add-both-v1|",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad|",
                "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
            )
    );
    let recording = recording();
    let (taken, request, reference) = phone_run(&recording);
    let m0 = wire::decode(text(&taken["m0"]), 4096).unwrap();
    let challenge = challenge::approve(
        &reply(reference),
        frozen(request, &m0, reference)
            .check(phone(reference).into())
            .unwrap(),
    )
    .unwrap();
    let body = ApproveBody::new(&challenge, &[18; 64], Some("hello")).unwrap();
    let expected = json!({
        "challenge_id": reference["challenge_id"],
        "signature": "12".repeat(64),
        "statement_sha256": "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    });
    assert!(serde_json::from_slice::<Value>(body.as_bytes()).unwrap() == expected);
    let original = body.as_bytes().to_vec();
    let restored = ApproveBody::from_bytes(original.clone()).unwrap();
    assert!(restored.as_bytes() == original);
    assert!(!format!("{restored:?} {challenge:?} {both:?}").contains(challenge.id()));
}

#[tokio::test]
async fn every_approver_refusal_is_distinct_from_an_unknown_write() {
    use Refusal::*;
    let cases = [
        (400, "bad_request", BadRequest),
        (401, "auth_failed", AuthFailed),
        (401, "device_token_expired", DeviceTokenExpired),
        (401, "approver_removed", ApproverRemoved),
        (401, "signature_invalid", SignatureInvalid),
        (403, "device_approval_required", DeviceApprovalRequired),
        (403, "action_key_required", ActionKeyRequired),
        (403, "account_not_active", AccountNotActive),
        (404, "not_found", FeatureUnavailable),
        (404, "add_not_found", AddNotFound),
        (404, "enrollment_not_found", EnrollmentNotFound),
        (409, "add_conflict", AddConflict),
        (409, "enroll_limit", EnrollLimit),
        (409, "key_limit", KeyLimit),
        (409, "account_deletion_pending", AccountDeletionPending),
        (409, "network_differs", NetworkDiffers),
        (409, "enrolled_elsewhere", EnrolledElsewhere),
        (409, "enroll_conflict", EnrollConflict),
        (409, "key_retired", KeyRetired),
        (409, "approver_changed", ApproverChanged),
        (409, "challenge_expired", ChallengeExpired),
        (409, "challenge_spent", ChallengeSpent),
        (409, "enrollment_conflict", EnrollmentConflict),
        (409, "enrollment_cancelled", EnrollmentCancelled),
        (409, "enrollment_already_active", EnrollmentAlreadyActive),
        (409, "sequence_exhausted", SequenceExhausted),
        (426, "client_too_old", ClientTooOld),
        (
            429,
            "add_limit",
            AddLimit {
                retry_after_s: Some(19),
            },
        ),
        (
            429,
            "challenge_limit",
            ChallengeLimit {
                retry_after_s: Some(12),
            },
        ),
        (
            429,
            "rate_limited",
            RateLimited {
                retry_after_s: Some(12),
            },
        ),
        (
            503,
            "approval_unavailable",
            ApprovalUnavailable {
                retry_after_s: Some(12),
            },
        ),
        (
            503,
            "activation_pending",
            ActivationPending {
                retry_after_s: Some(12),
            },
        ),
    ];
    let (host, client) = server().await;
    let token = Secret::new("synthetic-token");
    let id = "01R0R1N840Q8ZQJ9PJ4BEBPP25";
    let ((), ()) = tokio::join!(
        async {
            for (status, error, _) in cases {
                let (mut stream, _, _) = receive(&host).await;
                let mut answer = json!({"error": error});
                if error == "add_limit" {
                    answer["retry_after_s"] = json!(19);
                }
                send(&mut stream, status, Some(12), &answer.to_string()).await;
            }
            let (mut stream, _, _) = receive(&host).await;
            send(&mut stream, 204, None, "").await;
        },
        async {
            for (_, code, expected) in cases {
                assert_eq!(
                    client.decline(&token, id).await,
                    Err(CallError::Refused(expected)),
                    "{code}"
                );
            }
            client.decline(&token, id).await.unwrap();
        }
    );
}

#[tokio::test]
async fn cut_doubled_and_oversized_replies_do_not_count_as_answers() {
    let (host, client) = server().await;
    let ok = r#"{"request_id":"01R0R1N840Q8ZQJ9PJ4BEBPP25","m0":"TTI","expires_at_ms":"123"}"#;
    let bad = [
        (200, format!("{ok}{ok}")),
        (200, ok.replace("\"m0\":", "\"m0\":\"TTI\",\"m0\":")),
        (200, ok.replace(",\"m0\":\"TTI\"", "")),
        (200, ok.replace("TTI", "TTI=")),
        (200, ok.replace("TTI", &wire::encode(&[0; 4097]))),
        (200, " ".repeat(REPLY_LIMIT + 1)),
        (200, ok.replace("\"123\"", "123")),
        (503, r#"{"error":"possibly_applied"}"#.to_owned()),
        (
            429,
            r#"{"error":"rate_limited","retry_after_s":10,"retry_after_s":20}"#.to_owned(),
        ),
    ];
    let token = Secret::new("synthetic-token");
    let ((), ()) = tokio::join!(
        async {
            for (status, body) in &bad {
                let (mut stream, _, _) = receive(&host).await;
                send(&mut stream, *status, None, body).await;
            }
            let (mut stream, _, _) = receive(&host).await;
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\n{")
                .await
                .unwrap();
        },
        async {
            assert_eq!(
                client.take(&token, "12x4").await.unwrap_err(),
                INVALID_INPUT
            );
            for _ in &bad {
                assert_eq!(
                    client.take(&token, "1234").await.unwrap_err(),
                    INVALID_REPLY
                );
            }
            assert_eq!(
                client.take(&token, "1234").await.unwrap_err(),
                CallError::Unknown(Unknown::NoAnswer)
            );
        }
    );
    // Connecting to a closed local port cannot have sent the request.
    drop(host);
    assert_eq!(client.take(&token, "1234").await.unwrap_err(), UNAVAILABLE);
}

#[tokio::test]
async fn one_wait_at_a_time_and_dropping_the_wait_closes_its_connection() {
    let (host, client) = server().await;
    let token = Secret::new("synthetic-token");
    let id = "01R0R1N840Q8ZQJ9PJ4BEBPP25";
    let mut pending = Box::pin(client.read_messages(&token, id, 3, 25));
    let (mut stream, head, _) = tokio::select! {
        result = &mut pending => panic!("the long read ended before the service replied: {result:?}"),
        arrived = receive(&host) => arrived,
    };
    assert!(head.starts_with(&format!("GET {ROOT}/{id}?after=3&wait_s=25 HTTP/1.1")));
    assert_eq!(
        client.read_messages(&token, id, 3, 25).await.unwrap_err(),
        CallError::NotSent(NotSent::AlreadyReading)
    );
    drop(pending);
    assert_eq!(
        tokio::time::timeout(std::time::Duration::from_secs(2), stream.read(&mut [0]))
            .await
            .unwrap()
            .unwrap(),
        0
    );

    let (got, ()) = tokio::join!(client.read_messages(&token, id, 3, 25), async {
        let (mut stream, _, _) = receive(&host).await;
        let answer = json!({
            "request_id": id, "state": "taken", "expires_at_ms": "123",
            "messages": [{"n": 4, "body": "TTQ"}], "network": {"kind": "new_kind", "country": null}
        });
        send(&mut stream, 200, None, &answer.to_string()).await;
    });
    let got = got.unwrap();
    assert_eq!(got.messages[0].number, 4);
    assert!(matches!(
        got.network,
        Some(ObservedNetwork::Other {
            city: None,
            country: None
        })
    ));
}

#[tokio::test]
async fn a_late_reply_is_not_taken_as_success() {
    let (host, client) = server().await;
    let token = Secret::new("synthetic-token");
    let mut pending = Box::pin(client.take(&token, "1234"));
    let (_stream, _, _) = tokio::select! {
        result = &mut pending => panic!("take ended before the service replied: {result:?}"),
        arrived = receive(&host) => arrived,
    };
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(31)).await;
    assert_eq!(
        pending.await.unwrap_err(),
        CallError::Unknown(Unknown::NoAnswer)
    );
}

#[test]
fn a_poll_checks_message_numbers_and_known_nested_members() {
    let id = "01R0R1N840Q8ZQJ9PJ4BEBPP25";
    let original = json!({"request_id": id, "state": "taken", "expires_at_ms": "123", "messages": [{"n": 2, "body": "TTI"}]});
    assert!(wire::messages(&reply(&original), id, 0).is_ok());
    assert_eq!(
        wire::messages(&reply(&original), id, 2).unwrap_err(),
        INVALID_REPLY
    );
    for messages in [
        json!([{"n": 2, "body": "TTI"}, {"n": 2, "body": "TTI"}]),
        json!([{"n": 4, "body": "TTQ"}, {"n": 2, "body": "TTI"}]),
        json!([{"n": 1, "body": "TTE"}]),
        json!([{"n": 2, "body": 12}]),
        json!([{"n": 2}]),
    ] {
        let mut changed = original.clone();
        changed["messages"] = messages;
        assert_eq!(
            wire::messages(&reply(&changed), id, 0).unwrap_err(),
            INVALID_REPLY
        );
    }
    let mut changed = original;
    changed["network"] = json!({"city": 15});
    assert_eq!(
        wire::messages(&reply(&changed), id, 0).unwrap_err(),
        INVALID_REPLY
    );
}

const LIST_ACCOUNT: &str = "01R0R1N840Q8ZQJ9PJ4BEBPP1V";
const LIST_ID: &str = "01R0R1N840Q8ZQJ9PJ4BEBPP25";

fn add_row(request: &str) -> Value {
    json!({
        "request_id": request, "account": LIST_ACCOUNT, "device_id": "a".repeat(64),
        "name": "Synthetic computer", "platform": "macos", "network": "other",
        "state": "waiting", "approved_at_ms": "123", "works_at_ms": "600123",
        "approved_by": {"name": "Synthetic phone", "device_id": "b".repeat(64)}
    })
}

#[test]
fn unfamiliar_members_in_service_replies_do_not_change_known_values() {
    let future = json!({"nested": [true, null]});
    let taken = reply(
        &json!({"request_id": LIST_ID, "m0": "TTI", "expires_at_ms": "123", "future": future}),
    );
    assert_eq!(wire::taken(&taken).unwrap().m0.as_slice(), b"M2");

    let messages = reply(&json!({
        "request_id": LIST_ID, "state": "taken", "expires_at_ms": "123", "future": future,
        "messages": [{"n": 2, "body": "TTI", "future": future}],
        "network": {"kind": "same", "future": future}
    }));
    let got = wire::messages(&messages, LIST_ID, 0).unwrap();
    assert_eq!(got.messages[0].number, 2);
    assert!(matches!(got.network, Some(ObservedNetwork::Same)));
    assert_eq!(
        wire::message_ack(&reply(&json!({"n": 1, "future": future})), 1),
        Ok(())
    );

    let mut add = add_row(LIST_ID);
    add["future"] = future.clone();
    add["approved_by"]["future"] = future.clone();
    let view = wire::action(&reply(&json!({"add": add, "future": future})), LIST_ID).unwrap();
    assert_eq!(view.state, AddState::Waiting);
    let roster = wire::list(
        &reply(&json!({"adds": [add], "future": future})),
        LIST_ACCOUNT,
    )
    .unwrap();
    assert!(matches!(&roster[..], [ListedAdd::Readable(add)] if add.request_id == LIST_ID));

    let recording = recording();
    let (taken, request, reference) = phone_run(&recording);
    let m0 = wire::decode(text(&taken["m0"]), 4096).unwrap();
    let facts = frozen(request, &m0, reference);
    let mut expanded = reference.clone();
    expanded["future"] = future;
    let checked = challenge::approve(
        &reply(&expanded),
        facts.check(phone(reference).into()).unwrap(),
    )
    .unwrap();
    assert!(checked.signing_text() == text(&reference["transcript"]));
    expanded["m0_sha256"] = json!("0".repeat(64));
    assert_eq!(
        challenge::approve(
            &reply(&expanded),
            facts.check(phone(reference).into()).unwrap()
        )
        .unwrap_err(),
        CallError::TranscriptMismatch
    );

    // Only bodies that match the phone's own request schema can be restored for a repeat.
    assert!(MessageBody::from_bytes(br#"{"n":1,"body":"TTI","future":null}"#.to_vec()).is_err());
    assert!(StatementBody::from_bytes(br#"{"statement":"TTI","future":null}"#.to_vec()).is_err());
    let extra = json!({"challenge_id": checked.id(), "signature": "00".repeat(64), "future": null});
    assert!(ApproveBody::from_bytes(extra.to_string().into_bytes()).is_err());
}

#[test]
fn refusal_requires_the_code_but_not_a_readable_delay() {
    let refusal = |body: &str, header: Option<&str>| {
        wire::refusal(&CallAnswer {
            status: 429,
            retry_after: header.map(Secret::new),
            clock_ahead: None,
            body: Secret::new(body),
        })
    };
    let expected = |retry_after_s| CallError::Refused(Refusal::RateLimited { retry_after_s });
    assert_eq!(
        refusal(r#"{"error":"rate_limited","future":{"group":"add"}}"#, None),
        expected(None)
    );
    for bad in [
        "\"soon\"",
        "{}",
        "[]",
        "false",
        "null",
        "-1",
        "1.5",
        "18446744073709551616",
        "1e9999",
    ] {
        let body = format!(r#"{{"error":"rate_limited","retry_after_s":{bad}}}"#);
        assert_eq!(refusal(&body, None), expected(None), "delay {bad}");
        assert_eq!(
            refusal(&body, Some("12")),
            expected(Some(12)),
            "delay {bad}"
        );
    }
    assert_eq!(
        refusal(r#"{"error":"rate_limited","retry_after_s":19}"#, Some("12")),
        expected(Some(19))
    );
    for bad in [
        r#"{}"#,
        r#"{"error":429}"#,
        r#"{"error":"rate_limited","error":"rate_limited"}"#,
        r#"{"error":"rate_limited","retry_after_s":null,"retry_after_s":19}"#,
    ] {
        assert_eq!(refusal(bad, Some("12")), INVALID_REPLY);
    }
}

#[test]
fn a_list_keeps_unreadable_rows_without_confusing_accounts_or_requests() {
    let list = |rows: &[Value]| wire::list(&reply(&json!({"adds": rows})), LIST_ACCOUNT);
    let mut rows = vec![add_row(LIST_ID)];
    for (i, (field, value)) in [
        ("platform", "new-os"),
        ("network", "new-network"),
        ("state", "new-state"),
        ("name", "invalid|name"),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("01R0R1N840Q8ZQJ9PJ4BEBPP3{i}");
        let mut row = add_row(&id);
        row[field] = json!(value);
        rows.push(row);
    }
    rows.push(add_row("not-a-canonical-id"));
    let last = "01R0R1N840Q8ZQJ9PJ4BEBPP40";
    rows.push(add_row(last));

    let got = list(&rows).unwrap();
    assert_eq!(got.len(), rows.len());
    assert!(matches!(&got[0], ListedAdd::Readable(add) if add.request_id == LIST_ID));
    assert!(matches!(&got[6], ListedAdd::Readable(add) if add.request_id == last));
    for (entry, expected) in got[1..5].iter().zip(&rows[1..5]) {
        assert!(
            matches!(entry, ListedAdd::Unreadable { request_id: Some(id) } if id == text(&expected["request_id"]))
        );
    }
    assert!(matches!(
        &got[5],
        ListedAdd::Unreadable { request_id: None }
    ));

    let mut bad = rows.clone();
    bad[1]["account"] = json!("01R0R1N840Q8ZQJ9PJ4BEBPP2A");
    assert_eq!(list(&bad).unwrap_err(), INVALID_REPLY);
    let mut bad = rows.clone();
    bad[1]["request_id"] = json!(LIST_ID);
    assert_eq!(list(&bad).unwrap_err(), INVALID_REPLY);
    let mut bad = rows.clone();
    bad[1]["platform"] = json!(2);
    assert_eq!(list(&bad).unwrap_err(), INVALID_REPLY);
    let mut bad = rows;
    bad[1].as_object_mut().unwrap().remove("state");
    assert_eq!(list(&bad).unwrap_err(), INVALID_REPLY);
    let bad = add_row(LIST_ID)
        .to_string()
        .replace("\"state\":", "\"state\":\"future\",\"state\":");
    let bad = CallAnswer {
        status: 200,
        retry_after: None,
        clock_ahead: None,
        body: Secret::new(format!(r#"{{"adds":[{bad}]}}"#)),
    };
    assert_eq!(wire::list(&bad, LIST_ACCOUNT).unwrap_err(), INVALID_REPLY);
}

#[test]
fn an_add_view_accepts_the_service_time_but_not_a_time_before_approval() {
    let mut add = add_row(LIST_ID);
    for works in ["123", "124", "1200123"] {
        add["works_at_ms"] = json!(works);
        let got = wire::action(&reply(&json!({"add": add})), LIST_ID).unwrap();
        assert_eq!(got.works_at_ms, works.parse::<u64>().unwrap());
    }
    add["works_at_ms"] = json!("122");
    assert_eq!(
        wire::action(&reply(&json!({"add": add})), LIST_ID).unwrap_err(),
        INVALID_REPLY
    );
}

/// The times in the list are the service's. Only with its clock can they be compared with what the phone has written down by its own.
#[tokio::test]
async fn the_list_says_what_time_it_is_at_the_service() {
    let (host, client) = server().await;
    let account = "01K00000000000000000000013";
    let body = r#"{"adds":[]}"#;
    let token = Secret::new("invented-token");
    let (_, answer) = tokio::join!(
        async {
            let (mut stream, head, _) = receive(&host).await;
            assert!(head.starts_with(&format!("GET {ROOT} ")));
            let response = format!(
                "HTTP/1.1 200 OK\r\nDate: Fri, 01 Jan 2027 12:00:00 GMT\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        },
        client.execute(
            &token,
            phone_add::Work::ListAdds {
                account: account.into(),
            },
        )
    );
    let Some(phone_add::Answer::Listed(Ok(listing))) = answer else {
        panic!("the list is empty and good");
    };
    assert!(listing.rows.is_empty());
    let noon = 1_798_804_800_000_u64;
    assert!(listing.service_ms.unwrap().abs_diff(noon) < 5_000);
}
