//! What goes in, and what comes out besides the pages.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};

use crate::{rows::ShortList, wire::Unexpected};

/// The two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that only runs forward, also while the phone sleeps. On Android `CLOCK_BOOTTIME`. Readings are scheduled and
    /// their ages measured on this clock.
    pub steady: Millis,
    /// The time of day in Unix milliseconds, for dates and times reported by computers. It can jump.
    pub real: Millis,
}

/// Which question or watch something belongs to. Each number is given out once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub(crate) u64);

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
    /// Its own id, with which the computers speak about each other. `None` while the phone doesn't know it.
    pub machine: Option<Arc<str>>,
    /// It says that it knows the smaller questions for this page. One that doesn't say so refuses them.
    pub has_small_answers: bool,
}

/// A project, as far as this page needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// Its id.
    pub id: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
    /// The name of its workspace.
    pub workspace: Option<Arc<str>>,
}

/// A sign-in that charges per use, as the Credential Vault lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignIn {
    /// Its id in the vault.
    pub id: Arc<str>,
    /// The id of its provider, for the picture.
    pub provider: Arc<str>,
    /// The name of its provider.
    pub name: Arc<str>,
    /// What the person has called this one, if there are several.
    pub label: Option<Arc<str>>,
}

/// Something that has happened.
///
/// Each list replaces the one before, and is to be said at the start and whenever it changes, also while the page isn't shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The paired computers, in the order of pairing. One that is gone takes everything with it that it said.
    Computers(Vec<Computer>),
    /// The Fonsos with their names.
    Fonsos(Vec<(FonsoId, Arc<str>)>),
    /// The projects.
    Projects(Vec<Project>),
    /// The workspaces, by their ids, with their names.
    Workspaces(Vec<(Arc<str>, Arc<str>)>),
    /// The sign-ins that the vault lists.
    SignIns(Vec<SignIn>),
    /// The names of all providers that the app knows, by their ids. A key that the vault doesn't list is called by them.
    Providers(Vec<(Arc<str>, Arc<str>)>),
    /// The approvals that wait for the person, each with its computer. Only those have something to open.
    Cards(Vec<(ComputerKey, Arc<str>)>),
    /// The page, or the check over it, is in front now, or not any more. Without it nothing is read. It's `false` also when the app
    /// goes to the back with the page open, and what was unfolded and chosen stays.
    Front(bool),
    /// The person has left the page for good. The next time it begins folded, and without a chosen Fonso.
    Left,
    /// There is a new session with this computer. What was open in the last one is over.
    Session(ComputerKey),
    /// The person has pulled the page down to read everything anew.
    Pulled,
    /// The person has opened or closed the rows of those who haven't spent this month.
    Unfold(ShortList, bool),
    /// The check is for this Fonso, or for none yet.
    CheckFonso(Option<FonsoId>),
    /// The check is for the Fonso in this project, or in none.
    CheckProject(Option<Arc<str>>),
    /// An [`Order::Ask`] has ended. Each does so once, unless there was an [`Order::Forget`] for it or a new session.
    Ended(Number, End),
    /// A watch stands.
    WatchStands(Number),
    /// A watch has brought this.
    Notice(Number, Vec<u8>),
    /// A watch is over, or was refused.
    WatchEnded(Number),
    /// The moment of [`Budgets::wake_at`](crate::Budgets::wake_at) has come.
    Tick,
}

/// How a question has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// With this answer.
    Answer(Vec<u8>),
    /// The computer has refused it with this code. An operation that isn't in its list at all is refused with `unknown_method`.
    Refused(String),
    /// There was no answer in the time that the order has named. A computer without a session is waited for as long.
    NoAnswer,
}

/// Something to do. All calls go to the service [`ASTROCYTE`](crate::ASTROCYTE).
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "the page waits for its end"]
pub enum Order {
    /// Ask a computer. It ends with an [`Event::Ended`].
    Ask {
        /// For the end.
        number: Number,
        /// The computer.
        computer: ComputerKey,
        /// The operation.
        operation: &'static str,
        /// Its parameters, as JSON.
        params: String,
        /// How long the answer is waited for.
        patience: Millis,
    },
    /// Nobody waits for this answer any more.
    Forget(Number),
    /// Open a watch.
    Watch {
        /// For everything that comes of it.
        number: Number,
        /// The computer.
        computer: ComputerKey,
        /// The operation.
        operation: &'static str,
        /// Its parameters, as JSON.
        params: String,
    },
    /// Close a watch.
    Close(Number),
}

/// What an event leads to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[must_use = "it has orders"]
pub struct Output {
    /// What to do, in this order.
    pub orders: Vec<Order>,
    /// An answer of this computer couldn't be read, for the record. It quotes nothing.
    pub unexpected: Option<(ComputerKey, Unexpected)>,
}
