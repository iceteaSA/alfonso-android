use std::collections::BTreeMap;

use phone_devices::{
    Private,
    account_removal::{Account, AccountLifetime, Correlation, OperationId, Sheet, SheetId},
    checklist::{
        ChecklistCollection, CloseOutcome, ConfirmOutcome, ConfirmedList, OpenOutcome, ReadOutcome,
        ReadReply, ReadState, ReadTicket, ReadValue, SaveOutcome, SaveRequest, SaveResult,
        SaveState,
    },
};
use remove_computer::{KeyList, KeyPage};
use sentences::Language;
use serde_json::{Value, json};

const OWNER: &str = "synthetic-sealed-slot-owner";
const COMPUTER: &str = "synthetic-computer";
const EN: Language = Language::English;

fn account(lifetime: u64) -> Account {
    Account {
        lifetime: AccountLifetime(lifetime),
        id: Private(OWNER.to_owned()),
    }
}

fn sign_in(lifetime: u64) -> ChecklistCollection {
    let mut collection = ChecklistCollection::default();
    collection.set_account(Some(account(lifetime)));
    collection
}

fn correlation(lifetime: u64, sheet: u64, operation: u64) -> Correlation {
    Correlation {
        sheet: Sheet {
            account: AccountLifetime(lifetime),
            id: SheetId(sheet),
        },
        operation: OperationId(operation),
    }
}

fn device(hex: char) -> String {
    hex.to_string().repeat(64)
}

fn list(names: &[&str]) -> KeyList {
    let items: Vec<_> = names
        .iter()
        .map(|name| json!({"name": name, "domain": "credential", "kind": "account"}))
        .collect();
    KeyList::new(COMPUTER, &json!({"items": items})).unwrap()
}

fn confirmation(confirmation: Correlation, device_id: &str, list: KeyList) -> ConfirmedList {
    ConfirmedList {
        confirmation,
        device_id: Private(device_id.to_owned()),
        list: Private(list),
    }
}

fn read_reply(ticket: ReadTicket, value: ReadValue) -> ReadReply {
    ReadReply {
        ticket,
        owner: Private(OWNER.to_owned()),
        value,
    }
}

fn stored<const N: usize>(lists: [(String, KeyList); N]) -> ReadValue {
    ReadValue::Stored(Private(serde_json::to_vec(&BTreeMap::from(lists)).unwrap()))
}

fn proposed(request: &SaveRequest) -> Value {
    serde_json::from_slice(request.bytes.0.as_deref().unwrap()).unwrap()
}

fn rows(map: &Value, id: &str) -> Vec<(String, String, bool)> {
    map[id]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["name"].as_str().unwrap().to_owned(),
                row["kind"].as_str().unwrap().to_owned(),
                row["changed"].as_bool().unwrap(),
            )
        })
        .collect()
}

fn sign_ins(map: &Value, id: &str) -> Vec<(String, bool)> {
    rows(map, id)
        .into_iter()
        .map(|(name, kind, changed)| {
            assert_eq!(kind, "sign_in");
            (name, changed)
        })
        .collect()
}

fn accept_save(collection: &mut ChecklistCollection, value: ConfirmedList) -> SaveRequest {
    match collection.accept_confirmed(value) {
        ConfirmOutcome::Accepted(Some(save)) => save,
        other => panic!("expected a new save, got {other:?}"),
    }
}

fn commit(
    collection: &mut ChecklistCollection,
    save: &SaveRequest,
    expected: Correlation,
) -> Option<SaveRequest> {
    assert!(collection.is_current_save(save.ticket));
    let outcome = collection.finish_save(save.ticket, SaveResult::Committed);
    let SaveOutcome::Saved { confirmation, next } = outcome else {
        panic!("expected a committed save, got {outcome:?}");
    };
    assert_eq!(confirmation, expected);
    assert!(!collection.is_current_save(save.ticket));
    next
}

fn assert_rows(page: &KeyPage, expected: &[&str]) {
    let rows: Vec<_> = page.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(rows, expected);
}

#[test]
fn checklist_confirmed_card_waits_through_read_and_save_failures() {
    let mut collection = sign_in(1);
    let desktop = device('a');
    let current = correlation(1, 21, 2);
    let fresh = ["New one", "New two", "New three", "New four", "New five"];
    let renewed = [
        "New one",
        "New two",
        "New three",
        "New four",
        "New five",
        "Earlier sign-in",
    ];
    let read = collection.begin_read().unwrap();
    assert!(matches!(
        collection.accept_confirmed(confirmation(current, &desktop, list(&fresh))),
        ConfirmOutcome::Accepted(None)
    ));
    assert!(collection.confirmed_card(current).is_none());
    assert!(collection.saved_page(EN).is_none());
    assert!(collection.saved_reminders(EN).is_empty());
    assert!(matches!(
        collection.finish_read(read_reply(read.ticket, ReadValue::Failed)),
        ReadOutcome::Applied(None)
    ));
    assert_eq!(collection.read_state(), Some(ReadState::Failed));
    assert!(collection.confirmed_card(current).is_none());
    assert!(collection.retry_save().is_none());

    let read = collection.begin_read().unwrap();
    let old = list(&["Earlier sign-in"]);
    let old_reminder = old.left(EN).unwrap();
    let ReadOutcome::Applied(Some(save)) =
        collection.finish_read(read_reply(read.ticket, stored([(desktop.clone(), old)])))
    else {
        panic!("a successful read must start the waiting confirmation's save");
    };
    assert!(collection.confirmed_card(current).is_none());
    assert_eq!(collection.save_state(), Some(SaveState::Pending));
    assert_eq!(collection.saved_reminders(EN)[0].display.0, old_reminder);
    assert!(matches!(
        collection.finish_save(save.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));
    assert!(collection.confirmed_card(current).is_none());
    assert!(collection.saved_page(EN).is_none());
    assert_eq!(collection.save_state(), Some(SaveState::Failed));
    let reminders = collection.saved_reminders(EN);
    assert_eq!(reminders.len(), 1);
    assert_eq!(reminders[0].display.0, old_reminder);

    let retry = collection.retry_save().unwrap();
    assert_ne!(retry.ticket, save.ticket);
    assert!(collection.retry_save().is_none());
    assert!(collection.confirmed_card(current).is_none());
    assert!(matches!(
        collection.finish_save(save.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(collection.confirmed_card(current).is_none());
    assert!(commit(&mut collection, &retry, current).is_none());

    let card = collection.confirmed_card(current).unwrap();
    assert_rows(&card.names.0.page(EN), &fresh);
    let open = card.open;
    assert!(matches!(
        collection.open_saved(reminders[0].open.clone()),
        OpenOutcome::Ignored
    ));
    assert!(matches!(
        collection.open_saved(open.clone()),
        OpenOutcome::Opened(None)
    ));
    assert!(matches!(collection.open_saved(open), OpenOutcome::Ignored));
    let page = collection.saved_page(EN).unwrap();
    assert_rows(&page.display.0, &renewed);
    assert_eq!(page.edits.unwrap().rows.len(), 6);
    assert_eq!(
        collection.saved_reminders(EN)[0].display.0,
        list(&renewed).left(EN).unwrap()
    );
    assert!(collection.retry_save().is_none());
}

#[test]
fn checklist_confirmed_card_requires_its_exact_save_for_the_same_computer() {
    let mut collection = sign_in(1);
    let desktop = device('b');
    let first = correlation(1, 21, 2);
    let second = correlation(1, 22, 2);
    let read = collection.begin_read().unwrap();
    assert!(matches!(
        collection.finish_read(read_reply(read.ticket, ReadValue::Empty)),
        ReadOutcome::Applied(None)
    ));
    let first_save = accept_save(
        &mut collection,
        confirmation(first, &desktop, list(&["First removal"])),
    );
    assert!(matches!(
        collection.accept_confirmed(confirmation(second, &desktop, list(&["Second removal"]))),
        ConfirmOutcome::Accepted(None)
    ));
    assert!(collection.confirmed_card(first).is_none());
    assert!(collection.confirmed_card(second).is_none());

    let second_save = commit(&mut collection, &first_save, first).unwrap();
    assert!(collection.confirmed_card(second).is_none());
    assert!(matches!(
        collection.finish_save(first_save.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(collection.confirmed_card(second).is_none());
    assert!(collection.saved_page(EN).is_none());
    let first_card = collection.confirmed_card(first).unwrap();
    assert_rows(&first_card.names.0.page(EN), &["First removal"]);
    let first_open = first_card.open;
    let first_reminder = collection.saved_reminders(EN).remove(0);
    assert_eq!(
        first_reminder.display.0,
        list(&["First removal"]).left(EN).unwrap()
    );

    assert!(commit(&mut collection, &second_save, second).is_none());
    assert!(collection.confirmed_card(first).is_none());
    assert!(matches!(
        collection.open_saved(first_open),
        OpenOutcome::Ignored
    ));
    assert!(matches!(
        collection.open_saved(first_reminder.open),
        OpenOutcome::Ignored
    ));
    assert!(collection.saved_page(EN).is_none());
    let second_card = collection.confirmed_card(second).unwrap();
    assert_rows(&second_card.names.0.page(EN), &["Second removal"]);
    assert!(matches!(
        collection.open_saved(second_card.open),
        OpenOutcome::Opened(None)
    ));
    let page = collection.saved_page(EN).unwrap();
    assert_rows(&page.display.0, &["Second removal", "First removal"]);
    let stale_open = collection.confirmed_card(second).unwrap().open;
    let delete = collection.edit_saved(page.edits.unwrap().delete).unwrap();
    assert!(delete.bytes.0.is_none());
    assert!(matches!(
        collection.finish_save(delete.ticket, SaveResult::Committed),
        SaveOutcome::Edited { next: None }
    ));
    assert!(matches!(
        collection.finish_save(second_save.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(matches!(
        collection.accept_confirmed(confirmation(second, &desktop, list(&["Second removal"]))),
        ConfirmOutcome::Ignored
    ));
    assert!(collection.confirmed_card(second).is_none());
    assert!(collection.saved_reminders(EN).is_empty());
    assert!(collection.saved_page(EN).is_none());
    assert!(matches!(
        collection.open_saved(stale_open),
        OpenOutcome::Ignored
    ));
}

#[test]
fn checklist_confirmed_card_and_saved_views_hide_in_demo_without_dropping_work() {
    let mut collection = sign_in(1);
    let first = correlation(1, 21, 2);
    let waiting = correlation(1, 22, 2);
    let read = collection.begin_read().unwrap();
    assert!(matches!(
        collection.finish_read(read_reply(read.ticket, ReadValue::Empty)),
        ReadOutcome::Applied(None)
    ));
    let save = accept_save(
        &mut collection,
        confirmation(first, &device('c'), list(&["Already ticked", "Still open"])),
    );
    assert!(commit(&mut collection, &save, first).is_none());
    let open = collection.confirmed_card(first).unwrap().open;
    assert!(matches!(
        collection.open_saved(open),
        OpenOutcome::Opened(None)
    ));
    let page = collection.saved_page(EN).unwrap();
    let tick = collection
        .edit_saved(page.edits.unwrap().rows.remove(0))
        .unwrap();
    assert!(matches!(
        collection.finish_save(tick.ticket, SaveResult::Committed),
        SaveOutcome::Edited { next: None }
    ));
    let second_save = accept_save(
        &mut collection,
        confirmation(waiting, &device('d'), list(&["Waiting sign-in"])),
    );
    assert!(matches!(
        collection.finish_save(second_save.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));

    let named_open = collection.confirmed_card(first).unwrap().open;
    let reminder_open = collection.saved_reminders(EN).remove(0).open;
    let page = collection.saved_page(EN).unwrap();
    let close = page.close.unwrap();
    let edits = page.edits.unwrap();
    assert!(page.display.0.rows[0].changed);
    assert!(!page.display.0.rows[1].changed);
    collection.set_demo(true);
    assert!(collection.confirmed_card(first).is_none());
    assert!(collection.confirmed_card(waiting).is_none());
    assert!(collection.saved_page(EN).is_none());
    assert!(collection.saved_reminders(EN).is_empty());
    for open in [&named_open, &reminder_open] {
        assert!(matches!(
            collection.open_saved(open.clone()),
            OpenOutcome::Ignored
        ));
    }
    for edit in edits.rows.iter().chain([&edits.delete]) {
        assert!(collection.edit_saved(edit.clone()).is_none());
    }
    assert!(matches!(
        collection.close_saved(close.clone()),
        CloseOutcome::Ignored
    ));
    assert_eq!(collection.save_state(), Some(SaveState::Failed));

    collection.set_demo(false);
    let fresh_open = collection.confirmed_card(first).unwrap().open;
    assert_ne!(fresh_open, named_open);
    let reminders = collection.saved_reminders(EN);
    assert_eq!(reminders.len(), 1);
    assert_ne!(reminders[0].open, reminder_open);
    let page = collection.saved_page(EN).unwrap();
    assert_rows(&page.display.0, &["Already ticked", "Still open"]);
    assert!(page.display.0.rows[0].changed);
    assert_ne!(page.close, Some(close.clone()));
    assert_ne!(page.edits.unwrap(), edits);
    for open in [named_open, reminder_open] {
        assert!(matches!(collection.open_saved(open), OpenOutcome::Ignored));
    }
    for edit in edits.rows.into_iter().chain([edits.delete]) {
        assert!(collection.edit_saved(edit).is_none());
    }
    assert!(matches!(
        collection.close_saved(close),
        CloseOutcome::Ignored
    ));

    let retry = collection.retry_save().unwrap();
    assert_ne!(retry.ticket, second_save.ticket);
    collection.set_demo(true);
    assert!(collection.is_current_save(retry.ticket));
    assert!(commit(&mut collection, &retry, waiting).is_none());
    assert!(collection.confirmed_card(waiting).is_none());
    assert!(collection.saved_page(EN).is_none());
    assert!(collection.saved_reminders(EN).is_empty());
    collection.set_demo(false);

    assert_eq!(collection.saved_reminders(EN).len(), 2);
    let card = collection.confirmed_card(waiting).unwrap();
    assert_rows(&card.names.0.page(EN), &["Waiting sign-in"]);
    assert_rows(
        &collection.saved_page(EN).unwrap().display.0,
        &["Already ticked", "Still open"],
    );
    assert!(matches!(
        collection.finish_save(retry.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert_eq!(collection.save_state(), Some(SaveState::Idle));
    assert!(collection.retry_save().is_none());
}

#[test]
fn checklist_saves_drains_same_computer_confirmations_after_read() {
    let mut collection = sign_in(1);
    let desktop = device('a');
    let read = collection.begin_read().unwrap().ticket;
    let first = correlation(1, 10, 4);
    let second = correlation(1, 11, 4);

    for (id, name) in [(first, "A"), (second, "B")] {
        assert!(matches!(
            collection.accept_confirmed(confirmation(id, &desktop, list(&[name]))),
            ConfirmOutcome::Accepted(None)
        ));
    }
    assert!(matches!(
        collection.accept_confirmed(confirmation(first, &device('b'), list(&["Duplicate"]))),
        ConfirmOutcome::Ignored
    ));
    assert!(collection.retry_save().is_none());

    let ReadOutcome::Applied(Some(save_a)) =
        collection.finish_read(read_reply(read, ReadValue::Empty))
    else {
        panic!("the successful read must start the first write");
    };
    assert_eq!(save_a.account, account(1));
    assert_eq!(collection.save_state(), Some(SaveState::Pending));
    assert_eq!(collection.read_state(), Some(ReadState::Empty));
    assert_eq!(
        sign_ins(&proposed(&save_a), &desktop),
        [("A".into(), false)]
    );
    assert!(collection.retry_save().is_none());

    let save_b = commit(&mut collection, &save_a, first).unwrap();
    assert_ne!(save_a.ticket, save_b.ticket);
    assert_eq!(collection.read_state(), Some(ReadState::Loaded));
    assert_eq!(
        sign_ins(&proposed(&save_b), &desktop),
        [("B".into(), false), ("A".into(), false)]
    );
    assert!(matches!(
        collection.finish_save(save_a.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(commit(&mut collection, &save_b, second).is_none());
    assert!(matches!(
        collection.finish_read(read_reply(read, ReadValue::Empty)),
        ReadOutcome::Ignored
    ));
    assert!(matches!(
        collection.accept_confirmed(confirmation(first, &desktop, list(&["Replay"]))),
        ConfirmOutcome::Ignored
    ));
    assert_eq!(collection.save_state(), Some(SaveState::Idle));
    assert_eq!(collection.read_state(), Some(ReadState::Loaded));
}

#[test]
fn checklist_saves_renews_from_last_committed_ticks_for_each_waiting_turn() {
    let desktop = device('a');
    let unrelated = device('b');
    let initial = correlation(1, 10, 4);
    let other = correlation(1, 11, 4);
    let first = correlation(1, 12, 4);
    let second = correlation(1, 13, 4);

    // Keep the fully ticked list open so renewal sees it before leaving prunes it.
    for (tick_second, expected_tail) in
        [(false, vec![("Still open".into(), false)]), (true, vec![])]
    {
        let mut collection = sign_in(1);
        let mut old = list(&["Again", "Still open"]);
        old.press(0);
        let ticket = collection.begin_read().unwrap().ticket;
        assert!(matches!(
            collection.finish_read(read_reply(ticket, stored([(desktop.clone(), old)]))),
            ReadOutcome::Applied(None)
        ));
        if tick_second {
            let language = Language::English;
            let open = collection.saved_reminders(language).remove(0).open;
            assert!(matches!(
                collection.open_saved(open),
                OpenOutcome::Opened(None)
            ));
            let row = collection
                .saved_page(language)
                .unwrap()
                .edits
                .unwrap()
                .rows
                .remove(1);
            let tick = collection.edit_saved(row).unwrap();
            assert!(matches!(
                collection.finish_save(tick.ticket, SaveResult::Committed),
                SaveOutcome::Edited { next: None }
            ));
        }

        let hold = accept_save(
            &mut collection,
            confirmation(other, &unrelated, list(&["Unrelated"])),
        );
        for (id, names) in [(first, &["Again", "New"][..]), (second, &["Last"][..])] {
            assert!(matches!(
                collection.accept_confirmed(confirmation(id, &desktop, list(names))),
                ConfirmOutcome::Accepted(None)
            ));
        }
        assert!(matches!(
            collection.accept_confirmed(confirmation(initial, "too-short", list(&["Not queued"]))),
            ConfirmOutcome::Ignored
        ));
        let hold_rows = sign_ins(&proposed(&hold), &desktop);
        assert_eq!(
            hold_rows,
            [("Again".into(), true), ("Still open".into(), tick_second)]
        );
        let first_save = commit(&mut collection, &hold, other).unwrap();
        let mut expected = vec![("Again".into(), false), ("New".into(), false)];
        expected.extend(expected_tail);
        assert_eq!(sign_ins(&proposed(&first_save), &desktop), expected);

        let second_save = commit(&mut collection, &first_save, first).unwrap();
        expected.insert(0, ("Last".into(), false));
        let after = proposed(&second_save);
        assert_eq!(sign_ins(&after, &desktop), expected);
        assert_eq!(sign_ins(&after, &unrelated), [("Unrelated".into(), false)]);
        assert_eq!(after.as_object().unwrap().len(), 2);
        assert!(commit(&mut collection, &second_save, second).is_none());
    }
}

#[test]
fn checklist_saves_prunes_left_completions_before_waiting_renewals() {
    let desktop = device('a');
    let other = device('b');
    let first = correlation(1, 10, 4);
    let second = correlation(1, 11, 4);
    let mut complete = list(&["Complete before read"]);
    complete.press(0);
    let mut partial = list(&["Still open", "Already ticked"]);
    partial.press(1);
    let expected_partial = [
        ("Still open".into(), false),
        ("Already ticked".into(), true),
    ];

    for fail_first in [false, true] {
        let mut collection = sign_in(1);
        let reader = collection.begin_read().unwrap().ticket;
        for (operation, items) in [
            (first, &["First", "Shared"][..]),
            (second, &["Second", "Shared"][..]),
        ] {
            assert!(matches!(
                collection.accept_confirmed(confirmation(operation, &desktop, list(items))),
                ConfirmOutcome::Accepted(None)
            ));
        }
        let ReadOutcome::Applied(Some(mut prune)) = collection.finish_read(read_reply(
            reader,
            stored([
                (desktop.clone(), complete.clone()),
                (other.clone(), partial.clone()),
            ]),
        )) else {
            panic!("initial read should prune the old completed list first");
        };
        let expected_prune = proposed(&prune);
        assert_eq!(expected_prune.as_object().unwrap().len(), 1);
        assert_eq!(sign_ins(&expected_prune, &other), expected_partial);
        if fail_first {
            assert!(matches!(
                collection.finish_save(prune.ticket, SaveResult::Failed),
                SaveOutcome::Failed
            ));
            assert_eq!(collection.save_state(), Some(SaveState::Failed));
            let retry = collection.retry_save().unwrap();
            assert_ne!(retry.ticket, prune.ticket);
            assert_eq!(proposed(&retry), expected_prune);
            assert!(matches!(
                collection.finish_save(prune.ticket, SaveResult::Committed),
                SaveOutcome::Ignored
            ));
            prune = retry;
        }
        let SaveOutcome::Edited {
            next: Some(save_first),
        } = collection.finish_save(prune.ticket, SaveResult::Committed)
        else {
            panic!("matching prune should start the first renewal");
        };
        let proposed_first = proposed(&save_first);
        assert_eq!(proposed_first.as_object().unwrap().len(), 2);
        assert_eq!(sign_ins(&proposed_first, &other), expected_partial);
        assert_eq!(
            sign_ins(&proposed_first, &desktop),
            [("First".into(), false), ("Shared".into(), false)]
        );
        let save_second = commit(&mut collection, &save_first, first).unwrap();
        let proposed_second = proposed(&save_second);
        assert_eq!(proposed_second.as_object().unwrap().len(), 2);
        assert_eq!(sign_ins(&proposed_second, &other), expected_partial);
        assert_eq!(
            sign_ins(&proposed_second, &desktop),
            [
                ("Second".into(), false),
                ("Shared".into(), false),
                ("First".into(), false)
            ]
        );
        assert!(commit(&mut collection, &save_second, second).is_none());
    }
}

#[test]
fn checklist_saves_matches_shared_occurrences_not_names_or_credential_ids() {
    let desktop = device('a');
    for occurrences in [1, 2] {
        let mut collection = sign_in(1);
        let mut items: Vec<_> = (0..occurrences)
            .map(|n| json!({"name": "Same", "domain": "credential", "kind": "account", "id": format!("discard-old-{n}")}))
            .collect();
        items.push(
            json!({"name": "Same", "domain": "credential", "kind": "api_key", "id": "discard-api"}),
        );
        let old = KeyList::new(COMPUTER, &json!({"items": items})).unwrap();
        let new = KeyList::new(
            COMPUTER,
            &json!({"items": [{"name": "Same", "domain": "credential", "kind": "account", "id": "discard-new"}]}),
        )
        .unwrap();
        let ticket = collection.begin_read().unwrap().ticket;
        assert!(matches!(
            collection.finish_read(read_reply(ticket, stored([(desktop.clone(), old)]))),
            ReadOutcome::Applied(None)
        ));
        let id = correlation(1, 10, 1);
        let save = accept_save(&mut collection, confirmation(id, &desktop, new));
        let bytes = save.bytes.0.as_deref().unwrap();
        assert!(!std::str::from_utf8(bytes).unwrap().contains("discard-"));
        let mut expected = vec![("Same".into(), "sign_in".into(), false); occurrences];
        expected.push(("Same".into(), "api_key".into(), false));
        assert_eq!(rows(&proposed(&save), &desktop), expected);
        assert!(commit(&mut collection, &save, id).is_none());
    }
}

#[test]
fn checklist_saves_survives_failed_read_and_explicitly_retries_first_failed_write() {
    let mut collection = sign_in(1);
    let first = correlation(1, 10, 4);
    let second = correlation(1, 10, 5);
    let third = correlation(1, 11, 4);
    let desktop = device('a');
    let read = collection.begin_read().unwrap().ticket;
    assert!(matches!(
        collection.accept_confirmed(confirmation(first, &desktop, list(&["First"]))),
        ConfirmOutcome::Accepted(None)
    ));
    assert!(matches!(
        collection.finish_read(read_reply(read, ReadValue::Failed)),
        ReadOutcome::Applied(None)
    ));
    assert_eq!(collection.read_state(), Some(ReadState::Failed));
    assert!(matches!(
        collection.accept_confirmed(confirmation(second, &desktop, list(&["Second"]))),
        ConfirmOutcome::Accepted(None)
    ));
    assert!(collection.retry_save().is_none());
    let reread = collection.begin_read().unwrap().ticket;
    let ReadOutcome::Applied(Some(failed)) =
        collection.finish_read(read_reply(reread, ReadValue::Empty))
    else {
        panic!("a fresh authenticated read must start the first save");
    };
    assert_eq!(
        sign_ins(&proposed(&failed), &desktop),
        [("First".into(), false)]
    );
    assert!(matches!(
        collection.finish_save(failed.ticket, SaveResult::Failed),
        SaveOutcome::Failed
    ));
    assert_eq!(collection.read_state(), Some(ReadState::Empty));
    assert_eq!(collection.save_state(), Some(SaveState::Failed));
    assert!(!collection.is_current_save(failed.ticket));
    assert!(matches!(
        collection.accept_confirmed(confirmation(third, &desktop, list(&["Third"]))),
        ConfirmOutcome::Accepted(None)
    ));
    assert!(matches!(
        collection.finish_read(read_reply(reread, ReadValue::Empty)),
        ReadOutcome::Ignored
    ));
    assert_eq!(collection.save_state(), Some(SaveState::Failed));

    let retry = collection.retry_save().unwrap();
    assert_ne!(retry.ticket, failed.ticket);
    assert_eq!(retry.bytes.0, failed.bytes.0);
    assert!(collection.retry_save().is_none());
    assert!(matches!(
        collection.finish_save(failed.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    let save_b = commit(&mut collection, &retry, first).unwrap();
    assert_eq!(
        sign_ins(&proposed(&save_b), &desktop),
        [("Second".into(), false), ("First".into(), false)]
    );
    let save_c = commit(&mut collection, &save_b, second).unwrap();
    assert_eq!(
        sign_ins(&proposed(&save_c), &desktop),
        [
            ("Third".into(), false),
            ("Second".into(), false),
            ("First".into(), false)
        ]
    );
    assert!(commit(&mut collection, &save_c, third).is_none());
    assert!(collection.retry_save().is_none());
}

#[test]
fn checklist_saves_bad_reads_never_install_or_write_a_waiting_confirmation() {
    let mut collection = sign_in(1);
    let desktop = device('a');
    let ended = collection.begin_read().unwrap().ticket;
    collection.set_account(Some(Account {
        lifetime: AccountLifetime(2),
        id: Private("synthetic-other-owner".to_owned()),
    }));
    collection.set_account(Some(account(3)));
    let wrong = collection.begin_read().unwrap().ticket;
    assert!(matches!(
        collection.accept_confirmed(confirmation(
            correlation(3, 10, 4),
            &desktop,
            list(&["Waiting"])
        )),
        ConfirmOutcome::Accepted(None)
    ));
    let valid = || stored([(desktop.clone(), list(&["Stored"]))]);
    assert!(matches!(
        collection.finish_read(read_reply(ended, valid())),
        ReadOutcome::Ignored
    ));
    assert!(matches!(
        collection.finish_read(ReadReply {
            ticket: wrong,
            owner: Private("synthetic-other-owner".to_owned()),
            value: valid(),
        }),
        ReadOutcome::Ignored
    ));
    assert!(matches!(
        collection.finish_read(read_reply(wrong, valid())),
        ReadOutcome::Ignored
    ));
    assert_eq!(collection.read_state(), Some(ReadState::Unread));
    assert_eq!(collection.save_state(), Some(SaveState::Idle));

    let malformed = collection.begin_read().unwrap().ticket;
    let ReadValue::Stored(Private(mut bytes)) = valid() else {
        panic!("expected stored bytes");
    };
    bytes.push(b' ');
    assert!(matches!(
        collection.finish_read(read_reply(malformed, ReadValue::Stored(Private(bytes)))),
        ReadOutcome::Applied(None)
    ));
    assert_eq!(collection.read_state(), Some(ReadState::Malformed));
    assert_eq!(collection.save_state(), Some(SaveState::Idle));
    assert!(collection.begin_read().is_none());
    assert!(collection.retry_save().is_none());
    assert!(matches!(
        collection.finish_read(read_reply(malformed, valid())),
        ReadOutcome::Ignored
    ));
    assert_eq!(collection.read_state(), Some(ReadState::Malformed));
}

// The fake caller has exclusive access to both collection and slot across the check and write.
fn write_if_current(
    collection: &ChecklistCollection,
    slot: &mut Option<Vec<u8>>,
    save: &SaveRequest,
) -> bool {
    if collection.is_current_save(save.ticket) {
        slot.clone_from(&save.bytes.0);
        true
    } else {
        false
    }
}

#[test]
fn checklist_saves_sign_out_revokes_delayed_writer_and_discards_waiting_lists() {
    let mut collection = sign_in(1);
    let desktop = device('a');
    let initial = correlation(1, 10, 4);
    let delayed = correlation(1, 11, 4);
    let waiting = correlation(1, 12, 4);
    let read = collection.begin_read().unwrap().ticket;
    let mut slot = None;
    assert!(matches!(
        collection.finish_read(read_reply(read, ReadValue::Empty)),
        ReadOutcome::Applied(None)
    ));

    let first = accept_save(
        &mut collection,
        confirmation(initial, &desktop, list(&["First"])),
    );
    assert!(write_if_current(&collection, &mut slot, &first));
    assert!(commit(&mut collection, &first, initial).is_none());
    let late = accept_save(
        &mut collection,
        confirmation(delayed, &desktop, list(&["Late"])),
    );
    assert!(matches!(
        collection.accept_confirmed(confirmation(waiting, &desktop, list(&["Discarded"]))),
        ConfirmOutcome::Accepted(None)
    ));
    let old_open = collection.confirmed_card(initial).unwrap().open;
    assert!(collection.confirmed_card(delayed).is_none());
    assert!(collection.confirmed_card(waiting).is_none());
    collection.set_account(None);
    assert_eq!(collection.read_state(), None);
    assert_eq!(collection.save_state(), None);
    assert!(collection.retry_save().is_none());
    assert!(
        slot.take().is_some(),
        "only the caller removes the prior slot"
    );
    assert!(!write_if_current(&collection, &mut slot, &late));
    assert!(slot.is_none());
    assert!(matches!(
        collection.finish_save(late.ticket, SaveResult::Failed),
        SaveOutcome::Ignored
    ));

    collection.set_account(Some(account(2)));
    assert!(matches!(
        collection.accept_confirmed(confirmation(waiting, &desktop, list(&["Stale lifetime"]))),
        ConfirmOutcome::Ignored
    ));
    let read = collection.begin_read().unwrap().ticket;
    assert!(matches!(
        collection.finish_read(read_reply(read, ReadValue::Empty)),
        ReadOutcome::Applied(None)
    ));
    let fresh = correlation(2, 11, 4);
    let latest = accept_save(
        &mut collection,
        confirmation(fresh, &desktop, list(&["Fresh"])),
    );
    assert_ne!(latest.ticket, late.ticket);
    assert!(!write_if_current(&collection, &mut slot, &late));
    assert!(slot.is_none());
    assert!(matches!(
        collection.finish_save(late.ticket, SaveResult::Committed),
        SaveOutcome::Ignored
    ));
    assert!(write_if_current(&collection, &mut slot, &latest));
    assert!(commit(&mut collection, &latest, fresh).is_none());
    for ended in [initial, delayed, waiting] {
        assert!(collection.confirmed_card(ended).is_none());
    }
    assert!(matches!(
        collection.open_saved(old_open),
        OpenOutcome::Ignored
    ));
    let persisted = serde_json::from_slice(slot.as_deref().unwrap()).unwrap();
    assert_eq!(sign_ins(&persisted, &desktop), [("Fresh".into(), false)]);
}

#[test]
fn checklist_saves_debug_redacts_confirmations_events_and_proposals() {
    let mut collection = sign_in(1);
    let desktop = device('a');
    let id = correlation(1, 10, 4);
    let next = correlation(1, 11, 4);
    let names = serde_json::from_str(include_str!("checklist-names.json")).unwrap();
    let value = confirmation(id, &desktop, KeyList::new(COMPUTER, &names).unwrap());
    let value_debug = format!("{value:?}");
    let read = collection.begin_read().unwrap().ticket;
    let accepted = collection.accept_confirmed(value);
    assert!(matches!(accepted, ConfirmOutcome::Accepted(None)));
    let read_outcome = collection.finish_read(read_reply(read, ReadValue::Empty));
    let read_debug = format!("{read_outcome:?}");
    let ReadOutcome::Applied(Some(save)) = read_outcome else {
        panic!("expected a pending save");
    };
    let bytes = save.bytes.0.as_ref().unwrap();
    let bytes_debug = format!("{bytes:?}");
    let json = std::str::from_utf8(bytes).unwrap();
    assert!(json.contains("build-key"));
    assert!(!json.contains("oauth:anthropic"));
    assert!(!json.contains(OWNER));
    let pending_debug = format!("{collection:?}");
    let queued = collection.accept_confirmed(confirmation(next, &desktop, list(&["Private next"])));
    assert!(matches!(queued, ConfirmOutcome::Accepted(None)));
    let outcome = collection.finish_save(save.ticket, SaveResult::Committed);
    assert!(matches!(outcome, SaveOutcome::Saved { next: Some(_), .. }));
    let card = collection.confirmed_card(id).unwrap();
    let card_debug = format!("{card:?}");
    let open_debug = format!("{:?}", card.open);

    for debug in [
        value_debug,
        read_debug,
        pending_debug,
        format!("{accepted:?}"),
        format!("{save:?}"),
        format!("{outcome:?}"),
        card_debug,
        open_debug,
        format!("{collection:?}"),
    ] {
        for marker in [
            "build-key",
            "Private next",
            OWNER,
            COMPUTER,
            &desktop,
            &bytes_debug,
            json,
        ] {
            assert!(!debug.contains(marker));
        }
    }
}
