//! The smallest page: a few facts that decide which screen there is at all.

use std::sync::Arc;

use phone_changes::Owed;
use phone_feature::AllTold;
use phone_join::{OfferSheet, Proof, Unfinished};
use phone_store::Error;
use phone_views::{ComputerKey, ComputerName, NeedsKey, Reach};
use phone_wire::parts::Part;

use crate::adding::AddingFacts;
use crate::driver::AccountTrouble;
use crate::joining::{LeavingFacts, SignedOut, WhySignedOut};
use crate::kotlin::{Batch, Computers, Content, Membership, View};
use crate::pages::{MayHaveRun, Waits};
use crate::removing::RemovalFacts;

/// The facts of [`View::App`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppFacts {
    /// Where the app stands.
    pub stage: Stage,
    /// The paired computers in the order of pairing, for the page "Computers". Empty until the store is open.
    pub computers: Vec<PairedRow>,
    /// Only computers whose settled offers rule out at least one entry. No session or a list still starting rules out nothing.
    pub lacks: Vec<Lacks>,
    /// The vault lists have instructions to show even if no paired computer offers a vault.
    pub has_vault_hold: bool,
    /// The phone's storage is full, and the last attempt to write something has failed. The next write tries again.
    pub storage_full: bool,
    /// The last `sent.db` couldn't be used any more, so the phone isn't signed in and unsent words are lost. It stands
    /// here until the person has read it.
    pub lost: Option<phone_store::Reason>,
    /// The person signs in or pairs a computer. While it's there, Kotlin shows this page and nothing else. `None` when nothing of
    /// it is open, and as long as nobody knows yet how the phone stands with its account.
    ///
    /// Its times are on [`Time::steady`](crate::Time::steady).
    pub joining: Option<phone_join::Page>,
    /// The fingerprint by which the computers name this phone: 32 small hex digits. For the page of a computer that hasn't confirmed this
    /// app, in the command `ck callosum pair --qr --attest <fingerprint>`. `None` before the first sign-in, and until Android has opened
    /// the keys.
    pub own_device: Option<String>,
    /// What this phone is called in the account. The account's signed list takes precedence over the name used to join.
    pub own_name: Option<String>,
    /// "You're signed in as …". It's the address with which the account's service has accepted the sign-in, so it's known only when the
    /// person has typed a code from a mail. `None` for every other way, and the page says "Signed in". It doesn't belong into a log.
    pub account_address: Option<phone_join::Address>,
    /// The computers of the account that aren't paired, for the page without a computer and for "Add a computer". `None` as long as the
    /// account has sent no list since the start.
    pub account_computers: Option<AccountComputers>,
    /// The computers that may have added this phone although their answer never came: "A pairing with home-pc didn't finish", with
    /// "Check again", which is [`OnJoining::LookAgain`](crate::OnJoining::LookAgain).
    pub unfinished: Vec<Unfinished>,
    /// A computer offers to pair the phone with others, too. **It's a sheet over whatever is open and takes nothing away,** and `joining`
    /// is never there at the same time.
    pub offer: Option<OfferSheet>,
    /// The page for signing in may offer to look around first, in a demo with invented computers. Only a phone without an account offers
    /// it, and not while a way of signing in is under way: whoever comes back from the browser must find the page that has sent them.
    pub offers_demo: bool,
    /// The phone signs out, or a computer is removed. It goes before every other page, also before `joining`.
    pub leaving: Option<LeavingFacts>,
    /// Removing a computer that the person has lost, sold or given away from their account, with the lists of the keys that it had.
    pub removal: RemovalFacts,
    /// The offer and the sheet for adding a computer with one code.
    pub adding: AddingFacts,
    /// Why the phone can't get a connection to its account although it still belongs to it. Nothing is thrown away for it, and
    /// a computer at home still answers. "Sign in again" is [`Kind::Leave`](crate::Kind::Leave).
    pub account_trouble: Option<AccountTrouble>,
    /// Why the phone isn't signed in any more, for the sign-in page. It stands here until the person has read it, see
    /// [`Kind::ForgetLost`](crate::Kind::ForgetLost).
    pub signed_out: Option<SignedOut>,
    /// The phone has lost the key for alerts with which it has joined, so none would ever open. For the settings: "Alerts
    /// can't reach this phone. Sign in again to repair it." That's [`Kind::Leave`](crate::Kind::Leave).
    pub alerts_cant_reach: bool,
    /// Commands from before the start that may have run. Each stands here until the person has read it, see
    /// [`Kind::Told`](crate::Kind::Told).
    pub untold: Vec<MayHaveRun>,
    /// Something still waits, and only a job of Android's can bring it on its way while the app is in the back, see
    /// [`Kind::SendWhatWaits`](crate::Kind::SendWhatWaits). `None` while the app is in front.
    ///
    /// **It stands here as soon as the app has left the front,** because Android can end the app at any moment from then on. The core still
    /// brings it on its way by itself for half a minute, and until then nothing here has an earlier time than the end of that.
    ///
    /// **While the [`stage`](Self::stage) is [`Starting`](Stage::Starting) or [`CantOpen`](Stage::CantOpen), `None` says nothing:** nobody
    /// could look yet. Otherwise it's true, also in a core that was started in the back. While a job runs, it stays as it was before.
    ///
    /// The same content doesn't come twice because time has passed. So a job that could do nothing leads to no news here, and Android's own
    /// growing pauses go on: make a new job only for another content, and never in the place of one that waits or runs already.
    pub waits: Option<Waits>,
    /// What the background scheduler knows about telling removed computers that this phone has left. It doesn't name a computer and
    /// isn't something to show. Like [`Self::waits`], it only calls for a job while the app is in the back.
    pub departure_work: Option<DepartureWork>,
    /// What was settled from here a moment ago. An alert about it goes away now, without waiting for the computer.
    pub settled: Vec<NeedsKey>,
    /// Small things that the person has done and that the lists of the computers may not say yet. Every page that shows
    /// such a thing shows it as done.
    pub done: Vec<(ComputerKey, Owed)>,
    /// What one feature knows and all pages need: how technical the person is, and which computers wait for them just now.
    pub told: AllTold,
}

/// A separate reason for the same Android job that sends waiting messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureWork {
    /// The account's store hasn't been read. Keep any existing job and its retry delay until the answer is known.
    Reading,
    /// There is a departure that can be tried now.
    Ready,
}

/// Entries this computer cannot provide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lacks {
    /// The paired computer whose settled offers were checked.
    pub computer: ComputerKey,
    /// The entries whose required operations aren't offered.
    pub parts: Vec<Part>,
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedRow {
    /// Its key, by which every command names it.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// Whether it answers.
    pub reach: Reach,
    /// How many Fonsos are there, as far as the phone knows.
    pub fonsos: u32,
    /// Whether it trusts that this is the genuine app. A computer says it once in each session, so it isn't known for the
    /// first moment after a start.
    pub proof: Proof,
    /// "Alert me when it isn't answering". While it's `false`, the bell never lists this computer, whatever is wrong with it. The switch
    /// is [`Kind::AlertsOf`](crate::Kind::AlertsOf). Nothing about it goes to the computer, and what waits there is shown as always.
    pub alerts: bool,
}

/// The computers of the account that aren't paired. **The list is the service's word:** a row allows nothing, and nothing is ever paired by
/// itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountComputers {
    /// By their names.
    pub rows: Vec<AccountRow>,
    /// The account has at least two computers, paired or not, so one can confirm another: the rows stand under "Or confirm on another
    /// computer" and can be tapped. Otherwise a row says "Not paired" and can't.
    pub can_confirm: bool,
}

/// One of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountRow {
    /// Its key, for [`OnJoining::Confirm`](crate::OnJoining::Confirm).
    pub key: ComputerKey,
    /// Its name. With a mark when another computer of the account or on this phone has the same one.
    pub name: Arc<ComputerName>,
    /// "Online" or "Not online now".
    pub is_online: bool,
    /// What the person can run on a computer that is paired with this one, before they tap "Continue". Finished, and without any name in
    /// it, so the sentence above it has to say which computer it's about. `None` as long as the phone's own fingerprint isn't known.
    pub command: Option<String>,
}

/// Where the app stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The store isn't open yet, so no page can say anything. After an update of the app this can take a minute.
    Starting,
    /// What the phone has kept can't be opened. "Try again" is [`Kind::KeysAgain`](crate::Kind::KeysAgain).
    CantOpen {
        /// Why the store can't be opened or replaced.
        why: Closed,
        /// Why the phone is signing out, if it was trying to replace the store.
        leaves: Option<WhySignedOut>,
    },
    /// The phone belongs to no account.
    SignedOut,
    /// It belongs to an account and is paired with no computer.
    NoComputer,
    /// The pages can be shown. They may be those from the last time, while nothing is connected yet.
    Ready,
}

/// What can't be opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// Android doesn't open the keys. It often does a moment later.
    Keys,
    /// Another core still has the store.
    InUse,
    /// The storage is full.
    Full,
    /// The store was written by a newer version of the app.
    NewerApp,
    /// The system has refused.
    System,
}

impl Closed {
    pub(crate) fn of(error: &Error) -> Self {
        match error {
            Error::InUse => Self::InUse,
            Error::Full => Self::Full,
            Error::NewerApp => Self::NewerApp,
            _ => Self::System,
        }
    }

    /// Whether it may be over in a second.
    pub(crate) fn passes(self) -> bool {
        matches!(self, Self::Keys | Self::InUse | Self::System)
    }
}

/// The page with what the screen has of it.
pub(crate) struct AppPage {
    facts: AppFacts,
    taken: Option<AppFacts>,
    revision: u64,
}

impl AppPage {
    pub fn new() -> Self {
        Self {
            facts: AppFacts {
                stage: Stage::Starting,
                computers: Vec::new(),
                lacks: Vec::new(),
                has_vault_hold: false,
                storage_full: false,
                lost: None,
                joining: None,
                own_device: None,
                own_name: None,
                account_address: None,
                account_computers: None,
                unfinished: Vec::new(),
                offer: None,
                offers_demo: false,
                leaving: None,
                removal: RemovalFacts::default(),
                adding: AddingFacts::default(),
                account_trouble: None,
                signed_out: None,
                alerts_cant_reach: false,
                untold: Vec::new(),
                waits: None,
                departure_work: None,
                settled: Vec::new(),
                done: Vec::new(),
                told: AllTold::default(),
            },
            taken: None,
            revision: 0,
        }
    }

    pub fn facts(&self) -> &AppFacts {
        &self.facts
    }

    pub fn change(&mut self) -> &mut AppFacts {
        &mut self.facts
    }

    /// Works out [`AppFacts::offers_demo`] from the other facts, after any of them may have changed.
    pub fn look_at_the_demo(&mut self, computers: Computers) {
        use phone_join::Page::SignIn;
        let facts = &mut self.facts;
        facts.offers_demo = computers == Computers::Real
            && facts.stage == Stage::SignedOut
            && facts.leaving.is_none()
            && matches!(
                facts.joining,
                Some(SignIn {
                    under_way: None,
                    ..
                })
            );
    }

    pub fn has_news(&self) -> bool {
        self.taken.as_ref() != Some(&self.facts)
    }

    pub fn take(&mut self) -> Option<Batch> {
        if !self.has_news() {
            return None;
        }
        self.taken = Some(self.facts.clone());
        self.revision += 1;
        Some(Batch {
            view: View::App,
            revision: self.revision,
            content: Content::App(Box::new(self.facts.clone())),
        })
    }

    pub fn start_over(&mut self) {
        self.taken = None;
    }
}

/// The stage of an app whose store is open.
pub(crate) fn stage_of(membership: &Membership) -> Stage {
    if !membership.signed_in {
        Stage::SignedOut
    } else if membership.computers.is_empty() {
        Stage::NoComputer
    } else {
        Stage::Ready
    }
}
