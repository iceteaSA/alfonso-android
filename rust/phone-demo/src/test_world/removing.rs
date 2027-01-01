//! Removing a lost computer from the account of the test world, without a service, so that its page can be built and tried.
//!
//! Every computer of the world can be the lost one. Two more entries stand in the account for the ways that a computer of the world can't
//! show:
//!
//! - **"Old laptop"** was never paired with this phone. When it's removed, the first answer gets lost, and "Try again" brings it.
//! - **A second "Attic"** is the entry of an app on that computer. It stays when the computer is removed, as "Other connections" says.
//!
//! A test, or whoever draws a page, gives a [`RemovalScript`] for everything else.

use std::collections::{BTreeMap, VecDeque};

use phone_core::phone_devices::account_removal::{
    Account, CheckedConfirmation, CheckedPreview, CheckedTarget, ConfirmGate, Correlation,
    DecisionEnd, DecisionResult, DeviceRecordOffer, DriverHandle, DriverRequest, GateAnswer,
    GateRequest, PrepareEnd, PrepareResult, RegistrationRevision, ReviewedTarget,
};
use phone_core::phone_devices::{Private, RosterDevice, RosterIdentity, RosterPlatform};
use phone_core::remove_computer::{Decision, Entry, Preview, Refusal, Roster};
use phone_core::{
    AccountComputer, Call, ComputerKey, LibraryStore, Membership, Millis, RemovingOrder,
    RemovingReport, Report,
};
use phone_store::public_key;
use serde_json::{Value, json};

const MINUTE: Millis = 60_000;
const DAY: Millis = 24 * 60 * MINUTE;
/// So long the service needs, so that a page has the time to say that it waits.
const TRAVEL: Millis = 1_200;

const OLD_LAPTOP: &str = "4f1c2a7be0953d6881aa54c39d7f20e6b81533d2c97e4a06f5b8913e0c6da724";
const APP_IN_THE_ATTIC: &str = "91b7e3500fd84c2a6e1d97f3084abc5512d6f8e973c04b1ea82f5d6037cb9e48";
/// The place of a computer among those that hold keys. Nobody sees it.
const PLACE_OF_KEYS: &str = "01ARZ3NDEKTSV4RRFFQ69G5FKY";

/// What the vault of a computer that stays says about one that was removed.
pub(crate) const VAULT_CALLS: [&str; 3] = ["secret.home", "secret.copies_check", "secret.copies"];

/// How one fresh question about a removal goes, and what becomes of the answer to it.
#[derive(Clone, Debug)]
pub struct RemovalScript {
    /// What the service says when the page is opened.
    pub question: RemovalQuestion,
    /// What it says when the person has signed the removal.
    pub verdict: RemovalVerdict,
    /// Milliseconds before either of them arrives.
    pub delay: Millis,
}

impl Default for RemovalScript {
    fn default() -> Self {
        Self {
            question: RemovalQuestion::Asks {
                last_approver: false,
            },
            verdict: RemovalVerdict::Counts,
            delay: TRAVEL,
        }
    }
}

/// What the test world says when somebody wants to remove a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalQuestion {
    /// The person can say yes, with or without the warning that nobody else can approve anything afterwards.
    Asks {
        /// With the warning.
        last_approver: bool,
    },
    /// Nobody answers.
    NoAnswer,
    /// It can't be removed, for this reason.
    Refused(Refusal),
    /// The service doesn't offer it any more. It stays like that.
    Withdrawn,
}

/// What the test world does with a signed removal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalVerdict {
    /// The computer is gone from the account.
    Counts,
    /// It's gone, and the answer gets lost. The next try brings it.
    Lost,
    /// It stays, for this reason.
    Refused(Refusal),
}

/// The account's service, and the part of a driver that talks to it.
pub(crate) struct Losses {
    scripts: VecDeque<RemovalScript>,
    /// When the world began, in Unix milliseconds. "Last seen" counts from it.
    began: Millis,
    is_offered: bool,
    /// How often each computer has left the account. One that is paired again after that has another enrollment.
    left: BTreeMap<String, u32>,
    /// These aren't in the account now.
    gone: Vec<String>,
    last_handle: u64,
    client: Option<Client>,
    delayed: Vec<(Millis, Report)>,
}

/// What a driver has for one registration of the approval key.
struct Client {
    registration: RegistrationRevision,
    account: Account,
    prepared: BTreeMap<u64, Signable>,
    signed: BTreeMap<u64, Signable>,
    deciding: Option<Deciding>,
    /// The account's list as the core was told it last. It's told again only when it's another one.
    told: Option<Vec<RosterDevice>>,
    /// The same for the computers in it that this phone isn't paired with.
    told_unpaired: Option<Vec<AccountComputer>>,
}

#[derive(Clone)]
struct Signable {
    target: ReviewedTarget,
    is_whole: bool,
    verdict: RemovalVerdict,
    delay: Millis,
}

struct Deciding {
    of: Correlation,
    what: Signable,
    /// `None` while Android asks the person.
    at: Option<ConfirmGate>,
}

impl Losses {
    pub fn new(scripts: Vec<RemovalScript>, began: Millis) -> Self {
        Self {
            scripts: scripts.into(),
            began,
            is_offered: true,
            left: BTreeMap::new(),
            gone: Vec::new(),
            last_handle: 0,
            client: None,
            delayed: Vec::new(),
        }
    }

    /// The core is gone, and with it everything that only a driver knows. The account stays as it is.
    pub fn is_left(&mut self) {
        self.client = None;
        self.delayed.clear();
    }

    /// Somebody can remove computers here. Only then the vaults have something to say about it: until the phone has its key, this world
    /// is the same as without all of this.
    pub fn is_on(&self) -> bool {
        self.client.is_some()
    }

    /// The person has paired this computer, so it's in the account.
    pub fn is_back(&mut self, computer: &ComputerKey) {
        self.gone.retain(|gone| gone != computer.as_str());
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.delayed.iter().map(|(at, _)| *at).min()
    }

    pub fn run(&mut self, now: Millis) -> Vec<Report> {
        let due = self.delayed.extract_if(.., |(at, _)| *at <= now);
        due.map(|(_, report)| report).collect()
    }

    /// Does what the core wants, and returns what comes of it at once. `all` are the computers of the world.
    pub fn take(
        &mut self,
        order: RemovingOrder,
        all: &Membership,
        library: Option<&LibraryStore>,
        now: Millis,
    ) -> Vec<Report> {
        match order {
            RemovingOrder::Start {
                registration,
                account,
            } => {
                self.client = Some(Client {
                    registration,
                    account,
                    prepared: BTreeMap::new(),
                    signed: BTreeMap::new(),
                    deciding: None,
                    told: None,
                    told_unpaired: None,
                });
                self.tells_the_list(all, library)
            }
            RemovingOrder::End => {
                self.is_left();
                Vec::new()
            }
            RemovingOrder::TellRegistry => {
                if let Some(client) = &mut self.client {
                    client.told = None;
                }
                self.tells_the_list(all, library)
            }
            RemovingOrder::ReadOffer(read) => {
                let offer = match self.is_offered {
                    true => DeviceRecordOffer::Advertised,
                    false => DeviceRecordOffer::Withdrawn,
                };
                vec![Report::Removing(RemovingReport::Offered(read, offer))]
            }
            RemovingOrder::Do(request) => {
                let mut reports = Vec::from_iter(self.does(request, now));
                reports.extend(self.tells_the_list(all, library));
                reports
            }
            RemovingOrder::Sign(of, Private(signature)) => {
                let deciding = self.client.as_mut().and_then(|its| its.deciding.as_mut());
                let Some(its) = deciding.filter(|its| its.of == of && its.at.is_none()) else {
                    return Vec::new();
                };
                if signature.is_err() {
                    return Vec::from_iter(self.is_cancelled());
                }
                its.at = Some(ConfirmGate::BeforeSignature);
                vec![asks_at(of, ConfirmGate::BeforeSignature)]
            }
        }
    }

    fn does(&mut self, request: DriverRequest, now: Millis) -> Option<Report> {
        match request {
            DriverRequest::Prepare {
                correlation,
                target,
                ..
            } => {
                self.prepares(correlation, target, now);
                None
            }
            DriverRequest::Confirm {
                correlation: of,
                prepared,
                ..
            } => {
                let client = self.client.as_mut()?;
                let what = client.prepared.remove(&prepared.number())?;
                client.deciding = Some(Deciding {
                    of,
                    what,
                    at: Some(ConfirmGate::BeforePrompt),
                });
                Some(asks_at(of, ConfirmGate::BeforePrompt))
            }
            DriverRequest::Gate { request, answer } => {
                let client = self.client.as_mut()?;
                let deciding = client.deciding.as_mut()?;
                if deciding.of != request.correlation || deciding.at != Some(request.gate) {
                    return None;
                }
                match (answer, request.gate) {
                    (GateAnswer::Deny, _) => self.is_cancelled(),
                    (GateAnswer::Allow, ConfirmGate::BeforePrompt) => {
                        deciding.at = None;
                        let message = Private(b"what the service wants signed".to_vec());
                        let of = request.correlation;
                        Some(Report::Removing(RemovingReport::ToSign(of, message)))
                    }
                    (GateAnswer::Allow, ConfirmGate::BeforeSignature) => {
                        let Deciding { of, what, .. } = client.deciding.take()?;
                        self.is_decided(of, what, now);
                        None
                    }
                }
            }
            DriverRequest::Retry {
                correlation, retry, ..
            } => {
                let what = self.client.as_mut()?.signed.remove(&retry.number())?;
                let verdict = RemovalVerdict::Counts;
                self.is_decided(correlation, Signable { verdict, ..what }, now);
                None
            }
            DriverRequest::Abandon(of) => {
                let client = self.client.as_mut()?;
                client.deciding.take_if(|its| its.of == of);
                None
            }
            DriverRequest::ClosePrompt(of) => {
                let deciding = self.client.as_ref()?.deciding.as_ref();
                let waits = deciding.is_some_and(|its| its.of == of && its.at.is_none());
                waits.then(|| self.is_cancelled())?
            }
            DriverRequest::Discard(discard) => {
                let client = self.client.as_mut()?;
                client.prepared.remove(&discard.handle.number());
                client.signed.remove(&discard.handle.number());
                None
            }
        }
    }

    fn prepares(&mut self, correlation: Correlation, target: ReviewedTarget, now: Millis) {
        let id = target.identity.0.x25519_pubkey_hex().to_owned();
        let script = self.scripts.pop_front().unwrap_or(RemovalScript {
            verdict: match id == OLD_LAPTOP {
                true => RemovalVerdict::Lost,
                false => RemovalVerdict::Counts,
            },
            ..RemovalScript::default()
        });
        let Some(client) = &mut self.client else {
            return;
        };
        let result = match script.question {
            RemovalQuestion::Asks { .. } if self.gone.contains(&id) => {
                PrepareResult::Refused(Refusal::Gone)
            }
            RemovalQuestion::Asks { last_approver } => {
                self.last_handle += 1;
                let what = Signable {
                    target: target.clone(),
                    // The entry of an app has no keys of its own, and nothing else goes with it.
                    is_whole: id != APP_IN_THE_ATTIC,
                    verdict: script.verdict,
                    delay: script.delay,
                };
                let preview = CheckedPreview {
                    target: checked(&client.account, &target),
                    value: Private(Preview {
                        prepared: self.last_handle,
                        whole: what.is_whole,
                        entries: entries(&what),
                        last_approver,
                    }),
                };
                client.prepared.insert(self.last_handle, what);
                PrepareResult::Preview(preview)
            }
            RemovalQuestion::NoAnswer => PrepareResult::Unreachable,
            RemovalQuestion::Refused(why) => PrepareResult::Refused(why),
            RemovalQuestion::Withdrawn => {
                self.is_offered = false;
                PrepareResult::ServiceWithdrawn
            }
        };
        let end = PrepareEnd {
            correlation,
            result,
        };
        self.says_later(RemovingReport::Prepared(end), script.delay, now);
    }

    /// The person, or a page that is gone, has said no. Nothing has left the phone.
    fn is_cancelled(&mut self) -> Option<Report> {
        let client = self.client.as_mut()?;
        let end = DecisionEnd {
            correlation: client.deciding.take()?.of,
            registration: client.registration,
            result: DecisionResult::CancelledOrLost,
            retry: None,
        };
        Some(Report::Removing(RemovingReport::Decided(end)))
    }

    fn is_decided(&mut self, correlation: Correlation, what: Signable, now: Millis) {
        let Some(client) = &mut self.client else {
            return;
        };
        let id = what.target.identity.0.x25519_pubkey_hex().to_owned();
        let is_gone = !matches!(what.verdict, RemovalVerdict::Refused(_));
        if is_gone && !self.gone.contains(&id) {
            *self.left.entry(id.clone()).or_default() += 1;
            self.gone.push(id);
        }
        let delay = what.delay;
        let mut retry = None;
        let result = match what.verdict {
            RemovalVerdict::Counts => {
                let value = Decision::Confirmed {
                    finished: true,
                    whole: what.is_whole,
                    entries: entries(&what),
                };
                let target = checked(&client.account, &what.target);
                CheckedConfirmation::new(target, value)
                    .map_or(DecisionResult::Unknown, DecisionResult::Confirmed)
            }
            RemovalVerdict::Lost => {
                self.last_handle += 1;
                client.signed.insert(self.last_handle, what);
                retry = Some(DriverHandle::new(self.last_handle));
                DecisionResult::Unknown
            }
            RemovalVerdict::Refused(why) => DecisionResult::Refused(why),
        };
        let end = DecisionEnd {
            correlation,
            registration: client.registration,
            result,
            retry,
        };
        self.says_later(RemovingReport::Decided(end), delay, now);
    }

    fn says_later(&mut self, report: RemovingReport, delay: Millis, now: Millis) {
        let at = now.saturating_add(delay.max(0));
        self.delayed.push((at, Report::Removing(report)));
    }

    // The account's list

    fn row(&self, key: &str, name: &str, platform: &str, seen: Millis) -> Option<RosterDevice> {
        // Any second key that belongs to nobody else.
        let signs: String = key.chars().rev().collect();
        let times = self.left.get(key).copied().unwrap_or_default();
        RosterDevice::new(
            RosterIdentity::new(key, &signs, &format!("enrollment-{times}-{}", &key[..8]))?,
            name,
            RosterPlatform::from_registry(platform),
            &(self.began - seen).to_string(),
            key != APP_IN_THE_ATTIC,
        )
    }

    fn rows(&self, all: &Membership) -> Vec<RosterDevice> {
        let platforms = ["macos", "linux", "windows"].into_iter().cycle();
        let mut rows = Vec::new();
        for (computer, platform) in all.computers.iter().zip(platforms) {
            rows.extend(self.row(computer.key.as_str(), &computer.name, platform, MINUTE));
        }
        rows.extend(self.row(OLD_LAPTOP, "Old laptop", "windows", 200 * DAY));
        rows.extend(self.row(APP_IN_THE_ATTIC, "Attic", "linux", 3 * DAY));
        rows.retain(|row| !(self.gone.iter()).any(|gone| gone == row.identity.x25519_pubkey_hex()));
        rows
    }

    /// The list of the account when it's another one than the last time, as a driver tells it.
    fn tells_the_list(&mut self, all: &Membership, library: Option<&LibraryStore>) -> Vec<Report> {
        let rows = self.rows(all);
        let paired = crate::account::members(library).computers;
        let is_paired = |key: &str| paired.iter().any(|its| its.key.as_str() == key);
        let unpaired = rows.iter().filter(|row| row.serves);
        let unpaired: Vec<_> = unpaired
            .filter(|row| !is_paired(row.identity.x25519_pubkey_hex()))
            .filter_map(|row| {
                let key = ComputerKey::from(row.identity.x25519_pubkey_hex());
                Some(AccountComputer {
                    fingerprint: public_key(&key).ok()?.fingerprint(),
                    key,
                    name: row.name.clone(),
                    is_online: false,
                })
            })
            .collect();
        let Some(client) = &mut self.client else {
            return Vec::new();
        };
        let mut reports = Vec::new();
        if client.told_unpaired.as_ref() != Some(&unpaired) {
            client.told_unpaired = Some(unpaired.clone());
            reports.push(Report::AccountComputers(unpaired));
        }
        if client.told.as_ref() != Some(&rows) {
            client.told = Some(rows.clone());
            let registry = RemovingReport::Registry(client.account.id.clone(), Private(rows));
            reports.push(Report::Removing(registry));
        }
        reports
    }

    /// Who is paired has changed.
    pub fn hears_of_members(
        &mut self,
        all: &Membership,
        library: Option<&LibraryStore>,
    ) -> Vec<Report> {
        self.tells_the_list(all, library)
    }
}

fn asks_at(correlation: Correlation, gate: ConfirmGate) -> Report {
    Report::Removing(RemovingReport::Gate(GateRequest { correlation, gate }))
}

fn entries(what: &Signable) -> Vec<Entry> {
    let mut entries = vec![Entry {
        id: what.target.identity.0.x25519_pubkey_hex().to_owned(),
        roster: Roster::Devices,
    }];
    if what.is_whole {
        entries.push(Entry {
            id: PLACE_OF_KEYS.to_owned(),
            roster: Roster::Keys,
        });
    }
    entries
}

fn checked(account: &Account, target: &ReviewedTarget) -> CheckedTarget {
    CheckedTarget {
        owner: account.id.clone(),
        x25519_pubkey_hex: Private(target.identity.0.x25519_pubkey_hex().to_owned()),
        ed25519_pubkey_hex: Private(target.identity.0.ed25519_pubkey_hex().to_owned()),
        platform: target.platform.clone(),
    }
}

/// What the vault of a computer that stays answers: all vaults of this world have the same, and the lost computer had one of each kind.
/// `time` is the time of day.
pub(crate) fn vault_says(call: &Call, time: Millis) -> Option<Vec<u8>> {
    let answer: Value = match call.operation {
        "secret.home" => json!({"home": true, "home_member_id": null, "mode": "fleet"}),
        "secret.copies_check" => json!({
            "check_id": "0123456789abcdef0123456789abcdef",
            "expires_at_ms": time + 10 * MINUTE,
        }),
        "secret.copies" => json!({"more": false, "items": [
            {"domain": "credential", "id": "oauth:anthropic", "kind": "account", "name": "Claude",
                "provider": "anthropic"},
            {"domain": "credential", "id": "apikey:openai:build", "kind": "api_key", "name": "OpenAI",
                "provider": "openai"},
            {"domain": "secret", "kind": "agent_api_key", "name": "build-key"},
            {"domain": "secret", "kind": "local_program", "name": "sudo", "computer": "Attic"},
        ]}),
        _ => return None,
    };
    Some(json!({ "result": answer }).to_string().into_bytes())
}
