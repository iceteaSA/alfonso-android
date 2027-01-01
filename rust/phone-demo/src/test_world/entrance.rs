//! Signing in, pairing and signing out in the world: an account service that takes any address and any code, and computers that
//! accept every phone. What a real service checks isn't checked here, because the pages are what is tried.
//!
//! What the phone has of its account and its computers stands in the real store, as with real computers.

use std::sync::Arc;

use cortexkit_fed_client::proof::PairingProofOutcome;
use phone_core::phone_join::{
    Action, Answer, CodeDigest, CodeRead, ConfirmResult, Event, Looked, PairedAlready, PairingId,
    PairingResult, Progress, Request, Route, Secret,
};
use phone_core::{
    LibraryStore, Membership, Millis, Order, ProofAnswer, ProofNumber, Report, RouteEnd,
};
use phone_store::public_key;
use serde_json::json;
use sha2::{Digest as _, Sha256};

use super::account::AccountService;
use super::leaving::{LeaveScript, Reviews};
use super::removing::{Losses, RemovalScript};
use crate::account::{Account, members, nobody_answers, standing};

/// How long the made-up computer needs for a step of a pairing.
const STEP: Millis = 800;
/// How long the person at the made-up computer needs to type the words. On the phone they have to be readable meanwhile.
const TYPING: Millis = 6_000;
/// The pairing goes on without the phone's key after this time, as with a real computer.
const KEY: Millis = 15_000;

/// The account of the test world, with what is under way in it.
pub(crate) struct Entrance {
    /// `None` while no core has the world.
    library: Option<Arc<LibraryStore>>,
    /// The world is one for a phone without an account: from the start, or because the phone has signed out.
    is_empty: bool,
    account: AccountService,
    handles: u32,
    pairing: Option<Pairing>,
    last_proof: u64,
    reviews: Reviews,
    losses: Losses,
}

struct Pairing {
    id: PairingId,
    computer: usize,
    proof: Option<(ProofNumber, [u8; 32])>,
    next: Next,
}

/// The next thing that happens by itself, and when.
#[derive(Clone, Copy)]
enum Next {
    Connects(Millis),
    Answers(Millis),
    GoesOnWithoutKey(Millis),
    ShowsWords(Millis),
    IsGranted(Millis),
    /// The person has to say whether the computer accepted it.
    Waits,
}

impl Next {
    fn at(self) -> Option<Millis> {
        match self {
            Self::Connects(at)
            | Self::Answers(at)
            | Self::GoesOnWithoutKey(at)
            | Self::ShowsWords(at)
            | Self::IsGranted(at) => Some(at),
            Self::Waits => None,
        }
    }
}

impl Account for Entrance {
    fn begins(&mut self, library: Arc<LibraryStore>, all: &Membership) -> Vec<Report> {
        self.reviews.reset();
        self.library = Some(library);
        let mut reports = Vec::new();
        if !self.is_empty && !self.members().signed_in {
            reports = self.belong_to(all);
        }
        reports.insert(0, standing(&self.members()));
        reports
    }

    fn take(&mut self, order: Order, all: &Membership, now: Millis) -> Vec<Report> {
        let one = match order {
            Order::Devices(action) => self.account.take(action, self.library.as_deref()),
            Order::Deleting(action) => nobody_answers(action),
            // No alert ever comes from here, so any address will do.
            Order::Route(_) => Some(Report::Routed(RouteEnd::Done)),
            Order::Joining(action) => return self.does(action, all, now),
            Order::Proof { proof, answer } => self.has_proof(proof, answer, now),
            Order::MembersChanged => {
                let mut reports = vec![Report::Membership(self.members())];
                reports.extend(self.losses.hears_of_members(all, self.library.as_deref()));
                return reports;
            }
            Order::Removing(order) => {
                return self.losses.take(order, all, self.library.as_deref(), now);
            }
            Order::PrepareLeave(review) => self.reviews.prepare(review, now),
            Order::ForgetLeave(review) => {
                self.reviews.forget(review);
                None
            }
            Order::ConfirmLeave(review) => {
                let (removed, report) = self.reviews.confirm(review, now);
                self.is_empty |= removed;
                report
            }
            _ => None,
        };
        one.into_iter().collect()
    }

    fn run(&mut self, all: &Membership, now: Millis) -> Vec<Report> {
        let mut reports = self.goes_on(all, now);
        reports.extend(self.reviews.run(now));
        reports.extend(self.losses.run(now));
        reports
    }

    fn wake_at(&self) -> Option<Millis> {
        self.pairing
            .as_ref()
            .and_then(|pairing| pairing.next.at())
            .into_iter()
            .chain(self.reviews.wake_at())
            .chain(self.losses.wake_at())
            .min()
    }

    fn is_left(&mut self) {
        self.library = None;
        self.pairing = None;
        self.reviews.reset();
        self.losses.is_left();
    }

    fn has_vaults(&self) -> bool {
        self.losses.is_on()
    }
}

impl Entrance {
    /// `is_empty` for a phone that belongs to no account. The world began at this time of day.
    pub fn new(
        is_empty: bool,
        leave: Vec<LeaveScript>,
        removals: Vec<RemovalScript>,
        began: Millis,
    ) -> Self {
        Self {
            library: None,
            is_empty,
            account: AccountService::default(),
            handles: 0,
            pairing: None,
            last_proof: 0,
            reviews: Reviews::new(leave),
            losses: Losses::new(removals, began),
        }
    }

    fn members(&self) -> Membership {
        members(self.library.as_deref())
    }

    /// Writes who the phone belongs to now.
    fn belong_to(&self, membership: &Membership) -> Vec<Report> {
        let Some(library) = &self.library else {
            return Vec::new();
        };
        match library.pretend(membership) {
            // The store has given each pairing its number.
            Ok(()) => vec![Report::Membership(self.members())],
            // The storage is full. The phone stays as it was.
            Err(_) => Vec::new(),
        }
    }

    /// Does what the core wants, and returns what comes of it. `all` are the computers of the world.
    fn does(&mut self, action: Action, all: &Membership, now: Millis) -> Vec<Report> {
        let one = |event| vec![Report::Joining(event)];
        match action {
            Action::Send(request) => {
                let answer = Answer {
                    status: 200,
                    retry_after: None,
                    clock_ahead: Some(0),
                    body: Secret::new(self.serves(&request)),
                };
                one(Event::Answered(request.number, answer))
            }
            Action::Join { join, .. } | Action::AskAgain { join, .. } => {
                let mut reports = Vec::new();
                if !self.members().signed_in {
                    reports = self.belong_to(&Membership {
                        signed_in: true,
                        ..Membership::default()
                    });
                    if self.members().signed_in {
                        self.reviews.retire();
                    }
                }
                reports.push(Report::Joining(Event::Joined(join)));
                reports.push(Report::Joining(Event::ListThere));
                reports
            }
            Action::Withdraw(join) => one(Event::Withdrawn(join)),
            Action::LookAt(look, code) => {
                // A real code can be used once. Here every text is a code, and the same text a second time is a used one.
                let digest = CodeDigest(Sha256::digest(code.expose()).into());
                let library = self.library.as_ref();
                let used = library.and_then(|library| library.is_code_used(&digest.0).ok());
                let paired = if self.next_computer(all).is_some() {
                    PairedAlready::No
                } else {
                    PairedAlready::SameComputer
                };
                let code = CodeRead::Code {
                    digest,
                    used: used.unwrap_or_default(),
                    paired,
                };
                one(Event::CodeRead(look, code))
            }
            Action::Pair { pairing, .. } => {
                // When all are paired, it's the first one that proves the phone once more.
                let computer = self.next_computer(all).unwrap_or_default();
                self.pairing = Some(Pairing {
                    id: pairing,
                    computer,
                    proof: None,
                    next: Next::Connects(now + STEP),
                });
                Vec::new()
            }
            Action::CancelPairing(id) => {
                let pairing = self.pairing.take_if(|pairing| pairing.id == id);
                let over = pairing.and_then(|its| self.settles(&its, PairingProofOutcome::NotUsed));
                over.into_iter().collect()
            }
            Action::AnswerPairing(id, yes) => {
                let Some(pairing) = self.pairing.take_if(|pairing| pairing.id == id) else {
                    return Vec::new();
                };
                let (mut reports, result) = if yes {
                    let has_chain = pairing.proof.is_some();
                    let mut membership = self.members();
                    let new = all.computers[pairing.computer].clone();
                    self.losses.is_back(&new.key);
                    if membership.computers.iter().all(|its| its.key != new.key) {
                        membership.computers.push(new);
                    }
                    let mut reports = self.belong_to(&membership);
                    if has_chain {
                        reports.extend(self.settles(&pairing, PairingProofOutcome::Accepted));
                    }
                    (reports, PairingResult::Paired)
                } else {
                    let over = self.settles(&pairing, PairingProofOutcome::NotUsed);
                    (over.into_iter().collect(), PairingResult::NotConfirmed)
                };
                reports.push(Report::Joining(Event::PairingEnded(id, result)));
                reports
            }
            // The computers of this world don't add a phone to one another.
            Action::Confirm { pairing, .. } => {
                one(Event::ConfirmingEnded(pairing, ConfirmResult::NoConnection))
            }
            Action::LookAgain(pairing, _) => one(Event::LookedAgain(pairing, Looked::NothingLeft)),
            // The work loop does all others itself, with the store or with Android, and never sends them to a driver.
            _ => Vec::new(),
        }
    }

    /// The first computer of the world that isn't paired.
    fn next_computer(&self, all: &Membership) -> Option<usize> {
        let mine = self.members();
        let is_paired = |key| mine.computers.iter().any(|its| its.key == key);
        (all.computers.iter()).position(|computer| !is_paired(computer.key.clone()))
    }

    /// The account service answers a request. Every code is the right one.
    fn serves(&mut self, request: &Request) -> String {
        self.handles += 1;
        let handle = format!("{:0>43}", self.handles);
        let complete = json!({
            "status": "complete",
            // What it says about the account is {"account_id":"an-account"}. Nobody here checks the signature.
            "account_jwt": "eyJhbGciOiJFZERTQSJ9.eyJhY2NvdW50X2lkIjoiYW4tYWNjb3VudCJ9.signature",
            "signin_context": "demo",
        });
        let code = "demo-code-demo-code-demo-code-demo-code-dem";
        match request.route {
            Route::EmailStart => json!({"status": "sent", "login_handle": handle}),
            Route::PasskeyStart => json!({"login_handle": handle, "options": {"challenge": "demo"}}),
            Route::GoogleStart => json!({"login_handle": handle, "nonce": "demo"}),
            // The page of GitHub or Apple is left out: this is the address that it would send the person back to.
            Route::GitHubStart | Route::AppleStart => json!({
                "login_handle": handle,
                "authorize_url":
                    format!("https://account.cortexkit.io/v1/login/app-return?code={code}&login_handle={handle}"),
            }),
            Route::PasskeyCallback => json!({"status": "code_ready", "code": code}),
            Route::GoogleComplete | Route::Verify => complete,
        }
        .to_string()
    }

    /// The pairing goes on as far as the time says.
    fn goes_on(&mut self, all: &Membership, now: Millis) -> Vec<Report> {
        let mut reports = Vec::new();
        while let Some(pairing) = &mut self.pairing
            && let Some(at) = pairing.next.at()
            && at <= now
        {
            let id = pairing.id;
            let computer = &all.computers[pairing.computer];
            let mut goes_on =
                |progress| reports.push(Report::Joining(Event::Pairing(id, progress)));
            match pairing.next {
                Next::Connects(_) => {
                    let name = computer.name.clone();
                    goes_on(Progress::Connecting { name });
                    let which = Report::PairingWith(id, computer.key.clone());
                    reports.insert(reports.len() - 1, which);
                    pairing.next = Next::Answers(at + STEP);
                }
                Next::Answers(_) => {
                    goes_on(Progress::GettingReady);
                    self.last_proof += 1;
                    let mut challenge = [7; 32];
                    challenge[..8].copy_from_slice(&self.last_proof.to_le_bytes());
                    let proof = ProofNumber(self.last_proof);
                    let key = self.library.as_ref().and_then(|library| {
                        let computer = public_key(&computer.key).ok()?;
                        library.offer_proof_key(computer, &challenge).ok()
                    });
                    pairing.next = Next::GoesOnWithoutKey(at + KEY);
                    if let Some(key) = key {
                        pairing.proof = Some((proof, challenge));
                        reports.push(Report::NewProofKeyWanted {
                            proof,
                            key,
                            challenge,
                        });
                    } else {
                        pairing.next = Next::ShowsWords(at);
                    }
                }
                Next::GoesOnWithoutKey(_) | Next::ShowsWords(_) => {
                    let words = ["river", "candle", "orbit", "maple"];
                    goes_on(Progress::Words(words.map(str::to_owned)));
                    pairing.next = Next::IsGranted(at + TYPING);
                }
                Next::IsGranted(_) => {
                    goes_on(Progress::Granted);
                    pairing.next = Next::Waits;
                }
                Next::Waits => break,
            }
        }
        reports
    }

    /// What becomes of the key that Android has made for a pairing.
    fn settles(&self, pairing: &Pairing, outcome: PairingProofOutcome) -> Option<Report> {
        let (_, challenge) = pairing.proof?;
        let is_over = self.library.as_ref()?.settle_proof_key(&challenge, outcome);
        is_over.ok()?.then_some(Report::ProofKeysAreOver)
    }

    /// Android has made the key, or couldn't.
    fn has_proof(
        &mut self,
        proof: ProofNumber,
        answer: Option<ProofAnswer>,
        now: Millis,
    ) -> Option<Report> {
        let mut pairing = self.pairing.take()?;
        let mut over = None;
        if let (Some((its, _)), Next::GoesOnWithoutKey(_)) = (pairing.proof, pairing.next)
            && its == proof
        {
            if !matches!(answer, Some(ProofAnswer::Chain(_))) {
                over = self.settles(&pairing, PairingProofOutcome::NotUsed);
                pairing.proof = None;
            }
            pairing.next = Next::ShowsWords(now);
        }
        self.pairing = Some(pairing);
        over
    }
}
