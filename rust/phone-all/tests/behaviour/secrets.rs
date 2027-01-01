//! The saved keys of all computers in the toy world. Its vaults open what the phone has sealed, and check what it has signed.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use hpke::{
    Deserializable, Kem, OpModeR, Serializable as _, aead::ChaCha20Poly1305, kdf::HkdfSha256,
    kem::X25519HkdfSha256, single_shot_open,
};
use p256::ecdsa::signature::{Signer as _, Verifier as _};
use p256::ecdsa::{Signature, SigningKey};
use phone_all::{OnSecrets, OpenSecrets, Secrets, SecretsPage, Typed};
use phone_approval::Signer;
use phone_approval::phone_signed::{Pairing, PublicKey};
use phone_feature::world::{Dice, Said, Toy, run, run_one};
use phone_feature::{
    Call, Change, ComputerKey, DepositSecret, Event, Facts, Feature, Key, Millis, Now, Offers,
    Order, Portrait, PortraitSize, Random, SignEnd, SigningHere, TapEnd, Whose,
};
use phone_secrets::{
    Card, CardKey, ChoiceState, Delete, Edit, EditPage, Ended, Field, FormPage, Holder, HowFar,
    KeepEnd, KeepOffer, Kept, OnEdit, Row, RowState, Saving, SecretKind, Sheet, Shown,
};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::by_hand::{Phone, computer, facts, key, later};

type Suite = X25519HkdfSha256;

const DEVICE: &str = "75877bb41d393b5fb8455ce60ecd8dda";
/// The private key with which the phone seals. No byte of it stands anywhere else.
const PHONE: [u8; 32] = *b"the-private-key-of-this-phone-07";
/// A vault forgets after this time that it was asked for a delete.
const WAITS: Millis = 600_000;
/// So long another computer takes until it has heard of a "Revoke".
const HEARS: Millis = 60_000;
/// Where every new key of these tests is used.
const PASTED: &str = "https://API.example.com/v1/";

const KEEPS: &str = "manage.secret_set_this_computer_only";

// What the vault has recorded.

fn recorded(text: &str) -> Value {
    serde_json::from_str(text).expect("a sample is JSON")
}

macro_rules! sample {
    ($path:literal) => {
        recorded(include_str!(concat!(
            "../../../phone-secrets/fixtures/",
            $path
        )))
    };
}

/// The recorded list of a vault, in the newer form in which all computers have the same secrets. Each secret and each permission in this
/// test is made from the first one in it.
static SHARED: LazyLock<Value> = LazyLock::new(|| {
    let mut cases = sample!("secrets-page-fleet-v1.2/cases.json");
    cases["fleet_own_grants"]["desktop"]["reply"].take()
});
static SERVICES: LazyLock<Value> = LazyLock::new(|| {
    let mut cases = sample!("connect-flow-v1.7/connect-describe.json");
    cases["cases"]["phone"]["body"].take()
});
static DELETED: LazyLock<Value> =
    LazyLock::new(|| sample!("vault-wire-contract-v1/delete.result.json"));
static STORED: LazyLock<Value> =
    LazyLock::new(|| sample!("vault-wire-contract-v1/deposit.result.stored.json"));
static KEYS: LazyLock<Value> =
    LazyLock::new(|| sample!("vault-wire-contract-v1/deposit_keys.result.json"));

// The keys

fn approval_key() -> &'static SigningKey {
    static KEY: LazyLock<SigningKey> =
        LazyLock::new(|| SigningKey::from_slice(&[7; 32]).expect("a key"));
    &KEY
}

fn public() -> PublicKey {
    static PUBLIC: LazyLock<PublicKey> = LazyLock::new(|| {
        let public = approval_key().verifying_key().to_encoded_point(false);
        PublicKey::new(public.as_bytes()).expect("a key")
    });
    PUBLIC.clone()
}

fn signs_at_vault() -> SigningHere {
    SigningHere::Ready(Box::new(Signer {
        key: public(),
        pairing: Pairing::new(DEVICE),
        session: None,
    }))
}

fn sign(bytes: &[u8]) -> Vec<u8> {
    let signature: Signature = approval_key().sign(bytes);
    signature.to_der().as_bytes().to_vec()
}

/// The private key of a vault. The last sign of its computer's key says which.
fn private(computer: &ComputerKey) -> <Suite as Kem>::PrivateKey {
    let last = computer.as_str().as_bytes()[63];
    <Suite as Kem>::PrivateKey::from_bytes(&[last; 32]).expect("a key")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn vault_of(computer: &ComputerKey) -> String {
    format!("fed-computer:{}", &computer.as_str()[32..])
}

fn decoded(value: &Value) -> Vec<u8> {
    let text = value.as_str().unwrap_or_default();
    URL_SAFE_NO_PAD.decode(text).unwrap_or_default()
}

/// One field of what is sealed, or of what the seal is bound to: its length, and then itself.
fn framed(fields: &[&[u8]]) -> Vec<u8> {
    let mut all = Vec::new();
    for field in fields {
        all.extend_from_slice(&(field.len() as u64).to_le_bytes());
        all.extend_from_slice(field);
    }
    all
}

/// Opens a seal as the vault does it: with its own key, only from this phone, and only with the fields that stand beside it.
fn opened(computer: &ComputerKey, params: &Value, info: &[u8], bound_to: &[u8]) -> Option<Vec<u8>> {
    let phone = <Suite as Kem>::PrivateKey::from_bytes(&PHONE).expect("a key");
    let enc = <Suite as Kem>::EncappedKey::from_bytes(&decoded(&params["enc_b64url"])).ok()?;
    single_shot_open::<ChaCha20Poly1305, HkdfSha256, Suite>(
        &OpModeR::Auth(Suite::sk_to_pk(&phone)),
        &private(computer),
        &enc,
        info,
        &decoded(&params["ciphertext_b64url"]),
        bound_to,
    )
    .ok()
}

/// What a vault finds in the seal of a new secret, as the values in their order.
fn opened_secret(computer: &ComputerKey, params: &Value) -> Option<Vec<Vec<u8>>> {
    let text = |name: &str| params[name].as_str().unwrap_or_default().as_bytes();
    let kind = params["kind"].as_str()?;
    let form: &[u8] = match kind {
        "local_program" => b"ck-secret-deposit-aad/v2",
        _ => b"ck-secret-deposit-aad/v1",
    };
    let mut bound: Vec<&[u8]> = vec![
        form,
        text("deposit_id"),
        text("member_id"),
        text("name"),
        kind.as_bytes(),
    ];
    match kind {
        "agent_api_key" => bound.extend([text("host"), text("path_prefix"), text("location")]),
        "site_login" => bound.push(text("origin")),
        _ => bound.extend([&b"sudo"[..], b"sudo_password", b"1", b"root"]),
    }
    let info = b"cortexkit/claustrum/secret-deposit/v1";
    let plain = opened(computer, params, info, &framed(&bound))?;
    let mut rest = &plain[..];
    let mut values = Vec::new();
    while !rest.is_empty() {
        let (length, after) = rest.split_first_chunk::<8>()?;
        let length = usize::try_from(u64::from_le_bytes(*length)).ok()?;
        values.push(after.get(..length)?.to_vec());
        rest = &after[length..];
    }
    (values.remove(0) == b"ck-secret-deposit-plaintext/v1").then_some(values)
}

// What must not be found

/// Looks through everything that the feature orders for what must never leave it: the typed values, and the phone's private key.
#[derive(Default)]
struct Watched {
    /// Each form of each value that was typed, and of the phone's private key.
    secret: Vec<String>,
    found: Option<String>,
}

/// Every form in which these bytes could stand in a text.
fn forms(value: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(value).into_owned();
    let mut forms = vec![hex(value), hex(value).to_uppercase()];
    // As one part of a longer list of bytes, in the way in which `Debug` writes it.
    let list: Vec<String> = value.iter().map(u8::to_string).collect();
    forms.push(list.join(", "));
    forms.push(list.join(","));
    let json = Value::from(text.as_str()).to_string();
    forms.push(json.trim_matches('"').to_owned());
    // Somewhere in the middle of something else, a value has one of three forms in base64. The signs at its ends have bits of others.
    for before in 0..3 {
        let whole = [&vec![0; before][..], value].concat();
        let end = whole.len() / 3 * 4;
        let start = [0, 4, 4][before];
        for text in [STANDARD.encode(&whole), URL_SAFE_NO_PAD.encode(&whole)] {
            forms.push(text[start..end].to_owned());
        }
    }
    forms.push(text);
    forms
}

impl Watched {
    fn hides(&mut self, value: &[u8]) {
        self.secret.extend(forms(value));
    }

    fn sees(&mut self, what: &str, text: &str) {
        let found = self.secret.iter().any(|form| text.contains(form.as_str()));
        if found && self.found.is_none() {
            self.found = Some(format!("a typed value or the phone's key stands in {what}"));
        }
    }

    fn sees_bytes(&mut self, what: &str, bytes: &[u8]) {
        self.sees(what, &String::from_utf8_lossy(bytes));
        self.sees(what, &hex(bytes));
    }

    fn sees_order(&mut self, order: &Order<OpenSecrets, SecretsPage>) {
        // Pages and lines for the record are all text, and nothing may be in the `Debug` of the rest either.
        self.sees("an order", &format!("{order:?}"));
        match order {
            Order::Ask { call, .. } => self.sees("a question", &call.params),
            Order::Tap(tap) | Order::TapOnce(tap) => {
                if let Change::Call { call, .. } = &tap.change {
                    self.sees("a change", &call.params);
                }
            }
            Order::Keep {
                value: Some(value), ..
            } => self.sees_bytes("what is kept", value),
            Order::Sign { bytes, .. } => self.sees_bytes("what is signed", bytes),
            _ => {}
        }
    }
}

type Watch = Arc<Mutex<Watched>>;

/// The feature, with somebody who reads everything that comes out of it.
struct Overheard(Secrets, Watch);

impl Feature for Overheard {
    const NAME: &'static str = Secrets::NAME;
    const CHANGES: &'static [(&'static str, &'static str)] = Secrets::CHANGES;
    const KEEPS: usize = Secrets::KEEPS;
    const LASTS: usize = Secrets::LASTS;
    const SEALS: bool = Secrets::SEALS;
    type Open = OpenSecrets;
    type Input = OnSecrets;
    type Page = SecretsPage;

    fn new(random: Random) -> Self {
        Self(Secrets::new(random), Watch::default())
    }

    fn hears(
        &mut self,
        event: Event<OpenSecrets, OnSecrets>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<OpenSecrets, SecretsPage>> {
        let orders = self.0.hears(event, facts, now);
        let mut watch = self.1.lock().expect("nobody panics with it");
        orders.iter().for_each(|order| watch.sees_order(order));
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        self.0.wake_at()
    }
}

// The computers

/// A permission of a Fonso for one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Grant {
    number: u64,
    fonso: usize,
    /// The computer on which it counts, by its place.
    on: usize,
    /// It was taken back at this moment, and its computer hasn't heard of it yet.
    removing: Option<Millis>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Secret {
    name: String,
    incarnation: u64,
    /// The members of its row that say what it is and where it's used.
    used: Value,
    grants: Vec<Grant>,
    /// It's kept on this computer only, since this moment. The others hear of it a while later. A password for sudo is kept so from
    /// the beginning, and no other computer ever has it.
    kept: Option<(usize, Millis)>,
}

impl Secret {
    fn is_at(&self, at: usize, now: Millis) -> bool {
        (self.kept).is_none_or(|(on, since)| on == at || (!self.is_local() && since + HEARS > now))
    }

    fn is_only_at(&self, at: usize) -> bool {
        self.kept.is_some_and(|(on, _)| on == at)
    }

    /// It belongs to one computer by its kind.
    fn is_local(&self) -> bool {
        self.used["kind"] == "local_program"
    }

    /// The person has decided that it's kept there only, so its row says so. A row of a local one doesn't, because there was nothing to
    /// decide. It names its versions, and a delete names them, too: the vaults keep a copy of it for each other.
    fn is_said_to_be_only_at(&self, at: usize) -> bool {
        !self.is_local() && self.is_only_at(at)
    }
}

/// A request to delete that a vault still knows.
struct Request {
    at: ComputerKey,
    id: String,
    statement: Vec<u8>,
    incarnation: u64,
    until: Millis,
}

/// What a vault has said of its list last.
struct Served {
    nth: u64,
    secrets: Vec<Secret>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wants {
    Anything,
    Deleting,
    Saving,
    Keeping,
}

/// How often each thing has really happened, over all lives of the toy world. The test fails when one of them is too rare.
#[derive(Default)]
struct Reached {
    counts: Mutex<BTreeMap<&'static str, usize>>,
}

impl Reached {
    fn is(&self, what: &'static str) {
        let mut counts = self.counts.lock().expect("nobody panics with it");
        *counts.entry(what).or_default() += 1;
    }
}

struct Computers {
    /// What the person has opened the page for. Without such lives, hardly anybody would get to the last step of a delete.
    wants: Wants,
    now: Millis,
    last: u64,
    /// All computers have all secrets. Otherwise only the one at this place, as with older vaults.
    home: Option<usize>,
    /// The vaults say themselves that a permission is being removed.
    says_removing: bool,
    /// The vault at this place knows the phone by other keys, so it refuses every change.
    refuses: Option<usize>,
    secrets: Vec<Secret>,
    /// What other computers say that they allowed, as every list has it. `null` for vaults that say nothing about it.
    reports: Value,
    served: BTreeMap<ComputerKey, Served>,
    /// The last change at each vault, by a number that rises with each list and each change. So a list with a higher one knows of it.
    changed: BTreeMap<ComputerKey, u64>,
    requests: Vec<Request>,
    /// The vaults that don't know the phone's keys just now.
    forgot: BTreeSet<ComputerKey>,
    /// What they have refused for that reason, without looking at it. Each may come once more.
    unheard: BTreeSet<String>,
    /// The permission whose "Revoke" was tapped last, and of each name the life whose "Delete" was.
    pressed: u64,
    pressed_delete: BTreeMap<String, u64>,
    /// What the person has said yes to.
    yes_to_delete: BTreeSet<(String, u64)>,
    signed: BTreeSet<Vec<u8>>,
    yes_to_revoke: BTreeMap<u64, usize>,
    /// What the person has tapped to have kept on this computer, or shared again.
    yes_to_keep: Vec<(String, usize, bool)>,
    /// What stands in the fields of the open form, as the person has typed it.
    typed: BTreeMap<String, Vec<u8>>,
    /// The values of each "Save", by the name of what is saved.
    saves: Vec<(String, Vec<Vec<u8>>)>,
    /// Every sealed secret that has arrived, byte for byte.
    deposits: BTreeMap<String, String>,
    /// The first thing that the phone has sent and that no phone may send, such as a delete that nobody has signed.
    wrong: Option<String>,
    watch: Watch,
    reached: Arc<Reached>,
}

fn place(computer: &ComputerKey) -> usize {
    (1..=3)
        .position(|number| key(number) == *computer)
        .expect("one of the three")
}

fn place_key(place: usize) -> ComputerKey {
    key(u32::try_from(place + 1).expect("a small number"))
}

fn answer(result: Value) -> Said {
    Said::Body(json!({ "result": result }).to_string().into())
}

fn no(code: &str) -> Said {
    answer(json!({"error": {"code": code, "class": "permanent"}}))
}

fn key_for_an_api() -> Value {
    json!({"kind": "agent_api_key", "host": "api.example.com", "path_prefix": "/v1", "location": "authorization_bearer"})
}

impl Computers {
    fn new(dice: &mut Dice, reached: Arc<Reached>) -> Self {
        let watch = Watch::default();
        watch.lock().expect("a new one").hides(&PHONE);
        let wants = [
            Wants::Anything,
            Wants::Deleting,
            Wants::Saving,
            Wants::Keeping,
        ];
        let mut new = Self {
            wants: wants[dice.below(4)],
            now: 0,
            last: 0,
            home: dice.once_in(4).then(|| dice.below(3)),
            says_removing: dice.once_in(2),
            refuses: dice.once_in(6).then(|| dice.below(3)),
            secrets: Vec::new(),
            reports: Value::Null,
            served: BTreeMap::new(),
            changed: BTreeMap::new(),
            requests: Vec::new(),
            forgot: BTreeSet::new(),
            unheard: BTreeSet::new(),
            pressed: 0,
            pressed_delete: BTreeMap::new(),
            yes_to_delete: BTreeSet::new(),
            signed: BTreeSet::new(),
            yes_to_revoke: BTreeMap::new(),
            yes_to_keep: Vec::new(),
            typed: BTreeMap::new(),
            saves: Vec::new(),
            deposits: BTreeMap::new(),
            wrong: None,
            watch,
            reached,
        };
        for number in 0..2 + dice.below(4) {
            new.is_saved(format!("key-{number}"), key_for_an_api());
            for _ in 0..dice.below(4) {
                new.is_allowed(dice);
            }
        }
        new
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    fn is_wrong(&mut self, why: impl Into<String>) {
        self.wrong.get_or_insert(why.into());
    }

    /// Somebody has a new secret under this name.
    fn is_saved(&mut self, name: String, used: Value) -> u64 {
        let incarnation = self.next();
        self.secrets.push(Secret {
            name,
            incarnation,
            used,
            grants: Vec::new(),
            kept: None,
        });
        incarnation
    }

    /// A Fonso gets the newest secret on some computer.
    fn is_allowed(&mut self, dice: &mut Dice) {
        let number = self.next();
        let on = self.home.unwrap_or_else(|| dice.below(3));
        if let Some(secret) = self.secrets.last_mut() {
            let on = secret.kept.map_or(on, |(on, _)| on);
            secret.grants.push(Grant {
                number,
                // The last one lives on no computer that is paired.
                fonso: dice.below(5),
                on,
                removing: None,
            });
        }
    }

    fn keeps_secrets(&self, at: usize) -> bool {
        self.home.is_none_or(|home| home == at)
    }

    // The answers

    fn list(&mut self, computer: &ComputerKey) -> Said {
        let at = place(computer);
        if !self.keeps_secrets(at) {
            return no("secret_home_elsewhere");
        }
        let nth = self.next();
        let mut secrets = self.secrets.clone();
        secrets.retain(|its| its.is_at(at, self.now));
        let rows: Vec<Value> = secrets.iter().map(|its| self.row(its, at)).collect();
        let mut body = SHARED.clone();
        let list = &mut body["result"];
        list["secrets"] = rows.into();
        list["ssh_keys"] = json!([]);
        list["rule_ports"] = true.into();
        if self.home.is_some() {
            let list = list.as_object_mut().expect("an object");
            list.remove("mode");
            list.remove("catch_up");
        } else {
            let others = (0..3).filter(|other| *other != at);
            list["other_computers"] = others.map(|other| self.of_another(other)).collect();
            if !self.reports.is_null() {
                list["shown_grants"] = self.reports.clone();
            }
        }
        self.served
            .insert(computer.clone(), Served { nth, secrets });
        Said::Body(body.to_string().into())
    }

    fn row(&self, secret: &Secret, at: usize) -> Value {
        let mut row = SHARED["result"]["secrets"][0].clone();
        let members = row.as_object_mut().expect("an object");
        for name in ["host", "path_prefix", "location"] {
            members.remove(name);
        }
        for (name, member) in secret.used.as_object().expect("an object") {
            members.insert(name.clone(), member.clone());
        }
        row["name"] = secret.name.as_str().into();
        row["incarnation"] = format!("{:032x}", secret.incarnation).into();
        row["revision"] = 1.into();
        let own = secret.grants.iter().filter(|grant| grant.on == at);
        if self.home.is_some() {
            row["fleet_grants"].take();
            let older = |grant: &Grant| {
                json!({
                    "grant_id": format!("{:032x}", grant.number), "scope": {"kind": "head"}, "coverage": "scope",
                    "duration": "permanent", "agent_id": fonso_id(grant.fonso),
                })
            };
            let members = row.as_object_mut().expect("an object");
            members.remove("fleet_grants");
            members.insert("grants".into(), own.map(older).collect());
        } else {
            row["fleet_grants"] = own.map(|grant| self.grant(grant)).collect();
            let version = json!({"item_id": format!("{:032x}", secret.incarnation), "version": 1});
            row["sync"] = json!({ "items": [version] });
        }
        if secret.is_said_to_be_only_at(at) {
            row["this_computer_only"] = true.into();
            row.as_object_mut().expect("an object").remove("sync");
        }
        row
    }

    fn grant(&self, grant: &Grant) -> Value {
        let mut row = SHARED["result"]["secrets"][0]["fleet_grants"][0].clone();
        row["grant_id"] = format!("{:032x}", grant.number).into();
        row["record_digest"] = format!("{:064x}", grant.number).into();
        row["holder"]["agent_id"] = fonso_id(grant.fonso).into();
        if grant.removing.is_some() && self.says_removing {
            row["removing"] = true.into();
        }
        row
    }

    fn of_another(&self, other: usize) -> Value {
        let secrets = self.secrets.iter().filter_map(|secret| {
            let its = secret.grants.iter().filter(|grant| grant.on == other);
            let its: Vec<Value> = its.map(|grant| self.grant(grant)).collect();
            (!its.is_empty())
                .then(|| json!({"name": secret.name, "sync": {"items": []}, "fleet_grants": its}))
        });
        let secrets: Vec<Value> = secrets.collect();
        json!({"computer": vault_of(&place_key(other)), "secrets": secrets})
    }

    // The changes

    fn revokes(&mut self, computer: &ComputerKey, params: &Value) -> Said {
        let number = number_of(params["grant_id"].as_str().unwrap_or_default());
        match self.yes_to_revoke.get_mut(&number) {
            Some(left) if *left > 0 => *left -= 1,
            _ => self.is_wrong("a permission is taken back that nobody said yes to"),
        }
        let at = place(computer);
        let now = self.now;
        for secret in &mut self.secrets {
            let mut its = secret.grants.iter_mut();
            if let Some(grant) = its.find(|grant| grant.number == number) {
                if grant.on == at {
                    secret.grants.retain(|grant| grant.number != number);
                    self.reached.is("a permission was taken back here");
                } else {
                    grant.removing.get_or_insert(now);
                    self.reached.is("one was taken back on another computer");
                }
                return answer(json!({"outcome": "revoked"}));
            }
        }
        answer(json!({"outcome": "not_found"}))
    }

    fn deletes(&mut self, computer: &ComputerKey, params: &Value) -> Said {
        if let Some(name) = params["name"].as_str() {
            return self.says_what_it_would_delete(computer, name);
        }
        let envelope = decoded(&params["envelope_b64url"]);
        let signature = decoded(&params["signature_b64url"]);
        let is_signed = Signature::from_der(&signature).is_ok_and(|its| {
            approval_key()
                .verifying_key()
                .verify(&envelope, &its)
                .is_ok()
        });
        if !is_signed {
            self.is_wrong("a delete isn't signed");
        }
        if !self.signed.insert(envelope.clone()) {
            self.is_wrong("a signed delete has arrived twice");
        }
        let envelope: Value = serde_json::from_slice(&envelope).unwrap_or_default();
        let item = &envelope["items"][0];
        let is_it = |its: &Request| its.at == *computer && item["request_id"] == its.id.as_str();
        let Some(request) = self.requests.iter().position(is_it) else {
            self.is_wrong("nobody has asked for this delete");
            return no("not_found");
        };
        let request = self.requests.remove(request);
        if item["statement_sha256"] != format!("sha256:{:x}", Sha256::digest(&request.statement))
            && item["statement_sha256"] != format!("{:x}", Sha256::digest(&request.statement))
        {
            self.is_wrong(format!("something else was signed: {item}"));
        }
        if envelope["device_fingerprint"] != DEVICE {
            self.is_wrong("it names another pairing");
        }
        let code =
            match (self.secrets.iter()).position(|its| its.incarnation == request.incarnation) {
                _ if self.now >= request.until => "request_expired",
                None => "not_found",
                // Only this computer's old copy goes. The one that keeps it isn't meant.
                Some(its)
                    if self.secrets[its]
                        .kept
                        .is_some_and(|(on, _)| on != place(computer)) =>
                {
                    if let Some((_, since)) = &mut self.secrets[its].kept {
                        *since = self.now - HEARS;
                    }
                    let mut done = DELETED.clone();
                    done["results"][0]["request_id"] = request.id.into();
                    return Said::Body(done.to_string().into());
                }
                Some(at) => {
                    let gone = self.secrets.remove(at);
                    if !self.yes_to_delete.contains(&(gone.name, gone.incarnation)) {
                        self.is_wrong("a secret is deleted that nobody said yes to");
                    }
                    self.reached.is("a secret was deleted");
                    let mut done = DELETED.clone();
                    done["results"][0]["request_id"] = request.id.into();
                    return Said::Body(done.to_string().into());
                }
            };
        let refused = json!({"request_id": request.id, "outcome": "refused", "code": code});
        answer(json!({ "results": [refused] }))
    }

    fn says_what_it_would_delete(&mut self, computer: &ComputerKey, name: &str) -> Said {
        let at = place(computer);
        let is_it = |its: &&Secret| its.name == name && its.is_at(at, self.now);
        let Some(secret) = self.secrets.iter().find(is_it).cloned() else {
            return no("not_found");
        };
        let id = format!("request-{}", self.next());
        let until = self.now + WAITS;
        let its = json!({
            "incarnation": format!("{:032x}", secret.incarnation), "kind": secret.used["kind"], "name": secret.name,
        });
        // The members have to stand in the order of their names, because the statement is signed as it is.
        let statement = match self
            .home
            .or(Some(at).filter(|at| secret.is_said_to_be_only_at(*at)))
        {
            Some(_) => json!({
                "member_id": vault_of(computer), "request_expires_at_ms": until, "request_id": id, "secret": its,
                "v": "ck-secret-delete-statement/v1",
            }),
            None => json!({
                "all_computers": true, "items": [{"item_id": format!("{:032x}", secret.incarnation), "version": 1}],
                "member_id": vault_of(computer), "request_expires_at_ms": until, "request_id": id, "secret": its,
                "v": "ck-secret-delete-statement/v2",
            }),
        };
        let statement = statement.to_string().into_bytes();
        let encoded = URL_SAFE_NO_PAD.encode(&statement);
        self.requests.push(Request {
            at: computer.clone(),
            id: id.clone(),
            statement,
            incarnation: secret.incarnation,
            until,
        });
        answer(json!({
            "status": "approval_required", "request_id": id, "statement_b64url": encoded, "expires_at_ms": until,
        }))
    }

    /// The person is asked on this phone, and here they always say yes.
    fn keeps(&mut self, computer: &ComputerKey, params: &Value) -> Said {
        let at = place(computer);
        let name = params["name"].as_str().unwrap_or_default().to_owned();
        let is_kept = params["this_computer_only"] == true;
        let wanted = (name.clone(), at, is_kept);
        match self.yes_to_keep.iter().position(|its| *its == wanted) {
            Some(its) => _ = self.yes_to_keep.remove(its),
            None => self.is_wrong(format!("nobody has asked for {wanted:?}")),
        }
        let (now, is_shared) = (self.now, self.home.is_none());
        let mut its = self.secrets.iter_mut();
        let Some(secret) = its.find(|its| its.name == name && its.is_at(at, now)) else {
            return no("not_found");
        };
        let life = format!("{:032x}", secret.incarnation);
        if params["incarnation"] != life {
            return no("row_changed");
        }
        if secret.is_only_at(at) != is_kept {
            let items = json!([{"item_id": life, "version": 1}]);
            let wanted = (is_kept && is_shared).then_some(&items);
            if params.get("items") != wanted {
                return no("invalid_params");
            }
            secret.kept = is_kept.then_some((at, now));
            secret.grants.retain(|grant| !is_kept || grant.on == at);
            self.reached.is(match is_kept {
                true => "a secret was kept on one computer",
                false => "a secret was shared again",
            });
        }
        answer(json!({"this_computer_only": is_kept}))
    }

    /// Whether these bytes may come. The same id always has the same ones, and each new id is one "Save".
    fn takes(&mut self, call: &Call, id: &str) -> bool {
        match self.deposits.get(id) {
            Some(known) => {
                if *known != call.params {
                    self.is_wrong("one saving has two seals");
                }
                self.reached.is("the same bytes have come again");
                false
            }
            None => {
                self.deposits.insert(id.to_owned(), call.params.clone());
                true
            }
        }
    }

    fn saves(&mut self, computer: &ComputerKey, call: &Call, params: &Value) -> Said {
        let id = params["deposit_id"].as_str().unwrap_or_default();
        let name = params["name"].as_str().unwrap_or_default().to_owned();
        if params["member_id"] != vault_of(computer).as_str() {
            self.is_wrong("it was sealed for another vault");
        }
        if !self.takes(call, id) {
            let mut stored = STORED.clone();
            stored["status"] = "already_stored".into();
            return Said::Body(stored.to_string().into());
        }
        let values = opened_secret(computer, params);
        let mut its = self.saves.iter();
        let its = its.position(|(saved, wanted)| *saved == name && Some(wanted) == values.as_ref());
        match its {
            Some(its) => {
                self.saves.remove(its);
            }
            None => self.is_wrong(format!("nobody has saved {name}, or not with this value")),
        }
        if self.secrets.iter().any(|secret| secret.name == name) {
            return no("name_exists");
        }
        let mut used = params.clone();
        let members = used.as_object_mut().expect("an object");
        members.retain(|name, _| {
            [
                "kind",
                "host",
                "path_prefix",
                "location",
                "origin",
                "program",
                "use",
                "targets",
            ]
            .contains(&name.as_str())
        });
        self.reached.is(match params["kind"].as_str() {
            Some("agent_api_key") => "a key was saved",
            Some("site_login") => "a login was saved",
            _ => "a password for sudo was saved",
        });
        let incarnation = self.is_saved(name, used);
        let at = (place(computer), self.now);
        if let Some(secret) = self.secrets.last_mut().filter(|its| its.is_local()) {
            secret.kept = Some(at);
        }
        let mut stored = STORED.clone();
        stored["incarnation"] = format!("{incarnation:032x}").into();
        Said::Body(stored.to_string().into())
    }

    fn saves_for_a_service(&mut self, computer: &ComputerKey, call: &Call, params: &Value) -> Said {
        let id = params["deposit_id"].as_str().unwrap_or_default();
        let provider = params["provider"].as_str().unwrap_or_default().to_owned();
        if self.takes(call, id) {
            let bound: Value = ["connect_ref", "deposit_id", "member_id", "provider"]
                .map(|name| (name.to_owned(), params[name].clone()))
                .into_iter()
                .collect();
            let bound = bound.to_string();
            let plain = opened(computer, params, b"ck-key-deposit/v1", bound.as_bytes());
            let plain = plain.and_then(|plain| serde_json::from_slice::<Value>(&plain).ok());
            let fields = plain.as_ref().and_then(Value::as_object);
            let mut values: Vec<Vec<u8>> = (fields.into_iter().flatten())
                .filter_map(|(_, value)| Some(value.as_str()?.as_bytes().to_vec()))
                .collect();
            values.sort();
            let its = self.saves.iter();
            match its
                .clone()
                .position(|(name, wanted)| *name == provider && *wanted == values)
            {
                Some(its) => {
                    self.saves.remove(its);
                }
                None => self.is_wrong(format!("nobody has saved the key for {provider}")),
            }
            self.reached.is("the key of a service was saved");
        }
        answer(json!({"id": format!("apikey:{provider}:work"), "incarnation": "1"}))
    }

    // The person

    /// A value that comes once in a life.
    fn types(&mut self, sheet: phone_secrets::SheetId, field: &Field) -> OnSecrets {
        let number = self.next();
        let value = match field {
            Field::Link => format!("otpauth://totp/a?secret=ABCDEFGHABCDEFGH&issuer=nr{number}x"),
            // With signs that JSON writes in another way.
            Field::Password => format!("pass\"word\\-ü-number-{number}-of-this-life"),
            _ => format!("value-number-{number}-of-this-life"),
        };
        let value = match field {
            Field::Part(part) => value.chars().rev().take(part.most.min(36)).collect(),
            _ => value,
        };
        // One of ten signs can stand somewhere by chance.
        if value.len() >= 16 {
            let mut watch = self.watch.lock().expect("nobody panics with it");
            watch.hides(value.as_bytes());
        }
        let name = format!("{field:?}");
        self.typed.insert(name, value.clone().into_bytes());
        OnSecrets::Types(sheet, field.clone(), Typed::new(value.into_bytes()))
    }

    fn typed(&self, field: &Field) -> Vec<u8> {
        let its = self.typed.get(&format!("{field:?}"));
        its.cloned().unwrap_or_default()
    }

    fn fills_the_form(&mut self, form: &FormPage, dice: &mut Dice) -> Option<OnSecrets> {
        let edits = |edit| Some(OnSecrets::Edits(form.id, edit));
        match &form.saving {
            Saving::Waits(_) => {
                let id = form.saving_id.clone().expect("it has one");
                return Some(match dice.once_in(4) {
                    true => OnSecrets::StartOver(id),
                    false => OnSecrets::TryAgain(id),
                });
            }
            Saving::Under => return None,
            Saving::Editing(_) => {}
        }
        if dice.once_in(30) {
            return Some(OnSecrets::Dismiss(form.id));
        }
        if form.name.text.is_empty() || form.name.trouble.is_some() {
            // The kind comes first, because another one begins with empty fields.
            let kinds = [SecretKind::Login, SecretKind::Sudo];
            if form.kind == SecretKind::Key && form.name.text.is_empty() && !dice.once_in(3) {
                return edits(Edit::Kind(kinds[dice.below(2)]));
            }
            let name = match dice.once_in(8) {
                true => "key-1".to_owned(),
                false => format!("new-{}", self.next()),
            };
            return edits(Edit::Name(name));
        }
        if form.kind == SecretKind::Key && form.addresses[0].address.text.is_empty() {
            return edits(Edit::Address(0, PASTED.into()));
        }
        if form.kind == SecretKind::Login && form.sites[0].text.is_empty() {
            return edits(Edit::Site(0, "https://example.com".into()));
        }
        let mut empty = form.sealed.iter().filter(|field| !field.is_filled);
        if let Some(field) = empty.next() {
            return Some(self.types(form.id, &field.field));
        }
        assert!(form.can_save, "everything is there: {form:?}");
        let values = form.sealed.iter().map(|field| self.typed(&field.field));
        let save = (form.name.text.trim().to_owned(), values.collect());
        self.saves.push(save);
        Some(OnSecrets::Save(form.id))
    }

    fn does_on_a_sheet(&mut self, sheet: &Sheet, dice: &mut Dice) -> Option<OnSecrets> {
        Some(match sheet {
            Sheet::Revoke(question) if dice.once_in(4) => OnSecrets::Dismiss(question.id),
            Sheet::Revoke(question) => {
                // The sheet has no id of the permission. It's about the row that was tapped last.
                *self.yes_to_revoke.entry(self.pressed).or_default() += 1;
                OnSecrets::Confirm(question.id)
            }
            // The vaults of this world don't offer to change a key.
            Sheet::Edit(page) => OnSecrets::Dismiss(page.seen.sheet),
            // No vault of these lives reports anything.
            Sheet::RevokeReported(question) => OnSecrets::Dismiss(question.id),
            Sheet::Delete(question) if question.is_signing && !dice.once_in(6) => return None,
            Sheet::Delete(question) if dice.once_in(5) => OnSecrets::Dismiss(question.id),
            Sheet::Delete(question) => {
                let name = question.name.to_string();
                let life = self.pressed_delete.get(&name).copied();
                self.yes_to_delete.extend(life.map(|life| (name, life)));
                OnSecrets::Confirm(question.id)
            }
            Sheet::Keep(question) if dice.once_in(8) => OnSecrets::Dismiss(question.id),
            Sheet::Keep(question) => {
                let picked = question.computers.iter().find(|its| its.is_picked);
                if let Some(picked) = picked.filter(|_| question.can_keep) {
                    let computer = picked.computer.key.clone();
                    let wanted = (question.name.to_string(), place(&computer), true);
                    self.yes_to_keep.push(wanted);
                    return Some(OnSecrets::KeepPicked(question.id, computer));
                }
                let can_wait = picked.is_some_and(|its| its.state == ChoiceState::Checking);
                if can_wait && !dice.once_in(4) {
                    return None;
                }
                let free = question.computers.iter();
                let free: Vec<_> = free.filter(|its| its.state == ChoiceState::Free).collect();
                let picks = dice.one_of(&free)?.computer.key.clone();
                OnSecrets::Pick(question.id, picks)
            }
            Sheet::Add(form) => return self.fills_the_form(form, dice),
            Sheet::Service(its) => {
                if let Saving::Waits(_) = its.saving {
                    let id = its.saving_id.clone().expect("it has one");
                    return Some(OnSecrets::TryAgain(id));
                }
                if its.about.is_none() {
                    return Some(OnSecrets::AskAgain(its.id));
                }
                if dice.once_in(10) {
                    return Some(OnSecrets::GetKey(its.id));
                }
                let mut empty = its.sealed.iter().filter(|field| !field.is_filled);
                if let Some(field) = empty.next() {
                    return Some(self.types(its.id, &field.field));
                }
                if !its.can_save {
                    return None;
                }
                let values = its.sealed.iter().map(|field| self.typed(&field.field));
                let mut values: Vec<_> = values.collect();
                values.sort();
                let name = &its.about.as_ref().expect("it's known").name;
                let provider = match &**name {
                    "OpenAI (API Key)" => "openai",
                    _ => "appstoreconnect",
                };
                self.saves.push((provider.to_owned(), values));
                OnSecrets::Save(its.id)
            }
        })
    }
}

/// The ids of this world are numbers.
fn number_of(id: &str) -> u64 {
    u64::from_str_radix(id, 16).unwrap_or_default()
}

fn fonso_id(number: usize) -> String {
    format!("fonso-{number}")
}

impl Toy for Computers {
    type Feature = Overheard;

    fn begins(&self, random: Random) -> Overheard {
        Overheard(Secrets::new(random), self.watch.clone())
    }

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
        let is_heard =
            |grant: &Grant| (grant.removing).is_some_and(|since| since + HEARS <= now.real);
        for secret in &mut self.secrets {
            secret.grants.retain(|grant| !is_heard(grant));
        }
    }

    fn opens(&mut self, _: &Facts, dice: &mut Dice) -> Option<OpenSecrets> {
        self.typed.clear();
        Some(match dice.once_in(6) {
            true => OpenSecrets::Service {
                computer: place_key(dice.below(3)),
                provider: ["openai", "appstoreconnect"][dice.below(2)].into(),
                connection: "flow-1:mail".into(),
            },
            false => OpenSecrets::List,
        })
    }

    fn does(&mut self, page: &SecretsPage, dice: &mut Dice) -> Option<OnSecrets> {
        if let Some(sheet) = page.sheet.clone() {
            return self.does_on_a_sheet(&sheet, dice);
        }
        let list = page.list.as_ref()?;
        let shown = list.list.as_ref();
        let rows: Vec<&Row> = shown.into_iter().flat_map(rows_of).collect();
        // Whoever has tapped "Delete" mostly waits for the question.
        let mut cards = shown.into_iter().flat_map(|list| &list.cards);
        if cards.any(|card| card.delete == Delete::Checking) && !dice.once_in(6) {
            return None;
        }
        let cards: Vec<&Card> = shown.into_iter().flat_map(|list| &list.cards).collect();
        let does = match self.wants {
            Wants::Deleting if !dice.once_in(4) => 6,
            Wants::Saving if !dice.once_in(4) => 11,
            Wants::Keeping if !dice.once_in(4) => 12,
            _ => dice.below(13),
        };
        Some(match does {
            0 => OnSecrets::Read,
            1 => OnSecrets::Search(["", "key-1", "new example"][dice.below(3)].into()),
            2 => OnSecrets::PutAway(list.said.first()?.id),
            3..=5 => {
                let row = dice.one_of(&rows)?.key.clone();
                self.pressed = number_of(&row.id);
                OnSecrets::Revoke(row)
            }
            6..=8 => {
                let card = dice.one_of(&cards)?.key.clone();
                let life = number_of(&card.incarnation);
                self.pressed_delete.insert(card.name.to_string(), life);
                OnSecrets::Delete(card)
            }
            12 => {
                let ready: Vec<_> = cards
                    .iter()
                    .filter(|card| card.keeping.works.is_ok())
                    .collect();
                let card = dice.one_of(&ready)?;
                let (its, name) = (card.key.clone(), card.key.name.to_string());
                match &card.keeping.offers {
                    KeepOffer::KeepOn(at) => {
                        self.yes_to_keep.push((name, place(&at.key), true));
                        OnSecrets::KeepOn(its, at.key.clone())
                    }
                    KeepOffer::Share => {
                        self.yes_to_keep.push((name, place(&its.vault), false));
                        OnSecrets::Share(its)
                    }
                    _ => OnSecrets::Keep(its),
                }
            }
            _ if list.can_add => OnSecrets::Add,
            _ => return None,
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let at = place(computer);
        match call.operation {
            "secret.home" => match self.home {
                None => answer(json!({"home": true, "home_member_id": null, "mode": "fleet"})),
                Some(home) => {
                    let member = vault_of(&place_key(home));
                    answer(json!({"home": home == at, "home_member_id": member}))
                }
            },
            "secret.list" => self.list(computer),
            "connectors.list" => answer(json!({"rows": []})),
            "secret.deposit_keys" => {
                let mut keys = KEYS.clone();
                keys["member_id"] = vault_of(computer).into();
                let public = Suite::sk_to_pk(&private(computer)).to_bytes();
                keys["keys"][0]["pub"] = hex(&public).into();
                Said::Body(keys.to_string().into())
            }
            "connect.describe" => {
                let mut services = SERVICES.clone();
                let provider = params["providers"][0].as_str().unwrap_or_default();
                let all = services["result"]["providers"].as_object_mut();
                all.expect("an object").retain(|name, _| name == provider);
                Said::Body(services.to_string().into())
            }
            // After a key for a service was saved. One of the computers doesn't manage any programs.
            "harness.status" if at == 0 => Said::Refused("unknown_method"),
            "harness.status" => Said::Body(
                include_bytes!("../../../phone-programs/fixtures/thalamus-harness-install-v1.6/status-not-installed.reply.json").to_vec(),
            ),
            other => panic!("nobody asks {other}"),
        }
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        panic!("{} isn't watched", call.operation);
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let at = place(computer);
        if self.refuses == Some(at) {
            return no("phone_key_conflict");
        }
        // This one needs none of the phone's keys.
        if self.forgot.contains(computer) && call.operation != KEEPS {
            if params.get("envelope_b64url").is_some() {
                let is_new = self.signed.insert(decoded(&params["envelope_b64url"]));
                if !is_new {
                    self.is_wrong("a signed delete has arrived twice");
                }
            } else {
                self.unheard.insert(call.params.clone());
            }
            return no("phone_not_registered");
        }
        self.unheard.remove(&call.params);
        // The question what a delete would do changes nothing.
        if call.operation != "secret.delete" || params["name"].is_null() {
            let nth = self.next();
            self.changed.insert(computer.clone(), nth);
        }
        match call.operation {
            "key.deposit" => self.saves_for_a_service(computer, call, &params),
            _ if !self.keeps_secrets(at) => no("secret_home_elsewhere"),
            "secret.revoke_grant" => self.revokes(computer, &params),
            KEEPS => self.keeps(computer, &params),
            "secret.delete" => self.deletes(computer, &params),
            "secret.deposit" => self.saves(computer, call, &params),
            other => panic!("nobody changes {other}"),
        }
    }

    fn may_sign_at_vault(&self, computer: &ComputerKey) -> SigningHere {
        match self.refuses == Some(place(computer)) {
            true => SigningHere::Not(phone_feature::NotHere::VaultRefusesThisPhone),
            false => signs_at_vault(),
        }
    }

    fn registers(&mut self, computer: &ComputerKey) -> Result<(), &'static str> {
        self.forgot.remove(computer);
        self.reached.is("a vault has heard the keys again");
        Ok(())
    }

    fn deposit_key(&self) -> Option<[u8; 32]> {
        Some(PHONE)
    }

    fn may_go_again(&self, call: &Call) -> bool {
        self.unheard.contains(&call.params)
    }

    fn signs(&mut self, bytes: &[u8]) -> Vec<u8> {
        sign(bytes)
    }

    fn moves(&mut self, dice: &mut Dice) {
        match dice.below(6) {
            0 => {
                let forgets = place_key(dice.below(3));
                self.forgot.insert(forgets);
            }
            1 if !self.secrets.is_empty() => {
                // Somebody deletes one at another place, and perhaps saves a new one under the same name.
                let gone = self.secrets.remove(dice.below(self.secrets.len()));
                if dice.once_in(2) {
                    self.is_saved(gone.name, key_for_an_api());
                }
            }
            2 => {
                let name = format!("key-{}", self.next());
                self.is_saved(name, key_for_an_api());
            }
            _ => self.is_allowed(dice),
        }
    }

    fn holds(&self, page: Option<&SecretsPage>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let watch = self.watch.lock().expect("nobody panics with it");
        if let Some(found) = &watch.found {
            return Err(found.clone());
        }
        let Some(page) = page else {
            return Ok(());
        };
        let names = facts.computers.iter();
        let names = names.map(|its| (its.key.clone(), its.name.clone()));
        if !names.eq(page.computers.iter().cloned()) {
            return Err("the computers have other names".to_owned());
        }
        for one in page.fonsos.iter() {
            let its = facts.fonso(&one.id);
            let face = facts.face(&Portrait {
                of: Whose::Fonso(one.id.clone()),
                size: PortraitSize::Row,
            });
            if one.face != face || one.name != its.and_then(|its| its.name.clone()) {
                return Err(format!("{:?} looks otherwise", one.id));
            }
            if face.file.is_some() {
                self.reached.is("a Fonso had its picture");
            }
        }
        Ok(())
    }

    fn is_right(
        &self,
        what: &OpenSecrets,
        page: &SecretsPage,
        facts: &Facts,
    ) -> Result<(), String> {
        if let OpenSecrets::Service {
            computer, provider, ..
        } = what
        {
            return self.is_right_for_a_service(computer, provider, page, facts);
        }
        let list = page.list.as_ref().ok_or("the list is gone")?;
        if list.is_reading || !list.asking.is_empty() {
            return Err("it still reads".to_owned());
        }
        // The answer to a saving was lost, so nobody knows whether the list has it. The page says so until somebody tries again.
        let is_waiting = match page.sheet.as_deref() {
            Some(Sheet::Add(form)) => matches!(form.saving, Saving::Waits(_)),
            _ => false,
        };
        let is_said = list.trouble.is_some() || !list.silent.is_empty() || is_waiting;
        let paired = |at: usize| facts.computer_with_key(&place_key(at)).is_some();
        let Kept::At {
            computer,
            everywhere,
        } = &list.kept
        else {
            let is_so = self.home.is_some_and(|home| !paired(home)) || facts.computers.is_empty();
            return match is_so || is_said {
                true => Ok(()),
                false => Err(format!(
                    "it doesn't know where the secrets are: {:?}",
                    list.kept
                )),
            };
        };
        let at = place(&computer.key);
        if !paired(at) || !self.keeps_secrets(at) {
            return Err(format!("the secrets aren't kept there: {:?}", list.kept));
        }
        if is_said {
            return Ok(());
        }
        if *everywhere != self.home.is_none() {
            return Err(format!("it has the wrong word for that: {:?}", list.kept));
        }
        if page.cant_sign.is_some() != (self.refuses == Some(at)) {
            return Err(format!("it says of the signature: {:?}", page.cant_sign));
        }
        let shown = list.list.as_ref().ok_or("there's no list")?;
        let served = self.served.get(&computer.key).ok_or("nobody has read it")?;
        let changed = self.changed.get(&computer.key);
        if changed.is_some_and(|changed| *changed > served.nth) {
            return Err("it wasn't read again after a change of this phone".to_owned());
        }
        self.is_right_here(at, page, shown, &served.secrets)?;
        self.reached.is("the list was right");
        Ok(())
    }
}

fn rows_of(list: &Shown) -> impl Iterator<Item = &Row> {
    let cards = list.cards.iter().flat_map(|card| {
        let others = card.others.iter().flat_map(|one| &one.rows);
        card.here.iter().chain(others)
    });
    let elsewhere = list.elsewhere.iter().flat_map(|one| &one.others);
    cards.chain(elsewhere.flat_map(|one| &one.rows))
}

impl Computers {
    /// The list has exactly what the vault has said last: each secret, each permission, on its computer, and how it stands.
    fn is_right_here(
        &self,
        at: usize,
        page: &SecretsPage,
        shown: &Shown,
        served: &[Secret],
    ) -> Result<(), String> {
        let words: Vec<&str> = page.search.split_whitespace().collect();
        let fits = |secret: &&Secret| {
            let used = secret.used.to_string();
            let mut words = words.iter();
            words.all(|word| secret.name.contains(word) || used.contains(word))
        };
        let mut expected: Vec<&Secret> = served.iter().filter(fits).collect();
        expected.sort_by(|one, other| one.name.cmp(&other.name));
        let names: Vec<_> = expected.iter().map(|its| its.name.as_str()).collect();
        let is_own = |card: &&Card| card.key.vault == place_key(at);
        let (cards, beside): (Vec<&Card>, Vec<&Card>) = shown.cards.iter().partition(is_own);
        for card in beside {
            self.is_right_beside(card)?;
        }
        let found: Vec<_> = cards.iter().map(|its| &*its.key.name).collect();
        if names != found || shown.unreadable != 0 {
            return Err(format!("it shows {found:?} and not {names:?}"));
        }
        for (secret, card) in expected.iter().zip(cards) {
            if card.only_on.is_some() != secret.is_said_to_be_only_at(at) {
                return Err(format!("{card:?} is kept somewhere else than {secret:?}"));
            }
            let kind = match secret.used["kind"].as_str() {
                Some("agent_api_key") => SecretKind::Key,
                Some("site_login") => SecretKind::Login,
                _ => SecretKind::Sudo,
            };
            let life = format!("{:032x}", secret.incarnation);
            if card.kind != kind || *card.key.incarnation != *life || card.unreadable != 0 {
                return Err(format!("{card:?} isn't {secret:?}"));
            }
            for on in 0..3 {
                let own = place_key(on);
                let rows = match on == at {
                    true => &card.here[..],
                    false => {
                        let mut others = card.others.iter();
                        let vault = vault_of(&own);
                        let its = others
                            .find(|its| its.rows.first().is_some_and(|row| *row.key.on == *vault));
                        its.map_or(&[][..], |its| &its.rows)
                    }
                };
                let grants: Vec<_> = secret.grants.iter().filter(|its| its.on == on).collect();
                if rows.len() != grants.len() {
                    return Err(format!("{rows:?} aren't {grants:?}"));
                }
                for (row, grant) in rows.iter().zip(grants) {
                    self.is_right_row(row, grant)?;
                }
            }
            // While the question about one is open, no other one can be deleted.
            let is_asked = matches!(page.sheet.as_deref(), Some(Sheet::Delete(_)));
            let is_being_kept = card.keeping.change.is_some();
            let is_free = self.refuses != Some(at) && !is_asked && !is_being_kept;
            if card.delete != Delete::Offered && is_free {
                return Err(format!(
                    "{} can't be deleted: {:?}",
                    secret.name, card.delete
                ));
            }
        }
        Ok(())
    }

    /// A card from the list of another computer has what that one has said last, and only what no other computer has.
    fn is_right_beside(&self, card: &Card) -> Result<(), String> {
        let at = place(&card.key.vault);
        let served = self.served.get(&card.key.vault);
        let mut secrets = served.iter().flat_map(|served| &served.secrets);
        let its = secrets.find(|its| *its.name == *card.key.name && its.is_only_at(at));
        // Its newest answer may have been lost, and then the one before counts.
        let Some(secret) = its else {
            return match card.is_silent {
                true => Ok(()),
                false => Err(format!("nobody has said that {card:?} is kept there")),
            };
        };
        let on = card.only_on.as_ref().map(|on| &on.key);
        let is_said = secret.is_said_to_be_only_at(at);
        if on != is_said.then_some(&card.key.vault) || !card.others.is_empty() {
            return Err(format!("{card:?} isn't {secret:?}"));
        }
        self.reached.is("a card of another computer was right");
        Ok(())
    }

    fn is_right_row(&self, row: &Row, grant: &Grant) -> Result<(), String> {
        let id = format!("{:032x}", grant.number);
        let holder = Holder::Fonso {
            id: Some(fonso_id(grant.fonso).into()),
            workers: false,
        };
        if *row.key.id != *id || row.holder != holder {
            return Err(format!("{row:?} isn't {grant:?}"));
        }
        let is_so = match (
            &row.state,
            grant.removing,
            self.yes_to_revoke.get(&grant.number),
        ) {
            (RowState::Active, None, None) => true,
            (_, None, None) => false,
            (RowState::Removing | RowState::RemovalNotConfirmed, Some(_), _) => true,
            // The person has said yes to a "Revoke" that this list doesn't show. It can be on its way, refused or lost, and the tests of
            // phone-secrets say which word stands for which. "Removed" would be wrong each time: no list has said it.
            (state, _, _) => *state != RowState::Removed,
        };
        match is_so {
            true => Ok(()),
            false => Err(format!("it says {:?} of {grant:?}", row.state)),
        }
    }

    fn is_right_for_a_service(
        &self,
        computer: &ComputerKey,
        provider: &str,
        page: &SecretsPage,
        facts: &Facts,
    ) -> Result<(), String> {
        if page.list.is_some() {
            return Err("a list lies below the sheet".to_owned());
        }
        let is_paired = facts.computer_with_key(computer).is_some();
        let sheet = match page.sheet.as_deref() {
            Some(Sheet::Service(sheet)) => sheet,
            // It ends with its computer, and doesn't come back with a new pairing.
            None => return Ok(()),
            Some(other) => return Err(format!("another sheet: {other:?}")),
        };
        if !is_paired || sheet.computer.key != *computer {
            return Err("it's about another computer".to_owned());
        }
        if sheet.saving == Saving::Under {
            return Err("something is still being sent".to_owned());
        }
        let Some(about) = &sheet.about else {
            return match sheet.trouble {
                Some(_) => Ok(()),
                None => Err("it doesn't say what it waits for".to_owned()),
            };
        };
        let named = &SERVICES["result"]["providers"][provider]["display_name"];
        if *named != *about.name {
            return Err(format!("{} isn't {provider}", about.name));
        }
        self.reached.is("the page of a service was right");
        Ok(())
    }
}

/// In 1,400 lives, each of these has to come at least so often. A page that never opens would keep every promise, too.
const LEAST: [(&str, usize); 15] = [
    ("the list was right", 300),
    ("the page of a service was right", 50),
    ("a permission was taken back here", 20),
    ("one was taken back on another computer", 20),
    ("a secret was deleted", 10),
    ("a key was saved", 10),
    ("a login was saved", 3),
    ("a password for sudo was saved", 5),
    ("the key of a service was saved", 30),
    ("the same bytes have come again", 5),
    ("a vault has heard the keys again", 20),
    ("a secret was kept on one computer", 20),
    ("a secret was shared again", 5),
    ("a card of another computer was right", 20),
    ("a Fonso had its picture", 1_000),
];

fn lives(seeds: std::ops::Range<u64>) -> BTreeMap<&'static str, usize> {
    let reached = Arc::new(Reached::default());
    run(|dice| Computers::new(dice, reached.clone()), seeds);
    let counts = reached.counts.lock().expect("nobody panics with it");
    counts.clone()
}

#[test]
fn the_saved_keys_keep_every_promise() {
    let counts = lives(0..1_400);
    for (what, least) in LEAST {
        let count = counts.get(what).copied().unwrap_or_default();
        assert!(count >= least, "{what}: {count} times. {counts:#?}");
    }
}

/// Run by hand after a change of this page: `cargo test -p phone-all twenty_thousand -- --ignored --nocapture`. It goes on after a broken
/// promise and shows the first few.
#[test]
#[ignore = "takes some minutes"]
fn twenty_thousand_lives_with_the_saved_keys() {
    let reached = Arc::new(Reached::default());
    let one = |dice: &mut Dice| Computers::new(dice, reached.clone());
    let lives = (0..20_000).map(|seed| run_one(one, seed));
    let broken: Vec<_> = lives.filter_map(Result::err).collect();
    println!("{} broken promises", broken.len());
    for one in broken.iter().take(8) {
        println!(
            "{} {:?}\n  {}",
            one.seed,
            one.promise,
            one.steps.join("\n  ")
        );
    }
    println!(
        "{:#?}",
        reached.counts.lock().expect("nobody panics with it")
    );
    assert!(broken.is_empty());
}

// Single cases

/// If this found nothing, the lives above would say that a typed value is nowhere, wherever it is.
#[test]
fn whoever_looks_for_a_value_finds_it_in_each_form() {
    let value = "pass\"word\\-ü-number-7-of-this-life";
    let around = |before: usize| [&vec![b'{'; before][..], value.as_bytes(), b", more"].concat();
    let mut texts = vec![
        format!("a{value}b"),
        format!("{:?}", around(2)),
        json!({"name": value}).to_string(),
        hex(&around(1)),
    ];
    for before in 0..6 {
        texts.push(STANDARD.encode(around(before)));
        texts.push(URL_SAFE_NO_PAD.encode(around(before)));
    }
    for text in texts {
        let mut watch = Watched::default();
        watch.sees("a text", &text);
        assert_eq!(watch.found, None);
        watch.hides(value.as_bytes());
        watch.sees("a text", &text);
        assert!(watch.found.is_some(), "{text}");
    }
}

/// A phone with one computer, studio, whose vault answers at once. What the feature keeps is there after a new start.
struct ByHand {
    phone: Phone<Secrets>,
    vaults: Computers,
    kept: BTreeMap<Key, Vec<u8>>,
    /// The changes that have left and that nobody has answered.
    taps: Vec<phone_feature::Tap>,
    signs: Vec<(phone_feature::Number, Vec<u8>)>,
    others: Vec<Order<OpenSecrets, SecretsPage>>,
}

fn studio(session: Option<u64>) -> phone_feature::Computer {
    phone_feature::Computer {
        session_proven: false,
        tap_key: None,
        signs_at_vault: signs_at_vault(),
        clock_ahead: Some(later(0).real - later(0).steady),
        ..computer(1, "studio", session)
    }
}

impl ByHand {
    /// The page is open, and shows the list. One secret is in it, `key-0`.
    fn new() -> Self {
        let mut vaults = Computers::new(&mut Dice::new(1), Arc::default());
        (vaults.home, vaults.refuses, vaults.now) = (None, None, later(0).real);
        vaults.secrets.clear();
        vaults.is_saved("key-0".to_owned(), key_for_an_api());
        let mut hand = Self {
            phone: Phone::new(Secrets::new(Random::system()), Facts::default()),
            vaults,
            kept: BTreeMap::new(),
            taps: Vec::new(),
            signs: Vec::new(),
            others: Vec::new(),
        };
        hand.starts();
        hand
    }

    /// The app starts anew, and the screen opens its page.
    fn starts(&mut self) {
        self.phone.feature = Secrets::new(Random::system());
        self.phone.shown = None;
        self.taps.clear();
        self.phone.facts = Arc::new(facts(&[studio(Some(5))]));
        self.hears(Event::Facts);
        self.hears(Event::Opened(crate::by_hand::PAGE, OpenSecrets::List));
    }

    fn learns(&mut self, computers: &[phone_feature::Computer]) {
        self.phone.facts = Arc::new(Facts {
            lasting_offset: self.phone.facts.lasting_offset,
            ..facts(computers)
        });
        self.hears(Event::Facts);
    }

    fn hears(&mut self, event: Event<OpenSecrets, OnSecrets>) {
        let mut events = std::collections::VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            for order in self.phone.hears(event) {
                match order {
                    Order::Ask { ref call, .. } if call.operation == "harness.status" => {
                        self.others.push(order);
                    }
                    Order::Ask { ref call, .. } if call.operation == "connectors.list" => {
                        self.others.push(order);
                    }
                    Order::Ask { number, call, .. } => {
                        let Said::Body(body) = self.vaults.answers(&key(1), &call) else {
                            panic!("it answers");
                        };
                        events.push_back(Event::Answered(number, Ok(body)));
                    }
                    Order::DepositKey(number) => {
                        let secret = DepositSecret::new(PHONE.into());
                        events.push_back(Event::DepositKey(number, Some(secret)));
                    }
                    Order::Keep { key, value, .. } => {
                        // What a tap needs is written before it leaves.
                        self.others.push(Order::Find(key.clone()));
                        match value {
                            Some(value) => self.kept.insert(key, value),
                            None => self.kept.remove(&key),
                        };
                    }
                    Order::Find(key) => {
                        let value = self.kept.get(&key).cloned();
                        events.push_back(Event::Found(key, value.into()));
                    }
                    Order::Tap(tap) => {
                        self.others.push(Order::Tap(tap.clone()));
                        self.taps.push(tap);
                    }
                    Order::TapOnce(tap) => {
                        self.others.push(Order::TapOnce(tap.clone()));
                        self.taps.push(tap);
                    }
                    Order::Sign { number, bytes, .. } => self.signs.push((number, bytes)),
                    other => self.others.push(other),
                }
            }
        }
    }

    fn does(&mut self, input: OnSecrets) {
        self.hears(Event::Input(crate::by_hand::PAGE, input));
    }

    fn form(&self) -> FormPage {
        match self.phone.page().sheet.as_deref() {
            Some(Sheet::Add(form)) => (**form).clone(),
            other => panic!("no form: {other:?}"),
        }
    }

    /// The form for `map-api` is filled.
    fn fills_a_form(&mut self) {
        self.does(OnSecrets::Add);
        let id = self.form().id;
        self.does(OnSecrets::Edits(id, Edit::Name("map-api".into())));
        self.does(OnSecrets::Edits(id, Edit::Address(0, PASTED.into())));
        self.types_the_key();
        assert!(self.form().can_save, "{:?}", self.form());
    }

    fn types_the_key(&mut self) {
        let id = self.form().id;
        let value = Typed::new(b"a-key-that-somebody-has-typed".to_vec());
        self.does(OnSecrets::Types(id, Field::Key, value));
    }

    fn params(tap: &phone_feature::Tap) -> &str {
        match &tap.change {
            Change::Call { call, .. } => &call.params,
            Change::Known(_) => panic!("it's a call"),
        }
    }

    fn list(&self) -> Arc<phone_secrets::Page> {
        self.phone.page().list.clone().expect("the list")
    }

    /// The person says yes to deleting `key-0`, and Android asks them.
    fn is_asked_for_a_signature(&mut self) -> (phone_feature::Number, Vec<u8>) {
        let shown = self.list();
        let card: CardKey = shown.list.as_ref().expect("a list").cards[0].key.clone();
        self.does(OnSecrets::Delete(card));
        let tap = self.taps.pop().expect("the vault is asked");
        let statement = self.vaults.says_what_it_would_delete(&key(1), "key-0");
        let Said::Body(statement) = statement else {
            panic!("it answers");
        };
        self.hears(Event::Tapped(tap.number, TapEnd::Done(statement)));
        let sheet = self.phone.page().sheet.clone();
        let Some(Sheet::Delete(question)) = sheet.as_deref() else {
            panic!("the question: {sheet:?}");
        };
        self.does(OnSecrets::Confirm(question.id));
        self.signs.pop().expect("a signature is wanted")
    }
}

#[test]
fn a_saved_service_key_looks_for_its_programs_on_the_saving_computer_for_five_seconds() {
    use phone_programs::{NoInstall, OpenWith, Program};
    use phone_wire::services::THALAMUS;

    let mut hand = ByHand::new();
    let mut studio = studio(Some(5));
    studio.offers = Offers::new(
        [(THALAMUS, "harness.status"), (THALAMUS, "harness.install")],
        true,
    );
    hand.learns(&[computer(2, "attic", Some(6)), studio]);
    hand.hears(Event::Opened(
        crate::by_hand::PAGE,
        OpenSecrets::Service {
            computer: key(1),
            provider: "openai".into(),
            connection: "install:openai".into(),
        },
    ));
    let Some(Sheet::Service(form)) = hand.phone.page().sheet.as_deref() else {
        panic!("the form")
    };
    let sheet = form.id;
    let field = form.sealed[0].field.clone();
    hand.does(OnSecrets::Types(
        sheet,
        field,
        Typed::new(b"invented-key".to_vec()),
    ));
    assert!(hand.others.iter().all(
        |order| !matches!(order, Order::Ask { call, .. } if call.operation == "harness.status")
    ));
    hand.does(OnSecrets::Save(sheet));
    let tap = hand.taps.pop().expect("send the key");
    hand.hears(Event::Tapped(
        tap.number,
        TapEnd::Done(br#"{"result":{"id":"apikey:openai:work"}}"#.to_vec()),
    ));
    assert!(
        matches!(hand.phone.page().sheet.as_deref(), Some(Sheet::Service(form)) if form.is_saved)
    );

    let ask = |hand: &mut ByHand, patience| {
        let at = hand.others.iter().position(
            |order| matches!(order, Order::Ask { call, .. } if call.operation == "harness.status"),
        );
        let at = at.unwrap_or_else(|| panic!("read status with {patience} ms left"));
        let Order::Ask {
            number,
            session,
            patience: left,
            call,
        } = hand.others.remove(at)
        else {
            unreachable!()
        };
        assert_eq!((session, left, call.params.as_str()), (5, patience, "{}"));
        number
    };
    let empty = || br#"{"result":{"harnesses":[]}}"#.to_vec();
    let first = ask(&mut hand, 5_000);
    hand.hears(Event::Answered(first, Ok(empty())));
    assert!(hand.phone.page().saved_programs.is_empty());

    hand.phone.now = later(1_000);
    hand.hears(Event::Wakes);
    let second = ask(&mut hand, 4_000);
    let programs = json!({"result":{"harnesses":[
        {"harness":"claude-code", "state":"not_installed", "can_install":true, "sign_ins":["apikey:openai"]},
        {"harness":"opencode", "state":"not_installed", "can_install":false, "sign_ins":["apikey:openai:work"]},
        {"harness":"antigravity", "state":"not_installed", "can_install":true, "sign_ins":["apikey:open"]},
    ]}});
    hand.hears(Event::Answered(
        second,
        Ok(programs.to_string().into_bytes()),
    ));
    let kept = hand.phone.page().saved_programs.clone();
    assert_eq!(kept.len(), 2);
    assert!(kept.iter().all(|line| line.computer == key(1)));
    assert_eq!(
        kept.iter()
            .find(|line| line.program == Program::ClaudeCode)
            .unwrap()
            .button,
        Some(OpenWith::Install)
    );
    assert_eq!(
        kept.iter()
            .find(|line| line.program == Program::OpenCode)
            .unwrap()
            .no_install,
        Some(NoInstall::NoVersion)
    );

    hand.phone.now = later(2_000);
    hand.hears(Event::Wakes);
    let last = ask(&mut hand, 3_000);
    hand.phone.now = later(5_000);
    hand.hears(Event::Wakes);
    assert!(
        hand.others
            .iter()
            .any(|order| matches!(order, Order::Forget(number) if *number == last))
    );
    hand.hears(Event::Answered(last, Ok(empty())));
    hand.phone.now = later(6_000);
    hand.hears(Event::Wakes);
    assert!(hand.others.iter().all(
        |order| !matches!(order, Order::Ask { call, .. } if call.operation == "harness.status")
    ));
    assert_eq!(hand.phone.page().saved_programs, kept);
    assert!(
        hand.phone
            .feature
            .wake_at()
            .is_none_or(|at| at > hand.phone.now.steady)
    );
}

#[test]
fn a_typed_key_goes_when_the_phone_is_locked_and_the_form_stays() {
    let mut hand = ByHand::new();
    hand.fills_a_form();
    hand.hears(Event::Locked);
    let form = hand.form();
    assert_eq!(&*form.name.text, "map-api");
    assert!(!form.sealed[0].is_filled && !form.can_save);
    hand.does(OnSecrets::Save(form.id));
    assert_eq!(hand.taps, []);
    // Another form doesn't find it either.
    hand.types_the_key();
    hand.does(OnSecrets::Dismiss(form.id));
    hand.does(OnSecrets::Add);
    assert!(!hand.form().sealed[0].is_filled);
}

#[test]
fn a_sealed_save_is_never_written_or_resumed_at_start() {
    let mut hand = ByHand::new();
    hand.fills_a_form();
    hand.others.clear();
    hand.does(OnSecrets::Save(hand.form().id));
    let [first] = &hand.taps[..] else {
        panic!("{:?}", hand.taps);
    };
    let (number, params) = (first.number, ByHand::params(first).to_owned());
    assert!(
        matches!(&hand.others[..], [Order::TapOnce(_)]),
        "{:?}",
        hand.others
    );
    assert!(!hand.form().sealed[0].is_filled);
    // The value can't be told from the others that were typed, so it's enough that the vault finds it in the seal.
    let sealed: Value = serde_json::from_str(&params).expect("JSON");
    let values = opened_secret(&key(1), &sealed).expect("it was sealed for this vault");
    assert_eq!(values, [b"a-key-that-somebody-has-typed"]);

    hand.hears(Event::Tapped(number, TapEnd::MayHaveRun));
    assert!(matches!(hand.form().saving, Saving::Waits(_)));
    hand.starts();
    assert!(hand.taps.is_empty());
    assert!(!hand.kept.contains_key(&Key::lasting("savings")));
}

#[test]
fn a_start_does_not_read_old_savings_of_either_kind() {
    let mut hand = ByHand::new();
    let computer = studio(Some(5));
    let old = |operation| {
        json!({
            "format": 1, "vault": computer.key.as_str(), "name": "fixture", "operation": operation,
            "params": "{}", "since": hand.phone.now.real,
        })
        .to_string()
    };
    let savings = json!({
        "01HF7YAT000000000000000001": old("Secret"),
        "01HF7YAT000000000000000002": old("Service"),
    });
    hand.kept
        .insert(Key::lasting("savings"), savings.to_string().into_bytes());
    hand.starts();
    assert!(hand.taps.is_empty(), "neither method should leave");
}

#[test]
fn neither_a_new_session_nor_a_page_read_sends_the_deposit_after_a_clock_change() {
    let mut hand = ByHand::new();
    Arc::make_mut(&mut hand.phone.facts).lasting_offset =
        Some(hand.phone.now.real - hand.phone.now.steady);
    hand.fills_a_form();
    hand.does(OnSecrets::Save(hand.form().id));
    let first = hand.taps.pop().expect("the first deposit went out");
    hand.hears(Event::Tapped(first.number, TapEnd::NotSent));
    hand.learns(&[studio(None)]);

    hand.phone.now.steady += 60_000;
    hand.phone.now.real += 2 * 86_400_000;
    hand.hears(Event::Wakes);
    hand.learns(&[studio(Some(6))]);
    hand.does(OnSecrets::Read);
    assert!(hand.taps.is_empty());

    hand.does(OnSecrets::TryAgain(hand.form().saving_id.unwrap()));
    let [again] = &hand.taps[..] else {
        panic!("the open form can still retry after a clock change");
    };
    assert_eq!(ByHand::params(again), ByHand::params(&first));
}

/// With the new pairing the vault has another key of the phone, and could never open what was sealed before.
#[test]
fn a_computer_that_is_paired_anew_gets_nothing_from_before() {
    let mut hand = ByHand::new();
    hand.fills_a_form();
    hand.does(OnSecrets::Save(hand.form().id));
    let number = hand.taps.pop().expect("it goes").number;
    hand.hears(Event::Tapped(number, TapEnd::NotSent));
    let again = phone_feature::Computer {
        id: phone_feature::ComputerId(7),
        session: Some(9),
        ..studio(None)
    };
    hand.learns(&[again]);
    assert_eq!(hand.taps, []);
    assert!(!hand.kept.contains_key(&Key::lasting("savings")));
    assert!(hand.phone.page().sheet.is_none());
}

#[test]
fn a_deleted_key_does_not_return_after_reconnect() {
    let mut hand = ByHand::new();
    hand.fills_a_form();
    let sheet = hand.form().id;
    hand.does(OnSecrets::Save(sheet));
    let first = hand.taps.pop().unwrap();
    let Change::Call { call, .. } = &first.change else {
        panic!("one deposit")
    };
    hand.vaults.saves.push((
        "map-api".to_owned(),
        vec![b"a-key-that-somebody-has-typed".to_vec()],
    ));
    assert!(matches!(hand.vaults.changes(&key(1), call), Said::Body(_)));
    assert!(
        hand.vaults
            .secrets
            .iter()
            .any(|secret| secret.name == "map-api")
    );
    hand.vaults
        .secrets
        .retain(|secret| secret.name != "map-api");
    // The restored vault no longer remembers which deposits it already processed.
    hand.vaults.deposits.clear();
    hand.hears(Event::Tapped(first.number, TapEnd::MayHaveRun));
    hand.does(OnSecrets::Dismiss(sheet));
    hand.learns(&[studio(None)]);
    hand.learns(&[studio(Some(6))]);
    hand.does(OnSecrets::Read);
    assert!(hand.taps.is_empty());
    assert!(
        !hand
            .vaults
            .secrets
            .iter()
            .any(|secret| secret.name == "map-api")
    );
}

#[test]
fn signing_out_drops_the_open_forms_deposit() {
    let mut hand = ByHand::new();
    hand.fills_a_form();
    hand.does(OnSecrets::Save(hand.form().id));
    let first = hand.taps.pop().unwrap();
    let saving = hand.form().saving_id.unwrap();
    hand.hears(Event::Tapped(first.number, TapEnd::MayHaveRun));
    hand.learns(&[]);
    hand.starts();
    hand.does(OnSecrets::TryAgain(saving));
    assert!(hand.phone.page().sheet.is_none());
    assert!(hand.taps.is_empty());
}

/// It would wait half a minute for its computer. Whoever opens the lock of the phone meanwhile hasn't signed it.
#[test]
fn a_signed_delete_leaves_at_once_or_not_at_all() {
    let mut hand = ByHand::new();
    let (number, bytes) = hand.is_asked_for_a_signature();
    hand.learns(&[studio(None)]);
    let signature = SignEnd::Signature(sign(&bytes));
    hand.hears(Event::Signed(number, signature));
    assert_eq!(hand.taps, []);
    let said = hand.list().said.clone();
    let [said] = &said[..] else {
        panic!("{said:?}");
    };
    assert_eq!(
        said.what,
        phone_secrets::Ended::NotDeleted(phone_secrets::Why::NotReached)
    );

    hand.learns(&[studio(Some(6))]);
    let (number, bytes) = hand.is_asked_for_a_signature();
    let signature = SignEnd::Signature(sign(&bytes));
    hand.hears(Event::Signed(number, signature));
    let [tap] = &hand.taps[..] else {
        panic!("{:?}", hand.taps);
    };
    let Change::Call { check, .. } = &tap.change else {
        panic!("it's a call");
    };
    // The vault asks nobody, but the other computers take their time. After the end of the request it's worth nothing.
    assert_eq!(
        (*check, tap.until),
        (Some(300_000), Some(later(WAITS).steady))
    );
}

/// A tap can wait half a minute for its computer. What another computer reports can be something else in the next session.
#[test]
fn a_yes_about_a_reported_permission_leaves_only_in_its_own_session() {
    let mut hand = ByHand::new();
    let laptop = vault_of(&key(3));
    hand.vaults.reports = json!([{
        "computer": laptop, "name": "deploy-key", "can_revoke": true,
        "grant": {
            "grant_id": "a".repeat(32), "record_digest": "b".repeat(64), "duration": "permanent", "state": "live",
            "holder": {"kind": "agent", "agent_id": "ada", "workers": false},
        },
    }]);
    hand.phone.facts = Arc::new(Facts {
        fonsos: Arc::new([crate::by_hand::fonso("ada", "Ada", None)]),
        ..facts(&[studio(Some(5))])
    });
    hand.does(OnSecrets::Read);
    let row = |hand: &ByHand| {
        let list = hand.list().list.clone().expect("a list");
        list.reported[0].secrets[0].rows[0].clone()
    };
    assert!(row(&hand).can_revoke);
    let names: Vec<_> = (hand.phone.page().fonsos.iter())
        .map(|its| its.name.clone())
        .collect();
    assert_eq!(names, [Some("Ada".into())]);
    for (search, found) in [("ada", 1), ("tides", 0), ("", 1)] {
        hand.does(OnSecrets::Search(search.to_owned()));
        assert_eq!(hand.list().list.as_ref().unwrap().reported.len(), found);
    }

    let says_yes = |hand: &mut ByHand| {
        hand.does(OnSecrets::RevokeReported(row(hand).key));
        let sheet = hand.phone.page().sheet.clone();
        let Some(Sheet::RevokeReported(question)) = sheet.as_deref() else {
            panic!("the question: {sheet:?}");
        };
        hand.does(OnSecrets::Confirm(question.id));
        hand.taps.pop().expect("it leaves at once")
    };
    let tap = says_yes(&mut hand);
    let params: Value = serde_json::from_str(ByHand::params(&tap)).unwrap();
    let selector =
        json!({"computer": laptop, "grant_id": "a".repeat(32), "record_digest": "b".repeat(64)});
    assert_eq!(params, json!({"shown": selector}));
    assert!(hand.phone.feature.may_dispatch(tap.number));
    hand.learns(&[studio(None)]);
    assert!(!hand.phone.feature.may_dispatch(tap.number));
    // The same list has come in the new session, and the yes was still for the old one.
    hand.learns(&[studio(Some(6))]);
    assert!(!hand.phone.feature.may_dispatch(tap.number));
    hand.hears(Event::Tapped(tap.number, TapEnd::NotSent));
    assert_eq!(hand.taps, []);
    assert_eq!(hand.list().said[0].what, Ended::RevocationNotStarted);
    assert!(row(&hand).can_revoke, "the list was read again");

    // Nobody knows what became of this one, so it doesn't go again either.
    let tap = says_yes(&mut hand);
    hand.hears(Event::Tapped(tap.number, TapEnd::MayHaveRun));
    assert_eq!(hand.taps, []);
    assert_eq!(hand.list().said.len(), 1);

    // An older vault that takes no such call.
    let old = phone_feature::Computer {
        offers: Offers::new(
            [("claustrum", "secret.home"), ("claustrum", "secret.list")],
            true,
        ),
        ..studio(Some(6))
    };
    hand.learns(&[old]);
    assert!(!row(&hand).can_revoke);
}

/// What another computer reports is only its word at that moment. An old copy of it on the phone could be read as the truth.
#[test]
fn reports_and_what_was_asked_about_them_are_never_written_down() {
    let mut hand = ByHand::new();
    let laptop = vault_of(&key(3));
    let (id, digest) = ("a".repeat(32), "b".repeat(64));
    hand.vaults.reports = json!([{
        "computer": laptop, "name": "a-reported-key", "can_revoke": true,
        "grant": {
            "grant_id": id, "record_digest": digest, "duration": "permanent", "state": "live",
            "holder": {"kind": "agent", "agent_id": "the-reported-one", "workers": false},
        },
    }]);
    let mut others = Vec::new();
    for end in [
        TapEnd::Done(br#"{"result": {"outcome": "revoked"}}"#.to_vec()),
        TapEnd::Done(br#"{"result": {"outcome": "not_found"}}"#.to_vec()),
        TapEnd::MayHaveRun,
        TapEnd::NotSent,
    ] {
        hand.does(OnSecrets::Read);
        let list = hand.list().list.clone().expect("a list");
        let key = list.reported[0].secrets[0].rows[0].key.clone();
        hand.does(OnSecrets::RevokeReported(key));
        let sheet = hand.phone.page().sheet.clone();
        let Some(Sheet::RevokeReported(question)) = sheet.as_deref() else {
            panic!("the question: {sheet:?}");
        };
        hand.does(OnSecrets::Confirm(question.id));
        let tap = hand.taps.pop().expect("it leaves at once");
        hand.hears(Event::Tapped(tap.number, end));
        others.append(&mut hand.others);
    }
    assert!(
        !hand.kept.is_empty(),
        "the page writes down which vault it is"
    );
    let private = [&*laptop, "a-reported-key", &id, &digest, "the-reported-one"];
    for value in hand.kept.values() {
        let value = String::from_utf8_lossy(value);
        assert!(private.iter().all(|one| !value.contains(one)), "{value}");
    }
    let notes = others.iter().filter_map(|order| match order {
        Order::Note(note) => Some(note),
        _ => None,
    });
    assert_eq!(notes.count(), 0);

    // After a new start nothing is left of it, and a list without the report is no word about how the request has ended.
    hand.vaults.reports = json!([]);
    hand.starts();
    assert_eq!(hand.list().list.as_ref().expect("a list").reported, []);
    assert_eq!(hand.list().said, []);
}

/// The vault asks who is there, on this phone, and that can take minutes. Until then only the page can tell them so.
#[test]
fn keeping_a_secret_waits_for_the_computers_owner() {
    let mut hand = ByHand::new();
    let card = |hand: &ByHand| hand.list().list.as_ref().expect("a list").cards[0].clone();
    let first = card(&hand);
    assert!(matches!(&first.keeping.offers, KeepOffer::KeepOn(at) if at.key == key(1)));
    hand.does(OnSecrets::KeepOn(first.key.clone(), key(1)));
    let tap = hand.taps.pop().expect("it leaves at once");
    let Change::Call { call, check, .. } = &tap.change else {
        panic!("it's a call");
    };
    assert_eq!(
        (call.operation, *check, tap.until),
        (KEEPS, Some(300_000), None)
    );
    let how_far = |hand: &ByHand| card(hand).keeping.change.map(|change| change.how_far);
    let under_way = |waits_for_person| Some(HowFar::UnderWay { waits_for_person });
    assert_eq!(how_far(&hand), under_way(false));
    let mut asks = facts(&[studio(Some(5))]);
    asks.told.asks = Arc::new([key(1)]);
    hand.phone.facts = Arc::new(asks);
    hand.hears(Event::Facts);
    assert_eq!(how_far(&hand), under_way(true));

    hand.vaults.yes_to_keep.push(("key-0".into(), 0, true));
    let Said::Body(done) = hand.vaults.changes(&key(1), call) else {
        panic!("it answers");
    };
    assert_eq!(hand.vaults.wrong, None);
    hand.hears(Event::Tapped(tap.number, TapEnd::Done(done)));
    let after = card(&hand);
    assert_eq!(after.only_on.map(|on| on.key), Some(key(1)));
    assert_eq!(after.keeping.offers, KeepOffer::Share);
    let said = hand.list().said.clone();
    assert_eq!(said[0].what, Ended::KeptOnOne(KeepEnd::Done));
}

/// Studio, and its vault can change a saved key.
fn studio_that_edits(session: Option<u64>) -> phone_feature::Computer {
    let mut its = studio(session);
    its.extras.edits_keys = true;
    its
}

const NEW: &[u8] = b"a-new-key-that-somebody-has-typed";

impl ByHand {
    fn edited(&self) -> EditPage {
        match self.phone.page().sheet.as_deref() {
            Some(Sheet::Edit(page)) => (**page).clone(),
            other => panic!("no page of a key: {other:?}"),
        }
    }

    fn opens_its_page(&mut self) {
        self.learns(&[studio_that_edits(Some(5))]);
        let list = self.list();
        let card = &list.list.as_ref().expect("a list").cards[0];
        self.does(OnSecrets::Edit(card.key.clone()));
    }

    fn edits(&mut self, what: OnEdit) {
        self.does(OnSecrets::OnEdit(self.edited().seen, what));
    }

    fn types_a_new_key(&mut self) {
        self.opens_its_page();
        self.edits(OnEdit::Replace);
        let sheet = self.edited().seen.sheet;
        self.does(OnSecrets::Types(sheet, Field::Key, Typed::new(NEW.into())));
        assert!(self.edited().is_filled);
    }

    /// The only change that has left. It goes once, and its vault has the time to ask the person.
    fn only_edit(&mut self) -> phone_feature::Tap {
        assert_eq!(self.taps.len(), 1);
        let tap = self.taps.remove(0);
        let Change::Call { check, .. } = &tap.change else {
            panic!("it's a call");
        };
        assert_eq!(*check, Some(300_000));
        let is_once = |order: &Order<_, _>| matches!(order, Order::TapOnce(its) if *its == tap);
        assert!(self.others.iter().any(is_once));
        tap
    }
}

/// What is in the seal, opened as the vault does it: with the fields that stand beside it, and with the row that it replaces.
fn opened_new_key(tap: &phone_feature::Tap) -> Option<Vec<u8>> {
    let params: Value = serde_json::from_str(ByHand::params(tap)).expect("JSON");
    let text = |its: &Value, name: &str| its[name].as_str().unwrap_or_default().to_owned();
    let replaces = &params["replaces"];
    let mut bound = vec![
        "claustrum/secret-deposit-replace/v1".to_owned(),
        "ck-secret-deposit-aad/v1".to_owned(),
    ];
    let fields = [
        "deposit_id",
        "member_id",
        "name",
        "kind",
        "host",
        "path_prefix",
        "location",
    ];
    bound.extend(fields.map(|name| text(&params, name)));
    bound.extend([
        text(replaces, "incarnation"),
        replaces["revision"].to_string(),
    ]);
    let items = replaces["items"].as_array().cloned().unwrap_or_default();
    bound.push(items.len().to_string());
    for item in &items {
        bound.extend([text(item, "item_id"), item["version"].to_string()]);
    }
    let bound: Vec<&[u8]> = bound.iter().map(String::as_bytes).collect();
    let info = b"cortexkit/claustrum/secret-deposit/v1";
    opened(&key(1), &params, info, &framed(&bound))
}

#[test]
fn a_new_key_is_sealed_for_its_vault_and_stands_nowhere_else() {
    let mut hand = ByHand::new();
    hand.types_a_new_key();
    hand.others.clear();
    hand.edits(OnEdit::ReplaceKey);
    let first = hand.only_edit();
    let plain = framed(&[b"ck-secret-deposit-plaintext/v1", NEW]);
    assert_eq!(opened_new_key(&first), Some(plain));
    let mut watch = Watched::default();
    watch.hides(NEW);
    for order in &hand.others {
        watch.sees_order(order);
        assert!(!matches!(order, Order::Keep { .. }), "{order:?}");
    }
    watch.sees("the page", &format!("{:?}", hand.phone.page()));
    for value in hand.kept.values() {
        watch.sees_bytes("what is kept", value);
    }
    assert_eq!(watch.found, None);

    // The vault says that somebody else has changed the key. The field still has the new one, and it's sealed anew after a press.
    let refused = json!({"error": {"code": "row_changed", "class": "permanent"}});
    let body = json!({"result": refused}).to_string().into_bytes();
    hand.hears(Event::Tapped(first.number, TapEnd::Done(body)));
    assert!(hand.edited().is_filled && hand.taps.is_empty());
    hand.edits(OnEdit::ReplaceKey);
    let second = hand.only_edit();
    let plain = framed(&[b"ck-secret-deposit-plaintext/v1", NEW]);
    assert_eq!(opened_new_key(&second), Some(plain));
    assert_ne!(ByHand::params(&second), ByHand::params(&first));
}

/// Not after a lost answer, a new session, a return to the front, or a new start. A press sends the very same bytes.
#[test]
fn a_changed_key_goes_again_only_after_a_press() {
    for is_new_key in [true, false] {
        let mut hand = ByHand::new();
        let press = match is_new_key {
            true => {
                hand.types_a_new_key();
                OnEdit::ReplaceKey
            }
            false => {
                hand.opens_its_page();
                let field = hand.edited().fields[0].id;
                hand.edits(OnEdit::Website(field, "new.example.com".into()));
                OnEdit::SaveWebsites
            }
        };
        hand.others.clear();
        hand.edits(press.clone());
        let first = hand.only_edit();
        hand.hears(Event::Tapped(first.number, TapEnd::MayHaveRun));
        hand.learns(&[studio_that_edits(None)]);
        hand.phone.now.steady += 60_000;
        hand.hears(Event::Wakes);
        hand.learns(&[studio_that_edits(Some(6))]);
        for in_front in [false, true] {
            Arc::make_mut(&mut hand.phone.facts).in_front = in_front;
            hand.hears(Event::Facts);
        }
        hand.does(OnSecrets::Read);
        assert_eq!(hand.taps, []);

        hand.edits(press);
        let again = hand.only_edit();
        assert_eq!(ByHand::params(&again), ByHand::params(&first));
        hand.hears(Event::Tapped(again.number, TapEnd::MayHaveRun));
        hand.starts();
        assert_eq!(hand.taps, []);
        assert!(hand.phone.page().sheet.is_none());
    }
}

#[test]
fn a_locked_phone_or_a_closed_page_overwrites_the_new_key() {
    let mut hand = ByHand::new();
    hand.types_a_new_key();
    hand.hears(Event::Locked);
    let page = hand.edited();
    assert!(!page.is_filled && page.page.replace_open);
    hand.edits(OnEdit::ReplaceKey);
    assert_eq!(hand.taps, []);

    hand.does(OnSecrets::Types(
        page.seen.sheet,
        Field::Key,
        Typed::new(NEW.into()),
    ));
    hand.edits(OnEdit::CancelReplace);
    hand.edits(OnEdit::Replace);
    assert!(!hand.edited().is_filled);
    hand.edits(OnEdit::ReplaceKey);
    assert_eq!(hand.taps, []);
}

#[test]
fn a_key_of_a_computer_that_is_paired_anew_is_not_changed_from_the_earlier_page() {
    let mut hand = ByHand::new();
    hand.types_a_new_key();
    let seen = hand.edited().seen;
    let again = phone_feature::Computer {
        id: phone_feature::ComputerId(7),
        session: Some(9),
        ..studio_that_edits(None)
    };
    hand.learns(&[again]);
    assert!(hand.phone.page().sheet.is_none());
    hand.does(OnSecrets::OnEdit(seen, OnEdit::ReplaceKey));
    assert_eq!(hand.taps, []);
}

#[test]
fn every_change_of_the_page_is_a_change_in_the_table() {
    use phone_wire::operations::{Kind, kind_of};
    for (service, operation) in Secrets::CHANGES {
        assert_eq!(
            kind_of(service, operation),
            Some(Kind::Change),
            "{operation}"
        );
    }
    assert!(Secrets::CHANGES.contains(&("claustrum", KEEPS)));
}

/// The list says that something else would be deleted. Then Android's prompt goes, too.
#[test]
fn the_prompt_goes_with_its_question() {
    let mut hand = ByHand::new();
    let (number, _) = hand.is_asked_for_a_signature();
    hand.vaults.secrets.clear();
    hand.others.clear();
    hand.does(OnSecrets::Read);
    assert!(
        hand.others.contains(&Order::Forget(number)),
        "{:?}",
        hand.others
    );
}

/// Its services have all started, and none of them keeps secrets for phones. Then the page says that there are none, without a question.
#[test]
fn a_computer_without_a_vault_is_not_asked() {
    let mut hand = ByHand::new();
    let old = phone_feature::Computer {
        offers: Offers::new([], true),
        ..studio(Some(6))
    };
    hand.vaults.served.clear();
    hand.learns(&[old]);
    hand.does(OnSecrets::Read);
    assert_eq!(hand.list().kept, Kept::Nowhere);
    assert!(hand.vaults.served.is_empty());
}

#[test]
fn a_vault_hold_stands_below_any_secrets_that_can_be_read() {
    let mut hand = ByHand::new();
    let unavailable = phone_feature::Computer {
        offers: Offers::new([], true),
        vault_held: true,
        ..studio(Some(5))
    };
    let other = phone_feature::Computer {
        vault_held: true,
        offers: Offers::new([], true),
        ..computer(2, "attic", Some(6))
    };
    let learns = |hand: &mut ByHand, computers: &[phone_feature::Computer]| {
        hand.phone.facts = Arc::new(Facts {
            own_device: Some("fictional-phone".into()),
            ..facts(computers)
        });
        hand.hears(Event::Facts);
    };
    learns(&mut hand, &[unavailable]);
    assert_eq!(hand.list().kept, Kept::Nowhere);
    assert_eq!(hand.phone.page().vault_holds[0].computer, key(1));
    hand.others.clear();
    hand.does(OnSecrets::RetryVault(key(1)));
    assert!(
        matches!(&hand.others[..], [Order::ReadVaultHold(crate::by_hand::PAGE, which)] if *which == key(1))
    );

    learns(&mut hand, &[studio(Some(5)), other]);
    assert_eq!(hand.phone.page().vault_holds.len(), 1);
    assert_eq!(hand.phone.page().vault_holds[0].computer, key(2));
    assert_eq!(hand.list().list.as_ref().unwrap().cards.len(), 1);
}
