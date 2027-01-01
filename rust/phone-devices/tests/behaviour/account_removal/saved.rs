use std::collections::BTreeMap;

use phone_devices::account_removal::*;
use phone_devices::checklist::{ReadState, ReadValue, SaveResult, SaveState};
use phone_devices::{Private, RosterIdentity};
use remove_computer::{Card, KeyList, KeyNames};
use sentences::{Language, text};
use serde_json::{Value, json};

use super::cleanup::expect_cleanup;
use super::consent::{HANDLE, START, at};
use super::inputs::{SHEET, registry_at, row};
use super::outcome::{REPLACED, withdraw_record};
use super::vault_check::{CHECK_ID, FINGERPRINT, home, set_home};
use super::vault_names::{
    Visit, case, commit, expect_save, generic_card, load_empty, named, no_names, read_result,
    receipt_ready, start_read, take_names, visit, visit_on,
};

const EN: Language = Language::English;

fn send(adapter: &mut AccountRemoval, event: Event) -> Vec<Effect> {
    at(adapter, START, event)
}

fn press(adapter: &mut AccountRemoval, actions: DisplayedActions, press: Press) {
    assert!(send(adapter, Event::Tap(Tap::Press(actions, press))).is_empty());
}

fn card_names(page: &Page) -> &KeyNames {
    page.rendered
        .page
        .cards
        .iter()
        .find_map(|card| match card {
            Card::Keys {
                names: Some(names), ..
            } => Some(names),
            _ => None,
        })
        .expect("expected a saved card with names")
}

fn rows(adapter: &AccountRemoval) -> Vec<String> {
    adapter
        .saved_checklist_page(EN)
        .unwrap()
        .display
        .0
        .rows
        .into_iter()
        .map(|row| row.name)
        .collect()
}

fn reply(prefix: &str, count: usize) -> Value {
    json!({"items": (0..count).map(|row| {
        json!({"name": format!("{prefix}-{row:03}"), "domain": "credential", "kind": "account"})
    }).collect::<Vec<_>>()})
}

fn revisit(visit: Visit, offset: u64, whole: bool) -> Visit {
    visit_on(
        visit.adapter,
        Sheet {
            id: SheetId(SHEET.id.0 + offset),
            ..SHEET
        },
        &row("linux", true),
        whole,
        false,
        HANDLE + offset,
    )
}

fn read_names(visit: &mut Visit, finished: bool) -> (VaultNamesScope, VaultNamesTicket) {
    visit.check(true);
    let decision = visit.hand_off();
    assert!(visit.settle(START, decision, finished).is_empty());
    let scope = visit.scope(decision);
    (scope, take_names(&mut visit.adapter, START, scope))
}

#[test]
fn named_card_uses_shared_summary_only_after_its_own_list_is_saved() {
    for (count, shown, more) in [
        (1, 1, None),
        (4, 4, None),
        (5, 3, Some("2 more")),
        (200, 3, Some("197 more")),
    ] {
        let (mut visit, scope) = receipt_ready();
        load_empty(&mut visit.adapter);
        let ticket = take_names(&mut visit.adapter, START, scope);
        let generic = generic_card(&mut visit.adapter);
        let save = expect_save(send(&mut visit.adapter, named(ticket, reply("new", count))));
        assert_eq!(generic_card(&mut visit.adapter), generic);
        press(&mut visit.adapter, generic.actions, Press::OpenChecklist);
        assert!(visit.adapter.saved_checklist_page(EN).is_none());
        assert!(visit.adapter.saved_checklist_reminders(EN).is_empty());
        assert!(commit(&mut visit.adapter, &save).is_empty());
        let page = visit.adapter.page().unwrap();
        let names = card_names(&page);
        assert!(page.open_checklist);
        assert_ne!(page.actions, generic.actions);
        assert_eq!(
            names
                .rows
                .iter()
                .map(|row| row.name.clone())
                .collect::<Vec<_>>(),
            (0..shown)
                .map(|i| format!("new-{i:03}"))
                .collect::<Vec<_>>()
        );
        assert_eq!(names.more.as_ref().map(text).as_deref(), more);
        assert_eq!(
            text(&names.incomplete),
            "This list may be incomplete. Check your other computers, too."
        );
        assert_eq!(text(&names.open), "Open the list");
        press(&mut visit.adapter, generic.actions, Press::OpenChecklist);
        press(&mut visit.adapter, generic.actions, Press::Done);
        assert_eq!(visit.adapter.page(), Some(page.clone()));
        assert!(visit.adapter.saved_checklist_page(EN).is_none());
        press(&mut visit.adapter, page.actions, Press::OpenChecklist);
        assert!(visit.adapter.page().is_none());
        assert_eq!(rows(&visit.adapter).len(), count);
        assert!(
            visit
                .adapter
                .saved_checklist_page(EN)
                .unwrap()
                .edits
                .is_some()
        );
        no_names(&mut visit.adapter, START, scope);
    }
}

#[test]
fn delayed_and_failed_storage_keep_new_names_private_then_open_the_renewed_list() {
    let (mut visit, scope) = receipt_ready();
    let first_read = start_read(&mut visit.adapter);
    let ticket = take_names(&mut visit.adapter, START, scope);
    let generic = generic_card(&mut visit.adapter);
    assert!(send(&mut visit.adapter, named(ticket, reply("fresh-B", 5))).is_empty());
    assert_eq!(generic_card(&mut visit.adapter), generic);
    assert!(
        send(
            &mut visit.adapter,
            read_result(first_read, ReadValue::Failed)
        )
        .is_empty()
    );
    assert_eq!(
        visit.adapter.checklist_read_state(),
        Some(ReadState::Failed)
    );
    press(&mut visit.adapter, generic.actions, Press::OpenChecklist);
    assert!(visit.adapter.saved_checklist_page(EN).is_none());

    let next_read = start_read(&mut visit.adapter);
    let old = KeyList::new("Orchard", &reply("old-A", 1)).unwrap();
    let stored = serde_json::to_vec(&BTreeMap::from([("a0".repeat(32), old.clone())])).unwrap();
    let save = expect_save(send(
        &mut visit.adapter,
        read_result(next_read, ReadValue::Stored(Private(stored))),
    ));
    let reminder = visit.adapter.saved_checklist_reminders(EN).pop().unwrap();
    assert_eq!(reminder.display.0, old.left(EN).unwrap());
    assert!(send(&mut visit.adapter, Event::OpenSavedChecklist(reminder.open)).is_empty());
    assert_eq!(rows(&visit.adapter), ["old-A-000"]);
    let older_page = visit.adapter.saved_checklist_page(EN).unwrap();
    assert!(older_page.edits.is_none());
    assert!(
        send(
            &mut visit.adapter,
            Event::CloseSavedChecklist(older_page.close.unwrap())
        )
        .is_empty()
    );
    assert!(visit.adapter.saved_checklist_page(EN).is_none());
    press(&mut visit.adapter, generic.actions, Press::OpenChecklist);
    assert_eq!(generic_card(&mut visit.adapter), generic);
    assert!(visit.adapter.saved_checklist_page(EN).is_none());
    assert!(
        send(
            &mut visit.adapter,
            Event::ChecklistSaved(save.ticket, SaveResult::Failed)
        )
        .is_empty()
    );
    assert_eq!(
        visit.adapter.checklist_save_state(),
        Some(SaveState::Failed)
    );
    assert_eq!(
        visit.adapter.saved_checklist_reminders(EN)[0].display.0,
        old.left(EN).unwrap()
    );
    press(&mut visit.adapter, generic.actions, Press::OpenChecklist);
    assert!(visit.adapter.saved_checklist_page(EN).is_none());
    assert_eq!(generic_card(&mut visit.adapter), generic);

    let retry = expect_save(send(
        &mut visit.adapter,
        Event::RetryChecklistSave(SHEET.account),
    ));
    assert_ne!(retry.ticket, save.ticket);
    assert_eq!(retry.bytes, save.bytes);
    assert!(commit(&mut visit.adapter, &retry).is_empty());
    let saved = visit.adapter.page().unwrap();
    assert_eq!(
        card_names(&saved)
            .rows
            .iter()
            .map(|row| row.name.as_str())
            .collect::<Vec<_>>(),
        ["fresh-B-000", "fresh-B-001", "fresh-B-002"]
    );
    assert_eq!(
        card_names(&saved).more.as_ref().map(text).as_deref(),
        Some("2 more")
    );
    press(&mut visit.adapter, generic.actions, Press::OpenChecklist);
    assert!(visit.adapter.saved_checklist_page(EN).is_none());
    press(&mut visit.adapter, saved.actions, Press::OpenChecklist);
    assert_eq!(
        rows(&visit.adapter),
        [
            "fresh-B-000",
            "fresh-B-001",
            "fresh-B-002",
            "fresh-B-003",
            "fresh-B-004",
            "old-A-000"
        ]
    );
    assert!(send(&mut visit.adapter, named(ticket, case("names"))).is_empty());
    no_names(&mut visit.adapter, START, scope);
}

#[test]
fn saved_open_respects_cleanup_in_both_orders_without_needing_a_current_offer() {
    for names_first in [false, true] {
        let mut visit = visit(true, true, "Orchard");
        load_empty(&mut visit.adapter);
        visit.check(true);
        let decision = visit.hand_off();
        let effects = visit.settle(START, decision, names_first);
        let check = expect_cleanup(&effects);
        let scope = visit.scope(decision);
        let generic_busy = generic_card(&mut visit.adapter);
        assert_eq!(generic_busy.dismissal, Dismissal::Busy);
        press(
            &mut visit.adapter,
            generic_busy.actions,
            Press::OpenChecklist,
        );
        let ticket = take_names(&mut visit.adapter, START, scope);
        let save_names = |adapter: &mut AccountRemoval| {
            let save = expect_save(send(adapter, named(ticket, reply("cleanup", 5))));
            generic_card(adapter);
            assert!(commit(adapter, &save).is_empty());
        };

        let busy_named = if names_first {
            save_names(&mut visit.adapter);
            let page = visit.adapter.page().unwrap();
            assert_eq!(card_names(&page).rows.len(), 3);
            assert!(!page.open_checklist);
            assert_eq!(page.dismissal, Dismissal::Busy);
            press(&mut visit.adapter, page.actions, Press::OpenChecklist);
            assert!(visit.adapter.saved_checklist_page(EN).is_none());
            Some(page.actions)
        } else {
            None
        };
        let effects = send(
            &mut visit.adapter,
            Event::CleanupChecked(check.read, LocalReadResult::Facts(visit.local.clone())),
        );
        assert!(
            matches!(effects.as_slice(), [Effect::Cleanup(cleanup)] if cleanup.read == check.read && cleanup.reviewed == check.reviewed)
        );
        assert!(
            send(
                &mut visit.adapter,
                Event::CleanupChecked(check.read, LocalReadResult::Facts(visit.local.clone()))
            )
            .is_empty()
        );
        if !names_first {
            let idle = generic_card(&mut visit.adapter);
            assert_eq!(idle.dismissal, Dismissal::Allowed);
            press(&mut visit.adapter, idle.actions, Press::OpenChecklist);
            save_names(&mut visit.adapter);
            press(&mut visit.adapter, idle.actions, Press::OpenChecklist);
        }
        press(
            &mut visit.adapter,
            generic_busy.actions,
            Press::OpenChecklist,
        );
        if let Some(busy) = busy_named {
            press(&mut visit.adapter, busy, Press::OpenChecklist);
        }
        assert!(visit.adapter.saved_checklist_page(EN).is_none());
        assert!(send(&mut visit.adapter, Event::ApprovalKey(REPLACED)).is_empty());
        assert!(send(&mut visit.adapter, Event::Reconnect(SHEET.account)).is_empty());
        withdraw_record(&mut visit.adapter, START);
        let page = visit.adapter.page().unwrap();
        assert!(page.open_checklist);
        press(&mut visit.adapter, page.actions, Press::OpenChecklist);
        assert!(visit.adapter.page().is_none());
        assert_eq!(rows(&visit.adapter).len(), 5);
        no_names(&mut visit.adapter, START, scope);
        assert!(send(&mut visit.adapter, named(ticket, case("names"))).is_empty());
    }
}

#[test]
fn late_first_save_cannot_name_the_next_removal_of_the_same_computer() {
    let (mut first, first_scope) = receipt_ready();
    load_empty(&mut first.adapter);
    let first_ticket = take_names(&mut first.adapter, START, first_scope);
    let first_save = expect_save(send(
        &mut first.adapter,
        named(first_ticket, reply("old-A", 1)),
    ));
    let first_page = generic_card(&mut first.adapter);
    assert_eq!(first_page.dismissal, Dismissal::Allowed);
    press(&mut first.adapter, first_page.actions, Press::Done);
    assert!(first.adapter.page().is_none());

    let mut second = revisit(first, 1, true);
    let (scope, second_ticket) = read_names(&mut second, false);
    assert!(send(&mut second.adapter, named(first_ticket, reply("late", 1))).is_empty());
    assert!(
        send(
            &mut second.adapter,
            named(second_ticket, reply("fresh-B", 5))
        )
        .is_empty()
    );
    let generic = generic_card(&mut second.adapter);
    press(
        &mut second.adapter,
        first_page.actions,
        Press::OpenChecklist,
    );
    assert_eq!(second.adapter.page(), Some(generic.clone()));
    let second_save = expect_save(commit(&mut second.adapter, &first_save));
    let old = KeyList::new("Orchard", &reply("old-A", 1)).unwrap();
    assert_eq!(
        second.adapter.saved_checklist_reminders(EN)[0].display.0,
        old.left(EN).unwrap()
    );
    assert_eq!(generic_card(&mut second.adapter), generic);
    press(&mut second.adapter, generic.actions, Press::OpenChecklist);
    assert!(second.adapter.saved_checklist_page(EN).is_none());
    assert!(
        send(
            &mut second.adapter,
            Event::ChecklistSaved(first_save.ticket, SaveResult::Committed)
        )
        .is_empty()
    );
    assert_eq!(generic_card(&mut second.adapter), generic);
    assert!(commit(&mut second.adapter, &second_save).is_empty());
    let named_page = second.adapter.page().unwrap();
    assert_eq!(card_names(&named_page).rows[0].name, "fresh-B-000");
    assert!(named_page.open_checklist);
    press(&mut second.adapter, generic.actions, Press::OpenChecklist);
    assert!(second.adapter.saved_checklist_page(EN).is_none());
    press(
        &mut second.adapter,
        named_page.actions,
        Press::OpenChecklist,
    );
    assert_eq!(
        rows(&second.adapter),
        [
            "fresh-B-000",
            "fresh-B-001",
            "fresh-B-002",
            "fresh-B-003",
            "fresh-B-004",
            "old-A-000"
        ]
    );
    no_names(&mut second.adapter, START, scope);

    let mut third = revisit(second, 2, true);
    let (scope, empty_ticket) = read_names(&mut third, true);
    assert!(send(&mut third.adapter, named(empty_ticket, case("empty"))).is_empty());
    let empty = generic_card(&mut third.adapter);
    no_names(&mut third.adapter, START, scope);
    press(&mut third.adapter, empty.actions, Press::Done);
    let mut entry = revisit(third, 3, false);
    let decision = entry.hand_off();
    assert!(entry.settle(START, decision, true).is_empty());
    let scope = entry.scope(decision);
    no_names(&mut entry.adapter, START, scope);
    generic_card(&mut entry.adapter);
    assert_eq!(rows(&entry.adapter).len(), 6);
    assert_eq!(entry.adapter.saved_checklist_reminders(EN).len(), 1);
    assert_eq!(entry.adapter.checklist_save_state(), Some(SaveState::Idle));
}

#[test]
fn accepted_names_survive_disruption_and_dismissal_but_never_sign_out() {
    for sign_out in [false, true] {
        let (mut visit, scope) = receipt_ready();
        load_empty(&mut visit.adapter);
        let ticket = take_names(&mut visit.adapter, START, scope);
        let save = expect_save(send(&mut visit.adapter, named(ticket, reply("kept", 1))));
        assert!(
            send(
                &mut visit.adapter,
                Event::ChecklistSaved(save.ticket, SaveResult::Failed)
            )
            .is_empty()
        );
        for home_update in [
            None,
            Some(ChecklistHome {
                vault: VaultHome {
                    pairing: PairingGeneration(90),
                    ..home().vault
                },
                ..home()
            }),
            Some(ChecklistHome {
                vault: VaultHome {
                    session: VaultSession(90),
                    ..home().vault
                },
                ..home()
            }),
            Some(home()),
        ] {
            set_home(&mut visit.adapter, START, scope.preparation, home_update);
        }
        for event in [
            Event::Foreground(false),
            Event::Foreground(true),
            Event::Demo(true),
            Event::Demo(false),
        ] {
            assert!(send(&mut visit.adapter, event).is_empty());
        }
        let page = generic_card(&mut visit.adapter);
        assert!(
            send(
                &mut visit.adapter,
                Event::Tap(Tap::Dismiss(page.actions.sheet))
            )
            .is_empty()
        );
        assert!(visit.adapter.page().is_none());
        no_names(&mut visit.adapter, START, scope);
        assert!(send(&mut visit.adapter, named(ticket, case("names"))).is_empty());
        let retry = expect_save(send(
            &mut visit.adapter,
            Event::RetryChecklistSave(SHEET.account),
        ));
        assert_ne!(retry.ticket, save.ticket);
        assert_eq!(retry.bytes, save.bytes);
        if sign_out {
            assert!(send(&mut visit.adapter, Event::AccountChanged(None)).is_empty());
            let mut account = visit.local.account.clone();
            account.lifetime = AccountLifetime(SHEET.account.0 + 1);
            assert!(send(&mut visit.adapter, Event::AccountChanged(Some(account))).is_empty());
            assert!(!visit.adapter.is_current_checklist_save(retry.ticket));
            assert!(
                send(
                    &mut visit.adapter,
                    Event::ChecklistSaved(retry.ticket, SaveResult::Committed)
                )
                .is_empty()
            );
            assert!(send(&mut visit.adapter, Event::RetryChecklistSave(SHEET.account)).is_empty());
            assert!(visit.adapter.saved_checklist_reminders(EN).is_empty());
        } else {
            assert!(commit(&mut visit.adapter, &retry).is_empty());
            assert_eq!(visit.adapter.saved_checklist_reminders(EN).len(), 1);
        }
        assert!(visit.adapter.saved_checklist_page(EN).is_none());
        assert!(visit.adapter.page().is_none());
    }
}

#[test]
fn other_connections_does_not_wait_for_a_checklist_save() {
    let mut visit = visit(true, false, "Orchard");
    load_empty(&mut visit.adapter);
    let mut other = row("linux", false);
    other.identity =
        RosterIdentity::new(&"c0".repeat(32), &"e1".repeat(32), "second-enrollment").unwrap();
    assert!(
        send(
            &mut visit.adapter,
            registry_at(2, vec![row("linux", true), other.clone()])
        )
        .is_empty()
    );
    let (scope, names) = read_names(&mut visit, true);
    let save = expect_save(send(
        &mut visit.adapter,
        named(names, reply("first-visit", 1)),
    ));
    assert_eq!(
        generic_card(&mut visit.adapter).dismissal,
        Dismissal::Allowed
    );
    let next = super::scope::next_sheet(&mut visit.adapter, &other, 7);
    let page = visit.adapter.page().unwrap();
    assert_eq!(page.actions.sheet, next.sheet);
    assert!(commit(&mut visit.adapter, &save).is_empty());
    assert_eq!(visit.adapter.page(), Some(page));
    assert_eq!(visit.adapter.saved_checklist_reminders(EN).len(), 1);
    assert!(send(&mut visit.adapter, named(names, case("names"))).is_empty());
    no_names(&mut visit.adapter, START, scope);
}

#[test]
fn demo_hides_the_real_card_page_and_reminders_and_retires_their_actions() {
    let (mut visit, scope) = receipt_ready();
    load_empty(&mut visit.adapter);
    let ticket = take_names(&mut visit.adapter, START, scope);
    let save = expect_save(send(
        &mut visit.adapter,
        named(ticket, reply("real-account", 5)),
    ));
    assert!(commit(&mut visit.adapter, &save).is_empty());
    let card = visit.adapter.page().unwrap();
    let reminder = visit.adapter.saved_checklist_reminders(EN).pop().unwrap();
    assert!(
        send(
            &mut visit.adapter,
            Event::OpenSavedChecklist(reminder.open.clone())
        )
        .is_empty()
    );
    let editable = visit.adapter.saved_checklist_page(EN).unwrap();
    let row = editable.edits.unwrap().rows[0].clone();
    let edit = expect_save(send(
        &mut visit.adapter,
        Event::EditSavedChecklist(row.clone()),
    ));
    let old_close = visit
        .adapter
        .saved_checklist_page(EN)
        .unwrap()
        .close
        .unwrap();
    let old_reminder = visit.adapter.saved_checklist_reminders(EN).pop().unwrap();

    assert!(send(&mut visit.adapter, Event::Demo(true)).is_empty());
    let demo = generic_card(&mut visit.adapter);
    assert!(visit.adapter.saved_checklist_page(EN).is_none());
    assert!(visit.adapter.saved_checklist_reminders(EN).is_empty());
    press(&mut visit.adapter, demo.actions, Press::OpenChecklist);
    press(&mut visit.adapter, card.actions, Press::OpenChecklist);
    for event in [
        Event::OpenSavedChecklist(old_reminder.open.clone()),
        Event::EditSavedChecklist(row.clone()),
        Event::CloseSavedChecklist(old_close.clone()),
    ] {
        assert!(send(&mut visit.adapter, event).is_empty());
    }
    assert!(visit.adapter.is_current_checklist_save(edit.ticket));
    assert!(send(&mut visit.adapter, Event::Demo(false)).is_empty());
    let restored = visit.adapter.page().unwrap();
    assert!(restored.open_checklist);
    assert_eq!(card_names(&restored), card_names(&card));
    assert_ne!(restored.actions, card.actions);
    assert_ne!(restored.actions, demo.actions);
    assert_eq!(rows(&visit.adapter).len(), 5);
    assert!(
        visit
            .adapter
            .saved_checklist_page(EN)
            .unwrap()
            .edits
            .is_none()
    );
    let reminder = visit.adapter.saved_checklist_reminders(EN).pop().unwrap();
    assert_ne!(reminder.open, old_reminder.open);
    assert_eq!(reminder.display, old_reminder.display);
    assert!(commit(&mut visit.adapter, &edit).is_empty());
    for event in [
        Event::OpenSavedChecklist(old_reminder.open),
        Event::CloseSavedChecklist(old_close),
        Event::EditSavedChecklist(row.clone()),
    ] {
        assert!(send(&mut visit.adapter, event).is_empty());
    }
    let now = visit.adapter.saved_checklist_page(EN).unwrap();
    assert!(now.display.0.rows[0].changed);
    assert_ne!(now.edits.unwrap().rows[0], row);
    assert_eq!(visit.adapter.checklist_save_state(), Some(SaveState::Idle));
    press(&mut visit.adapter, card.actions, Press::OpenChecklist);
    assert_eq!(visit.adapter.page(), Some(restored.clone()));
    press(&mut visit.adapter, restored.actions, Press::OpenChecklist);
    assert!(visit.adapter.page().is_none());
    assert_eq!(rows(&visit.adapter).len(), 5);
    no_names(&mut visit.adapter, START, scope);
}

#[test]
fn private_markers_are_absent_from_checklist_boundary_debug() {
    use phone_devices::checklist::{ChecklistCollection, ConfirmOutcome, ConfirmedList};

    const KEY_NAME: &str = "fixture-private-key-name";
    const DEVICE_KEY: &str = "b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0";
    let mut visit = visit(true, false, "Orchard");
    let check = visit.check(true);
    let decision = visit.hand_off();
    assert!(visit.settle(START, decision, true).is_empty());
    let scope = visit.scope(decision);
    let names = take_names(&mut visit.adapter, START, scope);
    let read = start_read(&mut visit.adapter);
    let answer = reply(KEY_NAME, 1);
    let list = KeyList::new("Orchard", &answer).unwrap();
    let data = serde_json::to_vec(&BTreeMap::from([("a0".repeat(32), list.clone())])).unwrap();
    let read_event = read_result(read, ReadValue::Stored(Private(data.clone())));
    let mut debug = vec![
        format!(
            "{:?}",
            Event::ChecklistHomeChanged {
                preparation: scope.preparation,
                home: Some(home())
            }
        ),
        format!(
            "{:?}",
            Event::ChecklistCheckNow {
                preparation: scope.preparation,
                home: home()
            }
        ),
        format!(
            "{:?}",
            Event::ChecklistChecked(
                check,
                VaultCheckResult::Reply(Private(json!({"check_id": CHECK_ID})))
            )
        ),
        format!(
            "{:?}",
            Event::ChecklistNamesNow {
                scope,
                home: home().vault
            }
        ),
        format!("{scope:?}"),
        format!("{:?}", named(names, answer.clone())),
        format!("{read_event:?}"),
    ];
    assert!(send(&mut visit.adapter, read_event).is_empty());
    let effects = send(&mut visit.adapter, named(names, answer));
    debug.push(format!("{effects:?}"));
    let save = expect_save(effects);
    debug.push(format!("{save:?}"));
    assert_eq!(save.bytes.0.as_deref(), Some(data.as_slice()));
    assert!(commit(&mut visit.adapter, &save).is_empty());
    let page = visit.adapter.page().unwrap();
    assert!(card_names(&page).rows[0].name.contains(KEY_NAME));
    let open = Event::Tap(Tap::Press(page.actions, Press::OpenChecklist));
    debug.extend([
        format!("{page:?}"),
        format!("{:?}", page.rendered),
        format!("{open:?}"),
        format!("{:?}", visit.adapter),
    ]);
    assert!(send(&mut visit.adapter, open).is_empty());
    let reminders = visit.adapter.saved_checklist_reminders(EN);
    let opened = visit.adapter.saved_checklist_page(EN).unwrap();
    debug.extend([
        format!("{reminders:?}"),
        format!("{opened:?}"),
        format!("{:?}", Event::OpenSavedChecklist(reminders[0].open.clone())),
        format!("{:?}", Event::CloseSavedChecklist(opened.close.unwrap())),
        format!(
            "{:?}",
            Event::EditSavedChecklist(opened.edits.unwrap().delete)
        ),
    ]);

    let mut collection = ChecklistCollection::default();
    collection.set_account(Some(visit.local.account));
    let read = collection.begin_read().unwrap();
    debug.push(format!("{read:?}"));
    let Event::ChecklistRead(read_event) = read_result(read, ReadValue::Empty) else {
        unreachable!()
    };
    collection.finish_read(read_event);
    let confirmed = ConfirmedList {
        confirmation: decision,
        device_id: Private("a0".repeat(32)),
        list: Private(list),
    };
    debug.push(format!("{confirmed:?}"));
    let ConfirmOutcome::Accepted(Some(save)) = collection.accept_confirmed(confirmed) else {
        panic!("expected a save")
    };
    collection.finish_save(save.ticket, SaveResult::Committed);
    debug.push(format!(
        "{:?}",
        collection.confirmed_card(decision).unwrap()
    ));
    debug.push(format!("{collection:?}"));

    let byte_dump = format!("{data:?}");
    for formatted in debug {
        for marker in [KEY_NAME, CHECK_ID, FINGERPRINT, DEVICE_KEY, &byte_dump] {
            assert!(
                !formatted.contains(marker),
                "checklist Debug exposed a private marker"
            );
        }
    }
}
