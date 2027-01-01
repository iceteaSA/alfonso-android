use std::sync::Arc;

use cortexkit_trust::{TrustRoot, VerifyingKey, issuer};
use fed_core::{
    identity::{CloudSigner as _, DeviceKeypair},
    rdv::AccountSigningKeyPin,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::service::{ACCOUNT, FakeService};
use crate::{SigningKeys, computer::lock};

/// Where the phone asks for a newer list if the key that signed the account certificate is missing.
pub const KEY_LIST_ROUTE: &str = "/.well-known/cortexkit-keys.json";
const ROOT: &str = "test-fleet-root";
const FORMAT: &str = "ck-account-key/v1";

/// What the fake service puts in the certificate part of an active enrollment reply.
#[derive(Clone, Copy, Default)]
pub enum Certificate {
    /// A valid proof for the account and its key.
    #[default]
    Good,
    /// No certificate, even though the phone asked for one.
    Missing,
    /// A valid proof for a different account.
    OtherAccount,
    /// A proof whose signature no longer matches the document.
    WrongSignature,
}

pub(super) struct ProofKeys {
    root: DeviceKeypair,
    certifiers: [DeviceKeypair; 2],
}

impl ProofKeys {
    pub fn new() -> Self {
        let generate = || DeviceKeypair::generate().expect("the system has random numbers");
        Self {
            root: generate(),
            certifiers: [generate(), generate()],
        }
    }

    pub fn root(&self) -> TrustRoot {
        let bytes = self.root.public_key().expect("a key in memory works");
        TrustRoot {
            key_id: ROOT.into(),
            public_key: VerifyingKey::from_bytes(&bytes).expect("valid test root"),
        }
    }

    pub fn list(&self, sequence: usize) -> String {
        let keys: Vec<_> = self.certifiers[..sequence]
            .iter()
            .enumerate()
            .map(|(i, key)| {
                json!({
                    "key_id": certifier(i),
                    "public_key": hex::encode(key.public_key().expect("a key in memory works")),
                    "purpose": "account-key", "state": "active",
                })
            })
            .collect();
        let document = json!({
            "format": "cortexkit-keys/v1", "issued_at": "2026-12-25T10:29:26Z",
            "keys": keys, "seq": sequence,
        })
        .to_string();
        let signature = self
            .root
            .sign(&issuer::signing_input(document.as_bytes()))
            .expect("a key in memory works");
        json!({"key_id": ROOT, "document": document, "signature": hex::encode(signature)})
            .to_string()
    }

    pub fn certificate(
        &self,
        variant: Certificate,
        newer: bool,
        pin: &AccountSigningKeyPin,
    ) -> Option<Value> {
        let account = match variant {
            Certificate::Missing => return None,
            Certificate::OtherAccount => "01JFAKEACCT000000000000001",
            _ => ACCOUNT,
        };
        let index = usize::from(newer);
        let document = json!({
            "account_id": account, "format": FORMAT, "key_id": pin.key_id, "public_key": pin.ed25519_pubkey_hex,
        }).to_string();
        let mut bytes = FORMAT.as_bytes().to_vec();
        bytes.push(0);
        bytes.extend(Sha256::digest(document.as_bytes()));
        let mut signature = self.certifiers[index]
            .sign(&bytes)
            .expect("a key in memory works");
        if matches!(variant, Certificate::WrongSignature) {
            signature[0] ^= 1;
        }
        Some(
            json!({"key_id": certifier(index), "document": document, "signature": hex::encode(signature)}),
        )
    }
}

fn certifier(index: usize) -> String {
    format!("test-certifier-{index}")
}

impl FakeService {
    /// The initial list and root for phones talking to this service.
    pub fn signing_keys(&self) -> SigningKeys {
        let keys = &self.0.proof_keys;
        SigningKeys::for_service(
            &self.url(),
            keys.root(),
            Arc::from(keys.list(1).into_bytes()),
        )
        .expect("valid test list")
    }

    /// The public half of this service's list-signing key.
    pub fn signing_root(&self) -> TrustRoot {
        self.0.proof_keys.root()
    }

    /// The signed list with either one certifier (sequence 1) or both (sequence 2).
    pub fn signing_list(&self, sequence: usize) -> String {
        self.0.proof_keys.list(sequence)
    }

    /// Uses the second certifier, which the phone only gets by reading the list anew.
    pub fn uses_new_certifier(&self, newer: bool) {
        lock(&self.0.state).accounts.newer_certifier = newer;
    }

    /// Changes the proof without changing the saved enrollment or otherwise altering the reply.
    pub fn presents_certificate(&self, variant: Certificate) {
        lock(&self.0.state).accounts.certificate = variant;
    }
}
