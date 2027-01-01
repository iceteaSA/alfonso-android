use phone_wire::{ProofReason, ProofState, read_own_proof};
use serde_json::json as value;

use super::{bytes, json, sample};

#[test]
fn every_recorded_answer_is_known() {
    check_recorded_answers("1.1", sample!("android-proof-v1.1/own-proof-read.json"));
    check_recorded_answers("1.2", sample!("android-proof-v1.2/own-proof-read.json"));
}

fn check_recorded_answers(version: &str, recording: &str) {
    use ProofReason as Reason;
    use ProofState as State;

    let cases = json(recording);
    let cases = cases["cases"].as_array().unwrap();
    let mut expected = vec![
        ("no_proof", State::NoProof, None, false),
        ("waiting", State::Waiting, Some(Reason::ListTooOld), false),
        ("accepted", State::Accepted, None, true),
        (
            "accepted_session_without_proof",
            State::Accepted,
            None,
            false,
        ),
        ("withdrawn", State::Withdrawn, Some(Reason::Revoked), false),
        (
            "refused_unlocked",
            State::Refused,
            Some(Reason::Unlocked),
            false,
        ),
        (
            "refused_not_hardware",
            State::Refused,
            Some(Reason::NotHardware),
            false,
        ),
        (
            "refused_revoked",
            State::Refused,
            Some(Reason::Revoked),
            false,
        ),
        (
            "refused_other_app",
            State::Refused,
            Some(Reason::OtherApp),
            false,
        ),
        (
            "refused_invalid",
            State::Refused,
            Some(Reason::Invalid),
            false,
        ),
        (
            "refused_list_too_old",
            State::Refused,
            Some(Reason::ListTooOld),
            false,
        ),
        ("iphone", State::Accepted, None, false),
    ];
    if version == "1.2" {
        expected.push(("iphone_vault_held", State::Accepted, None, false));
    }
    assert_eq!(cases.len(), expected.len());
    for (case, (id, state, reason, session_proven)) in cases.iter().zip(expected) {
        assert_eq!(case["id"], id);
        let proof = read_own_proof(&bytes(&case["reply"])).unwrap();
        assert_eq!(proof.state, state, "{id}");
        assert_eq!(proof.reason, reason, "{id}");
        assert_eq!(proof.session_proven, Some(session_proven), "{id}");
        assert_eq!(proof.vault_held, id == "iphone_vault_held", "{id}");
    }
}

#[test]
fn only_boolean_true_means_the_vault_is_held() {
    for member in [
        value!(null),
        value!(false),
        value!("true"),
        value!(1),
        value!({}),
        value!([]),
    ] {
        let reply = value!({"state": "none", "vault_held": member});
        assert!(!read_own_proof(&bytes(&reply)).unwrap().vault_held);
    }
    let reply = value!({"state": "none", "vault_held": true});
    assert!(read_own_proof(&bytes(&reply)).unwrap().vault_held);
}

#[test]
fn an_older_and_a_newer_computer_can_be_read() {
    let older = read_own_proof(&bytes(&value!({"state": "accepted"}))).unwrap();
    assert_eq!(older.session_proven, None);
    let newer = value!({"state": "on_hold", "reason": "moon", "session_proven": false});
    let newer = read_own_proof(&bytes(&newer)).unwrap();
    assert_eq!(newer.state, ProofState::Other("on_hold".into()));
    assert_eq!(newer.reason, Some(ProofReason::Other("moon".into())));
    assert!(read_own_proof(b"[]").is_err());
    assert!(read_own_proof(b"{}").is_err());
}
