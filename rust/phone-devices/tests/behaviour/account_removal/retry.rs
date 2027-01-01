use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterPlatform};
use remove_computer::Refusal;
use sentences::text;

use super::cleanup::expect_cleanup;
use super::consent::{HANDLE, LIMIT, START, at};
use super::gates::{allow, assert_discard, assert_retired, confirm, decided};
use super::handles::RECORDED;
use super::inputs::{
    KEY, SHEET, failed_device_record, fresh_sheet, open, prepared, preview, registry_at,
};
use super::outcome::{
    GONE, REPLACED, RETRY, TEMPORARY, assert_connection_removed, assert_unknown, handed_off,
    plain_receipt, receipt, recorded_handoff, replacement, try_again, withdraw_record,
};

const NEXT_RETRY: u64 = RETRY + 1;

fn waiting_to_retry() -> (AccountRemoval, RosterDevice, LocalFacts, Correlation) {
    let (mut adapter, row, local, first) = handed_off();
    assert!(
        at(
            &mut adapter,
            START,
            decided(first, DecisionResult::Unknown, Some(RETRY))
        )
        .is_empty()
    );
    (adapter, row, local, first)
}

fn start_retry(adapter: &mut AccountRemoval, previous: Correlation, expected: u64) -> Correlation {
    let page = assert_unknown(adapter);
    assert_eq!(page.primary, EffectiveAction::TryAgain);
    let effects = at(adapter, LIMIT, try_again(page.actions));
    let [
        Effect::Driver(DriverRequest::Retry {
            correlation,
            registration,
            retry,
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one Retry, got {effects:?}");
    };
    assert_eq!(correlation.sheet, previous.sheet);
    assert!(correlation.operation.0 > previous.operation.0);
    assert_eq!(*registration, KEY.registration);
    assert_eq!(retry.number(), expected);
    let running = adapter.page().unwrap();
    assert_eq!(running.dismissal, Dismissal::Busy);
    assert!(at(adapter, LIMIT, try_again(page.actions)).is_empty());
    assert!(at(adapter, LIMIT, try_again(running.actions)).is_empty());
    assert!(
        at(
            adapter,
            LIMIT,
            Event::Tap(Tap::Dismiss(running.actions.sheet))
        )
        .is_empty()
    );
    assert_eq!(adapter.page().unwrap(), running);
    *correlation
}

fn refresh(adapter: &mut AccountRemoval, actions: DisplayedActions) {
    let effects = at(adapter, LIMIT, try_again(actions));
    assert!(
        matches!(effects.as_slice(), [Effect::CloseAndRefresh(sheet)] if *sheet == actions.sheet)
    );
    assert!(adapter.page().is_none());
    assert!(at(adapter, LIMIT, try_again(actions)).is_empty());
    assert!(at(adapter, LIMIT, Event::Tap(Tap::Dismiss(actions.sheet))).is_empty());
}

fn offer(adapter: &mut AccountRemoval, id: u64) {
    let read = DeviceRecordRead {
        account: SHEET.account,
        id: DeviceRecordReadId(id),
    };
    assert!(at(adapter, LIMIT, Event::DeviceRecordStarted(read)).is_empty());
    assert!(
        at(
            adapter,
            LIMIT,
            Event::DeviceRecordAnswered(read, DeviceRecordOffer::Advertised)
        )
        .is_empty()
    );
}

#[test]
fn retry_needs_neither_the_original_row_nor_readable_loss_facts() {
    for replace in [false, true] {
        let (mut adapter, row, local, first) = waiting_to_retry();
        let old_page = assert_unknown(&mut adapter);
        let rows = if replace {
            vec![replacement(&row)]
        } else {
            vec![]
        };
        assert!(at(&mut adapter, LIMIT, registry_at(2, rows)).is_empty());
        assert!(
            at(
                &mut adapter,
                LIMIT,
                Event::LocalFactsChanged(
                    SHEET,
                    LocalFacts {
                        pairing: LocalPairing::Unreadable,
                        revision: LossRevision(9),
                        ..local
                    }
                )
            )
            .is_empty()
        );
        assert!(at(&mut adapter, LIMIT, try_again(old_page.actions)).is_empty());
        let retry = start_retry(&mut adapter, first, RETRY);
        assert_retired(&mut adapter, LIMIT, first);
        for gate in [ConfirmGate::BeforePrompt, ConfirmGate::BeforeSignature] {
            let request = GateRequest {
                correlation: retry,
                gate,
            };
            let effects = at(&mut adapter, LIMIT, Event::Gate(request));
            assert!(
                matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Gate {
                request: answered, answer: GateAnswer::Deny,
            })] if *answered == request)
            );
        }
        assert!(
            at(
                &mut adapter,
                LIMIT,
                decided(retry, plain_receipt(&row), None)
            )
            .is_empty()
        );
        assert_connection_removed(&mut adapter);
    }
}

#[test]
fn inconclusive_retry_ends_can_offer_a_new_handle_but_never_retry_on_their_own() {
    for result in [
        DecisionResult::CancelledOrLost,
        DecisionResult::Refused(Refusal::Changed),
        DecisionResult::Refused(Refusal::Gone),
        DecisionResult::ServiceWithdrawn,
        DecisionResult::Unknown,
    ] {
        let withdrawn = matches!(result, DecisionResult::ServiceWithdrawn);
        let (mut adapter, _, _, first) = waiting_to_retry();
        let retry = start_retry(&mut adapter, first, RETRY);
        let old_actions = adapter.page().unwrap().actions;
        assert!(
            at(
                &mut adapter,
                LIMIT,
                decided(retry, result, Some(NEXT_RETRY))
            )
            .is_empty()
        );
        if withdrawn {
            let blocked = assert_unknown(&mut adapter);
            assert_eq!(blocked.primary, EffectiveAction::Disabled);
            assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
            offer(&mut adapter, 20);
            assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
        }
        assert!(at(&mut adapter, LIMIT, try_again(old_actions)).is_empty());
        let unknown = assert_unknown(&mut adapter);
        // A duplicate callback cannot discard a handle still owned by the active page.
        assert!(
            at(
                &mut adapter,
                LIMIT,
                decided(retry, DecisionResult::Unknown, Some(NEXT_RETRY))
            )
            .is_empty()
        );
        assert_eq!(adapter.page().unwrap(), unknown);
        start_retry(&mut adapter, retry, NEXT_RETRY);
    }
}

#[test]
fn retry_cannot_take_a_zero_missing_or_already_consumed_handle() {
    for returned in [Some(0), None, Some(HANDLE), Some(RETRY)] {
        let (mut adapter, _, _, first) = waiting_to_retry();
        let retry = start_retry(&mut adapter, first, RETRY);
        assert!(
            at(
                &mut adapter,
                LIMIT,
                decided(retry, DecisionResult::Unknown, returned)
            )
            .is_empty()
        );
        let unknown = assert_unknown(&mut adapter);
        assert_eq!(unknown.primary, EffectiveAction::TryAgain);
        refresh(&mut adapter, unknown.actions);
    }
}

#[test]
fn retries_confirm_the_recorded_receipts_in_both_scopes() {
    for (pair, finished) in RECORDED
        .iter()
        .map(|pair| (pair, false))
        .chain([(&RECORDED[0], true)])
    {
        let (mut adapter, first, checked) = recorded_handoff(pair);
        assert!(
            at(
                &mut adapter,
                START,
                decided(first, DecisionResult::Unknown, Some(RETRY))
            )
            .is_empty()
        );
        let retry = start_retry(&mut adapter, first, RETRY);
        assert_discard(
            &at(
                &mut adapter,
                LIMIT,
                decided(retry, receipt(&checked, finished), Some(NEXT_RETRY)),
            ),
            retry,
            NEXT_RETRY,
        );
        let page = adapter.page().unwrap();
        assert_eq!(
            text(&page.rendered.page.title),
            if pair.whole {
                "Orchard is removed from your account"
            } else {
                "Orchard’s connection was removed"
            }
        );
        assert_eq!(page.rendered.others.len(), 1);
        assert_eq!(page.rendered.others[0].name.as_deref(), Some("Unrelated"));
        assert_eq!(page.dismissal, Dismissal::Allowed);
    }
}

#[test]
fn a_retry_receipt_with_the_wrong_target_scope_or_entries_is_handleless_unknown() {
    let alterations: [fn(&mut CheckedPreview); 7] = [
        |preview| preview.target.owner = Private("another-account".to_owned()),
        |preview| preview.target.x25519_pubkey_hex = Private("e2".repeat(32)),
        |preview| preview.target.ed25519_pubkey_hex = Private("6a".repeat(32)),
        |preview| preview.target.platform = Private(RosterPlatform::from_registry("linux")),
        |preview| preview.value.0.whole = !preview.value.0.whole,
        |preview| preview.value.0.entries[3].id = "c2".repeat(32),
        |preview| preview.value.0.entries.swap(2, 3),
    ];
    for alter in alterations {
        let (mut adapter, first, mut checked) = recorded_handoff(&RECORDED[2]);
        assert!(
            at(
                &mut adapter,
                START,
                decided(first, DecisionResult::Unknown, Some(RETRY))
            )
            .is_empty()
        );
        let retry = start_retry(&mut adapter, first, RETRY);
        alter(&mut checked);
        let reply = || decided(retry, receipt(&checked, true), Some(NEXT_RETRY));
        assert_discard(&at(&mut adapter, LIMIT, reply()), retry, NEXT_RETRY);
        let unknown = assert_unknown(&mut adapter);
        assert!(at(&mut adapter, LIMIT, reply()).is_empty());
        assert_eq!(adapter.page().unwrap(), unknown);
        refresh(&mut adapter, unknown.actions);
    }
}

#[test]
fn refresh_closes_once_and_even_an_identical_next_page_rejects_the_old_tap() {
    let (mut adapter, row, local, first) = handed_off();
    assert!(
        at(
            &mut adapter,
            START,
            decided(first, DecisionResult::Unknown, None)
        )
        .is_empty()
    );
    let old = assert_unknown(&mut adapter).actions;
    refresh(&mut adapter, old);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            open(fresh_sheet(6), &row, local.clone())
        )
        .is_empty()
    );
    assert!(at(&mut adapter, LIMIT, registry_at(1, vec![row.clone()])).is_empty());
    assert!(
        at(
            &mut adapter,
            LIMIT,
            open(fresh_sheet(7), &row, local.clone())
        )
        .is_empty()
    );
    assert!(adapter.page().is_none());

    assert!(at(&mut adapter, LIMIT, registry_at(2, vec![row.clone()])).is_empty());
    let sheet = fresh_sheet(8);
    let effects = at(&mut adapter, LIMIT, open(sheet, &row, local.clone()));
    let [Effect::Driver(DriverRequest::Prepare { correlation, .. })] = effects.as_slice() else {
        panic!("expected one Prepare from the higher revision, got {effects:?}");
    };
    assert!(
        at(
            &mut adapter,
            LIMIT,
            prepared(*correlation, preview(&row, HANDLE + 1))
        )
        .is_empty()
    );
    let second = confirm(&mut adapter, LIMIT, &local, HANDLE + 1);
    allow(&mut adapter, LIMIT, second, ConfirmGate::BeforePrompt);
    allow(&mut adapter, LIMIT, second, ConfirmGate::BeforeSignature);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            decided(second, DecisionResult::Unknown, Some(RETRY))
        )
        .is_empty()
    );
    let page = assert_unknown(&mut adapter);
    assert_eq!(page.actions.revision, old.revision);
    assert_eq!(page.actions.sheet, sheet);
    assert!(at(&mut adapter, LIMIT, try_again(old)).is_empty());
    assert!(at(&mut adapter, LIMIT, Event::Tap(Tap::Dismiss(old.sheet))).is_empty());
    assert_discard(
        &at(
            &mut adapter,
            LIMIT,
            decided(first, DecisionResult::Unknown, Some(NEXT_RETRY)),
        ),
        first,
        NEXT_RETRY,
    );
    assert_eq!(adapter.page().unwrap(), page);
    start_retry(&mut adapter, second, RETRY);
}

#[test]
fn foreground_and_key_restoration_keep_the_handle_but_never_replay_a_tap() {
    for (pause, resume) in [
        (Event::Foreground(false), Event::Foreground(true)),
        (Event::ApprovalKey(TEMPORARY), Event::ApprovalKey(KEY)),
    ] {
        let (mut adapter, _, _, first) = waiting_to_retry();
        let old_page = assert_unknown(&mut adapter);
        assert!(at(&mut adapter, LIMIT, pause).is_empty());
        let blocked = assert_unknown(&mut adapter);
        assert_eq!(blocked.primary, EffectiveAction::Disabled);
        assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
        assert!(at(&mut adapter, LIMIT, resume).is_empty());
        for stale in [old_page.actions, blocked.actions] {
            assert!(at(&mut adapter, LIMIT, try_again(stale)).is_empty());
        }
        start_retry(&mut adapter, first, RETRY);
    }
}

#[test]
fn withdrawal_keeps_a_held_handle_and_only_a_new_offer_and_tap_can_retry() {
    let (mut adapter, _, _, first) = waiting_to_retry();
    let earlier = assert_unknown(&mut adapter).actions;
    let old_read = DeviceRecordRead {
        account: SHEET.account,
        id: DeviceRecordReadId(9),
    };
    assert!(at(&mut adapter, LIMIT, Event::DeviceRecordStarted(old_read)).is_empty());
    withdraw_record(&mut adapter, LIMIT);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::DeviceRecordAnswered(old_read, DeviceRecordOffer::Advertised)
        )
        .is_empty()
    );
    let blocked = assert_unknown(&mut adapter);
    assert_eq!(blocked.primary, EffectiveAction::Disabled);
    assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
    offer(&mut adapter, 20);
    assert!(at(&mut adapter, LIMIT, try_again(earlier)).is_empty());
    assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
    start_retry(&mut adapter, first, RETRY);
}

#[test]
fn an_earlier_withdrawal_after_a_failed_device_read_blocks_retry_but_keeps_the_sheet() {
    let (mut adapter, _, _, first) = waiting_to_retry();
    let earlier = failed_device_record(&mut adapter);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::DeviceRecordAnswered(earlier, DeviceRecordOffer::Withdrawn)
        )
        .is_empty()
    );
    let blocked = assert_unknown(&mut adapter);
    assert_eq!(blocked.primary, EffectiveAction::Disabled);
    assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
    offer(&mut adapter, 20);
    start_retry(&mut adapter, first, RETRY);
}

#[test]
fn reconnect_needs_a_higher_verified_reading_but_not_the_reviewed_row() {
    let (mut adapter, row, _, first) = waiting_to_retry();
    let old = assert_unknown(&mut adapter).actions;
    assert!(at(&mut adapter, LIMIT, Event::Reconnect(SHEET.account)).is_empty());
    assert!(at(&mut adapter, LIMIT, registry_at(1, vec![row])).is_empty());
    let blocked = assert_unknown(&mut adapter);
    assert_eq!(blocked.primary, EffectiveAction::Disabled);
    assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
    assert!(at(&mut adapter, LIMIT, registry_at(2, vec![])).is_empty());
    assert!(at(&mut adapter, LIMIT, try_again(old)).is_empty());
    assert!(at(&mut adapter, LIMIT, try_again(blocked.actions)).is_empty());
    start_retry(&mut adapter, first, RETRY);
}

#[test]
fn key_replacement_or_loss_discards_the_held_handle_and_allows_only_refresh() {
    for key in [REPLACED, GONE] {
        let (mut adapter, _, _, first) = waiting_to_retry();
        let earlier = assert_unknown(&mut adapter).actions;
        assert_discard(
            &at(&mut adapter, LIMIT, Event::ApprovalKey(key)),
            first,
            RETRY,
        );
        assert!(at(&mut adapter, LIMIT, try_again(earlier)).is_empty());
        assert!(at(&mut adapter, LIMIT, Event::Reconnect(SHEET.account)).is_empty());
        assert!(
            at(
                &mut adapter,
                LIMIT,
                decided(first, DecisionResult::Unknown, Some(RETRY))
            )
            .is_empty()
        );
        let page = assert_unknown(&mut adapter);
        assert_eq!(page.primary, EffectiveAction::TryAgain);
        refresh(&mut adapter, page.actions);
    }
}

#[test]
fn a_running_retry_survives_background_key_unavailability_and_service_withdrawal() {
    let (mut adapter, row, _, first) = waiting_to_retry();
    let retry = start_retry(&mut adapter, first, RETRY);
    assert!(at(&mut adapter, LIMIT, Event::Foreground(false)).is_empty());
    assert!(at(&mut adapter, LIMIT, Event::ApprovalKey(TEMPORARY)).is_empty());
    withdraw_record(&mut adapter, LIMIT);
    assert!(at(&mut adapter, LIMIT, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    let effects = at(
        &mut adapter,
        LIMIT,
        decided(retry, plain_receipt(&row), None),
    );
    expect_cleanup(&effects);
    assert_connection_removed(&mut adapter);
}

#[test]
fn each_interruption_alone_keeps_a_running_retry_busy() {
    let read = DeviceRecordRead {
        account: SHEET.account,
        id: DeviceRecordReadId(10),
    };
    for event in [
        Event::Tap(Tap::Dismiss(SHEET)),
        Event::Foreground(false),
        Event::ApprovalKey(TEMPORARY),
        Event::DeviceRecordAnswered(read, DeviceRecordOffer::Withdrawn),
    ] {
        let (mut adapter, row, _, first) = waiting_to_retry();
        let retry = start_retry(&mut adapter, first, RETRY);
        assert!(at(&mut adapter, LIMIT, Event::DeviceRecordStarted(read)).is_empty());
        assert!(at(&mut adapter, LIMIT, event).is_empty());
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
        let effects = at(
            &mut adapter,
            LIMIT,
            decided(retry, plain_receipt(&row), None),
        );
        expect_cleanup(&effects);
        assert_connection_removed(&mut adapter);
    }
}

#[test]
fn replacement_during_retry_drops_returned_material_but_still_accepts_a_matching_receipt() {
    for matched in [false, true] {
        let (mut adapter, row, _, first) = waiting_to_retry();
        let retry = start_retry(&mut adapter, first, RETRY);
        assert!(at(&mut adapter, LIMIT, Event::ApprovalKey(REPLACED)).is_empty());
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
        let result = if matched {
            plain_receipt(&row)
        } else {
            DecisionResult::Unknown
        };
        let effects = at(
            &mut adapter,
            LIMIT,
            decided(retry, result, Some(NEXT_RETRY)),
        );
        let (discard, remaining) = effects.split_at(1);
        assert_discard(discard, retry, NEXT_RETRY);
        if matched {
            expect_cleanup(remaining);
            assert_connection_removed(&mut adapter);
        } else {
            assert!(remaining.is_empty());
            let page = assert_unknown(&mut adapter);
            refresh(&mut adapter, page.actions);
        }
    }
}

#[test]
fn account_loss_while_retrying_ends_the_sheet_and_discards_only_new_late_material() {
    let (mut adapter, row, _, first) = waiting_to_retry();
    let retry = start_retry(&mut adapter, first, RETRY);
    assert!(at(&mut adapter, LIMIT, Event::AccountChanged(None)).is_empty());
    assert!(adapter.page().is_none());
    assert_retired(&mut adapter, LIMIT, retry);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            decided(retry, DecisionResult::Unknown, Some(RETRY))
        )
        .is_empty()
    );
    let late = || decided(retry, plain_receipt(&row), Some(NEXT_RETRY));
    assert_discard(&at(&mut adapter, LIMIT, late()), retry, NEXT_RETRY);
    assert!(at(&mut adapter, LIMIT, late()).is_empty());
    assert!(adapter.page().is_none());
}
