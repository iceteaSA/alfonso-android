//! One seal goes to one vault. Only another tap in the open form may send it again.

use crate::support::*;

/// A new secret is on its way.
fn begun() -> (Secrets, SheetId, SavingId, Call) {
    let mut all = opened(2, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    let (id, call) = saves(&mut all, sheet, Values::Key(typed(KEY)), 0);
    (all, sheet, id, call)
}

fn stored() -> Vec<u8> {
    answer(json!({"status": "stored", "incarnation": incarnation(9)}))
}

fn already_stored() -> Vec<u8> {
    answer(json!({"status": "already_stored"}))
}

#[test]
fn what_is_stored_closes_the_form() {
    let (mut all, _, _, call) = begun();
    assert_eq!(form(&all).saving, Saving::Under);
    ends(&mut all, &call, &stored());
    assert_eq!(all.sheet(), None);
    let orders = all.orders();
    let _ = only_call(&orders, "secret.list");
}

#[test]
fn a_lost_answer_leaves_the_same_bytes() {
    let (mut all, _, id, call) = begun();
    all.ended(call.id, End::NotKnown, clocks(NOW));
    assert_eq!(form(&all).saving, Saving::Waits(Why::NoAnswer));
    assert_eq!(all.orders(), [], "nothing goes by itself");
    all.try_again(&id);
    let again = only_call(&all.orders(), "secret.deposit");
    assert_eq!(again.params, call.params);
    assert_eq!(params(&again)["deposit_id"], &*id.0);
    assert_ne!(again.id, call.id);
    ends(&mut all, &again, &already_stored());
    assert_eq!(all.sheet(), None);
}

/// The computer hasn't failed, so it isn't blamed.
#[test]
fn what_the_phone_could_not_write_down_says_so_and_can_go_again() {
    let (mut all, _, id, call) = begun();
    all.ended(call.id, End::NotStored, clocks(NOW));
    assert_eq!(form(&all).saving, Saving::Waits(Why::NotWritten));
    all.try_again(&id);
    let again = only_call(&all.orders(), "secret.deposit");
    assert_eq!(again.params, call.params);
}

#[test]
fn reopening_and_reconnect_never_send_a_deposit() {
    let (mut all, _, id, call) = begun();
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.open(NOW);
    assert_eq!(calls(&all.orders(), "secret.deposit"), []);
    all.session(&key(1), false, NOW);
    all.session(&key(1), true, NOW);
    assert_eq!(calls(&all.orders(), "secret.deposit"), []);
    all.session(&key(0), false, NOW);
    all.session(&key(0), true, NOW);
    assert_eq!(calls(&all.orders(), "secret.deposit"), []);
    all.try_again(&id);
    let again = only_call(&all.orders(), "secret.deposit");
    assert_eq!((again.computer, again.params), (key(0), call.params));
}

#[test]
fn moving_the_page_away_from_the_vault_ends_the_form() {
    let (mut all, _, id, call) = begun();
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.open(NOW);
    let orders = all.orders();
    all.ended(
        the_list_of_the_page(&all, &orders).id,
        End::NotKnown,
        clocks(NOW),
    );
    assert!(matches!(all.page(NOW).kept, Kept::At { computer, .. } if computer == at(1)));
    assert_eq!(all.sheet(), None);
    all.try_again(&id);
    assert_eq!(calls(&all.orders(), "secret.deposit"), []);
}

#[test]
fn closing_a_waiting_form_leaves_the_result_to_a_fresh_list() {
    let ends_with = |body: &[u8]| {
        let (mut all, sheet, id, call) = begun();
        all.ended(call.id, End::NotKnown, clocks(NOW));
        all.open(NOW);
        let old_orders = all.orders();
        let old = the_list_of_the_page(&all, &old_orders);
        all.dismiss(sheet);
        assert!(all.sheet().is_none());
        all.try_again(&id);
        let orders = all.orders();
        assert_eq!(calls(&orders, "secret.deposit"), []);
        ends(&mut all, &old, &github(&[], &[]));
        assert!(ended(&all).is_empty());
        ends(&mut all, &only_call(&orders, "secret.list"), body);
        ended(&all)
    };
    assert_eq!(ends_with(&github(&[], &[])), [Ended::NotSaved]);
    // It had arrived.
    assert_eq!(ends_with(&list(&[secret("map-api")], &[])), []);
}

#[test]
fn a_list_that_is_still_catching_up_cannot_say_the_secret_was_not_saved() {
    let (mut all, sheet, _, call) = begun();
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.dismiss(sheet);
    let list = only_call(&all.orders(), "secret.list");
    let catching_up =
        answer(json!({"mode": "fleet", "catch_up": {"complete": false}, "secrets": []}));
    ends(&mut all, &list, &catching_up);
    assert!(ended(&all).is_empty());
    all.open(NOW);
    has_list(&mut all, &github(&[], &[]));
    assert_eq!(ended(&all), [Ended::NotSaved]);
}

#[test]
fn a_closed_page_waits_for_the_next_opening_to_read_the_vault() {
    let (mut all, _, id, call) = begun();
    all.close();
    assert_eq!(all.orders(), [Order::Wipe, Order::Withdraw(call.id)]);
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.session(&key(0), false, NOW);
    all.session(&key(0), true, NOW);
    all.try_again(&id);
    assert_eq!(all.orders(), []);
    assert!(ended(&all).is_empty());

    all.open(NOW);
    assert!(ended(&all).is_empty());
    has_list(&mut all, &github(&[], &[]));
    assert_eq!(ended(&all), [Ended::NotSaved]);
}

#[test]
fn registration_never_sends_a_deposit_again() {
    let (mut all, _, id, call) = begun();
    ends(&mut all, &call, &refusal("phone_not_registered"));
    assert_eq!(all.orders(), [Order::Register(key(0))]);
    all.registered(&key(0), Ok(()), clocks(NOW + DAY));
    assert!(calls(&all.orders(), "secret.deposit").is_empty());
    all.try_again(&id);
    let sent = only_call(&all.orders(), "secret.deposit");
    assert_eq!((sent.computer, sent.params), (call.computer, call.params));
}

/// "Start over" throws the bytes away first. Only then the list is read, and the form is there again without the key.
#[test]
fn starting_over_takes_the_bytes_away_first() {
    let (mut all, sheet, id, call) = begun();
    all.start_over(&id);
    assert_eq!(all.orders(), [], "it's on its way");
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.start_over(&id);
    all.try_again(&id);
    let page = form(&all);
    assert_eq!((page.id, page.saving), (sheet, Saving::Editing(None)));
    assert_eq!(&*page.name.text, "map-api");
    assert!(!page.sealed[0].is_filled && !page.can_save);
    // The first try had arrived.
    has_list(&mut all, &list(&[secret("map-api")], &[]));
    let taken = Some(TextTrouble::Name(NameTrouble::Taken));
    assert_eq!(form(&all).name.trouble, taken);
}

#[test]
fn a_refusal_for_good_leaves_everything_but_the_value() {
    for (code, why) in [
        ("name_exists", Why::NameTaken),
        ("not_found", Why::SealNotOpened),
        ("deposit_conflict", Why::DeletedSince),
        ("secret_multi_host_disabled", Why::NoSeveral),
        ("secret_basic_auth_disabled", Why::NoSignIn),
        ("secret_local_programs_disabled", Why::NoSudo),
        ("limit_exceeded", Why::TooLong),
        ("invalid_params", Why::Refused),
        ("of_tomorrow", Why::Other(Some(text("of_tomorrow")))),
    ] {
        let (mut all, _, _, call) = begun();
        ends(&mut all, &call, &refusal(code));
        let page = form(&all);
        assert_eq!(page.saving, Saving::Editing(Some(why)), "{code}");
        assert_eq!(&*page.name.text, "map-api");
        assert_eq!(&*page.addresses[0].address.text, "api.example.com");
        assert!(!page.sealed[0].is_filled);
        let orders = all.orders();
        assert_eq!(calls(&orders, "secret.deposit"), []);
        let _ = only_call(&orders, "secret.list");
    }
    for (body, why) in [
        (refusal("secret_setup_incomplete"), Why::NotReady),
        (refusal("store_error"), Why::NoAnswer),
    ] {
        let (mut all, _, _, call) = begun();
        ends(&mut all, &call, &body);
        assert_eq!(form(&all).saving, Saving::Waits(why));
        assert_eq!(all.orders(), [], "the bytes stay");
    }
}

/// No vault 0.7.0 recording of `secret.deposit` refusing because sharing is switched off is available yet.
#[test]
fn a_permanent_sync_setting_refusal_does_not_keep_bytes_to_try_again() {
    let (mut all, _, id, call) = begun();
    let no = answer(
        json!({"error": {"code": "sync_not_ready", "class": "permanent",
        "reason": "secrets_sync_off", "message": "Turn on secret sharing."}}),
    );
    ends(&mut all, &call, &no);
    assert_eq!(
        form(&all).saving,
        Saving::Editing(Some(Why::SyncDisabled {
            message: Some("Turn on secret sharing.".into()),
        }))
    );
    all.try_again(&id);
    assert!(calls(&all.orders(), "secret.deposit").is_empty());

    let (mut all, _, id, call) = begun();
    let no = answer(
        json!({"error": {"code": "sync_not_ready", "class": "transient",
        "reason": "secrets_sync_off", "message": "Turn on secret sharing."}}),
    );
    ends(&mut all, &call, &no);
    assert_eq!(form(&all).saving, Saving::Waits(Why::SyncOff));
    all.try_again(&id);
    assert_eq!(
        only_call(&all.orders(), "secret.deposit").params,
        call.params
    );
}

#[test]
fn the_name_that_was_taken_meanwhile_can_be_changed() {
    let (mut all, sheet, _, call) = begun();
    ends(&mut all, &call, &refusal("name_exists"));
    let _ = all.orders();
    all.edit(sheet, Edit::Name("map-api-2".into()));
    types(&mut all, sheet, Field::Key, KEY);
    assert_eq!(form(&all).saving, Saving::Editing(None));
    all.save(sheet, [7; 10], NOW);
    let (new, _) = to_seal(&mut all, 0);
    // Another saving is another deposit to the vault.
    assert_ne!(&*new.0, "01HF7YAT000000000000000001");
}

/// Until the seal is made, a failure costs nothing: the key stays in its field.
#[test]
fn before_the_seal_the_value_stays() {
    for end in [
        End::NotKnown,
        End::Refused("module_warming"),
        End::Answer(&refusal("secret_setup_incomplete")),
        End::Answer(&keys(1)),
    ] {
        let mut all = opened(2, &github(&[], &[]));
        let sheet = filled(&mut all, "map-api");
        all.save(sheet, FIRST, NOW);
        let call = only_call(&all.orders(), "secret.deposit_keys");
        all.ended(call.id, end, clocks(NOW));
        let page = form(&all);
        assert!(matches!(page.saving, Saving::Editing(Some(_))), "{end:?}");
        assert!(page.sealed[0].is_filled && page.can_save, "{end:?}");
        assert_eq!(all.orders(), [], "{end:?}");
    }
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    let (id, to_seal) = to_seal(&mut all, 0);
    let refused = seals(&to_seal, Values::Key(typed("too short")));
    let trouble = ValueTrouble::TooShort { least: 16 };
    assert_eq!(refused, Err(CantSeal::Field(Field::Key, trouble)));
    all.sealed(&id, refused);
    assert_eq!(
        form(&all).saving,
        Saving::Editing(Some(Why::Unusable(Some(trouble))))
    );
    assert_eq!(all.orders(), []);
}

#[test]
fn one_saving_has_one_seal() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    all.save(sheet, [8; 10], NOW);
    let (id, to_seal) = to_seal(&mut all, 0);
    let sealed = || seals(&to_seal, Values::Key(typed(KEY)));
    all.sealed(&id, sealed());
    assert!(matches!(&all.orders()[..], [Order::Wipe, Order::Change(_)]));
    all.sealed(&id, sealed());
    assert_eq!(all.orders(), []);
}

#[test]
fn closing_before_a_seal_finishes_prevents_a_deposit() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    let (id, to_seal) = to_seal(&mut all, 0);
    all.dismiss(sheet);
    assert_eq!(all.orders(), [Order::Wipe]);
    all.sealed(&id, seals(&to_seal, Values::Key(typed(KEY))));
    assert_eq!(all.orders(), []);
}

#[test]
fn closing_with_a_queued_attempt_withdraws_it() {
    let (mut all, sheet, id, call) = begun();
    assert!(all.may_dispatch(call.id));
    all.dismiss(sheet);
    assert!(!all.may_dispatch(call.id));
    assert_eq!(all.orders(), [Order::Wipe, Order::Withdraw(call.id)]);
    all.ended(call.id, End::NotSent, clocks(NOW));
    all.try_again(&id);
    assert_eq!(all.orders(), []);
    assert!(ended(&all).is_empty());
}

#[test]
fn closing_while_it_is_on_its_way_does_not_ignore_a_refusal() {
    let (mut all, sheet, _, call) = begun();
    all.dismiss(sheet);
    assert_eq!(all.orders(), [Order::Wipe, Order::Withdraw(call.id)]);
    // Its name is taken while it's under way.
    let other = all.open_form().unwrap();
    all.edit(other, Edit::Name("map-api".into()));
    let taken = Some(TextTrouble::Name(NameTrouble::Taken));
    assert_eq!(form(&all).name.trouble, taken);
    ends(&mut all, &call, &refusal("name_exists"));
    assert_eq!(ended(&all), [Ended::SavingRefused(Why::NameTaken)]);
    assert_eq!(form(&all).id, other);
}

#[test]
fn closing_while_it_is_on_its_way_waits_for_success_or_a_new_list_after_loss() {
    for (end, expect_missing) in [(End::Answer(&stored()), false), (End::NotKnown, true)] {
        let (mut all, sheet, _, call) = begun();
        all.open(NOW);
        all.dismiss(sheet);
        let orders = all.orders();
        let old = the_list_of_the_page(&all, &orders);
        ends(&mut all, &old, &github(&[], &[]));
        assert!(ended(&all).is_empty());
        assert!(calls(&all.orders(), "secret.list").is_empty());

        all.ended(call.id, end, clocks(NOW));
        let list = only_call(&all.orders(), "secret.list");
        assert!(ended(&all).is_empty());
        ends(&mut all, &list, &github(&[], &[]));
        assert_eq!(ended(&all).contains(&Ended::NotSaved), expect_missing);
    }
}

#[test]
fn a_locked_phone_leaves_the_form_without_the_value() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    let call = only_call(&all.orders(), "secret.deposit_keys");
    all.wiped();
    let page = form(&all);
    assert_eq!(
        (&*page.name.text, page.sealed[0].is_filled),
        ("map-api", false)
    );
    assert_eq!(page.saving, Saving::Editing(None));
    ends(&mut all, &call, &keys(0));
    assert_eq!(all.orders(), []);
}

#[test]
fn a_service_key_file_keeps_its_last_line_break() {
    let mut all = paired(1);
    let sheet = all
        .open_service(&key(0), "test_service", "install:one")
        .unwrap();
    let describe = only_call(&all.orders(), "connect.describe");
    ends(
        &mut all,
        &describe,
        &answer(json!({"providers": {"test_service": {
            "display_name": "Test Service", "mode": "key", "fields": [{"name": "private_key", "kind": "file", "max_bytes": 4096}],
        }}})),
    );
    let field = service(&all).sealed[0].field.clone();
    let value = "line one\r\nline two\n";
    types(&mut all, sheet, field.clone(), value);
    let Field::Part(part) = field else {
        panic!("a field of the service")
    };
    let (_, call) = saves(
        &mut all,
        sheet,
        Values::Fields(vec![(part, typed(value))]),
        0,
    );
    let made = params(&call);
    let bound_to = json!({
        "connect_ref": "install:one", "deposit_id": made["deposit_id"], "member_id": vault(0), "provider": "test_service",
    });
    assert_eq!(
        opens(&made, "ck-key-deposit/v1", bound_to.to_string().as_bytes()),
        Some(br#"{"private_key":"line one\r\nline two\n"}"#.to_vec())
    );
}

fn begun_service() -> (Secrets, SheetId, SavingId, Call) {
    let mut all = opened(2, &github(&[], &[]));
    let sheet = all.open_service(&key(1), "openai", "install:one").unwrap();
    let describe = only_call(&all.orders(), "connect.describe");
    ends(&mut all, &describe, &crate::recorded::about_the_services());
    let field = service(&all).sealed[0].field.clone();
    types(&mut all, sheet, field.clone(), KEY);
    let Field::Part(part) = field else {
        panic!("a service field")
    };
    let (id, call) = saves(&mut all, sheet, Values::Fields(vec![(part, typed(KEY))]), 1);
    (all, sheet, id, call)
}

#[test]
fn a_service_store_error_can_be_retried_only_in_the_open_form() {
    for end in [
        End::Refused("store_error"),
        End::Answer(&refusal("store_error")),
    ] {
        let (mut all, _, id, call) = begun_service();
        all.ended(call.id, end, clocks(NOW));
        assert_eq!(service(&all).saving, Saving::Waits(Why::NoAnswer));
        all.session(&key(1), false, NOW);
        all.session(&key(1), true, NOW);
        all.open(NOW);
        assert!(calls(&all.orders(), "key.deposit").is_empty());
        all.try_again(&id);
        let retry = only_call(&all.orders(), "key.deposit");
        assert_eq!(
            (&retry.computer, &retry.params),
            (&call.computer, &call.params)
        );
        ends(&mut all, &retry, &already_stored());
        assert!(service(&all).is_saved);
    }
}

#[test]
fn a_closed_service_form_refreshes_the_same_vault_without_claiming_absence() {
    let (mut all, sheet, id, call) = begun_service();
    all.dismiss(sheet);
    assert_eq!(all.orders(), [Order::Wipe, Order::Withdraw(call.id)]);
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.try_again(&id);
    let orders = all.orders();
    assert!(calls(&orders, "key.deposit").is_empty());
    let list = only_call(&orders, "connectors.list");
    assert_eq!(list.computer, key(1));
    ends(&mut all, &list, &answer(json!({"rows": []})));
    assert!(ended(&all).is_empty());
}

#[test]
fn a_service_says_its_fields_and_its_note() {
    let mut all = paired(1);
    let sheet = all.open_service(&key(0), "google", "install:one").unwrap();
    let call = only_call(&all.orders(), "connect.describe");
    assert_eq!(params(&call), json!({"providers": ["google"]}));
    ends(&mut all, &call, &crate::recorded::about_the_services());
    let about = service(&all).about.unwrap();
    assert_eq!(&*about.name, "Google AI Studio (API Key)");
    let page = "https://aistudio.google.com/apikey";
    assert_eq!(about.key_page.as_deref(), Some(page));
    assert!(about.note.is_some());
    assert!(!service(&all).sealed[0].is_plain);
    all.save(sheet, FIRST, NOW);
    assert_eq!(all.orders(), [], "nothing is typed yet");

    let several = answer(json!({"providers": {"appstoreconnect": {
        "display_name": "App Store Connect", "mode": "key", "connected": false,
        "fields": [
            {"name": "issuer_id", "label": "Issuer ID", "kind": "text", "max_bytes": 36},
            {"name": "private_key", "label": "Private key (.p8)", "kind": "file", "max_bytes": 4096},
            {"name": "token", "kind": "secret"},
            {"name": "other", "kind": "future_format"},
        ],
    }}}));
    let sheet = all
        .open_service(&key(0), "appstoreconnect", "install:two")
        .unwrap();
    let call = only_call(&all.orders(), "connect.describe");
    ends(&mut all, &call, &several);
    let page = service(&all);
    assert_eq!(page.about.unwrap().note, None);
    assert_eq!(page.sealed[1].label, Some(text("Private key (.p8)")));
    assert_eq!(
        page.sealed
            .iter()
            .map(|one| (one.is_a_file, one.is_plain))
            .collect::<Vec<_>>(),
        [(false, true), (true, false), (false, false), (false, false)]
    );
    types(
        &mut all,
        sheet,
        page.sealed[0].field.clone(),
        &"0".repeat(37),
    );
    let trouble = Some(ValueTrouble::TooLong { most: 36 });
    assert_eq!(service(&all).sealed[0].trouble, trouble);
    assert!(!service(&all).can_save);

    // One that signs in by itself has no key, and one that the vault doesn't know has none either.
    for about in [
        json!({"unknown": true}),
        json!({"display_name": "Ada", "mode": "browser", "connected": false}),
    ] {
        let mut all = paired(1);
        let _ = all.open_service(&key(0), "other", "install:one").unwrap();
        let call = only_call(&all.orders(), "connect.describe");
        ends(
            &mut all,
            &call,
            &answer(json!({"providers": {"other": about}})),
        );
        assert_eq!(service(&all).trouble, Some(Why::NoSuchService));
    }
}

/// The key of a service goes to the vault of the automation's own computer, wherever the page of the secrets is.
#[test]
fn a_service_belongs_to_its_computer() {
    let mut all = opened(2, &github(&[], &[]));
    let sheet = all.open_service(&key(1), "openai", "install:one").unwrap();
    let call = only_call(&all.orders(), "connect.describe");
    ends(&mut all, &call, &crate::recorded::about_the_services());
    let field = service(&all).sealed[0].field.clone();
    types(&mut all, sheet, field.clone(), " \tsk-any\n ");
    all.close();
    let Field::Part(part) = field else {
        panic!("a field of the service");
    };
    let values = Values::Fields(vec![(part, typed(" \tsk-any\n "))]);
    let (_, call) = saves(&mut all, sheet, values, 1);
    assert_eq!((&call.computer, call.operation), (&key(1), "key.deposit"));
    let made = params(&call);
    let bound_to = json!({
        "connect_ref": "install:one", "deposit_id": made["deposit_id"], "member_id": vault(1), "provider": "openai",
    });
    // The vault trims it. The phone seals what was typed.
    let plain = json!({"key": " \tsk-any\n "}).to_string().into_bytes();
    assert_eq!(
        opens(&made, "ck-key-deposit/v1", bound_to.to_string().as_bytes()),
        Some(plain)
    );
    assert_eq!(
        opens(&made, SECRET_INFO, bound_to.to_string().as_bytes()),
        None
    );
    ends(
        &mut all,
        &call,
        &answer(json!({"id": "apikey:openai", "incarnation": incarnation(3)})),
    );
    assert!(service(&all).is_saved);
}

/// No vault 0.7.0 recording of `connect.describe` with `media_choice` is available yet.
#[test]
fn the_service_form_warns_about_media_only_when_the_vault_says_so() {
    for (choice, expected) in [
        (Some(json!(true)), true),
        (Some(json!(false)), false),
        (Some(json!("true")), false),
        (Some(json!(null)), false),
        (None, false),
    ] {
        let mut all = opened(1, &github(&[], &[]));
        all.open_service(&key(0), "openai", "install:one").unwrap();
        let call = only_call(&all.orders(), "connect.describe");
        let mut row = json!({"mode": "key", "display_name": "OpenAI"});
        if let Some(choice) = choice {
            row["media_choice"] = choice;
        }
        ends(
            &mut all,
            &call,
            &answer(json!({"providers": {"openai": row}})),
        );
        assert_eq!(service(&all).about.unwrap().media_choice, expected, "{row}");
    }
}
