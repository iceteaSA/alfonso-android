//! Computers whose vaults answer, and the page that comes out.

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hpke::{
    Deserializable, Kem, OpModeR, aead::ChaCha20Poly1305, kdf::HkdfSha256, kem::X25519HkdfSha256,
    single_shot_open,
};
pub use phone_secrets::{seal::*, *};
pub use serde_json::{Value, json};

/// The moment at which most tests look. The recorded ids of deposits begin with it.
pub const NOW: Millis = 1_700_000_000_000;

pub fn clocks(at: Millis) -> phone_secrets::Now {
    phone_secrets::Now { real: at }
}
pub const MINUTE: Millis = 60_000;
pub const DAY: Millis = 24 * 60 * MINUTE;

pub const NAMES: [&str; 3] = ["studio", "travel", "attic"];

/// The private halves of the recorded samples: the phone's, the vault's, and what the new key of a seal is made from.
pub const PHONE: [u8; 32] = [3; 32];
pub const VAULT: [u8; 32] = [9; 32];
pub const RANDOM: [u8; 32] = [4; 32];

pub fn key(index: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[index]))
}

/// The name of a computer's vault. The first one is that of the samples.
pub fn vault(index: usize) -> String {
    let digit = ["2", "3", "4"][index];
    format!("fed-computer:{}", digit.repeat(32))
}

pub fn computer(index: usize) -> Computer {
    Computer {
        key: key(index),
        name: NAMES[index].into(),
        vault: vault(index).into(),
        keeps_secrets: Some(true),
        keeps_alone: Some(true),
        deletes_elsewhere: false,
        offers_revoke: true,
        edits_keys: None,
    }
}

pub fn at(index: usize) -> At {
    At {
        key: key(index),
        name: NAMES[index].into(),
    }
}

pub fn text(words: &str) -> Arc<str> {
    words.into()
}

pub fn answer(result: Value) -> Vec<u8> {
    json!({"result": result}).to_string().into_bytes()
}

pub fn refusal(code: &str) -> Vec<u8> {
    answer(json!({"error": {"code": code, "class": "permanent"}}))
}

pub fn shared_home() -> Vec<u8> {
    answer(json!({"home": true, "home_member_id": null, "mode": "fleet"}))
}

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn incarnation(number: u64) -> String {
    format!("{number:032x}")
}

/// A key without permissions, as a vault lists it that shares its permissions.
pub fn secret(name: &str) -> Value {
    json!({
        "name": name, "kind": "agent_api_key", "incarnation": incarnation(1), "state": "active",
        "host": "api.example.com", "location": "authorization_bearer", "grants": [], "flow_grants": [],
        "fleet_grants": [],
    })
}

/// A lasting permission of Ada's.
pub fn grant(digit: char, state: &str) -> Value {
    json!({
        "grant_id": digit.to_string().repeat(32), "record_digest": digit.to_string().repeat(64),
        "holder": {"kind": "agent", "agent_id": "ada", "workers": false}, "duration": "permanent", "state": state,
    })
}

/// The list of a vault that shares its permissions. `others` are the permissions for `github` on other computers.
/// A vault of today: it takes a port, too.
pub fn list(secrets: &[Value], others: &[(usize, Vec<Value>)]) -> Vec<u8> {
    let others: Vec<Value> = (others.iter())
        .map(|(index, grants)| {
            json!({"computer": vault(*index), "secrets": [{"name": "github", "sync": {"items": []}, "fleet_grants": grants}]})
        })
        .collect();
    answer(json!({
        "mode": "fleet", "catch_up": {"complete": true}, "secrets": secrets, "other_computers": others,
        "rule_ports": true,
    }))
}

/// `github` with these permissions on the first computer, and these on others.
pub fn github(own: &[Value], others: &[(usize, Vec<Value>)]) -> Vec<u8> {
    list(
        &[with(secret("github"), json!({"fleet_grants": own}))],
        others,
    )
}

/// The calls of these orders for this operation.
pub fn calls(orders: &[Order], operation: &str) -> Vec<Call> {
    (orders.iter())
        .filter_map(|order| match order {
            Order::Ask(call) | Order::Change(call) if call.operation == operation => {
                Some(call.clone())
            }
            _ => None,
        })
        .collect()
}

pub fn only_call(orders: &[Order], operation: &str) -> Call {
    let mut calls = calls(orders, operation);
    assert_eq!(calls.len(), 1, "{operation} in {orders:#?}");
    calls.remove(0)
}

pub fn params(call: &Call) -> Value {
    serde_json::from_str(call.params.as_str()).expect("JSON")
}

pub fn ends(all: &mut Secrets, call: &Call, body: &[u8]) {
    assert_eq!(all.ended(call.id, End::Answer(body), clocks(NOW)), None);
}

/// So many paired computers with a session, and nobody has asked them anything.
pub fn paired(computers: usize) -> Secrets {
    let mut all = Secrets::new();
    all.set_computers((0..computers).map(computer).collect(), NOW);
    for index in 0..computers {
        all.session(&key(index), true, NOW);
    }
    assert_eq!(all.orders(), []);
    all
}

/// The page is open, and every computer shares its permissions. The first one has this list.
pub fn opened(computers: usize, body: &[u8]) -> Secrets {
    let mut all = paired(computers);
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    has_list(&mut all, body);
    all
}

/// The list that is asked for has come.
pub fn has_list(all: &mut Secrets, body: &[u8]) {
    let orders = all.orders();
    let last = the_list_of_the_page(all, &orders);
    ends(all, &last, body);
}

/// The newest reading of the list that the page lives from. Those of the other computers are read beside it.
pub fn the_list_of_the_page(all: &Secrets, orders: &[Order]) -> Call {
    let Kept::At { computer, .. } = all.page(NOW).kept else {
        panic!("no computer keeps the secrets");
    };
    let mut lists = calls(orders, "secret.list");
    lists.retain(|call| call.computer == computer.key);
    lists.pop().expect("the list is read")
}

/// The person looks again, and this is the list.
pub fn looks_again(all: &mut Secrets, body: &[u8]) {
    all.open(NOW);
    let orders = all.orders();
    for call in calls(&orders, "secret.home") {
        ends(all, &call, &shared_home());
    }
    let last = the_list_of_the_page(all, &orders);
    ends(all, &last, body);
}

pub fn shown(all: &Secrets) -> Shown {
    all.page(NOW).list.expect("a list")
}

pub fn card(all: &Secrets, name: &str) -> Card {
    let cards = shown(all).cards;
    (cards.into_iter().find(|card| *card.key.name == *name)).expect("the card")
}

/// Every permission on the page, at this moment.
pub fn rows(all: &Secrets, now: Millis) -> Vec<Row> {
    let Some(list) = all.page(now).list else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for card in list.cards {
        rows.extend(card.here);
        rows.extend(card.others.into_iter().flat_map(|one| one.rows));
    }
    for one in list.elsewhere {
        rows.extend(one.others.into_iter().flat_map(|one| one.rows));
    }
    rows.extend(list.ssh_keys.into_iter().flat_map(|one| one.rows));
    rows
}

pub fn only_row(all: &Secrets) -> Row {
    let mut rows = rows(all, NOW);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    rows.remove(0)
}

pub fn ended(all: &Secrets) -> Vec<Ended> {
    all.page(NOW)
        .said
        .into_iter()
        .map(|said| said.what)
        .collect()
}

pub fn form(all: &Secrets) -> FormPage {
    match all.sheet() {
        Some(Sheet::Add(form)) => *form,
        other => panic!("no form: {other:?}"),
    }
}

pub fn service(all: &Secrets) -> ServicePage {
    match all.sheet() {
        Some(Sheet::Service(page)) => *page,
        other => panic!("no service: {other:?}"),
    }
}

pub fn typed(value: &str) -> Typed {
    Typed::new(value.as_bytes().to_vec())
}

/// Somebody types this into a sealed field.
pub fn types(all: &mut Secrets, sheet: SheetId, field: Field, value: &str) {
    let looked = look(&typed(value), &field);
    all.edit(sheet, Edit::Sealed(field, looked));
}

/// A good key.
pub const KEY: &str = "sk-0123456789abcdef";

/// A form that can be saved.
pub fn filled(all: &mut Secrets, name: &str) -> SheetId {
    let sheet = all.open_form().expect("something can be added");
    all.edit(sheet, Edit::Name(name.into()));
    all.edit(sheet, Edit::Address(0, "api.example.com".into()));
    types(all, sheet, Field::Key, KEY);
    assert!(form(all).can_save, "{:#?}", form(all));
    sheet
}

/// The ten bytes with which the id of a deposit becomes the recorded `01HF7YAT000000000000000001`.
pub const FIRST: [u8; 10] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

/// The answer to `secret.deposit_keys` of the computer with this number. All of these vaults have the same key.
pub fn keys(index: usize) -> Vec<u8> {
    let public = "57db4b359f23ae5e146e4e2512056704722506348c150c14753d0c933d04d421";
    answer(json!({
        "member_id": vault(index),
        "keys": [{"state": "current", "key_id": "0123456789abcdef", "pub": public}],
    }))
}

/// From the answer with the vault's key to the seal.
pub fn to_seal(all: &mut Secrets, index: usize) -> (SavingId, ToSeal) {
    let call = only_call(&all.orders(), "secret.deposit_keys");
    ends(all, &call, &keys(index));
    match &all.orders()[..] {
        [Order::Seal(id, to_seal)] => (id.clone(), (**to_seal).clone()),
        other => panic!("nothing to seal: {other:?}"),
    }
}

pub fn seals(to_seal: &ToSeal, values: Values) -> Result<Sealed, CantSeal> {
    seal(
        to_seal,
        values,
        &DepositKey::take(&mut PHONE.clone()),
        RANDOM,
    )
}

/// "Save" seals the value and hands off one call without writing down the seal.
pub fn saves(all: &mut Secrets, sheet: SheetId, values: Values, index: usize) -> (SavingId, Call) {
    all.save(sheet, FIRST, NOW);
    let (id, to_seal) = to_seal(all, index);
    all.sealed(&id, Ok(seals(&to_seal, values).expect("it can be sealed")));
    let orders = all.orders();
    match &orders[..] {
        [Order::Wipe, Order::Change(call)] => (id, call.clone()),
        other => panic!("it goes out: {other:?}"),
    }
}

pub fn decode(text: &Value) -> Vec<u8> {
    URL_SAFE_NO_PAD
        .decode(text.as_str().expect("a text"))
        .expect("base64")
}

/// Opens a deposit as the vault does. `None` if it's bound to something else.
pub fn opens(params: &Value, info: &str, bound_to: &[u8]) -> Option<Vec<u8>> {
    type Suite = X25519HkdfSha256;
    let own = <Suite as Kem>::PrivateKey::from_bytes(&VAULT).unwrap();
    let phone = <Suite as Kem>::PrivateKey::from_bytes(&PHONE).unwrap();
    let enc = <Suite as Kem>::EncappedKey::from_bytes(&decode(&params["enc_b64url"])).unwrap();
    single_shot_open::<ChaCha20Poly1305, HkdfSha256, Suite>(
        &OpModeR::Auth(Suite::sk_to_pk(&phone)),
        &own,
        &enc,
        info.as_bytes(),
        &decode(&params["ciphertext_b64url"]),
        bound_to,
    )
    .ok()
}

pub const SECRET_INFO: &str = "cortexkit/claustrum/secret-deposit/v1";

/// The bytes of fields as the vault frames them.
pub fn framed(fields: &[&str]) -> Vec<u8> {
    let mut all = Vec::new();
    for field in fields {
        all.extend_from_slice(&(field.len() as u64).to_le_bytes());
        all.extend_from_slice(field.as_bytes());
    }
    all
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
