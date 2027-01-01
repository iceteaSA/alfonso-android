//! The client library's part of `sent.db`. The library brings tests of its own for most rules; see `rules`. The others are
//! here by hand.

pub mod full;
pub mod killed;
pub mod starting_over;

mod account;
pub mod adding;
mod alert_keys;
mod approvals;
mod bindings;
mod checklists;
mod computers;
mod damage;
mod departures;
mod log;
mod noticed;
mod proof_keys;
mod reservations;
mod reviewed;
mod rules;
mod runs;
mod scoped_view;
pub mod signing_keys;
mod tidy;

use std::num::NonZeroU64;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use cortexkit_fed_client::approvals::PhoneRegistration;
use cortexkit_fed_client::control::RegistryUpdateView;
use cortexkit_fed_client::proof::PairingProofOutcome;
use cortexkit_fed_client::remote_pairing::{
    PairingClaim, PairingReceipt, PairingRecord, PairingStart, RemotePairingStore as _,
};
use cortexkit_fed_client::{ClientStore as _, PeerEpoch, SettlementTransition};
use fed_core::frame::{CallFrameKind, EffectRef};
use fed_core::identity::PublicKey;
use fed_core::rdv::{AccountSigningKeyPin, LocalTombstoneRecord, RegistryChange, RegistryRow};
use fed_core::remote_pair::{Attempt, Binding, Class, ConfirmerName, Window};
use phone_store::{Clock, LibraryStore, Sent};

use crate::support::*;

pub const HOUR: i64 = 60 * 60 * 1_000;
pub const DAY: i64 = 24 * HOUR;
/// When the clock of a test begins: a day in December 2026.
pub const BEGINNING: i64 = 1_798_000_000_000;
pub const ACCOUNT: &str = "an account";

/// A folder and two clocks that stand still until a test moves them.
pub struct Phone {
    pub folder: Folder,
    real: Arc<AtomicI64>,
    /// In milliseconds since `began`.
    steady: Arc<AtomicU64>,
    began: Instant,
}

impl Phone {
    pub fn new() -> Self {
        Self {
            folder: Folder::new(),
            real: Arc::new(AtomicI64::new(BEGINNING)),
            steady: Arc::default(),
            began: Instant::now(),
        }
    }

    /// The library's part as after a start of the app, with the key open.
    pub fn start(&self) -> LibraryStore {
        let sent = self.folder.open().sent;
        unlock(&sent);
        self.library(Arc::new(sent))
    }

    pub fn library(&self, sent: Arc<Sent>) -> LibraryStore {
        let (steady, began) = (self.steady.clone(), self.began);
        LibraryStore::with_steady_clock(
            sent,
            self.clock(),
            Arc::new(move || began + Duration::from_millis(steady.load(Ordering::Relaxed))),
        )
    }

    pub fn clock(&self) -> Clock {
        let real = self.real.clone();
        Arc::new(move || real.load(Ordering::Relaxed))
    }

    pub fn now(&self) -> i64 {
        self.real.load(Ordering::Relaxed)
    }

    /// Time passes, as it should.
    pub fn wait(&self, time: i64) {
        self.steady.fetch_add(time as u64, Ordering::Relaxed);
        self.jump(time);
    }

    /// Only the time of day changes, because somebody has set it.
    pub fn jump(&self, time: i64) {
        self.real.fetch_add(time, Ordering::Relaxed);
    }
}

/// The key of an invented computer.
pub fn key(number: i64) -> PublicKey {
    let mut bytes = [9; 32];
    bytes[..8].copy_from_slice(&number.to_le_bytes());
    PublicKey::try_from_bytes(bytes).unwrap()
}

pub fn peer(number: i64, epoch: &str) -> PeerEpoch {
    PeerEpoch {
        fingerprint: key(number).fingerprint(),
        incarnation: "its incarnation".into(),
        ledger_epoch: epoch.into(),
    }
}

/// Records a new change, as the library does before it sends one.
pub fn intent(store: &LibraryStore, peer: &PeerEpoch) -> EffectRef {
    let effect = EffectRef {
        incarnation: store.local_identity().unwrap().incarnation,
        seq: store.next_sequence().unwrap(),
    };
    store
        .record_intent(peer, &effect, "room", "rename")
        .unwrap();
    effect
}

pub fn answer(store: &LibraryStore, effect: &EffectRef, body: &[u8]) -> SettlementTransition {
    store
        .settle_recorded(effect, CallFrameKind::Response, body, false)
        .unwrap()
}

pub fn row(computer: PublicKey, name: &str) -> RegistryRow {
    RegistryRow {
        x25519_pubkey_hex: computer.to_hex(),
        ed25519_pubkey_hex: "11".repeat(32),
        name: name.into(),
        platform: "linux".into(),
        capabilities: vec!["fed-serve".into()],
        candidates: vec![],
        last_seen_ms: 1_u64.into(),
        online: true,
        reenrolled_after_tombstone: false,
        enrollment_id: "enrollment-1".into(),
        supersession_generation: Some(1_u64.into()),
    }
}

/// The row of a computer that has joined the account again.
pub fn new_row(computer: PublicKey, name: &str, lineage: u64) -> RegistryRow {
    RegistryRow {
        reenrolled_after_tombstone: true,
        supersession_generation: Some(lineage.into()),
        ..row(computer, name)
    }
}

pub fn list(rows: Vec<RegistryRow>) -> RegistryUpdateView {
    RegistryUpdateView::Snapshot {
        server_seq: 1,
        rows,
        retained: Default::default(),
    }
}

pub fn delta(row: RegistryRow) -> RegistryUpdateView {
    RegistryUpdateView::Delta {
        server_seq: 2,
        change: RegistryChange::Updated,
        row,
    }
}

pub fn removal(computer: PublicKey, generation: u64) -> RegistryUpdateView {
    RegistryUpdateView::Tombstone(LocalTombstoneRecord {
        x25519_pubkey_hex: computer.to_hex(),
        enrollment_id: "enrollment-1".into(),
        generation: generation.into(),
        supersession_generation: Some((generation + 1).into()),
        issued_at_ms: 1_u64.into(),
    })
}

/// Brings a pairing to its receipt, in the steps of the library.
pub fn reach_receipt(
    store: &LibraryStore,
    computer: PublicKey,
    matched_at: SystemTime,
) -> PairingReceipt {
    let start = PairingStart {
        id: [3; 32],
        target: computer,
        class: Class::App,
    };
    store.begin_pairing(start).unwrap();
    let window = Window {
        id: [4; 16],
        generation: NonZeroU64::new(u64::MAX).unwrap(),
    };
    let claim = PairingClaim {
        start,
        binding: Binding {
            window,
            class: Class::App,
            confirmer_key: [5; 32],
            confirmer_name: ConfirmerName::new("Studio".into()).unwrap(),
        },
        handshake_hash: [6; 32],
    };
    let receipt = PairingReceipt {
        start,
        attempt: Attempt {
            window,
            transcript_hash: [7; 32],
        },
        matched_at,
    };
    let steps = [
        PairingRecord::Pending(start),
        PairingRecord::Claimed(claim.clone()),
        PairingRecord::Consumed(claim),
        PairingRecord::Matched(receipt),
    ];
    for step in steps.windows(2) {
        let replaced = store.replace_pairing(&step[0], Some(step[1].clone()));
        assert!(replaced.unwrap());
    }
    receipt
}

pub fn pair(store: &LibraryStore, computer: PublicKey, machine_id: [u8; 16]) {
    let receipt = reach_receipt(store, computer, SystemTime::now());
    let granted = store.commit_pairing_grant_with_machine_id(&receipt, Some(&machine_id));
    assert!(granted.unwrap());
}

/// The challenge of an invented pairing.
pub fn challenge(number: i64) -> [u8; 32] {
    let mut bytes = [7; 32];
    bytes[..8].copy_from_slice(&number.to_le_bytes());
    bytes
}

/// Makes a key for the proof and keeps it, as a pairing that succeeds does. Each needs a number of its own.
pub fn prove(store: &LibraryStore, computer: PublicKey, number: i64) -> String {
    let name = store.offer_proof_key(computer, &challenge(number)).unwrap();
    let accepted = PairingProofOutcome::Accepted;
    store
        .settle_proof_key(&challenge(number), accepted)
        .unwrap();
    name
}

/// A token of the service's kind. Its first part names the account, and nobody here checks the second one.
pub fn token(account: &str, seal: &str) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let claims = format!(r#"{{"account_id":"{account}"}}"#);
    let mut text = String::new();
    for three in claims.as_bytes().chunks(3) {
        let bits = (0..3).fold(0, |bits, at| {
            bits << 8 | u32::from(three.get(at).copied().unwrap_or(0))
        });
        for letter in 0..=three.len() {
            text.push(LETTERS[(bits >> (18 - 6 * letter)) as usize & 63] as char);
        }
    }
    format!("{text}.{seal}")
}

/// The registration of an invented approval key.
pub fn registration() -> PhoneRegistration {
    PhoneRegistration {
        account: "ada".to_owned(),
        lifecycle_generation: "1".to_owned(),
        device_id: key(9).to_hex(),
        approval_generation: "1".to_owned(),
        phone_key_id: "Pudding has a key".to_owned(),
        p256_pubkey_hex: "04".repeat(65),
    }
}

pub fn pin(name: &str) -> AccountSigningKeyPin {
    AccountSigningKeyPin {
        key_id: name.into(),
        ed25519_pubkey_hex: "22".repeat(32),
    }
}

/// Which of the crate's own errors is inside one that the library gets.
pub fn inner(error: cortexkit_fed_client::StoreError) -> Option<phone_store::Error> {
    match error {
        cortexkit_fed_client::StoreError::Backend(error) => {
            error.downcast().ok().map(|error| *error)
        }
        cortexkit_fed_client::StoreError::Unsupported => None,
    }
}
