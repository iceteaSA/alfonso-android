//! Pairing with a computer by its code, and what the phone knows about a code before that. Also the one task that does every pairing,
//! whichever way it began: comparing a code is in `confirming`.
//!
//! **A computer is saved only after the person's yes,** given to the question that was asked. The library asks it, and the answer
//! goes to it from one single place in here.
//!
//! **Two ways lead to the computer:** the addresses in its code, and the account's relay beside them. Which one is tried when, and
//! that only one of them shakes hands at a time, is the library's matter.

use std::collections::VecDeque;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::control::{RegistryStore as _, account_binding_for_pin};
use cortexkit_fed_client::qr_pairing::{
    PairedComputer, QrPairing, QrPairingProgress, QrPairingResult, RELAY_ADDRESS, pair_by_qr,
};
use fed_core::identity::PublicKey;
use fed_core::pairing::{QrError, QrPayload, display_safe};
use fed_core::rdv::to_nfc;
use fed_core::remote_pair::Decision;
use phone_core::{ComputerKey, Report};
use phone_join::{
    CodeDigest, CodeRead, ConfirmResult, Event, LookId, Millis, PairedAlready, PairingId,
    PairingResult, Progress, Secret,
};
use phone_store::{LibraryStore, SavedComputer, computer_key};
use sha2::{Digest as _, Sha256};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot;

use crate::computer::{Shared, lock};
use crate::confirming::{self, GoesFirst};
use crate::meanings;
use crate::record::{JoiningLine, Line};

/// What the task of the pairings has to do.
pub(crate) enum PairOrder {
    Pair(PairingId, Secret),
    /// Compare a code with another computer.
    Confirm(PairingId, ComputerKey, GoesFirst),
    /// Ask this computer what has become of a pairing whose answer is missing.
    LookAgain(PairingId, ComputerKey),
    Cancel(PairingId),
    Answer(PairingId, bool),
}

/// What has to be begun, one after the other.
enum Begin {
    Pair(PairingId, Secret),
    Confirm(PairingId, ComputerKey, GoesFirst),
    LookAgain(PairingId, ComputerKey),
}

/// What waits until something else has ended.
///
/// Nobody begins a pairing while another one runs. Should it happen, the second one waits: two at a time would ask the person two
/// questions, and it wouldn't be certain which one they answer.
#[derive(Default)]
pub(crate) struct Waiting(VecDeque<Begin>);

impl Waiting {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Takes an order that isn't about what runs.
    pub fn takes(&mut self, shared: &Shared, order: PairOrder) {
        match order {
            PairOrder::Pair(pairing, code) => self.0.push_back(Begin::Pair(pairing, code)),
            PairOrder::Confirm(pairing, computer, first) => {
                self.0.push_back(Begin::Confirm(pairing, computer, first));
            }
            PairOrder::LookAgain(pairing, computer) => {
                self.0.push_back(Begin::LookAgain(pairing, computer));
            }
            PairOrder::Cancel(other) => self.0.retain(|begin| match begin {
                Begin::Pair(its, _) => *its != other,
                Begin::Confirm(its, ..) if *its == other => {
                    let end = Event::ConfirmingEnded(other, ConfirmResult::Cancelled);
                    shared.outlet.tell(Report::Joining(end));
                    false
                }
                Begin::Confirm(..) | Begin::LookAgain(..) => true,
            }),
            // For a pairing that is over.
            PairOrder::Answer(..) => {}
        }
    }
}

/// Pairs with one computer after the other. When there will be no more orders, a pairing that has the person's yes is finished, and
/// any other one is given up.
pub(crate) async fn run(shared: Arc<Shared>, mut orders: UnboundedReceiver<PairOrder>) {
    let mut waiting = Waiting::default();
    loop {
        let Some(next) = waiting.0.pop_front() else {
            match orders.recv().await {
                Some(order) => waiting.takes(&shared, order),
                None => return,
            }
            continue;
        };
        if orders.is_closed() {
            return;
        }
        // No removed computer is told that the phone has left while this pairing runs: it may be the very computer that is paired here.
        let _alone = shared.departures.stand_aside().await;
        let note = |line| shared.note(Line::Joining(line));
        let event = match next {
            Begin::Pair(pairing, code) => {
                note(JoiningLine::PairingBegun);
                let ended = one(&shared, pairing, &code, &mut orders, &mut waiting).await;
                note(JoiningLine::PairingEnded(ended));
                ended.map(|result| Event::PairingEnded(pairing, result))
            }
            Begin::Confirm(pairing, computer, first) => {
                let ended =
                    confirming::one(&shared, pairing, &computer, &mut orders, &mut waiting).await;
                drop(first);
                ended.map(|result| Event::ConfirmingEnded(pairing, result))
            }
            Begin::LookAgain(pairing, computer) => {
                let looked =
                    confirming::looks_again(&shared, pairing, &computer, &mut orders, &mut waiting);
                let looked = looked.await;
                looked.map(|looked| Event::LookedAgain(pairing, looked))
            }
        };
        if let Some(event) = event {
            shared.outlet.tell(Report::Joining(event));
        }
    }
}

/// One pairing. `None` when it was given up before the person's yes, and then nothing is said and nothing was saved.
async fn one(
    shared: &Arc<Shared>,
    pairing: PairingId,
    code: &Secret,
    orders: &mut UnboundedReceiver<PairOrder>,
    waiting: &mut Waiting,
) -> Option<PairingResult> {
    let read = shared.with_store(|store| {
        let pin = store.account_pin().ok()??;
        let own = store.device_keys().ok()??;
        Some((account_binding_for_pin(&pin.0, &pin.1), own))
    });
    // Without an account there's no list to look for the computer in.
    let Some(Some((account_binding, own))) = read.await else {
        return Some(PairingResult::NotReady);
    };
    // The library reads it once more and says what is wrong with it.
    let computer = QrPayload::parse(code.expose(), now()).ok();
    let computer = computer.map(|code| code.computer_key);
    let _way = computer.map(|computer| MayBeRelayed::new(shared, computer));
    let own = Arc::new(own);
    let request = QrPairing {
        scan: code.expose().to_owned(),
        identity: own.clone(),
        store: shared.store.clone(),
        account_binding,
        addresses: (shared.more_addresses)(),
        relay: Some((shared.relay.clone(), own)),
        proof: Some(shared.proofs.clone()),
    };
    let tell = |progress| {
        shared
            .outlet
            .tell(Report::Joining(Event::Pairing(pairing, progress)));
    };
    let progress = |progress| {
        let (word, progress) = match progress {
            QrPairingProgress::Connecting { computer_name } => {
                if let Some(computer) = computer {
                    let computer = computer_key(computer);
                    shared.outlet.tell(Report::PairingWith(pairing, computer));
                }
                let name = computer_name;
                ("connecting", Progress::Connecting { name })
            }
            QrPairingProgress::MakingProof => ("getting ready", Progress::GettingReady),
            QrPairingProgress::Words(words) => ("words", Progress::Words(words.map(str::to_owned))),
            // A later version of the library may have more steps. The page stays at the one it shows.
            _ => return,
        };
        shared.note(Line::Joining(JoiningLine::Pairing(word)));
        tell(progress);
    };
    let is_asked = AtomicBool::new(false);
    let (answer, answered) = oneshot::channel();
    let confirm = |_: PairedComputer| {
        is_asked.store(true, Ordering::Relaxed);
        shared.note(Line::Joining(JoiningLine::Pairing("granted")));
        tell(Progress::Granted);
        async move {
            match answered.await {
                Ok(true) => Decision::Confirm,
                Ok(false) | Err(_) => Decision::Decline,
            }
        }
    };
    let mut answer = Some(answer);
    let mut has_yes = false;
    let result = {
        let mut paired = pin!(pair_by_qr(request, progress, confirm));
        loop {
            tokio::select! {
                biased;
                // After the yes, nothing that comes can change anything.
                order = orders.recv(), if !has_yes => match order {
                    Some(PairOrder::Answer(its, yes)) if its == pairing => {
                        // An answer to a question that wasn't asked is none.
                        if is_asked.load(Ordering::Relaxed)
                            && let Some(answer) = answer.take()
                        {
                            has_yes = yes;
                            let _ = answer.send(yes);
                        }
                    }
                    Some(PairOrder::Cancel(its)) if its == pairing => return None,
                    Some(order) => waiting.takes(shared, order),
                    None => return None,
                },
                result = &mut paired => break result,
            }
        }
    };
    if let QrPairingResult::Paired(computer) | QrPairingResult::Proved(computer) = &result {
        settle_in(shared, computer).await;
    }
    Some(meanings::paired(&result, shared.reaches_the_account()))
}

/// While this is there, the way over the account's relay to this computer is open although it isn't paired.
///
/// The way is given only to paired computers otherwise. The library asks for one to a computer that isn't paired only after it has
/// found the computer in the account's list, and only that very computer can answer on it.
pub(crate) struct MayBeRelayed(Arc<Shared>, PublicKey);

impl MayBeRelayed {
    pub fn new(shared: &Arc<Shared>, computer: PublicKey) -> Self {
        lock(&shared.pairs_with).push(computer);
        Self(shared.clone(), computer)
    }
}

impl Drop for MayBeRelayed {
    fn drop(&mut self) {
        let mut open = lock(&self.0.pairs_with);
        // Each one takes back only its own: the same computer can be asked for by two of them for a moment.
        if let Some(at) = open.iter().position(|computer| *computer == self.1) {
            open.swap_remove(at);
        }
    }
}

/// Keeps the address that has answered, and tells of the new computer. Both come before the end of the pairing: the first session
/// begins as soon as somebody hears of it, and without an address it would look for the computer everywhere.
async fn settle_in(shared: &Arc<Shared>, computer: &PairedComputer) {
    // Over the relay there is a word in its place. Kept as an address, it would be dialled at each connection.
    if computer.address != RELAY_ADDRESS {
        let (key, address) = (computer.key, computer.address.clone());
        // Without it the first session only takes longer.
        let _ = shared
            .with_store(move |store| store.learn_address(key, &address))
            .await;
    }
    if shared.members_changed().await.is_err() {
        shared.tasks.fail("the store can't be read".to_owned());
    }
}

/// Finds out what the phone knows about a code, and tells it. Nothing is dialled.
pub(crate) fn look(shared: &Arc<Shared>, look: LookId, code: Secret) {
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let read = its.with_store(move |store| read(store, code.expose(), now()));
        if let Some(read) = read.await {
            let event = Event::CodeRead(look, read);
            its.outlet.tell(Report::Joining(event));
        }
    });
}

fn read(store: &LibraryStore, text: &str, now: u64) -> CodeRead {
    let code = match QrPayload::parse(text, now) {
        Ok(code) => code,
        Err(QrError::PastExpiry) => return CodeRead::Expired,
        Err(QrError::BadVersion) => return CodeRead::NewerVersion,
        // A newer one may be longer or built differently, but it begins the same.
        Err(_) if is_newer(text) => return CodeRead::NewerVersion,
        Err(_) => return CodeRead::NotAPairingCode,
    };
    let digest = Sha256::digest(text).into();
    // A store that can't be read says nothing against a code. The computer itself takes each one only once, and the library looks
    // for the computer among the paired ones again.
    CodeRead::Code {
        digest: CodeDigest(digest),
        used: store.is_code_used(&digest).unwrap_or(false),
        paired: paired_already(store, &code),
    }
}

fn is_newer(text: &str) -> bool {
    text.strip_prefix("ckpair:")
        .and_then(|rest| rest.split_once('/'))
        .and_then(|(version, _)| version.parse::<u32>().ok())
        .is_some_and(|version| version > 1)
}

fn paired_already(store: &LibraryStore, code: &QrPayload) -> PairedAlready {
    let computers = store.computers().unwrap_or_default();
    if (computers.iter()).any(|computer| computer.key == code.computer_key) {
        return PairedAlready::SameComputer;
    }
    // The account's list knows the right name. The one in the code is there before the first list is.
    let name = listed_name(store, code.computer_key).unwrap_or_else(|| code.name.clone());
    let name = as_read(&name);
    let named = |computer: SavedComputer| computer.name;
    let same = computers.into_iter().filter_map(named);
    let mut same = same.filter(|its| !name.is_empty() && as_read(its) == name);
    same.next()
        .map_or(PairedAlready::No, PairedAlready::SameName)
}

fn listed_name(store: &LibraryStore, computer: PublicKey) -> Option<String> {
    let (account, pin) = store.account_pin().ok()??;
    let binding = account_binding_for_pin(&account, &pin);
    Some(store.registry_row(&binding, computer).ok()??.name)
}

/// A name as somebody reads it: two that differ only in what the eye passes over are the same. An accent can be a part of its letter
/// or a character of its own; the account's list has the first form, and a code can have either.
fn as_read(name: &str) -> String {
    to_nfc(&display_safe(name).trim().to_lowercase())
}

fn now() -> u64 {
    u64::try_from(time_of_day() / 1_000).unwrap_or(0)
}

/// The phone's time of day in Unix milliseconds.
pub(crate) fn time_of_day() -> Millis {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |now| now.as_millis().try_into().unwrap_or(Millis::MAX))
}
