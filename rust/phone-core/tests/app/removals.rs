//! The account's service and the driver's part of it, as far as they are about removing another computer, and what the vaults know of
//! one that goes. The real driver is tested in `phone-net`, and what a person may do in `phone-devices`.
//!
//! **What always holds is looked at here, at each order:** one decision at a time, a signature only for a question that is still open,
//! and not a word to the computer that goes.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use phone_core::phone_devices::account_removal::{
    Account, CheckedConfirmation, CheckedPreview, CheckedTarget, ConfirmGate, Correlation,
    DecisionEnd, DecisionResult, DeviceRecordOffer, DriverHandle, DriverRequest, GateAnswer,
    GateRequest, HandleSlot, PrepareEnd, PrepareResult, RegistrationRevision, ReviewedTarget,
};
use phone_core::phone_devices::{
    Event as DevicesEvent, Private, RosterDevice, RosterIdentity, RosterPlatform,
};
use phone_core::remove_computer::{Decision, Entry, Preview, Refusal, Roster};
use phone_core::{
    AccountComputer, Announced, Call, RemovalFacts, RemovingOrder, RemovingReport, Report, Said,
    SessionId, phone_feature::Offers,
};
use phone_wire::services::{CLAUSTRUM, SECRET_COPIES};
use serde_json::{Value, json};

use crate::computer::{bytes, params};
use crate::truth::{At, key_of, name_of};
use crate::world::{Happening, World};

/// What becomes of a decision at the service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// It counts, and the answer arrives.
    Counts,
    /// It counts, and nobody hears it.
    CountsUnheard,
    /// Nothing has arrived there, and nobody knows it.
    GetsLost,
    Refuses(Refusal),
    /// The service doesn't know this any more.
    IsWithdrawn,
}

/// What a challenge leads to, instead of a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Challenge {
    NoAnswer,
    Refused(Refusal),
    IsWithdrawn,
}

/// What the vault of one computer says.
#[derive(Clone)]
pub struct VaultSays {
    /// To `secret.home`. Without it, it never answers.
    pub home: Option<Value>,
    pub check: Value,
    pub names: Value,
}

enum Material {
    Prepared(ReviewedTarget),
    Retry(ReviewedTarget, CheckedConfirmation),
}

struct Waiting {
    of: Correlation,
    target: ReviewedTarget,
    at: Stage,
}

#[derive(PartialEq)]
enum Stage {
    Gate(ConfirmGate),
    Signature,
}

#[derive(Default)]
struct Driver {
    started: Option<(RegistrationRevision, Account)>,
    held: HashMap<DriverHandle, (Correlation, Material)>,
    waiting: Option<Waiting>,
    told: Option<Vec<RosterDevice>>,
}

pub struct Removals {
    /// A core that is opened from now on can remove computers.
    pub is_on: bool,
    /// What the service says when it's asked whether it offers this.
    pub offer: DeviceRecordOffer,
    /// A removal takes all entries of a computer.
    pub is_whole: bool,
    pub last_approver: bool,
    /// Those that are in the account, each with the number of its enrollment.
    pub listed: BTreeMap<At, u32>,
    /// More entries: apps that take no phones.
    pub apps: Vec<RosterDevice>,
    /// What comes of the next challenges and decisions. Afterwards everything is well.
    pub challenges: VecDeque<Challenge>,
    pub verdicts: VecDeque<Verdict>,
    /// Every order, for a test about their order.
    pub orders: Vec<RemovingOrder>,
    /// What the service has removed, each by its key.
    pub removed: Vec<String>,
    /// How many signatures have reached the service.
    pub signed: usize,
    pub offers_read: usize,
    pub vaults: BTreeMap<At, VaultSays>,
    /// What the vaults were asked, each with its computer.
    pub asked: Vec<(At, &'static str, Value)>,
    /// The computers that somebody has lost. Nobody may talk to one about it.
    pub lost: BTreeSet<At>,
    /// The number of the pairing that was there when the person signed the removal.
    pub signed_for: BTreeMap<At, Option<i64>>,
    driver: Driver,
    /// What ended with an earlier registration or driver.
    dropped: BTreeSet<u64>,
    last_handle: u64,
}

impl Default for Removals {
    fn default() -> Self {
        Self {
            is_on: false,
            offer: DeviceRecordOffer::Advertised,
            is_whole: true,
            last_approver: false,
            listed: BTreeMap::new(),
            apps: Vec::new(),
            challenges: VecDeque::new(),
            verdicts: VecDeque::new(),
            orders: Vec::new(),
            removed: Vec::new(),
            signed: 0,
            offers_read: 0,
            vaults: BTreeMap::new(),
            asked: Vec::new(),
            lost: BTreeSet::new(),
            signed_for: BTreeMap::new(),
            driver: Driver::default(),
            dropped: BTreeSet::new(),
            last_handle: 0,
        }
    }
}

pub fn row(id: &str, name: &str, enrollment: &str, serves: bool) -> RosterDevice {
    // Any key that is this one's own.
    let ed25519: String = id.chars().rev().collect();
    RosterDevice::new(
        RosterIdentity::new(id, &ed25519, enrollment).expect("it's a good one"),
        name,
        RosterPlatform::from_registry("linux"),
        "1800000000000",
        serves,
    )
    .expect("it's a good one")
}

impl Removals {
    fn rows(&self) -> Vec<RosterDevice> {
        let computers = self.listed.iter();
        let computers = computers.map(|(at, times)| {
            row(
                &key_of(*at),
                &name_of(*at),
                &format!("{at} for the {times}. time"),
                true,
            )
        });
        computers.chain(self.apps.iter().cloned()).collect()
    }

    fn holds(&mut self, of: Correlation, material: Material) -> DriverHandle {
        self.last_handle += 1;
        let handle = DriverHandle::new(self.last_handle);
        self.driver.held.insert(handle, (of, material));
        handle
    }

    fn entries(&self, target: &ReviewedTarget) -> Vec<Entry> {
        let id = target.identity.0.x25519_pubkey_hex().to_owned();
        let mut entries = vec![Entry {
            id,
            roster: Roster::Devices,
        }];
        if self.is_whole {
            entries.push(Entry {
                id: "01ARZ3NDEKTSV4RRFFQ69G5FKY".to_owned(),
                roster: Roster::Keys,
            });
        }
        entries
    }

    fn checked(&self, target: &ReviewedTarget) -> CheckedTarget {
        let (_, account) = self.driver.started.as_ref().expect("it has begun");
        CheckedTarget {
            owner: account.id.clone(),
            x25519_pubkey_hex: Private(target.identity.0.x25519_pubkey_hex().to_owned()),
            ed25519_pubkey_hex: Private(target.identity.0.ed25519_pubkey_hex().to_owned()),
            platform: target.platform.clone(),
        }
    }

    fn receipt(&self, target: &ReviewedTarget) -> CheckedConfirmation {
        let value = Decision::Confirmed {
            finished: true,
            whole: self.is_whole,
            entries: self.entries(target),
        };
        CheckedConfirmation::new(self.checked(target), value).expect("it's one")
    }

    fn is_listed(&self, target: &ReviewedTarget) -> bool {
        self.rows()
            .iter()
            .any(|row| row.identity == target.identity.0)
    }

    /// The driver is gone, with everything that it had open.
    pub fn driver_is_gone(&mut self) {
        let driver = std::mem::take(&mut self.driver);
        self.dropped
            .extend(driver.held.keys().map(|its| its.number()));
    }

    /// Whether a decision waits for the person or for a gate.
    pub fn has_a_decision(&self) -> bool {
        self.driver.waiting.is_some()
    }
}

/// The registration that a retry or a confirmation names, and what it's about.
fn end(of: Correlation, by: RegistrationRevision, result: DecisionResult) -> DecisionEnd {
    DecisionEnd {
        correlation: of,
        registration: by,
        result,
        retry: None,
    }
}

impl World {
    /// The person has the feature, all computers are in the account, and the phone can sign for it from the next start on.
    pub fn can_remove_computers(&mut self) {
        self.removals.is_on = true;
        for at in 0..self.computers.len() {
            self.removals.listed.insert(at, 1);
        }
    }

    pub fn removal(&self) -> &RemovalFacts {
        let app = self.screens.app.as_ref().expect("the first page");
        &app.removal
    }

    fn removal_says(&mut self, report: RemovingReport) {
        let report = Happening::AtPhoneAnyway(Report::Removing(report));
        self.put(self.now() + self.delay, report);
    }

    /// The connection to the account's service begins, and with it the list.
    pub fn removals_connect(&mut self) {
        if self.removals.is_on {
            self.net.report(Report::Devices(DevicesEvent::Connected));
            self.removals.driver.told = None;
            self.tells_the_registry();
        }
    }

    /// Somebody has changed the list of the account.
    pub fn account_changes(&mut self, change: impl FnOnce(&mut Removals)) {
        change(&mut self.removals);
        self.tells_the_registry();
    }

    fn tells_the_registry(&mut self) {
        if !self.account || !self.removals.is_on {
            return;
        }
        let rows = self.removals.rows();
        let unpaired: Vec<_> = (self.removals.listed.keys())
            .filter(|at| !self.is_paired(**at))
            .map(|at| AccountComputer {
                key: key_of(*at).into(),
                name: name_of(*at),
                fingerprint: format!("{at:032x}"),
                is_online: true,
            })
            .collect();
        self.net.report(Report::AccountComputers(unpaired));
        let driver = &mut self.removals.driver;
        if let Some((_, account)) = &driver.started
            && driver.told.as_ref() != Some(&rows)
        {
            driver.told = Some(rows.clone());
            let id = account.id.clone();
            self.removal_says(RemovingReport::Registry(id, Private(rows)));
        }
    }

    pub fn removal_takes(&mut self, order: RemovingOrder) {
        assert!(self.removals.is_on, "nobody asks for it without the switch");
        self.removals.orders.push(order.clone());
        match order {
            RemovingOrder::Start {
                registration,
                account,
            } => {
                let library = self.net.library().expect("there is a driver");
                let id = library.own_account().expect("it can be read");
                assert_eq!(id.as_deref(), Some(account.id.0.as_str()));
                self.removals.driver_is_gone();
                self.removals.driver.started = Some((registration, account));
                self.tells_the_registry();
            }
            RemovingOrder::End => self.removals.driver_is_gone(),
            RemovingOrder::TellRegistry => {
                self.removals.driver.told = None;
                self.tells_the_registry();
            }
            RemovingOrder::ReadOffer(read) => {
                self.removals.offers_read += 1;
                let offer = self.removals.offer;
                self.removal_says(RemovingReport::Offered(read, offer));
            }
            RemovingOrder::Do(request) => self.removal_does(request),
            RemovingOrder::Sign(of, Private(signature)) => {
                let waiting = &mut self.removals.driver.waiting;
                let Some(waiting) = waiting
                    .as_mut()
                    .filter(|its| its.of == of && its.at == Stage::Signature)
                else {
                    assert!(signature.is_err(), "a signature for something that is over");
                    return;
                };
                if signature.is_err() {
                    return self.ends_the_decision(DecisionResult::CancelledOrLost);
                }
                waiting.at = Stage::Gate(ConfirmGate::BeforeSignature);
                self.asks_at_the_gate(of, ConfirmGate::BeforeSignature);
            }
        }
    }

    /// The prompt keeps the app in front until the driver has said how the decision has ended, or asks at the last gate.
    pub fn waits_for_a_removal(&self) -> bool {
        let is_the_end = |it: &Happening| {
            matches!(
                it,
                Happening::AtPhoneAnyway(Report::Removing(RemovingReport::Decided(_)))
            )
        };
        self.removals.has_a_decision() || self.agenda.values().any(is_the_end)
    }

    fn asks_at_the_gate(&mut self, correlation: Correlation, gate: ConfirmGate) {
        self.removal_says(RemovingReport::Gate(GateRequest { correlation, gate }));
    }

    fn ends_the_decision(&mut self, result: DecisionResult) {
        let waiting = self.removals.driver.waiting.take().expect("one is open");
        let (registration, _) = self.removals.driver.started.as_ref().expect("it has begun");
        let end = end(waiting.of, *registration, result);
        self.removal_says(RemovingReport::Decided(end));
    }

    fn removal_does(&mut self, request: DriverRequest) {
        match request {
            DriverRequest::Prepare {
                correlation,
                target,
                ..
            } => {
                assert!(self.removals.driver.waiting.is_none(), "two decisions");
                let id = target.identity.0.x25519_pubkey_hex();
                // The entry of an app beside it is about the same lost computer.
                if let Some(at) = (0..self.computers.len()).find(|at| key_of(*at) == id) {
                    self.removals.lost = BTreeSet::from([at]);
                }
                let result = match self.removals.challenges.pop_front() {
                    Some(Challenge::NoAnswer) => PrepareResult::Unreachable,
                    Some(Challenge::Refused(why)) => PrepareResult::Refused(why),
                    Some(Challenge::IsWithdrawn) => PrepareResult::ServiceWithdrawn,
                    None if self
                        .net
                        .library()
                        .unwrap()
                        .approval_key()
                        .unwrap()
                        .is_none() =>
                    {
                        PrepareResult::Refused(Refusal::NoKey)
                    }
                    None if !self.removals.is_listed(&target) => {
                        PrepareResult::Refused(Refusal::Gone)
                    }
                    None => {
                        let (entries, checked) = (
                            self.removals.entries(&target),
                            self.removals.checked(&target),
                        );
                        let handle = self.removals.holds(correlation, Material::Prepared(target));
                        PrepareResult::Preview(CheckedPreview {
                            target: checked,
                            value: Private(Preview {
                                prepared: handle.number(),
                                whole: self.removals.is_whole,
                                entries,
                                last_approver: self.removals.last_approver,
                            }),
                        })
                    }
                };
                self.removal_says(RemovingReport::Prepared(PrepareEnd {
                    correlation,
                    result,
                }));
            }
            DriverRequest::Confirm {
                correlation,
                prepared,
                ..
            } => {
                let held = self.removals.driver.held.remove(&prepared);
                let Some((_, Material::Prepared(target))) = held else {
                    panic!("nothing was prepared under this number");
                };
                assert!(self.removals.driver.waiting.is_none(), "two decisions");
                self.removals.driver.waiting = Some(Waiting {
                    of: correlation,
                    target,
                    at: Stage::Gate(ConfirmGate::BeforePrompt),
                });
                self.asks_at_the_gate(correlation, ConfirmGate::BeforePrompt);
            }
            DriverRequest::Retry {
                correlation,
                registration,
                retry,
            } => {
                let held = self.removals.driver.held.remove(&retry);
                let Some((_, Material::Retry(target, receipt))) = held else {
                    panic!("nothing can be repeated under this number");
                };
                self.is_decided(correlation, registration, target, receipt);
            }
            DriverRequest::Gate { request, answer } => {
                let waiting = &mut self.removals.driver.waiting;
                let Some(waiting) = waiting.as_mut().filter(|its| {
                    its.of == request.correlation && its.at == Stage::Gate(request.gate)
                }) else {
                    assert_eq!(answer, GateAnswer::Deny, "nobody waits at this gate");
                    return;
                };
                if answer == GateAnswer::Deny {
                    return self.ends_the_decision(DecisionResult::CancelledOrLost);
                }
                match request.gate {
                    ConfirmGate::BeforePrompt => {
                        waiting.at = Stage::Signature;
                        let message = Private(b"what the service wants signed".to_vec());
                        self.removal_says(RemovingReport::ToSign(request.correlation, message));
                    }
                    ConfirmGate::BeforeSignature => {
                        let waiting = self.removals.driver.waiting.take().expect("it's there");
                        self.removals.signed += 1;
                        self.remembers_the_pairing(&waiting.target);
                        let (registration, _) =
                            self.removals.driver.started.clone().expect("it has begun");
                        let receipt = self.removals.receipt(&waiting.target);
                        self.is_decided(waiting.of, registration, waiting.target, receipt);
                    }
                }
            }
            DriverRequest::Abandon(of) => {
                let waiting = &mut self.removals.driver.waiting;
                waiting.take_if(|its| its.of == of);
            }
            DriverRequest::ClosePrompt(of) => {
                let waits = self.removals.driver.waiting.as_ref();
                if waits.is_some_and(|its| its.of == of && its.at == Stage::Signature) {
                    self.ends_the_decision(DecisionResult::CancelledOrLost);
                }
            }
            DriverRequest::Discard(discard) => {
                let held = self.removals.driver.held.remove(&discard.handle);
                let Some((origin, material)) = held else {
                    let dropped = &self.removals.dropped;
                    assert!(dropped.contains(&discard.handle.number()), "nobody has it");
                    return;
                };
                assert_eq!(origin, discard.origin);
                let slot = match material {
                    Material::Prepared(_) => HandleSlot::Preparation,
                    Material::Retry(..) => HandleSlot::Retry,
                };
                assert_eq!(slot, discard.slot);
            }
        }
    }

    fn remembers_the_pairing(&mut self, target: &ReviewedTarget) {
        let id = target.identity.0.x25519_pubkey_hex();
        let Some(at) = (0..self.computers.len()).find(|at| key_of(*at) == id) else {
            return;
        };
        self.removals.signed_for.insert(at, self.pairing_number(at));
    }

    pub fn pairing_number(&self, at: At) -> Option<i64> {
        let members = self.net.library()?.members();
        let members = members.expect("they can be read").1;
        let its = members.iter().find(|its| its.key.to_hex() == key_of(at))?;
        Some(its.pairing)
    }

    /// The signed request is at the service, or on its way there once more.
    fn is_decided(
        &mut self,
        of: Correlation,
        by: RegistrationRevision,
        target: ReviewedTarget,
        receipt: CheckedConfirmation,
    ) {
        let id = target.identity.0.x25519_pubkey_hex().to_owned();
        let verdict = self
            .removals
            .verdicts
            .pop_front()
            .unwrap_or(Verdict::Counts);
        if matches!(verdict, Verdict::Counts | Verdict::CountsUnheard)
            && !self.removals.removed.contains(&id)
        {
            self.removals.removed.push(id.clone());
            self.removals.listed.retain(|at, _| key_of(*at) != id);
            let is_it = |row: &RosterDevice| row.identity.x25519_pubkey_hex() == id;
            self.removals.apps.retain(|row| !is_it(row));
        }
        let mut end = end(
            of,
            by,
            match verdict {
                Verdict::Counts => DecisionResult::Confirmed(receipt.clone()),
                Verdict::Refuses(why) => DecisionResult::Refused(why),
                Verdict::IsWithdrawn => DecisionResult::ServiceWithdrawn,
                Verdict::CountsUnheard | Verdict::GetsLost => DecisionResult::Unknown,
            },
        );
        if end.result == DecisionResult::Unknown {
            let retry = Material::Retry(target, receipt);
            end.retry = Some(self.removals.holds(of, retry));
        }
        self.removal_says(RemovingReport::Decided(end));
        self.tells_the_registry();
    }

    // The vaults

    pub fn has_a_vault_for_copies(&mut self, at: At, says: VaultSays) {
        let words = self.truth.service_words.entry(at).or_default();
        let its = words.entry(CLAUSTRUM.to_owned()).or_default();
        its.insert(SECRET_COPIES.to_owned());
        self.removals.vaults.insert(at, says);
    }

    pub fn says_what_the_vault_knows(&mut self, at: At, session: SessionId) {
        if self.removals.vaults.contains_key(&at) {
            let calls = ["secret.home", "secret.copies_check", "secret.copies"];
            let offers = Offers::new(calls.map(|call| (CLAUSTRUM, call)), false);
            let announced = Announced {
                offers,
                ..Announced::default()
            };
            self.report(Report::Offers(session, announced));
        }
    }

    /// Looked at when it's ordered. One that is on its way when its computer gets lost can't be taken back.
    pub fn asks_nobody_lost(&self, at: At, call: &Call) {
        let is_about_copies = matches!(
            call.operation,
            "secret.home" | "secret.copies_check" | "secret.copies"
        );
        assert!(
            !is_about_copies || !self.removals.lost.contains(&at),
            "a word to the lost computer"
        );
    }

    /// `None` when it's another call than these.
    pub fn serves_copies(&mut self, at: At, call: &Call) -> Option<Option<Said>> {
        let known = match call.operation {
            "secret.home" => &[][..],
            "secret.copies_check" => &["fingerprint"][..],
            "secret.copies" => &["check_id"][..],
            _ => return None,
        };
        assert_eq!(call.service, CLAUSTRUM);
        let params = Value::Object(params(call, known));
        self.removals.asked.push((at, call.operation, params));
        let says = &self.removals.vaults[&at];
        let answer = match call.operation {
            "secret.home" => match &says.home {
                Some(home) => home,
                None => return Some(None),
            },
            "secret.copies_check" => &says.check,
            _ => &says.names,
        };
        Some(Some(Said::Body(bytes(&json!({ "result": answer })))))
    }
}
