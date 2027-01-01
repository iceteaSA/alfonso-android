use phone_core::phone_feature::Offers;
use phone_core::{Announced, Order, PairingIdentity, Report, Said};
use phone_wire::operations::{Kind as OpKind, compare_operations};
use phone_wire::services::CALLOSUM;
use phone_wire::{COMPUTER_PAGE_READ, CONSENT_KEY_STATUS};

use super::*;

const PAGE_ID: &str = "00000000-0000-4000-8000-000000000022:0";

fn identity(world: &World) -> PairingIdentity {
    let exact = pairing(world, 0);
    let library = world.net.library().unwrap();
    PairingIdentity {
        peer: key_of(0).as_str().into(),
        pairing: exact.number,
        computer: exact.computer.fingerprint(),
        phone: library.own_fingerprint().unwrap().unwrap(),
    }
}

fn announce(world: &mut World, page: Option<OpKind>, status: bool, settled: bool) {
    let session = world.living_session(0).unwrap();
    let catalog = page
        .map(|kind| (CALLOSUM, COMPUTER_PAGE_READ, kind))
        .into_iter()
        .chain(status.then_some((CALLOSUM, CONSENT_KEY_STATUS, OpKind::Question)));
    let known = compare_operations(catalog)
        .filter(|entry| entry.matches())
        .map(|entry| (entry.service, entry.name));
    world.report(Report::Offers(
        session,
        Announced {
            offers: Offers::new(known, settled),
            ..Announced::default()
        },
    ));
    world.settle();
}

fn hears_identity(world: &World, identity: PairingIdentity) {
    world.report(Report::PairingIdentity(
        world.living_session(0).unwrap(),
        identity,
    ));
}

fn offers_page(world: &mut World, status: bool, settled: bool) {
    hears_identity(world, identity(world));
    announce(world, Some(OpKind::Question), status, settled);
}

fn reads(world: &World) -> Vec<(LookNumber, SessionId)> {
    world
        .orders
        .as_ref()
        .unwrap()
        .iter()
        .filter_map(|order| match order {
            Order::LookInSession {
                look,
                computer,
                session,
                call,
                ..
            } => {
                assert_eq!(computer.as_str(), key_of(0));
                assert_eq!(
                    (call.service, call.operation, call.params.as_str()),
                    (CALLOSUM, COMPUTER_PAGE_READ, "{}")
                );
                Some((*look, *session))
            }
            Order::Look { call, .. } | Order::Fetch { call, .. } => {
                assert_ne!(
                    call.operation, COMPUTER_PAGE_READ,
                    "the page must stay in the proved session"
                );
                None
            }
            Order::Read { calls, .. } => {
                assert!(
                    calls
                        .iter()
                        .all(|call| call.operation != COMPUTER_PAGE_READ)
                );
                None
            }
            Order::OpenWatch { call, .. } => {
                assert_ne!(call.operation, COMPUTER_PAGE_READ);
                None
            }
            _ => None,
        })
        .collect()
}

fn one(world: &World) -> (LookNumber, SessionId) {
    let [read] = reads(world).try_into().expect("one scoped page query");
    assert_eq!(world.living_session(0), Some(read.1));
    read
}

fn page(world: &World) -> String {
    let PairingIdentity {
        computer, phone, ..
    } = identity(world);
    format!(
        r#"{{"computer":{{"fingerprint":"{computer}"}},"phone":"{phone}","devices":[{{"fingerprint":"{phone}","class":"phone","can":{{"unpair":"self"}},"pairing_id":"{PAGE_ID}"}}]}}"#
    )
}

fn answer_page(world: &mut World, look: LookNumber, session: SessionId, page: String) {
    assert!(world.looks.contains(&look), "page look is still out");
    world.has_looked(look, Some(Said::Body(page.into_bytes())), Some(session));
    world.settle();
}

fn exhaust_status(world: &mut World) {
    for (attempt, pause) in [(1, SECOND), (2, 2 * SECOND), (3, 0)] {
        let asked = looks(world, 0);
        assert_eq!(asked.len(), attempt);
        let look = asked[attempt - 1];
        assert!(world.looks.contains(&look));
        world.has_looked(look, None, None);
        world.settle();
        if pause != 0 {
            assert!(reads(world).is_empty(), "another status try is pending");
            world.run(pause);
            assert!(reads(world).is_empty());
        }
    }
}

#[test]
fn absent_status_requires_settled_offers_and_the_valid_page_binds() {
    let mut world = waiting(1);
    offers_page(&mut world, false, false);
    assert!(reads(&world).is_empty());
    offers_page(&mut world, false, true);
    let (look, session) = one(&world);
    let reply = page(&world);
    answer_page(&mut world, look, session, reply);
    assert_eq!(
        binding(&world, &pairing(&world, 0)),
        PairingBinding::Bound(PAGE_ID.into())
    );
}

#[test]
fn fallback_waits_until_the_last_unreadable_status_attempt() {
    let mut world = waiting(1);
    offers_page(&mut world, true, true);
    exhaust_status(&mut world);
    one(&world);
}

#[test]
fn fallback_waits_when_status_restarts_before_the_page_is_offered() {
    let mut world = waiting(1);
    let session = world.living_session(0).unwrap();
    hears_identity(&world, identity(&world));
    announce(&mut world, None, true, true);
    exhaust_status(&mut world);
    assert!(reads(&world).is_empty());

    let link = world.last_numbers_of_links().unwrap();
    world.report(Report::OperationsChanged(link));
    world.settle();
    let [_, _, _, retried] = looks(&world, 0).try_into().expect("status restarted");
    assert!(world.looks.contains(&retried));

    offers_page(&mut world, true, true);
    assert_eq!(world.living_session(0), Some(session));
    assert!(world.looks.contains(&retried));
    assert!(reads(&world).is_empty(), "the restarted status is out");

    world.has_looked(retried, None, None);
    world.settle();
    assert_eq!(looks(&world, 0).len(), 4);
    assert!(
        reads(&world).is_empty(),
        "the restarted status is scheduled"
    );
    world.run(SECOND);
    let [_, _, _, _, next] = looks(&world, 0).try_into().expect("another status attempt");
    assert!(world.looks.contains(&next));
    assert!(reads(&world).is_empty());
}

#[test]
fn fallback_waits_while_the_open_card_keeps_status_retrying() {
    let mut world = waiting(1);
    let first = ask(&world, 0);
    let session = world.living_session(0).unwrap();
    world.looks_get_lost = false;
    world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.looks_get_lost = true;
    assert!(world.approval().signed.is_some());
    assert!(world.looks.contains(&first));

    offers_page(&mut world, true, true);
    exhaust_status(&mut world);
    assert!(reads(&world).is_empty(), "the open card needs another try");

    world.run(29 * SECOND);
    assert_eq!(looks(&world, 0).len(), 3, "the long pause has not ended");
    assert!(reads(&world).is_empty());
    world.run(SECOND);
    let [_, _, _, retried] = looks(&world, 0).try_into().expect("the open card retry");
    assert_eq!(world.living_session(0), Some(session));
    assert!(world.looks.contains(&retried));
    assert!(reads(&world).is_empty());
}

#[test]
fn fallback_waits_for_android_and_reads_when_it_has_no_usable_key() {
    let mut world = waiting_with(1, true, |world| world.screens.hold_approval_key = true);
    for status in [false, true] {
        offers_page(&mut world, status, true);
        assert!(reads(&world).is_empty());
        assert!(looks(&world, 0).is_empty());
    }
    let questions = std::mem::take(&mut world.screens.approval_key_questions);
    assert!(!questions.is_empty(), "Android is being asked");
    world.screens.hold_approval_key = false;
    world.screens.has_no_lock = true;
    for question in questions {
        let answer = world.screens.answer_about_a_key(&question.ask);
        world.command(Kind::Answer(question.number, answer));
    }
    world.settle();
    one(&world);
    assert!(looks(&world, 0).is_empty());
}

#[test]
fn usable_and_other_readable_status_replies_end_the_fallback() {
    for (field, value) in [
        ("state", "none".to_owned()),
        ("state", "already_registered".to_owned()),
        ("computer", key_of(1)),
        ("device_fingerprint", "0".repeat(32)),
        ("pairing_id", String::new()),
    ] {
        let mut world = waiting(1);
        let look = ask(&world, 0);
        offers_page(&mut world, true, true);
        let mut reply = status(&world, 0, "none");
        reply[field] = json!(value);
        say(&mut world, 0, look, reply);
        offers_page(&mut world, false, true);
        assert!(reads(&world).is_empty(), "readable status: {field}");
    }
}

#[test]
fn bound_conflicted_unoffered_and_unproved_pairings_do_not_read() {
    for conflict in [false, true] {
        let mut world = waiting(1);
        let pairing = pairing(&world, 0);
        let library = world.net.library().unwrap();
        library.remember_pairing_binding(&pairing, PAGE_ID).unwrap();
        if conflict {
            library
                .remember_pairing_binding(&pairing, "different")
                .unwrap();
            assert_eq!(binding(&world, &pairing), PairingBinding::Unusable);
        }
        offers_page(&mut world, false, true);
        assert!(reads(&world).is_empty());
    }
    let mut world = waiting(1);
    hears_identity(&world, identity(&world));
    for page in [None, Some(OpKind::Change), Some(OpKind::Watch)] {
        announce(&mut world, page, false, true);
        assert!(reads(&world).is_empty(), "offer: {page:?}");
    }
    for rejected in [false, true] {
        let mut world = waiting_with(1, false, |world| {
            if rejected {
                world.takes_the_proof_back(0);
            }
        });
        offers_page(&mut world, false, true);
        assert!(reads(&world).is_empty());
    }
}

#[test]
fn a_failed_page_is_not_read_again_after_key_or_offers_change_but_a_new_session_can_read() {
    let mut world = waiting_with(1, true, |world| world.screens.has_no_lock = true);
    offers_page(&mut world, true, true);
    let (look, session) = one(&world);
    world.has_looked(look, None, None);
    world.settle();
    announce(&mut world, None, true, true);
    offers_page(&mut world, false, true);
    assert_eq!(reads(&world), [(look, session)]);

    world.go_back();
    world.screens.has_no_lock = false;
    world.go_front();
    world.run(SECOND);
    assert_eq!(looks(&world, 0).len(), 1, "the new key began a signing run");
    assert_eq!(world.living_session(0), Some(session));
    assert_eq!(reads(&world), [(look, session)]);

    world.break_session(0, 0);
    world.run(5 * SECOND);
    offers_page(&mut world, false, true);
    let [first, second] = reads(&world)
        .try_into()
        .expect("one read per proved session");
    assert_eq!(first, (look, session));
    assert_eq!(Some(second.1), world.living_session(0));
    assert_ne!(second.1, session);
}

#[test]
fn a_retried_status_for_another_identity_vetoes_an_outstanding_page() {
    for (field, value) in [
        ("computer", key_of(1)),
        ("device_fingerprint", "0".repeat(32)),
    ] {
        let mut world = waiting(1);
        offers_page(&mut world, true, true);
        exhaust_status(&mut world);
        let (look, session) = one(&world);
        let link = world.last_numbers_of_links().unwrap();
        world.report(Report::OperationsChanged(link));
        world.settle();
        let retried = looks(&world, 0);
        assert_eq!(
            retried.len(),
            4,
            "the status is asked again while the page is out"
        );
        let mut reply = status(&world, 0, "none");
        reply[field] = json!(value);
        say(&mut world, 0, retried[3], reply);
        let reply = page(&world);
        answer_page(&mut world, look, session, reply);
        assert_eq!(
            binding(&world, &pairing(&world, 0)),
            PairingBinding::Missing
        );
        assert_eq!(reads(&world), [(look, session)]);
    }
}

#[test]
fn page_requires_both_session_fingerprints_and_the_separate_transport_peer() {
    let mut world = waiting(1);
    let mut wrong_peer = identity(&world);
    wrong_peer.peer = key_of(1).as_str().into();
    hears_identity(&world, wrong_peer);
    announce(&mut world, Some(OpKind::Question), false, true);
    assert!(reads(&world).is_empty());
    assert_eq!(
        binding(&world, &pairing(&world, 0)),
        PairingBinding::Missing
    );

    for wrong_computer in [true, false] {
        let mut world = waiting(1);
        offers_page(&mut world, false, true);
        let (look, session) = one(&world);
        let identity = identity(&world);
        let wrong = if wrong_computer {
            identity.computer
        } else {
            identity.phone
        };
        let reply = page(&world).replace(&wrong, &"0".repeat(32));
        answer_page(&mut world, look, session, reply);
        assert_eq!(
            binding(&world, &pairing(&world, 0)),
            PairingBinding::Missing
        );
    }
}

#[test]
fn a_page_from_the_wrong_answering_session_or_an_ended_session_cannot_bind() {
    for replace in [false, true] {
        let mut world = waiting(1);
        offers_page(&mut world, false, true);
        let (look, asked_in) = one(&world);
        let answered_in = if replace {
            world.break_session(0, 0);
            world.run(5 * SECOND);
            assert_ne!(world.living_session(0), Some(asked_in));
            asked_in
        } else {
            SessionId(u64::MAX)
        };
        let reply = page(&world);
        answer_page(&mut world, look, answered_in, reply);
        assert_eq!(
            binding(&world, &pairing(&world, 0)),
            PairingBinding::Missing
        );
    }
}

#[test]
fn a_binding_check_queued_with_removal_cannot_start_a_new_page_read() {
    let mut world = waiting_with(1, true, |world| world.screens.has_no_lock = true);
    let before = pairing(&world, 0);
    world.command_at(0, Kind::Unpair(OnLeaving::Ask));
    world.settle();
    let removing = world.command_at(0, Kind::Unpair(OnLeaving::Yes));
    offers_page(&mut world, false, true);
    assert_eq!(
        world.screens.ends.get(&removing),
        Some(&phone_core::End::Done)
    );
    assert_eq!(binding(&world, &before), PairingBinding::NotCurrent);
    assert!(
        reads(&world).is_empty(),
        "a removed pairing must not ask about its own identity"
    );
}

#[test]
fn a_page_for_an_old_local_number_or_after_removal_cannot_bind() {
    for tell_the_core in [true, false] {
        let mut world = waiting(1);
        offers_page(&mut world, false, true);
        let (look, session) = one(&world);
        let before = pairing(&world, 0);
        let library = world.net.library().unwrap();
        library.pin_peer(before.computer).unwrap();
        let after = pairing(&world, 0);
        assert_ne!(before.number, after.number);
        if tell_the_core {
            world.reports_the_members(&library);
            world.settle();
        }
        let reply = page(&world);
        answer_page(&mut world, look, session, reply);
        assert_eq!(binding(&world, &before), PairingBinding::NotCurrent);
        assert_eq!(binding(&world, &after), PairingBinding::Missing);
        assert_eq!(reads(&world), [(look, session)]);
    }

    let mut world = waiting(1);
    offers_page(&mut world, false, true);
    let (look, session) = one(&world);
    let before = pairing(&world, 0);
    let reply = page(&world);
    world.command_at(0, Kind::Unpair(OnLeaving::Ask));
    world.settle();
    let unpair = world.command_at(0, Kind::Unpair(OnLeaving::Yes));
    world.settle();
    assert_eq!(
        world.screens.ends.get(&unpair),
        Some(&phone_core::End::Done)
    );
    answer_page(&mut world, look, session, reply);
    assert_eq!(binding(&world, &before), PairingBinding::NotCurrent);
    assert_eq!(reads(&world), [(look, session)]);
}
