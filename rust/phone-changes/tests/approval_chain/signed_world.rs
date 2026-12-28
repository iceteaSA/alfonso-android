//! The parts of the random world that belong to cards whose yes is a signature: the vaults of the two computers, by the rules
//! that their owner has given, and the real chain from `phone-changes` with its storage.

use std::collections::BTreeMap;

use phone_approval::{Handed, LeftOut, Millis, Now, ToTheVault, VaultNews, VaultStage};
use phone_changes::{
    Action, Answer, Call, Card, ChangeId, Changes, CommandId, ComputerId, Done, End, Event, Found,
    Outcome, OwedLine, StorageTrouble, VaultEnd, VaultLine, VaultState, VaultYes,
};
use phone_signed::VaultCall;
use phone_wire::VaultCode;
use serde_json::{Value, json};

use crate::signed_support::{
    HERE, HOME, Key, PAIRING, canonical, decode, digest, digests_in, list_text, parts,
};
use crate::support::{MINUTE, SECOND};

/// The ids of the two vaults, in the order of the computers.
pub const VAULTS: [&str; 2] = [HERE, HOME];

/// By its own clock, a vault takes an envelope for so long.
const FRESH: Millis = 120 * SECOND;

// ---- A vault ----

/// The vault of one computer.
#[derive(Debug)]
pub struct Vault {
    /// It remembers its answer to an envelope until the requests end. The other kind forgets it after two minutes.
    pub remembers: bool,
    pub knows_the_phone: bool,
    /// It refuses every call with this before it looks at the envelope.
    pub trouble: Option<(&'static str, &'static str)>,
    pub requests: BTreeMap<String, Request>,
    replies: BTreeMap<String, (Millis, Value)>,
}

/// What somebody has asked a vault for.
#[derive(Debug)]
pub struct Request {
    digest: String,
    is_fleet: bool,
    lengths: Vec<String>,
    ends: Millis,
    /// It refuses this one whatever happens.
    refuses: Option<&'static str>,
    /// The envelope that has counted, or `another` for one from another device.
    pub decided_by: Option<String>,
    pub is_granted: bool,
}

impl Request {
    /// This phone's yes has counted.
    pub fn is_ours(&self) -> bool {
        self.is_granted && self.decided_by.as_deref() != Some("another")
    }
}

fn error(code: &str, class: &str) -> Value {
    json!({"error": {"code": code, "class": class}})
}

impl Vault {
    pub fn new(remembers: bool) -> Self {
        Self {
            remembers,
            knows_the_phone: true,
            trouble: None,
            requests: BTreeMap::new(),
            replies: BTreeMap::new(),
        }
    }

    pub fn is_asked(&mut self, says: &Value, refuses: Option<&'static str>) {
        let words = says["durations"].as_array().into_iter().flatten();
        let ends = says["request_expires_at_ms"].as_i64();
        let request = Request {
            digest: digest(&canonical(says)),
            is_fleet: says["mode"] == "fleet",
            lengths: words
                .map(|word| word.as_str().unwrap().to_owned())
                .collect(),
            ends: ends.or(says["expires_at_ms"].as_i64()).expect("an end"),
            refuses,
            decided_by: None,
            is_granted: false,
        };
        let id = says["request_id"].as_str().expect("an id").to_owned();
        self.requests.insert(id, request);
    }

    /// `secret.approve` or `access.approve` at this time of its own clock, from a phone with this key.
    pub fn approve(&mut self, is_access: bool, params: &Value, key: &Key, now: Millis) -> Value {
        if let Some((code, class)) = self.trouble {
            return error(code, class);
        }
        if !self.knows_the_phone {
            return error("phone_not_registered", "permanent");
        }
        let text = params["envelope_b64url"]
            .as_str()
            .expect("an envelope")
            .to_owned();
        if let Some((until, reply)) = self.replies.get(&text)
            && now < *until
        {
            return reply.clone();
        }
        let says = parts(&params["envelope_b64url"]);
        let envelope = decode(&params["envelope_b64url"]);
        // Beside permissions the signature is over a list, and the envelope has to be in it.
        let signed = match params.get("digests") {
            None => envelope,
            Some(_) => {
                let digests = digests_in(params);
                assert!(digests.contains(&digest(&envelope)), "{params}");
                list_text(&digests, key.public().fingerprint().as_str())
            }
        };
        let is_signed = key.fits(&signed, &decode(&params["signature_b64url"]));
        let issued = says["issued_at_ms"].as_i64().expect("a time");
        let one = vec![says.clone()];
        let items: Vec<&Value> = if is_access {
            &one
        } else {
            says["items"].as_array().unwrap()
        }
        .iter()
        .collect();
        let ids: Vec<&str> = items
            .iter()
            .map(|item| item["request_id"].as_str().unwrap())
            .collect();
        for (item, id) in items.iter().zip(&ids) {
            let request = &self.requests[*id];
            // The page has signed what was filed here and nothing else. If not, the page is wrong, and not only the vault's
            // answer a no.
            assert_eq!(item["statement_sha256"], json!(request.digest));
            let named = if request.is_fleet {
                key.public().fingerprint().as_str().to_owned()
            } else {
                PAIRING.to_owned()
            };
            // The key can have been replaced while the envelope was on its way.
            assert!(!is_signed || says["device_fingerprint"] == json!(named));
            if !is_access {
                let length = says["duration"].as_str().unwrap().to_owned();
                assert!(request.lengths.contains(&length));
            }
        }
        assert_eq!(says["decision"], "allow");
        if !is_signed {
            return error("approval_invalid", "permanent");
        }
        let is_fresh = (now - issued).abs() <= FRESH;
        let ends = ids.iter().map(|id| self.requests[*id].ends).max().unwrap();
        let reply = if is_access {
            let request = self.requests.get_mut(ids[0]).unwrap();
            if !is_fresh {
                return error("approval_invalid", "permanent");
            } else if request.decided_by.is_some() {
                return error("already_decided", "permanent");
            } else if now >= request.ends {
                return error("expired", "permanent");
            }
            request.decided_by = Some(text.clone());
            if let Some(code) = request.refuses {
                error(code, "permanent")
            } else {
                request.is_granted = true;
                json!({"state": "approved", "request_id": ids[0], "result": {"grant_created": true}})
            }
        } else {
            let results: Vec<Value> = (ids.iter())
                .map(|id| {
                    let request = self.requests.get_mut(*id).unwrap();
                    let is_live = request.decided_by.is_none() && now < request.ends;
                    let refused = match request.refuses {
                        _ if !is_live || !is_fresh => Some("approval_invalid"),
                        refuses => refuses,
                    };
                    if let Some(code) = refused {
                        return json!({"request_id": id, "outcome": "refused", "code": code});
                    }
                    request.decided_by = Some(text.clone());
                    request.is_granted = true;
                    json!({"request_id": id, "outcome": "granted"})
                })
                .collect();
            json!({ "results": results })
        };
        if is_fresh {
            let until = match (is_access, self.remembers) {
                (true, _) => ends + 24 * 60 * MINUTE,
                (false, true) => ends,
                (false, false) => issued + FRESH,
            };
            self.replies.insert(text, (until, reply.clone()));
        }
        reply
    }
}

// ---- The chain ----

/// What the chain's storage has been asked for, in this order.
#[derive(Clone, Debug)]
enum Write {
    Line(CommandId, VaultLine),
    Gone(Card),
    Owed(ComputerId, OwedLine),
    NotOwed(ComputerId, String),
}

/// What the chain wants from the world.
#[derive(Debug)]
pub enum Wants {
    /// A state for the page.
    Tells(VaultNews),
    /// The end of the command that brought this yes.
    Hands(phone_approval::AnswerId, Handed),
    Sends(ChangeId, usize, Call),
    Registers(usize),
    /// The storage has something to do.
    Writes,
}

/// The chain with its storage, joined to the page as the core will join them.
pub struct Chain {
    changes: Changes,
    /// What is on the storage.
    lines: BTreeMap<Card, VaultLine>,
    owed: BTreeMap<(ComputerId, String), OwedLine>,
    /// What is still being written. It's lost when the app ends.
    writes: Vec<Write>,
    /// Which yes of the page each command is.
    commands: BTreeMap<CommandId, phone_approval::AnswerId>,
    next: u64,
}

pub fn of_chain(now: Now) -> phone_changes::Now {
    phone_changes::Now {
        steady: now.steady,
        real: now.real,
        lasting: now.real,
    }
}

const NAMES: [&str; 2] = ["computer-studio", "computer-attic"];

impl Chain {
    pub fn new(now: Now) -> (Self, Vec<Wants>) {
        let mut chain = Self {
            changes: Changes::start(Found::default(), of_chain(now)).0,
            lines: BTreeMap::new(),
            owed: BTreeMap::new(),
            writes: Vec::new(),
            commands: BTreeMap::new(),
            next: 0,
        };
        let wants = chain.starts(now);
        (chain, wants)
    }

    /// The app has ended and is started again. Only what was on the storage is left.
    pub fn starts(&mut self, now: Now) -> Vec<Wants> {
        self.writes.clear();
        self.commands.clear();
        let owed = self.owed.iter().map(|((id, _), line)| (*id, line.clone()));
        let found = Found {
            owed: owed.collect(),
            ..Found::default()
        };
        let (changes, actions) = Changes::start(found, of_chain(now));
        self.changes = changes;
        let mut wants = self.does(actions);
        let lines = self.lines.values().cloned().collect();
        wants.extend(self.hears(Event::VaultFound(lines), now));
        wants
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.changes.wake_at()
    }

    pub fn hears(&mut self, event: Event, now: Now) -> Vec<Wants> {
        let actions = self.changes.handle(event, of_chain(now));
        self.does(actions)
    }

    /// The page hands over a yes.
    pub fn takes(&mut self, yes: &ToTheVault, now: Now) -> Vec<Wants> {
        self.next += 1;
        let id = CommandId(self.next);
        self.commands.insert(id, yes.number);
        let card_on = place_of(&yes.computer);
        let vault = match &yes.vault {
            Some(vault) => VAULTS
                .iter()
                .position(|id| id == vault)
                .expect("it's known"),
            None => card_on,
        };
        let yes = VaultYes {
            card: Card {
                computer: ComputerId(card_on as u32),
                id: yes.id.clone(),
                round: yes.round,
            },
            vault: ComputerId(vault as u32),
            call: match yes.call {
                VaultCall::SecretApprove => phone_changes::VaultCall::Secret,
                VaultCall::AccessApprove => phone_changes::VaultCall::Access,
            },
            params: yes.params.clone(),
            requests: yes.requests.clone(),
            all_or_nothing: yes.all_or_nothing,
            answer: yes.answer.clone(),
            tapped: yes.tapped,
            until: yes.until,
        };
        let again = false;
        self.hears(Event::VaultYes { id, again, yes }, now)
    }

    fn does(&mut self, actions: Vec<Action>) -> Vec<Wants> {
        let mut wants = Vec::new();
        for action in actions {
            let write = match action {
                Action::Vault(card, state) => {
                    wants.push(Wants::Tells(VaultNews {
                        computer: NAMES[card.computer.0 as usize].to_owned(),
                        id: card.id,
                        round: card.round,
                        stage: stage(state),
                    }));
                    continue;
                }
                Action::Reply(reply) => {
                    let end = match reply.end {
                        End::Done(Done::Kept) => Handed::Kept,
                        End::NotSent | End::Restoring | End::TakenBack | End::Refused(_) => {
                            Handed::NotSent
                        }
                        End::MaybeArrived { .. } => Handed::NotKnown,
                        End::Done(other) => panic!("{other:?}"),
                    };
                    let number = self.commands.remove(&reply.id).expect("it was given");
                    wants.push(Wants::Hands(number, end));
                    continue;
                }
                Action::Send {
                    change,
                    computer,
                    call,
                    ..
                } => {
                    if call.service == "claustrum" {
                        assert!(
                            self.lines.values().any(|line| {
                                line.vault == computer
                                    && serde_json::from_str::<Value>(&line.content)
                                        .is_ok_and(|content| content["params"] == call.params)
                            }),
                            "a vault answer left before its exact bytes were stored"
                        );
                    }
                    wants.push(Wants::Sends(change, computer.0 as usize, call));
                    continue;
                }
                Action::Register(computer) => {
                    wants.push(Wants::Registers(computer.0 as usize));
                    continue;
                }
                Action::StoreVault(id, line) => Write::Line(id, line),
                Action::DeleteVault(card) => Write::Gone(card),
                Action::StoreOwed(computer, line) => Write::Owed(computer, line),
                Action::DeleteOwed { computer, key, .. } => Write::NotOwed(computer, key),
                other => panic!("the page asks for nothing like {other:?}"),
            };
            self.writes.push(write);
            wants.push(Wants::Writes);
        }
        wants
    }

    /// The storage does the next thing, or says that it's full.
    pub fn writes(&mut self, is_full: bool, now: Now) -> Vec<Wants> {
        if self.writes.is_empty() {
            return Vec::new();
        }
        let event = match self.writes.remove(0) {
            Write::Line(id, _) if is_full => Event::VaultNotStored(id, StorageTrouble::Full),
            Write::Line(id, line) => {
                self.lines.insert(line.card.clone(), line);
                Event::VaultStored(id)
            }
            Write::Gone(card) => {
                self.lines.remove(&card);
                Event::VaultDeleted(card)
            }
            Write::Owed(computer, line) => {
                self.owed.insert((computer, line.key.clone()), line);
                return Vec::new();
            }
            Write::NotOwed(computer, key) => {
                self.owed.remove(&(computer, key));
                return Vec::new();
            }
        };
        self.hears(event, now)
    }
}

pub fn place_of(computer: &str) -> usize {
    (NAMES.iter().position(|name| *name == computer)).expect("one of the two")
}

/// The chain's words in those of the page. The core will have the same table.
fn stage(state: VaultState) -> VaultStage {
    let codes = |all: Vec<phone_changes::NotGranted>| {
        let one = |it: phone_changes::NotGranted| LeftOut {
            request: it.request,
            code: it.code,
        };
        all.into_iter().map(one).collect()
    };
    match state {
        VaultState::Asking => VaultStage::Asking,
        VaultState::Unsure => VaultStage::Unsure,
        VaultState::Telling => VaultStage::Telling,
        VaultState::Over(end) => match end {
            VaultEnd::Allowed { left_out, heard } => VaultStage::Allowed {
                left_out: codes(left_out),
                heard,
            },
            VaultEnd::NotAllowed { granted, refused } => VaultStage::NotAllowed {
                granted,
                refused: codes(refused),
            },
            VaultEnd::Refused(code) => VaultStage::Refused(code),
            VaultEnd::MayBeAllowed { .. } => VaultStage::MayBeAllowed,
            VaultEnd::NeedsAnotherYes => VaultStage::NeedsAnotherYes,
            VaultEnd::TooLate => VaultStage::TooLate,
        },
    }
}

/// The body of an answer, or the refusal in place of one.
pub fn ran(reply: &Value) -> Outcome {
    let body = json!({ "result": reply });
    Outcome::Ran(Answer::Body(body.to_string().into_bytes()))
}

/// Codes with which a vault refuses one request.
pub const REFUSES: [&str; 2] = ["credential_replaced", "grant_conflict"];
/// Codes with which it refuses every call.
pub const TROUBLES: [(&str, &str); 3] = [
    ("phone_access_off", "permanent"),
    ("store_error", "transient"),
    ("pairing_unavailable", "transient"),
];

/// Whether another yes to the same card doesn't help after this refusal, so that the page is right to offer none.
pub fn is_for_good(code: &VaultCode) -> bool {
    !matches!(
        code,
        VaultCode::ApprovalInvalid
            | VaultCode::AlreadyDecided
            | VaultCode::Expired
            | VaultCode::StatementChanged
    )
}
