use crate::{recorded::sample, support::*};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use phone_causes::fakes::without_causes;

pub(super) fn vectors() -> Value {
    sample("secret-delete-elsewhere-v1/samples.json")
}

pub(super) fn listing_vault(capability: bool) -> Computer {
    let input = sample("secret-delete-elsewhere-v1/inputs.json");
    Computer {
        vault: input["serving_member_id"].as_str().unwrap().into(),
        deletes_elsewhere: capability,
        ..computer(0)
    }
}

pub(super) fn opened_list(record: &Value, capability: bool) -> Secrets {
    let mut rules = Secrets::new();
    rules.set_computers(vec![listing_vault(capability)], NOW);
    rules.session(&key(0), true, NOW);
    rules.open(NOW);
    let home = only_call(&rules.orders(), "secret.home");
    ends(&mut rules, &home, &shared_home());
    has_list(&mut rules, &body(record));
    rules
}

pub(super) fn body(record: &Value) -> Vec<u8> {
    assert_eq!(record["frame"], "Response");
    record["body"].to_string().into_bytes()
}

pub(super) fn offered(rules: &Secrets) -> ElsewhereKey {
    shown(rules).programs_elsewhere[0].delete.clone().unwrap()
}

pub(super) fn begins(rules: &mut Secrets, record: &Value) -> (SheetId, Call) {
    let key = offered(rules);
    let id = rules.press_delete_elsewhere(&key).unwrap();
    let out = only_call(&rules.orders(), "secret.delete");
    let mut expected = record["request"]["params"].clone();
    // The request and statement need the same set, not the same order.
    expected["items"]
        .as_array_mut()
        .unwrap()
        .sort_by_cached_key(|one| one["item_id"].to_string());
    assert_eq!(params(&out), expected);
    assert_eq!(out.computer, key.vault);
    (id, out)
}

pub(super) fn commits(rules: &mut Secrets, sheet: SheetId, record: &Value) -> Call {
    let Some(Sheet::Delete(question)) = rules.sheet() else {
        panic!("a question")
    };
    let target = question.of_another.expect("a password on another computer");
    assert_eq!(
        target.id.as_ref(),
        record["prepare"]["request"]["params"]["computer"]
    );
    assert_eq!(question.computer.key, key(0));
    rules.confirm(sheet);
    let orders = rules.orders();
    let [Order::Sign(id, statement)] = &orders[..] else {
        panic!("one signature: {orders:?}")
    };
    assert_eq!(*id, sheet);
    assert_eq!(statement.name(), "sudo");
    assert_eq!(statement.computer(), Some(&*target.id));
    assert_eq!(statement.incarnation(), None);
    rules.confirm(sheet);
    assert!(rules.orders().is_empty());
    let signed = &record["commit"]["request"]["params"];
    let envelope = URL_SAFE_NO_PAD
        .decode(signed["envelope_b64url"].as_str().unwrap())
        .unwrap();
    assert_eq!(
        envelope,
        record["envelope_utf8"].as_str().unwrap().as_bytes()
    );
    rules.signed(sheet, Ok(signed.to_string()));
    let out = only_call(&rules.orders(), "secret.delete");
    assert_eq!(params(&out), *signed);
    assert_eq!(out.computer, key(0));
    rules.signed(sheet, Ok(signed.to_string()));
    assert!(rules.orders().is_empty());
    out
}

#[test]
fn every_recorded_elsewhere_exchange_keeps_the_listing_vaults_password() {
    let data = vectors();
    let recorded = data["recorded"].as_object().unwrap();
    assert_eq!(recorded.len(), 10);
    // One of them also says its causes. A vault that doesn't yet is read in the same way.
    let older = without_causes(&data["recorded"]["update_needed"]);
    assert_ne!(older, data["recorded"]["update_needed"]);
    let name = "update_needed".to_owned();
    for (name, record) in recorded.iter().chain([(&name, &older)]) {
        let prepare = &record["prepare"];
        let mut rules = opened_list(&record["list"], true);
        let before = card(&rules, "sudo").key;
        if name == "stale_version" {
            // These request parameters were already stale; use the vault's reply but never send the stale parameters from a fresh row.
            let key = offered(&rules);
            let items = prepare["request"]["params"]["items"].as_array().unwrap();
            assert!(items.iter().any(|item| {
                !key.items
                    .iter()
                    .any(|seen| item["item_id"] == seen.item_id && item["version"] == seen.version)
            }));
        }
        let (sheet, out) = if name == "stale_version" {
            let id = rules.press_delete_elsewhere(&offered(&rules)).unwrap();
            (id, only_call(&rules.orders(), "secret.delete"))
        } else {
            begins(&mut rules, prepare)
        };
        ends(&mut rules, &out, &body(prepare));
        if let Some(code) = prepare["body"]["result"]["error"]["code"].as_str() {
            let expected = match code {
                "not_found" => Ended::NotDeletedChanged,
                "sync_update_needed" => Ended::NotDeleted(Why::ComputerTooOld),
                _ => panic!("unknown fixture refusal: {code}"),
            };
            assert_eq!(rules.sheet(), None, "{name}");
            assert_eq!(ended(&rules), [expected], "{name}");
            rules.confirm(sheet);
            if record.get("current_list").is_some() {
                has_list(&mut rules, &body(&record["current_list"]));
            } else {
                let _ = only_call(&rules.orders(), "secret.list");
            }
        } else {
            let commit = &record["commit"];
            let out = commits(&mut rules, sheet, record);
            ends(&mut rules, &out, &body(commit));
            if name == "change_between_prepare_and_commit" {
                assert_eq!(ended(&rules), [Ended::NotDeletedChanged]);
                has_list(&mut rules, &body(&record["list_before_commit"]));
            } else {
                assert_eq!(ended(&rules), [Ended::Deleted], "{name}");
                let repeat = &record["repeat_after_lost_reply"];
                assert_eq!(repeat["request"], commit["request"]);
                ends(&mut rules, &out, &body(repeat));
                has_list(&mut rules, &body(&record["list_after"]));
                assert!(shown(&rules).programs_elsewhere.is_empty(), "{name}");
            }
        }
        assert_eq!(card(&rules, "sudo").key, before, "{name}");
        assert!(calls(&rules.orders(), "secret.delete").is_empty(), "{name}");
    }
}

#[test]
fn an_unreadable_or_stale_elsewhere_row_and_a_missing_capability_never_fall_back_to_name() {
    let data = vectors();
    let derived = &data["derived"];
    let legacy = &derived["listing_vault_without_capability"];
    let mut rules = opened_list(&legacy["list"], false);
    assert!(shown(&rules).programs_elsewhere[0].delete.is_none());
    rules.set_computers(vec![listing_vault(true)], NOW);
    let old = offered(&rules);
    rules.set_computers(vec![listing_vault(false)], NOW);
    assert!(rules.press_delete_elsewhere(&old).is_none());
    assert!(calls(&rules.orders(), "secret.delete").is_empty());
    rules.set_computers(vec![listing_vault(true)], NOW);

    let record = &data["recorded"]["forwarded_android"];
    let mut latest = record["list"].clone();
    let item =
        &mut latest["body"]["result"]["programs_elsewhere"][0]["secrets"][0]["sync"]["items"][1];
    item["version"] = 3.into();
    looks_again(&mut rules, &body(&latest));
    assert!(rules.press_delete_elsewhere(&old).is_none());
    assert_ne!(offered(&rules), old);
    latest["body"]["result"]["programs_elsewhere"][0]["secrets"][0]["sync"]["items"][1]["version"] =
        0.into();
    looks_again(&mut rules, &body(&latest));
    assert!(shown(&rules).programs_elsewhere[0].delete.is_none());
    assert!(calls(&rules.orders(), "secret.delete").is_empty());

    let prepare = &record["prepare"];
    let mut rules = opened_list(&record["list"], true);
    let (sheet, out) = begins(&mut rules, prepare);
    let mut invalid = prepare.clone();
    let refused = &derived["invisible_character_in_password_name"]["approver_sign"];
    assert_eq!(
        refused["body"]["result"]["error"]["code"],
        "text_not_signable"
    );
    invalid["body"]["result"]["statement_b64url"] =
        refused["request"]["params"]["statements_b64url"][0].clone();
    ends(&mut rules, &out, &body(&invalid));
    rules.confirm(sheet);
    assert_eq!(rules.sheet(), None);
    assert_eq!(ended(&rules), [Ended::NotDeletedChanged]);
    assert!(
        rules
            .orders()
            .iter()
            .all(|order| !matches!(order, Order::Sign(..)))
    );
}
