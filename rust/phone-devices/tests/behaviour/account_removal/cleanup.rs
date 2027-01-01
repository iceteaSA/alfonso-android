use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterIdentity, RosterPlatform};
use remove_computer::{Entry, Roster};
use sentences::text;

use super::consent::{HANDLE, LIMIT, START, answer, at, check};
use super::gates::{allow, confirm, decided};
use super::inputs::{
    KEY, SHEET, eligible, eligible_inputs, expect_prepare, facts, fresh_sheet, open, paired,
    prepared, preview, registry_at, row,
};
use super::outcome::{
    GONE, REPLACED, RETRY, TEMPORARY, assert_connection_removed, hand_off, handed_off,
    plain_receipt, receipt, replacement, try_again, withdraw_record,
};

pub(super) fn expect_cleanup(effects: &[Effect]) -> &CleanupCheck {
    let [Effect::CheckCleanup(check)] = effects else {
        panic!("expected one cleanup check, got {effects:?}");
    };
    check
}

fn checked(read: LocalRead, facts: LocalFacts) -> Event {
    Event::CleanupChecked(read, LocalReadResult::Facts(facts))
}

fn done(actions: DisplayedActions) -> Event {
    Event::Tap(Tap::Press(actions, Press::Done))
}

fn confirm_and_check(
    adapter: &mut AccountRemoval,
    attempt: Correlation,
    result: DecisionResult,
) -> LocalRead {
    let effects = at(adapter, LIMIT, decided(attempt, result, None));
    let read = expect_cleanup(&effects).read;
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    read
}

fn pairing_with(generation: u64) -> LocalPairing {
    LocalPairing::Paired {
        generation: PairingGeneration(generation),
        loss: LossRead::NothingToLose,
        fonsos: Private(vec!["Juniper".into()]),
    }
}

#[test]
fn retiring_and_removed_receipts_in_both_scopes_check_only_the_reviewed_association() {
    for (whole, finished) in [(false, false), (false, true), (true, false), (true, true)] {
        let target = row("linux", true);
        let other = another_row();
        let local = facts(&target, paired(LossRead::WouldLoseWork));
        let mut adapter = eligible_pair(&target, &other);
        let prepare = expect_prepare(&mut adapter, SHEET, &target, local.clone());
        let mut challenge = preview(&target, HANDLE);
        challenge.value.0.whole = whole;
        challenge.value.0.entries.extend([
            Entry {
                roster: Roster::Keys,
                id: "other-key".into(),
            },
            Entry {
                roster: Roster::Devices,
                id: "bb".repeat(32),
            },
        ]);
        let result = receipt(&challenge, finished);
        let entries = whole.then(|| challenge.value.0.entries.clone());
        let effects = at(&mut adapter, START, prepared(prepare, challenge));
        super::scope::assert_initial_scope(&effects, prepare, &target, entries.as_deref());

        let actions = adapter.page().unwrap().actions;
        let presend = check(&mut adapter, START, actions, &local);
        let effects = at(&mut adapter, START, answer(presend, local.clone()));
        let [Effect::Driver(DriverRequest::Confirm { correlation, .. })] = effects.as_slice()
        else {
            panic!("expected one confirmation, got {effects:?}");
        };
        allow(&mut adapter, START, *correlation, ConfirmGate::BeforePrompt);
        allow(
            &mut adapter,
            START,
            *correlation,
            ConfirmGate::BeforeSignature,
        );
        let effects = at(&mut adapter, LIMIT, decided(*correlation, result, None));
        let cleanup = expect_cleanup(&effects);
        assert_eq!(cleanup.read.sheet, SHEET);
        assert_ne!(cleanup.read, presend);
        assert_eq!(
            cleanup.reviewed,
            ReviewedAssociation {
                account: local.account.clone(),
                target: ReviewedTarget::from(&target),
                generation: PairingGeneration(3),
                revision: LossRevision(8),
            }
        );
        let busy = adapter.page().unwrap();
        assert_eq!(busy.dismissal, Dismissal::Busy);
        assert_eq!(
            text(&busy.rendered.page.title),
            if whole {
                "Orchard is removed from your account"
            } else {
                "Orchard’s connection was removed"
            }
        );
        for event in [
            answer(presend, local.clone()),
            checked(presend, local.clone()),
            checked(
                LocalRead {
                    id: cleanup.read.id,
                    sheet: fresh_sheet(999),
                },
                local.clone(),
            ),
        ] {
            assert!(at(&mut adapter, LIMIT, event).is_empty());
            assert_eq!(adapter.page().unwrap(), busy);
        }

        let effects = at(&mut adapter, LIMIT, checked(cleanup.read, local.clone()));
        assert!(matches!(effects.as_slice(), [Effect::Cleanup(instruction)]
            if instruction.read == cleanup.read && instruction.reviewed == cleanup.reviewed));
        let released = adapter.page().unwrap();
        assert_eq!(released.rendered, busy.rendered);
        assert_eq!(released.dismissal, Dismissal::Allowed);
        assert_ne!(released.actions.revision, busy.actions.revision);
        assert!(at(&mut adapter, LIMIT, checked(cleanup.read, local)).is_empty());
        assert!(at(&mut adapter, LIMIT, done(busy.actions)).is_empty());
        assert_eq!(adapter.page().unwrap(), released);
        assert!(at(&mut adapter, LIMIT, done(released.actions)).is_empty());
        assert!(adapter.page().is_none());
        assert!(at(&mut adapter, LIMIT, done(released.actions)).is_empty());
    }
}

fn another_row() -> RosterDevice {
    let mut other = row("macos", false);
    other.identity =
        RosterIdentity::new(&"c0".repeat(32), &"e1".repeat(32), "other-enrollment").unwrap();
    other.name = "Larch".into();
    other
}

fn eligible_pair(target: &RosterDevice, other: &RosterDevice) -> AccountRemoval {
    let mut adapter = AccountRemoval::new();
    for mut event in eligible_inputs(target) {
        if let Event::Registry(reading) = &mut event {
            reading.rows.0.push(other.clone());
        }
        assert!(at(&mut adapter, START, event).is_empty());
    }
    adapter
}

#[test]
fn navigation_is_rejected_while_cleanup_is_busy_but_current_done_is_local_after_failure() {
    let target = row("linux", true);
    let mut adapter = eligible_pair(&target, &another_row());
    let local = facts(&target, paired(LossRead::NothingToLose));
    let prepare = expect_prepare(&mut adapter, SHEET, &target, local.clone());
    assert!(
        at(
            &mut adapter,
            START,
            prepared(prepare, preview(&target, HANDLE))
        )
        .is_empty()
    );
    let attempt = hand_off(&mut adapter, &local);
    let read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
    let busy = adapter.page().unwrap();
    assert_connection_removed(&mut adapter);
    let [other] = busy.rendered.others.as_slice() else {
        panic!("expected a current row action")
    };
    for tap in [
        Tap::Dismiss(SHEET),
        Tap::Press(busy.actions, Press::Done),
        Tap::Press(
            busy.actions,
            Press::OtherConnection {
                row_handle: other.handle,
                next_sheet: SheetId(6),
            },
        ),
        Tap::Press(busy.actions, Press::Remove),
        Tap::Press(busy.actions, Press::TryAgain),
    ] {
        assert!(at(&mut adapter, LIMIT, Event::Tap(tap)).is_empty());
        assert_eq!(adapter.page().unwrap(), busy);
    }

    for event in [
        Event::Foreground(false),
        Event::ApprovalKey(TEMPORARY),
        Event::ApprovalKey(REPLACED),
        Event::ApprovalKey(GONE),
    ] {
        assert!(at(&mut adapter, LIMIT, event).is_empty());
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
        assert_connection_removed(&mut adapter);
    }
    withdraw_record(&mut adapter, LIMIT);
    assert!(at(&mut adapter, LIMIT, Event::Reconnect(SHEET.account)).is_empty());
    let busy = adapter.page().unwrap();
    assert_eq!(busy.dismissal, Dismissal::Busy);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::CleanupChecked(
                LocalRead {
                    id: LocalReadId(read.id.0 + 1),
                    ..read
                },
                LocalReadResult::Unavailable,
            )
        )
        .is_empty()
    );
    assert_eq!(adapter.page().unwrap(), busy);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::CleanupChecked(read, LocalReadResult::Unavailable)
        )
        .is_empty()
    );
    let released = adapter.page().unwrap();
    assert_connection_removed(&mut adapter);
    assert_eq!(released.dismissal, Dismissal::Allowed);
    assert_ne!(released.actions.revision, busy.actions.revision);
    assert!(at(&mut adapter, LIMIT, checked(read, local)).is_empty());
    assert!(at(&mut adapter, LIMIT, done(busy.actions)).is_empty());
    assert_eq!(adapter.page().unwrap(), released);
    assert!(at(&mut adapter, LIMIT, done(released.actions)).is_empty());
    assert!(adapter.page().is_none());
    assert!(at(&mut adapter, LIMIT, done(released.actions)).is_empty());
}

#[test]
fn mismatched_or_unreadable_cleanup_facts_suppress_the_instruction_permanently() {
    let changes: [fn(&mut LocalFacts); 7] = [
        |facts| facts.account.lifetime = AccountLifetime(13),
        |facts| facts.account.id = Private("another-owner".into()),
        |facts| facts.target = ReviewedTarget::from(&another_row()),
        |facts| facts.pairing = pairing_with(99),
        |facts| facts.revision = LossRevision(99),
        |facts| facts.pairing = LocalPairing::None,
        |facts| facts.pairing = paired(LossRead::Unreadable),
    ];
    for change in changes {
        let (mut adapter, target, local, attempt) = handed_off();
        let read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
        let busy = adapter.page().unwrap();
        let mut mismatch = local.clone();
        change(&mut mismatch);
        assert!(at(&mut adapter, LIMIT, checked(read, mismatch)).is_empty());
        let released = adapter.page().unwrap();
        assert_eq!(released.rendered, busy.rendered);
        assert_eq!(released.dismissal, Dismissal::Allowed);
        assert_ne!(released.actions.revision, busy.actions.revision);
        assert!(at(&mut adapter, LIMIT, checked(read, local)).is_empty());
        assert_eq!(adapter.page().unwrap(), released);
    }
}

#[test]
fn a_new_local_loss_observation_immediately_releases_the_confirmed_sheet_without_cleanup() {
    let (mut adapter, target, local, attempt) = handed_off();
    let read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
    let busy = adapter.page().unwrap();
    let new_work = LocalFacts {
        revision: LossRevision(9),
        pairing: paired(LossRead::WouldLoseWork),
        ..local.clone()
    };
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::LocalFactsChanged(SHEET, new_work)
        )
        .is_empty()
    );
    let released = adapter.page().unwrap();
    assert_connection_removed(&mut adapter);
    assert_eq!(released.dismissal, Dismissal::Allowed);
    assert_ne!(released.actions.revision, busy.actions.revision);
    assert!(at(&mut adapter, LIMIT, checked(read, local)).is_empty());
    assert_eq!(adapter.page().unwrap(), released);
}

#[test]
fn different_local_facts_at_the_same_revision_release_the_receipt_without_cleanup() {
    let (mut adapter, target, local, attempt) = handed_off();
    let read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
    let busy = adapter.page().unwrap();
    let changed = LocalFacts {
        pairing: pairing_with(99),
        ..local.clone()
    };
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::LocalFactsChanged(SHEET, changed)
        )
        .is_empty()
    );
    let released = adapter.page().unwrap();
    assert_connection_removed(&mut adapter);
    assert_eq!(released.dismissal, Dismissal::Allowed);
    assert_ne!(released.actions, busy.actions);
    assert!(at(&mut adapter, LIMIT, checked(read, local)).is_empty());
    assert_eq!(adapter.page().unwrap(), released);
}

#[test]
fn an_absent_target_and_unreviewed_registry_fields_do_not_prevent_cleanup() {
    let (mut adapter, target, local, attempt) = handed_off();
    let newer = RosterDevice::new(
        target.identity.clone(),
        &target.name,
        target.platform.clone(),
        "6",
        !target.serves,
    )
    .unwrap();
    assert!(at(&mut adapter, START, registry_at(2, vec![newer])).is_empty());
    let read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
    assert!(at(&mut adapter, LIMIT, registry_at(3, vec![])).is_empty());
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    assert!(
        matches!(at(&mut adapter, LIMIT, checked(read, local)).as_slice(), [Effect::Cleanup(instruction)] if instruction.read == read)
    );
    assert_connection_removed(&mut adapter);
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
}

#[test]
fn known_signed_changes_on_the_same_device_permanently_suppress_only_local_cleanup() {
    let changes: [fn(&mut RosterDevice); 3] = [
        |target| target.name = "Renamed".into(),
        |target| target.platform = RosterPlatform::from_registry("windows"),
        |target| {
            target.identity = RosterIdentity::new(
                target.identity.x25519_pubkey_hex(),
                &"a3".repeat(32),
                target.identity.enrollment_id(),
            )
            .unwrap()
        },
    ];
    let target = row("linux", true);
    let changed_rows = changes
        .into_iter()
        .map(|change| {
            let mut changed = target.clone();
            change(&mut changed);
            changed
        })
        .chain([replacement(&target)]);
    for changed_row in changed_rows {
        for before_receipt in [true, false] {
            let (mut adapter, target, local, attempt) = handed_off();
            let mut read = None;
            if !before_receipt {
                read = Some(confirm_and_check(
                    &mut adapter,
                    attempt,
                    plain_receipt(&target),
                ));
            }
            assert!(
                at(
                    &mut adapter,
                    LIMIT,
                    registry_at(2, vec![changed_row.clone()])
                )
                .is_empty()
            );
            assert!(at(&mut adapter, LIMIT, registry_at(3, vec![target.clone()])).is_empty());
            if let Some(read) = read {
                assert!(at(&mut adapter, LIMIT, checked(read, local)).is_empty());
            } else {
                assert!(
                    at(
                        &mut adapter,
                        LIMIT,
                        decided(attempt, plain_receipt(&target), None)
                    )
                    .is_empty()
                );
            }
            assert_connection_removed(&mut adapter);
            assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
        }
    }
}

#[test]
fn an_association_not_reviewed_at_handoff_does_not_make_a_confirmed_result_busy() {
    let target = row("linux", true);
    let mut adapter = eligible(&target);
    let local = facts(&target, LocalPairing::None);
    let prepare = expect_prepare(&mut adapter, SHEET, &target, local.clone());
    assert!(
        at(
            &mut adapter,
            START,
            prepared(prepare, preview(&target, HANDLE))
        )
        .is_empty()
    );
    let attempt = hand_off(&mut adapter, &local);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::LocalFactsChanged(
                SHEET,
                LocalFacts {
                    revision: LossRevision(9),
                    pairing: paired(LossRead::NothingToLose),
                    ..local
                }
            )
        )
        .is_empty()
    );
    assert!(
        at(
            &mut adapter,
            LIMIT,
            decided(attempt, plain_receipt(&target), None)
        )
        .is_empty()
    );
    assert_connection_removed(&mut adapter);
    let page = adapter.page().unwrap();
    assert_eq!(page.dismissal, Dismissal::Allowed);
    assert!(at(&mut adapter, LIMIT, done(page.actions)).is_empty());
    assert!(adapter.page().is_none());
    assert!(at(&mut adapter, LIMIT, done(page.actions)).is_empty());
}

#[test]
fn account_loss_ends_the_confirmed_sheet_during_and_after_the_cleanup_check() {
    for completed in [false, true] {
        let (mut adapter, target, local, attempt) = handed_off();
        let read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
        if completed {
            let effects = at(&mut adapter, LIMIT, checked(read, local.clone()));
            assert!(matches!(effects.as_slice(), [Effect::Cleanup(instruction)]
                if instruction.read == read));
            assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
        }
        assert_connection_removed(&mut adapter);
        assert!(at(&mut adapter, LIMIT, Event::AccountChanged(None)).is_empty());
        assert!(adapter.page().is_none());
        assert!(at(&mut adapter, LIMIT, checked(read, local)).is_empty());
        assert!(adapter.page().is_none());
    }
}

#[test]
fn a_confirmation_after_an_explicit_retry_starts_a_cleanup_read_once() {
    let (mut adapter, target, local, first) = handed_off();
    assert!(
        at(
            &mut adapter,
            LIMIT,
            decided(first, DecisionResult::Unknown, Some(RETRY))
        )
        .is_empty()
    );
    let actions = adapter.page().unwrap().actions;
    let effects = at(&mut adapter, LIMIT, try_again(actions));
    let [
        Effect::Driver(DriverRequest::Retry {
            correlation,
            registration,
            ..
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one retry, got {effects:?}");
    };
    assert_eq!(*registration, KEY.registration);
    let read = confirm_and_check(&mut adapter, *correlation, plain_receipt(&target));
    assert!(
        at(
            &mut adapter,
            LIMIT,
            decided(*correlation, plain_receipt(&target), None)
        )
        .is_empty()
    );
    assert!(at(&mut adapter, LIMIT, Event::Foreground(false)).is_empty());
    assert!(at(&mut adapter, LIMIT, Event::ApprovalKey(REPLACED)).is_empty());
    withdraw_record(&mut adapter, LIMIT);
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    assert!(
        matches!(at(&mut adapter, LIMIT, checked(read, local)).as_slice(), [Effect::Cleanup(instruction)] if instruction.read == read)
    );
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Allowed);
}

#[test]
fn a_duplicate_cleanup_answer_after_done_never_changes_the_next_sheet() {
    let (mut adapter, target, local, attempt) = handed_off();
    let read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::CleanupChecked(read, LocalReadResult::Unavailable)
        )
        .is_empty()
    );
    let actions = adapter.page().unwrap().actions;
    assert!(at(&mut adapter, LIMIT, done(actions)).is_empty());
    let next = fresh_sheet(6);
    let effects = at(&mut adapter, LIMIT, open(next, &target, local.clone()));
    let [Effect::Driver(DriverRequest::Prepare { correlation, .. })] = effects.as_slice() else {
        panic!("expected a fresh question, got {effects:?}");
    };
    assert_eq!(correlation.sheet, next);
    let handle = HANDLE + 1;
    assert!(
        at(
            &mut adapter,
            LIMIT,
            prepared(*correlation, preview(&target, handle))
        )
        .is_empty()
    );
    let attempt = confirm(&mut adapter, LIMIT, &local, handle);
    allow(&mut adapter, LIMIT, attempt, ConfirmGate::BeforePrompt);
    allow(&mut adapter, LIMIT, attempt, ConfirmGate::BeforeSignature);
    let next_read = confirm_and_check(&mut adapter, attempt, plain_receipt(&target));
    let busy = adapter.page().unwrap();
    assert_eq!(next_read.sheet, next);
    assert_eq!(next_read.id, read.id);
    assert!(at(&mut adapter, LIMIT, checked(read, local.clone())).is_empty());
    assert!(at(&mut adapter, LIMIT, done(actions)).is_empty());
    assert_eq!(adapter.page().unwrap(), busy);
    assert!(
        matches!(at(&mut adapter, LIMIT, checked(next_read, local)).as_slice(), [Effect::Cleanup(instruction)] if instruction.read == next_read)
    );
}
