use std::collections::BTreeMap;

use phone_devices::{
    Private,
    account_removal::{Account, AccountLifetime, Correlation, OperationId, Sheet, SheetId},
    checklist::{
        ChecklistCollection, CloseOutcome, CloseSaved, ConfirmOutcome, ConfirmedList, EditSaved,
        OpenOutcome, ReadOutcome, ReadReply, ReadValue, SaveOutcome, SaveRequest, SaveResult,
        SaveState, SavedEdits, SavedPage,
    },
};
use remove_computer::KeyList;
use sentences::Language;
use serde_json::json;

const OWNER: &str = "fixture-account-marker";
const COMPUTER: &str = "fixture-computer-marker";
const NAME: &str = "fixture-same-name-marker";
const EN: Language = Language::English;

fn id(digit: char) -> String {
    digit.to_string().repeat(64)
}

fn sign_in(collection: &mut ChecklistCollection, lifetime: u64) {
    collection.set_account(Some(Account {
        lifetime: AccountLifetime(lifetime),
        id: Private(OWNER.into()),
    }));
}

fn load(collection: &mut ChecklistCollection, lists: impl IntoIterator<Item = (String, KeyList)>) {
    let lists: BTreeMap<_, _> = lists.into_iter().collect();
    let ticket = collection.begin_read().unwrap().ticket;
    let value = if lists.is_empty() {
        ReadValue::Empty
    } else {
        ReadValue::Stored(Private(serde_json::to_vec(&lists).unwrap()))
    };
    assert!(matches!(
        collection.finish_read(ReadReply {
            ticket,
            owner: Private(OWNER.into()),
            value,
        }),
        ReadOutcome::Applied(None)
    ));
}

fn seeded(lists: impl IntoIterator<Item = (String, KeyList)>) -> ChecklistCollection {
    let mut collection = ChecklistCollection::default();
    sign_in(&mut collection, 1);
    load(&mut collection, lists);
    collection
}

fn names(names: &[&str]) -> KeyList {
    let items: Vec<_> = names
        .iter()
        .map(|name| json!({"domain": "credential", "kind": "account", "name": name}))
        .collect();
    KeyList::new(COMPUTER, &json!({"items": items})).unwrap()
}

fn repeated() -> KeyList {
    let mut list = KeyList::new(COMPUTER, &json!({"items": [
        {"domain": "credential", "kind": "account", "name": NAME, "id": "fixture-first-account"},
        {"domain": "credential", "kind": "account", "name": NAME, "id": "fixture-second-account"},
        {"domain": "secret", "kind": "agent_api_key", "name": "fixture-already-ticked"}
    ]})).unwrap();
    list.press(2);
    list
}

fn confirmation(device: &str, list: KeyList, operation: u64) -> ConfirmedList {
    ConfirmedList {
        confirmation: Correlation {
            sheet: Sheet {
                account: AccountLifetime(1),
                id: SheetId(4),
            },
            operation: OperationId(operation),
        },
        device_id: Private(device.into()),
        list: Private(list),
    }
}

fn open(collection: &mut ChecklistCollection, index: usize) -> SavedEdits {
    let action = collection.saved_reminders(EN)[index].open.clone();
    assert!(matches!(
        collection.open_saved(action.clone()),
        OpenOutcome::Opened(None)
    ));
    assert!(matches!(
        collection.open_saved(action),
        OpenOutcome::Ignored
    ));
    page(collection).edits.unwrap()
}

fn page(collection: &ChecklistCollection) -> SavedPage {
    collection.saved_page(EN).unwrap()
}

fn ticks(page: &SavedPage) -> Vec<bool> {
    page.display.0.rows.iter().map(|row| row.changed).collect()
}

fn proposed(request: &SaveRequest) -> BTreeMap<String, KeyList> {
    request
        .bytes
        .0
        .as_ref()
        .map_or_else(BTreeMap::new, |bytes| {
            serde_json::from_slice(bytes).unwrap()
        })
}

fn commit_edit(collection: &mut ChecklistCollection, save: &SaveRequest) -> Option<SaveRequest> {
    let outcome = collection.finish_save(save.ticket, SaveResult::Committed);
    let SaveOutcome::Edited { next } = outcome else {
        panic!("expected one successful edit, got {outcome:?}");
    };
    next
}

fn one_row_ticked(collection: &mut ChecklistCollection) -> SaveRequest {
    let actions = open(collection, 0);
    let tick = collection.edit_saved(actions.rows[0].clone()).unwrap();
    assert!(commit_edit(collection, &tick).is_none());
    assert_eq!(ticks(&page(collection)), [true]);
    tick
}

fn untick_then_close(collection: &mut ChecklistCollection) -> (SaveRequest, CloseSaved, EditSaved) {
    let reminder_count = collection.saved_reminders(EN).len();
    let untick = page(collection).edits.unwrap().rows.remove(0);
    let save = collection.edit_saved(untick.clone()).unwrap();
    let shown = page(collection);
    let close = shown.close.unwrap();
    assert!(shown.edits.is_none());
    assert!(matches!(
        collection.close_saved(close.clone()),
        CloseOutcome::Deferred
    ));
    assert!(matches!(
        collection.close_saved(close.clone()),
        CloseOutcome::Ignored
    ));
    assert_eq!(ticks(&page(collection)), [true]);
    assert!(page(collection).close.is_none());
    assert_eq!(collection.saved_reminders(EN).len(), reminder_count);
    assert!(collection.is_current_save(save.ticket));
    (save, close, untick)
}

#[test]
fn checklist_pages_closing_during_final_tick_prunes_only_after_success() {
    let device = id('a');
    let original = names(&[NAME]);
    for result in [SaveResult::Committed, SaveResult::Failed] {
        let mut collection = seeded([(device.clone(), original.clone())]);
        let open = open(&mut collection, 0);
        let before_write = page(&collection).close.unwrap();
        let tick = collection.edit_saved(open.rows[0].clone()).unwrap();
        assert!(matches!(
            collection.close_saved(before_write),
            CloseOutcome::Ignored
        ));
        let close = page(&collection).close.unwrap();
        assert!(matches!(
            collection.close_saved(close),
            CloseOutcome::Closed(None)
        ));
        assert!(collection.saved_page(EN).is_none());
        assert_eq!(collection.saved_reminders(EN).len(), 1);
        match (result, collection.finish_save(tick.ticket, result)) {
            (SaveResult::Committed, SaveOutcome::Edited { next: Some(delete) }) => {
                assert!(delete.bytes.0.is_none());
                assert!(collection.saved_reminders(EN).is_empty());
                assert!(commit_edit(&mut collection, &delete).is_none());
            }
            (SaveResult::Failed, SaveOutcome::Failed) => {
                assert_eq!(collection.save_state(), Some(SaveState::Failed));
                assert!(collection.retry_save().is_none());
                assert_eq!(
                    collection.saved_reminders(EN)[0].display.0,
                    original.left(EN).unwrap()
                );
            }
            (_, other) => panic!("unexpected final-tick settlement: {other:?}"),
        }
        assert!(matches!(
            collection.finish_save(tick.ticket, result),
            SaveOutcome::Ignored
        ));
    }
}

#[test]
fn checklist_pages_demo_does_not_leave_a_page_with_a_pending_final_tick() {
    let mut collection = seeded([(id('a'), names(&[NAME]))]);
    let actions = open(&mut collection, 0);
    let tick = collection.edit_saved(actions.rows[0].clone()).unwrap();
    let before_demo = page(&collection).close.unwrap();
    collection.set_demo(true);
    assert!(collection.saved_page(EN).is_none());
    assert!(commit_edit(&mut collection, &tick).is_none());
    assert!(collection.saved_reminders(EN).is_empty());

    collection.set_demo(false);
    assert_eq!(ticks(&page(&collection)), [true]);
    assert!(matches!(
        collection.close_saved(before_demo),
        CloseOutcome::Ignored
    ));
    let close = page(&collection).close.unwrap();
    let CloseOutcome::Closed(Some(delete)) = collection.close_saved(close) else {
        panic!("the completed page is removed only after leaving it");
    };
    assert!(delete.bytes.0.is_none());
    assert!(commit_edit(&mut collection, &delete).is_none());
}

#[test]
fn closing_another_completed_page_does_not_retry_a_failed_deletion() {
    for close_before_tick_settles in [false, true] {
        let first = id('a');
        let mut collection = seeded([
            (first.clone(), names(&["first"])),
            (id('b'), names(&["second"])),
        ]);
        one_row_ticked(&mut collection);
        let close = page(&collection).close.unwrap();
        let CloseOutcome::Closed(Some(delete)) = collection.close_saved(close) else {
            panic!("the first completed page must be removed");
        };
        assert!(matches!(
            collection.finish_save(delete.ticket, SaveResult::Failed),
            SaveOutcome::Failed
        ));
        let second = open(&mut collection, 0);
        let tick = collection.edit_saved(second.rows[0].clone()).unwrap();
        let fresh = if close_before_tick_settles {
            let close = page(&collection).close.unwrap();
            assert!(matches!(
                collection.close_saved(close),
                CloseOutcome::Closed(None)
            ));
            commit_edit(&mut collection, &tick).unwrap()
        } else {
            assert!(commit_edit(&mut collection, &tick).is_none());
            let close = page(&collection).close.unwrap();
            let CloseOutcome::Closed(Some(fresh)) = collection.close_saved(close) else {
                panic!("the second completed page must be removed");
            };
            fresh
        };
        let kept = proposed(&fresh);
        assert_eq!(kept.keys().collect::<Vec<_>>(), [&first]);
        assert!(kept[&first].is_done());
        assert!(commit_edit(&mut collection, &fresh).is_none());
        assert_eq!(collection.save_state(), Some(SaveState::Failed));
        let retry = collection.retry_save().unwrap();
        assert!(retry.bytes.0.is_none());
        assert!(commit_edit(&mut collection, &retry).is_none());
        assert_eq!(collection.save_state(), Some(SaveState::Idle));
    }
}

#[test]
fn checklist_pages_new_completion_does_not_restart_a_paused_confirmation() {
    let mut collection = seeded([(id('a'), names(&[NAME]))]);
    open(&mut collection, 0);
    let other_id = id('b');
    let ConfirmOutcome::Accepted(Some(confirmation)) =
        collection.accept_confirmed(confirmation(&other_id, names(&["other"]), 12))
    else {
        panic!("expected a confirmation save");
    };
    assert!(matches!(
        collection.finish_save(confirmation.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));

    let tick_action = page(&collection).edits.unwrap().rows.remove(0);
    let tick = collection.edit_saved(tick_action).unwrap();
    let close = page(&collection).close.unwrap();
    assert!(matches!(
        collection.close_saved(close),
        CloseOutcome::Closed(None)
    ));
    let prune = commit_edit(&mut collection, &tick).unwrap();
    assert!(prune.bytes.0.is_none());
    assert!(commit_edit(&mut collection, &prune).is_none());
    assert_eq!(collection.save_state(), Some(SaveState::Failed));
    let retry = collection.retry_save().unwrap();
    assert_ne!(retry.ticket, confirmation.ticket);
    assert_eq!(
        proposed(&retry),
        BTreeMap::from([(other_id, names(&["other"]))])
    );
}

#[test]
fn checklist_pages_matching_untick_commits_then_honors_deferred_close() {
    let original = names(&[NAME]);
    let mut collection = seeded([(id('a'), original.clone())]);
    let tick = one_row_ticked(&mut collection);
    let (save, _, _) = untick_then_close(&mut collection);
    assert!(matches!(
        collection.finish_save(tick.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(collection.saved_page(EN).is_some());
    assert!(commit_edit(&mut collection, &save).is_none());
    assert!(collection.saved_page(EN).is_none());
    assert_eq!(collection.save_state(), Some(SaveState::Idle));
    assert_eq!(
        collection.saved_reminders(EN)[0].display.0,
        original.left(EN).unwrap()
    );
}

#[test]
fn checklist_pages_failed_deferred_untick_drops_close_and_allows_a_fresh_untick() {
    let original = names(&[NAME]);
    let mut collection = seeded([(id('a'), original.clone())]);
    one_row_ticked(&mut collection);
    let (save, old_close, old_untick) = untick_then_close(&mut collection);
    assert!(matches!(
        collection.finish_save(save.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));
    assert_eq!(collection.save_state(), Some(SaveState::Failed));
    assert!(collection.saved_reminders(EN).is_empty());
    assert_eq!(ticks(&page(&collection)), [true]);
    assert!(matches!(
        collection.close_saved(old_close),
        CloseOutcome::Ignored
    ));
    assert!(collection.edit_saved(old_untick).is_none());
    assert!(matches!(
        collection.finish_save(save.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(collection.retry_save().is_none());

    let fresh_untick = page(&collection).edits.unwrap().rows.remove(0);
    let retry = collection.edit_saved(fresh_untick).unwrap();
    assert!(commit_edit(&mut collection, &retry).is_none());
    assert_eq!(ticks(&page(&collection)), [false]);
    let fresh_close = page(&collection).close.unwrap();
    assert!(matches!(
        collection.close_saved(fresh_close),
        CloseOutcome::Closed(None)
    ));
    assert!(collection.saved_page(EN).is_none());
    assert_eq!(
        collection.saved_reminders(EN)[0].display.0,
        original.left(EN).unwrap()
    );
}

#[test]
fn checklist_pages_fresh_close_after_failed_deferred_untick_deletes_and_can_retry() {
    let mut collection = seeded([(id('a'), names(&[NAME]))]);
    one_row_ticked(&mut collection);
    let (save, _, _) = untick_then_close(&mut collection);
    assert!(matches!(
        collection.finish_save(save.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));
    assert!(collection.retry_save().is_none());
    let fresh_close = page(&collection).close.unwrap();
    let CloseOutcome::Closed(Some(delete)) = collection.close_saved(fresh_close) else {
        panic!("left completed checklist should be deleted");
    };
    assert!(collection.saved_page(EN).is_none());
    assert!(delete.bytes.0.is_none());
    assert!(matches!(
        collection.finish_save(delete.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));
    let retry = collection.retry_save().unwrap();
    assert_ne!(retry.ticket, delete.ticket);
    assert!(retry.bytes.0.is_none());
    assert!(commit_edit(&mut collection, &retry).is_none());
    assert!(collection.retry_save().is_none());
}

#[test]
fn checklist_pages_partial_untick_failure_does_not_defer_or_delete() {
    let mut partial = names(&[NAME, "other"]);
    partial.press(0);
    let mut collection = seeded([(id('a'), partial.clone())]);
    let actions = open(&mut collection, 0);
    let untick = collection.edit_saved(actions.rows[0].clone()).unwrap();
    let close = page(&collection).close.unwrap();
    assert!(matches!(
        collection.close_saved(close),
        CloseOutcome::Closed(None)
    ));
    assert!(collection.saved_page(EN).is_none());
    assert!(matches!(
        collection.finish_save(untick.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));
    assert!(collection.retry_save().is_none());
    assert_eq!(
        collection.saved_reminders(EN)[0].display.0,
        partial.left(EN).unwrap()
    );
}

#[test]
fn checklist_pages_only_valid_replacement_leaves_completed_page() {
    let other = names(&["other"]);
    let other_id = id('b');
    let mut collection = seeded([(id('a'), names(&[NAME])), (other_id.clone(), other.clone())]);
    let stale_open = collection.saved_reminders(EN)[1].open.clone();
    one_row_ticked(&mut collection);
    let stale_close = page(&collection).close.unwrap();
    assert!(matches!(
        collection.open_saved(stale_open),
        OpenOutcome::Ignored
    ));
    assert_eq!(collection.save_state(), Some(SaveState::Idle));
    assert_eq!(ticks(&page(&collection)), [true]);

    let replacement = collection.saved_reminders(EN)[0].open.clone();
    let OpenOutcome::Opened(Some(delete)) = collection.open_saved(replacement) else {
        panic!("a new page leaves the previous completed page");
    };
    assert_eq!(
        proposed(&delete),
        BTreeMap::from([(other_id, other.clone())])
    );
    assert!(matches!(
        collection.close_saved(stale_close),
        CloseOutcome::Ignored
    ));
    assert!(commit_edit(&mut collection, &delete).is_none());
    assert_eq!(page(&collection).display.0, other.page(EN));
}

#[test]
fn checklist_pages_deferred_close_does_not_cross_page_or_account() {
    let other = names(&["other"]);
    let other_id = id('b');
    for (switch_account, result) in [
        (false, SaveResult::Committed),
        (false, SaveResult::Failed),
        (true, SaveResult::Committed),
    ] {
        let mut collection = seeded([(id('a'), names(&[NAME])), (other_id.clone(), other.clone())]);
        one_row_ticked(&mut collection);
        let (save, _, _) = untick_then_close(&mut collection);
        if switch_account {
            collection.set_account(None);
            assert!(collection.saved_page(EN).is_none());
            assert!(!collection.is_current_save(save.ticket));
            sign_in(&mut collection, 2);
            load(&mut collection, [(other_id.clone(), other.clone())]);
            open(&mut collection, 0);
        } else {
            let replacement = collection.saved_reminders(EN)[0].open.clone();
            assert!(matches!(
                collection.open_saved(replacement),
                OpenOutcome::Opened(None)
            ));
        }
        let settled = collection.finish_save(save.ticket, result);
        assert!(matches!(
            (switch_account, result, settled),
            (true, _, SaveOutcome::Ignored)
                | (
                    false,
                    SaveResult::Committed,
                    SaveOutcome::Edited { next: None }
                )
                | (false, SaveResult::Failed, SaveOutcome::Failed)
        ));
        assert_eq!(page(&collection).display.0, other.page(EN));
        assert!(page(&collection).close.is_some());
        assert!(page(&collection).edits.is_some());
    }
}

#[test]
fn checklist_pages_restart_after_failed_untick_prunes_last_committed_ticks() {
    let mut collection = seeded([(id('a'), names(&[NAME]))]);
    let tick = one_row_ticked(&mut collection);
    let (save, _, _) = untick_then_close(&mut collection);
    assert!(matches!(
        collection.finish_save(save.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));
    assert_eq!(ticks(&page(&collection)), [true]);
    drop(collection);

    let mut restarted = ChecklistCollection::default();
    sign_in(&mut restarted, 2);
    let ticket = restarted.begin_read().unwrap().ticket;
    let ReadOutcome::Applied(Some(delete)) = restarted.finish_read(ReadReply {
        ticket,
        owner: Private(OWNER.into()),
        value: ReadValue::Stored(Private(tick.bytes.0.unwrap())),
    }) else {
        panic!("a completed list on restart counts as left");
    };
    assert!(restarted.saved_page(EN).is_none());
    assert!(restarted.saved_reminders(EN).is_empty());
    assert!(delete.bytes.0.is_none());
    assert!(commit_edit(&mut restarted, &delete).is_none());
}

#[test]
fn checklist_pages_show_committed_rows_and_reminders_until_each_save_settles() {
    let device = id('a');
    let other = id('b');
    let original = repeated();
    let unrelated = names(&["unrelated"]);
    let mut collection = seeded([
        (device.clone(), original.clone()),
        (other.clone(), unrelated.clone()),
    ]);
    let reminds = |collection: &ChecklistCollection| {
        collection
            .saved_reminders(EN)
            .into_iter()
            .map(|r| r.display.0)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        reminds(&collection),
        [original.left(EN).unwrap(), unrelated.left(EN).unwrap()]
    );
    let edits = open(&mut collection, 0);
    assert_eq!(page(&collection).display.0, original.page(EN));
    assert_eq!(edits.rows.len(), 3);
    assert_ne!(edits.rows[0], edits.rows[1]);

    let save = collection.edit_saved(edits.rows[1].clone()).unwrap();
    let proposal = proposed(&save);
    let rows = proposal[&device].page(EN).rows;
    assert_eq!(
        rows.iter().map(|row| row.changed).collect::<Vec<_>>(),
        [false, true, true]
    );
    assert_eq!(rows[0].name, NAME);
    assert_eq!(rows[1].name, NAME);
    assert_eq!(proposal[&other], unrelated);
    assert_eq!(proposal.len(), 2);
    assert_eq!(page(&collection).display.0, original.page(EN));
    assert_eq!(
        reminds(&collection),
        [original.left(EN).unwrap(), unrelated.left(EN).unwrap()]
    );
    assert!(page(&collection).edits.is_none());
    for action in [
        edits.rows[1].clone(),
        edits.rows[0].clone(),
        edits.rows[2].clone(),
        edits.delete,
    ] {
        assert!(collection.edit_saved(action).is_none());
        assert!(collection.is_current_save(save.ticket));
    }

    assert!(commit_edit(&mut collection, &save).is_none());
    assert_eq!(ticks(&page(&collection)), [false, true, true]);
    assert_eq!(
        reminds(&collection),
        [
            proposal[&device].left(EN).unwrap(),
            unrelated.left(EN).unwrap()
        ]
    );
    assert!(collection.edit_saved(edits.rows[1].clone()).is_none());
    let fresh = page(&collection).edits.unwrap();
    let untick = collection.edit_saved(fresh.rows[1].clone()).unwrap();
    assert_eq!(proposed(&untick)[&device], original);
    assert!(commit_edit(&mut collection, &untick).is_none());
    assert_eq!(ticks(&page(&collection)), [false, false, true]);

    let final_two = page(&collection).edits.unwrap();
    let first = collection.edit_saved(final_two.rows[0].clone()).unwrap();
    assert!(commit_edit(&mut collection, &first).is_none());
    let last = page(&collection).edits.unwrap();
    let second = collection.edit_saved(last.rows[1].clone()).unwrap();
    assert!(commit_edit(&mut collection, &second).is_none());
    assert_eq!(ticks(&page(&collection)), [true, true, true]);
    assert_eq!(reminds(&collection), [unrelated.left(EN).unwrap()]);
    assert!(
        page(&collection).edits.is_some(),
        "the last tick is still reversible on the page"
    );
}

#[test]
fn checklist_pages_failed_edits_are_dropped_and_require_a_fresh_action() {
    let device = id('a');
    let original = repeated();
    for row in [Some(0), Some(2), None] {
        let mut collection = seeded([(device.clone(), original.clone())]);
        let select = |edits: SavedEdits| row.map_or(edits.delete, |i| edits.rows[i].clone());
        let stale = select(open(&mut collection, 0));
        let failed = collection.edit_saved(stale.clone()).unwrap();
        assert!(matches!(
            collection.finish_save(failed.ticket, SaveResult::Failed),
            SaveOutcome::Failed
        ));
        assert_eq!(collection.save_state(), Some(SaveState::Failed));
        assert_eq!(page(&collection).display.0, original.page(EN));
        assert_eq!(
            collection.saved_reminders(EN)[0].display.0,
            original.left(EN).unwrap()
        );
        assert!(collection.retry_save().is_none());
        assert!(collection.edit_saved(stale.clone()).is_none());

        let fresh = select(page(&collection).edits.unwrap());
        assert_ne!(stale, fresh);
        let again = collection.edit_saved(fresh).unwrap();
        assert_ne!(failed.ticket, again.ticket);
        assert_eq!(failed.bytes.0, again.bytes.0);
        assert!(commit_edit(&mut collection, &again).is_none());
        assert_eq!(collection.save_state(), Some(SaveState::Idle));
        match row {
            Some(0) => assert_eq!(ticks(&page(&collection)), [true, false, true]),
            Some(2) => assert_eq!(ticks(&page(&collection)), [false, false, false]),
            None => {
                assert!(again.bytes.0.is_none());
                assert!(collection.saved_page(EN).is_none());
                assert!(collection.saved_reminders(EN).is_empty());
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn checklist_pages_retry_renews_from_committed_state_without_any_failed_edit() {
    let device = id('a');
    let initial = repeated();
    for row in [Some(0), Some(2), None] {
        let mut collection = seeded([(device.clone(), initial.clone())]);
        let edits = open(&mut collection, 0);
        let edit = collection
            .edit_saved(row.map_or(edits.delete, |i| edits.rows[i].clone()))
            .unwrap();
        let later = confirmation(&device, names(&["fresh"]), 1);
        let correlation = later.confirmation;
        assert!(matches!(
            collection.accept_confirmed(later),
            ConfirmOutcome::Accepted(None)
        ));
        assert!(matches!(
            collection.finish_save(edit.ticket, SaveResult::Failed),
            SaveOutcome::Failed
        ));
        assert_eq!(ticks(&page(&collection)), [false, false, true]);

        let retry = collection.retry_save().unwrap();
        assert_ne!(retry.ticket, edit.ticket);
        let expected = names(&["fresh", NAME, NAME]);
        assert_eq!(
            proposed(&retry),
            BTreeMap::from([(device.clone(), expected.clone())])
        );
        assert!(matches!(
            collection.finish_save(edit.ticket, SaveResult::Committed),
            SaveOutcome::Ignored
        ));
        assert!(matches!(
            collection.finish_save(retry.ticket, SaveResult::Committed),
            SaveOutcome::Saved { confirmation, next: None } if confirmation == correlation
        ));
        assert_eq!(page(&collection).display.0, expected.page(EN));
        assert!(collection.retry_save().is_none());
    }
}

#[test]
fn checklist_pages_edit_does_not_unpause_renewal_but_retry_uses_the_edit() {
    let device = id('a');
    let initial = names(&["first open", "second open"]);
    let mut collection = seeded([(device.clone(), initial.clone())]);
    let later = confirmation(&device, names(&["new reply"]), 1);
    let correlation = later.confirmation;
    let ConfirmOutcome::Accepted(Some(failed)) = collection.accept_confirmed(later) else {
        panic!("expected a renewal save");
    };
    assert!(matches!(
        collection.finish_save(failed.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));

    let edits = open(&mut collection, 0);
    let edit = collection.edit_saved(edits.rows[0].clone()).unwrap();
    let mut edited = initial;
    edited.press(0);
    assert_eq!(proposed(&edit), BTreeMap::from([(device.clone(), edited)]));
    assert!(commit_edit(&mut collection, &edit).is_none());
    assert_eq!(collection.save_state(), Some(SaveState::Failed));
    assert_eq!(ticks(&page(&collection)), [true, false]);

    let retry = collection.retry_save().unwrap();
    let expected = names(&["new reply", "second open"]);
    assert_eq!(
        proposed(&retry),
        BTreeMap::from([(device, expected.clone())])
    );
    assert!(matches!(
        collection.finish_save(retry.ticket, SaveResult::Committed),
        SaveOutcome::Saved { confirmation, next: None } if confirmation == correlation
    ));
    assert_eq!(collection.save_state(), Some(SaveState::Idle));
    assert_eq!(page(&collection).display.0, expected.page(EN));
}

#[test]
fn checklist_pages_replacement_and_renewal_revoke_open_and_edit_actions() {
    let device = id('a');
    let other = id('b');
    let mut collection = seeded([
        (device.clone(), names(&["first", "second"])),
        (other, names(&["unrelated"])),
    ]);
    let first = open(&mut collection, 0);
    let second = open(&mut collection, 1);
    assert!(collection.edit_saved(first.rows[0].clone()).is_none());
    assert!(collection.edit_saved(first.delete).is_none());
    let current = open(&mut collection, 0);
    assert!(collection.edit_saved(second.delete).is_none());
    let old_open = collection.saved_reminders(EN)[0].open.clone();
    let edit = collection.edit_saved(current.rows[0].clone()).unwrap();
    assert!(matches!(
        collection.accept_confirmed(confirmation(&device, names(&["new"]), 1)),
        ConfirmOutcome::Accepted(None)
    ));
    let renewal = commit_edit(&mut collection, &edit).unwrap();
    assert_eq!(ticks(&page(&collection)), [true, false]);
    assert!(matches!(
        collection.open_saved(old_open.clone()),
        OpenOutcome::Ignored
    ));
    assert!(collection.edit_saved(current.delete.clone()).is_none());
    let during_renewal = collection.saved_reminders(EN)[0].open.clone();
    assert!(matches!(
        collection.finish_save(renewal.ticket, SaveResult::Committed),
        SaveOutcome::Saved { next: None, .. }
    ));
    assert!(matches!(
        collection.open_saved(old_open),
        OpenOutcome::Ignored
    ));
    assert!(matches!(
        collection.open_saved(during_renewal),
        OpenOutcome::Ignored
    ));
    assert!(collection.edit_saved(current.delete).is_none());
    assert!(collection.edit_saved(current.rows[1].clone()).is_none());
    assert_eq!(
        page(&collection).display.0,
        names(&["new", "second"]).page(EN)
    );
    assert_eq!(open(&mut collection, 0).rows.len(), 2);
}

#[test]
fn checklist_pages_delete_does_not_allow_an_older_success_to_restore_the_list() {
    let device = id('a');
    let mut collection = seeded([]);
    let confirmed = names(&["partial"]);
    let ConfirmOutcome::Accepted(Some(older)) =
        collection.accept_confirmed(confirmation(&device, confirmed.clone(), 1))
    else {
        panic!("expected a confirmation save");
    };
    assert!(matches!(
        collection.finish_save(older.ticket, SaveResult::Committed),
        SaveOutcome::Saved { next: None, .. }
    ));
    let edits = open(&mut collection, 0);
    let delete = collection.edit_saved(edits.delete.clone()).unwrap();
    assert!(delete.bytes.0.is_none());
    assert_eq!(page(&collection).display.0, confirmed.page(EN));
    assert_eq!(collection.saved_reminders(EN).len(), 1);
    assert!(!collection.is_current_save(older.ticket));
    assert!(commit_edit(&mut collection, &delete).is_none());
    assert!(matches!(
        collection.finish_save(older.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(matches!(
        collection.finish_save(delete.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(matches!(
        collection.accept_confirmed(confirmation(&device, confirmed, 1)),
        ConfirmOutcome::Ignored
    ));
    assert!(collection.saved_page(EN).is_none());
    assert!(collection.saved_reminders(EN).is_empty());
    assert!(collection.edit_saved(edits.delete).is_none());
}

#[test]
fn checklist_pages_handles_are_account_bound_and_debug_hides_private_values() {
    let device = id('a');
    let mut collection = seeded([(device.clone(), repeated())]);
    let reminder = collection.saved_reminders(EN).pop().unwrap();
    let edits = open(&mut collection, 0);
    for debug in [
        format!("{reminder:?}"),
        format!("{:?}", reminder.open),
        format!("{:?}", page(&collection)),
        format!("{edits:?}"),
        format!("{:?}", edits.rows[0]),
        format!("{:?}", edits.delete),
        format!("{collection:?}"),
    ] {
        for marker in [&device, OWNER, COMPUTER, NAME] {
            assert!(!debug.contains(marker), "Debug exposed a fixture marker");
        }
    }

    collection.set_account(None);
    assert!(collection.saved_reminders(EN).is_empty());
    assert!(collection.saved_page(EN).is_none());
    assert!(collection.edit_saved(edits.rows[0].clone()).is_none());
    sign_in(&mut collection, 2);
    load(&mut collection, [(device, repeated())]);
    assert!(matches!(
        collection.open_saved(reminder.open),
        OpenOutcome::Ignored
    ));
    let fresh = open(&mut collection, 0);
    assert!(collection.edit_saved(edits.rows[0].clone()).is_none());
    assert!(collection.edit_saved(edits.delete).is_none());
    assert!(collection.edit_saved(fresh.rows[0].clone()).is_some());
}
