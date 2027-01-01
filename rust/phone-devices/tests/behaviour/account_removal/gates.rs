use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterIdentity};
use remove_computer::{Decision, Entry, Refusal, Roster};
use sentences::text;

use super::consent::{HANDLE, LIMIT, SLOW, START, answer, at, changed, check, ready, remove};
use super::inputs::{
    KEY, SHEET, eligible, expect_prepare, facts, fresh_sheet, open, paired, prepared, preview,
    registry_at, row,
};

const RECORD: DeviceRecordRead = DeviceRecordRead {
    account: SHEET.account,
    id: DeviceRecordReadId(10),
};

pub(super) fn confirm(
    adapter: &mut AccountRemoval,
    now: i64,
    local: &LocalFacts,
    expected_handle: u64,
) -> Correlation {
    let actions = adapter.page().unwrap().actions;
    let read = check(adapter, now, actions, local);
    let effects = at(adapter, now, answer(read, local.clone()));
    let [
        Effect::Driver(DriverRequest::Confirm {
            correlation,
            registration,
            prepared,
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one Confirm, got {effects:?}");
    };
    assert_eq!(correlation.sheet, actions.sheet);
    assert_eq!(*registration, KEY.registration);
    assert_eq!(prepared.number(), expected_handle);
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    *correlation
}

fn confirming(now: i64) -> (AccountRemoval, RosterDevice, LocalFacts, Correlation) {
    let (mut adapter, row, local, _, _) = ready(now);
    let correlation = confirm(&mut adapter, now, &local, HANDLE);
    (adapter, row, local, correlation)
}

fn ask_gate(
    adapter: &mut AccountRemoval,
    now: i64,
    correlation: Correlation,
    gate: ConfirmGate,
    expected: GateAnswer,
) -> Vec<Effect> {
    let request = GateRequest { correlation, gate };
    let mut effects = at(adapter, now, Event::Gate(request));
    assert!(
        matches!(
            effects.first(),
            Some(Effect::Driver(DriverRequest::Gate { request: replied, answer }))
                if *replied == request && *answer == expected
        ),
        "expected {expected:?} for {request:?}, got {effects:?}"
    );
    effects.remove(0);
    effects
}

pub(super) fn allow(
    adapter: &mut AccountRemoval,
    now: i64,
    correlation: Correlation,
    gate: ConfirmGate,
) {
    assert!(ask_gate(adapter, now, correlation, gate, GateAnswer::Allow).is_empty());
}

fn assert_abandoned(effects: &[Effect], confirm: Correlation) {
    assert!(
        matches!(effects, [
        Effect::Driver(DriverRequest::ClosePrompt(closed)),
        Effect::Driver(DriverRequest::Abandon(abandoned)),
    ] if *closed == confirm && *abandoned == confirm),
        "expected prompt close and abandon, got {effects:?}"
    );
}

pub(super) fn assert_prepare(effects: &[Effect], old: Correlation) -> Correlation {
    let [
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            registration,
            ..
        }),
    ] = effects
    else {
        panic!("expected one new Prepare, got {effects:?}");
    };
    assert_eq!(correlation.sheet, old.sheet);
    assert_ne!(*correlation, old);
    assert_eq!(*registration, KEY.registration);
    *correlation
}

pub(super) fn decided(
    correlation: Correlation,
    result: DecisionResult,
    retry: Option<u64>,
) -> Event {
    Event::Decided(DecisionEnd {
        correlation,
        registration: KEY.registration,
        result,
        retry: retry.map(DriverHandle::new),
    })
}

pub(super) fn assert_discard(effects: &[Effect], confirm: Correlation, number: u64) {
    assert!(
        matches!(effects, [Effect::Driver(DriverRequest::Discard(d))]
        if d.origin == confirm && d.slot == HandleSlot::Retry && d.handle.number() == number),
        "expected one retry discard for {confirm:?}, got {effects:?}"
    );
}

pub(super) fn assert_retired(adapter: &mut AccountRemoval, now: i64, confirm: Correlation) {
    let before = adapter.page();
    for gate in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature] {
        assert!(ask_gate(adapter, now, confirm, gate, GateAnswer::Deny).is_empty());
    }
    for result in [
        DecisionResult::CancelledOrLost,
        DecisionResult::ServiceWithdrawn,
    ] {
        assert!(at(adapter, now, decided(confirm, result, None)).is_empty());
    }
    assert_eq!(adapter.page(), before);
}

#[test]
fn both_gates_use_the_original_question_deadline() {
    let (mut adapter, _, _, attempt) = confirming(SLOW);
    allow(&mut adapter, LIMIT - 1, attempt, ConfirmGate::BeforePrompt);
    allow(
        &mut adapter,
        LIMIT - 1,
        attempt,
        ConfirmGate::BeforeSignature,
    );
    let handed_off = adapter.page().unwrap();
    assert!(at(&mut adapter, LIMIT, Event::Foreground(true)).is_empty());
    assert_retired_gates_after_handoff(&mut adapter, LIMIT, attempt);
    assert_eq!(adapter.page().unwrap(), handed_off);

    for gate in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature] {
        let (mut adapter, row, local, attempt) = confirming(SLOW);
        let old = adapter.page().unwrap().actions;
        if gate == ConfirmGate::BeforeSignature {
            allow(&mut adapter, LIMIT - 1, attempt, ConfirmGate::BeforePrompt);
        }
        let effects = ask_gate(&mut adapter, LIMIT, attempt, gate, GateAnswer::Deny);
        let (closed, rest) = effects.split_at(2);
        assert_abandoned(closed, attempt);
        let renewal = assert_prepare(rest, attempt);
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
        assert_retired(&mut adapter, LIMIT, attempt);
        assert!(
            at(
                &mut adapter,
                LIMIT,
                prepared(renewal, preview(&row, HANDLE + 1))
            )
            .is_empty()
        );
        assert!(at(&mut adapter, LIMIT, remove(old)).is_empty());
        assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
        let next = confirm(&mut adapter, LIMIT, &local, HANDLE + 1);
        assert_ne!(next, attempt);
        allow(&mut adapter, LIMIT, next, ConfirmGate::BeforePrompt);
    }
}

fn assert_retired_gates_after_handoff(
    adapter: &mut AccountRemoval,
    now: i64,
    attempt: Correlation,
) {
    for gate in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature] {
        assert!(ask_gate(adapter, now, attempt, gate, GateAnswer::Deny).is_empty());
    }
}

#[test]
fn loss_observations_after_the_first_gate_cancel_but_do_not_revive_the_attempt() {
    for loss in [LossRead::WouldLoseWork, LossRead::Unreadable] {
        let (mut adapter, row, local, attempt) = confirming(START);
        allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
        assert!(
            at(
                &mut adapter,
                START,
                Event::LocalFactsChanged(SHEET, changed(&local, loss))
            )
            .is_empty()
        );
        let effects = ask_gate(
            &mut adapter,
            START,
            attempt,
            ConfirmGate::BeforeSignature,
            GateAnswer::Deny,
        );
        let (closed, rest) = effects.split_at(2);
        assert_abandoned(closed, attempt);
        let renewal = assert_prepare(rest, attempt);
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
        let restored = LocalFacts {
            revision: LossRevision(10),
            ..local
        };
        assert!(
            at(
                &mut adapter,
                START,
                Event::LocalFactsChanged(SHEET, restored.clone())
            )
            .is_empty()
        );
        assert_retired(&mut adapter, START, attempt);
        assert!(
            at(
                &mut adapter,
                START,
                prepared(renewal, preview(&row, HANDLE + 1))
            )
            .is_empty()
        );
        assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
        let next = confirm(&mut adapter, START, &restored, HANDLE + 1);
        assert_ne!(next, attempt);
    }
}

#[test]
fn different_loss_at_the_same_revision_denies_either_gate() {
    for gate in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature] {
        let (mut adapter, _, local, attempt) = confirming(START);
        if gate == ConfirmGate::BeforeSignature {
            allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
        }
        let different = LocalFacts {
            pairing: paired(LossRead::WouldLoseWork),
            ..local
        };
        assert!(
            at(
                &mut adapter,
                START,
                Event::LocalFactsChanged(SHEET, different)
            )
            .is_empty()
        );
        let effects = ask_gate(&mut adapter, START, attempt, gate, GateAnswer::Deny);
        let (closed, rest) = effects.split_at(2);
        assert_abandoned(closed, attempt);
        assert_prepare(rest, attempt);
    }
}

#[test]
fn unreadable_then_readable_at_the_same_revision_cannot_restore_consent() {
    let (mut adapter, row, local, attempt) = confirming(START);
    allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
    let unreadable = LocalFacts {
        pairing: LocalPairing::Unreadable,
        ..local.clone()
    };
    for facts in [unreadable, local.clone()] {
        assert!(at(&mut adapter, START, Event::LocalFactsChanged(SHEET, facts)).is_empty());
    }
    let effects = ask_gate(
        &mut adapter,
        START,
        attempt,
        ConfirmGate::BeforeSignature,
        GateAnswer::Deny,
    );
    let (closed, rest) = effects.split_at(2);
    assert_abandoned(closed, attempt);
    let renewal = assert_prepare(rest, attempt);
    assert!(
        at(
            &mut adapter,
            START,
            prepared(renewal, preview(&row, HANDLE + 1))
        )
        .is_empty()
    );
    assert_ne!(confirm(&mut adapter, START, &local, HANDLE + 1), attempt);
}

#[test]
fn a_new_loss_revision_with_the_same_visible_facts_needs_fresh_consent_at_either_gate() {
    for gate in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature] {
        let (mut adapter, _, local, _, _) = ready(START);
        let reviewed = changed(&local, LossRead::WouldLoseWork);
        assert!(
            at(
                &mut adapter,
                START,
                Event::LocalFactsChanged(SHEET, reviewed.clone())
            )
            .is_empty()
        );
        let attempt = confirm(&mut adapter, START, &reviewed, HANDLE);
        if gate == ConfirmGate::BeforeSignature {
            allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
        }
        // Different unsent messages can lead to the same warning and the same list of Fonsos.
        let renewed = LocalFacts {
            revision: LossRevision(10),
            ..reviewed
        };
        assert!(
            at(
                &mut adapter,
                START,
                Event::LocalFactsChanged(SHEET, renewed)
            )
            .is_empty()
        );
        let effects = ask_gate(&mut adapter, START, attempt, gate, GateAnswer::Deny);
        let (closed, rest) = effects.split_at(2);
        assert_abandoned(closed, attempt);
        assert_prepare(rest, attempt);
        assert_retired(&mut adapter, START, attempt);
    }
}

#[test]
fn out_of_order_or_repeated_prompt_gate_ends_the_attempt_once() {
    for repeated in [false, true] {
        let (mut adapter, _, _, attempt) = confirming(START);
        let invalid = if repeated {
            allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
            ConfirmGate::BeforePrompt
        } else {
            ConfirmGate::BeforeSignature
        };
        let effects = ask_gate(&mut adapter, START, attempt, invalid, GateAnswer::Deny);
        let (closed, rest) = effects.split_at(2);
        assert_abandoned(closed, attempt);
        assert_prepare(rest, attempt);
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
        assert_retired(&mut adapter, START, attempt);
        assert_discard(
            &at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Unknown, Some(93)),
            ),
            attempt,
            93,
        );
        assert!(
            at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Unknown, Some(93))
            )
            .is_empty()
        );
    }
}

#[test]
fn reconnect_denies_the_signature_gate_without_preparing_or_replaying() {
    let (mut adapter, row, local, attempt) = confirming(START);
    allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
    assert!(at(&mut adapter, START, Event::Reconnect(SHEET.account)).is_empty());
    assert!(at(&mut adapter, START, registry_at(1, vec![row.clone()])).is_empty());
    assert_abandoned(
        &ask_gate(
            &mut adapter,
            START,
            attempt,
            ConfirmGate::BeforeSignature,
            GateAnswer::Deny,
        ),
        attempt,
    );
    assert!(adapter.page().is_none());
    assert!(
        at(
            &mut adapter,
            START,
            open(fresh_sheet(5), &row, local.clone())
        )
        .is_empty()
    );
    assert!(at(&mut adapter, START, registry_at(2, vec![row.clone()])).is_empty());
    assert_retired(&mut adapter, START, attempt);
    assert!(adapter.page().is_none());
    expect_prepare(&mut adapter, fresh_sheet(6), &row, local);
}

#[test]
fn contact_time_and_serving_status_are_not_facts_the_person_approved() {
    for (last_seen, serves) in [("6", true), ("5", false)] {
        let (mut adapter, row, _, attempt) = confirming(START);
        allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
        let newer =
            RosterDevice::new(row.identity, &row.name, row.platform, last_seen, serves).unwrap();
        assert!(at(&mut adapter, START, registry_at(2, vec![newer])).is_empty());
        allow(&mut adapter, START, attempt, ConfirmGate::BeforeSignature);
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    }
}

#[test]
fn gates_for_another_correlation_cannot_change_a_current_confirmation() {
    let (mut adapter, row, local, first) = confirming(START);
    assert_prepare(
        &at(
            &mut adapter,
            START,
            decided(first, DecisionResult::CancelledOrLost, None),
        ),
        first,
    );
    assert!(at(&mut adapter, START, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
    let second_sheet = fresh_sheet(5);
    let prepare = expect_prepare(&mut adapter, second_sheet, &row, local.clone());
    assert!(
        at(
            &mut adapter,
            START,
            prepared(prepare, preview(&row, HANDLE + 1))
        )
        .is_empty()
    );
    let current = confirm(&mut adapter, START, &local, HANDLE + 1);
    assert_eq!(current.operation, first.operation);
    let busy = adapter.page().unwrap();
    assert_retired(&mut adapter, START, first);
    let wrong = Correlation {
        operation: prepare.operation,
        ..current
    };
    assert_retired(&mut adapter, START, wrong);
    assert_eq!(adapter.page().unwrap(), busy);
    allow(&mut adapter, START, current, ConfirmGate::BeforePrompt);
    assert_retired(&mut adapter, START, first);
    allow(&mut adapter, START, current, ConfirmGate::BeforeSignature);
}

#[test]
fn handed_off_confirmation_stays_busy_through_non_account_changes() {
    let (mut adapter, _, local, attempt) = confirming(START);
    allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
    allow(&mut adapter, START, attempt, ConfirmGate::BeforeSignature);
    let changed_pairing = LocalFacts {
        revision: LossRevision(9),
        pairing: LocalPairing::None,
        ..local
    };
    for event in [
        Event::Foreground(false),
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::TemporarilyUnavailable,
            ..KEY
        }),
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::ReplacedOrGone,
            registration: RegistrationRevision(6),
            ..KEY
        }),
        Event::DeviceRecordStarted(RECORD),
        Event::DeviceRecordAnswered(RECORD, DeviceRecordOffer::Withdrawn),
        Event::Reconnect(SHEET.account),
        registry_at(2, vec![]),
        Event::LocalFactsChanged(SHEET, changed_pairing),
        Event::Foreground(true),
        Event::Tap(Tap::Dismiss(SHEET)),
    ] {
        assert!(at(&mut adapter, LIMIT, event).is_empty());
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    }
    assert_retired_gates_after_handoff(&mut adapter, LIMIT, attempt);
    assert!(at(&mut adapter, LIMIT, Event::AccountChanged(None)).is_empty());
    assert!(adapter.page().is_none());
}

#[test]
fn driver_cancellation_or_loss_only_renews_a_live_current_question() {
    for retry in [None, Some(93)] {
        for current in [true, false] {
            let (mut adapter, row, local, attempt) = confirming(START);
            allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
            if !current {
                assert!(at(&mut adapter, START, Event::Reconnect(SHEET.account)).is_empty());
            }
            let effects = at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::CancelledOrLost, retry),
            );
            let mut remaining = effects.as_slice();
            if let Some(number) = retry {
                let (discard, rest) = remaining.split_first().unwrap();
                assert_discard(std::slice::from_ref(discard), attempt, number);
                remaining = rest;
            }
            let [
                Effect::Driver(DriverRequest::ClosePrompt(closed)),
                rest @ ..,
            ] = remaining
            else {
                panic!("expected a prompt close, got {effects:?}");
            };
            assert_eq!(*closed, attempt);
            if current {
                let renewal = assert_prepare(rest, attempt);
                assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
                assert_retired(&mut adapter, START, attempt);
                assert!(
                    at(
                        &mut adapter,
                        START,
                        prepared(renewal, preview(&row, HANDLE + 1))
                    )
                    .is_empty()
                );
                assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
            } else {
                assert!(rest.is_empty());
                assert!(adapter.page().is_none());
                assert!(at(&mut adapter, START, registry_at(2, vec![row.clone()])).is_empty());
                assert_retired(&mut adapter, START, attempt);
                assert!(adapter.page().is_none());
                expect_prepare(&mut adapter, fresh_sheet(5), &row, local);
            }
        }
    }
}

#[test]
fn changed_and_too_late_refusals_renew_once_with_the_shared_reason() {
    for (reason, note) in [
        (
            Refusal::Changed,
            "Something changed on your account. Read it again.",
        ),
        (
            Refusal::TooLate,
            "That took too long, so nothing was removed. You can still do it.",
        ),
    ] {
        for current in [true, false] {
            let (mut adapter, row, local, attempt) = confirming(START);
            let old = adapter.page().unwrap().actions;
            if !current {
                assert!(at(&mut adapter, START, Event::Reconnect(SHEET.account)).is_empty());
            }
            let effects = at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Refused(reason), None),
            );
            assert!(
                at(
                    &mut adapter,
                    START,
                    decided(attempt, DecisionResult::Refused(reason), None)
                )
                .is_empty()
            );
            if current {
                let renewal = assert_prepare(&effects, attempt);
                let loading = adapter.page().unwrap();
                assert_eq!(loading.dismissal, Dismissal::Allowed);
                assert!(
                    loading
                        .rendered
                        .page
                        .lines
                        .iter()
                        .any(|line| text(line) == note)
                );
                assert!(
                    at(
                        &mut adapter,
                        START,
                        prepared(renewal, preview(&row, HANDLE + 1))
                    )
                    .is_empty()
                );
                assert!(at(&mut adapter, START, remove(old)).is_empty());
                assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
                assert_ne!(confirm(&mut adapter, START, &local, HANDLE + 1), attempt);
            } else {
                assert!(effects.is_empty());
                assert!(adapter.page().is_none());
            }
        }
    }
}

#[test]
fn an_enrollment_replacement_before_handoff_ends_the_question_even_if_it_returns() {
    for reason in [Refusal::Changed, Refusal::TooLate] {
        let (mut adapter, row, _, attempt) = confirming(START);
        allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
        let replaced = registry_at(2, vec![super::outcome::replacement(&row)]);
        assert_abandoned(&at(&mut adapter, START, replaced), attempt);
        assert!(adapter.page().is_none());
        assert!(at(&mut adapter, START, registry_at(3, vec![row])).is_empty());
        assert!(
            at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Refused(reason), None)
            )
            .is_empty()
        );
        assert_retired(&mut adapter, START, attempt);
        assert!(adapter.page().is_none());
    }
}

fn interrupting_events() -> [Event; 4] {
    [
        Event::Foreground(false),
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::TemporarilyUnavailable,
            ..KEY
        }),
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::ReplacedOrGone,
            registration: RegistrationRevision(6),
            ..KEY
        }),
        Event::AccountChanged(None),
    ]
}

#[test]
fn a_terminal_refusal_is_distinct_from_withdrawal_and_dismissible() {
    for retry in [None, Some(93)] {
        let withdrawal = Event::DeviceRecordAnswered(RECORD, DeviceRecordOffer::Withdrawn);
        for trigger in interrupting_events()
            .into_iter()
            .chain([Event::Tap(Tap::Dismiss(SHEET)), withdrawal])
        {
            let (mut adapter, _, _, attempt) = confirming(START);
            let effects = at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Refused(Refusal::Gone), retry),
            );
            match retry {
                Some(number) => assert_discard(&effects, attempt, number),
                None => assert!(effects.is_empty()),
            }
            let refused = adapter.page().unwrap();
            assert_eq!(refused.dismissal, Dismissal::Allowed);
            assert_eq!(refused.primary, EffectiveAction::None);
            assert_eq!(
                text(&refused.rendered.page.title),
                "Orchard is no longer in this list"
            );
            assert_retired(&mut adapter, START, attempt);
            assert!(at(&mut adapter, START, Event::DeviceRecordStarted(RECORD)).is_empty());
            let withdraws = matches!(trigger, Event::DeviceRecordAnswered(..));
            let effects = at(&mut adapter, START, trigger);
            if withdraws {
                assert!(
                    matches!(effects.as_slice(), [Effect::ServiceWithdrawn(sheet)] if *sheet == SHEET)
                );
            } else {
                assert!(effects.is_empty());
            }
            assert!(adapter.page().is_none());
        }
    }
}

#[test]
fn active_confirmation_blocks_dismiss_and_ends_on_lost_eligibility() {
    for event in interrupting_events()
        .into_iter()
        .chain([Event::DeviceRecordAnswered(
            RECORD,
            DeviceRecordOffer::Withdrawn,
        )])
    {
        let (mut adapter, _, _, attempt) = confirming(START);
        allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
        assert!(at(&mut adapter, START, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
        assert!(at(&mut adapter, START, Event::DeviceRecordStarted(RECORD)).is_empty());
        let withdraws = matches!(event, Event::DeviceRecordAnswered(..));
        let effects = at(&mut adapter, START, event);
        let (closed, rest) = effects.split_at(2);
        assert_abandoned(closed, attempt);
        if withdraws {
            assert!(matches!(rest, [Effect::ServiceWithdrawn(sheet)] if *sheet == SHEET));
        } else {
            assert!(rest.is_empty());
        }
        assert!(adapter.page().is_none());
        assert!(at(&mut adapter, START, Event::Foreground(true)).is_empty());
        assert_retired(&mut adapter, START, attempt);
        // Confirm consumed the preparation already; reusing that number cannot discard it.
        assert!(
            at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Unknown, Some(HANDLE))
            )
            .is_empty()
        );
        assert_discard(
            &at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Unknown, Some(93)),
            ),
            attempt,
            93,
        );
        assert!(
            at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Unknown, Some(93))
            )
            .is_empty()
        );
        assert!(adapter.page().is_none());
    }
}

#[test]
fn withdrawal_from_the_current_call_closes_the_prompt_and_blocks_new_sheets() {
    let (mut adapter, row, local, attempt) = confirming(START);
    allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
    assert!(at(&mut adapter, START, Event::DeviceRecordStarted(RECORD)).is_empty());
    let effects = at(
        &mut adapter,
        START,
        decided(attempt, DecisionResult::ServiceWithdrawn, Some(93)),
    );
    let [
        discard,
        Effect::Driver(DriverRequest::ClosePrompt(closed)),
        Effect::ServiceWithdrawn(sheet),
    ] = effects.as_slice()
    else {
        panic!("expected a discard, prompt close and withdrawal, got {effects:?}");
    };
    assert_discard(std::slice::from_ref(discard), attempt, 93);
    assert_eq!(*closed, attempt);
    assert_eq!(*sheet, SHEET);
    assert!(adapter.page().is_none());
    assert_retired(&mut adapter, START, attempt);
    assert!(
        at(
            &mut adapter,
            START,
            Event::DeviceRecordAnswered(RECORD, DeviceRecordOffer::Advertised)
        )
        .is_empty()
    );
    assert!(at(&mut adapter, START, open(fresh_sheet(5), &row, local)).is_empty());
    assert!(adapter.page().is_none());
}

#[test]
fn changed_target_or_pairing_ends_confirmation_instead_of_transferring_approval() {
    let (mut adapter, mut row, _, attempt) = confirming(START);
    allow(&mut adapter, START, attempt, ConfirmGate::BeforePrompt);
    row.identity = RosterIdentity::new(
        row.identity.x25519_pubkey_hex(),
        row.identity.ed25519_pubkey_hex(),
        "replacement-enrollment",
    )
    .unwrap();
    assert_abandoned(
        &at(&mut adapter, START, registry_at(2, vec![row.clone()])),
        attempt,
    );
    assert_retired(&mut adapter, START, attempt);
    assert!(
        at(
            &mut adapter,
            START,
            open(fresh_sheet(5), &row, facts(&row, LocalPairing::None))
        )
        .is_empty()
    );
    assert!(adapter.page().is_none());

    let (mut adapter, _, local, attempt) = confirming(START);
    let new_pairing = LocalFacts {
        revision: LossRevision(9),
        pairing: LocalPairing::None,
        ..local
    };
    assert_abandoned(
        &at(
            &mut adapter,
            START,
            Event::LocalFactsChanged(SHEET, new_pairing),
        ),
        attempt,
    );
    assert_retired(&mut adapter, START, attempt);
    assert!(adapter.page().is_none());
}

#[derive(Clone, Copy)]
enum UnprovenEnd {
    Unknown,
    Matching,
    WrongOwner,
    WrongSigningKey,
    WrongPlatform,
    WrongScope,
    DifferentEntries,
    ReorderedEntries,
}

impl UnprovenEnd {
    fn result(self, checked: &CheckedPreview) -> DecisionResult {
        let mut target = checked.target.clone();
        let mut whole = checked.value.0.whole;
        let mut entries = checked.value.0.entries.clone();
        match self {
            Self::Unknown => return DecisionResult::Unknown,
            Self::Matching => {}
            Self::WrongOwner => target.owner = Private("another-account".to_owned()),
            Self::WrongSigningKey => target.ed25519_pubkey_hex = Private("6a".repeat(32)),
            Self::WrongPlatform => target.platform = Private(row("macos", true).platform),
            Self::WrongScope => whole = !whole,
            Self::DifferentEntries => {
                entries.pop();
            }
            Self::ReorderedEntries => entries.swap(1, 2),
        }
        DecisionResult::Confirmed(
            CheckedConfirmation::new(
                target,
                Decision::Confirmed {
                    finished: true,
                    whole,
                    entries,
                },
            )
            .unwrap(),
        )
    }
}

#[test]
fn even_a_matching_receipt_before_handoff_is_unknown_without_retry_or_cleanup() {
    for kind in [
        UnprovenEnd::Unknown,
        UnprovenEnd::Matching,
        UnprovenEnd::WrongOwner,
        UnprovenEnd::WrongSigningKey,
        UnprovenEnd::WrongPlatform,
        UnprovenEnd::WrongScope,
        UnprovenEnd::DifferentEntries,
        UnprovenEnd::ReorderedEntries,
    ] {
        let row = row("linux", true);
        let local = facts(&row, paired(LossRead::NothingToLose));
        let mut adapter = eligible(&row);
        let prepare = expect_prepare(&mut adapter, SHEET, &row, local.clone());
        let mut checked = preview(&row, HANDLE);
        checked.value.0.whole = true;
        checked
            .value
            .0
            .entries
            .extend(["alt-1", "alt-2"].map(|id| Entry {
                roster: Roster::Keys,
                id: id.into(),
            }));
        let result = kind.result(&checked);
        let duplicate = kind.result(&checked);
        let entries = checked.value.0.entries.clone();
        let effects = at(&mut adapter, START, prepared(prepare, checked));
        super::scope::assert_initial_scope(&effects, prepare, &row, Some(&entries));
        let attempt = confirm(&mut adapter, START, &local, HANDLE);
        assert_discard(
            &at(&mut adapter, START, decided(attempt, result, Some(93))),
            attempt,
            93,
        );
        let unknown = adapter.page().unwrap();
        assert_eq!(
            text(&unknown.rendered.page.title),
            "It isn’t known whether Orchard was removed"
        );
        assert_eq!(unknown.dismissal, Dismissal::Allowed);
        assert_eq!(unknown.primary, EffectiveAction::TryAgain);
        assert!(unknown.rendered.others.is_empty());
        assert!(at(&mut adapter, START, decided(attempt, duplicate, Some(93))).is_empty());
        assert_eq!(adapter.page().unwrap(), unknown);
        let try_again = || Event::Tap(Tap::Press(unknown.actions, Press::TryAgain));
        let effects = at(&mut adapter, START, try_again());
        assert!(matches!(effects.as_slice(), [Effect::CloseAndRefresh(sheet)] if *sheet == SHEET));
        assert!(adapter.page().is_none());
        assert!(at(&mut adapter, START, try_again()).is_empty());
        assert!(at(&mut adapter, START, open(fresh_sheet(5), &row, local)).is_empty());
        assert!(adapter.page().is_none());
    }
}
