//! The client library itself tells a removed computer that the phone has left, over a real session with a computer on this machine.
//!
//! What the driver does around it is in `departing`.

use std::time::Duration;

use phone_core::{DepartureNumber, Order, ProofAnswer, Report};
use phone_net::Line;
use phone_net::fakes::{FakeComputer, Offer, Reply, Seen};
use phone_store::DepartureState;
use serde_json::Value;

use crate::departing::{HOME, Removed, connected, in_network};
use crate::proofs::signed;
use crate::scene::*;

const LEAVE: &str = "callosum.phone_leave";

/// A computer that takes the word of a phone that leaves, and answers with this.
fn takes(computer: &FakeComputer, reply: Reply) {
    computer.offers_also(&[Offer::Changes("callosum", LEAVE)]);
    computer.answers(LEAVE, move |_| reply.clone());
}

/// One job, and everything that was told until its end. Android signs whatever it's asked to.
fn job(scene: &mut Scene, its: &Removed, number: u64) -> Vec<Report> {
    let number = DepartureNumber(number);
    scene.order(Order::Depart(number));
    let mut told = Vec::new();
    loop {
        let report = scene.next();
        if let Report::ProofWanted { proof, key, .. } = &report {
            assert_eq!(*key, its.proof, "the key that was kept for this");
            let answer = Some(ProofAnswer::Signature(signed(false)));
            let proof = *proof;
            scene.order(Order::Proof { proof, answer });
        }
        let is_over = report == Report::Departed(number);
        told.push(report);
        if is_over {
            return told;
        }
    }
}

/// Use the same switch as the app and the real client call, with a computer local to the test.
fn begins(reply: Option<Reply>) -> (Scene, Removed) {
    let scene = Scene::still();
    let computer = scene.computer();
    if let Some(reply) = reply {
        takes(&computer, reply);
    }
    let its = Removed::of(&scene, computer, 1);
    (scene, its)
}

/// The calls that have come. Nothing else may.
fn calls(its: &Removed) -> usize {
    let log = its.computer.log();
    let mut calls = 0;
    for line in &log {
        match line {
            Seen::Call(asked) => {
                calls += 1;
                assert_eq!((&*asked.service, &*asked.operation), ("callosum", LEAVE));
                assert!(asked.changes);
                let body: Value = serde_json::from_slice(&asked.body).unwrap();
                let params = serde_json::json!({ "pairing_id": its.id });
                let expected = serde_json::json!({ "method": LEAVE, "params": params });
                assert_eq!(body, expected, "the id is as the computer has given it");
                assert!(log.contains(&Seen::Proof(asked.session, signed(false))));
            }
            Seen::Watch(..) => panic!("a departure watches nothing: {log:?}"),
            _ => {}
        }
    }
    calls
}

#[test]
fn each_answer_of_a_computer_has_its_end() {
    let unknown = Some(DepartureState::Unknown);
    let body = |text: &str| Some(Reply::Body(text.as_bytes().to_vec()));
    let refused = |code| Some(Reply::Refused(code, Value::Null));
    for (reply, state, sent) in [
        (body("{}"), None, 1),
        (refused("pairing_changed"), None, 1),
        // Whatever isn't exactly the receipt says nothing.
        (body(r#"{"result":{}}"#), unknown, 1),
        (refused("internal"), unknown, 1),
        (Some(Reply::DoneAndLost(b"{}".to_vec())), unknown, 1),
        (None, Some(DepartureState::Dormant), 0),
    ] {
        let name = format!("{reply:?}");
        let (mut scene, its) = begins(reply);
        scene.order(in_network(&HOME));
        let mut told = job(&mut scene, &its, 1);
        assert_eq!(its.state(&scene.phone.store), state, "{name}");
        assert_eq!(calls(&its), sent, "{name}");
        told.extend(job(&mut scene, &its, 2));
        assert_eq!(calls(&its), sent, "{name}: the next occasion sends nothing");
        let is_over = |report: &&Report| **report == Report::ProofKeysAreOver;
        let retired = told.iter().filter(is_over).count();
        assert_eq!(retired, usize::from(state.is_none()), "{name}");
        // The driver has opened no connection to the account for it. The service itself can have seen something: when the computer doesn't
        // answer within half a second, as on a machine with a lot to do, the client library also asks for a way over the relay.
        let of_the_account = |line: &Line| matches!(line, Line::Account(_));
        assert!(!scene.record().iter().any(of_the_account), "{name}");
    }
}

/// It surely wasn't sent, so the next occasion sends it.
#[test]
fn a_computer_that_is_off_hears_it_at_the_next_occasion() {
    let (mut scene, its) = begins(Some(Reply::Body(b"{}".to_vec())));
    its.computer.is_off();
    scene.order(in_network(&HOME));
    job(&mut scene, &its, 1);
    let state = its.state(&scene.phone.store);
    assert_eq!((state, calls(&its)), (Some(DepartureState::Ready), 0));
    its.computer.is_on();
    scene.phone.finds(&its.computer);
    job(&mut scene, &its, 2);
    assert_eq!((its.state(&scene.phone.store), calls(&its)), (None, 1));
}

#[test]
fn a_computer_that_has_removed_the_phone_itself_needs_no_word() {
    let (mut scene, its) = begins(Some(Reply::Body(b"{}".to_vec())));
    its.computer.remembers_removing(scene.phone.key());
    scene.order(in_network(&HOME));
    job(&mut scene, &its, 1);
    assert_eq!((its.state(&scene.phone.store), calls(&its)), (None, 0));
}

/// The computer sees the end of the old session before the one in which the phone leaves.
#[test]
fn the_open_session_says_goodbye_first() {
    let mut scene = Scene::departing(None, true);
    let (its, _) = connected(&mut scene, 1);
    takes(&its.computer, Reply::Body(b"{}".to_vec()));
    its.is_removed(&scene);
    scene.order(in_network(&HOME));
    job(&mut scene, &its, 1);
    assert_eq!((its.state(&scene.phone.store), calls(&its)), (None, 1));
    let log = its.computer.log();
    let at = |is_it: &dyn Fn(&Seen) -> bool| log.iter().position(is_it).expect("it's there");
    let goodbye = at(&|line| matches!(line, Seen::Goodbye(0, _)));
    let second = at(&|line| matches!(line, Seen::Session(1)));
    assert!(goodbye < second, "{log:?}");
}

/// The answer to a stop comes when the real call has ended with its session, though the computer says nothing.
#[test]
fn a_call_that_hangs_ends_when_it_is_stopped() {
    let (mut scene, its) = begins(Some(Reply::Later));
    scene.order(in_network(&HOME));
    let number = DepartureNumber(1);
    scene.order(Order::Depart(number));
    let Report::ProofWanted { proof, .. } = scene.next() else {
        panic!("the session asks for the proof");
    };
    let answer = Some(ProofAnswer::Signature(signed(false)));
    scene.order(Order::Proof { proof, answer });
    scene.asked(&its.computer, 1);
    scene.order(Order::StopDeparting(number));
    assert_eq!(scene.next(), Report::Departed(number));
    let state = its.state(&scene.phone.store);
    assert_eq!(state, Some(DepartureState::Unknown), "it was sent");
    job(&mut scene, &its, 2);
    scene.pass(Duration::from_secs(60));
    assert_eq!(calls(&its), 1);
}
