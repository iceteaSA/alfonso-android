//! What guards the things behind signed approvals: each computer's list of approval keys, its vault, and the cards themselves.
//!
//! **They check as the real ones do,** with real signatures over the bytes that came. A vault lets each request count once, takes
//! an envelope for two minutes by its own clock, and remembers what it has answered. What it has granted is written down here, and
//! in the end that is what the pages are judged against.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::{GrantPayload, Names, RecordFacts, hour_grant, render};
use cortexkit_fleet_records::{Computers, Record, Signer, signing_input};
use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier as _};
use phone_core::phone_changes::Answer;
use phone_core::{Call, Millis};
use phone_signed_fakes::sample;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::computer::{bytes, names_the_features, params};
use crate::support::{DAY, MINUTE, SECOND, START};
use crate::truth::{At, Truth, box_of, key_of};

/// So long after the moment in it, a vault takes an envelope.
const FRESH: Millis = 120 * SECOND;

// The bytes

pub fn decode(text: &Value) -> Vec<u8> {
    let text = text.as_str().unwrap_or_else(|| panic!("no text: {text}"));
    URL_SAFE_NO_PAD.decode(text).expect("it's base64")
}

fn encode(bytes: &[u8]) -> Value {
    URL_SAFE_NO_PAD.encode(bytes).into()
}

fn canonical(value: &Value) -> Vec<u8> {
    let bytes = serde_json::to_vec(value).expect("it's JSON");
    cingulate_grant::canonicalize(&bytes).expect("it has a canonical form")
}

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn unhex(digits: &str) -> Vec<u8> {
    let byte = |at| u8::from_str_radix(&digits[at..at + 2], 16).expect("two digits");
    (0..digits.len()).step_by(2).map(byte).collect()
}

fn fits(key: &[u8], bytes: &[u8], signature: &[u8]) -> bool {
    let key = VerifyingKey::from_sec1_bytes(key).expect("it's a key");
    let signature = Signature::from_der(signature);
    signature.is_ok_and(|signature| key.verify(bytes, &signature).is_ok())
}

/// Whether these are the bytes with which the first key introduces a second one.
pub fn is_a_statement(bytes: &[u8]) -> bool {
    let says: Value = serde_json::from_slice(bytes).unwrap_or_default();
    says["v"] == "ck-tap-key/v1"
}

/// By this name the statements call the vault of a computer.
pub fn vault_of(at: At) -> String {
    format!("fed-computer:{}", &digest(&unhex(&key_of(at)))[..32])
}

/// What was signed: the envelope or the statement itself, or the list that it stands in.
pub fn signed_text(own: &[u8], digests: Option<&Value>, key: &str) -> Vec<u8> {
    let Some(digests) = digests else {
        return own.to_vec();
    };
    let its = digests.as_array().expect("a list");
    assert!((2..=32).contains(&its.len()), "{digests}");
    let names = its.iter().map(|one| one.as_str().expect("a text"));
    assert!(names.is_sorted_by(|one, next| one < next), "{digests}");
    let digests = digests.to_string();
    let signer = format!(r#"{{"fingerprint":"{key}","key":"device"}}"#);
    format!(r#"{{"digests":{digests},"kind":"signature-list/v1","signer":{signer}}}"#).into_bytes()
}

// What is asked for

/// What a signed card asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Filed {
    /// The members of the card that say it.
    pub body: Value,
    /// The computer whose vault has to hear the yes first.
    pub vault: Option<At>,
    /// The ids of the vault's requests.
    pub requests: Vec<String>,
    /// The digests of the permissions' records.
    records: Vec<String>,
    /// The record and the payload of the permission that one for an hour is made from, and the id of that one.
    hour: Option<(Vec<u8>, Vec<u8>, String)>,
}

/// The sorts of signed cards that there are here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    /// A saved key on an older computer, whose yes goes to a vault first.
    SavedKeys(usize),
    /// The same on a new computer. The card alone hears it.
    FleetKey,
    /// The same, and it can also be allowed for good or for an hour that begins with the yes.
    KeyForAnHour,
    /// A program wants into the vault.
    Access,
    /// The settings of the computer change.
    Settings,
    /// An automation with so many permissions and so many connections.
    Automation(usize, usize),
    /// So many permissions together.
    Permissions(usize),
}

static PERMISSION: LazyLock<Value> = LazyLock::new(|| {
    let sample = sample("flow-install-grants-v1/two-keys.json");
    let card = &sample["routes"]["paired-phone"]["get"]["reply"]["result"];
    card["flowInstall"]["secrets"][0]["grant"].clone()
});

/// The owner's sample of a saved key with an hour among its choices.
static HOUR: LazyLock<Value> = LazyLock::new(|| {
    let sample = sample("grant-hour-v1/key-card.json");
    sample["paired-phone"]["get"]["reply"]["result"].clone()
});

static FLOW: LazyLock<Value> = LazyLock::new(|| {
    let sample = sample("flow-install-grants-v1/two-keys.json");
    let card = &sample["routes"]["paired-phone"]["get"]["reply"]["result"];
    card["flowInstall"]["flow_identity"].clone()
});

static ACCESS: LazyLock<Value> = LazyLock::new(|| {
    let all = sample("vault-statements-v1.1/statements.json");
    let cases = all["cases"].as_array().expect("a list");
    let sample = cases.iter().find(|it| it["name"] == "vault-access-grant");
    let text = decode(&sample.expect("it's there")["statement_b64url"]);
    serde_json::from_slice(&text).expect("it's JSON")
});

/// The same permission as Approvals serves it on a card of its own, with the picture that it draws.
fn drawn(permission: &Value) -> Value {
    let (record, payload) = (
        &permission["grant"]["record_b64url"],
        &permission["grant"]["payload_b64url"],
    );
    let says: Value = serde_json::from_slice(&decode(record)).expect("it's JSON");
    let computers: Vec<String> =
        serde_json::from_value(says["computers"].clone()).expect("a list of texts");
    let facts = RecordFacts {
        id: says["id"].as_str().expect("an id"),
        computers: &computers,
        payload_digest: says["payload_digest"].as_str().expect("a digest"),
        issued_at_ms: says["issued_at_ms"].as_i64().expect("a time"),
    };
    let its = GrantPayload::decode(&decode(payload), facts).expect("it's sound");
    let card = serde_json::to_value(render(&its, &Names::default())).expect("it's JSON");
    json!({"record_b64url": record, "payload_b64url": payload, "card": card})
}

fn request_id(number: u64) -> String {
    format!("01HF7YAT{number:018}")
}

/// The owner's sample of a permission, for this computer.
fn permission(number: u64, at: At, made: Millis) -> Value {
    let here = |value: &Value| -> Value {
        let text = value.to_string();
        let text = text.replace(&format!("{:0<32}", "1"), &box_of(at));
        serde_json::from_str(&text).expect("it's still JSON")
    };
    let parts = |name: &str| -> Value {
        let text = decode(&PERMISSION[name]);
        here(&serde_json::from_slice(&text).expect("it's JSON"))
    };
    let grant_id = format!("{number:032x}");
    let mut payload = parts("payload_b64url");
    payload["grant_id"] = json!(grant_id);
    let payload = canonical(&payload);
    let mut record = parts("record_b64url");
    record["id"] = json!(grant_id);
    record["issued_at_ms"] = json!(made);
    record["deliver_until_ms"] = json!(made + 60 * MINUTE);
    record["payload_digest"] = json!(digest(&payload));
    json!({
        "request_id": request_id(900_000 + number),
        "grant": {
            "record_b64url": encode(&canonical(&record)), "payload_b64url": encode(&payload),
            "rows": here(&PERMISSION["rows"]),
        },
    })
}

/// The owner's sample of a saved key with an hour among its choices, for this Fonso and computer, and what the hour is made from.
fn key_for_an_hour(
    numbers: [u64; 4],
    at: At,
    fonso: &str,
    made: Millis,
) -> (Value, (Vec<u8>, Vec<u8>, String)) {
    let [request, alone, with_workers, hour] = numbers;
    let own = |text: String| {
        let id = |digits: &str, number: u64| (digits.repeat(16), format!("{number:032x}"));
        let mut names = vec![
            ("2".repeat(32), box_of(at)),
            (format!("fed-computer:{}", "1".repeat(32)), vault_of(at)),
            ("agent-A".to_owned(), fonso.to_owned()),
            ("01HF7YAT000000000000000001".to_owned(), request_id(request)),
            ("1700000000000".to_owned(), made.to_string()),
            ("1700086400000".to_owned(), (made + DAY).to_string()),
            ("1700604800000".to_owned(), (made + 7 * DAY).to_string()),
        ];
        names.extend([id("37", alone), id("38", with_workers), id("39", hour)]);
        (names.iter()).fold(text, |text, (old, new)| text.replace(old, new))
    };
    let part = |value: &Value| -> Value {
        let text = String::from_utf8(decode(value)).expect("it's a text");
        serde_json::from_str(&own(text)).expect("it's still JSON")
    };
    let mut lasting = Vec::new();
    for its in HOUR["grant"]["alternatives"].as_array().expect("two") {
        let payload = canonical(&part(&its["payload_b64url"]));
        let mut record = part(&its["record_b64url"]);
        record["payload_digest"] = json!(digest(&payload));
        lasting.push((canonical(&record), payload));
    }
    let alternatives: Vec<Value> = (lasting.iter())
        .map(|(record, payload)| {
            let its = json!({"record_b64url": encode(record), "payload_b64url": encode(payload)});
            drawn(&json!({"grant": its}))
        })
        .collect();
    let options: Value =
        serde_json::from_str(&own(HOUR["options"].to_string())).expect("it's still JSON");
    let hour = format!("{hour:032x}");
    let statement = encode(&canonical(&part(&HOUR["grant"]["local_statement_b64url"])));
    let body = json!({
        "kind": "grant", "default": "decline", "target": {"kind": "grant", "label": "Grant"},
        "requesterLabel": "reserved:claustrum", "createdAtMs": made, "options": options,
        "grant": {
            "alternatives": alternatives, "local_choices": ["once", "session"],
            "local_statement_b64url": statement,
            "hour": {"from": format!("{alone:032x}"), "grant_id": hour},
        },
    });
    let (record, payload) = lasting.swap_remove(0);
    (body, (record, payload, hour))
}

/// The permission of a Fonso to use a plugin, and the digest of its record. **That's an everyday one, unless it's for one address,** which
/// always needs the finger.
fn to_send_email(number: u64, at: At, made: Millis, is_everyday: bool) -> (Value, String) {
    let computers = [box_of(at), box_of(at + 1)];
    let id = format!("{number:032x}");
    let mut row = json!({
        "holder": {"kind": "agent", "agent_id": "agent-cedar"},
        "subject": {"kind": "package", "id": "@example/plugin-gmail"},
        "actions": [{
            "id": "send", "effect": "send", "label": "Send email", "definition_digest": "56".repeat(32),
        }],
    });
    if !is_everyday {
        let address = format!("n{number}@example.com");
        row["resource"] =
            json!({"kind": "email", "key": format!("exact:{address}"), "label": address});
    }
    let payload = canonical(&json!({
        "kind": "grant-payload/v1", "grant_id": id, "issuer": "plexus", "decision": "use",
        "computers": computers, "expires_at_ms": null, "replaces": [], "rows": [row],
    }));
    let record = canonical(&json!({
        "kind": "fleet-grant/v1", "id": id, "fleet_id": "12".repeat(16), "issuer": "plexus",
        "computers": computers, "payload_digest": digest(&payload), "issued_at_ms": made,
        "deliver_until_ms": made + 60 * MINUTE,
    }));
    let grant = json!({
        "record_b64url": encode(&record), "payload_b64url": encode(&payload), "signing": "tap",
    });
    (grant, digest(&record))
}

impl Filed {
    /// The id of the option that allows it.
    pub fn yes(&self) -> &'static str {
        match self.body["kind"].as_str() {
            Some("config_plan" | "grant") => "approve",
            _ => "allow",
        }
    }

    /// How many things on it are signed. All requests of a vault are one.
    fn things(&self) -> usize {
        let has_envelope = !self.requests.is_empty() || self.records.is_empty();
        self.records.len() + usize::from(has_envelope)
    }

    /// The card with everything around what it asks for. None of these words is signed, so none may reach a page.
    pub fn json(&self, id: &str, fonso: &str) -> Value {
        let mut card = json!({
            "elicitationId": id, "state": "pending", "title": "UNSIGNED title",
            "prompt": "UNSIGNED prompt", "createdAtMs": START, "requesterLabel": "reserved:UNSIGNED",
            "requesterName": "UNSIGNED name",
            "subject": {"agentId": fonso, "headAgentId": fonso},
            "options": [
                {"id": "allow", "label": "UNSIGNED yes", "effect": "grant"},
                {"id": "decline", "label": "UNSIGNED no", "effect": "decline"},
            ],
        });
        for (name, value) in self.body.as_object().expect("members") {
            card[name] = value.clone();
        }
        card
    }
}

// The guards

/// What somebody has asked a vault for.
#[derive(Clone, Debug)]
struct Request {
    digest: String,
    ends: Millis,
    refuses: Option<&'static str>,
    /// The envelope that has counted.
    decided_by: Option<Vec<u8>>,
    is_granted: bool,
}

/// What guards the things of one computer.
#[derive(Clone, Debug, Default)]
pub struct Guard {
    /// Its clock runs ahead of the phone's by so much.
    pub ahead: Millis,
    /// The approval key that it knows for this phone, as 65 bytes.
    pub key: Option<Vec<u8>>,
    /// What it says when asked whether the phone's registered key counts.
    pub approval_standing: Option<&'static str>,
    /// It doesn't take the key, with this code and this reason.
    pub refuses_the_key: Option<(&'static str, Option<&'static str>)>,
    /// The second key that it knows, which signs after a tap. It counts only together with the first one.
    pub tap: Option<Vec<u8>>,
    /// The fingerprint of the second key that it has last told the phone it knows. It can have lost that key since.
    says_it_knows: Option<String>,
    /// It doesn't take a second key, with this code and this reason.
    pub refuses_the_second: Option<(&'static str, Option<&'static str>)>,
    /// It's an older one and has never heard of second keys.
    pub knows_no_second: bool,
    /// The person wants the check here, whatever the cards still say.
    pub wants_the_check: bool,
    /// The key that its vault knows.
    pub at_the_vault: Option<Vec<u8>>,
    /// The vault refuses every call with this.
    pub trouble: Option<(&'static str, &'static str)>,
    /// Approvals and the vault here don't take one signature for several things yet, or can't tell just now.
    pub is_old: bool,
    /// They never have.
    pub was_always_old: bool,
    requests: BTreeMap<String, Request>,
    /// What the vault has answered to each envelope, and until when it remembers that.
    replies: BTreeMap<Vec<u8>, (Millis, Value)>,
}

/// A signature that the person has given with a finger on the sensor.
#[derive(Clone)]
pub struct Given {
    /// The public half of the key that has signed.
    pub key: Vec<u8>,
    pub card: (At, String),
    pub bytes: Vec<u8>,
    /// When.
    pub at: Millis,
    /// In which run of the app.
    pub run: u32,
    /// The page has said that nothing came of it, and that has to stay true.
    pub is_dead: Option<String>,
}

impl std::fmt::Debug for Given {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = String::from_utf8_lossy(&self.bytes);
        let (card, at, run) = (&self.card, self.at, self.run);
        write!(
            f,
            "{card:?} at {at} in run {run}, {:?}: {text}",
            self.is_dead
        )
    }
}

#[derive(Clone, Debug, Default)]
pub struct Guards {
    /// The codes of the answers to cards that didn't count, in their order.
    pub refusals: Vec<String>,
    /// The machine that the permissions on new cards are about, if it isn't the one that files them.
    pub about: Option<At>,
    /// The phone's own connection key, as hex digits.
    pub own_id: String,
    /// Everyday permissions are asked for in this world. In every other one nobody may ever speak of a second key.
    pub is_everyday: bool,
    /// The records that need the finger, whatever a computer says beside them.
    pub need_the_finger: BTreeSet<String>,
    /// The fingerprints of all second keys that have signed something.
    pub tap_keys: BTreeSet<String>,
    /// Those that have signed their own statement.
    pub have_shown_themselves: BTreeSet<String>,
    /// The phone's time of day.
    pub real: Millis,
    pub all: BTreeMap<At, Guard>,
    pub given: Vec<Given>,
    /// What was signed of everything that has left the phone.
    pub out: BTreeSet<Vec<u8>>,
    /// How often the app has ended.
    pub run: u32,
    /// Every call to a guard that has run, in its order.
    pub calls: Vec<(At, &'static str)>,
    /// The cards on which the person's last tap was a no. When such a page says that the answer wasn't sent, it means that no, and
    /// an earlier yes may have counted.
    pub said_no: BTreeSet<(At, String)>,
    /// The cards whose computer has refused to hear of a yes that a vault had allowed. Nobody tells them again.
    pub deaf: BTreeSet<(At, String)>,
    /// The computers that were unpaired at some moment. Whatever waited for them is lost with the pairing.
    pub left: BTreeSet<At>,
}

fn answered(body: &Value) -> Answer {
    Answer::Body(bytes(&json!({ "result": body })))
}

fn refused(code: &str, reason: Option<&str>) -> Answer {
    Answer::Refused {
        code: code.to_owned(),
        detail: reason.map(|reason| bytes(&json!({ "reason": reason }))),
        message: None,
    }
}

fn error(code: &str, class: &str) -> Value {
    json!({"error": {"code": code, "class": class}})
}

/// What was signed of an answer that carries it along.
fn own_text(params: &Value) -> Vec<u8> {
    let own = params.get("envelope_b64url").or(params.get("statement"));
    decode(own.expect("what was signed"))
}

impl Guards {
    pub fn at(&mut self, at: At) -> &mut Guard {
        self.all.entry(at).or_default()
    }

    pub fn approval_key_standing(&self, at: At) -> Value {
        match self
            .all
            .get(&at)
            .and_then(|guard| Some((guard.key.as_deref()?, guard.approval_standing?)))
        {
            Some((key, standing)) => json!({"approving": standing, "fingerprint": digest(key)}),
            None => json!({"approving": "no_key"}),
        }
    }

    pub fn clock(&self, at: At) -> Millis {
        self.real + self.all.get(&at).map_or(0, |guard| guard.ahead)
    }

    pub fn only_vault_envelope(&self, at: At) -> Value {
        let replies = &self.all[&at].replies;
        assert_eq!(replies.len(), 1);
        serde_json::from_slice(replies.keys().next().unwrap()).expect("an envelope is JSON")
    }

    /// What a card that waits says about one signature for several things. `None` if it needs no such one.
    ///
    /// **No notice comes when it changes,** because the card itself is the same.
    pub fn takes_a_list(&self, at: At, filed: &Filed) -> Option<bool> {
        let is_new = |at: At| !self.all.get(&at).is_some_and(|guard| guard.is_old);
        (filed.things() > 1).then(|| is_new(at) && filed.vault.is_none_or(is_new))
    }

    /// The ids of the requests that this vault has granted.
    pub fn granted(&self, filed: &Filed) -> Vec<String> {
        let guard = filed.vault.and_then(|at| self.all.get(&at));
        let is_granted = |id: &&String| {
            let request = guard.and_then(|guard| guard.requests.get(*id));
            request.is_some_and(|request| request.is_granted)
        };
        filed.requests.iter().filter(is_granted).cloned().collect()
    }

    /// Whether anything was granted for this signature. Permissions beside an envelope are in the same list.
    pub fn has_granted_by(&self, signed: &[u8]) -> bool {
        let requests = self.all.values().flat_map(|guard| guard.requests.values());
        let mut envelopes = requests.filter_map(|request| request.decided_by.as_ref());
        let list: Value = serde_json::from_slice(signed).unwrap_or_default();
        envelopes.any(|envelope| {
            let digests = list["digests"].as_array();
            *envelope == signed || digests.is_some_and(|all| all.contains(&json!(digest(envelope))))
        })
    }

    /// Whether the vault has granted enough for a yes at the card.
    pub fn is_allowed(&self, filed: &Filed) -> bool {
        let granted = self.granted(filed).len();
        let needs_all = filed.body["kind"] != "secret_use";
        granted > 0 && (!needs_all || granted == filed.requests.len())
    }

    /// The person's last signature over these bytes. Without one, nobody has allowed it.
    ///
    /// Permissions alone say nothing of the moment, so a second yes to them signs the same bytes once more.
    pub fn given(&self, bytes: &[u8]) -> &Given {
        let its = self.given.iter().rev().find(|given| given.bytes == bytes);
        its.expect("the person has never signed this")
    }

    // Connected Devices

    fn session(&self, at: At, pairing: &str, state: &str, key: Option<&[u8]>) -> Value {
        let mut says = json!({
            "state": state, "computer": key_of(at), "device_fingerprint": pairing,
            "pairing_id": format!("pairing-{at}:1"),
        });
        if let Some(key) = key {
            says["fingerprint"] = json!(digest(key));
        }
        says
    }

    pub fn says_which_key(&self, at: At, pairing: &str) -> Answer {
        let key = self.all.get(&at).and_then(|guard| guard.key.as_deref());
        let state = if key.is_some() { "registered" } else { "none" };
        answered(&self.session(at, pairing, state, key))
    }

    /// Connected Devices looks into the certificate: it has to be made for this phone and this key.
    fn takes_a_key(&mut self, at: At, call: &Call, pairing: &str) -> Answer {
        let params = params(call, &["public_key", "chain"]);
        let key = decode(&params["public_key"]);
        let chain = params["chain"].as_array().expect("the certificates");
        let challenge = Sha256::new()
            .chain_update(b"ckapprove-attest-v1")
            .chain_update(unhex(&self.own_id))
            .finalize();
        let own = [b"for ".as_slice(), &challenge, &key].concat();
        assert_eq!(
            decode(&chain[0]),
            own,
            "the key was made for something else"
        );
        assert_eq!(decode(&chain[chain.len() - 1]), b"the root");
        let guard = self.at(at);
        if let Some((code, reason)) = guard.refuses_the_key {
            return Answer::Refused {
                code: code.to_owned(),
                detail: reason.map(|reason| bytes(&json!({ "reason": reason }))),
                message: None,
            };
        }
        let state = match &guard.key {
            None => "registered",
            Some(its) if *its == key => "already_registered",
            Some(_) => "replaced",
        };
        if guard.key.as_ref() != Some(&key) {
            // The second one was introduced by the last first one.
            guard.tap = None;
        }
        guard.key = Some(key.clone());
        answered(&self.session(at, pairing, state, Some(&key)))
    }

    pub fn says_which_second_key(&mut self, at: At, pairing: &str) -> Answer {
        assert!(self.is_everyday, "nothing is an everyday thing here");
        let guard = self.at(at);
        if guard.knows_no_second {
            return refused("unknown_method", None);
        }
        let key = guard.tap.clone().filter(|_| guard.key.is_some());
        guard.says_it_knows = key.as_deref().map(digest);
        let state = if key.is_some() { "registered" } else { "none" };
        answered(&self.session(at, pairing, state, key.as_deref()))
    }

    /// Connected Devices looks at the statement, both signatures and the certificates.
    fn takes_a_second_key(&mut self, at: At, call: &Call, pairing: &str) -> Answer {
        assert!(self.is_everyday, "nothing is an everyday thing here");
        let params = params(
            call,
            &["statement", "signature", "tap_key_signature", "chain"],
        );
        let statement = decode(&params["statement"]);
        let says: Value = serde_json::from_slice(&statement).expect("it's JSON");
        assert_eq!(canonical(&says), statement);
        assert_eq!(
            (&says["v"], says.as_object().map_or(0, |its| its.len())),
            (&json!("ck-tap-key/v1"), 3)
        );
        let second = decode(&says["tap_public_key_b64url"]);
        let challenge = Sha256::new()
            .chain_update(b"cktap-attest-v1")
            .chain_update(unhex(&self.own_id))
            .finalize();
        let chain = params["chain"]
            .as_array()
            .expect("it never comes without them");
        let own = [b"for ".as_slice(), &challenge, &second].concat();
        assert_eq!(
            decode(&chain[0]),
            own,
            "the key was made for something else"
        );
        assert_eq!(decode(&chain[chain.len() - 1]), b"the root");
        assert!(
            fits(&second, &statement, &decode(&params["tap_key_signature"])),
            "the second key hasn't signed it"
        );
        let guard = self.at(at);
        if guard.knows_no_second {
            return refused("unknown_method", None);
        }
        if let Some((code, reason)) = guard.refuses_the_second {
            return refused(code, reason);
        }
        let Some(first) = &guard.key else {
            return refused("tap_key_refused", Some("no_approval_key"));
        };
        if says["approval_key_fingerprint"] != json!(digest(first)) {
            return refused("tap_key_refused", Some("other_approval_key"));
        }
        assert!(fits(first, &statement, &decode(&params["signature"])));
        let state = match &guard.tap {
            None => "registered",
            Some(its) if *its == second => "already_registered",
            Some(_) => "replaced",
        };
        guard.tap = Some(second.clone());
        guard.says_it_knows = Some(digest(&second));
        answered(&self.session(at, pairing, state, Some(&second)))
    }

    // The vault

    fn takes_phone_keys(&mut self, at: At, call: &Call) -> Value {
        let params = params(call, &["deposit_pub", "approval_pub"]);
        let digits = |name: &str| params[name].as_str().expect("a text").to_owned();
        assert_eq!(digits("deposit_pub").len(), 64);
        let key = unhex(&digits("approval_pub"));
        let guard = self.at(at);
        if let Some((code, class)) = guard.trouble {
            return error(code, class);
        }
        if guard.key.as_ref() != Some(&key) {
            return error("approval_key_unproven", "permanent");
        }
        let word = if guard.at_the_vault.as_ref() == Some(&key) {
            "already_stored"
        } else {
            "stored"
        };
        guard.at_the_vault = Some(key);
        json!({ "status": word })
    }

    /// `secret.approve` or `access.approve`.
    fn approves(&mut self, at: At, call: &Call, pairing: &str) -> Value {
        let is_access = call.operation == "access.approve";
        let known = ["envelope_b64url", "signature_b64url", "digests", "card_ref"];
        let params = params(call, &known);
        let now = self.clock(at);
        let guard = self.at(at);
        if let Some((code, class)) = guard.trouble {
            return error(code, class);
        }
        let Some(key) = guard.at_the_vault.clone() else {
            return error("phone_not_registered", "permanent");
        };
        let envelope = decode(&params["envelope_b64url"]);
        if let Some((until, reply)) = guard.replies.get(&envelope)
            && now < *until
        {
            return reply.clone();
        }
        let says: Value = serde_json::from_slice(&envelope).expect("it's JSON");
        let digests = params.get("digests");
        if let Some(digests) = digests {
            assert!(
                !guard.was_always_old,
                "it has never said that it takes this"
            );
            if guard.is_old {
                return error("approval_invalid", "permanent");
            }
            let own = json!(digest(&envelope));
            assert!(digests.as_array().expect("a list").contains(&own));
        }
        let text = signed_text(&envelope, digests, &digest(&key));
        if !fits(&key, &text, &decode(&params["signature_b64url"])) {
            // Android has another key by now, and this one isn't good here any more.
            return error("approval_invalid", "permanent");
        }
        assert!(
            self.given(&text).is_dead.is_none(),
            "the page has said that nothing came of it"
        );
        let guard = self.at(at);
        let issued = says["issued_at_ms"].as_i64().expect("a time");
        let items = match is_access {
            true => vec![says.clone()],
            false => says["items"].as_array().expect("a list").clone(),
        };
        let is_fresh = (now - issued).abs() <= FRESH;
        let mut ends = 0;
        let mut results = Vec::new();
        for item in &items {
            let id = item["request_id"].as_str().expect("an id");
            let request = guard.requests.get_mut(id).expect("it was filed here");
            assert_eq!(item["statement_sha256"], json!(request.digest));
            let named = [json!(pairing), json!(digest(&key))];
            assert!(named.contains(&says["device_fingerprint"]));
            ends = ends.max(request.ends);
            let is_live = request.decided_by.is_none() && now < request.ends;
            let code = match request.refuses {
                _ if !is_live || !is_fresh => Some("approval_invalid"),
                refuses => refuses,
            };
            match code {
                Some(code) if is_access => return error(code, "permanent"),
                Some(code) => {
                    results.push(json!({"request_id": id, "outcome": "refused", "code": code}));
                }
                None => {
                    request.decided_by = Some(envelope.clone());
                    request.is_granted = true;
                    results.push(json!({"request_id": id, "outcome": "granted"}));
                }
            }
        }
        let reply = match is_access {
            true => {
                let id = &says["request_id"];
                json!({"state": "approved", "request_id": id, "result": {"grant_created": true}})
            }
            false => json!({ "results": results }),
        };
        if is_fresh {
            guard.replies.insert(envelope, (ends, reply.clone()));
        }
        reply
    }
}

impl Truth {
    /// Files a signed card of this sort. The vault is the one of the computer `vault`.
    pub fn file_signed(&mut self, at: At, vault: At, fonso: &str, sort: Sort) -> String {
        self.file_signed_with_wait(at, vault, fonso, sort, None)
    }

    pub fn file_signed_with_wait(
        &mut self,
        at: At,
        vault: At,
        fonso: &str,
        sort: Sort,
        wait: Option<Millis>,
    ) -> String {
        // The vault gives such a request a day.
        let wait = wait.or((sort == Sort::KeyForAnHour).then_some(DAY));
        // A plugin asks its own vault, and permissions stand only beside requests of the vault on the same computer.
        let is_local = match sort {
            Sort::Access => true,
            Sort::Automation(permissions, requests) => permissions > 0 && requests > 0,
            _ => false,
        };
        assert!(at == vault || !is_local, "no computer files such a card");
        let ends = self.guards.clock(vault) + wait.unwrap_or(9 * MINUTE);
        let made = self.guards.clock(at);
        let mut statements = Vec::new();
        let mut permissions = Vec::new();
        let is_first = !matches!(
            sort,
            Sort::FleetKey
                | Sort::KeyForAnHour
                | Sort::Settings
                | Sort::Automation(_, 0)
                | Sort::Permissions(_)
        );
        match sort {
            Sort::SavedKeys(count) => {
                for _ in 0..count {
                    let number = self.number();
                    let mut says = json!({
                        "v": "ck-secret-use-statement/v1", "agent_id": fonso, "coverage": "scope",
                        "durations": ["once", "hour", "session"], "member_id": vault_of(vault),
                        "request_expires_at_ms": ends, "request_id": request_id(number),
                        "scope": {"epoch": 7, "kind": "head", "owner": "reserved:example", "ref": "H"},
                        "secret": {
                            "incarnation": format!("{number:032}"), "kind": "agent_api_key",
                            "name": format!("key {number}"),
                        },
                        "use": {"host": "x.test", "location": "header:X-Api-Key", "path_prefix": "/repos"},
                    });
                    if at != vault {
                        says["v"] = json!("ck-secret-use-statement/v2");
                        says["asking_member_id"] = json!(vault_of(at));
                    }
                    statements.push(says);
                }
            }
            Sort::FleetKey => {
                let number = self.number();
                statements.push(json!({
                    "v": "ck-secret-use-statement/v4", "mode": "fleet", "agent_id": fonso,
                    "coverage": "scope", "durations": ["once", "session"], "member_id": vault_of(at),
                    "request_expires_at_ms": made + 9 * MINUTE, "request_id": request_id(number),
                    "scope": {"epoch": 7, "kind": "head", "owner": "reserved:example", "ref": "H"},
                    "secret": {
                        "incarnation": format!("{number:032}"), "kind": "agent_api_key",
                        "name": format!("key {number}"),
                    },
                    "use": {"host": "x.test", "location": "header:X-Api-Key", "path_prefix": "/repos"},
                }));
            }
            Sort::Access => {
                let number = self.number();
                let mut says = ACCESS.clone();
                says["request_id"] = json!(digest(&number.to_be_bytes()));
                says["computer"] = json!(vault_of(vault));
                // The vault gives every such request an hour.
                let filed = self.guards.clock(vault);
                says["issued_at_ms"] = json!(filed);
                says["expires_at_ms"] = json!(filed + 60 * MINUTE);
                statements.push(says);
            }
            Sort::Settings | Sort::KeyForAnHour => {}
            Sort::Permissions(count) => {
                for _ in 0..count {
                    let number = self.number();
                    permissions.push(permission(number, self.guards.about.unwrap_or(at), made));
                }
            }
            Sort::Automation(of_permissions, of_connections) => {
                for _ in 0..of_permissions {
                    let number = self.number();
                    permissions.push(permission(number, self.guards.about.unwrap_or(at), made));
                }
                for _ in 0..of_connections {
                    let number = self.number();
                    if at != vault {
                        // Only a saved key can be asked for at another computer's vault, and that one forwards the request.
                        statements.push(json!({
                            "v": "ck-secret-flow-statement/v2", "durations": ["version"], "flow": *FLOW,
                            "member_id": vault_of(vault), "asking_member_id": vault_of(at),
                            "secret": {
                                "incarnation": format!("{number:032}"), "kind": "agent_api_key",
                                "name": format!("key {number}"),
                            },
                            "request_expires_at_ms": ends, "request_id": request_id(number),
                            "use": {
                                "host": "x.test", "location": "header:X-Api-Key", "methods": ["GET"],
                                "path_prefix": "/repos",
                            },
                        }));
                        continue;
                    }
                    statements.push(json!({
                        "v": "ck-secret-flow-connect-statement/v2", "mode": "fleet",
                        "durations": ["version"], "flow": *FLOW, "member_id": vault_of(vault),
                        "connect": {
                            "connect_ref": format!("mail-{number}"), "name": "work-mail",
                            "provider": "example-mail",
                        },
                        "request_expires_at_ms": ends, "request_id": request_id(number),
                        "use": {
                            "host": "x.test", "location": "header:X-Api-Key", "methods": ["GET"],
                            "path_prefix": "/repos",
                        },
                    }));
                }
            }
        }
        let items: Vec<Value> = (statements.iter())
            .map(|says| {
                let text = encode(&canonical(says));
                json!({"request_id": says["request_id"], "statement_b64url": text})
            })
            .collect();
        let mut hour = None;
        let mut body = match sort {
            Sort::KeyForAnHour => {
                let numbers = std::array::from_fn(|_| self.number());
                let (body, its) = key_for_an_hour(numbers, at, fonso, made);
                hour = Some(its);
                body
            }
            Sort::SavedKeys(_) | Sort::FleetKey => {
                json!({"kind": "secret_use", "secretUse": {"items": items}})
            }
            Sort::Access => {
                let text = items[0]["statement_b64url"].clone();
                json!({"kind": "vault_access", "vaultAccess": {"statement_b64url": text}})
            }
            Sort::Settings => json!({
                "kind": "config_plan", "createdAtMs": made,
                "options": [
                    {"id": "approve", "label": "UNSIGNED yes", "effect": "choose"},
                    {"id": "decline", "label": "UNSIGNED no", "effect": "decline"},
                ],
                "configPlan": {
                    "plan_digest": "sha256:ab", "base_revision": self.number().to_string(),
                    "apply": {"operation": "change", "rollback_to": null, "modules": [], "review": null},
                    "changes": [{
                        "module_id": "lamp", "path": "/brightness", "old": 1, "new": 4,
                        "old_source": "default", "new_source": "user", "apply": "live",
                    }],
                },
            }),
            Sort::Permissions(_) => {
                let records: Vec<Value> = permissions.iter().map(drawn).collect();
                json!({
                    "kind": "grant", "grant": {"records": records}, "default": "decline",
                    "target": {"kind": "grant", "label": "Grant"},
                    // The only word around it that has to be true: a phone lets only the vault itself ask for the vault.
                    "requesterLabel": "reserved:claustrum",
                    "options": [
                        {"id": "approve", "label": "UNSIGNED yes", "effect": "grant"},
                        {"id": "decline", "label": "UNSIGNED no", "effect": "decline"},
                    ],
                })
            }
            Sort::Automation(..) => {
                let mut secrets = permissions.clone();
                secrets.extend(items);
                json!({"kind": "flow_install", "flowInstall": {
                    "flow": "daily-fetch", "flow_identity": *FLOW, "secrets": secrets,
                }})
            }
        };
        if wait.is_some() {
            body["createdAtMs"] = json!(made);
        }
        let record = |one: &Value| digest(&decode(&one["grant"]["record_b64url"]));
        let filed = Filed {
            body,
            vault: is_first.then_some(vault),
            requests: (statements.iter())
                .filter(|_| is_first)
                .map(|says| says["request_id"].as_str().expect("an id").to_owned())
                .collect(),
            records: permissions.iter().map(record).collect(),
            hour,
        };
        if is_first {
            let guard = self.guards.at(vault);
            for says in &statements {
                let end = says.get("expires_at_ms").and_then(Value::as_i64);
                let request = Request {
                    digest: digest(&canonical(says)),
                    ends: end.unwrap_or(ends),
                    refuses: None,
                    decided_by: None,
                    is_granted: false,
                };
                let id = says["request_id"].as_str().expect("an id").to_owned();
                guard.requests.insert(id, request);
            }
        }
        let ends_at = Some(made + wait.unwrap_or(20 * MINUTE));
        let id = self.file_card(at, fonso, ends_at);
        let card = self.cards.get_mut(&(at, id.clone()));
        card.expect("it was just filed").signed = Some(filed);
        id
    }

    /// Files an ordinary card on which something can be allowed for good, on this computer and on the next one: to send email with a
    /// plugin, or only to one address, which isn't an everyday permission. By the word of the computer a tap is enough for both. No real
    /// one would say so of the second, and the phone has to know better.
    pub fn file_a_lasting_one(&mut self, at: At, fonso: &str, is_everyday: bool) -> String {
        let number = self.number();
        let made = self.guards.clock(at);
        let (grant, record) = to_send_email(number, at, made, is_everyday);
        if !is_everyday {
            self.guards.need_the_finger.insert(record.clone());
        }
        let id = self.file_card(at, fonso, Some(made + 20 * MINUTE));
        let body = json!({
            "kind": "consent", "requesterLabel": "reserved:plexus", "createdAtMs": made,
            "title": "Send this?", "prompt": "May I send this email?",
            "options": [
                {"id": "once", "label": "Send it once", "effect": "grant"},
                {"id": "always", "label": "UNSIGNED always", "effect": "grant", "grant": grant},
                {"id": "decline", "label": "Don't send", "effect": "decline"},
            ],
        });
        let card = self.cards.get_mut(&(at, id.clone()));
        card.expect("it was just filed").signed = Some(Filed {
            body,
            vault: None,
            requests: Vec::new(),
            records: vec![record],
            hour: None,
        });
        id
    }

    /// Adds what a computer says only on a signed card that is read, listed or told by a notice: its time, and whether it takes
    /// one signature for several things.
    pub fn serves(&self, at: At, card: &mut Value) {
        let id = card["elicitationId"].as_str().expect("an id");
        let Some(filed) = self.filed(at, id) else {
            return;
        };
        let word = self.guards.takes_a_list(at, filed);
        card["servedAtMs"] = self.guards.clock(at).into();
        if let Some(word) = word.filter(|_| card["state"] == "pending") {
            card["signatureList"] = word.into();
        }
    }

    /// The vault will refuse the first of the requests on this card whatever is signed.
    pub fn refuses_one_of(&mut self, key: &(At, String)) {
        let filed = self.cards[key].signed.clone().expect("a signed one");
        let guard = self.guards.at(filed.vault.expect("it has one"));
        if let Some(request) = guard.requests.get_mut(&filed.requests[0]) {
            request.refuses = Some("credential_replaced");
        }
    }

    /// A call to Connected Devices or to the vault.
    pub fn guard_does(&mut self, at: At, call: &Call) -> Answer {
        let pairing = self.asked.own_device.clone();
        self.guards.calls.push((at, call.operation));
        match call.operation {
            "callosum.consent_key_register" => self.guards.takes_a_key(at, call, &pairing),
            "callosum.tap_key_register" => self.guards.takes_a_second_key(at, call, &pairing),
            "secret.phone_keys_register" => answered(&self.guards.takes_phone_keys(at, call)),
            _ => answered(&self.guards.approves(at, call, &pairing)),
        }
    }

    /// Whether a signed yes to this card has the right form. The answer to one that hasn't is this code.
    ///
    /// **Approvals verifies no signature and knows no approval key.** It puts the signature beside what was asked for and hands it
    /// on, so a yes counts there also when the computer doesn't know the phone's key just now. The world knows more: whatever
    /// comes has to be signed by the key that the phone had at that moment, and by the person's own finger.
    fn checks_a_signed_yes(&self, at: At, filed: &Filed, params: &Value) -> Result<(), String> {
        if let Some((record, payload, id)) = &filed.hour {
            assert_eq!(
                params["choiceId"],
                format!("grant:{id}"),
                "the others are tested elsewhere"
            );
            return self.checks_an_hour(at, (record, payload, id), params);
        }
        if filed.vault.is_some() {
            // Nobody may tell the card of a yes that no vault has allowed.
            assert!(self.guards.is_allowed(filed), "the vault hasn't allowed it");
            if filed.records.is_empty() {
                assert_eq!(params.get("signature_b64url"), None);
                return Ok(());
            }
        }
        let is_given = |text: &[u8], signature: &Value| {
            let given = self.guards.given(text);
            assert!(fits(&given.key, text, &decode(signature)), "{given:?}");
            digest(&given.key)
        };
        if filed.records.is_empty() {
            is_given(&own_text(params), &params["signature_b64url"]);
            return Ok(());
        }
        let things = filed.records.len() + usize::from(filed.vault.is_some());
        let Some(list) = params.get("grantListSignature") else {
            assert_eq!(things, 1, "several things take a list");
            // The library that checks this form is tested elsewhere. Here it's enough that the person has signed something.
            let signatures = params["grantSignatures"].as_array().expect("one");
            assert_eq!(signatures.len(), 1);
            let signer = signatures[0]["signer"].as_str().expect("a fingerprint");
            if self.guards.tap_keys.contains(signer) {
                let guard = self.guards.all.get(&at).cloned().unwrap_or_default();
                assert_eq!(
                    guard.says_it_knows.as_deref(),
                    Some(signer),
                    "it never said so"
                );
                // A key that it doesn't know any more decides nothing here: the answer counts, and whoever has asked looks at it.
                let is_known = guard.tap.is_some_and(|key| digest(&key) == signer);
                if is_known && guard.wants_the_check {
                    return Err("elicitation_presence_required".to_owned());
                }
            }
            let signature = decode(&signatures[0]["signature_b64url"]);
            let mut given = self.guards.given.iter();
            assert!(given.any(|given| fits(&given.key, &given.bytes, &signature)));
            return Ok(());
        };
        if let Some(guard) = self.guards.all.get(&at).filter(|guard| guard.is_old) {
            assert!(
                !guard.was_always_old,
                "it has never said that it takes this"
            );
            return Err("elicitation_invalid_answer".to_owned());
        }
        let digests = list["digests"].as_array().expect("a list");
        assert_eq!(digests.len(), things);
        for record in &filed.records {
            assert!(digests.contains(&json!(record)), "{record} isn't in it");
        }
        let signer = list["signer"].as_str().expect("the fingerprint as a text");
        let text = signed_text(&[], Some(&list["digests"]), signer);
        assert_eq!(is_given(&text, &list["signature_b64url"]), signer);
        Ok(())
    }

    /// The answer brings the time and the signature. The computer makes the permission itself, and never with a time that can't be right.
    fn checks_an_hour(
        &self,
        at: At,
        (record, payload, id): (&[u8], &[u8], &str),
        params: &Value,
    ) -> Result<(), String> {
        let (now, begins) = (self.guards.clock(at), params["issuedAtMs"].as_i64());
        let begins = begins.expect("a time");
        let Ok(Record::Grant(base)) = Record::decode(record) else {
            panic!("the world has made it");
        };
        let filed = i64::try_from(base.issued_at_ms).expect("a time");
        if begins < filed {
            return Err("signed_before_card".to_owned());
        }
        if begins > now + 5 * MINUTE {
            return Err("signed_ahead".to_owned());
        }
        if now >= begins + 60 * MINUTE {
            return Err("hour_over".to_owned());
        }
        let Computers::Listed(computers) = &base.computers else {
            panic!("it's for one computer");
        };
        let facts = RecordFacts {
            id: &base.id,
            computers,
            payload_digest: &base.payload_digest,
            issued_at_ms: filed,
        };
        let payload = GrantPayload::decode(payload, facts).expect("it's sound");
        let (made, _) = hour_grant(&base, &payload, id, begins).expect("it can be made");
        let [signature] = &params["grantSignatures"].as_array().expect("one")[..] else {
            panic!("there's one permission");
        };
        assert_eq!(signature["grant_id"], id);
        let fingerprint = signature["signer"]
            .as_str()
            .expect("a fingerprint")
            .to_owned();
        let text = signing_input(&Record::Grant(made), &Signer::Device { fingerprint });
        let given = self.guards.given(&text);
        assert!(fits(
            &given.key,
            &text,
            &decode(&signature["signature_b64url"])
        ));
        Ok(())
    }

    /// Settings are the one thing whose signature is verified at once, by Connected Devices. When it can't, because it doesn't know
    /// the key, the same card is filed again with a higher round and says so.
    fn cannot_be_verified(&self, at: At, filed: &Filed, params: &Value) -> bool {
        if filed.body["kind"] != "config_plan" {
            return false;
        }
        let key = self.guards.all.get(&at).and_then(|guard| guard.key.clone());
        let signature = decode(&params["signature_b64url"]);
        !key.is_some_and(|key| fits(&key, &own_text(params), &signature))
    }

    /// The answer to a signed card, with the rules that all cards have.
    pub fn decides_signed(&mut self, at: At, call: &Call, filed: &Filed) -> Answer {
        let known = [
            "elicitationId",
            "choiceId",
            "clientFeatures",
            "expectedRound",
            "envelope_b64url",
            "statement",
            "signature_b64url",
            "grantSignatures",
            "grantListSignature",
            "issuedAtMs",
        ];
        let mut params = params(call, &known);
        names_the_features(params.remove("clientFeatures"));
        let is_yes = params["choiceId"] != "decline";
        let params = Value::Object(params);
        let id = params["elicitationId"].as_str().expect("an id").to_owned();
        if is_yes && let Err(code) = self.checks_a_signed_yes(at, filed, &params) {
            self.guards.refusals.push(code.clone());
            // The card comes along, and like every one in a reply it doesn't say whether a list is taken.
            let card = self.cards.get(&(at, id.clone())).map(|card| card.json(&id));
            return answered(&match card {
                Some(mut card) => {
                    card["servedAtMs"] = self.guards.clock(at).into();
                    json!({"ok": false, "code": code, "elicitation": card})
                }
                None => json!({"ok": false, "code": code}),
            });
        }
        if !is_yes {
            assert_eq!(params.get("signature_b64url"), None, "a no isn't signed");
            assert_eq!(params.get("issuedAtMs"), None, "a no begins nothing");
        }
        let round = filed.body["round"].as_u64().unwrap_or(0);
        if filed.body["kind"] == "config_plan" && params["expectedRound"] != round {
            return answered(&json!({"ok": false, "code": "round_changed"}));
        }
        let waits = self.cards.get(&(at, id.clone()));
        let next = waits.filter(|_| is_yes && self.cannot_be_verified(at, filed, &params));
        let next = next.cloned().map(|mut card| {
            if let Some(filed) = &mut card.signed {
                filed.body["round"] = (round + 1).into();
                let reported = self.guards.clock(at);
                filed.body["unverified"] = json!({"code": "key", "reported_at_ms": reported});
            }
            card
        });
        let reply = self.settles_a_card(at, &id, params["choiceId"].as_str().expect("a word"));
        self.cards.extend(next.map(|card| ((at, id), card)));
        reply
    }
}
