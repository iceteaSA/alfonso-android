//! What the real vaults have answered, and the seals that they have opened.

use std::{fmt::Write as _, fs, path::Path};

use sha2::{Digest, Sha256};

use crate::support::*;

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

pub fn sample(path: &str) -> Value {
    let bytes = fs::read(root().join(path)).expect(path);
    serde_json::from_slice(&bytes).expect("JSON")
}

fn files() -> Vec<(String, String)> {
    let list = fs::read_to_string(root().join("SHA256SUMS")).expect("the list of the samples");
    (list.lines())
        .map(|line| (line[..64].to_owned(), line[66..].to_owned()))
        .collect()
}

#[test]
fn every_sample_is_as_it_was_recorded() {
    let listed = files();
    for (sum, file) in &listed {
        let bytes = fs::read(root().join(file)).expect(file);
        assert_eq!(format!("{:x}", Sha256::digest(bytes)), *sum, "{file}");
    }
    let mut there = 0;
    let mut folders = vec![root()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => folders.push(path),
                false => there += 1,
            }
        }
    }
    // The README and the list itself aren't in the list.
    assert_eq!(listed.len() + 2, there);
}

/// Every list in a sample, wherever it stands. One of the trusted desktop is the same as that of a phone.
fn lists(value: &Value, path: &str, found: &mut Vec<(String, Value)>) {
    match value {
        Value::Object(members)
            if value["secrets"].is_array() && !members.contains_key("computer") =>
        {
            found.push((path.to_owned(), value.clone()));
        }
        Value::Object(members) => {
            for (name, value) in members {
                lists(value, &format!("{path}/{name}"), found);
            }
        }
        Value::Array(all) => {
            for value in all {
                let name = value["case"].as_str().unwrap_or("-");
                lists(value, &format!("{path}/{name}"), found);
            }
        }
        _ => {}
    }
}

/// `pages.txt` has the page of each list that was recorded. After a change that is meant, `PHONE_SECRETS_PAGES=write` writes
/// the file anew, and the difference is read like any other code.
#[test]
fn every_recorded_list_shows_its_page() {
    let mut pages = String::new();
    let mut seen = std::collections::BTreeSet::new();
    for (_, file) in files().iter().filter(|(_, file)| file.ends_with(".json")) {
        if file == "secret-list-other-computers-v1/samples.json" {
            // These replies replace incarnations with placeholders; the focused test supplies real-shaped ids.
            continue;
        }
        if file.starts_with("secret-delete-elsewhere-v1/")
            || file.starts_with("shown-grants-v1-before-0.9.0/")
            || file.starts_with("vault-causes-v1/")
        {
            // These exchanges are replayed with the actions that caused them in their own tests.
            continue;
        }
        let mut found = Vec::new();
        lists(&sample(file), "", &mut found);
        for (path, list) in found {
            let body = list.to_string();
            if !seen.insert(body.clone()) {
                continue;
            }
            let all = opened(1, body.as_bytes());
            let page = all.page(NOW);
            assert_eq!(page.trouble, None, "{file} {path}");
            let list = page.list.expect("a list");
            assert_eq!(list.unreadable, 0, "{file} {path}");
            writeln!(pages, "== {file} {path}\n{list:#?}\n").unwrap();
        }
    }
    assert!(seen.len() > 15, "{}", seen.len());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_SECRETS_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).unwrap_or_default();
    assert!(pages == expected, "a page is another one than in pages.txt");
}

#[test]
fn vault_next_passwords_from_another_computer_are_replaced_by_its_own_list() {
    let vectors = sample("secret-list-other-computers-v1/samples.json");
    let from = "fed-computer:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let owner = "fed-computer:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    for mode in [
        "before_the_switch_to_fleet_permissions",
        "fleet_permissions",
    ] {
        let mut reply = vectors["replies"][mode].clone();
        reply["secrets"][0]["incarnation"] = incarnation(1).into();
        // A bad entry or group doesn't cost the password after it.
        let groups = reply["programs_elsewhere"].as_array_mut().unwrap();
        groups[0]["secrets"]
            .as_array_mut()
            .unwrap()
            .insert(0, json!({"kind": 3}));
        groups.insert(0, json!({"computer": 3}));
        reply["other_computers"] = json!([{
            "computer": owner, "secrets": [{"name": "sudo", "fleet_grants": [grant('b', "live")]}],
        }]);
        for owner_has_password in [false, true] {
            let mut first = computer(0);
            first.vault = from.into();
            let mut second = computer(1);
            second.vault = owner.into();
            let mut all = Secrets::new();
            all.set_computers(vec![first.clone()], NOW);
            all.set_account_members([(owner.into(), "Account name".into())].into());
            all.session(&first.key, true, NOW);
            all.open(NOW);
            let home = only_call(&all.orders(), "secret.home");
            ends(&mut all, &home, &shared_home());
            has_list(&mut all, &answer(reply.clone()));
            let page = shown(&all);
            assert_eq!(page.unreadable, 2);
            assert_eq!(page.cards[0].key.name.as_ref(), "sudo");
            assert!(page.cards[0].others.is_empty());
            assert_eq!(page.programs_elsewhere.len(), 1);
            let other = &page.programs_elsewhere[0];
            assert_eq!(other.name.as_ref(), "sudo");
            assert_eq!(other.computer.id.as_ref(), owner);
            assert_eq!(other.computer.paired, None);
            assert_eq!(other.computer.name.as_deref(), Some("Account name"));
            assert_eq!(
                other.targets,
                [Program::Sudo {
                    user: "root".into()
                }]
            );
            all.set_computers(vec![first, second.clone()], NOW);
            let page = shown(&all);
            assert_eq!(
                page.programs_elsewhere[0].computer.paired,
                Some(second.key.clone())
            );
            assert_eq!(
                page.programs_elsewhere[0].computer.name.as_deref(),
                Some("travel")
            );

            all.session(&second.key, true, NOW);
            for call in calls(&all.orders(), "secret.home") {
                ends(&mut all, &call, &shared_home());
            }
            let orders = all.orders();
            for call in calls(&orders, "secret.list") {
                let body = if call.computer == second.key {
                    let mut own = reply.clone();
                    own.as_object_mut().unwrap().remove("programs_elsewhere");
                    own.as_object_mut().unwrap().remove("other_computers");
                    own["secrets"][0]["state"] = "unusable".into();
                    own["secrets"][0]["unusable_reason"] = "other_computer".into();
                    if !owner_has_password {
                        own["secrets"] = json!([]);
                    }
                    own
                } else {
                    reply.clone()
                };
                ends(&mut all, &call, &answer(body));
            }
            let page = shown(&all);
            assert!(page.programs_elsewhere.is_empty());
            assert_eq!(page.cards.len(), if owner_has_password { 2 } else { 1 });
            if owner_has_password {
                assert_eq!(page.cards[1].key.vault, second.key);
                assert_eq!(page.cards[1].broken, Some(Broken::OtherComputer));
                assert!(page.cards[1].here.is_empty() && page.cards[1].others.is_empty());
            }
        }
    }
}

#[test]
fn vault_next_fleet_grants_say_when_the_permission_covers_signing_in() {
    let vectors = sample("secret-sign-in-release-v1/samples.json");
    for case in vectors.as_array().unwrap() {
        let listed = case["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|step| step["step"] == "listed")
            .unwrap();
        let login = with(
            secret("review-login"),
            json!({
                "kind": "site_login", "origin": "https://x.test", "fleet_grants": listed["rows_of_the_login"],
            }),
        );
        let all = opened(1, &list(&[login], &[]));
        let login = card(&all, "review-login");
        assert_eq!(login.here.len(), 1);
        assert_eq!(
            login.here[0].sign_in,
            case["case"] != "older_permission_for_the_use_alone"
        );
    }
}

/// An address stands on a card as people write it, with its port wherever that isn't the usual one.
#[test]
fn keys_for_a_port_or_a_number_are_shown_as_recorded() {
    let recorded = sample("secret-rule-port-vault-v1/list.json");
    let cards = |name: &str| {
        let mut cases = recorded.as_array().unwrap().iter();
        let case = cases.find(|case| case["case"] == name).unwrap();
        let mut all = Secrets::new();
        all.set_computers(vec![computer(0), computer(1)], NOW);
        all.open(NOW);
        for call in calls(&all.orders(), "secret.home") {
            ends(&mut all, &call, &shared_home());
        }
        has_list(&mut all, case["reply"].to_string().as_bytes());
        all.page(NOW).list.expect("a list").cards
    };
    let every_form = cards("every-form");
    let addresses = |name: &str| -> Vec<String> {
        let card = every_form.iter().find(|card| *card.key.name == *name);
        let Used::Key { to, .. } = &card.unwrap().used else {
            panic!("a key");
        };
        let one = |to: &Destination| format!("{}{}", to.address, to.path.as_deref().unwrap_or(""));
        to.iter().map(one).collect()
    };
    assert_eq!(addresses("ipv4"), ["192.0.2.10"]);
    assert_eq!(addresses("name-and-port"), ["nas.home.example:8443"]);
    assert_eq!(addresses("ipv6-and-port"), ["[2001:db8::1]:8443/v1"]);
    let mixed = [
        "192.0.2.10",
        "[2001:db8::1]:8443/v1",
        "api.example/v1",
        "nas.home.example:80",
        "nas.home.example",
        "nas.home.example:8443",
    ];
    assert_eq!(addresses("mixed"), mixed);

    let [card] = &cards("not-on-another-computer-yet")[..] else {
        panic!("one card");
    };
    // It's the second one here.
    assert_eq!(card.waiting, [Some(at(1))]);
    let [card] = &cards("an-address-refused-now")[..] else {
        panic!("one card");
    };
    assert_eq!(card.broken, Some(Broken::AddressRefused));
}

#[test]
fn the_vaults_say_where_the_secrets_are() {
    let home = sample("secret-home-v2.json");
    let kept = |name: &str| {
        let mut all = Secrets::new();
        let own = home["member_ids"]["self"].as_str().unwrap();
        all.set_computers(
            vec![Computer {
                vault: own.into(),
                ..computer(0)
            }],
            NOW,
        );
        all.open(NOW);
        let cases = home["cases"].as_array().unwrap();
        let case = cases.iter().find(|case| case["case"] == name).unwrap();
        let call = only_call(&all.orders(), "secret.home");
        assert_eq!(params(&call), case["request"]["params"]);
        if case["reply_frame_type"] == "error" {
            let code = case["reply"]["code"].as_str().unwrap();
            all.ended(call.id, End::Refused(code), clocks(NOW));
        } else {
            ends(&mut all, &call, &decode(&case["reply_b64url"]));
        }
        all.page(NOW).kept
    };
    let here = Kept::At {
        computer: at(0),
        everywhere: false,
    };
    assert_eq!(kept("home.unset.single"), here);
    assert_eq!(kept("home.self.named"), here);
    let says = Says::Unpaired;
    let line = Line {
        computer: at(0),
        says,
    };
    assert_eq!(kept("home.remote.named"), Kept::NoAgreement(vec![line]));
    assert_eq!(kept("home.refused.unplaceable"), Kept::NotFound);
    assert_eq!(kept("home.refused.not_phone_route"), Kept::NotFound);

    // The vault that a list was asked of keeps none any more. The others are asked again, and nothing goes out by itself.
    let mut all = opened(1, &github(&[], &[]));
    all.open(NOW);
    let orders = all.orders();
    let refused = (home["cases"].as_array().unwrap().iter())
        .find(|case| case["case"] == "list.refused.remote")
        .unwrap();
    ends(&mut all, &only_call(&orders, "secret.home"), &shared_home());
    ends(
        &mut all,
        &only_call(&orders, "secret.list"),
        &decode(&refused["reply_b64url"]),
    );
    assert_eq!(
        all.page(NOW).trouble,
        Some(ListTrouble::Refused(Why::KeptElsewhere))
    );
    let _ = only_call(&all.orders(), "secret.home");
}

/// The examples in the vault's contract, each at its place on the way.
#[test]
fn the_examples_of_the_contract_are_understood() {
    let example = |name: &str| sample(&format!("vault-wire-contract-v1/{name}.json"));
    let reply = |name: &str| example(name).to_string().into_bytes();
    let here = |index: usize| Kept::At {
        computer: at(index),
        everywhere: false,
    };
    let kept = |name: &str| {
        let mut all = paired(1);
        all.open(NOW);
        let call = only_call(&all.orders(), "secret.home");
        assert_eq!(params(&call), example("home.request"));
        ends(&mut all, &call, &reply(name));
        (all.page(NOW).kept, all)
    };
    assert_eq!(kept("home.result.single").0, here(0));
    let (kept_there, mut all) = kept("home.result.home");
    assert_eq!(kept_there, here(0));
    assert!(matches!(kept("home.result.remote").0, Kept::NoAgreement(_)));

    let list = only_call(&all.orders(), "secret.list");
    assert_eq!(params(&list), example("list.request"));
    ends(&mut all, &list, &reply("list.result"));
    let row = card(&all, "key").here[0].key.clone();
    let sheet = all.press_revoke(&row, NOW).unwrap();
    all.confirm(sheet);
    let call = only_call(&all.orders(), "secret.revoke_grant");
    assert_eq!(params(&call), example("revoke_grant.request"));
    ends(&mut all, &call, &reply("revoke_grant.result"));
    assert_eq!(card(&all, "key").here[0].state, RowState::Removing);
    let _ = all.orders();
    all.press_delete(&card(&all, "key").key).unwrap();
    let call = only_call(&all.orders(), "secret.delete");
    assert_eq!(params(&call), example("delete.request.name"));
    ends(&mut all, &call, &reply("error.phone_not_attested"));
    assert_eq!(all.page(NOW).no_changes, Some(NoChanges::NotAccepted));

    let saved = |end: &[u8]| {
        let mut all = opened(1, &github(&[], &[]));
        let sheet = filled(&mut all, "new");
        all.save(sheet, FIRST, NOW);
        let call = only_call(&all.orders(), "secret.deposit_keys");
        assert_eq!(params(&call), example("deposit_keys.request"));
        ends(&mut all, &call, &reply("deposit_keys.result"));
        let orders = all.orders();
        let [Order::Seal(id, to_seal)] = &orders[..] else {
            panic!("nothing to seal");
        };
        all.sealed(id, seals(to_seal, Values::Key(typed(KEY))));
        let call = only_call(&all.orders(), "secret.deposit");
        ends(&mut all, &call, end);
        match all.sheet() {
            None => None,
            Some(Sheet::Add(form)) => Some(form.saving),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(saved(&reply("deposit.result.stored")), None);
    assert_eq!(saved(&reply("deposit.result.already_stored")), None);
    let of_the_token = |name: &str| {
        let recorded = sample(&format!("secret-basic-auth-vectors-v1/{name}.reply.json"));
        saved(recorded.to_string().as_bytes())
    };
    let refused = Some(Saving::Editing(Some(Why::NoSignIn)));
    assert_eq!(saved(&reply("basic_auth.disabled")), refused);
    assert_eq!(of_the_token("disabled-deposit"), refused);
    assert_eq!(of_the_token("deposit"), None);
}

/// Fills the form as a person would who wants this deposit, and returns the values that were typed.
fn fills(all: &mut Secrets, asked: &Value, plain: &[u8]) -> (SheetId, Values) {
    let sheet = all.open_form().unwrap();
    let mut fields = Vec::new();
    let mut rest = plain;
    while !rest.is_empty() {
        let (length, more) = rest.split_at(8);
        let length = u64::from_le_bytes(length.try_into().unwrap()) as usize;
        fields.push(String::from_utf8(more[..length].to_vec()).unwrap());
        rest = &more[length..];
    }
    assert_eq!(fields.remove(0), "ck-secret-deposit-plaintext/v1");
    let mut set = |edit| all.edit(sheet, edit);
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let values = match asked["kind"].as_str().unwrap() {
        "agent_api_key" => {
            let single = vec![asked.clone()];
            let rules = asked["rules"].as_array().unwrap_or(&single);
            for (index, rule) in rules.iter().enumerate() {
                if index > 0 {
                    set(Edit::AddAddress);
                }
                let port = rule["port"].as_u64().map(|port| format!(":{port}"));
                let address = format!("{}{}", text(&rule["host"]), port.unwrap_or_default());
                set(Edit::Address(index, address));
                if rule["path_prefix"].is_string() {
                    set(Edit::Path(index, text(&rule["path_prefix"])));
                }
            }
            let place = text(&asked["location"]);
            let (kind, name) = place.split_once(':').unwrap_or((&place, ""));
            set(Edit::Place(match kind {
                "authorization_basic" => PlaceKind::SignIn,
                "header" => PlaceKind::Header,
                _ => PlaceKind::Bearer,
            }));
            set(Edit::PlaceName(name.to_owned()));
            Values::Key(typed(&fields[0]))
        }
        "site_login" => {
            set(Edit::Kind(SecretKind::Login));
            let single = vec![asked["origin"].clone()];
            let sites = asked["origins"].as_array().unwrap_or(&single);
            for (index, site) in sites.iter().enumerate() {
                if index > 0 {
                    set(Edit::AddSite);
                }
                set(Edit::Site(index, text(site)));
            }
            Values::Login {
                user: typed(&fields[0]),
                password: typed(&fields[1]),
                link: typed(&fields[2]),
            }
        }
        _ => {
            set(Edit::Kind(SecretKind::Sudo));
            Values::Sudo(typed(&fields[0]))
        }
    };
    set(Edit::Name(text(&asked["name"])));
    match &values {
        Values::Key(_) => types(all, sheet, Field::Key, &fields[0]),
        Values::Login { .. } => {
            types(all, sheet, Field::User, &fields[0]);
            types(all, sheet, Field::Password, &fields[1]);
            types(all, sheet, Field::Link, &fields[2]);
        }
        _ => types(all, sheet, Field::Sudo, &fields[0]),
    }
    assert!(form(all).can_save, "{:#?}", form(all));
    let _ = all.orders();
    (sheet, values)
}

/// From the filled form to the parameters that go out. The keys and the randomness are those of the samples.
fn deposit(asked: &Value, plain: &[u8]) -> Value {
    let mut all = opened(1, &list(&[], &[]));
    let (sheet, values) = fills(&mut all, asked, plain);
    let (_, call) = saves(&mut all, sheet, values, 0);
    assert_eq!(call.operation, "secret.deposit");
    params(&call)
}

/// The sample with fixed randomness: the same key, name and place give the same bytes, down to the last one.
#[test]
fn a_seal_is_the_recorded_one_byte_by_byte() {
    let deposit_sample = &sample("secret-approval-v1.json")["deposit"];
    let plain = decode(&deposit_sample["plaintext_b64url"]);
    let asked = json!({
        "name": "key", "kind": "agent_api_key", "host": "x.test", "path_prefix": "/repos/a",
        "location": "header:X-Api-Key",
    });
    let made = deposit(&asked, &plain);
    let expected = with(
        asked,
        json!({
            "deposit_id": "01HF7YAT000000000000000001", "member_id": vault(0),
            "enc_b64url": deposit_sample["enc_b64url"], "ciphertext_b64url": deposit_sample["ciphertext_b64url"],
        }),
    );
    assert_eq!(made, expected);
    let bound_to = decode(&deposit_sample["aad_b64url"]);
    assert_eq!(opens(&made, SECRET_INFO, &bound_to), Some(plain));
    assert_eq!(opens(&made, SECRET_INFO, b"something else"), None);
}

/// The key of this sample has nine bytes, and not all of them are text. The vault stored it before it had a rule about that,
/// and the form doesn't let it through any more. All but the key is the same.
#[test]
fn a_token_to_sign_in_with_goes_as_recorded() {
    let folder = "secret-basic-auth-vectors-v1";
    let recorded = sample(&format!("{folder}/deposit.request.json"));
    let plain = framed(&["ck-secret-deposit-plaintext/v1", KEY]);
    let made = deposit(&recorded, &plain);
    let bound_to = fs::read(root().join(folder).join("deposit.aad.bin")).unwrap();
    assert_eq!(opens(&made, SECRET_INFO, &bound_to), Some(plain));
    let ciphertext = json!({"ciphertext_b64url": ""});
    assert_eq!(with(made, ciphertext.clone()), with(recorded, ciphertext));
}

#[test]
fn a_password_for_sudo_is_sealed_as_recorded() {
    let sample = &sample("secret-local-use-vectors-v1.2/vectors.json")["deposit"];
    let plain = decode(&sample["plaintext"]["b64url"]);
    let made = deposit(&sample["request"]["json"], &plain);
    // The sample is for two users, and the form offers only root. All but that is the same.
    let recorded = decode(&sample["aad"]["b64url"]);
    let (one, two) = (framed(&["1", "root"]), framed(&["2", "root", "admin"]));
    let mut bound_to = recorded.strip_suffix(two.as_slice()).unwrap().to_vec();
    bound_to.extend(one);
    assert_eq!(opens(&made, SECRET_INFO, &bound_to), Some(plain));
    assert_eq!(made["targets"], json!([{"user": "root"}]));
    assert_eq!(made["program"], "sudo");
    assert_eq!(made["use"], "sudo_password");
}

/// Several addresses: what goes out is what was recorded, and the vault can open it with the bytes that it makes from that.
#[test]
fn several_addresses_are_sealed_as_recorded() {
    let mut checked = Vec::new();
    for case in sample("multi-host/secret-deposit-v2.json")["cases"]
        .as_array()
        .unwrap()
    {
        let (Some(bound_to), Some(plain)) =
            (case["aad_hex"].as_str(), case["plaintext_hex"].as_str())
        else {
            continue;
        };
        let name = case["case"].as_str().unwrap();
        if name == "two-origins" {
            // It has the usual port written out. The form leaves it out, and `deposit.rs` has the sample as it is.
            continue;
        }
        let bytes = |hex: &str| -> Vec<u8> {
            let pairs = hex.as_bytes().chunks(2);
            pairs
                .map(|two| u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap())
                .collect()
        };
        let (bound_to, plain) = (bytes(bound_to), bytes(plain));
        let mut made = deposit(&case["params"], &plain);
        assert_eq!(opens(&made, SECRET_INFO, &bound_to), Some(plain), "{name}");
        for sealed in ["enc_b64url", "ciphertext_b64url"] {
            made.as_object_mut().unwrap().remove(sealed);
        }
        assert_eq!(made, case["params"], "{name}");
        checked.push(name.to_owned());
    }
    assert!(checked.len() > 8, "{checked:?}");
}

/// Every recorded refusal of a key gives its reason, and the form says it before the vault does.
#[test]
fn a_key_that_no_fonso_could_use_is_refused() {
    let cases = [
        (
            "too_short",
            ValueTrouble::TooShort { least: 16 },
            "abcdefghijklmno",
        ),
        (
            "placeholder_text",
            ValueTrouble::Placeholder,
            "test-{{ck-secret:foreign}}",
        ),
        (
            "unsendable_character",
            ValueTrouble::CantBeSent,
            "sample-key-accent-é",
        ),
    ];
    for (name, trouble, value) in cases {
        let recorded = sample(&format!("secret-key-unusable-v1/deposit.{name}.json"));
        let mut all = opened(1, &list(&[], &[]));
        let sheet = filled(&mut all, "service-sample");
        let (_, call) = saves(&mut all, sheet, Values::Key(typed(KEY)), 0);
        ends(&mut all, &call, &decode(&recorded["reply_b64url"]));
        let why = Why::Unusable(Some(trouble));
        assert_eq!(form(&all).saving, Saving::Editing(Some(why)));

        types(&mut all, sheet, Field::Key, value);
        assert_eq!(form(&all).sealed[0].trouble, Some(trouble));
        assert!(!form(&all).can_save);
    }
    let stored = sample("secret-key-unusable-v1/deposit.stored.json");
    let mut all = opened(1, &list(&[], &[]));
    let sheet = filled(&mut all, "service-sample");
    let (_, call) = saves(&mut all, sheet, Values::Key(typed(KEY)), 0);
    ends(&mut all, &call, &decode(&stored["reply_b64url"]));
    assert_eq!(all.sheet(), None);
}

#[test]
fn vault_causes_keep_the_reason_for_a_secret_refusal() {
    for (name, trouble) in [
        ("too_short", ValueTrouble::TooShort { least: 16 }),
        ("placeholder_text", ValueTrouble::Placeholder),
        ("unsendable_character", ValueTrouble::CantBeSent),
    ] {
        for version in ["0.7.0", "next"] {
            let recorded = sample(&format!("vault-causes-v1/{version}/deposit.{name}.json"));
            let mut all = opened(1, &list(&[], &[]));
            let sheet = filled(&mut all, "service-sample");
            let (_, call) = saves(&mut all, sheet, Values::Key(typed(KEY)), 0);
            ends(&mut all, &call, &decode(&recorded["reply_b64url"]));
            assert_eq!(
                form(&all).saving,
                Saving::Editing(Some(Why::Unusable(Some(trouble)))),
                "{version}/{name}"
            );
        }
    }
    for version in ["0.7.0", "next"] {
        let recorded = sample(&format!(
            "vault-causes-v1/{version}/sync-update-needed.json"
        ));
        let listed = recorded["listed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|exchange| exchange["request"]["method"] == "secret.list")
            .unwrap();
        let refused = recorded["refused"]
            .as_array()
            .unwrap()
            .iter()
            .find(|exchange| exchange["request"]["method"] == "secret.delete")
            .unwrap();
        let mut all = opened(1, listed["response"].to_string().as_bytes());
        let key = card(&all, "sync-listing-secret").key;
        all.press_delete(&key).expect("asks what it would delete");
        let call = only_call(&all.orders(), "secret.delete");
        ends(&mut all, &call, refused["response"].to_string().as_bytes());
        assert_eq!(
            ended(&all),
            [Ended::NotDeleted(Why::ComputerTooOld)],
            "{version}"
        );
    }
}

#[test]
fn a_connection_that_has_a_key_takes_no_other() {
    let recorded = sample("connect-ref-bound-v1/phone.json");
    let steps = recorded["steps"].as_array().unwrap();
    let replies: Vec<Vec<u8>> = (steps.iter())
        .filter(|step| step["method"] == "key.deposit")
        .map(|step| step["reply"]["body"].to_string().into_bytes())
        .collect();
    // The first one is stored, the same bytes again are stored, and another key is refused.
    for (reply, saving) in replies.iter().take(3).zip([
        Saving::Editing(None),
        Saving::Editing(None),
        Saving::Editing(Some(Why::AlreadyConnected)),
    ]) {
        let mut all = paired(1);
        let sheet = all
            .open_service(&key(0), "openai", "install:openai-second")
            .unwrap();
        let call = only_call(&all.orders(), "connect.describe");
        ends(&mut all, &call, &about_the_services());
        let field = service(&all).sealed[0].field.clone();
        let Field::Part(part) = field.clone() else {
            panic!("a field of the service");
        };
        types(&mut all, sheet, field, KEY);
        let values = Values::Fields(vec![(part, typed(KEY))]);
        let (_, call) = saves(&mut all, sheet, values, 0);
        assert_eq!(call.operation, "key.deposit");
        ends(&mut all, &call, reply);
        assert_eq!(service(&all).is_saved, saving == Saving::Editing(None));
        assert_eq!(service(&all).saving, saving);
    }
}

/// What the vault says to a phone about some services.
pub fn about_the_services() -> Vec<u8> {
    let recorded = sample("connect-flow-v1.7/connect-describe.json");
    recorded["cases"]["phone"]["body"].to_string().into_bytes()
}

fn about(provider: &str, answer: &[u8]) -> ServicePage {
    let mut all = paired(1);
    all.open_service(&key(0), provider, "install:one").unwrap();
    let call = only_call(&all.orders(), "connect.describe");
    ends(&mut all, &call, answer);
    service(&all)
}

/// Google's sentence about the use of data. It has to stand there word for word.
const NOTE: &str = "Without billing, Google may use what you send to improve its products, except in the EEA, Switzerland and \
                    the UK.";

#[test]
fn the_note_of_a_service_stands_there_word_for_word() {
    let answer = about_the_services();
    let read: Value = serde_json::from_slice(&answer).unwrap();
    let mut keys = 0;
    for (provider, row) in read["result"]["providers"].as_object().unwrap() {
        let page = about(provider, &answer);
        if row["mode"] == "key" {
            let expected = (provider == "google").then_some(NOTE);
            assert_eq!(page.about.unwrap().note.as_deref(), expected, "{provider}");
            keys += 1;
        } else {
            assert_eq!(page.trouble, Some(Why::NoSuchService), "{provider}");
        }
    }
    assert!(keys > 3);

    let with_note = |note: Value| {
        let mut read = read.clone();
        read["result"]["providers"]["google"]["note"] = note;
        about("google", read.to_string().as_bytes())
            .about
            .unwrap()
            .note
    };
    for none in [Value::Null, json!(""), json!(" ")] {
        assert_eq!(with_note(none), None);
    }
    let long = "Nobody cuts this. ".repeat(5_000);
    assert_eq!(with_note(json!(long)).as_deref(), Some(long.trim()));
    assert_eq!(
        with_note(json!("one\u{202e}two")).as_deref(),
        Some("one two")
    );
}

/// The app doesn't ask for the list of all sign-ins, and nothing in it reads that answer. Its rows have the same members and
/// more, so each one is put into the answer that is read.
#[test]
fn a_row_from_the_list_of_all_sign_ins_reads_the_same() {
    let recorded = sample("login-provider-note-v1/login-providers.json");
    let rows = recorded["cases"]["phone"]["body"]["result"]["providers"]
        .as_array()
        .unwrap();
    let mut keys = 0;
    for row in rows.iter().filter(|row| row["mode"] == "key") {
        let provider = row["provider"].as_str().unwrap();
        let page = about(provider, &answer(json!({"providers": {provider: row}})));
        let expected = (provider == "google").then_some(NOTE);
        assert_eq!(page.about.expect(provider).note.as_deref(), expected);
        keys += 1;
    }
    assert!(keys > 50, "{keys}");
}

/// Every address that the owner of the rules takes or refuses.
#[test]
fn the_form_takes_the_addresses_that_the_vault_takes() {
    let (mut good, mut bad) = (0, 0);
    let mut wrong = Vec::new();
    let mut check = |kind: &str, scope: &Value, is_good: bool, name: &str| {
        let is_key = kind == "agent_api_key";
        let single = vec![scope.clone()];
        let plural = if is_key { "rules" } else { "origins" };
        let entries = scope[plural].as_array().unwrap_or(&single);
        let most = if is_key { 8 } else { 4 };
        if entries.len() > most {
            // The form has no room for so many.
            return;
        }
        let mut all = opened(1, &list(&[], &[]));
        let sheet = all.open_form().unwrap();
        all.edit(sheet, Edit::Name("new".into()));
        if !is_key {
            all.edit(sheet, Edit::Kind(SecretKind::Login));
            types(&mut all, sheet, Field::Password, "test-only-password");
        }
        types(&mut all, sheet, Field::Key, KEY);
        for (index, entry) in entries.iter().enumerate() {
            if index > 0 {
                all.edit(
                    sheet,
                    if is_key {
                        Edit::AddAddress
                    } else {
                        Edit::AddSite
                    },
                );
            }
            if is_key {
                let host = entry["host"].as_str().unwrap();
                let host = match host.contains(':') {
                    true => format!("[{host}]"),
                    false => host.to_owned(),
                };
                let port = match &entry["port"] {
                    Value::Null => String::new(),
                    Value::String(port) => format!(":{port}"),
                    port => format!(":{port}"),
                };
                all.edit(sheet, Edit::Address(index, format!("{host}{port}")));
                let path = entry["path_prefix"].as_str().unwrap_or_default();
                all.edit(sheet, Edit::Path(index, path.into()));
            } else {
                let site = entry.as_str().or(entry["origin"].as_str()).unwrap();
                all.edit(sheet, Edit::Site(index, site.into()));
            }
        }
        if form(&all).can_save != is_good {
            wrong.push(format!("{name}: {scope}, and it should be {is_good}"));
        }
        if is_good { good += 1 } else { bad += 1 }
    };
    // What somebody pastes means the same without these, so the form takes it and sends what the vault takes.
    let cleaned = [
        "host-uppercase",
        "trailing-dot",
        "prefix-'/'",
        "prefix-grammar-before-cap",
        "/repos/a/",
        "prefix-''",
        "relative",
        "exact-singleton",
        "origin-singleton",
        "legacy-host-wildcard",
        "input-empty-prefix",
        "login-origin-path",
        "legacy-host-unicode",
        "host-grammar-before-cap",
        "precedence-origin-singleton",
    ];
    let of_the_vault = sample("multi-host/secret-scope-match-v1.json");
    for case in of_the_vault["cases"].as_array().unwrap() {
        let name = case["case"].as_str().unwrap();
        if case["form"] == "input" && !cleaned.iter().any(|one| name.contains(one)) {
            let is_good = case["expect"].is_string();
            check(
                case["kind"].as_str().unwrap(),
                &case["scope"],
                is_good,
                name,
            );
        }
    }
    let cleaned = [
        "one exact rule with a port",
        "trailing dot",
        "surrounding space",
        "IPv6 in capitals",
        "IPv6 in brackets",
        "wildcard in the single form",
        "a list of ports",
        "a port beside",
        "port: null",
        "port: text",
        "a port inside",
        "port: a float",
        "a bad port is a shape error",
        "an IPv6 network",
        // As an address that somebody pastes, this is a number with the path `/8`, and the fields show it that way.
        "an IPv4 network",
    ];
    let of_the_rules = sample("secret-rules-port-address-v1/secret_rules_scope.json");
    for group in ["SC1", "SC2"] {
        for case in of_the_rules["groups"][group].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            if case["form"] == "input" && !cleaned.iter().any(|one| name.contains(one)) {
                let kind = case["scope_kind"].as_str().unwrap();
                check(kind, &case["scope"], group == "SC1", name);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(good > 60 && bad > 90, "{good} good and {bad} bad ones");
}
