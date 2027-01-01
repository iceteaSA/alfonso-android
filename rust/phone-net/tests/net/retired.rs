//! Proof-key retirement when the driver reads the pairing roster again.

use std::time::Duration;

use cortexkit_fed_client::{ClientStore as _, proof::PairingProofOutcome};
use phone_core::{Order, Report};
use phone_store::{ExactPairing, ExplicitRemoval, ForSent, ProofKey, Standing};

use crate::scene::Scene;

fn refresh(scene: &mut Scene) -> Vec<Report> {
    scene.order(Order::MembersChanged);
    // Let the refresh's blocking store read finish before draining the reports.
    scene.pass(Duration::from_millis(100));
    scene
        .all()
        .into_iter()
        .filter(|report| matches!(report, Report::Membership(_) | Report::ProofKeysAreOver))
        .collect()
}

fn paired() -> (Scene, ExactPairing, ProofKey) {
    let mut scene = Scene::still();
    scene.standing();
    let computer = scene.computer();
    scene.phone.pairs_without_address(&computer);
    let store = &scene.phone.store;
    let (membership, saved) = store.members().unwrap();
    let pairing = ExactPairing {
        file_name: scene.phone.sent.identity().name,
        computer: computer.key(),
        number: saved[0].pairing,
    };
    store
        .remember_pairing_binding(&pairing, "original pairing")
        .unwrap();
    let challenge = [7; 32];
    let proof = ProofKey {
        name: store.offer_proof_key(computer.key(), &challenge).unwrap(),
        computer: computer.key(),
        standing: Standing::Kept,
    };
    store
        .settle_proof_key(&challenge, PairingProofOutcome::Accepted)
        .unwrap();
    assert_eq!(store.proof_keys().unwrap(), std::slice::from_ref(&proof));
    assert_eq!(refresh(&mut scene), [Report::Membership(membership)]);
    (scene, pairing, proof)
}

fn remove_for_departure(scene: &Scene, pairing: &ExactPairing, proof: &ProofKey) {
    let store = &scene.phone.store;
    assert_eq!(
        store
            .remove_explicitly(pairing, &ForSent::default())
            .unwrap(),
        ExplicitRemoval::DepartureStored(pairing.number)
    );
    assert!(store.members().unwrap().0.computers.is_empty());
    assert_eq!(store.proof_keys().unwrap(), std::slice::from_ref(proof));
}

fn replace_pairing(scene: &mut Scene, pairing: &ExactPairing, proof: ProofKey) {
    let store = &scene.phone.store;
    store.pin_peer(pairing.computer).unwrap();
    let (membership, saved) = store.members().unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].key, pairing.computer);
    assert!(saved[0].pairing > pairing.number);
    assert_eq!(
        store.proof_keys().unwrap(),
        [ProofKey {
            standing: Standing::ToDelete,
            ..proof
        }]
    );
    assert_eq!(
        refresh(scene),
        [Report::Membership(membership), Report::ProofKeysAreOver],
        "the replacement retired the old departure proof"
    );
    assert!(
        refresh(scene).is_empty(),
        "the pairing did not change again"
    );
}

#[test]
fn a_replacement_retires_the_proof_after_the_driver_saw_the_removal() {
    let (mut scene, pairing, proof) = paired();
    remove_for_departure(&scene, &pairing, &proof);
    let (membership, _) = scene.phone.store.members().unwrap();
    assert_eq!(refresh(&mut scene), [Report::Membership(membership)]);
    replace_pairing(&mut scene, &pairing, proof);
}

#[test]
fn a_replacement_retires_the_proof_before_the_driver_saw_the_removal() {
    let (mut scene, pairing, proof) = paired();
    remove_for_departure(&scene, &pairing, &proof);
    replace_pairing(&mut scene, &pairing, proof);
}

#[test]
fn an_unchanged_roster_does_not_repeat_the_signal_for_a_lost_pairing() {
    let (mut scene, pairing, proof) = paired();
    let store = &scene.phone.store;
    store.unpair(pairing.computer, &ForSent::default()).unwrap();
    let (membership, _) = store.members().unwrap();
    assert_eq!(
        store.proof_keys().unwrap(),
        [ProofKey {
            standing: Standing::ToDelete,
            ..proof
        }]
    );
    assert_eq!(
        refresh(&mut scene),
        [Report::Membership(membership), Report::ProofKeysAreOver]
    );
    assert!(refresh(&mut scene).is_empty());
}
