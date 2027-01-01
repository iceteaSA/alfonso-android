//! Changing the websites of a saved key, and the key itself. What the vault has recorded goes through the real page, and the vault opens
//! what was sealed.

use key_edit::{Blocked, Said as Tried};
use sentences::text as words;

use crate::{recorded::sample, support::*};

fn recording(name: &str) -> Value {
    sample(&format!("secret-edit-v1/{name}.json"))
}

fn vault_that_edits() -> Computer {
    Computer {
        edits_keys: Some(true),
        ..computer(0)
    }
}

/// A key as such a vault lists it.
fn row(name: &str, more: Value) -> Value {
    let row = with(
        secret(name),
        json!({"revision": 1, "edit_keeps": {"permissions": 3, "automations": 1}}),
    );
    with(row, more)
}

fn on_list(rows: &[Value]) -> Secrets {
    let mut all = Secrets::new();
    all.set_computers(vec![vault_that_edits()], NOW);
    all.session(&key(0), true, NOW);
    all.open(NOW);
    let home = only_call(&all.orders(), "secret.home");
    ends(&mut all, &home, &shared_home());
    has_list(&mut all, &list(rows, &[]));
    assert_eq!(all.orders(), []);
    all
}

fn page_of(all: &Secrets) -> EditPage {
    match all.sheet() {
        Some(Sheet::Edit(page)) => *page,
        other => panic!("no page of a key: {other:?}"),
    }
}

fn opens_page(all: &mut Secrets, name: &str) {
    let key = card(all, name).key;
    all.press_edit(&key).expect("the card offers it");
}

/// On the page of the only key in this list.
fn on_page(row: Value) -> Secrets {
    let name = row["name"].as_str().unwrap().to_owned();
    let mut all = on_list(&[row]);
    opens_page(&mut all, &name);
    all
}

fn does(all: &mut Secrets, what: OnEdit) {
    let seen = page_of(all).seen;
    all.on_edit(seen, what, FIRST, NOW);
}

fn writes(all: &mut Secrets, at: usize, text: &str) {
    let field = page_of(all).fields[at].id;
    does(all, OnEdit::Website(field, text.into()));
}

fn texts(all: &Secrets) -> Vec<String> {
    let fields = page_of(all).page.websites;
    fields.into_iter().map(|field| field.text).collect()
}

fn ids(all: &Secrets) -> Vec<FieldId> {
    page_of(all).fields.iter().map(|field| field.id).collect()
}

/// This stands in the field for the new value now.
fn types_new(all: &mut Secrets, value: &str) {
    let sheet = page_of(all).seen.sheet;
    let kind = all.takes_new_value(sheet).expect("the field is there");
    all.new_value_looks(sheet, look_at_new(&typed(value), kind));
}

fn changes_of(orders: &[Order]) -> Vec<Call> {
    let calls = orders.iter().filter_map(|order| match order {
        Order::Change(call) => Some(call.clone()),
        _ => None,
    });
    calls.collect()
}

fn only_change(all: &mut Secrets) -> Call {
    let mut calls = changes_of(&all.orders());
    assert_eq!(calls.len(), 1);
    let call = calls.remove(0);
    assert!(call.asks_person && all.may_dispatch(call.id));
    call
}

fn saves_websites(all: &mut Secrets) -> Call {
    does(all, OnEdit::SaveWebsites);
    only_change(all)
}

fn opens_field(all: &mut Secrets, value: &str) {
    does(all, OnEdit::Replace);
    types_new(all, value);
}

/// The person presses "Replace key", and the caller seals this value.
fn replaces(all: &mut Secrets, value: Values) -> Call {
    does(all, OnEdit::ReplaceKey);
    seals_it(all, value)
}

fn seals_it(all: &mut Secrets, value: Values) -> Call {
    let (id, to_seal) = to_seal(all, 0);
    assert!(all.seals_new_value(&id).is_some());
    all.sealed(&id, Ok(seals(&to_seal, value).expect("it can be sealed")));
    only_change(all)
}

fn new_key() -> Values {
    Values::Key(typed(KEY))
}

fn new_password(password: &str) -> Values {
    Values::Login {
        user: typed(""),
        password: typed(password),
        link: typed(""),
    }
}

fn is_lost(all: &mut Secrets, call: &Call) {
    all.ended(call.id, End::NotKnown, clocks(NOW));
}

/// The id of a recording, as the time and the ten bytes that it's made of.
fn made_of(id: &str) -> ([u8; 10], Millis) {
    let signs = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let place = |sign: u8| signs.iter().position(|other| *other == sign).unwrap() as u128;
    let number = id.bytes().fold(0_u128, |all, sign| all << 5 | place(sign));
    let random = number.to_be_bytes()[6..].try_into().unwrap();
    (random, i64::try_from(number >> 80).unwrap())
}

fn said_of(button: &key_edit::Button) -> Vec<String> {
    let lines = button.lines.iter().chain(&button.why);
    lines.map(words).collect()
}

// The recordings

#[test]
fn new_websites_go_out_as_recorded() {
    let recorded = recording("phone-scope");
    let sent = &recorded["params"];
    let old = json!({
        "host": "x.test", "incarnation": sent["incarnation"], "revision": sent["revision"],
    });
    let mut all = on_page(row("deploy-key", old));
    writes(&mut all, 0, "https://x.test/reports");
    let (random, now) = made_of(sent["edit_id"].as_str().unwrap());
    all.on_edit(page_of(&all).seen, OnEdit::SaveWebsites, random, now);
    let call = only_change(&mut all);
    assert_eq!(call.operation, recorded["method"].as_str().unwrap());
    assert_eq!(params(&call), *sent);
    assert!(page_of(&all).page.save_websites.under_way);

    ends(&mut all, &call, &answer(recorded["result"].clone()));
    let page = page_of(&all);
    assert_eq!(page.page.save_websites.last_try, Tried::Done);
    assert!(!page.has_typed);
    // The list is read once, and nothing else happens.
    let orders = all.orders();
    assert_eq!(changes_of(&orders), []);
    let new = json!({
        "host": "x.test", "path_prefix": "/reports", "incarnation": sent["incarnation"], "revision": 2,
    });
    let reading = only_call(&orders, "secret.list");
    ends(&mut all, &reading, &list(&[row("deploy-key", new)], &[]));
    assert_eq!(texts(&all), ["x.test/reports"]);
    assert_eq!(all.orders(), []);
}

#[test]
fn a_new_key_goes_out_as_recorded_and_again_with_the_same_bytes() {
    let recorded = recording("phone-value");
    let sent = &recorded["params"];
    let old = json!({
        "host": sent["host"], "location": sent["location"], "revision": sent["replaces"]["revision"],
        "incarnation": sent["replaces"]["incarnation"],
    });
    let its_vault = Computer {
        vault: sent["member_id"].as_str().unwrap().into(),
        ..vault_that_edits()
    };
    let mut all = Secrets::new();
    all.set_computers(vec![its_vault], NOW);
    all.session(&key(0), true, NOW);
    all.open(NOW);
    let home = only_call(&all.orders(), "secret.home");
    ends(&mut all, &home, &shared_home());
    has_list(&mut all, &list(&[row("deploy-key", old)], &[]));
    opens_page(&mut all, "deploy-key");
    opens_field(&mut all, KEY);
    let (random, now) = made_of(sent["deposit_id"].as_str().unwrap());
    all.on_edit(page_of(&all).seen, OnEdit::ReplaceKey, random, now);
    let keys: Value = serde_json::from_slice(&keys(0)).unwrap();
    let keys = with(
        keys["result"].clone(),
        json!({"member_id": sent["member_id"]}),
    );
    let asked = only_call(&all.orders(), "secret.deposit_keys");
    ends(&mut all, &asked, &answer(keys));
    let [Order::Seal(id, to_seal)] = &all.orders()[..] else {
        panic!("it's sealed");
    };
    all.sealed(id, seals(to_seal, new_key()));
    let first = only_change(&mut all);
    assert_eq!(first.operation, recorded["method"].as_str().unwrap());
    let opaque = json!({"enc_b64url": "<opaque>", "ciphertext_b64url": "<opaque>"});
    assert_eq!(with(params(&first), opaque), *sent);

    is_lost(&mut all, &first);
    all.orders();
    does(&mut all, OnEdit::ReplaceKey);
    let again = only_change(&mut all);
    assert_eq!(again.params, first.params);
    ends(
        &mut all,
        &again,
        &answer(recorded["repeat"]["result"].clone()),
    );
    let page = page_of(&all);
    assert!(!page.page.replace_open && !page.is_filled);
    assert_eq!(page.page.replace_key.last_try, Tried::Done);
    assert!(all.orders().contains(&Order::Wipe));
}

#[test]
fn the_seal_of_a_new_key_is_bound_to_the_recorded_bytes() {
    let mut had_items = 0;
    for case in recording("deposit-aad").as_array().unwrap() {
        let sent = &case["params"];
        let its = &sent["replaces"];
        let mut old = json!({
            "host": sent["host"], "path_prefix": sent["path_prefix"], "location": sent["location"],
            "incarnation": its["incarnation"], "revision": its["revision"],
        });
        let mut ascending = its.clone();
        if let Some(items) = its.get("items") {
            old["sync"] = json!({"items": items});
            let mut items = items.as_array().unwrap().clone();
            items.sort_by_key(|item| item["item_id"].as_str().unwrap().to_owned());
            ascending["items"] = items.into();
            had_items += 1;
        }
        let mut all = on_page(row(sent["name"].as_str().unwrap(), old));
        opens_field(&mut all, &format!(" {KEY}\n"));
        let sealed = params(&replaces(
            &mut all,
            Values::Key(typed(&format!(" {KEY}\n"))),
        ));
        let bound = decode(&case["aad_b64url"]);
        assert_eq!(
            opens(&sealed, SECRET_INFO, &bound),
            Some(framed(&["ck-secret-deposit-plaintext/v1", KEY])),
        );
        for (name, value) in sent.as_object().unwrap() {
            let wanted = if name == "replaces" {
                &ascending
            } else {
                value
            };
            assert_eq!(sealed[name], *wanted, "{name}");
        }
    }
    assert_eq!(had_items, 1);
}

/// The user name and the codes stay as they are, because they're sent empty.
#[test]
fn a_new_password_is_laid_out_as_recorded() {
    let recorded = decode(&recording("desktop-login-value")["params"]["material_b64url"]);
    let password = "second-fixture-password";
    let old = json!({
        "kind": "site_login", "origin": "https://shop.example.com", "revision": 4,
    });
    let mut login = row("studio-login", old);
    for name in ["host", "location"] {
        login.as_object_mut().unwrap().remove(name);
    }
    let mut all = on_page(login);
    opens_field(&mut all, password);
    let sealed = params(&replaces(&mut all, new_password(password)));
    let bound = framed(&[
        "claustrum/secret-deposit-replace/v1",
        "ck-secret-deposit-aad/v1",
        sealed["deposit_id"].as_str().unwrap(),
        &vault(0),
        "studio-login",
        "site_login",
        "https://shop.example.com",
        &incarnation(1),
        "4",
        "0",
    ]);
    assert_eq!(opens(&sealed, SECRET_INFO, &bound), Some(recorded));
}

/// Every refusal that a phone can get says what is the matter, and what was typed is still there. A "no" of the person needs no words.
#[test]
fn every_recorded_refusal_leaves_the_draft_and_a_sentence() {
    let refusals = recording("refusals");
    let mut seen = 0;
    for (name, body) in refusals.as_object().unwrap() {
        if name.ends_with("set_this_computer_only") {
            continue;
        }
        let ends_with = |all: &mut Secrets, call: &Call| match body.is_null() {
            true => is_lost(all, call),
            false => _ = all.ended(call.id, End::Answer(&answer(body.clone())), clocks(NOW)),
        };
        let mut all = on_page(row("deploy-key", json!({})));
        writes(&mut all, 0, "api.example.com/v2");
        let call = saves_websites(&mut all);
        ends_with(&mut all, &call);
        is_still_there(&mut all, name);
        let page = page_of(&all);
        assert_eq!(texts(&all), ["api.example.com/v2"], "{name}");
        assert!(page.has_typed, "{name}");
        let says = said_of(&page.page.save_websites);
        assert_eq!(says.is_empty(), name == "declined", "{name}: {says:?}");

        let mut all = on_page(row("deploy-key", json!({})));
        opens_field(&mut all, KEY);
        let call = replaces(&mut all, new_key());
        ends_with(&mut all, &call);
        is_still_there(&mut all, name);
        let page = page_of(&all);
        assert!(page.page.replace_open && page.is_filled, "{name}");
        let says = said_of(&page.page.replace_key);
        assert_eq!(says.is_empty(), name == "declined", "{name}: {says:?}");
        seen += 1;
    }
    assert_eq!(seen, 26);
}

/// The list is read after a refusal, and nothing else happens by itself. The value in the field isn't overwritten.
fn is_still_there(all: &mut Secrets, name: &str) {
    let orders = all.orders();
    assert_eq!(changes_of(&orders), [], "{name}");
    assert!(!orders.contains(&Order::Wipe), "{name}");
    // A vault that refuses for different values lists them, too.
    let more = match name {
        "conflicting_live_values" => json!({"sync_conflict": {"items": []}}),
        _ => json!({}),
    };
    for call in calls(&orders, "secret.list") {
        ends(all, &call, &list(&[row("deploy-key", more.clone())], &[]));
    }
    assert_eq!(changes_of(&all.orders()), [], "{name}");
}

#[test]
fn a_change_from_elsewhere_comes_with_its_row_and_the_draft_stays() {
    let mut all = on_page(row("deploy-key", json!({})));
    writes(&mut all, 0, "new.example.com");
    let call = saves_websites(&mut all);
    let now = row(
        "deploy-key",
        json!({"host": "other.example.com", "revision": 5}),
    );
    let refused = json!({"error": {"code": "row_changed", "class": "permanent", "row": now}});
    ends(&mut all, &call, &answer(refused));
    let page = page_of(&all).page;
    assert_eq!(texts(&all), ["new.example.com"]);
    assert_eq!(page.save_websites.last_try, Tried::Changed);
    assert_eq!(
        page.current_websites,
        Some(vec!["other.example.com".to_owned()])
    );
    // The next press is about the row as it is now.
    let next = params(&saves_websites(&mut all));
    assert_eq!(next["revision"], 5);
    assert_ne!(next["edit_id"], params(&call)["edit_id"]);
}

#[test]
fn a_card_says_which_computers_wait() {
    let recorded = |sample: &Value, name: &str| {
        let more = json!({"incarnation": incarnation(7), "host": "ci.example.com"});
        let list = on_list(&[with(row("reports", more), sample[name].clone())]);
        let card = card(&list, "reports");
        let lines: Vec<String> = card.on_the_way.iter().map(words).collect();
        (lines, card.edit.expect("it's a key").can)
    };
    let waits = recording("list-awaits");
    assert_eq!(recorded(&waits, "before"), (vec![], true));
    let line = "Changing… Waiting for \u{2068}Travel vault\u{2069}.";
    let (lines, can) = recorded(&waits, "waiting");
    assert_eq!(lines.len(), 1);
    assert_eq!(without_marks(&lines[0]), without_marks(line));
    assert!(!can);
    assert_eq!(recorded(&waits, "after"), (vec![], true));
    let behind = recording("list-behind");
    let (lines, can) = recorded(&behind, "before");
    assert_eq!(
        without_marks(&lines[0]),
        "Another computer still has the old one."
    );
    assert!(can);
    assert_eq!(recorded(&behind, "after"), (vec![], true));
}

/// Without the invisible marks around a name.
fn without_marks(text: &str) -> String {
    let is_mark = |sign: &char| matches!(sign, '\u{2066}'..='\u{2069}');
    text.chars().filter(|sign| !is_mark(sign)).collect()
}

#[test]
fn a_permission_names_the_websites_that_it_still_covers() {
    let covers = |fleet: Value| {
        let row = row("reporting", json!({"fleet_grants": [fleet]}));
        let covers = only_row(&on_list(&[row])).covers;
        covers.map(|line| without_marks(&words(&line)))
    };
    let flow = recording("flow-coverage");
    let grant = |when: &str| flow["list"][when]["fleet_grants"][0].clone();
    assert_eq!(
        covers(grant("before")).as_deref(),
        Some("Only on x.test/reports")
    );
    assert_eq!(
        covers(grant("after")).as_deref(),
        Some("On no website any more")
    );
    let remote = recording("flow-remote-coverage");
    assert_eq!(covers(remote["flow_grant"].clone()), None);
    assert_eq!(
        covers(remote["legacy_agent_grant"].clone()).as_deref(),
        Some("Only on a.test/reports"),
    );
}

// What must never happen

#[test]
fn nothing_goes_again_without_a_press_and_then_the_very_same() {
    let old = || row("deploy-key", json!({}));
    for is_key in [false, true] {
        let mut all = on_page(old());
        let press = match is_key {
            true => OnEdit::ReplaceKey,
            false => OnEdit::SaveWebsites,
        };
        let first = match is_key {
            true => {
                opens_field(&mut all, KEY);
                replaces(&mut all, new_key())
            }
            false => {
                writes(&mut all, 0, "new.example.com");
                saves_websites(&mut all)
            }
        };
        is_lost(&mut all, &first);
        assert_eq!(tried(&all, is_key), Tried::Unclear);
        has_list(&mut all, &list(&[old()], &[]));
        all.session(&key(0), false, NOW);
        all.session(&key(0), true, NOW);
        // The app comes back to the front.
        looks_again(&mut all, &list(&[old()], &[]));
        assert_eq!(changes_of(&all.orders()), []);

        does(&mut all, press.clone());
        let again = only_change(&mut all);
        assert_eq!(again.params, first.params);
        assert_ne!(again.id, first.id);
        // It surely didn't leave this time, and the first one still can have arrived.
        all.ended(again.id, End::NotSent, clocks(NOW));
        assert_eq!(tried(&all, is_key), Tried::Unclear);
        does(&mut all, press.clone());
        assert_eq!(only_change(&mut all).params, first.params);
    }
}

fn tried(all: &Secrets, is_key: bool) -> Tried {
    let page = page_of(all).page;
    match is_key {
        true => page.replace_key.last_try,
        false => page.save_websites.last_try,
    }
}

#[test]
fn another_draft_after_a_lost_answer_is_another_change() {
    let mut all = on_page(row("deploy-key", json!({})));
    writes(&mut all, 0, "new.example.com");
    let first = saves_websites(&mut all);
    is_lost(&mut all, &first);
    has_list(&mut all, &list(&[row("deploy-key", json!({}))], &[]));
    writes(&mut all, 0, "newer.example.com");
    let second = saves_websites(&mut all);
    assert_ne!(params(&second)["edit_id"], params(&first)["edit_id"]);

    let mut all = on_page(row("deploy-key", json!({})));
    opens_field(&mut all, KEY);
    let first = replaces(&mut all, new_key());
    is_lost(&mut all, &first);
    has_list(&mut all, &list(&[row("deploy-key", json!({}))], &[]));
    let other = "sk-fedcba9876543210";
    types_new(&mut all, other);
    let second = replaces(&mut all, Values::Key(typed(other)));
    assert_ne!(params(&second)["deposit_id"], params(&first)["deposit_id"]);
    assert_ne!(params(&second)["enc_b64url"], Value::Null);
}

/// A finger went down on a button, the page became another one, and the finger came up.
#[test]
fn a_press_on_an_earlier_state_of_the_page_does_nothing() {
    let mut all = on_page(row("deploy-key", json!({})));
    writes(&mut all, 0, "new.example.com");
    let seen = page_of(&all).seen;
    let elsewhere = row(
        "deploy-key",
        json!({"host": "other.example.com", "revision": 9}),
    );
    looks_again(&mut all, &list(&[elsewhere], &[]));
    all.on_edit(seen, OnEdit::SaveWebsites, FIRST, NOW);
    assert_eq!(changes_of(&all.orders()), []);
    does(&mut all, OnEdit::SaveWebsites);
    assert_eq!(params(&only_change(&mut all))["revision"], 9);
}

/// Nothing was typed, so the fields follow the key. A tap on one of the earlier fields doesn't reach the one that has its place now.
#[test]
fn a_tap_on_an_earlier_field_does_nothing() {
    let several = |hosts: [&str; 2]| {
        let mut row = row(
            "deploy-key",
            json!({"rules": hosts.map(|host| json!({"host": host}))}),
        );
        row.as_object_mut().unwrap().remove("host");
        row["revision"] = json!(hosts[0].len());
        row
    };
    let mut all = on_page(several(["a.example.com", "b.example.com"]));
    let (seen, fields) = (page_of(&all).seen, ids(&all));
    let now = several(["keep.example.com", "a.example.com"]);
    looks_again(&mut all, &list(&[now], &[]));
    for what in [
        OnEdit::Remove(fields[0]),
        OnEdit::Website(fields[0], "c.example.com".into()),
        OnEdit::Left(fields[0]),
    ] {
        all.on_edit(seen, what, FIRST, NOW);
        assert_eq!(texts(&all), ["keep.example.com", "a.example.com"]);
    }
    // The ones that stay keep their numbers, so what somebody writes in one can't land in its neighbour.
    let fields = ids(&all);
    does(&mut all, OnEdit::Add);
    does(&mut all, OnEdit::Remove(fields[1]));
    assert_eq!(texts(&all), ["keep.example.com", ""]);
    assert_eq!(ids(&all)[0], fields[0]);
    assert!(!fields.contains(&ids(&all)[1]));
}

#[test]
fn a_new_pairing_or_another_page_hears_nothing_of_the_earlier_one() {
    let rows = [row("deploy-key", json!({})), row("build-key", json!({}))];
    let mut all = on_list(&rows);
    opens_page(&mut all, "deploy-key");
    writes(&mut all, 0, "new.example.com");
    let (seen, fields) = (page_of(&all).seen, ids(&all));
    let call = saves_websites(&mut all);
    all.set_computers(vec![], NOW);
    assert!(all.sheet().is_none() && !all.may_dispatch(call.id));
    all.set_computers(vec![vault_that_edits()], NOW);
    all.session(&key(0), true, NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    has_list(&mut all, &list(&rows, &[]));
    all.on_edit(seen, OnEdit::SaveWebsites, FIRST, NOW);
    assert_eq!(changes_of(&all.orders()), []);

    opens_page(&mut all, "build-key");
    all.on_edit(seen, OnEdit::SaveWebsites, FIRST, NOW);
    all.on_edit(
        seen,
        OnEdit::Website(fields[0], "new.example.com".into()),
        FIRST,
        NOW,
    );
    assert_eq!(texts(&all), ["api.example.com"]);
    assert_eq!(changes_of(&all.orders()), []);
}

#[test]
fn closing_the_page_forgets_everything_and_says_what_is_unclear() {
    for end in ["edited", "lost", "not sent"] {
        let mut all = on_page(row("deploy-key", json!({})));
        opens_field(&mut all, KEY);
        let call = replaces(&mut all, new_key());
        let sheet = page_of(&all).seen.sheet;
        all.dismiss(sheet);
        let orders = all.orders();
        assert!(orders.contains(&Order::Wipe) && orders.contains(&Order::Withdraw(call.id)));
        assert_eq!(calls(&orders, "secret.list").len(), 1);
        assert_eq!(changes_of(&orders), []);
        assert!(!all.may_dispatch(call.id));
        assert!(matches!(&ended(&all)[..], [Ended::LeftUnclear(_)]));
        let done =
            answer(json!({"status": "edited", "incarnation": incarnation(1), "revision": 2}));
        all.ended(
            call.id,
            match end {
                "edited" => End::Answer(&done),
                "lost" => End::NotKnown,
                _ => End::NotSent,
            },
            clocks(NOW),
        );
        assert_eq!(ended(&all).is_empty(), end != "lost", "{end}");
        has_list_if_asked(&mut all);

        // The next page begins with nothing.
        opens_page(&mut all, "deploy-key");
        does(&mut all, OnEdit::Replace);
        assert!(!page_of(&all).is_filled);
        does(&mut all, OnEdit::ReplaceKey);
        assert_eq!(all.orders(), []);
    }
}

fn has_list_if_asked(all: &mut Secrets) {
    let orders = all.orders();
    assert_eq!(changes_of(&orders), []);
    for call in calls(&orders, "secret.list") {
        ends(all, &call, &list(&[row("deploy-key", json!({}))], &[]));
    }
}

/// The page can be closed before the vault has said its key, while the phone seals, and before the call was taken.
#[test]
fn a_page_that_is_closed_early_sends_nothing() {
    for step in 0..3 {
        let mut all = on_page(row("deploy-key", json!({})));
        opens_field(&mut all, KEY);
        does(&mut all, OnEdit::ReplaceKey);
        let sheet = page_of(&all).seen.sheet;
        match step {
            0 => {
                let asked = only_call(&all.orders(), "secret.deposit_keys");
                all.dismiss(sheet);
                ends(&mut all, &asked, &keys(0));
            }
            _ => {
                let (id, to_seal) = to_seal(&mut all, 0);
                let sealed = seals(&to_seal, new_key());
                if step == 1 {
                    all.dismiss(sheet);
                }
                all.sealed(&id, sealed);
                all.dismiss(sheet);
            }
        }
        assert_eq!(changes_of(&all.orders()), [], "{step}");
        assert_eq!(ended(&all), [], "{step}");
    }
}

#[test]
fn a_locked_phone_takes_the_value_and_the_page_knows_it() {
    let mut all = on_page(row("deploy-key", json!({})));
    opens_field(&mut all, KEY);
    all.wiped();
    let page = page_of(&all);
    assert!(!page.is_filled && page.page.replace_open);
    assert_eq!(page.page.replace_key.blocked, Some(Blocked::NothingChanged));

    // The phone can be locked while it seals, and then nothing is left to be sealed.
    types_new(&mut all, KEY);
    does(&mut all, OnEdit::ReplaceKey);
    let (id, _) = to_seal(&mut all, 0);
    all.wiped();
    all.sealed(&id, Err(CantSeal::Empty(Field::Key)));
    let page = page_of(&all).page;
    assert!(!page.replace_key.under_way);
    assert_eq!(page.replace_key.blocked, Some(Blocked::NothingChanged));
    assert_eq!(changes_of(&all.orders()), []);

    // While it's on its way, the field is empty as well, and afterwards nobody can seal it anew.
    types_new(&mut all, KEY);
    let call = replaces(&mut all, new_key());
    all.wiped();
    assert!(!page_of(&all).is_filled);
    ends(&mut all, &call, &refusal("approval_declined"));
    let page = page_of(&all).page;
    assert_eq!(page.replace_key.blocked, Some(Blocked::NothingChanged));
}

/// The lists of two computers are the same. When one stops answering, the page goes over to the other, but not while somebody types here.
#[test]
fn a_draft_outlives_the_connection_of_its_computer() {
    let mut all = Secrets::new();
    all.set_computers(vec![vault_that_edits(), computer(1)], NOW);
    all.session(&key(0), true, NOW);
    all.session(&key(1), true, NOW);
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    has_list(&mut all, &list(&[row("deploy-key", json!({}))], &[]));
    opens_page(&mut all, "deploy-key");
    writes(&mut all, 0, "new.example.com");
    all.session(&key(0), false, NOW);
    all.open(NOW);
    for call in calls(&all.orders(), "secret.list") {
        all.ended(call.id, End::NotSent, clocks(NOW));
    }
    let page = page_of(&all);
    assert_eq!(texts(&all), ["new.example.com"]);
    assert_eq!(page.page.save_websites.blocked, Some(Blocked::NoConnection));
    does(&mut all, OnEdit::SaveWebsites);
    assert_eq!(changes_of(&all.orders()), []);
    all.dismiss(page.seen.sheet);
    let Kept::At { computer, .. } = all.page(NOW).kept else {
        panic!("somebody keeps them");
    };
    assert_eq!(computer.key, key(1));
}

#[test]
fn a_change_that_waited_for_its_turn_is_withdrawn_without_a_connection() {
    let mut all = on_page(row("deploy-key", json!({})));
    writes(&mut all, 0, "new.example.com");
    let call = saves_websites(&mut all);
    all.session(&key(0), false, NOW);
    assert!(!all.may_dispatch(call.id));
    all.ended(call.id, End::NotSent, clocks(NOW));
    assert_eq!(page_of(&all).page.save_websites.last_try, Tried::NotReached);
}

#[test]
fn another_value_than_the_typed_one_can_stand_nowhere() {
    let mut all = on_page(row("deploy-key", json!({})));
    opens_field(&mut all, KEY);
    let call = replaces(&mut all, new_key());
    let said = format!("{all:?} {:?} {call:?} {:?}", all.sheet(), all.page(NOW));
    assert!(!said.contains(KEY) && !said.contains(call.params.as_str()));
    // Not its length either: the page of a longer one is the same.
    let page = page_of(&all);
    let mut other = on_page(row("deploy-key", json!({})));
    let longer = "sk-0123456789abcdef-and-a-lot-more";
    opens_field(&mut other, longer);
    let _ = replaces(&mut other, Values::Key(typed(longer)));
    let its = page_of(&other);
    assert_eq!((page.page, page.is_filled), (its.page, its.is_filled));
}

// What a card offers

#[test]
fn only_a_key_that_this_phone_may_change_has_the_button() {
    let sudo = json!({
        "name": "mac-sudo", "kind": "local_program", "incarnation": incarnation(3), "state": "active", "revision": 1,
        "program": "sudo", "use": "sudo_password", "targets": [{"user": "root"}], "grants": [], "flow_grants": [],
        "fleet_grants": [],
    });
    let conflict = json!({"sync_conflict": {"items": []}});
    let rows = [
        row("deploy-key", json!({})),
        row("two-values", conflict),
        secret("without-revision"),
        sudo,
    ];
    let mut all = on_list(&rows);
    let button = |all: &Secrets, name: &str| card(all, name).edit;
    assert!(button(&all, "deploy-key").unwrap().can);
    let two = button(&all, "two-values").unwrap();
    assert!(!two.can && two.why.is_some());
    assert_eq!(button(&all, "without-revision"), None);
    assert_eq!(button(&all, "mac-sudo"), None);
    let two = card(&all, "two-values").key;
    assert_eq!(all.press_edit(&two), None);

    all.session(&key(0), false, NOW);
    let away = button(&all, "deploy-key").unwrap();
    assert!(!away.can);
    assert_eq!(words(&away.why.unwrap()), "No connection.");
    let deploy = card(&all, "deploy-key").key;
    assert_eq!(all.press_edit(&deploy), None);

    // A vault without this, and one that isn't known yet.
    for edits_keys in [Some(false), None] {
        let vault = Computer {
            edits_keys,
            ..computer(0)
        };
        all.set_computers(vec![vault], NOW);
        assert_eq!(button(&all, "deploy-key"), None);
    }
}

/// It stands on the page from the list of another computer.
#[test]
fn a_key_that_another_computer_keeps_has_no_button() {
    let mut all = Secrets::new();
    let edits = |index| Computer {
        edits_keys: Some(true),
        ..computer(index)
    };
    all.set_computers(vec![edits(0), edits(1)], NOW);
    all.session(&key(0), true, NOW);
    all.session(&key(1), true, NOW);
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    let alone = row("travel-key", json!({"this_computer_only": true}));
    for call in calls(&all.orders(), "secret.list") {
        let is_first = call.computer == key(0);
        let rows = match is_first {
            true => [row("home-key", json!({"this_computer_only": true}))],
            false => [alone.clone()],
        };
        ends(&mut all, &call, &list(&rows, &[]));
    }
    assert_eq!(card(&all, "travel-key").edit, None);
    // The page's own computer can change what it keeps alone, and the page says where that counts.
    opens_page(&mut all, "home-key");
    let goes = page_of(&all).page.replacement_goes;
    assert_eq!(
        without_marks(&words(&goes)),
        "It takes the place of the old one on studio.",
    );
}

#[test]
fn the_card_speaks_another_language_as_soon_as_the_phone_does() {
    let mut all = on_list(&[row("deploy-key", json!({}))]);
    let label = |all: &Secrets| words(&card(all, "deploy-key").edit.unwrap().label);
    assert_eq!(label(&all), "Edit…");
    all.set_language(sentences::Language::choose(["de"]));
    assert_ne!(label(&all), "Edit…");
}

#[test]
fn typing_is_something_to_keep_and_undoing_it_is_not() {
    let mut all = on_page(row("deploy-key", json!({})));
    let has_typed = |all: &Secrets| page_of(all).has_typed;
    assert!(!has_typed(&all));
    does(&mut all, OnEdit::Add);
    assert!(!has_typed(&all), "an empty field is nothing");
    writes(&mut all, 1, "b");
    assert!(has_typed(&all));
    let second = ids(&all)[1];
    does(&mut all, OnEdit::Remove(second));
    assert!(!has_typed(&all));
    writes(&mut all, 0, "b.example.com");
    does(&mut all, OnEdit::CancelWebsites);
    assert!(!has_typed(&all));
    assert_eq!(texts(&all), ["api.example.com"]);
    opens_field(&mut all, "x");
    assert!(has_typed(&all));
    does(&mut all, OnEdit::CancelReplace);
    assert!(!has_typed(&all));
}

#[test]
fn a_key_that_is_gone_says_so_and_nothing_can_be_pressed() {
    let mut all = on_page(row("deploy-key", json!({})));
    writes(&mut all, 0, "b.example.com");
    looks_again(&mut all, &list(&[], &[]));
    let page = page_of(&all).page;
    assert!(page.missing.is_some());
    assert_eq!(page.save_websites.blocked, Some(Blocked::Gone));
}

#[test]
fn a_wrong_website_says_so_below_its_field() {
    let mut all = on_page(row("deploy-key", json!({})));
    writes(&mut all, 0, "http://api.example.com");
    let page = page_of(&all);
    let problem = page.fields[0].problem.as_ref().map(words);
    assert_eq!(problem.as_deref(), Some("Use an HTTPS address."));
    assert_eq!(page.fields[0].text, "http://api.example.com");
    assert_eq!(
        page.page.save_websites.blocked,
        Some(Blocked::SomethingWrong)
    );
}

/// A list with a row that has no readable name can't say that a key is gone.
#[test]
fn an_unreadable_row_does_not_take_a_key_away() {
    let mut all = on_page(row("deploy-key", json!({})));
    writes(&mut all, 0, "b.example.com");
    looks_again(&mut all, &list(&[json!({"name": 5})], &[]));
    assert!(page_of(&all).page.missing.is_none());
    assert_eq!(texts(&all), ["b.example.com"]);
}
