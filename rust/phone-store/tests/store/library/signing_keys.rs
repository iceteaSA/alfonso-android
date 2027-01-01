use cortexkit_trust::{KeyListState, TrustError, TrustRoot, VerifyingKey, issuer};
use fed_core::identity::{CloudSigner as _, DeviceKeypair};
use serde_json::json;

use super::Phone;

fn keys(seed: u8) -> DeviceKeypair {
    let mut bytes = [seed; 65];
    // The format of the library's own bytes.
    bytes[0] = 1;
    DeviceKeypair::from_secret_bytes(&bytes).unwrap()
}

/// Somebody who signs lists of keys, always with the same keys.
pub struct Signer(DeviceKeypair);

impl Signer {
    pub fn new() -> Self {
        Self(keys(7))
    }

    pub fn root(&self) -> TrustRoot {
        TrustRoot {
            key_id: "test-root".into(),
            public_key: VerifyingKey::from_bytes(&self.0.public_key().unwrap()).unwrap(),
        }
    }

    pub fn list(&self, sequence: u64) -> String {
        let hex = |bytes: &[u8]| {
            bytes
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        };
        let certifier = hex(&keys(8).public_key().unwrap());
        let document = json!({
            "format": "cortexkit-keys/v1", "issued_at": "2026-12-25T10:29:26Z",
            "keys": [{"key_id": "test-certifier", "public_key": certifier, "purpose": "account-key", "state": "active"}],
            "seq": sequence,
        })
        .to_string();
        let signature = self
            .0
            .sign(&issuer::signing_input(document.as_bytes()))
            .unwrap();
        json!({"key_id": self.root().key_id, "document": document, "signature": hex(&signature)})
            .to_string()
    }
}

#[test]
fn account_key_list_stays_new_after_sign_out() {
    let phone = Phone::new();
    let signer = Signer::new();
    let (root, list) = (signer.root(), |sequence| signer.list(sequence));
    let older = list(1);
    {
        let store = phone.start().signing_key_store(root.clone());
        let mut state = KeyListState::open(root.clone(), store, &[older.as_bytes()]).unwrap();
        state.accept(list(2).as_bytes()).unwrap();
    }
    drop(phone.folder.open().sent.start_over(None).unwrap());
    let store = phone.start().signing_key_store(root.clone());
    let mut state = KeyListState::open(root.clone(), store, &[older.as_bytes()]).unwrap();
    assert_eq!(state.current().unwrap().unwrap().seq(), 2);
    assert_eq!(state.accept(older.as_bytes()), Err(TrustError::OlderList));
    drop(state);

    drop(
        phone
            .folder
            .open()
            .sent
            .put_aside_without_account()
            .unwrap(),
    );
    let store = phone.start().signing_key_store(root.clone());
    let state = KeyListState::open(root, store, &[older.as_bytes()]).unwrap();
    assert_eq!(state.current().unwrap().unwrap().seq(), 2);
}

/// Neither signing out nor a file whose keys are gone may fail because of a list.
#[test]
fn a_list_that_cant_be_read_any_more_keeps_nobody_signed_in() {
    let phone = Phone::new();
    let breaks_a_list = || {
        drop(phone.start());
        phone
            .folder
            .sqlite("sent.db")
            .execute_batch(
                "INSERT INTO signing_key_lists
                 VALUES (CAST(x'FF' AS TEXT), zeroblob(32), 0, zeroblob(8), zeroblob(32), x'00')",
            )
            .unwrap();
    };
    breaks_a_list();
    drop(phone.folder.open().sent.start_over(None).unwrap());
    breaks_a_list();
    let sent = phone.folder.open().sent;
    drop(sent.put_aside_without_account().unwrap());
    drop(phone.start());
}
