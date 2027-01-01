//! The driver alone against the account service, with the work loop played by the test.

use cortexkit_fed_client::CredentialStore as _;
use fed_core::identity::DeviceKeypair;
use phone_core::{Order, RemovingOrder, RemovingReport, Report};
use phone_devices::account_removal::{
    Account, AccountLifetime, CheckedPreview, ConfirmGate, Correlation, DecisionEnd,
    DecisionResult, DeviceRecordOffer, DeviceRecordRead, DeviceRecordReadId, DriverHandle,
    DriverRequest, GateAnswer, GateRequest, HandleDiscard, HandleSlot, OperationId, PrepareEnd,
    PrepareResult, RegistrationRevision, ReviewedTarget, Sheet, SheetId,
};
use phone_devices::{Private, RosterIdentity};
use phone_net::fakes::{ACCOUNT, Device, Instead};
use remove_computer::{Decision, Refusal, Roster};

use crate::approver::{another_public, key, public, sign};
use crate::scene::Scene;

const RECORD: &str = "device/record";
const ASKS: &str = "device/removals/other/challenge";
const SENDS: &str = "device/removals/other";
const REGISTRATION: RegistrationRevision = RegistrationRevision(100);
const SIGN_IN: AccountLifetime = AccountLifetime(200);
const SHEET: Sheet = Sheet {
    account: SIGN_IN,
    id: SheetId(300),
};

fn operation(number: u64) -> Correlation {
    Correlation {
        sheet: SHEET,
        operation: OperationId(number),
    }
}

fn enrolled(name: &str, enrollment: &str) -> Device {
    Device::enrolled(&DeviceKeypair::generate().unwrap(), name, enrollment)
}

fn order(scene: &mut Scene, order: RemovingOrder) {
    scene.order(Order::Removing(order));
}

fn request(scene: &mut Scene, request: DriverRequest) {
    order(scene, RemovingOrder::Do(request));
}

fn start(scene: &mut Scene, registration: RegistrationRevision) {
    scene.order(Order::Network {
        addresses: Vec::new(),
        proxy: None,
    });
    order(
        scene,
        RemovingOrder::Start {
            account: Account {
                lifetime: SIGN_IN,
                id: Private(ACCOUNT.to_owned()),
            },
            registration,
        },
    );
}

struct Removal {
    scene: Scene,
    target: ReviewedTarget,
    next: u64,
}

impl Removal {
    fn new(mut scene: Scene, linked: usize, whole: bool) -> Self {
        let key = scene.service.knows_key(scene.phone.key(), &public());
        scene.phone.store.keep_approval_key(&key).unwrap();
        let target = enrolled("Cedar workstation", "reviewed-enrollment");
        let mut devices = vec![target.clone()];
        for i in 0..linked {
            let mut app = enrolled("Cedar client", &format!("app-enrollment-{i}"));
            app.serves = false;
            devices.push(app);
        }
        let linked: Vec<_> = devices[1..].iter().map(|device| device.key).collect();
        scene.service.other_removal_entries(whole, &linked);
        scene.service.lists(&devices);
        start(&mut scene, REGISTRATION);
        scene.order(Order::Account(true));
        let Report::Removing(RemovingReport::Registry(Private(account), Private(rows))) =
            scene.next()
        else {
            panic!("expected authenticated removal registry");
        };
        assert_eq!(account, ACCOUNT);
        let row = rows
            .iter()
            .find(|row| row.identity.x25519_pubkey_hex() == target.key.to_hex())
            .unwrap();
        Self {
            scene,
            target: ReviewedTarget::from(row),
            next: 1,
        }
    }

    fn next_operation(&mut self) -> Correlation {
        let now = operation(self.next);
        self.next += 1;
        now
    }

    fn next_report(&self) -> RemovingReport {
        loop {
            match self.scene.next() {
                Report::Removing(RemovingReport::Registry(..)) => continue,
                // The same answer once more, for whoever didn't ask. It comes before or after the one for whoever did.
                Report::Removing(RemovingReport::OfferObserved(..)) => continue,
                Report::Removing(report) => return report,
                other => panic!("not a removal report: {other:?}"),
            }
        }
    }

    fn prepare(&mut self) -> PrepareEnd {
        let correlation = self.next_operation();
        request(
            &mut self.scene,
            DriverRequest::Prepare {
                correlation,
                registration: REGISTRATION,
                target: self.target.clone(),
            },
        );
        let RemovingReport::Prepared(end) = self.next_report() else {
            panic!("expected preparation end")
        };
        assert_eq!(end.correlation, correlation);
        end
    }

    fn prepared(&mut self) -> (Correlation, DriverHandle, CheckedPreview) {
        let end = self.prepare();
        let PrepareResult::Preview(preview) = end.result else {
            panic!("expected checked preview, got {:?}", end.result)
        };
        let handle = DriverHandle::new(preview.value.0.prepared);
        assert_ne!(handle.number(), 0);
        (end.correlation, handle, preview)
    }

    fn confirm(&mut self, prepared: DriverHandle) -> Correlation {
        let correlation = self.next_operation();
        request(
            &mut self.scene,
            DriverRequest::Confirm {
                correlation,
                registration: REGISTRATION,
                prepared,
            },
        );
        correlation
    }

    fn retry(&mut self, retry: DriverHandle) -> DecisionEnd {
        let correlation = self.next_operation();
        request(
            &mut self.scene,
            DriverRequest::Retry {
                correlation,
                registration: REGISTRATION,
                retry,
            },
        );
        self.decided(correlation)
    }

    fn decided(&self, correlation: Correlation) -> DecisionEnd {
        let RemovingReport::Decided(end) = self.next_report() else {
            panic!("expected a decision end")
        };
        assert_eq!(end.correlation, correlation);
        assert_eq!(end.registration, REGISTRATION);
        end
    }

    fn gate(&self, correlation: Correlation, gate: ConfirmGate) -> GateRequest {
        let request = GateRequest { correlation, gate };
        assert_eq!(self.next_report(), RemovingReport::Gate(request));
        request
    }

    fn answer(&mut self, gate: GateRequest, answer: GateAnswer) {
        request(
            &mut self.scene,
            DriverRequest::Gate {
                request: gate,
                answer,
            },
        );
    }

    fn prompt(&mut self, correlation: Correlation) -> Vec<u8> {
        let gate = self.gate(correlation, ConfirmGate::BeforePrompt);
        self.answer(gate, GateAnswer::Allow);
        let RemovingReport::ToSign(number, Private(message)) = self.next_report() else {
            panic!("expected the prompt")
        };
        assert_eq!(number, correlation);
        message
    }

    fn sign(&mut self, correlation: Correlation, message: &[u8]) -> GateRequest {
        order(
            &mut self.scene,
            RemovingOrder::Sign(correlation, Private(Ok(sign(&key(), message)))),
        );
        self.gate(correlation, ConfirmGate::BeforeSignature)
    }

    fn sign_and_send(&mut self, correlation: Correlation) -> DecisionEnd {
        let message = self.prompt(correlation);
        let gate = self.sign(correlation, &message);
        self.answer(gate, GateAnswer::Allow);
        self.decided(correlation)
    }

    fn counts(&self, challenges: usize, submissions: usize, decisions: usize) {
        assert_eq!(
            self.scene.service.other_removal_counts(),
            (challenges, submissions, decisions)
        );
    }
}

#[test]
fn either_scope_keeps_the_sdk_order_and_retiring_is_confirmed() {
    for (whole, linked) in [(false, 0), (true, 2)] {
        let mut test = Removal::new(Scene::still(), linked, whole);
        let (_, handle, checked) = test.prepared();
        let preview = checked.value.0;
        assert_eq!(preview.whole, whole);
        assert_eq!(preview.entries.len(), 1 + usize::from(whole) + linked);
        assert_eq!(preview.entries[0].roster, Roster::Devices);
        assert_eq!(
            preview.entries[0].id,
            test.target.identity.0.x25519_pubkey_hex()
        );
        if whole {
            assert_eq!(preview.entries[1].roster, Roster::Keys);
            assert_eq!(preview.entries[2].roster, Roster::Devices);
            assert!(preview.entries[2].id < preview.entries[3].id);
        }
        let correlation = test.confirm(handle);
        let end = test.sign_and_send(correlation);
        let DecisionResult::Confirmed(receipt) = end.result else {
            panic!("expected receipt: {:?}", end.result)
        };
        assert_eq!(receipt.target, checked.target);
        assert!(
            matches!(receipt.into_value(), Decision::Confirmed { whole: scope, entries, finished: false }
            if scope == whole && entries == preview.entries)
        );
        assert!(end.retry.is_none());
        let repeated = test.confirm(handle);
        assert_eq!(
            test.decided(repeated).result,
            DecisionResult::CancelledOrLost
        );
        test.counts(1, 1, 1);
    }
}

#[test]
fn the_offer_uses_the_header_only_and_distinguishes_no_answer() {
    let mut test = Removal::new(Scene::still(), 0, true);
    for (id, (features, expected)) in [
        (
            Some("another, removals-other , yet-another"),
            DeviceRecordOffer::Advertised,
        ),
        (
            Some("removals-other-v2, Removals-Other"),
            DeviceRecordOffer::Withdrawn,
        ),
        (None, DeviceRecordOffer::Withdrawn),
    ]
    .into_iter()
    .enumerate()
    {
        test.scene.service.removal_features(features);
        offer(&mut test, id as u64, expected);
    }
    test.scene.service.instead(RECORD, Instead::NeverArrives);
    offer(&mut test, 3, DeviceRecordOffer::Unavailable);
    test.scene
        .service
        .instead(RECORD, Instead::refuses(401, "auth_failed"));
    offer(&mut test, 4, DeviceRecordOffer::Unavailable);
    // A service without the feature has no challenge route either, and says so.
    assert_eq!(test.prepare().result, PrepareResult::ServiceWithdrawn);
    test.counts(1, 0, 0);
}

fn offer(test: &mut Removal, id: u64, expected: DeviceRecordOffer) {
    let read = DeviceRecordRead {
        account: SIGN_IN,
        id: DeviceRecordReadId(id),
    };
    order(&mut test.scene, RemovingOrder::ReadOffer(read));
    assert_eq!(test.next_report(), RemovingReport::Offered(read, expected));
}

#[test]
fn each_gate_is_one_shot_and_a_no_keeps_the_signature_off_the_wire() {
    let mut test = Removal::new(Scene::still(), 0, true);
    for stop_at in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature] {
        let (_, handle, _) = test.prepared();
        let correlation = test.confirm(handle);
        let gate = match stop_at {
            ConfirmGate::BeforePrompt => test.gate(correlation, stop_at),
            ConfirmGate::BeforeSignature => {
                let message = test.prompt(correlation);
                test.sign(correlation, &message)
            }
        };
        // An answer to the other gate, even for this operation, cannot open the waiting gate.
        let other_gate = if stop_at == ConfirmGate::BeforePrompt {
            ConfirmGate::BeforeSignature
        } else {
            ConfirmGate::BeforePrompt
        };
        test.answer(
            GateRequest {
                gate: other_gate,
                ..gate
            },
            GateAnswer::Allow,
        );
        test.answer(gate, GateAnswer::Deny);
        test.answer(gate, GateAnswer::Allow);
        assert_eq!(
            test.decided(correlation).result,
            DecisionResult::CancelledOrLost
        );
    }
    test.counts(2, 0, 0);
}

#[test]
fn a_closed_page_cannot_sign_and_an_abandoned_call_has_no_end() {
    let mut test = Removal::new(Scene::still(), 0, false);
    let (_, handle, _) = test.prepared();
    let correlation = test.confirm(handle);
    let message = test.prompt(correlation);
    request(&mut test.scene, DriverRequest::Abandon(correlation));
    request(&mut test.scene, DriverRequest::ClosePrompt(correlation));
    order(
        &mut test.scene,
        RemovingOrder::Sign(correlation, Private(Ok(sign(&key(), &message)))),
    );
    let repeated = test.confirm(handle);
    assert_eq!(
        test.decided(repeated).result,
        DecisionResult::CancelledOrLost
    );
    test.scene.nothing();
    test.counts(1, 0, 0);
}

fn refuses(status: u16, code: &str) -> Instead {
    let mut body = serde_json::json!({"error": code});
    if status == 429 {
        body["retry_after_s"] = 60.into();
    }
    Instead::says(status, &body.to_string())
}

#[test]
fn challenge_refusals_do_not_ask_for_a_signature() {
    let mut test = Removal::new(Scene::still(), 0, true);
    for (status, code, result) in [
        (401, "auth_failed", PrepareResult::Refused(Refusal::Other)),
        (
            401,
            "approver_removed",
            PrepareResult::Refused(Refusal::PhoneRemoved),
        ),
        (
            403,
            "step_up_required",
            PrepareResult::Refused(Refusal::Other),
        ),
        (
            403,
            "action_key_required",
            PrepareResult::Refused(Refusal::NoKey),
        ),
        (
            403,
            "target_not_allowed",
            PrepareResult::Refused(Refusal::NotAllowed),
        ),
        (
            404,
            "target_not_found",
            PrepareResult::Refused(Refusal::Gone),
        ),
        (404, "removal_not_found", PrepareResult::ServiceWithdrawn),
        (405, "method_not_allowed", PrepareResult::Unreachable),
        (409, "removal_self", PrepareResult::Refused(Refusal::Other)),
        (
            409,
            "approver_changed",
            PrepareResult::Refused(Refusal::Other),
        ),
        (
            429,
            "challenge_limit",
            PrepareResult::Refused(Refusal::TooMany),
        ),
        (
            429,
            "rate_limited",
            PrepareResult::Refused(Refusal::TooMany),
        ),
    ] {
        test.scene.service.instead(ASKS, refuses(status, code));
        assert_eq!(test.prepare().result, result, "{code}");
    }
    test.counts(12, 0, 0);
}

#[test]
fn the_verified_row_must_still_have_both_keys_and_the_reviewed_enrollment() {
    let mut test = Removal::new(Scene::still(), 0, true);
    let original = test.target.identity.0.clone();
    for (ed, enrollment) in [
        ("48".repeat(32), original.enrollment_id()),
        (original.ed25519_pubkey_hex().to_owned(), "older-enrollment"),
    ] {
        test.target.identity =
            Private(RosterIdentity::new(original.x25519_pubkey_hex(), &ed, enrollment).unwrap());
        assert_eq!(test.prepare().result, PrepareResult::Refused(Refusal::Gone));
    }
    test.counts(0, 0, 0);
}

#[test]
fn signed_refusals_are_definite_only_when_the_sdk_can_read_them() {
    let mut test = Removal::new(Scene::real(), 0, false);
    let refused = |why| Some(DecisionResult::Refused(why));
    for (status, code, definite) in [
        (401, "signature_invalid", refused(Refusal::Other)),
        (409, "removal_changed", refused(Refusal::Changed)),
        (409, "challenge_expired", refused(Refusal::TooLate)),
        (409, "challenge_spent", refused(Refusal::Other)),
        (409, "attestation_spent", None),
        (409, "attestation_expired", None),
        (
            404,
            "removal_not_found",
            Some(DecisionResult::ServiceWithdrawn),
        ),
    ] {
        let (_, handle, _) = test.prepared();
        test.scene.service.instead(SENDS, refuses(status, code));
        let is_definite = definite.is_some();
        if !is_definite {
            // An unrecognized reply is unusable, and the SDK may make its one automatic repeat.
            test.scene.service.instead(SENDS, refuses(status, code));
        }
        let correlation = test.confirm(handle);
        let end = test.sign_and_send(correlation);
        assert_eq!(
            end.result,
            definite.unwrap_or(DecisionResult::Unknown),
            "{code}"
        );
        assert_eq!(end.retry.is_some(), !is_definite, "{code}");
    }
    test.counts(7, 9, 0);
}

fn counted_without_answer(test: &mut Removal) -> (Correlation, DriverHandle) {
    let (_, prepared, _) = test.prepared();
    test.scene.service.instead(SENDS, Instead::IsLost);
    test.scene
        .service
        .instead(SENDS, Instead::refuses(409, "approver_changed"));
    let correlation = test.confirm(prepared);
    let end = test.sign_and_send(correlation);
    assert_eq!(end.result, DecisionResult::Unknown);
    let retry = end.retry.expect("the SDK kept the original signed request");
    assert_ne!(retry.number(), 0);
    assert_ne!(retry, prepared);
    test.counts(1, 2, 1);
    (correlation, retry)
}

#[test]
fn the_explicit_retry_gets_the_stored_receipt_and_does_not_sign_or_count_again() {
    let mut test = Removal::new(Scene::real(), 1, true);
    let (_, retry) = counted_without_answer(&mut test);
    assert!(matches!(
        test.retry(retry).result,
        DecisionResult::Confirmed(_)
    ));
    let repeated = test.retry(retry);
    assert_eq!(repeated.result, DecisionResult::Unknown);
    assert!(repeated.retry.is_none());
    test.counts(1, 3, 1);
}

#[test]
fn a_replacement_registration_cannot_use_an_old_retry_even_before_the_new_start() {
    let mut test = Removal::new(Scene::real(), 0, false);
    let (_, retry) = counted_without_answer(&mut test);
    let registration = test
        .scene
        .service
        .knows_key(test.scene.phone.key(), &another_public());
    test.scene
        .phone
        .store
        .keep_approval_key(&registration)
        .unwrap();
    let end = test.retry(retry);
    assert_eq!(end.result, DecisionResult::Unknown);
    assert!(end.retry.is_none());
    start(&mut test.scene, RegistrationRevision(101));
    assert!(test.retry(retry).retry.is_none());
    test.counts(1, 2, 1);
}

#[test]
fn a_retry_handle_is_not_carried_to_the_next_driver() {
    let mut test = Removal::new(Scene::real(), 0, false);
    let (_, retry) = counted_without_answer(&mut test);
    test.scene.starts_again();
    start(&mut test.scene, REGISTRATION);
    let end = test.retry(retry);
    assert_eq!(end.result, DecisionResult::Unknown);
    assert!(end.retry.is_none());
    test.counts(1, 2, 1);
}

#[test]
fn discard_end_and_driver_shutdown_drop_their_handles() {
    let mut test = Removal::new(Scene::real(), 0, false);
    let (origin, discarded, _) = test.prepared();
    request(
        &mut test.scene,
        DriverRequest::Discard(HandleDiscard {
            origin,
            slot: HandleSlot::Preparation,
            handle: discarded,
        }),
    );
    let attempt = test.confirm(discarded);
    assert_eq!(
        test.decided(attempt).result,
        DecisionResult::CancelledOrLost
    );
    let (_, before_end, _) = test.prepared();
    order(&mut test.scene, RemovingOrder::End);
    start(&mut test.scene, REGISTRATION);
    let attempt = test.confirm(before_end);
    assert_eq!(
        test.decided(attempt).result,
        DecisionResult::CancelledOrLost
    );
    let (_, before_shutdown, _) = test.prepared();
    test.scene.starts_again();
    start(&mut test.scene, REGISTRATION);
    let attempt = test.confirm(before_shutdown);
    assert_eq!(
        test.decided(attempt).result,
        DecisionResult::CancelledOrLost
    );
    let (origin, later) = counted_after_restart(&mut test);
    assert_ne!(later, before_shutdown);
    request(
        &mut test.scene,
        DriverRequest::Discard(HandleDiscard {
            origin,
            slot: HandleSlot::Retry,
            handle: later,
        }),
    );
    assert!(test.retry(later).retry.is_none());
    test.counts(4, 2, 1);
}

fn counted_after_restart(test: &mut Removal) -> (Correlation, DriverHandle) {
    test.scene.hears_lists = true;
    test.scene.order(Order::Account(true));
    until_list(&test.scene);
    test.scene.hears_lists = false;
    let (_, prepared, _) = test.prepared();
    test.scene.service.instead(SENDS, Instead::IsLost);
    test.scene.service.instead(SENDS, Instead::IsLost);
    let correlation = test.confirm(prepared);
    let end = test.sign_and_send(correlation);
    assert_eq!(end.result, DecisionResult::Unknown);
    (correlation, end.retry.unwrap())
}

fn until_list(scene: &Scene) -> Vec<Report> {
    let mut reports = Vec::new();
    loop {
        let next = scene.next();
        if matches!(
            next,
            Report::Joining(phone_core::phone_join::Event::ListThere)
        ) {
            return reports;
        }
        reports.push(next);
    }
}

#[test]
fn registry_includes_non_serving_apps_and_changes_only_with_the_list_or_connection() {
    let mut scene = Scene::real();
    scene.hears_account = true;
    scene.hears_lists = true;
    scene.hears_devices = true;
    let computer = enrolled("Cedar", "computer-enrollment");
    let mut app = enrolled("Cedar client", "app-enrollment");
    app.serves = false;
    let legacy = Device::new(scene.computer().key(), "Old computer");
    scene
        .service
        .lists(&[computer.clone(), app.clone(), legacy]);
    start(&mut scene, REGISTRATION);
    scene.order(Order::Account(true));
    let first = until_list(&scene);
    assert!(first.iter().any(|r| matches!(r, Report::AccountComputers(list)
        if list.iter().map(|row| row.name.as_str()).collect::<Vec<_>>() == ["Cedar", "Old computer"])));
    let registry = |reports: &[Report]| {
        reports
            .iter()
            .filter_map(|r| match r {
                Report::Removing(report @ RemovingReport::Registry(..)) => Some(report.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let first_registry = registry(&first);
    let [RemovingReport::Registry(Private(account), Private(rows))] = &first_registry[..] else {
        panic!("expected one whole registry")
    };
    assert_eq!(account, ACCOUNT);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|row| row.name == "Cedar" && row.serves));
    assert!(
        rows.iter()
            .any(|row| row.name == "Cedar client" && !row.serves && row.last_seen_ms() == 1)
    );
    scene.service.changes(app.clone().offline());
    assert!(registry(&until_list(&scene)).is_empty());
    app.name = "Cedar application".to_owned();
    scene.service.changes(app);
    let changed = until_list(&scene);
    assert!(
        changed
            .iter()
            .all(|r| !matches!(r, Report::AccountComputers(_)))
    );
    let updated = registry(&changed);
    assert_eq!(updated.len(), 1);
    assert_ne!(updated, first_registry);
    scene.service.breaks();
    let reconnected = until_list(&scene);
    let connected = reconnected
        .iter()
        .position(|r| matches!(r, Report::Devices(phone_devices::Event::Connected)))
        .unwrap();
    let reading = reconnected
        .iter()
        .position(|r| matches!(r, Report::Removing(RemovingReport::Registry(..))))
        .unwrap();
    assert!(connected < reading);
    assert_eq!(registry(&reconnected), updated);
}

#[test]
fn the_registry_is_told_again_on_request_and_the_review_stays() {
    let mut test = Removal::new(Scene::still(), 0, true);
    let (_, prepared, _) = test.prepared();
    for _ in 0..2 {
        order(&mut test.scene, RemovingOrder::TellRegistry);
        let Report::Removing(RemovingReport::Registry(Private(account), Private(rows))) =
            test.scene.next()
        else {
            panic!("expected the registry once more");
        };
        assert_eq!(account, ACCOUNT);
        assert!(
            rows.iter()
                .any(|row| test.target == ReviewedTarget::from(row))
        );
        test.scene.nothing();
    }
    // The client and its review are the same as before.
    let correlation = test.confirm(prepared);
    assert!(matches!(
        test.sign_and_send(correlation).result,
        DecisionResult::Confirmed(_)
    ));
    test.counts(1, 1, 1);

    let mut unlisted = Scene::still();
    start(&mut unlisted, REGISTRATION);
    order(&mut unlisted, RemovingOrder::TellRegistry);
    unlisted.nothing();
    order(&mut unlisted, RemovingOrder::End);
    order(&mut unlisted, RemovingOrder::TellRegistry);
    unlisted.nothing();
}

#[test]
fn orders_reports_and_the_record_do_not_disclose_removal_material() {
    let mut test = Removal::new(Scene::real(), 0, false);
    let (_, prepared, preview) = test.prepared();
    let confirm = order_with_handle(prepared);
    let auth = test.scene.phone.store.approval_key().unwrap().unwrap();
    let token = test.scene.phone.store.renewal_token().unwrap();
    let mut diagnostics = vec![format!("{confirm:?}"), format!("{preview:?}")];
    let correlation = test.confirm(prepared);
    test.scene.service.instead(SENDS, Instead::IsLost);
    test.scene.service.instead(SENDS, Instead::IsLost);
    let end = test.sign_and_send(correlation);
    assert!(end.retry.is_some());
    diagnostics.push(format!("{end:?}"));
    diagnostics.push(format!("{:?}", test.scene.record()));
    for text in diagnostics {
        for secret in [
            test.target.signed_name.0.as_str(),
            test.target.identity.0.x25519_pubkey_hex(),
            auth.p256_pubkey_hex.as_str(),
            token.as_str(),
        ] {
            assert!(!text.contains(secret), "removal data in Debug or record");
        }
        assert!(!text.contains(&format!("DriverHandle({})", prepared.number())));
        assert!(!text.contains(&format!("DriverHandle({})", end.retry.unwrap().number())));
        assert!(!text.contains(&format!("prepared: {}", prepared.number())));
    }
}

fn order_with_handle(prepared: DriverHandle) -> Order {
    Order::Removing(RemovingOrder::Do(DriverRequest::Confirm {
        correlation: operation(400),
        registration: REGISTRATION,
        prepared,
    }))
}
