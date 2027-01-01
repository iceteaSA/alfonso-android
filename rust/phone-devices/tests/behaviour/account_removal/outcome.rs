use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterIdentity, RosterPlatform};
use remove_computer::{Decision, Entry, Refusal, Roster};
use sentences::text;

use super::cleanup::expect_cleanup;
use super::consent::{HANDLE, LIMIT, START, at, ready, remove};
use super::gates::{allow, assert_discard, assert_prepare, assert_retired, confirm, decided};
use super::handles::{RECORDED, RecordedPreview};
use super::inputs::{
    KEY, SHEET, eligible, eligible_inputs, expect_prepare, facts, fresh_sheet, open, paired,
    prepared, preview, registry_at, row,
};

pub(super) const RETRY: u64 = 93;
const RECORD: DeviceRecordRead = DeviceRecordRead {
    account: SHEET.account,
    id: DeviceRecordReadId(10),
};
pub(super) const TEMPORARY: ApprovalKey = ApprovalKey {
    status: KeyStatus::TemporarilyUnavailable,
    ..KEY
};
pub(super) const REPLACED: ApprovalKey = ApprovalKey {
    registration: RegistrationRevision(6),
    status: KeyStatus::Usable,
    ..KEY
};
pub(super) const GONE: ApprovalKey = ApprovalKey {
    status: KeyStatus::ReplacedOrGone,
    ..KEY
};

pub(super) fn hand_off(adapter: &mut AccountRemoval, local: &LocalFacts) -> Correlation {
    let attempt = confirm(adapter, START, local, HANDLE);
    allow(adapter, START, attempt, ConfirmGate::BeforePrompt);
    allow(adapter, START, attempt, ConfirmGate::BeforeSignature);
    attempt
}

pub(super) fn handed_off() -> (AccountRemoval, RosterDevice, LocalFacts, Correlation) {
    let (mut adapter, row, local, _, _) = ready(START);
    let attempt = hand_off(&mut adapter, &local);
    (adapter, row, local, attempt)
}

pub(super) fn receipt(preview: &CheckedPreview, finished: bool) -> DecisionResult {
    DecisionResult::Confirmed(
        CheckedConfirmation::new(
            preview.target.clone(),
            Decision::Confirmed {
                finished,
                whole: preview.value.0.whole,
                entries: preview.value.0.entries.clone(),
            },
        )
        .unwrap(),
    )
}

pub(super) fn assert_unknown(adapter: &mut AccountRemoval) -> Page {
    let page = adapter.page().unwrap();
    assert_eq!(
        text(&page.rendered.page.title),
        "It isn’t known whether Orchard was removed"
    );
    assert!(page.rendered.others.is_empty());
    assert_eq!(page.dismissal, Dismissal::Allowed);
    page
}

pub(super) fn plain_receipt(row: &RosterDevice) -> DecisionResult {
    receipt(&preview(row, HANDLE), true)
}

pub(super) fn assert_connection_removed(adapter: &mut AccountRemoval) {
    let page = adapter.page().unwrap();
    assert_eq!(
        text(&page.rendered.page.title),
        "Orchard’s connection was removed"
    );
    assert_eq!(page.primary, EffectiveAction::None);
}

pub(super) fn withdraw_record(adapter: &mut AccountRemoval, now: i64) {
    assert!(at(adapter, now, Event::DeviceRecordStarted(RECORD)).is_empty());
    assert!(
        at(
            adapter,
            now,
            Event::DeviceRecordAnswered(RECORD, DeviceRecordOffer::from_features(None))
        )
        .is_empty()
    );
}

pub(super) fn replacement(row: &RosterDevice) -> RosterDevice {
    let mut row = row.clone();
    row.identity = RosterIdentity::new(
        row.identity.x25519_pubkey_hex(),
        row.identity.ed25519_pubkey_hex(),
        "new-enrollment",
    )
    .unwrap();
    row
}

pub(super) fn try_again(actions: DisplayedActions) -> Event {
    Event::Tap(Tap::Press(actions, Press::TryAgain))
}

#[test]
fn a_handed_off_unknown_keeps_new_retry_material_without_an_automatic_request() {
    for result in [
        DecisionResult::CancelledOrLost,
        DecisionResult::Unknown,
        DecisionResult::ServiceWithdrawn,
    ] {
        let withdrawn = matches!(result, DecisionResult::ServiceWithdrawn);
        let (mut adapter, row, local, attempt) = handed_off();
        assert!(at(&mut adapter, LIMIT, decided(attempt, result, Some(RETRY))).is_empty());
        let unknown = assert_unknown(&mut adapter);
        if withdrawn {
            assert_eq!(unknown.primary, EffectiveAction::Disabled);
            assert!(at(&mut adapter, LIMIT, try_again(unknown.actions)).is_empty());
            assert_eq!(adapter.page().unwrap(), unknown);
        } else {
            assert_eq!(unknown.primary, EffectiveAction::TryAgain);
        }
        assert_retired(&mut adapter, LIMIT, attempt);
        assert!(
            at(
                &mut adapter,
                LIMIT,
                decided(attempt, DecisionResult::Unknown, Some(RETRY))
            )
            .is_empty()
        );
        assert_discard(
            &at(&mut adapter, LIMIT, Event::Tap(Tap::Dismiss(SHEET))),
            attempt,
            RETRY,
        );
        let effects = at(&mut adapter, LIMIT, open(fresh_sheet(6), &row, local));
        if withdrawn {
            assert!(effects.is_empty());
            assert!(adapter.page().is_none());
        } else {
            assert!(matches!(
                effects.as_slice(),
                [Effect::Driver(DriverRequest::Prepare { .. })]
            ));
        }
    }
}

#[test]
fn invalid_retry_numbers_and_registration_do_not_enable_a_retry() {
    for (number, returned_registration, discard) in [
        (None, KEY.registration, false),
        (Some(0), KEY.registration, false),
        (Some(HANDLE), KEY.registration, false),
        (Some(RETRY), REPLACED.registration, true),
    ] {
        let (mut adapter, _, _, attempt) = handed_off();
        let effects = at(
            &mut adapter,
            START,
            Event::Decided(DecisionEnd {
                correlation: attempt,
                registration: returned_registration,
                result: DecisionResult::Unknown,
                retry: number.map(DriverHandle::new),
            }),
        );
        if discard {
            assert_discard(&effects, attempt, RETRY);
        } else {
            assert!(effects.is_empty());
        }
        let page = assert_unknown(&mut adapter);
        assert_eq!(page.primary, EffectiveAction::TryAgain);
        let effects = at(&mut adapter, START, try_again(page.actions));
        assert!(matches!(effects.as_slice(), [Effect::CloseAndRefresh(sheet)] if *sheet == SHEET));
        assert!(adapter.page().is_none());
    }
}

#[test]
fn reviewed_receipt_survives_missing_row_replacement_rename_and_local_changes() {
    for change in 0..5 {
        let (mut adapter, row, local, attempt) = handed_off();
        let event = match change {
            0 => registry_at(2, vec![]),
            1 => registry_at(2, vec![replacement(&row)]),
            2 => {
                let mut renamed = row.clone();
                renamed.name = "New name".into();
                registry_at(2, vec![renamed])
            }
            3 => Event::LocalFactsChanged(
                SHEET,
                LocalFacts {
                    pairing: LocalPairing::None,
                    revision: LossRevision(9),
                    ..local
                },
            ),
            _ => Event::LocalFactsChanged(
                SHEET,
                LocalFacts {
                    pairing: paired(LossRead::WouldLoseWork),
                    revision: LossRevision(9),
                    ..local
                },
            ),
        };
        assert!(at(&mut adapter, LIMIT, event).is_empty());
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
        let effects = at(
            &mut adapter,
            LIMIT,
            decided(attempt, plain_receipt(&row), None),
        );
        if change == 0 {
            expect_cleanup(&effects);
        } else {
            assert!(effects.is_empty());
        }
        assert_connection_removed(&mut adapter);
        assert_retired(&mut adapter, LIMIT, attempt);
    }
}

#[test]
fn roster_and_local_changes_do_not_discard_a_returned_retry_handle() {
    let (mut adapter, row, local, attempt) = handed_off();
    assert!(at(&mut adapter, START, registry_at(2, vec![replacement(&row)])).is_empty());
    assert!(
        at(
            &mut adapter,
            START,
            decided(attempt, DecisionResult::Unknown, Some(RETRY))
        )
        .is_empty()
    );
    assert_unknown(&mut adapter);
    assert!(at(&mut adapter, START, registry_at(3, vec![])).is_empty());
    assert!(
        at(
            &mut adapter,
            START,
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
    assert_unknown(&mut adapter);
    assert_discard(
        &at(&mut adapter, START, Event::Tap(Tap::Dismiss(SHEET))),
        attempt,
        RETRY,
    );
}

#[test]
fn a_handed_off_operation_stays_busy_and_its_receipt_counts_when_eligibility_changes() {
    for event in [
        Event::Foreground(false),
        Event::ApprovalKey(TEMPORARY),
        Event::ApprovalKey(REPLACED),
        Event::ApprovalKey(GONE),
    ] {
        let (mut adapter, row, _, attempt) = handed_off();
        assert!(at(&mut adapter, LIMIT, event).is_empty());
        assert!(at(&mut adapter, LIMIT, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
        assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
        let effects = at(
            &mut adapter,
            LIMIT,
            decided(attempt, plain_receipt(&row), Some(RETRY)),
        );
        let (discard, check) = effects.split_at(1);
        assert_discard(discard, attempt, RETRY);
        expect_cleanup(check);
        assert_connection_removed(&mut adapter);
    }
}

#[test]
fn an_unadvertised_record_does_not_settle_the_handed_off_operation_or_get_restored_by_its_receipt()
{
    let (mut adapter, row, local, attempt) = handed_off();
    withdraw_record(&mut adapter, LIMIT);
    assert!(at(&mut adapter, LIMIT, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
    assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
    let effects = at(
        &mut adapter,
        LIMIT,
        decided(attempt, plain_receipt(&row), None),
    );
    let read = expect_cleanup(&effects).read;
    assert_connection_removed(&mut adapter);
    assert!(
        at(
            &mut adapter,
            LIMIT,
            Event::CleanupChecked(read, LocalReadResult::Unavailable)
        )
        .is_empty()
    );
    assert!(at(&mut adapter, LIMIT, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
    assert!(at(&mut adapter, LIMIT, open(fresh_sheet(6), &row, local)).is_empty());
    assert!(adapter.page().is_none());
}

#[test]
fn a_returned_handle_survives_temporary_key_loss_but_not_replacement_or_removal() {
    for key in [TEMPORARY, REPLACED, GONE] {
        let (mut adapter, _, _, attempt) = handed_off();
        assert!(at(&mut adapter, START, Event::ApprovalKey(key)).is_empty());
        let effects = at(
            &mut adapter,
            START,
            decided(attempt, DecisionResult::Unknown, Some(RETRY)),
        );
        assert_unknown(&mut adapter);
        let dismiss = at(&mut adapter, START, Event::Tap(Tap::Dismiss(SHEET)));
        if key == TEMPORARY {
            assert!(effects.is_empty());
            assert_discard(&dismiss, attempt, RETRY);
        } else {
            assert_discard(&effects, attempt, RETRY);
            assert!(dismiss.is_empty());
        }
    }
}

#[test]
fn returning_to_the_old_registration_does_not_restore_a_discarded_retry() {
    for loss_before_reply in [true, false] {
        let (mut adapter, _, _, attempt) = handed_off();
        let mut effects = Vec::new();
        if loss_before_reply {
            effects.extend(at(&mut adapter, START, Event::ApprovalKey(REPLACED)));
            effects.extend(at(&mut adapter, START, Event::ApprovalKey(KEY)));
        }
        effects.extend(at(
            &mut adapter,
            START,
            decided(attempt, DecisionResult::Unknown, Some(RETRY)),
        ));
        if !loss_before_reply {
            effects.extend(at(&mut adapter, START, Event::ApprovalKey(REPLACED)));
            effects.extend(at(&mut adapter, START, Event::ApprovalKey(KEY)));
        }
        assert_discard(&effects, attempt, RETRY);
        let unknown = assert_unknown(&mut adapter);
        let effects = at(&mut adapter, START, try_again(unknown.actions));
        assert!(matches!(effects.as_slice(), [Effect::CloseAndRefresh(sheet)] if *sheet == SHEET));
        assert!(adapter.page().is_none());
    }
}

#[test]
fn account_loss_ends_an_outstanding_operation_or_discards_its_held_retry() {
    for returned in [false, true] {
        let (mut adapter, row, _, attempt) = handed_off();
        if returned {
            assert!(
                at(
                    &mut adapter,
                    START,
                    decided(attempt, DecisionResult::Unknown, Some(RETRY))
                )
                .is_empty()
            );
        }
        let effects = at(&mut adapter, START, Event::AccountChanged(None));
        if returned {
            assert_discard(&effects, attempt, RETRY);
        } else {
            assert!(effects.is_empty());
        }
        assert!(adapter.page().is_none());
        assert_retired(&mut adapter, START, attempt);
        let late = || decided(attempt, plain_receipt(&row), Some(RETRY + 1));
        assert_discard(&at(&mut adapter, START, late()), attempt, RETRY + 1);
        assert!(at(&mut adapter, START, late()).is_empty());
        assert!(adapter.page().is_none());
    }
}

#[test]
fn terminal_refusal_after_handoff_stays_visible_until_dismissed() {
    let (mut adapter, _, _, attempt) = handed_off();
    assert_discard(
        &at(
            &mut adapter,
            START,
            decided(attempt, DecisionResult::Refused(Refusal::Gone), Some(RETRY)),
        ),
        attempt,
        RETRY,
    );
    let refused = adapter.page().unwrap();
    assert_eq!(
        text(&refused.rendered.page.title),
        "Orchard is no longer in this list"
    );
    assert_eq!(refused.dismissal, Dismissal::Allowed);
    for event in [
        Event::Foreground(false),
        Event::ApprovalKey(TEMPORARY),
        Event::ApprovalKey(REPLACED),
        Event::ApprovalKey(GONE),
    ] {
        assert!(at(&mut adapter, START, event).is_empty());
        assert_eq!(adapter.page().unwrap().rendered, refused.rendered);
    }
    withdraw_record(&mut adapter, START);
    let page = adapter.page().unwrap();
    assert_eq!(page.rendered, refused.rendered);
    assert_ne!(page.actions, refused.actions);
    assert_eq!(page.dismissal, Dismissal::Allowed);
    assert!(at(&mut adapter, START, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
    assert!(adapter.page().is_none());
}

#[test]
fn account_loss_ends_a_terminal_refusal_after_handoff() {
    let (mut adapter, row, _, attempt) = handed_off();
    assert!(
        at(
            &mut adapter,
            START,
            decided(attempt, DecisionResult::Refused(Refusal::Gone), None),
        )
        .is_empty()
    );
    let page = adapter.page().unwrap();
    assert_eq!(
        text(&page.rendered.page.title),
        "Orchard is no longer in this list"
    );
    assert_eq!(page.dismissal, Dismissal::Allowed);

    assert!(at(&mut adapter, START, Event::AccountChanged(None)).is_empty());
    assert!(adapter.page().is_none());
    let late = || decided(attempt, plain_receipt(&row), Some(RETRY));
    assert_discard(&at(&mut adapter, START, late()), attempt, RETRY);
    assert!(at(&mut adapter, START, late()).is_empty());
    assert!(adapter.page().is_none());
}

#[test]
fn refusal_that_renews_a_question_requires_current_eligibility_and_new_consent() {
    for reason in [Refusal::Changed, Refusal::TooLate] {
        let (mut adapter, row, local, attempt) = handed_off();
        let old_page = adapter.page().unwrap();
        let renewal = assert_prepare(
            &at(
                &mut adapter,
                LIMIT,
                decided(attempt, DecisionResult::Refused(reason), None),
            ),
            attempt,
        );
        assert_retired(&mut adapter, LIMIT, attempt);
        assert!(
            at(
                &mut adapter,
                LIMIT,
                prepared(renewal, preview(&row, HANDLE + 1))
            )
            .is_empty()
        );
        assert!(at(&mut adapter, LIMIT, remove(old_page.actions)).is_empty());
        assert_ne!(confirm(&mut adapter, LIMIT, &local, HANDLE + 1), attempt);

        for background in [false, true] {
            let (mut adapter, row, _, attempt) = handed_off();
            let event = if background {
                Event::Foreground(false)
            } else {
                registry_at(2, vec![replacement(&row)])
            };
            assert!(at(&mut adapter, START, event).is_empty());
            assert!(
                at(
                    &mut adapter,
                    START,
                    decided(attempt, DecisionResult::Refused(reason), None)
                )
                .is_empty()
            );
            assert!(adapter.page().is_none());
            assert!(at(&mut adapter, START, Event::Foreground(true)).is_empty());
            assert_retired(&mut adapter, START, attempt);
            if !background {
                let replacement = replacement(&row);
                assert!(
                    at(
                        &mut adapter,
                        START,
                        open(
                            fresh_sheet(6),
                            &replacement,
                            facts(&replacement, LocalPairing::None)
                        )
                    )
                    .is_empty()
                );
                assert!(adapter.page().is_none());
            }
        }
    }
}

#[test]
fn a_returned_target_renews_after_absence_but_not_after_enrollment_replacement() {
    for reason in [Refusal::Changed, Refusal::TooLate] {
        for replaced in [false, true] {
            let (mut adapter, row, local, attempt) = handed_off();
            let rows = if replaced {
                vec![replacement(&row)]
            } else {
                vec![]
            };
            assert!(at(&mut adapter, START, registry_at(2, rows)).is_empty());
            assert_eq!(adapter.page().unwrap().dismissal, Dismissal::Busy);
            assert!(at(&mut adapter, START, registry_at(3, vec![row.clone()])).is_empty());
            let effects = at(
                &mut adapter,
                START,
                decided(attempt, DecisionResult::Refused(reason), None),
            );
            if replaced {
                assert!(
                    effects.is_empty(),
                    "replacement must not prepare: {effects:?}"
                );
                assert!(adapter.page().is_none());
                let next = fresh_sheet(6);
                assert!(at(&mut adapter, START, registry_at(3, vec![row.clone()])).is_empty());
                assert!(at(&mut adapter, START, open(next, &row, local.clone())).is_empty());
                assert!(at(&mut adapter, START, registry_at(4, vec![row.clone()])).is_empty());
                expect_prepare(&mut adapter, fresh_sheet(7), &row, local);
            } else {
                assert_prepare(&effects, attempt);
            }
            assert_retired(&mut adapter, START, attempt);
        }
    }
}

#[test]
fn receipt_must_match_the_checked_target_scope_and_every_ordered_entry() {
    let alterations: [fn(&mut CheckedPreview); 7] = [
        |preview| preview.target.owner = Private("another-account".to_owned()),
        |preview| preview.target.x25519_pubkey_hex = Private("e2".repeat(32)),
        |preview| preview.target.ed25519_pubkey_hex = Private("6a".repeat(32)),
        |preview| preview.target.platform = Private(RosterPlatform::from_registry("macos")),
        |preview| preview.value.0.whole = !preview.value.0.whole,
        |preview| preview.value.0.entries[2].id = "c2".repeat(32),
        |preview| preview.value.0.entries.swap(1, 2),
    ];
    for alter in alterations {
        let row = row("linux", true);
        let local = facts(&row, paired(LossRead::NothingToLose));
        let mut adapter = eligible(&row);
        let prepare = expect_prepare(&mut adapter, SHEET, &row, local.clone());
        let challenge = || {
            let mut checked = preview(&row, HANDLE);
            checked.value.0.entries.extend(["c0", "c1"].map(|id| Entry {
                roster: Roster::Devices,
                id: id.repeat(32),
            }));
            checked
        };
        assert!(at(&mut adapter, START, prepared(prepare, challenge())).is_empty());
        let attempt = hand_off(&mut adapter, &local);
        let mut checked = challenge();
        alter(&mut checked);
        let wrong = || decided(attempt, receipt(&checked, true), Some(RETRY));
        assert_discard(&at(&mut adapter, START, wrong()), attempt, RETRY);
        let unknown = assert_unknown(&mut adapter);
        assert_eq!(unknown.primary, EffectiveAction::TryAgain);
        assert!(at(&mut adapter, START, wrong()).is_empty());
        assert_eq!(adapter.page().unwrap(), unknown);
        let effects = at(&mut adapter, START, try_again(unknown.actions));
        assert!(matches!(effects.as_slice(), [Effect::CloseAndRefresh(sheet)] if *sheet == SHEET));
        assert!(adapter.page().is_none());
    }
}

pub(super) fn recorded_handoff(
    pair: &RecordedPreview,
) -> (AccountRemoval, Correlation, CheckedPreview) {
    let mut target = row(pair.platform, true);
    target.identity =
        RosterIdentity::new(pair.entries[0].1, pair.ed25519, "recorded-enrollment").unwrap();
    let mut local = facts(&target, LocalPairing::None);
    local.account.id = Private(pair.owner.to_owned());
    let mut adapter = AccountRemoval::new();

    // Include the hosted app rows in the signed reading. A receipt must exclude them all.
    let mut rows = vec![target.clone()];
    for (index, (_, id)) in pair
        .entries
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, (roster, _))| *roster == Roster::Devices)
    {
        let mut app = row("linux", false);
        app.identity = RosterIdentity::new(
            id,
            &format!("{index:02x}").repeat(32),
            &format!("hosted-{index}"),
        )
        .unwrap();
        rows.push(app);
    }
    let mut unrelated = row("linux", false);
    unrelated.name = "Unrelated".to_owned();
    rows.push(unrelated);

    for mut event in eligible_inputs(&target) {
        match &mut event {
            Event::AccountChanged(account) => *account = Some(local.account.clone()),
            Event::Registry(reading) => {
                reading.account = local.account.clone();
                reading.rows = Private(rows.clone());
            }
            _ => {}
        }
        assert!(at(&mut adapter, START, event).is_empty());
    }
    let prepare = expect_prepare(&mut adapter, SHEET, &target, local.clone());
    let checked = || {
        let mut checked = preview(&target, HANDLE);
        checked.target.owner = local.account.id.clone();
        checked.value.0.whole = pair.whole;
        checked.value.0.entries = pair
            .entries
            .iter()
            .map(|(roster, id)| Entry {
                roster: *roster,
                id: (*id).to_owned(),
            })
            .collect();
        checked
    };
    let entries = pair.whole.then(|| checked().value.0.entries);
    let effects = at(&mut adapter, START, prepared(prepare, checked()));
    super::scope::assert_initial_scope(&effects, prepare, &target, entries.as_deref());
    let attempt = hand_off(&mut adapter, &local);
    (adapter, attempt, checked())
}

#[test]
fn the_three_recorded_retiring_receipts_and_a_removed_receipt_are_confirmed() {
    for (pair, finished) in RECORDED
        .iter()
        .map(|pair| (pair, false))
        .chain([(&RECORDED[0], true)])
    {
        let (mut adapter, attempt, checked) = recorded_handoff(pair);
        let result = receipt(&checked, finished);
        assert!(at(&mut adapter, LIMIT, decided(attempt, result, None)).is_empty());
        let page = adapter.page().unwrap();
        if pair.whole {
            assert_eq!(
                text(&page.rendered.page.title),
                "Orchard is removed from your account"
            );
            let message = text(page.rendered.page.text.as_ref().unwrap());
            assert_eq!(
                message,
                if finished {
                    "It has lost its connection to your other devices."
                } else {
                    "It has lost its connection to your other devices. Devices that are switched off hear of it when they connect again."
                }
            );
        } else {
            assert_connection_removed(&mut adapter);
        }
        assert_eq!(page.dismissal, Dismissal::Allowed);
        assert_eq!(page.rendered.others.len(), 1);
        assert_eq!(page.rendered.others[0].name.as_deref(), Some("Unrelated"));
    }
}
