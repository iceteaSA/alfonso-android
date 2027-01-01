use cortexkit_fed_client::ClientStore as _;
use cortexkit_fed_client::proof::PairingProofOutcome;
use phone_core::{Kind, LookNumber, OnLeaving, Order, SessionId};
use phone_store::{ExactPairing, PairingBinding, public_key};
use serde_json::{Value, json};

use super::{LOOK, REGISTER, SECOND, Sort, World};
mod page;
use crate::asked::answered;
use crate::entrance::with_store;
use crate::truth::{At, key_of};

const REMOTE_ID: &str = "pairing-0:1";

fn waiting(count: usize) -> World {
    waiting_with_proof(count, true)
}

fn waiting_with_proof(count: usize, proven: bool) -> World {
    waiting_with(count, proven, |_| {})
}

fn waiting_with(count: usize, proven: bool, configure: impl FnOnce(&mut World)) -> World {
    let mut world = World::new(count, 1);
    world.looks_get_lost = true;
    world.orders = Some(Vec::new());
    if proven {
        world.prepare();
        let folder = world.folder.clone();
        with_store(folder.path(), |library| {
            for at in 0..count {
                let computer = public_key(&key_of(at).as_str().into()).unwrap();
                let challenge = [u8::try_from(at).unwrap(); 32];
                let key = library.offer_proof_key(computer, &challenge).unwrap();
                library
                    .settle_proof_key(&challenge, PairingProofOutcome::Accepted)
                    .unwrap();
                world.screens.proof_keys.insert(key);
                world.entrance.proven.insert(at, true);
            }
        });
    }
    configure(&mut world);
    world.open();
    world.run(3 * SECOND);
    world
}

fn looks(world: &World, at: At) -> Vec<LookNumber> {
    world
        .orders
        .as_ref()
        .unwrap()
        .iter()
        .filter_map(|order| match order {
            Order::Look {
                look,
                computer,
                call,
                ..
            } if computer.as_str() == key_of(at) && call.operation == LOOK => Some(*look),
            _ => None,
        })
        .collect()
}

fn ask(world: &World, at: At) -> LookNumber {
    let [look] = looks(world, at)
        .try_into()
        .expect("one ordinary status look");
    look
}

fn pairing(world: &World, at: At) -> ExactPairing {
    let library = world.net.library().expect("store is open");
    let file_name = library.local_identity().unwrap().incarnation;
    let (membership, _) = library.members().unwrap();
    let (computer, number) = membership
        .computers
        .iter()
        .zip(membership.pairings)
        .find(|(computer, _)| computer.key.as_str() == key_of(at))
        .unwrap();
    ExactPairing {
        file_name,
        computer: public_key(&computer.key).unwrap(),
        number,
    }
}

fn binding(world: &World, pairing: &ExactPairing) -> PairingBinding {
    world
        .net
        .library()
        .unwrap()
        .pairing_binding(pairing)
        .unwrap()
}

fn status(world: &World, at: At, state: &str) -> Value {
    let device = world
        .net
        .library()
        .unwrap()
        .own_fingerprint()
        .unwrap()
        .unwrap();
    json!({
        "state": state,
        "computer": key_of(at),
        "device_fingerprint": device,
        "pairing_id": format!("pairing-{at}:1"),
    })
}

fn say_from(world: &mut World, look: LookNumber, status: Value, session: Option<SessionId>) {
    assert!(world.looks.contains(&look), "look still awaits an answer");
    world.has_looked(look, Some(answered(status)), session);
    world.settle();
}

fn say(world: &mut World, at: At, look: LookNumber, status: Value) {
    let session = world.living_session(at).expect("the session is open");
    say_from(world, look, status, Some(session));
}

#[test]
fn status_captures_none_and_registered_before_matching_the_key() {
    for state in ["none", "registered"] {
        let mut world = waiting(1);
        let look = ask(&world, 0);
        let pairing = pairing(&world, 0);
        let mut reply = status(&world, 0, state);
        let remote_id = " pairing:original ";
        reply["pairing_id"] = json!(remote_id);
        if state == "registered" {
            reply["fingerprint"] = json!("0".repeat(64));
        }
        assert_eq!(binding(&world, &pairing), PairingBinding::Missing);
        say(&mut world, 0, look, reply);
        assert_eq!(
            binding(&world, &pairing),
            PairingBinding::Bound(remote_id.into()),
            "{state}"
        );
    }
}

#[test]
fn other_status_states_and_registration_replies_are_not_evidence() {
    for state in ["already_registered", "replaced", "new_state"] {
        let mut world = waiting(1);
        let look = ask(&world, 0);
        let pairing = pairing(&world, 0);
        let reply = status(&world, 0, state);
        say(&mut world, 0, look, reply);
        world.run(SECOND);
        assert_eq!(world.calls(REGISTER), [0], "{state}");
        assert!(
            world.truth.guards.at(0).key.is_some(),
            "registration answered"
        );
        assert_eq!(
            binding(&world, &pairing),
            PairingBinding::Missing,
            "{state}"
        );
    }
}

#[test]
fn status_under_unaccepted_proof_is_not_asked() {
    let mut world = World::new(1, 1);
    world.takes_the_proof_back(0);
    world.open();
    world.run(3 * SECOND);
    assert!(world.living_session(0).is_some());
    assert_eq!(world.looks_at_keys(), 0);
    assert_eq!(
        binding(&world, &pairing(&world, 0)),
        PairingBinding::Missing
    );
}

#[test]
fn legacy_proof_status_without_session_proof_allows_signing_but_not_capture() {
    let mut world = waiting_with_proof(1, false);
    let look = ask(&world, 0);
    let pairing = pairing(&world, 0);
    let reply = status(&world, 0, "none");
    say(&mut world, 0, look, reply);
    world.run(SECOND);
    assert_eq!(world.calls(REGISTER), [0]);
    assert_eq!(binding(&world, &pairing), PairingBinding::Missing);
}

#[test]
fn status_for_the_wrong_computer_or_phone_cannot_bind() {
    for (field, wrong) in [
        ("computer", key_of(1)),
        ("device_fingerprint", "0".repeat(32)),
    ] {
        let mut world = waiting(1);
        let look = ask(&world, 0);
        let mut reply = status(&world, 0, "none");
        reply[field] = json!(wrong);
        say(&mut world, 0, look, reply);
        assert_eq!(
            binding(&world, &pairing(&world, 0)),
            PairingBinding::Missing,
            "{field}"
        );
    }
}

#[test]
fn status_from_a_replaced_session_cannot_bind_or_veto() {
    for wrong_identity in [false, true] {
        let mut world = waiting(1);
        let first = ask(&world, 0);
        let session = world.living_session(0).unwrap();
        let pairing = pairing(&world, 0);
        world.break_session(0, 0);
        world.run(5 * SECOND);
        assert_ne!(world.living_session(0).unwrap(), session);
        let [_, second] = looks(&world, 0)
            .try_into()
            .expect("second session looks too");

        let mut late = status(&world, 0, "none");
        late["pairing_id"] = json!("stale id");
        if wrong_identity {
            late["computer"] = json!(key_of(1));
        }
        say_from(&mut world, first, late, Some(session));
        assert_eq!(binding(&world, &pairing), PairingBinding::Missing);
        let reply = status(&world, 0, "none");
        say(&mut world, 0, second, reply);
        assert_eq!(
            binding(&world, &pairing),
            PairingBinding::Bound(REMOTE_ID.into())
        );
    }
}

#[test]
fn status_needs_the_actual_answering_session_even_before_session_up() {
    for replacement in [None, Some(SessionId(u64::MAX))] {
        let mut world = waiting(1);
        let look = ask(&world, 0);
        let pairing = pairing(&world, 0);
        let sent = world.living_session(0).expect("a proved session");
        let reply = status(&world, 0, "none");
        assert_ne!(replacement, Some(sent));
        say_from(&mut world, look, reply, replacement);
        world.run(SECOND);
        assert_eq!(
            world.living_session(0),
            Some(sent),
            "no replacement reported"
        );
        assert_eq!(binding(&world, &pairing), PairingBinding::Missing);
        assert_eq!(world.calls(REGISTER), [0], "signing still takes the reply");
    }
}

#[test]
fn wrong_identity_from_an_earlier_signing_run_stops_capture_in_the_same_session() {
    let mut world = waiting(2);
    let first = ask(&world, 0);
    let other = ask(&world, 1);
    let session = world.living_session(0).unwrap();
    let pairing = pairing(&world, 0);

    // Use the other computer to reach an Android prompt while the first computer's look is out.
    let reply = status(&world, 1, "none");
    say(&mut world, 1, other, reply);
    world.looks_get_lost = false;
    world.opens_a_signed(1, 1, Sort::SavedKeys(1));
    world.allows();
    world.looks_get_lost = true;
    world.screens.approval_keys.clear();
    world.answers_a_prompt(phone_core::Answer::Gone);
    world.run(SECOND);

    assert_eq!(world.living_session(0), Some(session));
    let [_, second] = looks(&world, 0).try_into().expect("a look for the new key");
    let valid = status(&world, 0, "none");
    let mut wrong = valid.clone();
    wrong["computer"] = json!(key_of(1));
    say(&mut world, 0, first, wrong);
    say(&mut world, 0, second, valid);
    assert_eq!(binding(&world, &pairing), PairingBinding::Missing);
    world.run(SECOND);
    assert!(
        world.calls(REGISTER).contains(&0),
        "signing still takes the second reply"
    );
}

#[test]
fn a_replaced_pairing_does_not_inherit_the_old_link() {
    let mut world = waiting(1);
    let before = pairing(&world, 0);
    let library = world.net.library().unwrap();
    let connects = |world: &World| {
        world
            .orders
            .as_ref()
            .unwrap()
            .iter()
            .filter(|order| matches!(order, Order::Connect { .. }))
            .count()
    };
    let opened = connects(&world);
    library.pin_peer(before.computer).unwrap();
    let after = pairing(&world, 0);
    assert_ne!(before.number, after.number);
    world.reports_the_members(&library);
    world.settle();
    world.break_session(0, 0);
    world.run(5 * SECOND);
    let session = world.living_session(0).unwrap();
    let old_link = connects(&world) == opened;
    world.report(phone_core::Report::PairingIdentity(
        session,
        phone_core::PairingIdentity {
            peer: key_of(0).as_str().into(),
            pairing: if old_link {
                before.number
            } else {
                after.number
            },
            computer: before.computer.fingerprint(),
            phone: library.own_fingerprint().unwrap().unwrap(),
        },
    ));
    world.settle();
    let look = *looks(&world, 0).last().unwrap();
    let reply = status(&world, 0, "none");
    say_from(&mut world, look, reply, Some(session));
    if old_link {
        assert_eq!(binding(&world, &after), PairingBinding::Missing);
    }
    assert!(!old_link, "a replacement pairing needs its own connection");
    assert_eq!(
        binding(&world, &after),
        PairingBinding::Bound(REMOTE_ID.into())
    );
}

#[test]
fn status_cannot_follow_a_peer_into_a_new_local_pairing() {
    for tell_the_core in [true, false] {
        let mut world = waiting(1);
        let first = ask(&world, 0);
        let session = world.living_session(0).unwrap();
        let before = pairing(&world, 0);
        let library = world.net.library().unwrap();
        library.pin_peer(before.computer).unwrap();
        let after = pairing(&world, 0);
        assert_ne!(before.number, after.number);
        if tell_the_core {
            world.reports_the_members(&library);
            world.settle();
        }

        // Without the updated member list, only the storage write can catch that the number changed.
        let reply = status(&world, 0, "none");
        say_from(&mut world, first, reply, Some(session));
        assert_eq!(binding(&world, &before), PairingBinding::NotCurrent);
        assert_eq!(binding(&world, &after), PairingBinding::Missing);
    }
}

#[test]
fn a_local_removal_question_cannot_follow_a_computer_into_its_next_pairing() {
    for tell_the_core in [false, true] {
        let mut world = waiting(1);
        let before = pairing(&world, 0);
        world.command_at(0, Kind::Unpair(OnLeaving::Ask));
        world.settle();
        assert!(world.screens.app.as_ref().unwrap().leaving.is_some());
        let library = world.net.library().unwrap();
        library.pin_peer(before.computer).unwrap();
        let after = pairing(&world, 0);
        assert_ne!(before.number, after.number);
        if tell_the_core {
            world.reports_the_members(&library);
            world.settle();
        }
        // The confirmation belongs to the old pairing even if the new list is still in flight.
        let yes = world.command_at(0, Kind::Unpair(OnLeaving::Yes));
        world.settle();
        assert_eq!(binding(&world, &after), PairingBinding::Missing);
        assert_eq!(
            world.screens.ends.get(&yes),
            Some(&phone_core::End::Refused(phone_core::Refused::Changed))
        );
        assert!(world.screens.app.as_ref().unwrap().leaving.is_none());
    }
}

#[test]
fn status_after_local_unpair_does_not_restore_the_binding_or_ask_again() {
    let mut world = waiting(1);
    let first = ask(&world, 0);
    let session = world.living_session(0).unwrap();
    let pairing = pairing(&world, 0);
    world.command_at(0, Kind::Unpair(OnLeaving::Ask));
    world.settle();
    let unpair = world.command_at(0, Kind::Unpair(OnLeaving::Yes));
    world.settle();
    assert_eq!(
        world.screens.ends.get(&unpair),
        Some(&phone_core::End::Done)
    );

    let reply = status(&world, 0, "none");
    say_from(&mut world, first, reply, Some(session));
    assert_eq!(binding(&world, &pairing), PairingBinding::NotCurrent);
    assert_eq!(looks(&world, 0), [first]);
}
