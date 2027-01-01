use phone_devices::account_removal::*;
use phone_devices::{RosterDevice, RosterIdentity};
use remove_computer::{Entry, Refusal, Roster};

use super::consent::{HANDLE, LIMIT, START, at};
use super::gates::{allow, confirm, decided};
use super::inputs::{
    KEY, SHEET, eligible, expect_prepare, facts, fresh_sheet, prepared, preview, registry_at, row,
};
use super::outcome::receipt;

fn assert_scope<'a>(
    effects: &'a [Effect],
    preparation: Correlation,
    row: &RosterDevice,
    entries: &[Entry],
    excluded: &[Entry],
) -> &'a ChecklistScope {
    let [Effect::ChecklistScope(scope)] = effects else {
        panic!("expected one checked preview scope, got {effects:?}");
    };
    assert_eq!(scope.preparation, preparation);
    assert_eq!(scope.target, ReviewedTarget::from(row));
    assert_eq!(scope.entries.0, entries);
    assert_eq!(scope.excluded.0, excluded);
    scope
}

pub(super) fn assert_initial_scope(
    effects: &[Effect],
    preparation: Correlation,
    row: &RosterDevice,
    entries: Option<&[Entry]>,
) {
    if let Some(entries) = entries {
        assert_scope(effects, preparation, row, entries, &[]);
    } else {
        assert!(effects.is_empty(), "entry-only preview emitted {effects:?}");
    }
}

fn entry(roster: Roster, id: impl Into<String>) -> Entry {
    Entry {
        roster,
        id: id.into(),
    }
}

fn whole(row: &RosterDevice, handle: u64) -> CheckedPreview {
    let mut checked = preview(row, handle);
    checked.value.0.whole = true;
    checked
}

fn finish(adapter: &mut AccountRemoval, local: &LocalFacts, handle: u64, result: DecisionResult) {
    let decision = confirm(adapter, START, local, handle);
    allow(adapter, START, decision, ConfirmGate::BeforePrompt);
    allow(adapter, START, decision, ConfirmGate::BeforeSignature);
    assert!(at(adapter, START, decided(decision, result, None)).is_empty());
}

fn assert_discard(effects: &[Effect], preparation: Correlation, handle: u64) {
    assert!(
        matches!(effects, [Effect::Driver(DriverRequest::Discard(d))]
        if d.origin == preparation && d.slot == HandleSlot::Preparation && d.handle.number() == handle),
        "expected one preparation discard, got {effects:?}"
    );
}

#[test]
fn checklist_scope_is_issued_once_for_the_current_unexpired_whole_preview() {
    let mut row = row("linux", true);
    row.name = "Private target marker".into();
    let mut adapter = eligible(&row);
    let local = facts(&row, LocalPairing::None);
    let sheet = fresh_sheet(123_456);
    let preparation = expect_prepare(&mut adapter, sheet, &row, local);
    let checked = |handle| {
        let mut checked = whole(&row, handle);
        checked
            .value
            .0
            .entries
            .push(entry(Roster::Keys, "private-entry-marker"));
        checked
    };

    let stale = Correlation {
        sheet: SHEET,
        ..preparation
    };
    let effects = at(&mut adapter, START, prepared(stale, checked(71)));
    assert_discard(&effects, stale, 71);
    let effects = at(
        &mut adapter,
        LIMIT - 1,
        prepared(preparation, checked(HANDLE)),
    );
    let scope = assert_scope(
        &effects,
        preparation,
        &row,
        &checked(HANDLE).value.0.entries,
        &[],
    );
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);

    for debug in [
        format!("{scope:?}"),
        format!("{effects:?}"),
        format!("{adapter:?}"),
    ] {
        for marker in [
            "Private target marker",
            "private-entry-marker",
            "fixture-account",
            row.identity.x25519_pubkey_hex(),
            row.identity.ed25519_pubkey_hex(),
            row.identity.enrollment_id(),
            "123456",
        ] {
            assert!(!debug.contains(marker), "{debug}");
        }
    }

    assert!(
        at(
            &mut adapter,
            LIMIT - 1,
            prepared(preparation, checked(HANDLE))
        )
        .is_empty()
    );
    let effects = at(&mut adapter, LIMIT - 1, prepared(preparation, checked(72)));
    assert_discard(&effects, preparation, 72);
}

#[test]
fn checklist_scope_is_absent_for_entry_only_refused_invalid_or_expired_previews() {
    #[derive(Debug)]
    enum Case {
        EntryOnly,
        Refused,
        WrongFirstRoster,
        WrongOwner,
        StaleRoster,
        Expired,
    }
    let row = row("linux", true);
    for case in [
        Case::EntryOnly,
        Case::Refused,
        Case::WrongFirstRoster,
        Case::WrongOwner,
        Case::StaleRoster,
        Case::Expired,
    ] {
        let mut adapter = eligible(&row);
        let preparation =
            expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
        let mut checked = whole(&row, HANDLE);
        let result = match case {
            Case::EntryOnly => {
                checked.value.0.whole = false;
                PrepareResult::Preview(checked)
            }
            Case::Refused => PrepareResult::Refused(Refusal::Other),
            Case::WrongFirstRoster => {
                checked.value.0.entries[0].roster = Roster::Keys;
                PrepareResult::Preview(checked)
            }
            Case::WrongOwner => {
                checked.target.owner.0 = "wrong-owner".into();
                PrepareResult::Preview(checked)
            }
            Case::StaleRoster | Case::Expired => PrepareResult::Preview(checked),
        };
        if matches!(case, Case::StaleRoster) {
            assert!(at(&mut adapter, START, Event::Reconnect(SHEET.account)).is_empty());
        }
        let now = if matches!(case, Case::Expired) {
            LIMIT
        } else {
            START
        };
        let effects = at(
            &mut adapter,
            now,
            Event::Prepared(PrepareEnd {
                correlation: preparation,
                result,
            }),
        );
        match case {
            Case::WrongFirstRoster | Case::WrongOwner | Case::Expired => {
                assert_discard(&effects, preparation, HANDLE);
            }
            _ => assert!(effects.is_empty(), "case {case:?} emitted {effects:?}"),
        }
    }
}

#[test]
fn checklist_scope_rejects_bad_secondary_device_entries_without_changing_removal() {
    let row = row("linux", true);
    let other = "bb".repeat(32);
    for invalid_id in [
        "b".repeat(63),
        "BB".repeat(32),
        other.clone(),
        row.identity.x25519_pubkey_hex().into(),
    ] {
        let mut adapter = eligible(&row);
        let local = facts(&row, LocalPairing::None);
        let preparation = expect_prepare(&mut adapter, SHEET, &row, local.clone());
        let mut checked = whole(&row, HANDLE);
        checked.value.0.entries.extend([
            entry(Roster::Devices, &other),
            entry(Roster::Devices, invalid_id),
        ]);
        let result = receipt(&checked, true);
        assert!(at(&mut adapter, START, prepared(preparation, checked)).is_empty());
        assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
        finish(&mut adapter, &local, HANDLE, result);
        assert!(
            adapter
                .page()
                .unwrap()
                .rendered
                .page
                .cards
                .iter()
                .any(|card| matches!(card, remove_computer::Card::Keys { names: None, .. }))
        );
    }
}

fn desktop(key_pair: &str, name: &str) -> RosterDevice {
    let mut device = row("linux", false);
    device.identity = RosterIdentity::new(
        &key_pair.repeat(32),
        &format!("e{key_pair}0").repeat(16),
        &format!("enrollment-{key_pair}"),
    )
    .unwrap();
    device.name = name.to_owned();
    device
}

fn device_entry(row: &RosterDevice) -> Entry {
    entry(Roster::Devices, row.identity.x25519_pubkey_hex())
}

pub(super) fn next_sheet(adapter: &mut AccountRemoval, row: &RosterDevice, id: u64) -> Correlation {
    let page = adapter.page().unwrap();
    let target = page
        .rendered
        .others
        .iter()
        .find(|other| other.name.as_ref() == Some(&row.name))
        .unwrap();
    let sheet = fresh_sheet(id);
    let effects = at(
        adapter,
        START,
        Event::Tap(Tap::Press(
            page.actions,
            Press::OtherConnection {
                row_handle: target.handle,
                next_sheet: sheet.id,
            },
        )),
    );
    let [
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            registration,
            target,
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one Prepare, got {effects:?}");
    };
    assert_eq!(correlation.sheet, sheet);
    assert_eq!(*registration, KEY.registration);
    assert_eq!(*target, ReviewedTarget::from(row));
    assert!(
        at(
            adapter,
            START,
            Event::LocalFactsChanged(sheet, facts(row, LocalPairing::None))
        )
        .is_empty()
    );
    *correlation
}

#[test]
fn checklist_scope_keeps_ordered_exclusions_of_both_rosters_across_confirmed_receipts() {
    let first = row("linux", true);
    let second = desktop("b0", "Desk");
    let third = desktop("c0", "Spare");
    let with_first = desktop("d0", "Sidecar");
    let with_second = desktop("e0", "Studio");
    let mut adapter = eligible(&first);
    assert!(
        at(
            &mut adapter,
            START,
            registry_at(
                2,
                vec![
                    first.clone(),
                    second.clone(),
                    third.clone(),
                    with_first.clone(),
                    with_second.clone()
                ]
            )
        )
        .is_empty()
    );
    let first_local = facts(&first, LocalPairing::None);
    let preparation = expect_prepare(&mut adapter, SHEET, &first, first_local.clone());
    let mut checked = whole(&first, HANDLE);
    checked.value.0.entries.extend([
        entry(Roster::Keys, second.identity.x25519_pubkey_hex()),
        device_entry(&with_first),
        entry(Roster::Keys, with_first.identity.x25519_pubkey_hex()),
    ]);
    let mut excluded = checked.value.0.entries.clone();
    let result = receipt(&checked, false);
    let effects = at(&mut adapter, START, prepared(preparation, checked));
    assert_scope(&effects, preparation, &first, &excluded, &[]);
    finish(&mut adapter, &first_local, HANDLE, result);
    let page = adapter.page().unwrap();
    assert_eq!(page.rendered.others.len(), 3);
    assert_eq!(page, adapter.page().unwrap());

    // The second device's id was excluded in Keys, not in Devices.
    let preparation = next_sheet(&mut adapter, &second, 5);
    let mut checked = preview(&second, HANDLE + 1);
    checked.value.0.entries.extend([
        device_entry(&with_second),
        entry(Roster::Keys, "excluded-from-second-receipt"),
    ]);
    excluded.extend(checked.value.0.entries.clone());
    let result = receipt(&checked, true);
    assert!(at(&mut adapter, START, prepared(preparation, checked)).is_empty());
    finish(
        &mut adapter,
        &facts(&second, LocalPairing::None),
        HANDLE + 1,
        result,
    );
    let page = adapter.page().unwrap();
    assert_eq!(page.rendered.others.len(), 1);
    assert_eq!(page.rendered.others[0].name.as_deref(), Some("Spare"));

    let preparation = next_sheet(&mut adapter, &third, 6);
    let mut checked = whole(&third, HANDLE + 2);
    checked
        .value
        .0
        .entries
        .push(entry(Roster::Keys, "third-preview"));
    let entries = checked.value.0.entries.clone();
    let effects = at(&mut adapter, START, prepared(preparation, checked));
    let scope = assert_scope(&effects, preparation, &third, &entries, &excluded);
    assert!(!format!("{scope:?}").contains("excluded-from-second-receipt"));
}
