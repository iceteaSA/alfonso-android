use phone_devices::account_removal::*;
use phone_devices::{RosterDevice, RosterIdentity, RosterPlatform};
use remove_computer::Card;
use sentences::text;

use super::cleanup::expect_cleanup;
use super::consent::{HANDLE, START, at, check, remove};
use super::gates::{allow, confirm, decided};
use super::inputs::{
    KEY, SHEET, eligible_inputs, expect_prepare, facts, fresh_sheet, paired, prepared, preview,
    registry_at, row,
};
use super::outcome::{GONE, REPLACED, TEMPORARY, hand_off, plain_receipt, withdraw_record};

const NEXT: SheetId = SheetId(6);
const LATER: i64 = START + 10;

fn desktop(key_pair: &str, name: &str) -> RosterDevice {
    let mut device = row("macos", false);
    device.identity = RosterIdentity::new(
        &key_pair.repeat(32),
        &format!("e{key_pair}0").repeat(16),
        &format!("enrollment-{key_pair}"),
    )
    .unwrap();
    device.name = name.to_owned();
    device
}

fn start(rows: Vec<RosterDevice>) -> AccountRemoval {
    let mut adapter = AccountRemoval::new();
    for event in eligible_inputs(&rows[0]) {
        if !matches!(event, Event::Registry(_)) {
            assert!(at(&mut adapter, START, event).is_empty());
        }
    }
    assert!(at(&mut adapter, START, registry_at(1, rows)).is_empty());
    adapter
}

fn first_result(
    adapter: &mut AccountRemoval,
    row: &RosterDevice,
    local: &LocalFacts,
) -> (Correlation, Correlation, Vec<Effect>) {
    let prepare = expect_prepare(adapter, SHEET, row, local.clone());
    assert!(at(adapter, START, prepared(prepare, preview(row, HANDLE))).is_empty());
    let attempt = hand_off(adapter, local);
    let effects = at(adapter, LATER, decided(attempt, plain_receipt(row), None));
    (prepare, attempt, effects)
}

fn tap(actions: DisplayedActions, row_handle: u64, next_sheet: SheetId) -> Event {
    Event::Tap(Tap::Press(
        actions,
        Press::OtherConnection {
            row_handle,
            next_sheet,
        },
    ))
}

fn only_row(page: &Page) -> u64 {
    let [row] = page.rendered.others.as_slice() else {
        panic!(
            "expected one Other connections row, got {:?}",
            page.rendered.others
        );
    };
    row.handle
}

fn navigate(
    adapter: &mut AccountRemoval,
    page: &Page,
    row: &RosterDevice,
    expected_registration: RegistrationRevision,
) -> Correlation {
    let effects = at(adapter, LATER, tap(page.actions, only_row(page), NEXT));
    let [
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            target,
            registration,
        }),
    ] = effects.as_slice()
    else {
        panic!("row tap must emit exactly one Prepare, got {effects:?}");
    };
    assert_eq!(correlation.sheet, fresh_sheet(NEXT.0));
    assert_eq!(*registration, expected_registration);
    assert_eq!(*target, ReviewedTarget::from(row));
    *correlation
}

fn question(page: &Page, with_loss: bool) {
    let [Card::List { .. }, Card::List { points, .. }, rest @ ..] =
        page.rendered.page.cards.as_slice()
    else {
        panic!("expected the ordinary removal question");
    };
    assert!(points.iter().any(|point| text(point)
        == "If it used your cloud backup, it may still be able to read your backups."));
    assert!(!points.iter().any(|point| text(point).contains("Juniper")));
    assert_eq!(
        rest.iter().any(|card| matches!(card, Card::Lost(_))),
        with_loss
    );
    assert!(page.rendered.others.is_empty());
}

#[test]
fn row_navigation_waits_for_matching_facts_in_either_arrival_order() {
    for facts_first in [true, false] {
        let first = row("linux", true);
        let next = desktop("b0", "Orchard");
        let local = facts(&first, paired(LossRead::WouldLoseWork));
        let next_local = facts(&next, LocalPairing::None);
        assert_eq!(local.revision, next_local.revision);
        let mut adapter = start(vec![first.clone(), next.clone()]);
        let (_, _, effects) = first_result(&mut adapter, &first, &local);
        let read = expect_cleanup(&effects).read;
        assert!(
            at(
                &mut adapter,
                LATER,
                Event::CleanupChecked(read, LocalReadResult::Unavailable)
            )
            .is_empty()
        );
        let result = adapter.page().unwrap();
        let prepare = navigate(&mut adapter, &result, &next, KEY.registration);
        let loading = adapter.page().unwrap();
        assert_eq!(loading.loss_facts, LossFactsStatus::NotYetRead);
        assert_eq!(loading.primary, EffectiveAction::Disabled);
        question(&loading, false);

        let observed = Event::LocalFactsChanged(prepare.sheet, next_local.clone());
        let preview = prepared(prepare, preview(&next, HANDLE + 1));
        let (early, late) = if facts_first {
            (observed, preview)
        } else {
            (preview, observed)
        };
        assert!(at(&mut adapter, LATER, early).is_empty());
        let waiting = adapter.page().unwrap();
        assert_ne!(waiting.actions.revision, loading.actions.revision);
        assert_eq!(waiting.primary, EffectiveAction::Disabled);
        assert_eq!(
            waiting.loss_facts,
            if facts_first {
                LossFactsStatus::Readable
            } else {
                LossFactsStatus::NotYetRead
            }
        );
        assert!(at(&mut adapter, LATER, remove(waiting.actions)).is_empty());
        let mut wrong_account = next_local.clone();
        wrong_account.account.lifetime = AccountLifetime(SHEET.account.0 + 1);
        for event in [
            Event::LocalFactsChanged(SHEET, next_local.clone()),
            Event::LocalFactsChanged(prepare.sheet, local),
            Event::LocalFactsChanged(prepare.sheet, wrong_account),
            tap(result.actions, only_row(&result), SheetId(7)),
        ] {
            assert!(at(&mut adapter, LATER, event).is_empty());
            assert_eq!(adapter.page().unwrap(), waiting);
        }

        assert!(at(&mut adapter, LATER, late).is_empty());
        let ready = adapter.page().unwrap();
        assert_ne!(ready.actions.revision, waiting.actions.revision);
        assert_eq!(ready.primary, EffectiveAction::Remove);
        assert_eq!(ready.loss_facts, LossFactsStatus::Readable);
        question(&ready, false);
        assert!(at(&mut adapter, LATER, remove(waiting.actions)).is_empty());
        check(&mut adapter, LATER, ready.actions, &next_local);
    }
}

#[test]
fn a_failed_first_read_for_the_new_target_shows_loss_and_cannot_remove() {
    let first = row("linux", true);
    let next = desktop("b0", "Larch");
    let mut adapter = start(vec![first.clone(), next.clone()]);
    assert!(
        first_result(&mut adapter, &first, &facts(&first, LocalPairing::None))
            .2
            .is_empty()
    );
    let result = adapter.page().unwrap();
    let prepare = navigate(&mut adapter, &result, &next, KEY.registration);
    assert!(
        at(
            &mut adapter,
            LATER,
            prepared(prepare, preview(&next, HANDLE + 1))
        )
        .is_empty()
    );
    let waiting = adapter.page().unwrap();
    let failed = facts(&next, LocalPairing::Unreadable);
    assert!(
        at(
            &mut adapter,
            LATER,
            Event::LocalFactsChanged(prepare.sheet, failed)
        )
        .is_empty()
    );
    let unreadable = adapter.page().unwrap();
    assert_ne!(unreadable.actions.revision, waiting.actions.revision);
    assert_eq!(unreadable.loss_facts, LossFactsStatus::Unreadable);
    assert_eq!(unreadable.primary, EffectiveAction::Disabled);
    question(&unreadable, true);
    assert!(at(&mut adapter, LATER, remove(unreadable.actions)).is_empty());
    assert_eq!(adapter.page().unwrap(), unreadable);
}

#[test]
fn cleanup_releases_navigation_without_replaying_taps_or_old_callbacks() {
    for cleanup_succeeds in [true, false] {
        let first = row("linux", true);
        let next = desktop("b0", "Larch");
        let local = facts(&first, paired(LossRead::WouldLoseWork));
        let mut adapter = start(vec![first.clone(), next.clone()]);
        let (old_prepare, old_attempt, effects) = first_result(&mut adapter, &first, &local);
        let read = expect_cleanup(&effects).read;
        let busy = adapter.page().unwrap();
        assert_eq!(busy.dismissal, Dismissal::Busy);
        let handle = only_row(&busy);
        assert!(at(&mut adapter, LATER, tap(busy.actions, handle, NEXT)).is_empty());
        assert_eq!(adapter.page().unwrap(), busy);

        let answer = if cleanup_succeeds {
            LocalReadResult::Facts(local.clone())
        } else {
            LocalReadResult::Unavailable
        };
        let effects = at(&mut adapter, LATER, Event::CleanupChecked(read, answer));
        if cleanup_succeeds {
            assert!(
                matches!(effects.as_slice(), [Effect::Cleanup(instruction)] if instruction.read == read
                && instruction.reviewed.target == ReviewedTarget::from(&first))
            );
        } else {
            assert!(effects.is_empty());
        }
        let released = adapter.page().unwrap();
        assert_eq!(released.rendered, busy.rendered);
        assert_eq!(released.dismissal, Dismissal::Allowed);
        assert_ne!(released.actions.revision, busy.actions.revision);
        assert!(at(&mut adapter, LATER, tap(busy.actions, handle, NEXT)).is_empty());
        assert_eq!(adapter.page().unwrap(), released);
        navigate(&mut adapter, &released, &next, KEY.registration);
        let loading = adapter.page().unwrap();
        for event in [
            Event::CleanupChecked(read, LocalReadResult::Facts(local)),
            decided(old_attempt, plain_receipt(&first), None),
            prepared(old_prepare, preview(&first, HANDLE)),
        ] {
            assert!(at(&mut adapter, LATER, event).is_empty());
            assert_eq!(adapter.page().unwrap(), loading);
        }
        let effects = at(
            &mut adapter,
            LATER,
            prepared(old_prepare, preview(&first, HANDLE + 2)),
        );
        assert!(
            matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Discard(discard))]
            if discard.origin == old_prepare && discard.slot == HandleSlot::Preparation
                && discard.handle.number() == HANDLE + 2)
        );
        assert_eq!(adapter.page().unwrap(), loading);
    }
}

#[test]
fn the_visit_keeps_exclusions_and_the_selected_mark_but_recomputes_other_marks() {
    let first = row("linux", false);
    let next = desktop("b0", "Orchard");
    let third = desktop("c0", "Larch");
    let mut adapter = start(vec![first.clone(), next.clone()]);
    assert!(
        first_result(&mut adapter, &first, &facts(&first, LocalPairing::None))
            .2
            .is_empty()
    );
    assert!(at(&mut adapter, LATER, registry_at(2, vec![next.clone()])).is_empty());
    let result = adapter.page().unwrap();
    assert_eq!(
        result.rendered.others[0].key_mark.as_deref(),
        Some("b0b0b0b0")
    );
    let prepare = navigate(&mut adapter, &result, &next, KEY.registration);
    let question = adapter.page().unwrap();
    assert!(text(&question.rendered.page.title).contains("Orchard · b0b0b0b0"));
    assert!(
        at(
            &mut adapter,
            LATER,
            registry_at(3, vec![first.clone(), next.clone(), third.clone()])
        )
        .is_empty()
    );
    let local = facts(&next, LocalPairing::None);
    assert!(
        at(
            &mut adapter,
            LATER,
            Event::LocalFactsChanged(prepare.sheet, local.clone())
        )
        .is_empty()
    );
    assert!(
        at(
            &mut adapter,
            LATER,
            prepared(prepare, preview(&next, HANDLE + 1))
        )
        .is_empty()
    );
    let attempt = confirm(&mut adapter, LATER, &local, HANDLE + 1);
    allow(&mut adapter, LATER, attempt, ConfirmGate::BeforePrompt);
    allow(&mut adapter, LATER, attempt, ConfirmGate::BeforeSignature);
    assert!(
        at(
            &mut adapter,
            LATER,
            decided(attempt, plain_receipt(&next), None)
        )
        .is_empty()
    );
    let unmarked = adapter.page().unwrap();
    assert_eq!(unmarked.dismissal, Dismissal::Allowed);
    let old_handle = only_row(&unmarked);
    assert_eq!(unmarked.rendered.others[0].name.as_deref(), Some("Larch"));
    assert_eq!(unmarked.rendered.others[0].key_mark, None);
    assert!(text(&unmarked.rendered.page.title).contains("Orchard · b0b0b0b0"));

    let mut renamed = third;
    renamed.name = "Orchard".into();
    assert!(at(&mut adapter, LATER, registry_at(4, vec![first, renamed])).is_empty());
    let marked = adapter.page().unwrap();
    assert_ne!(only_row(&marked), old_handle);
    assert_eq!(
        marked.rendered.others[0].key_mark.as_deref(),
        Some("c0c0c0c0")
    );
    assert_eq!(marked.rendered.page.title, unmarked.rendered.page.title);
    assert!(
        at(
            &mut adapter,
            LATER,
            tap(marked.actions, old_handle, SheetId(7))
        )
        .is_empty()
    );
    assert_eq!(adapter.page().unwrap(), marked);
}

#[test]
fn a_current_row_tap_still_requires_foreground_non_demo_key_service_and_verified_roster() {
    for ineligible_input in [
        Some(Event::Foreground(false)),
        Some(Event::Demo(true)),
        Some(Event::ApprovalKey(TEMPORARY)),
        Some(Event::ApprovalKey(GONE)),
        Some(Event::Reconnect(SHEET.account)),
        None, // A device-record reply withdraws the offer without ending the result.
    ] {
        let first = row("linux", true);
        let next = desktop("b0", "Larch");
        let mut adapter = start(vec![first.clone(), next]);
        assert!(
            first_result(&mut adapter, &first, &facts(&first, LocalPairing::None))
                .2
                .is_empty()
        );
        let result = adapter.page().unwrap();
        let handle = only_row(&result);
        if let Some(event) = ineligible_input {
            assert!(at(&mut adapter, LATER, event).is_empty());
        } else {
            withdraw_record(&mut adapter, LATER);
        }
        let ineligible = adapter.page().unwrap();
        assert_ne!(ineligible.actions.revision, result.actions.revision);
        assert_eq!(ineligible.rendered.page.title, result.rendered.page.title);
        assert!(at(&mut adapter, LATER, tap(ineligible.actions, handle, NEXT)).is_empty());
        assert_eq!(adapter.page().unwrap(), ineligible);
    }
}

#[test]
fn row_taps_require_the_current_account_and_a_fresh_sheet_and_use_the_current_key() {
    let first = row("linux", true);
    let next = desktop("b0", "Larch");
    let mut adapter = start(vec![first.clone(), next.clone()]);
    assert!(
        first_result(&mut adapter, &first, &facts(&first, LocalPairing::None))
            .2
            .is_empty()
    );
    let previous = adapter.page().unwrap();
    assert!(at(&mut adapter, LATER, Event::ApprovalKey(REPLACED)).is_empty());
    let current = adapter.page().unwrap();
    let handle = only_row(&current);
    let mut wrong_account = current.actions;
    wrong_account.sheet.account = AccountLifetime(SHEET.account.0 + 1);
    for event in [
        tap(previous.actions, handle, NEXT),
        tap(wrong_account, handle, NEXT),
        tap(current.actions, handle, SHEET.id),
    ] {
        assert!(at(&mut adapter, LATER, event).is_empty());
        assert_eq!(adapter.page().unwrap(), current);
    }
    navigate(&mut adapter, &current, &next, REPLACED.registration);
}

#[test]
fn a_row_that_became_a_phone_or_disappeared_cannot_open_from_the_previous_result() {
    let first = row("linux", true);
    let next = desktop("b0", "Larch");
    let mut phone = next.clone();
    phone.platform = RosterPlatform::from_registry("android");
    for rows in [vec![first.clone(), phone], vec![first.clone()]] {
        let mut adapter = start(vec![first.clone(), next.clone()]);
        assert!(
            first_result(&mut adapter, &first, &facts(&first, LocalPairing::None))
                .2
                .is_empty()
        );
        let result = adapter.page().unwrap();
        let handle = only_row(&result);
        assert!(at(&mut adapter, LATER, registry_at(2, rows)).is_empty());
        let current = adapter.page().unwrap();
        assert_eq!(current.rendered.page.title, result.rendered.page.title);
        assert!(current.rendered.others.is_empty());
        assert!(at(&mut adapter, LATER, tap(current.actions, handle, NEXT)).is_empty());
        assert_eq!(adapter.page().unwrap(), current);
    }
}
