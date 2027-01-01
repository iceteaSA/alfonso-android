//! Numbered preparation and confirmation through the preview SDK and the loopback service.

use super::{ASKS, SECOND, SENDS, Scene, key, sign, with_approval_key};
use cortexkit_fed_client::CredentialStore as _;
use phone_core::{
    AccountEnd, AccountTrouble, LeavePreparationFailure, Leaving, Older, Order, Report,
};
use phone_devices::Private;
use phone_net::fakes::Instead;

struct Removal {
    scene: Scene,
    prompts: usize,
}

impl Removal {
    fn new(scene: Scene) -> Self {
        Self { scene, prompts: 0 }
    }

    fn enrolled(approval_key: bool) -> Self {
        let scene = Scene::still();
        Self::new(if approval_key {
            with_approval_key(scene)
        } else {
            scene
        })
    }

    fn prepare(&mut self, review: u64, expected: Result<bool, LeavePreparationFailure>) {
        self.scene.order(Order::PrepareLeave(review));
        assert_eq!(self.scene.next(), Report::LeavePrepared(review, expected));
    }

    fn confirm(&mut self, review: u64, expected: Leaving) {
        self.scene.order(Order::ConfirmLeave(review));
        self.left(review, expected);
    }

    fn left(&self, review: u64, expected: Leaving) {
        assert_eq!(self.scene.next(), Report::Left(review, expected));
    }

    fn prompt(&mut self, review: u64) -> Vec<u8> {
        self.scene.order(Order::ConfirmLeave(review));
        let Report::LeavingToSign(number, Private(message)) = self.scene.next() else {
            panic!("expected a signature prompt for review {review}");
        };
        assert_eq!(review, number);
        self.prompts += 1;
        message
    }

    fn signs(&mut self, review: u64, message: &[u8]) {
        self.scene.order(Order::SignLeaving(
            review,
            Private(Ok(sign(&key(), message))),
        ));
    }

    fn counts(&mut self, challenge: usize, signature: usize, removal: usize) {
        self.scene.nothing();
        let (challenges, bodies) = self.scene.service.own_removal_requests();
        assert_eq!(
            (challenges, self.prompts, bodies.len()),
            (challenge, signature, removal)
        );
    }

    fn is_removed(&self) -> bool {
        self.scene.service.has_left(self.scene.phone.key())
    }
}

fn warning(values: &[&str]) -> Instead {
    Instead::WithHeaders(
        values
            .iter()
            .map(|value| ("ck-last-approver".into(), (*value).into()))
            .collect(),
    )
}

fn retryable(status: u16, code: &str) -> Instead {
    Instead::says(
        status,
        &format!(r#"{{"error":"{code}","retry_after_s":60}}"#),
    )
}

#[test]
fn previews_warn_only_on_the_checked_header_with_either_key_and_can_be_abandoned() {
    for approval_key in [false, true] {
        for warned in [false, true] {
            let mut leave = Removal::enrolled(approval_key);
            leave.scene.service.takes_no_token(true);
            if warned {
                leave.scene.service.instead(ASKS, warning(&["true"]));
            }
            leave.prepare(8, Ok(warned));
            leave.counts(1, 0, 0);
            assert!(!leave.is_removed());

            leave.scene.order(Order::ForgetLeave(8));
            leave.confirm(8, Leaving::Stale);
            leave.counts(1, 0, 0);
            assert!(!leave.is_removed());
        }
    }
}

#[test]
fn malformed_and_repeated_warning_headers_cannot_produce_a_review() {
    for approval_key in [false, true] {
        for values in [&["false"][..], &["true", "true"][..]] {
            let mut leave = Removal::enrolled(approval_key);
            leave.scene.service.instead(ASKS, warning(values));
            leave.prepare(
                1,
                Err(LeavePreparationFailure::Refused("invalid_reply".into())),
            );
            leave.confirm(1, Leaving::Stale);
            leave.counts(1, 0, 0);
            assert!(!leave.is_removed());
        }
    }
}

#[test]
fn a_matching_confirmation_uses_only_the_reviewed_key_and_leaves_the_store_to_the_core() {
    for approval_key in [false, true] {
        let mut leave = Removal::enrolled(approval_key);
        leave.scene.service.takes_no_token(true);
        leave.prepare(8, Ok(false));
        if approval_key {
            let message = leave.prompt(8);
            leave.signs(8, &message);
            leave.left(8, Leaving::Gone);
        } else {
            leave.confirm(8, Leaving::Gone);
        }
        assert!(leave.is_removed());
        assert!(leave.scene.phone.store.account_pin().unwrap().is_some());
        leave.confirm(8, Leaving::Stale);
        leave.counts(1, usize::from(approval_key), 1);

        // A separate challenge finding no device is not confirmation of a removal.
        leave.prepare(9, Err(LeavePreparationFailure::NotConfirmed));
        leave.counts(2, usize::from(approval_key), 1);
    }
}

#[test]
fn preparation_failures_do_not_start_signing_or_retry() {
    for (reply, result) in [
        (Instead::NeverArrives, LeavePreparationFailure::NotConfirmed),
        (
            Instead::refuses(404, "removal_not_found"),
            LeavePreparationFailure::NotConfirmed,
        ),
        (
            retryable(429, "rate_limited"),
            LeavePreparationFailure::Refused("rate_limited".into()),
        ),
        (
            retryable(503, "approval_unavailable"),
            LeavePreparationFailure::Refused("approval_unavailable".into()),
        ),
    ] {
        let mut leave = Removal::enrolled(true);
        leave.scene.service.instead(ASKS, reply);
        leave.prepare(1, Err(result));
        leave.confirm(1, Leaving::Stale);
        leave.counts(1, 0, 0);
        assert!(!leave.is_removed());
    }
}

#[test]
fn terminal_evidence_from_either_order_is_not_a_successful_removal() {
    for confirming in [false, true] {
        let mut leave = Removal::enrolled(false);
        if confirming {
            leave.prepare(1, Ok(false));
        }
        if confirming {
            leave
                .scene
                .service
                .instead(SENDS, Instead::refuses(403, "account_deleted"));
            leave.scene.order(Order::ConfirmLeave(1));
        } else {
            leave
                .scene
                .service
                .instead(ASKS, Instead::refuses(403, "account_deleted"));
            leave.scene.order(Order::PrepareLeave(1));
            leave.scene.order(Order::ForgetLeave(1));
        }
        assert_eq!(
            leave.scene.next(),
            Report::AccountEnded(AccountEnd::AccountDeleted)
        );
        let refused = "account_deleted".to_owned();
        assert_eq!(
            leave.scene.next(),
            if confirming {
                Report::Left(1, Leaving::Refused(refused))
            } else {
                Report::LeavePrepared(1, Err(LeavePreparationFailure::Refused(refused)))
            }
        );
        leave.counts(1, 0, usize::from(confirming));
        assert!(!leave.is_removed());
    }
}

#[test]
fn app_too_old_is_independent_of_the_review_and_is_reported_for_both_orders() {
    for confirming in [false, true] {
        let mut leave = Removal::enrolled(false);
        if confirming {
            leave.prepare(1, Ok(false));
            leave
                .scene
                .service
                .instead(SENDS, Instead::refuses(426, "client_too_old"));
            leave.scene.order(Order::ConfirmLeave(1));
        } else {
            leave
                .scene
                .service
                .instead(ASKS, Instead::refuses(426, "client_too_old"));
            leave.scene.order(Order::PrepareLeave(1));
            leave.scene.order(Order::ForgetLeave(1));
        }
        assert_eq!(
            leave.scene.next(),
            Report::AccountTrouble(Some(AccountTrouble::NoCommonVersion(Older::ThisApp)))
        );
        let code = "client_too_old".to_owned();
        assert_eq!(
            leave.scene.next(),
            if confirming {
                Report::Left(1, Leaving::Refused(code))
            } else {
                Report::LeavePrepared(1, Err(LeavePreparationFailure::Refused(code)))
            }
        );
        leave.counts(1, 0, usize::from(confirming));
        assert!(!leave.is_removed());
    }
}

#[test]
fn the_sdk_alone_repeats_identical_bytes_and_checks_after_a_second_loss() {
    for (replies, challenges, removed) in [
        (vec![Instead::IsLost], 1, true),
        (vec![Instead::IsLost, Instead::IsLost], 2, true),
        (vec![Instead::NeverArrives, Instead::NeverArrives], 2, false),
    ] {
        let mut leave = Removal::enrolled(true);
        for reply in replies {
            leave.scene.service.instead(SENDS, reply);
        }
        leave.prepare(8, Ok(false));
        let message = leave.prompt(8);
        leave.signs(8, &message);
        leave.scene.pass(3 * SECOND);
        leave.left(
            8,
            if removed {
                Leaving::Gone
            } else {
                Leaving::NotConfirmed
            },
        );
        leave.counts(challenges, 1, 2);
        let (_, bodies) = leave.scene.service.own_removal_requests();
        assert_eq!(bodies[0], bodies[1]);
        assert_eq!(leave.is_removed(), removed);
    }
}

#[test]
fn an_approver_change_after_a_lost_answer_is_uncertain_without_a_check() {
    let mut leave = Removal::enrolled(true);
    leave.scene.service.instead(SENDS, Instead::IsLost);
    leave
        .scene
        .service
        .instead(SENDS, Instead::refuses(409, "approver_changed"));
    leave.prepare(8, Ok(false));
    let message = leave.prompt(8);
    leave.signs(8, &message);
    leave.scene.pass(3 * SECOND);
    leave.left(8, Leaving::NotConfirmed);
    leave.counts(1, 1, 2);
    let (_, bodies) = leave.scene.service.own_removal_requests();
    assert_eq!(bodies[0], bodies[1]);
    assert!(leave.is_removed());
}

#[test]
fn a_refusal_that_spends_the_review_is_stale_only_when_the_first_answer_was_received() {
    for code in ["challenge_expired", "challenge_spent", "removal_changed"] {
        for lost in [false, true] {
            let mut leave = Removal::enrolled(true);
            leave.prepare(8, Ok(false));
            if lost {
                leave.scene.service.instead(SENDS, Instead::IsLost);
                // The removal may have counted, but this check cannot establish that.
                leave
                    .scene
                    .service
                    .instead(ASKS, retryable(503, "approval_unavailable"));
            }
            leave
                .scene
                .service
                .instead(SENDS, Instead::refuses(409, code));
            let message = leave.prompt(8);
            leave.signs(8, &message);
            leave.scene.pass(3 * SECOND);
            leave.left(
                8,
                if lost {
                    Leaving::NotConfirmed
                } else {
                    Leaving::Stale
                },
            );
            let requests = 1 + usize::from(lost);
            leave.counts(requests, 1, requests);
            if lost {
                let (_, bodies) = leave.scene.service.own_removal_requests();
                assert_eq!(bodies[0], bodies[1]);
            }
            assert_eq!(leave.is_removed(), lost);
        }
    }
}

#[test]
fn a_first_expiry_refusal_spends_a_device_key_review_too() {
    let mut leave = Removal::enrolled(false);
    leave
        .scene
        .service
        .instead(SENDS, Instead::refuses(409, "challenge_expired"));
    leave.prepare(8, Ok(false));
    leave.confirm(8, Leaving::Stale);
    leave.counts(1, 0, 1);
    assert!(!leave.is_removed());
}

#[test]
fn a_known_refusal_uses_the_service_word_without_a_second_signed_request() {
    for (reply, code) in [
        (
            Instead::refuses(409, "approver_changed"),
            "approver_changed",
        ),
        (retryable(429, "rate_limited"), "rate_limited"),
    ] {
        let mut leave = Removal::enrolled(true);
        leave.scene.service.instead(SENDS, reply);
        leave.prepare(8, Ok(false));
        let message = leave.prompt(8);
        leave.signs(8, &message);
        leave.left(8, Leaving::Refused(code.into()));
        leave.counts(1, 1, 1);
        assert!(!leave.is_removed());
    }
}

#[test]
fn cancellation_spends_the_review_and_only_a_new_preparation_adds_a_challenge() {
    use cortexkit_fed_client::approvals::SignerError;

    let mut leave = Removal::enrolled(true);
    leave.prepare(8, Ok(false));
    let message = leave.prompt(8);
    leave
        .scene
        .order(Order::SignLeaving(8, Private(Err(SignerError::Cancelled))));
    leave.left(8, Leaving::Cancelled);
    leave.counts(1, 1, 0);
    leave.signs(8, &message);
    leave.confirm(8, Leaving::Stale);
    leave.counts(1, 1, 0);

    leave.scene.service.instead(ASKS, warning(&["true"]));
    leave.prepare(9, Ok(true));
    leave.counts(2, 1, 0);
    assert!(!leave.is_removed());
}

#[test]
fn an_expired_review_before_the_press_never_prompts() {
    let mut leave = Removal::new(with_approval_key(Scene::real()));
    leave.scene.service.questions_live(SECOND);
    leave.prepare(8, Ok(false));
    std::thread::sleep(SECOND);
    leave.confirm(8, Leaving::Stale);
    leave.counts(1, 0, 0);
    assert!(!leave.is_removed());
}

#[test]
fn expiry_while_waiting_for_a_signature_drops_the_late_signature() {
    let mut leave = Removal::new(with_approval_key(Scene::real()));
    leave.scene.service.questions_live(2 * SECOND);
    leave.prepare(8, Ok(false));
    let message = leave.prompt(8);
    leave.left(8, Leaving::Stale);
    leave.signs(8, &message);
    leave.confirm(8, Leaving::Stale);
    leave.counts(1, 1, 0);
    assert!(!leave.is_removed());
}

#[test]
fn the_slot_remembers_the_highest_number_even_after_forget_failure_and_confirm() {
    let mut leave = Removal::enrolled(true);
    leave.prepare(8, Ok(false));
    for ignored in [8, 0, 7] {
        leave.scene.order(Order::PrepareLeave(ignored));
    }
    leave.confirm(7, Leaving::Stale);
    leave.counts(1, 0, 0);

    leave.scene.order(Order::ForgetLeave(8));
    leave.scene.order(Order::PrepareLeave(8));
    leave.confirm(8, Leaving::Stale);
    leave.counts(1, 0, 0);

    leave.prepare(10, Ok(false));
    leave
        .scene
        .service
        .instead(ASKS, retryable(429, "rate_limited"));
    leave.prepare(
        11,
        Err(LeavePreparationFailure::Refused("rate_limited".into())),
    );
    leave.scene.order(Order::PrepareLeave(11));
    leave.confirm(10, Leaving::Stale);
    leave.confirm(11, Leaving::Stale);
    leave.counts(3, 0, 0);

    leave.prepare(13, Ok(false));
    leave.scene.order(Order::PrepareLeave(12));
    leave.scene.order(Order::ForgetLeave(11));
    let message = leave.prompt(13);
    leave.signs(13, &message);
    leave.left(13, Leaving::Gone);
    leave.scene.order(Order::PrepareLeave(13));
    leave.confirm(13, Leaving::Stale);
    leave.counts(4, 1, 1);
    assert!(leave.is_removed());
}

#[test]
fn an_old_confirm_and_signature_cannot_consume_the_live_prompt() {
    let mut leave = Removal::enrolled(true);
    leave.prepare(8, Ok(false));
    leave.scene.order(Order::ForgetLeave(8));
    leave.prepare(9, Ok(false));
    let message = leave.prompt(9);
    leave.confirm(8, Leaving::Stale);
    // Even the correct signature is not an answer to a different numbered prompt.
    leave.signs(8, &message);
    leave.confirm(8, Leaving::Stale);
    leave.counts(2, 1, 0);
    leave.signs(9, &message);
    leave.left(9, Leaving::Gone);
    leave.counts(2, 1, 1);
}

#[test]
fn a_phone_without_an_account_or_pending_enrollment_uses_only_the_local_review() {
    let mut leave = Removal::new(Scene::still_and_empty());
    leave.prepare(8, Ok(false));
    leave.confirm(8, Leaving::Gone);
    leave.confirm(8, Leaving::Stale);
    leave.counts(0, 0, 0);
    assert!(leave.scene.phone.store.account_pin().unwrap().is_none());
}

#[test]
fn a_failing_lookup_before_preparation_is_not_a_local_review() {
    let mut leave = Removal::new(Scene::still_and_empty());
    leave.scene.standing();
    leave.scene.phone.is_closed(true);
    leave.prepare(8, Err(LeavePreparationFailure::NotConfirmed));
    leave.scene.phone.is_closed(false);
    leave.confirm(8, Leaving::Stale);
    leave.counts(0, 0, 0);
}

#[test]
fn a_failing_second_lookup_spends_both_remote_and_local_only_reviews() {
    for account in [false, true] {
        let mut leave = if account {
            Removal::enrolled(true)
        } else {
            Removal::new(Scene::still_and_empty())
        };
        leave.prepare(8, Ok(false));
        leave.scene.phone.is_closed(true);
        leave.confirm(8, Leaving::Stale);
        leave.scene.phone.is_closed(false);
        leave.confirm(8, Leaving::Stale);
        leave.counts(usize::from(account), 0, 0);
        assert_eq!(
            leave.scene.phone.store.account_pin().unwrap().is_some(),
            account
        );
        if account {
            assert!(!leave.is_removed());
        }
    }
}

#[test]
fn changing_or_forgetting_the_registered_key_never_switches_a_review_to_another_key() {
    for replaced in [false, true] {
        let mut leave = Removal::enrolled(true);
        leave.prepare(8, Ok(false));
        if replaced {
            let registration = leave
                .scene
                .service
                .knows_key(leave.scene.phone.key(), &crate::approver::another_public());
            leave
                .scene
                .phone
                .store
                .keep_approval_key(&registration)
                .unwrap();
        } else {
            leave.scene.phone.store.forget_approval_key().unwrap();
        }
        leave.confirm(8, Leaving::Stale);
        leave.counts(1, 0, 0);
        assert!(!leave.is_removed());
    }
}

#[test]
fn driver_shutdown_leaves_nothing_for_the_next_driver_to_confirm() {
    let mut leave = Removal::new(Scene::real());
    leave.prepare(8, Ok(false));
    leave.scene.starts_again();
    leave.confirm(8, Leaving::Stale);
    leave.counts(1, 0, 0);
    leave.prepare(1, Ok(false));
    leave.confirm(1, Leaving::Gone);
    leave.counts(2, 0, 1);
}

#[test]
fn a_delayed_preparation_can_be_forgotten_without_signing() {
    let mut leave = Removal::enrolled(true);
    leave.scene.service.instead(ASKS, Instead::After(SECOND));
    leave.scene.order(Order::PrepareLeave(8));
    leave.scene.service_sees(|lines| {
        lines.iter().any(
            |line| matches!(line, phone_net::fakes::ServiceSeen::Asked(route) if route == ASKS),
        )
    });
    leave.counts(1, 0, 0);
    leave.scene.order(Order::ForgetLeave(8));
    leave.scene.order(Order::ConfirmLeave(8));
    leave.scene.pass(SECOND);
    assert_eq!(leave.scene.next(), Report::LeavePrepared(8, Ok(false)));
    leave.left(8, Leaving::Stale);
    leave.counts(1, 0, 0);
}
