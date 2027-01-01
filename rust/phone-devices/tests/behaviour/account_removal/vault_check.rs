use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterIdentity};
use remove_computer::{Entry, Refusal, Roster};
use serde_json::{Value, json};

use super::consent::{HANDLE, LIMIT, START, answer, at, check};
use super::gates::{allow, assert_prepare, confirm, decided};
use super::inputs::{
    SHEET, eligible, expect_prepare, facts, fresh_sheet, prepared, preview, registry_at, row,
};
use super::outcome::receipt;

pub(super) const FINGERPRINT: &str = "fedcba9876543210fedcba9876543210";
pub(super) const CHECK_ID: &str = "0123456789abcdef0123456789abcdef";
pub(super) const HOUR: i64 = 3_600_000;

pub(super) fn home() -> ChecklistHome {
    ChecklistHome {
        vault: VaultHome {
            device_key: Private("b0".repeat(32)),
            pairing: PairingGeneration(42),
            session: VaultSession(56),
        },
        target_fingerprint: Private(FINGERPRINT.into()),
        excludes_keys: true,
    }
}

fn home_changed(preparation: Correlation, home: Option<ChecklistHome>) -> Event {
    Event::ChecklistHomeChanged { preparation, home }
}

fn check_now(preparation: Correlation, home: ChecklistHome) -> Event {
    Event::ChecklistCheckNow { preparation, home }
}

pub(super) fn set_home(
    adapter: &mut AccountRemoval,
    now: i64,
    scope: Correlation,
    home: Option<ChecklistHome>,
) {
    assert!(at(adapter, now, home_changed(scope, home)).is_empty());
}

fn no_call(adapter: &mut AccountRemoval, now: i64, scope: Correlation, home: ChecklistHome) {
    assert!(at(adapter, now, check_now(scope, home)).is_empty());
}

pub(super) fn dispatch(
    adapter: &mut AccountRemoval,
    now: i64,
    scope: Correlation,
) -> VaultCheckTicket {
    let effects = at(adapter, now, check_now(scope, home()));
    let [Effect::VaultCheck(request)] = effects.as_slice() else {
        panic!("expected one vault CHECK, got {effects:?}");
    };
    assert_eq!(VaultCheck::METHOD, "secret.copies_check");
    assert_eq!(request.home, home().vault);
    assert_eq!(request.arguments.0, json!({"fingerprint": FINGERPRINT}));
    assert_eq!(
        adapter.vault_check_deadline(),
        Some(ElapsedMillis(now + HOUR))
    );
    assert!(!format!("{effects:?}").contains(FINGERPRINT));
    assert!(!format!("{effects:?}").contains(&home().vault.device_key.0));
    request.ticket
}

pub(super) fn checked(ticket: VaultCheckTicket, reply: Value) -> Event {
    Event::ChecklistChecked(ticket, VaultCheckResult::Reply(Private(reply)))
}

fn taken() -> Value {
    json!({"check_id": CHECK_ID, "expires_at_ms": 1798600000000_i64, "other": "raw-reply-marker"})
}

fn whole(row: &RosterDevice, handle: u64, extra: Vec<Entry>) -> CheckedPreview {
    let mut preview = preview(row, handle);
    preview.value.0.whole = true;
    preview.value.0.entries.extend(extra);
    preview
}

fn entry(roster: Roster, id: impl Into<String>) -> Entry {
    Entry {
        roster,
        id: id.into(),
    }
}

fn ready(
    extra: Vec<Entry>,
) -> (
    AccountRemoval,
    RosterDevice,
    LocalFacts,
    Correlation,
    DecisionResult,
) {
    let row = row("linux", true);
    let local = facts(&row, LocalPairing::None);
    let mut adapter = eligible(&row);
    let scope = expect_prepare(&mut adapter, SHEET, &row, local.clone());
    let checked = whole(&row, HANDLE, extra);
    let result = receipt(&checked, false);
    install_preview(&mut adapter, START, scope, checked);
    (adapter, row, local, scope, result)
}

fn install_preview(
    adapter: &mut AccountRemoval,
    now: i64,
    scope: Correlation,
    preview: CheckedPreview,
) {
    let effects = at(adapter, now, prepared(scope, preview));
    assert!(
        matches!(effects.as_slice(), [Effect::ChecklistScope(current)] if current.preparation == scope)
    );
}

pub(super) fn hand_off(adapter: &mut AccountRemoval, now: i64, local: &LocalFacts) -> Correlation {
    let attempt = confirm(adapter, now, local, HANDLE);
    allow(adapter, now, attempt, ConfirmGate::BeforePrompt);
    allow(adapter, now, attempt, ConfirmGate::BeforeSignature);
    attempt
}

#[test]
fn check_requires_verified_fingerprint_and_mixed_roster_exclusions() {
    let secondary = "d0".repeat(32);
    let extra = || {
        vec![
            entry(Roster::Devices, &secondary),
            entry(Roster::Keys, &home().vault.device_key.0),
        ]
    };
    let (mut adapter, _, _, scope, _) = ready(extra());
    set_home(&mut adapter, START, scope, None);
    no_call(&mut adapter, START, scope, home());

    let target = row("linux", true).identity.x25519_pubkey_hex().to_owned();
    for rejected in [
        ChecklistHome {
            target_fingerprint: Private(FINGERPRINT.to_uppercase()),
            ..home()
        },
        ChecklistHome {
            target_fingerprint: Private(FINGERPRINT[..31].into()),
            ..home()
        },
        ChecklistHome {
            excludes_keys: false,
            ..home()
        },
        ChecklistHome {
            vault: VaultHome {
                device_key: Private(target),
                ..home().vault
            },
            ..home()
        },
        ChecklistHome {
            vault: VaultHome {
                device_key: Private(secondary.clone()),
                ..home().vault
            },
            ..home()
        },
        ChecklistHome {
            vault: VaultHome {
                device_key: Private("b0".repeat(31)),
                ..home().vault
            },
            ..home()
        },
    ] {
        let (mut adapter, _, _, scope, _) = ready(extra());
        let page = adapter.page().unwrap();
        set_home(&mut adapter, START, scope, Some(rejected.clone()));
        no_call(&mut adapter, START, scope, rejected);
        assert_eq!(adapter.vault_check_deadline(), None);
        assert_eq!(adapter.page().unwrap(), page);
    }

    // Equal spelling in Keys is not a Devices alias: the verified exclusion proof decides.
    set_home(&mut adapter, START, scope, Some(home()));
    let different_session = ChecklistHome {
        vault: VaultHome {
            session: VaultSession(57),
            ..home().vault
        },
        ..home()
    };
    no_call(&mut adapter, START, scope, different_session);
    let different_pairing = ChecklistHome {
        vault: VaultHome {
            pairing: PairingGeneration(43),
            ..home().vault
        },
        ..home()
    };
    no_call(&mut adapter, START, scope, different_pairing);
    let different_target = ChecklistHome {
        target_fingerprint: Private("aa".repeat(16)),
        ..home()
    };
    no_call(&mut adapter, START, scope, different_target);
    no_call(
        &mut adapter,
        START,
        scope,
        ChecklistHome {
            excludes_keys: false,
            ..home()
        },
    );
    dispatch(&mut adapter, START, scope);
    no_call(&mut adapter, START, scope, home());
}

#[test]
fn check_first_available_before_prompt_or_signature_but_never_after_handoff() {
    for gates in 0..=2 {
        let (mut adapter, _, local, scope, _) = ready(vec![]);
        let attempt = confirm(&mut adapter, START, &local, HANDLE);
        for gate in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature]
            .into_iter()
            .take(gates)
        {
            allow(&mut adapter, LIMIT - 1, attempt, gate);
        }
        let before = adapter.page().unwrap();
        set_home(&mut adapter, LIMIT - 1, scope, Some(home()));
        no_call(&mut adapter, LIMIT - 1, attempt, home());
        if gates < 2 {
            dispatch(&mut adapter, LIMIT - 1, scope);
        }
        no_call(&mut adapter, LIMIT - 1, scope, home());
        assert_eq!(adapter.page().unwrap(), before);
        assert!(at(&mut adapter, LIMIT, Event::ChecklistWake).is_empty());
        assert_eq!(adapter.vault_check_deadline(), None);
        assert_eq!(
            adapter.page().unwrap(),
            before,
            "expiry cannot settle the driver's decision"
        );
    }

    let (mut adapter, _, local, scope, _) = ready(vec![]);
    let attempt = confirm(&mut adapter, START, &local, HANDLE);
    set_home(&mut adapter, START, scope, Some(home()));
    dispatch(&mut adapter, START, scope);
    allow(&mut adapter, LIMIT - 1, attempt, ConfirmGate::BeforePrompt);
    allow(
        &mut adapter,
        LIMIT - 1,
        attempt,
        ConfirmGate::BeforeSignature,
    );
    assert!(at(&mut adapter, LIMIT, Event::ChecklistWake).is_empty());
    assert_eq!(
        adapter.vault_check_deadline(),
        Some(ElapsedMillis(START + HOUR))
    );
}

#[test]
fn check_replies_are_single_use_and_never_revise_or_delay_the_loss_read() {
    let examples = include_str!("check_replies.jsonl").lines().map(|line| {
        let case: Value = serde_json::from_str(line).unwrap();
        let delay = match case["case"].as_str() {
            Some("taken") => Some(HOUR),
            Some("no_list" | "unknown") => Some(5_000),
            _ => None,
        };
        (
            delay,
            VaultCheckResult::Reply(Private(case["reply"].clone())),
        )
    });
    let invalid = [
        json!({"check_id": CHECK_ID.to_uppercase(), "expires_at_ms": 1}),
        json!({"check_id": &CHECK_ID[..31], "expires_at_ms": 1}),
        json!({"check_id": CHECK_ID, "expires_at_ms": 0}),
        json!({"check_id": CHECK_ID, "expires_at_ms": 1, "reason": "unknown"}),
        json!({"check_id": CHECK_ID, "expires_at_ms": 1, "error": {"code": "check_unknown"}}),
        json!({"check_id": CHECK_ID, "error": {"class": "permanent", "code": "phone_not_registered"}}),
    ]
    .into_iter()
    .map(|reply| (None, VaultCheckResult::Reply(Private(reply))));
    for (delay, result) in examples
        .chain(invalid)
        .chain([(None, VaultCheckResult::Lost)])
    {
        let (mut adapter, _, local, scope, _) = ready(vec![]);
        set_home(&mut adapter, START, scope, Some(home()));
        let actions = adapter.page().unwrap().actions;
        let read = check(&mut adapter, START, actions, &local);
        let waiting = adapter.page().unwrap();
        let ticket = dispatch(&mut adapter, START, scope);
        assert!(at(&mut adapter, START, Event::ChecklistChecked(ticket, result)).is_empty());
        // A contradictory duplicate must neither drop a valid check nor replace a refusal.
        let duplicate = if delay == Some(HOUR) {
            json!({"reason":"unknown"})
        } else {
            taken()
        };
        assert!(at(&mut adapter, START + 1, checked(ticket, duplicate)).is_empty());
        assert_eq!(
            adapter.vault_check_deadline(),
            delay.map(|delay| ElapsedMillis(START + delay))
        );
        no_call(&mut adapter, START + 1, scope, home());
        assert_eq!(adapter.page().unwrap(), waiting);

        let effects = at(&mut adapter, START + 1, answer(read, local.clone()));
        assert!(
            matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Confirm { correlation, registration, prepared })]
            if correlation.sheet == scope.sheet && *correlation != scope
                && *registration == super::inputs::KEY.registration && prepared.number() == HANDLE)
        );
        assert!(at(&mut adapter, START + 1, answer(read, local)).is_empty());
    }
}

#[test]
fn a_retryable_check_waits_and_late_replies_cannot_answer_the_next_attempt() {
    let (mut adapter, _, local, scope, _) = ready(vec![]);
    set_home(&mut adapter, START, scope, Some(home()));
    let mut ticket = dispatch(&mut adapter, START, scope);
    let mut now = START;
    let not_registered = json!({"error": {"class": "permanent", "code": "phone_not_registered"}});
    for (reply, register) in [
        (json!({"check_id": null, "reason": "no_list"}), false),
        (json!({"check_id": null, "reason": "unknown"}), false),
        (
            json!({"error": {"class": "transient", "code": "overloaded"}}),
            false,
        ),
        (not_registered.clone(), true),
        (not_registered, false),
    ] {
        let effects = at(&mut adapter, now, checked(ticket, reply));
        if register {
            assert!(
                matches!(effects.as_slice(), [Effect::RegisterVaultKeys(vault)] if *vault == home().vault)
            );
        } else {
            assert!(effects.is_empty());
        }
        let due = now + 5_000;
        assert_eq!(adapter.vault_check_deadline(), Some(ElapsedMillis(due)));
        assert_eq!(adapter.vault_check_retry_due(ElapsedMillis(due - 1)), None);
        no_call(&mut adapter, due - 1, scope, home());
        assert_eq!(
            adapter.vault_check_retry_due(ElapsedMillis(due)),
            Some(scope)
        );
        let next = dispatch(&mut adapter, due, scope);
        assert_ne!(next, ticket);
        assert!(at(&mut adapter, due, checked(ticket, taken())).is_empty());
        ticket = next;
        now = due;
    }
    assert!(at(&mut adapter, now, checked(ticket, taken())).is_empty());
    assert_eq!(
        adapter.vault_check_deadline(),
        Some(ElapsedMillis(now + HOUR))
    );
    no_call(&mut adapter, now + 5_000, scope, home());
    hand_off(&mut adapter, now + 5_000, &local);
}

#[test]
fn a_waiting_check_retry_ends_with_the_question_or_its_home() {
    for stop in 0..6 {
        let (mut adapter, _, local, scope, _) = ready(vec![]);
        set_home(&mut adapter, START, scope, Some(home()));
        let ticket = dispatch(&mut adapter, START, scope);
        let reply = checked(ticket, json!({"check_id": null, "reason": "no_list"}));
        let replied_at = if stop == 5 { LIMIT - 1 } else { START };
        assert!(at(&mut adapter, replied_at, reply).is_empty());
        if stop == 5 {
            assert_eq!(adapter.vault_check_deadline(), Some(ElapsedMillis(LIMIT)));
        }
        let now = START + 1;
        match stop {
            0 => {
                at(&mut adapter, now, Event::Tap(Tap::Dismiss(scope.sheet)));
            }
            1 => {
                at(&mut adapter, now, Event::Foreground(false));
            }
            2 => set_home(&mut adapter, now, scope, None),
            3 => {
                at(&mut adapter, now, Event::Reconnect(scope.sheet.account));
            }
            4 => {
                confirm(&mut adapter, now, &local, HANDLE);
            }
            _ => {
                at(&mut adapter, LIMIT, Event::ChecklistWake);
            }
        }
        assert_eq!(adapter.vault_check_deadline(), None, "end {stop}");
        let later = if stop == 5 { LIMIT } else { START + 5_000 };
        no_call(&mut adapter, later, scope, home());
    }
}

#[test]
fn exact_elapsed_expiry_drops_an_idle_or_unanswered_check_even_without_receipt() {
    let dispatched_at = START + 11;
    for answered in [false, true] {
        let (mut adapter, _, local, scope, _) = ready(vec![]);
        set_home(&mut adapter, dispatched_at, scope, Some(home()));
        let ticket = dispatch(&mut adapter, dispatched_at, scope);
        hand_off(&mut adapter, dispatched_at, &local);
        let before = adapter.page();
        if answered {
            assert!(at(&mut adapter, dispatched_at + 1, checked(ticket, taken())).is_empty());
        }
        assert!(at(&mut adapter, dispatched_at + HOUR - 1, Event::ChecklistWake).is_empty());
        assert_eq!(
            adapter.vault_check_deadline(),
            Some(ElapsedMillis(dispatched_at + HOUR))
        );
        let expiry_input = if answered {
            Event::ChecklistWake
        } else {
            checked(ticket, taken())
        };
        assert!(at(&mut adapter, dispatched_at + HOUR, expiry_input).is_empty());
        assert_eq!(adapter.vault_check_deadline(), None);
        assert_eq!(adapter.page(), before);
    }
}

#[test]
fn renewal_and_an_old_wake_or_reply_cannot_touch_a_newer_check() {
    let (mut adapter, row, local, scope, _) = ready(vec![]);
    set_home(&mut adapter, START, scope, Some(home()));
    let stale = dispatch(&mut adapter, START, scope);
    let attempt = confirm(&mut adapter, START, &local, HANDLE);
    let output = at(
        &mut adapter,
        START + 1,
        decided(attempt, DecisionResult::CancelledOrLost, None),
    );
    let renewal = assert_prepare(&output, attempt);
    assert_eq!(adapter.vault_check_deadline(), None);
    install_preview(
        &mut adapter,
        START + 2,
        renewal,
        whole(&row, HANDLE + 1, vec![]),
    );
    set_home(&mut adapter, START + 2, renewal, Some(home()));
    dispatch(&mut adapter, START + 2, renewal);
    set_home(&mut adapter, START + 2, scope, None);
    no_call(&mut adapter, START + 2, scope, home());
    assert!(
        at(
            &mut adapter,
            START + 2,
            Event::ChecklistChecked(stale, VaultCheckResult::Lost)
        )
        .is_empty()
    );
    let second = confirm(&mut adapter, START + 2, &local, HANDLE + 1);
    allow(&mut adapter, START + 2, second, ConfirmGate::BeforePrompt);
    allow(
        &mut adapter,
        START + 2,
        second,
        ConfirmGate::BeforeSignature,
    );
    assert!(at(&mut adapter, START + HOUR, Event::ChecklistWake).is_empty());
    assert_eq!(
        adapter.vault_check_deadline(),
        Some(ElapsedMillis(START + 2 + HOUR))
    );
    assert!(at(&mut adapter, START + 2 + HOUR, Event::ChecklistWake).is_empty());
    assert_eq!(adapter.vault_check_deadline(), None);
}

#[test]
fn loss_replacement_background_and_demo_never_revive_a_dispatched_check() {
    let mut other_device = home();
    other_device.vault.device_key.0 = "c0".repeat(32);
    let mut other_pairing = home();
    other_pairing.vault.pairing = PairingGeneration(43);
    let mut other_session = home();
    other_session.vault.session = VaultSession(57);
    for handed_off in [false, true] {
        for interruption in 0..7 {
            let (mut adapter, _, local, scope, receipt) = ready(vec![]);
            set_home(&mut adapter, START, scope, Some(home()));
            let ticket = dispatch(&mut adapter, START, scope);
            let decision = handed_off.then(|| hand_off(&mut adapter, START, &local));
            match interruption {
                0 => set_home(&mut adapter, START, scope, None),
                1 => set_home(&mut adapter, START, scope, Some(other_device.clone())),
                2 => set_home(&mut adapter, START, scope, Some(other_pairing.clone())),
                3 => set_home(&mut adapter, START, scope, Some(other_session.clone())),
                4 => {
                    at(&mut adapter, START, Event::Foreground(false));
                    at(&mut adapter, START, Event::Foreground(true));
                }
                5 => {
                    at(&mut adapter, START, Event::Demo(true));
                    at(&mut adapter, START, Event::Demo(false));
                }
                _ => {
                    at(&mut adapter, START, Event::AccountChanged(None));
                    at(
                        &mut adapter,
                        START,
                        Event::AccountChanged(Some(local.account.clone())),
                    );
                }
            }
            set_home(&mut adapter, START, scope, Some(home()));
            assert!(at(&mut adapter, START, checked(ticket, taken())).is_empty());
            no_call(&mut adapter, START, scope, home());
            assert_eq!(adapter.vault_check_deadline(), None);
            if let Some(decision) = decision.filter(|_| interruption < 6) {
                assert!(at(&mut adapter, START, decided(decision, receipt, None)).is_empty());
                let page = adapter.page().unwrap();
                assert!(
                    page.rendered.page.cards.iter().any(|card| matches!(
                        card,
                        remove_computer::Card::Keys { names: None, .. }
                    ))
                );
                assert!(
                    at(
                        &mut adapter,
                        START,
                        Event::Tap(Tap::Press(page.actions, Press::Done))
                    )
                    .is_empty()
                );
                assert!(adapter.page().is_none());
            }
        }
    }
}

#[test]
fn other_connection_ignores_check_and_rejects_earlier_devices_or_unproven_keys() {
    for (excluded_roster, proof, allowed) in [
        (Roster::Devices, true, false),
        (Roster::Keys, false, false),
        (Roster::Keys, true, true),
    ] {
        let earlier = entry(excluded_roster, &home().vault.device_key.0);
        let (mut adapter, row, local, first, receipt) = ready(vec![earlier.clone()]);
        let mut next = row.clone();
        next.name = "Spare".into();
        next.serves = false;
        next.identity =
            RosterIdentity::new(&"c0".repeat(32), &"e1".repeat(32), "spare-enrollment").unwrap();
        assert!(at(&mut adapter, START, registry_at(2, vec![row, next.clone()])).is_empty());
        let mut original_home = home();
        original_home.vault.device_key.0 = "d0".repeat(32);
        set_home(&mut adapter, START, first, Some(original_home.clone()));
        let effects = at(&mut adapter, START, check_now(first, original_home));
        let [Effect::VaultCheck(first_check)] = effects.as_slice() else {
            panic!("expected one vault CHECK, got {effects:?}")
        };
        assert!(at(&mut adapter, START, checked(first_check.ticket, taken())).is_empty());
        let attempt = hand_off(&mut adapter, START, &local);
        assert!(at(&mut adapter, START, decided(attempt, receipt, None)).is_empty());
        assert_eq!(
            adapter.vault_check_deadline(),
            Some(ElapsedMillis(START + HOUR))
        );

        let second = super::scope::next_sheet(&mut adapter, &next, 7);
        let effects = at(
            &mut adapter,
            START,
            prepared(second, whole(&next, HANDLE + 1, vec![])),
        );
        assert!(
            matches!(effects.as_slice(), [Effect::ChecklistScope(scope)] if scope.excluded.0.contains(&earlier))
        );
        assert_eq!(adapter.vault_check_deadline(), None);
        let selected = ChecklistHome {
            excludes_keys: proof,
            ..home()
        };
        set_home(&mut adapter, START, second, Some(selected.clone()));
        if allowed {
            let ticket = dispatch(&mut adapter, START, second);
            assert_ne!(ticket, first_check.ticket);
            assert!(
                at(
                    &mut adapter,
                    START,
                    Event::ChecklistChecked(first_check.ticket, VaultCheckResult::Lost)
                )
                .is_empty()
            );
            assert_eq!(
                adapter.vault_check_deadline(),
                Some(ElapsedMillis(START + HOUR))
            );
        } else {
            no_call(&mut adapter, START, second, selected);
        }
    }
}

#[test]
fn check_revalidates_current_roster_and_is_retired_with_the_sheet() {
    let (mut adapter, row, local, scope, _) = ready(vec![]);
    set_home(&mut adapter, START, scope, Some(home()));
    assert!(at(&mut adapter, START, Event::Reconnect(scope.sheet.account)).is_empty());
    no_call(&mut adapter, START, scope, home());
    assert!(at(&mut adapter, START, registry_at(2, vec![row.clone()])).is_empty());
    let first = dispatch(&mut adapter, START, scope);
    let output = at(&mut adapter, START, Event::Tap(Tap::Dismiss(scope.sheet)));
    assert!(
        matches!(output.as_slice(), [Effect::Driver(DriverRequest::Discard(d))] if d.origin == scope)
    );
    assert_eq!(adapter.vault_check_deadline(), None);

    let new_scope = expect_prepare(&mut adapter, fresh_sheet(6), &row, local);
    install_preview(
        &mut adapter,
        START,
        new_scope,
        whole(&row, HANDLE + 1, vec![]),
    );
    set_home(&mut adapter, START, scope, Some(home()));
    no_call(&mut adapter, START, new_scope, home());
    set_home(&mut adapter, START, new_scope, Some(home()));
    let new_ticket = dispatch(&mut adapter, START, new_scope);
    assert_ne!(first, new_ticket);

    let replacement = super::outcome::replacement(&row);
    at(&mut adapter, START, registry_at(3, vec![replacement]));
    assert!(adapter.page().is_none());
    assert!(at(&mut adapter, START, checked(new_ticket, taken())).is_empty());
    assert_eq!(adapter.vault_check_deadline(), None);
}

#[test]
fn receipt_beats_a_late_check_but_uncertainty_can_still_hold_its_reply() {
    for outcome in 0..5 {
        let (mut adapter, _, local, scope, receipt) = ready(vec![]);
        set_home(&mut adapter, START, scope, Some(home()));
        let ticket = dispatch(&mut adapter, START, scope);
        let decision = hand_off(&mut adapter, START, &local);
        let result = match outcome {
            0 => receipt,
            1 => DecisionResult::Refused(Refusal::Other),
            2 => DecisionResult::Unknown,
            3 => DecisionResult::ServiceWithdrawn,
            _ => DecisionResult::CancelledOrLost,
        };
        assert!(at(&mut adapter, START, decided(decision, result, None)).is_empty());
        let page = adapter.page().unwrap();
        let reply = checked(ticket, taken());
        for debug in [
            format!("{reply:?}"),
            format!("{adapter:?}"),
            format!("{page:?}"),
        ] {
            for marker in [CHECK_ID, FINGERPRINT, "raw-reply-marker"] {
                assert!(!debug.contains(marker), "{debug}");
            }
        }
        assert!(at(&mut adapter, START, reply).is_empty());
        assert_eq!(
            adapter.vault_check_deadline(),
            (outcome >= 2).then_some(ElapsedMillis(START + HOUR))
        );
        no_call(&mut adapter, START, scope, home());
        assert_eq!(adapter.page().unwrap(), page);
        for debug in [
            format!("{adapter:?}"),
            format!("{:?}", home_changed(scope, Some(home()))),
            format!("{:?}", check_now(scope, home())),
        ] {
            assert!(
                !debug.contains(FINGERPRINT) && !debug.contains(CHECK_ID),
                "{debug}"
            );
        }
    }
}
