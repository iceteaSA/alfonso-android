//! The phone takes itself off its account.

mod numbered;

use std::time::Duration;

use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::approvals::SignerError;
use phone_core::{AccountEnd, LeavePreparationFailure, Leaving, Order, Report};
use phone_devices::Private;
use phone_net::fakes::{Instead, ServiceSeen};

use crate::approver::{key, public, sign};
use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);
const ASKS: &str = "device/removals/self/challenge";
const SENDS: &str = "device/removals/self";

/// A phone that has registered an approval key long ago.
fn with_approval_key(scene: Scene) -> Scene {
    let registration = scene.service.knows_key(scene.phone.key(), &public());
    scene.phone.store.keep_approval_key(&registration).unwrap();
    scene
}

/// How often the signed request has reached the service.
fn sent(scene: &Scene) -> usize {
    let is_it = |line: &&ServiceSeen| matches!(line, ServiceSeen::Asked(route) if route == SENDS);
    scene.service.log().iter().filter(is_it).count()
}

fn prepare(scene: &mut Scene, review: u64) {
    scene.order(Order::PrepareLeave(review));
    assert_eq!(scene.next(), Report::LeavePrepared(review, Ok(false)));
}

/// Prepares and confirms the review, then returns what the person is asked to sign.
fn asked(scene: &mut Scene, review: u64) -> Vec<u8> {
    prepare(scene, review);
    scene.order(Order::ConfirmLeave(review));
    match scene.next() {
        Report::LeavingToSign(number, Private(message)) if number == review => message,
        other => panic!("{other:?} instead of the question"),
    }
}

fn answers(scene: &mut Scene, review: u64, end: Result<Vec<u8>, SignerError>) {
    scene.order(Order::SignLeaving(review, Private(end)));
}

#[test]
fn a_phone_without_an_approval_key_leaves_and_nobody_is_asked() {
    let mut scene = Scene::still();
    // Its token has run out. None is needed.
    scene.service.takes_no_token(true);
    prepare(&mut scene, 1);
    scene.order(Order::ConfirmLeave(1));
    assert_eq!(scene.next(), Report::Left(1, Leaving::Gone));
    assert!(scene.service.has_left(scene.phone.key()));
    // Forgetting the account is the work loop's matter.
    assert!(scene.phone.store.account_pin().unwrap().is_some());
    scene.nothing();
}

#[test]
fn a_phone_with_an_approval_key_asks_the_person_once() {
    let mut scene = with_approval_key(Scene::still());
    let message = asked(&mut scene, 1);
    // The service takes only the other form of this signature.
    answers(&mut scene, 1, Ok(sign(&key(), &message)));
    assert_eq!(scene.next(), Report::Left(1, Leaving::Gone));
    assert!(scene.service.has_left(scene.phone.key()));
    scene.nothing();
}

#[test]
fn without_a_right_signature_nothing_is_sent_and_another_try_can_go_well() {
    let mut scene = with_approval_key(Scene::still());
    let refused = |word: &str| Leaving::Refused(word.into());
    let table = [
        // The person has changed their mind, which is no failure.
        (Err(SignerError::Cancelled), Leaving::Cancelled),
        (Err(SignerError::KeyLost), refused("key_lost")),
        (Err(SignerError::Failed), refused("not_signed")),
        (Ok(sign(&key(), b"something else")), refused("not_signed")),
        (Ok(b"no signature".to_vec()), refused("not_signed")),
    ];
    for (review, (end, expected)) in (1..).zip(table) {
        asked(&mut scene, review);
        answers(&mut scene, review, end);
        assert_eq!(scene.next(), Report::Left(review, expected));
    }
    assert_eq!(sent(&scene), 0);
    let message = asked(&mut scene, 6);
    answers(&mut scene, 6, Ok(sign(&key(), &message)));
    assert_eq!(scene.next(), Report::Left(6, Leaving::Gone));
}

/// The person has put the phone away. A signature that comes later belongs to nothing.
#[test]
fn a_question_that_runs_out_ends_it_and_a_late_signature_is_thrown_away() {
    let mut scene = with_approval_key(Scene::real());
    scene.service.questions_live(SECOND);
    let message = asked(&mut scene, 1);
    assert_eq!(scene.next(), Report::Left(1, Leaving::Stale));
    answers(&mut scene, 1, Ok(sign(&key(), &message)));
    scene.nothing();
    assert_eq!(sent(&scene), 0);
    scene.service.questions_live(300 * SECOND);
    let message = asked(&mut scene, 2);
    scene.nothing();
    answers(&mut scene, 2, Ok(sign(&key(), &message)));
    assert_eq!(scene.next(), Report::Left(2, Leaving::Gone));
}

/// The library sends the same once more, and after that it asks whether the service still knows the phone.
#[test]
fn an_answer_that_gets_lost_is_found_out() {
    for lost in 1..=2 {
        let mut scene = with_approval_key(Scene::still());
        for _ in 0..lost {
            scene.service.instead(SENDS, Instead::IsLost);
        }
        let message = asked(&mut scene, 1);
        answers(&mut scene, 1, Ok(sign(&key(), &message)));
        scene.pass(3 * SECOND);
        assert_eq!(scene.next(), Report::Left(1, Leaving::Gone));
        assert_eq!(sent(&scene), 2);
        assert!(scene.service.has_left(scene.phone.key()));
        scene.nothing();
    }
}

#[test]
fn what_nobody_can_know_isnt_confirmed() {
    // Neither of the two requests has arrived.
    let mut scene = Scene::still();
    for _ in 0..2 {
        scene.service.instead(SENDS, Instead::NeverArrives);
    }
    prepare(&mut scene, 1);
    scene.order(Order::ConfirmLeave(1));
    scene.pass(3 * SECOND);
    assert_eq!(scene.next(), Report::Left(1, Leaving::NotConfirmed));
    // There's no connection at all.
    scene.service.is_away(true);
    let not_prepared =
        |review| Report::LeavePrepared(review, Err(LeavePreparationFailure::NotConfirmed));
    scene.order(Order::PrepareLeave(2));
    assert_eq!(scene.next(), not_prepared(2));
    assert!(!scene.service.has_left(scene.phone.key()));
    scene.service.is_away(false);
    prepare(&mut scene, 3);
    scene.order(Order::ConfirmLeave(3));
    assert_eq!(scene.next(), Report::Left(3, Leaving::Gone));
    // The service has forgotten the phone. It would say the same if the wrong key were asked for.
    scene.order(Order::PrepareLeave(4));
    assert_eq!(scene.next(), not_prepared(4));
    scene.nothing();
}

#[test]
fn a_refusal_changes_nothing_and_has_the_services_word() {
    let mut scene = Scene::still();
    let refused = |review, word: &str| {
        Report::LeavePrepared(review, Err(LeavePreparationFailure::Refused(word.into())))
    };
    for (review, (status, code)) in
        (1..).zip([(429, "rate_limited"), (503, "approval_unavailable")])
    {
        let body = format!(r#"{{"error":"{code}","retry_after_s":60}}"#);
        scene.service.instead(ASKS, Instead::says(status, &body));
        scene.order(Order::PrepareLeave(review));
        assert_eq!(scene.next(), refused(review, code));
    }
    assert!(!scene.service.has_left(scene.phone.key()));
    scene.service.deletes_the_account();
    scene.order(Order::PrepareLeave(3));
    let over = Report::AccountEnded(AccountEnd::AccountDeleted);
    assert_eq!(scene.next(), over);
    assert_eq!(scene.next(), refused(3, "account_deleted"));
    scene.nothing();
}
