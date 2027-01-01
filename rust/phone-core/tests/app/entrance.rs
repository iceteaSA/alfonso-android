//! What the toy driver does about signing in, joining the account, pairing and signing out: the account's service, the person at the
//! computer, and the driver's own part of it, in memory and in simulated time.
//!
//! What a phone knows of its account and its computers lies in the real store, as with the real driver. So a phone whose app has
//! ended finds what it would find.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use cortexkit_fed_client::proof::PairingProofOutcome;
use phone_core::phone_join::{
    Account, Action, Answer as Page, CodeDigest, CodeRead, Event, JoinFailure, PairedAlready,
    PairingId, PairingResult, Pending, Progress, Refusal, Request, Route, Secret,
};
use phone_core::{
    LeavePreparationFailure, Leaving, LinkId, Membership, Millis, Order, ProofAnswer, ProofNumber,
    Report,
};
use phone_store::{KeyState, LibraryStore, OpenKey, Opening, Standing, computer_key, public_key};
use serde_json::{Value, json};

use crate::screens::turned;
use crate::support::SECOND;
use crate::truth::{At, key_of, name_of};
use crate::world::{Happening, World, paired};

/// The code in every mail.
pub const MAILED: &str = "04711234";
/// What the browser and the passkey bring back.
const CODE: &str = "code-Cc2code-Cc2code-Cc2code-Cc2code-Cc2cod";
/// A token for "an-account", as far as anybody here looks at it.
const TOKEN: &str = "eyJhbGciOiJFZERTQSJ9.eyJhY2NvdW50X2lkIjoiYW4tYWNjb3VudCJ9.signature";
/// The library waits so long for a new key at a pairing.
const KEY: Millis = 15 * SECOND;
/// And so long for a signature in a new session.
const SIGNATURE: Millis = 2 * SECOND;

/// The words that the person types on the computer.
pub fn four_words() -> [String; 4] {
    ["river", "candle", "orbit", "maple"].map(str::to_owned)
}

/// What the driver's part of the world has under way.
pub struct Entrance {
    /// Nobody reaches the account's service for requests.
    pub is_away: bool,
    /// The phone is connected to the account's service at the end of a pairing.
    pub has_internet: bool,
    pub needs_approval: bool,
    pub is_approved: bool,
    /// The phone is approved, but the answer it needs to join can't be used.
    pub approval_unusable: bool,
    /// The service took an approved phone off before the phone could finish joining.
    removed_while_joining: bool,
    /// What the service says when the phone wants to leave.
    pub leaves: Leaving,
    /// `None` lets the test deliver the preparation reply itself.
    pub leave_preparation: Option<Result<bool, LeavePreparationFailure>>,
    leave_review: Option<u64>,
    /// The phone's request to join, by its time of day. The library keeps it across an end of the app.
    waits_since: Option<Millis>,
    handles: u32,
    codes: u8,
    pairing: Option<Pairing>,
    proofs: u64,
    /// The sessions that wait for a signature.
    signing: BTreeMap<ProofNumber, LinkId>,
    /// The computers that have a proof of this phone, and whether they trust it.
    pub proven: BTreeMap<At, bool>,
    /// The next session with each of these computers begins without the signature, whatever Android says.
    pub loses_signatures: BTreeMap<At, u32>,
    /// Every order about it, for a look at their order.
    pub orders: Vec<Order>,
}

struct Pairing {
    id: PairingId,
    at: At,
    /// It was paired before.
    is_known: bool,
    proof: Option<(ProofNumber, [u8; 32])>,
    has_chain: bool,
    has_words: bool,
    is_asked: bool,
}

/// What happens in a pairing by itself.
#[derive(Clone, Copy)]
pub enum Step {
    Connects(PairingId),
    Answers(PairingId),
    /// Nobody waits for the key any longer.
    GoesOnWithoutKey(PairingId),
    Words(PairingId),
    GoesOnWithoutSignature(ProofNumber),
}

impl Default for Entrance {
    fn default() -> Self {
        Self {
            is_away: false,
            has_internet: true,
            needs_approval: false,
            is_approved: false,
            approval_unusable: false,
            removed_while_joining: false,
            leaves: Leaving::Gone,
            leave_preparation: Some(Ok(false)),
            leave_review: None,
            waits_since: None,
            handles: 0,
            codes: 0,
            pairing: None,
            proofs: 0,
            signing: BTreeMap::new(),
            proven: BTreeMap::new(),
            loses_signatures: BTreeMap::new(),
            orders: Vec::new(),
        }
    }
}

/// Opens the files as an app does whose key Android has wrapped as [`turned`] says, and changes something.
pub fn with_store(folder: &Path, change: impl FnOnce(&LibraryStore)) {
    let opening = Opening {
        folder,
        app_version: "1.0",
        fresh_cache: false,
    };
    let sent = phone_store::open(opening).expect("the files are free").sent;
    unlock(&sent);
    change(&library(sent));
}

/// The names under which something is kept sealed there, each with its key.
pub fn sealed(folder: &Path) -> Vec<(String, String)> {
    let opening = Opening {
        folder,
        app_version: "1.0",
        fresh_cache: false,
    };
    let sent = phone_store::open(opening).expect("the files are free").sent;
    unlock(&sent);
    let all = sent.sealed_for_features().expect("it can be read");
    all.into_iter().map(|its| (its.feature, its.key)).collect()
}

pub fn unlock(sent: &phone_store::Sent) {
    match sent.key_state() {
        KeyState::None => {
            let key = sent.new_key().expect("random numbers");
            let wrapped = turned(key.bytes());
            sent.keep_key(key, &wrapped).expect("it can be written");
        }
        KeyState::Wrapped(wrapped) => {
            let key = OpenKey::from_unwrapped(turned(&wrapped)).expect("a key");
            sent.unlock(key).expect("the right one");
        }
        KeyState::Open => {}
    }
}

pub fn library(sent: phone_store::Sent) -> LibraryStore {
    LibraryStore::new(Arc::new(sent), Arc::new(|| crate::support::START))
}

/// The phone has belonged to the account for long, and is paired like this.
pub fn is_member(folder: &Path, membership: &Membership) {
    with_store(folder, |store| {
        store.pretend(membership).expect("it can be written");
    });
}

/// The first word of a driver for such a phone.
pub fn joined() -> Report {
    let has_computers = true;
    Report::Standing(Account::Joined { has_computers })
}

fn at_of(code: &str) -> Option<At> {
    code.strip_prefix("ckpair:toy:")?
        .split(':')
        .next()?
        .parse()
        .ok()
}

fn digest_of(code: &str) -> CodeDigest {
    let number = code.rsplit(':').next().and_then(|its| its.parse().ok());
    CodeDigest([number.unwrap_or_default(); 32])
}

/// By which name computers know the phone, and its own connection key.
pub fn names_of_the_phone(folder: &Path) -> (String, String) {
    let mut names = Default::default();
    with_store(folder, |store| {
        let name = store.own_fingerprint().expect("it can be read");
        let id = store.own_device_id().expect("it can be read");
        names = (name.unwrap_or_default(), id.unwrap_or_default());
    });
    names
}

impl World {
    /// The store says what `membership` says, for the next core.
    pub fn prepare(&mut self) {
        if self.prepared != self.membership {
            let (folder, membership) = (self.folder.clone(), self.membership.clone());
            with_store(folder.path(), |store| {
                store.pretend(&membership).expect("it can be written");
                self.is_called(store);
            });
            self.prepared = self.membership.clone();
        }
    }

    /// The computers know the phone by its own key.
    fn is_called(&mut self, store: &LibraryStore) {
        let name = store.own_fingerprint().expect("it can be read");
        self.truth.asked.own_device = name.unwrap_or_default();
        let id = store.own_device_id().expect("it can be read");
        self.truth.guards.own_id = id.unwrap_or_default();
    }

    /// The text of a code that this computer shows now. Each is another one.
    pub fn shows_code(&mut self, at: At) -> String {
        self.entrance.codes += 1;
        format!("ckpair:toy:{at}:{}", self.entrance.codes)
    }

    /// The person types these words on the computer.
    pub fn types(&mut self, words: &[String; 4]) {
        assert_eq!(*words, four_words());
        let Some(pairing) = self.entrance.pairing.as_mut().filter(|its| its.has_words) else {
            return;
        };
        let (id, at) = (pairing.id, pairing.at);
        if pairing.is_known {
            // The phone proves itself once more, and nobody is asked.
            self.settles_the_key(PairingProofOutcome::Accepted);
            self.entrance.pairing = None;
            self.is_proven(at);
            return self.tell_soon(Event::PairingEnded(id, PairingResult::Proved));
        }
        pairing.is_asked = true;
        self.tell_soon(Event::Pairing(id, Progress::Granted));
    }

    fn is_proven(&mut self, at: At) {
        self.entrance.proven.insert(at, true);
    }

    /// Another device approves the phone.
    pub fn approves(&mut self) {
        self.entrance.is_approved = true;
    }

    /// How the phone stands, when a driver begins.
    pub fn stands(&self, library: &LibraryStore) -> Account {
        let (membership, _) = library.members().expect("it can be read");
        match self.entrance.waits_since {
            _ if membership.signed_in => Account::Joined {
                has_computers: !membership.computers.is_empty(),
            },
            Some(since) => Account::Waiting {
                code: "ABCD-EFGH".into(),
                since,
            },
            None => Account::None,
        }
    }

    /// The driver is gone, and what it had under way with it.
    pub fn entrance_closes(&mut self) {
        self.entrance.pairing = None;
        self.entrance.signing.clear();
        self.entrance.leave_review = None;
    }

    pub fn entrance_starts_over(&mut self) {
        self.entrance.waits_since = None;
        self.entrance.removed_while_joining = false;
        self.entrance.is_approved = false;
    }

    fn tell_soon(&mut self, event: Event) {
        let report = Report::Joining(event);
        self.put(self.now() + self.delay, Happening::AtPhoneAnyway(report));
    }

    /// Tells it at once, before whatever is told later.
    fn tell(&mut self, report: Report) {
        self.report(report);
    }

    pub fn entrance_takes(&mut self, order: Order) {
        self.entrance.orders.push(order.clone());
        match order {
            Order::Joining(action) => self.does_action(action),
            Order::Proof { proof, answer } => self.has_proof(proof, answer),
            Order::PrepareLeave(review) => {
                let result = self.entrance.leave_preparation.clone();
                self.entrance.leave_review =
                    result.as_ref().is_none_or(Result::is_ok).then_some(review);
                if let Some(result) = result {
                    self.tell(Report::LeavePrepared(review, result));
                }
            }
            Order::ForgetLeave(review) => {
                self.entrance
                    .leave_review
                    .take_if(|number| *number == review);
            }
            Order::ConfirmLeave(review) => {
                let ready = self
                    .entrance
                    .leave_review
                    .take_if(|number| *number == review)
                    .is_some();
                let end = if ready {
                    self.entrance.leaves.clone()
                } else {
                    Leaving::Stale
                };
                if end == Leaving::Gone && self.entrance.waits_since.is_some() {
                    // This is the service's state. The saved request stays until the phone hears the answer or asks again.
                    self.entrance.removed_while_joining = true;
                }
                self.put(
                    self.now() + 2 * self.delay,
                    Happening::AtPhoneAnyway(Report::Left(review, end)),
                );
            }
            Order::MembersChanged => self.reads_the_members(),
            // Whoever asks for the signature looks at the orders, and so does whoever changes the name.
            Order::SignLeaving(..) | Order::Named(_) => {}
            other => unreachable!("{other:?}"),
        }
    }

    /// The driver has read the store again, and tells what is new.
    fn reads_the_members(&mut self) {
        let Some(library) = self.net.library() else {
            return;
        };
        let (membership, _) = library.members().expect("it can be read");
        if membership != self.membership {
            self.membership = membership.clone();
            self.prepared = membership.clone();
            self.owes_only_the_paired();
            self.tell(Report::Membership(membership));
        }
        self.tells_of_old_keys(&library);
    }

    fn tells_of_old_keys(&mut self, library: &LibraryStore) {
        let keys = library.proof_keys().expect("they can be read");
        if keys.iter().any(|key| key.standing == Standing::ToDelete) {
            self.tell(Report::ProofKeysAreOver);
        }
    }

    fn does_action(&mut self, action: Action) {
        let membership = self.membership.clone();
        match action {
            Action::Send(request) => {
                let event = match self.serves(&request) {
                    Some(body) => Event::Answered(
                        request.number,
                        Page {
                            status: 200,
                            retry_after: None,
                            clock_ahead: Some(0),
                            body: Secret::new(body.to_string()),
                        },
                    ),
                    None => Event::NotAnswered(request.number),
                };
                self.tell_soon(event);
            }
            Action::Join {
                join, account_id, ..
            } => {
                assert_eq!(account_id, "an-account");
                if self.entrance.is_away {
                    let failure = JoinFailure::NoConnection;
                    return self.tell_soon(Event::NotJoined(join, failure));
                }
                self.asks_to_join(join, 0);
            }
            Action::AskAgain { join, errors } => {
                if self.entrance.is_away {
                    let failure = JoinFailure::NoConnection;
                    return self.tell_soon(Event::NotJoined(join, failure));
                }
                if self.entrance.removed_while_joining
                    || self.entrance.waits_since.is_none() && !membership.signed_in
                {
                    self.entrance.waits_since = None;
                    let failure = JoinFailure::Refused(Refusal::RequestNotFound);
                    return self.tell_soon(Event::NotJoined(join, failure));
                }
                self.asks_to_join(join, errors);
            }
            Action::Withdraw(join) => {
                if self.entrance.removed_while_joining {
                    self.entrance.waits_since = None;
                    self.entrance.removed_while_joining = false;
                    let failure = JoinFailure::Refused(Refusal::RequestNotFound);
                    return self.tell_soon(Event::NotJoined(join, failure));
                }
                if self.entrance.is_approved && self.entrance.approval_unusable {
                    return self.tell_soon(Event::NotJoined(join, JoinFailure::AlreadyIn));
                }
                self.entrance.waits_since = None;
                self.tell_soon(Event::Withdrawn(join));
            }
            Action::LookAt(look, code) => {
                let read = self.reads(code.expose());
                self.tell_soon(Event::CodeRead(look, read));
            }
            Action::Pair { pairing, code } => {
                assert!(self.entrance.pairing.is_none(), "two pairings at a time");
                let at = at_of(code.expose()).expect("it was looked at");
                self.entrance.pairing = Some(Pairing {
                    id: pairing,
                    at,
                    is_known: self.is_paired(at),
                    proof: None,
                    has_chain: false,
                    has_words: false,
                    is_asked: false,
                });
                let begins = Happening::Pairing(Step::Connects(pairing));
                self.put(self.now() + self.delay, begins);
            }
            Action::CancelPairing(pairing) => {
                if self
                    .entrance
                    .pairing
                    .as_ref()
                    .is_some_and(|its| its.id == pairing)
                {
                    self.settles_the_key(PairingProofOutcome::NotUsed);
                    self.entrance.pairing = None;
                }
            }
            Action::AnswerPairing(pairing, yes) => {
                let asked = self.entrance.pairing.as_ref();
                let Some(at) = asked.filter(|its| its.id == pairing && its.is_asked) else {
                    return;
                };
                let at = at.at;
                let outcome = if yes {
                    PairingProofOutcome::Accepted
                } else {
                    PairingProofOutcome::NotUsed
                };
                let has_chain = self.settles_the_key(outcome);
                self.entrance.pairing = None;
                if yes {
                    if has_chain {
                        self.is_proven(at);
                    }
                    let mut now = self.membership.clone();
                    now.computers.push(paired(at));
                    self.has_members(now);
                }
                let result = if yes {
                    PairingResult::Paired
                } else {
                    PairingResult::NotConfirmed
                };
                self.tell_soon(Event::PairingEnded(pairing, result));
            }
            Action::Confirm { pairing, computer } => {
                self.tell(Report::PairingWith(pairing, computer));
            }
            // This world doesn't play them. A test that is about one of these finds it among the orders and reports its end itself.
            Action::LookAgain(..)
            | Action::ListenForOffers(_)
            | Action::AnswerOffer(..)
            | Action::DropOffer(_) => {}
            other => panic!("{other:?} isn't the driver's"),
        }
    }

    /// Writes who belongs to the phone now, and tells it.
    fn has_members(&mut self, membership: Membership) {
        let library = self.net.library().expect("there is a driver");
        library.pretend(&membership).expect("it can be written");
        self.is_called(&library);
        self.reports_the_members(&library);
        self.tells_of_old_keys(&library);
    }

    fn asks_to_join(&mut self, join: phone_core::phone_join::JoinId, errors: u32) {
        let must_wait = self.entrance.needs_approval && !self.entrance.is_approved;
        if must_wait {
            let real = self.real();
            let since = *self.entrance.waits_since.get_or_insert(real);
            let pending = Pending {
                code: "ABCD-EFGH".into(),
                since,
                retry_after_s: 15,
                errors,
            };
            return self.tell_soon(Event::Pending(join, pending));
        }
        if self.entrance.is_approved && self.entrance.approval_unusable {
            return self.tell_soon(Event::NotJoined(join, JoinFailure::Broken));
        }
        self.entrance.waits_since = None;
        if !self.membership.signed_in {
            let membership = Membership {
                signed_in: true,
                ..Membership::default()
            };
            self.has_members(membership);
        }
        self.tell_soon(Event::Joined(join));
    }

    /// The account's service answers a request.
    pub fn serves(&mut self, request: &Request) -> Option<Value> {
        if self.entrance.is_away {
            return None;
        }
        let body: Value = serde_json::from_str(request.body.expose()).expect("it's JSON");
        let complete = json!({"status": "complete", "account_jwt": TOKEN, "signin_context": "c"});
        self.entrance.handles += 1;
        let handle = format!("{:0>43}", self.entrance.handles);
        Some(match request.route {
            Route::EmailStart => json!({"status": "sent", "login_handle": handle}),
            Route::PasskeyStart => json!({"login_handle": handle, "options": {"challenge": "x"}}),
            Route::GoogleStart => json!({"login_handle": handle, "nonce": "nonce"}),
            Route::GitHubStart | Route::AppleStart => json!({
                "login_handle": handle,
                "authorize_url": format!("https://provider.example/authorize?state={handle}"),
            }),
            Route::PasskeyCallback => json!({"status": "code_ready", "code": CODE}),
            Route::GoogleComplete => complete,
            Route::Verify if [MAILED, CODE].map(Value::from).contains(&body["code"]) => complete,
            Route::Verify => json!({"status": "invalid"}),
        })
    }

    fn reads(&self, code: &str) -> CodeRead {
        let Some(at) = at_of(code) else {
            return CodeRead::NotAPairingCode;
        };
        let digest = digest_of(code);
        let library = self.net.library().expect("there is a driver");
        CodeRead::Code {
            digest,
            used: library.is_code_used(&digest.0).expect("it can be read"),
            paired: if self.is_paired(at) {
                PairedAlready::SameComputer
            } else {
                PairedAlready::No
            },
        }
    }

    // A pairing

    pub fn pairing_goes_on(&mut self, step: Step) {
        let id = match step {
            Step::Connects(id)
            | Step::Answers(id)
            | Step::GoesOnWithoutKey(id)
            | Step::Words(id) => id,
            Step::GoesOnWithoutSignature(proof) => {
                if let Some(link) = self.entrance.signing.remove(&proof) {
                    self.session_begins(link, false);
                }
                return;
            }
        };
        let place = self.entrance.pairing.as_ref().map(|its| its.at);
        let is_there = place.is_some_and(|at| self.reaches(at));
        let Some(pairing) = self.entrance.pairing.as_mut().filter(|its| its.id == id) else {
            return;
        };
        let at = pairing.at;
        let event = |progress| Report::Joining(Event::Pairing(id, progress));
        match step {
            Step::Connects(_) => {
                self.tell(Report::PairingWith(id, key_of(at).into()));
                self.tell(event(Progress::Connecting { name: name_of(at) }));
                let answers = Happening::Pairing(Step::Answers(id));
                self.put(self.now() + 3 * self.delay, answers);
            }
            Step::Answers(_) if !is_there => {
                self.entrance.pairing = None;
                let nobody = PairingResult::NoNetworkPath {
                    local_network_allowed: true,
                    account_reached: self.entrance.has_internet,
                };
                self.tell(Report::Joining(Event::PairingEnded(id, nobody)));
            }
            Step::Answers(_) => {
                self.entrance.proofs += 1;
                let proof = ProofNumber(self.entrance.proofs);
                let mut challenge = [7; 32];
                challenge[..8].copy_from_slice(&self.entrance.proofs.to_le_bytes());
                pairing.proof = Some((proof, challenge));
                let library = self.net.library().expect("there is a driver");
                let computer = public_key(&key_of(at).into()).expect("a key");
                let key = library.offer_proof_key(computer, &challenge);
                self.tell(event(Progress::GettingReady));
                self.tell(Report::NewProofKeyWanted {
                    proof,
                    key: key.expect("it can be written"),
                    challenge,
                });
                let late = Happening::Pairing(Step::GoesOnWithoutKey(id));
                self.put(self.now() + KEY, late);
            }
            Step::GoesOnWithoutKey(_) => {
                if !pairing.has_words {
                    self.settles_the_key(PairingProofOutcome::NotUsed);
                    self.pairing_goes_on(Step::Words(id));
                }
            }
            Step::Words(_) if pairing.has_words => {}
            Step::Words(_) => {
                pairing.has_words = true;
                self.tell(event(Progress::Words(four_words())));
            }
            Step::GoesOnWithoutSignature(_) => {}
        }
    }

    /// The end of the key of this pairing. Says whether there was one that the computer has seen.
    fn settles_the_key(&mut self, outcome: PairingProofOutcome) -> bool {
        let Some(pairing) = &mut self.entrance.pairing else {
            return false;
        };
        let Some((_, challenge)) = pairing.proof.take() else {
            return false;
        };
        let has_chain = pairing.has_chain;
        // Without a chain, there is nothing that a computer could have accepted.
        let outcome = if has_chain {
            outcome
        } else {
            PairingProofOutcome::NotUsed
        };
        let library = self.net.library().expect("there is a driver");
        let is_over = library.settle_proof_key(&challenge, outcome);
        if is_over.expect("it can be written") {
            self.tell(Report::ProofKeysAreOver);
        }
        has_chain
    }

    fn has_proof(&mut self, proof: ProofNumber, answer: Option<ProofAnswer>) {
        if let Some(link) = self.entrance.signing.remove(&proof) {
            let is_signed = matches!(answer, Some(ProofAnswer::Signature(_)));
            return self.session_begins(link, is_signed);
        }
        let Some(pairing) = &mut self.entrance.pairing else {
            return;
        };
        if pairing.proof.is_none_or(|(its, _)| its != proof) || pairing.has_words {
            return;
        }
        let id = pairing.id;
        pairing.has_chain = matches!(answer, Some(ProofAnswer::Chain(_)));
        if !pairing.has_chain {
            self.settles_the_key(PairingProofOutcome::NotUsed);
        }
        let words = Happening::Pairing(Step::Words(id));
        self.put(self.now() + self.delay, words);
    }

    /// A new session needs a signature if there is a key for this computer. Says whether it waits for one.
    pub fn wants_a_signature(&mut self, at: At, link: LinkId) -> bool {
        let Some(library) = self.net.library() else {
            return false;
        };
        let computer = public_key(&key_of(at).into()).expect("a key");
        let Some(key) = library.proof_key(computer).expect("it can be read") else {
            return false;
        };
        self.entrance.proofs += 1;
        let proof = ProofNumber(self.entrance.proofs);
        self.entrance.signing.insert(proof, link);
        let challenge = [9; 32];
        self.tell(Report::ProofWanted {
            proof,
            key,
            challenge,
        });
        let late = Happening::Pairing(Step::GoesOnWithoutSignature(proof));
        self.put(self.now() + SIGNATURE, late);
        true
    }

    /// What the computer says about the phone's proof in a session, if the phone was paired in this world.
    pub fn own_proof(&self, at: At, is_signed: bool) -> Option<Vec<u8>> {
        let trusts = self.entrance.proven.get(&at)?;
        let answer = if *trusts {
            json!({"state": "accepted", "session_proven": is_signed})
        } else {
            json!({"state": "refused", "reason": "unlocked", "session_proven": false})
        };
        Some(json!({ "result": answer }).to_string().into_bytes())
    }
}

/// The names of all keys that the store has, with their standing.
pub fn keys_in(folder: &Path) -> Vec<(String, Standing)> {
    let mut keys = Vec::new();
    with_store(folder, |store| {
        let all = store.proof_keys().expect("they can be read");
        keys.extend(all.into_iter().map(|key| (key.name, key.standing)));
    });
    keys
}

/// The key of a computer as the store has it is the one that the pages have.
#[test]
fn an_invented_computer_has_a_real_key() {
    for at in 0..20 {
        let key = key_of(at).into();
        assert_eq!(computer_key(public_key(&key).expect("a key")), key);
    }
}
