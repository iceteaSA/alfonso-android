//! The SDK sees only the reserved peer, but can finish that peer's effects after trust ends.

use cortexkit_fed_client::{ClientStore, CredentialStore as _, SendLogState, UnrecordedSettlement};
use phone_store::{
    DepartureReservation, DepartureState, DepartureView, ExactPairing, ForSent, Standing,
};

use super::*;

const MACHINE: [u8; 16] = [8; 16];
const OLDER: &str = "192.0.2.1:9444";
const NEWER: &str = "192.0.2.2:9444";

struct Setup {
    phone: Phone,
    sent: Arc<Sent>,
    store: Arc<LibraryStore>,
    pairing: ExactPairing,
    proof: String,
}

impl Setup {
    fn new(machine: Option<[u8; 16]>) -> Self {
        let phone = Phone::new();
        let sent = Arc::new(phone.folder.open().sent);
        unlock(&sent);
        let store = Arc::new(phone.library(sent.clone()));
        store
            .publish_sign_in(token("ada", "seal"), pin("ada"))
            .unwrap();
        let computer = key(1);
        store.pin_peer(computer).unwrap();
        if let Some(id) = machine {
            store.keep_first_machine_id(computer, &id).unwrap();
        }
        store.learn_address(computer, OLDER).unwrap();
        store.learn_address(computer, NEWER).unwrap();
        let proof = prove(&store, computer, 1);
        let pairing = ExactPairing {
            file_name: sent.identity().name,
            computer,
            number: store.computers().unwrap()[0].pairing,
        };
        store
            .remember_pairing_binding(&pairing, "original pairing")
            .unwrap();
        Self {
            phone,
            sent,
            store,
            pairing,
            proof,
        }
    }

    fn reserve(&self) -> DepartureReservation {
        let removal = self
            .store
            .remove_explicitly(&self.pairing, &ForSent::default())
            .unwrap();
        assert_eq!(
            removal,
            phone_store::ExplicitRemoval::DepartureStored(self.pairing.number)
        );
        self.store
            .reserve_departure(&self.pairing)
            .unwrap()
            .unwrap()
    }

    fn assert_retained(&self) {
        let db = self.phone.folder.sqlite("sent.db");
        let attempt: i64 = db
            .query_row(
                "SELECT attempt FROM departures WHERE computer = ?1",
                [self.pairing.computer.to_hex()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(attempt, 1);
        let keys = self.store.proof_keys().unwrap();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].name, self.proof);
        assert_eq!(keys[0].standing, Standing::Kept);
        assert_eq!(self.store.proof_key(self.pairing.computer).unwrap(), None);
    }
}

fn assert_trust_ended(view: &DepartureView, computer: PublicKey) {
    assert!(!view.is_pinned(computer).unwrap());
    assert!(view.peer_machine_id(computer).is_err());
    assert!(view.direct_addresses(computer).is_err());
    assert!(view.proof_key(computer).is_err());
    assert!(
        view.record_intent(
            &peer(1, "epoch"),
            &new_effect(view),
            "callosum",
            "callosum.phone_leave"
        )
        .is_err()
    );
}

fn new_effect(store: &impl ClientStore) -> EffectRef {
    EffectRef {
        incarnation: store.local_identity().unwrap().incarnation,
        seq: store.next_sequence().unwrap(),
    }
}

#[test]
fn a_departure_cannot_begin_an_unrelated_change_for_its_own_peer() {
    let setup = Setup::new(None);
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let own = peer(1, "epoch");
    for (module, name) in [
        ("callosum", "callosum.phone_rename"),
        ("callosum", "phone_leave"),
        ("another", "callosum.phone_leave"),
    ] {
        let effect = new_effect(&view);
        assert!(view.record_intent(&own, &effect, module, name).is_err());
        assert!(setup.store.effect(&effect).unwrap().is_none());
    }
}

#[test]
fn a_departure_cannot_use_an_unavailable_proof_after_reservation() {
    let setup = Setup::new(Some(MACHINE));
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let db = setup.phone.folder.sqlite("sent.db");
    for sql in [
        "UPDATE release_keys SET standing = 'to_delete'",
        "DELETE FROM release_keys",
    ] {
        assert_eq!(db.execute(sql, []).unwrap(), 1);
        assert_trust_ended(&view, setup.pairing.computer);
        assert!(setup.store.departure_view(&held).unwrap().is_none());
    }
}

#[test]
fn a_live_departure_has_its_own_trust_and_no_authority_over_other_peers() {
    fn sdk_store<S: ClientStore + Send + Sync + 'static>(_: &S) {}

    let setup = Setup::new(Some(MACHINE));
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    sdk_store(&view);
    let computer = setup.pairing.computer;
    assert!(view.is_pinned(computer).unwrap());
    assert!(!setup.store.is_pinned(computer).unwrap());
    assert_eq!(setup.store.peer_machine_id(computer).unwrap(), None);
    assert_eq!(setup.store.proof_key(computer).unwrap(), None);
    assert_eq!(view.peer_machine_id(computer).unwrap(), Some(MACHINE));
    assert_eq!(view.direct_addresses(computer).unwrap(), [NEWER, OLDER]);
    assert_eq!(view.proof_key(computer).unwrap(), setup.proof);
    assert!(view.pin_peer(computer).is_err());
    view.keep_first_machine_id(computer, &[1; 16]).unwrap();
    assert_eq!(view.peer_machine_id(computer).unwrap(), Some(MACHINE));

    let other = key(2);
    setup.store.pin_peer(other).unwrap();
    assert!(!view.is_pinned(other).unwrap());
    assert!(view.peer_machine_id(other).is_err());
    assert!(view.direct_addresses(other).is_err());
    assert!(view.proof_key(other).is_err());
    assert!(view.keep_first_machine_id(other, &MACHINE).is_err());
    assert_eq!(setup.store.peer_machine_id(other).unwrap(), None);
    assert!(view.is_tombstoned(other).is_err());
    assert!(view.pin_peer(other).is_err());
    assert!(view.pin_peer(key(3)).is_err());
    assert!(!setup.store.is_pinned(key(3)).unwrap());
}

#[test]
fn the_first_hello_cannot_write_a_missing_machine_id() {
    let setup = Setup::new(None);
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let computer = setup.pairing.computer;
    assert_eq!(view.peer_machine_id(computer).unwrap(), None);
    view.keep_first_machine_id(computer, &MACHINE).unwrap();
    assert_eq!(view.peer_machine_id(computer).unwrap(), None);
    setup.store.pin_peer(computer).unwrap();
    assert_trust_ended(&view, computer);
    view.keep_first_machine_id(computer, &MACHINE).unwrap();
    assert_eq!(setup.store.peer_machine_id(computer).unwrap(), None);
}

#[test]
fn the_view_can_recover_only_its_peers_effects_even_after_release() {
    let setup = Setup::new(None);
    let own = peer(1, "epoch");
    let other = peer(2, "epoch");
    let open = intent(&setup.store, &own);
    let other_open = intent(&setup.store, &other);
    setup
        .store
        .poison_epoch(&own.fingerprint, "older epoch", "lost log")
        .unwrap();
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let sent = new_effect(&view);
    assert!(setup.store.effect(&sent).unwrap().is_none());
    assert!(view.effect(&sent).is_err());
    assert!(
        view.settle_recorded(&sent, CallFrameKind::Response, b"missing", false)
            .is_err()
    );
    assert!(
        view.settle_without_outcome(&sent, UnrecordedSettlement::NotSent)
            .is_err()
    );
    assert!(setup.store.effect(&sent).unwrap().is_none());
    assert_eq!(sent.incarnation, setup.sent.identity().name);
    assert_eq!(
        view.local_identity().unwrap().ledger_epoch,
        setup.sent.identity().epoch
    );
    assert_eq!(setup.store.next_sequence().unwrap(), sent.seq + 1);
    assert_eq!(
        view.next_catalog_generation().unwrap() + 1,
        setup.store.next_catalog_generation().unwrap()
    );
    view.record_intent(&own, &sent, "callosum", "callosum.phone_leave")
        .unwrap();
    assert!(matches!(
        setup.store.effect(&sent).unwrap().unwrap().state,
        SendLogState::Unsettled
    ));
    let refused = new_effect(&view);
    assert!(
        view.record_intent(&other, &refused, "callosum", "callosum.phone_leave")
            .is_err()
    );
    assert!(setup.store.effect(&refused).unwrap().is_none());

    for ended in [false, true] {
        assert_eq!(view.is_pinned(setup.pairing.computer).unwrap(), !ended);
        assert!(view.effect(&other_open).is_err());
        assert!(
            view.settle_recorded(&other_open, CallFrameKind::Response, b"other", false)
                .is_err()
        );
        assert!(
            view.settle_without_outcome(&other_open, UnrecordedSettlement::NotSent)
                .is_err()
        );
        assert!(view.unsettled(&other.fingerprint).is_err());
        assert!(view.has_unsettled(&other.fingerprint).is_err());
        assert!(view.recorded_sentinel(&other.fingerprint, "epoch").is_err());
        assert!(view.settled_watermark(&other.fingerprint).is_err());
        assert!(view.is_epoch_poisoned(&other.fingerprint, "epoch").is_err());
        assert!(
            view.poison_epoch(&other.fingerprint, "epoch", "not ours")
                .is_err()
        );
        assert!(matches!(
            setup.store.effect(&other_open).unwrap().unwrap().state,
            SendLogState::Unsettled
        ));
        assert!(
            !setup
                .store
                .is_epoch_poisoned(&other.fingerprint, "epoch")
                .unwrap()
        );
        if !ended {
            // End trust without touching the send log; run the other-peer checks again afterwards.
            setup.phone.wait(30 * DAY);
        }
    }
    held.release();
    assert_trust_ended(&view, setup.pairing.computer);
    assert!(
        view.record_intent(&own, &refused, "callosum", "callosum.phone_leave")
            .is_err()
    );
    assert!(setup.store.effect(&refused).unwrap().is_none());
    assert_eq!(
        view.unsettled(&own.fingerprint)
            .unwrap()
            .into_iter()
            .map(|row| row.seq)
            .collect::<Vec<_>>(),
        [open.seq, sent.seq]
    );
    assert!(view.has_unsettled(&own.fingerprint).unwrap());
    assert!(
        view.is_epoch_poisoned(&own.fingerprint, "older epoch")
            .unwrap()
    );
    view.poison_epoch(&own.fingerprint, "another epoch", "lost log")
        .unwrap();
    assert!(
        setup
            .store
            .is_epoch_poisoned(&own.fingerprint, "another epoch")
            .unwrap()
    );
    assert_eq!(
        view.settle_recorded(&open, CallFrameKind::Response, b"answer", false)
            .unwrap(),
        SettlementTransition::Applied
    );
    assert!(
        matches!(view.effect(&open).unwrap().unwrap().state, SendLogState::Recorded { body: Some(body), .. } if body == b"answer")
    );
    assert_eq!(
        view.recorded_sentinel(&own.fingerprint, "epoch").unwrap(),
        Some(open.clone())
    );
    assert_eq!(
        view.settled_watermark(&own.fingerprint).unwrap(),
        Some(open)
    );
    assert_eq!(
        view.settle_without_outcome(&sent, UnrecordedSettlement::NotSent)
            .unwrap(),
        SettlementTransition::Applied
    );
    assert!(matches!(
        setup.store.effect(&sent).unwrap().unwrap().state,
        SendLogState::NotSent
    ));
    assert!(!view.has_unsettled(&own.fingerprint).unwrap());
    assert_eq!(
        view.settled_watermark(&own.fingerprint).unwrap(),
        Some(sent)
    );

    let computer = setup.pairing.computer;
    assert!(!view.is_tombstoned(computer).unwrap());
    setup
        .store
        .apply_unverified("ada", &removal(computer, 1))
        .unwrap();
    assert!(view.is_tombstoned(computer).unwrap());
    assert!(setup.store.is_tombstoned(computer).unwrap());
}

#[test]
fn trust_ends_at_expiry_while_the_reservation_and_key_stay_held() {
    let setup = Setup::new(Some(MACHINE));
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let computer = setup.pairing.computer;
    setup.phone.wait(30 * DAY - 1);
    assert!(view.is_pinned(computer).unwrap());
    assert_eq!(view.proof_key(computer).unwrap(), setup.proof);
    setup.phone.wait(1);
    assert_trust_ended(&view, computer);
    assert!(setup.store.departure_view(&held).unwrap().is_none());
    assert_eq!(
        setup.store.list_departures(None).unwrap()[0].state,
        DepartureState::InFlight
    );
    setup.assert_retained();
}

#[test]
fn signing_in_to_another_account_ends_trust_without_releasing_the_key() {
    let setup = Setup::new(Some(MACHINE));
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    setup
        .store
        .publish_sign_in(token("ada", "new seal"), pin("ada"))
        .unwrap();
    assert!(view.is_pinned(setup.pairing.computer).unwrap());
    setup
        .store
        .publish_sign_in(token("bea", "seal"), pin("bea"))
        .unwrap();
    assert_eq!(setup.store.own_account().unwrap().as_deref(), Some("bea"));
    assert_trust_ended(&view, setup.pairing.computer);
    assert!(setup.store.departure_view(&held).unwrap().is_none());
    setup.assert_retained();
}

#[test]
fn an_unreadable_account_ends_trust_without_releasing_the_key() {
    let setup = Setup::new(Some(MACHINE));
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let db = setup.phone.folder.sqlite("sent.db");
    db.execute("UPDATE account SET content = x'00'", [])
        .unwrap();
    assert_eq!(
        setup.store.own_account(),
        Err(phone_store::Error::SealBroken)
    );
    assert_trust_ended(&view, setup.pairing.computer);
    assert!(setup.store.departure_view(&held).unwrap().is_none());
    setup.assert_retained();
}

#[test]
fn trust_requires_the_exact_in_flight_row() {
    let setup = Setup::new(None);
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let db = setup.phone.folder.sqlite("sent.db");
    let computer = setup.pairing.computer;

    // Keep ownership live while checking that each of the durable fields is required independently.
    for (break_row, restore_row) in [
        ("pairing = pairing + 1", "pairing = pairing - 1"),
        ("attempt = attempt + 1", "attempt = attempt - 1"),
        ("state = 'unknown'", "state = 'in_flight'"),
        ("account = 'bea'", "account = 'ada'"),
    ] {
        db.execute(&format!("UPDATE departures SET {break_row}"), [])
            .unwrap();
        assert_trust_ended(&view, computer);
        assert!(setup.store.departure_view(&held).unwrap().is_none());
        db.execute(&format!("UPDATE departures SET {restore_row}"), [])
            .unwrap();
        assert!(view.is_pinned(computer).unwrap());
    }
}

#[test]
fn release_and_drop_end_trust_before_expiry() {
    for release in [true, false] {
        let setup = Setup::new(None);
        let held = setup.reserve();
        let view = setup.store.departure_view(&held).unwrap().unwrap();
        assert!(view.is_pinned(setup.pairing.computer).unwrap());
        if release {
            held.release();
        } else {
            drop(held);
        }
        assert_trust_ended(&view, setup.pairing.computer);
        setup.assert_retained();
        assert_eq!(
            setup.store.list_departures(None).unwrap()[0].state,
            DepartureState::Unknown
        );
    }
}

#[test]
fn reopening_does_not_restore_view_authority_to_an_old_reservation() {
    let setup = Setup::new(None);
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    assert!(view.is_pinned(setup.pairing.computer).unwrap());
    drop(view);
    let Setup {
        phone,
        store,
        sent,
        pairing,
        ..
    } = setup;
    drop(store);
    drop(sent);

    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = Arc::new(phone.library(sent));
    let found = store.list_departures(None).unwrap();
    assert_eq!(found[0].pairing, pairing);
    assert_eq!(found[0].state, DepartureState::Unknown);
    assert!(store.departure_view(&held).unwrap().is_none());
    assert!(!store.is_pinned(pairing.computer).unwrap());
}

#[test]
fn a_view_keeps_the_library_open_without_taking_an_extra_sent_reference() {
    let setup = Setup::new(None);
    let held = setup.reserve();
    let view = setup.store.departure_view(&held).unwrap().unwrap();
    let Setup {
        phone,
        store,
        sent,
        pairing,
        ..
    } = setup;
    assert_eq!(Arc::strong_count(&sent), 2);

    // Sign-out must take the library before taking Sent. A live view makes that first step fail,
    // with the same library to put back into the open store.
    let Err(store) = Arc::try_unwrap(store) else {
        panic!("a view must keep the original library open")
    };
    assert_eq!(store.own_account().unwrap().as_deref(), Some("ada"));
    assert_eq!(sent.identity().name, pairing.file_name);
    assert!(view.is_pinned(pairing.computer).unwrap());
    assert_eq!(
        phone.folder.try_open().err(),
        Some(phone_store::Error::InUse)
    );
    drop(view);
    drop(Arc::try_unwrap(store).unwrap());
    let sent = Arc::into_inner(sent).unwrap().start_over(None).unwrap();
    assert_ne!(sent.identity().name, pairing.file_name);
    drop(held);
}
