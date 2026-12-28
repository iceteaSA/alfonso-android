//! What goes in and what comes out.

use std::sync::Arc;

pub use phone_link::{ComputerId, Millis};
pub use phone_merge::Now;
use serde_json::Value;

/// A call, a watch or a stop of this crate. Numbers go up and are never used twice, so an answer to something that was given up
/// is told from the one that is waited for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub u64);

/// A session with a computer, by the number that the driver has given it. An order names the one that it's for, because
/// the session may change while the order is on its way.
pub type Session = u64;

/// Whose commands the list has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Choice {
    /// "This Fonso": those that it has started itself.
    #[default]
    Own,
    /// "With workers": those of its workers, too.
    WithWorkers,
}

/// Something that has happened.
#[derive(Clone, Debug)]
pub enum Event {
    /// The tab with the commands of this Fonso is in front.
    Opened {
        /// The Fonso, by its id.
        fonso: Arc<str>,
        /// The computer that has it. None while nobody knows.
        at: Option<ComputerId>,
    },
    /// Another tab of the same page is in front. The list and its number stay, and nothing is asked for them.
    Hidden,
    /// The page with the tabs was left. The list goes, and so does its number.
    Left,
    /// The Fonso is on this computer now. None while nobody knows: what is here stays until it's known.
    Moved {
        /// The Fonso.
        fonso: Arc<str>,
        /// The computer.
        at: Option<ComputerId>,
    },
    /// The person chooses whose commands they see. It counts for every Fonso, and the caller keeps it for the next start of
    /// the app. The choice stands above the list, so a page of a command that is still open is closed by it.
    Chosen(Choice),
    /// A tap on a row opens the page of the command.
    OpenShell(Arc<str>),
    /// That page was closed.
    CloseShell,
    /// The person has held "Stop" on that page.
    Stop,
    /// There is a session with a computer, or none any more. Whatever was asked or watched in the last one is over without a
    /// report. The end of a stop is told all the same.
    Session {
        /// The computer.
        computer: ComputerId,
        /// The session.
        session: Option<Session>,
    },
    /// Whether a computer answers, as the keeper of the connections has decided. One with a new session does until this says
    /// otherwise.
    Answers {
        /// The computer.
        computer: ComputerId,
        /// Whether it answers.
        answers: bool,
    },
    /// An [`Order::Ask`] was answered.
    Answer {
        /// The call.
        number: Number,
        /// The body, or why there is none.
        result: Result<Vec<u8>, Failure>,
    },
    /// An [`Order::Ask`] got no answer in the time that it has named, and the driver has ended it.
    TooSlow(Number),
    /// A watch has brought something.
    Notice {
        /// The watch.
        number: Number,
        /// The body.
        body: Vec<u8>,
    },
    /// A watch is over, or was refused.
    WatchEnded {
        /// The watch.
        number: Number,
        /// How it ended.
        result: Result<(), Failure>,
    },
    /// What became of an [`Order::Stop`].
    StopEnded {
        /// The stop.
        number: Number,
        /// Its end.
        end: StopEnd,
    },
    /// The app comes to the front.
    Front,
    /// The app goes to the back. Nothing is asked or watched any more, and everything that is here stays.
    Back,
    /// The moment that [`Pages::wake_at`](crate::Pages::wake_at) has named has come.
    Tick,
}

/// Why a call or a watch brought nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The service, or the computer in its place, has refused it with this code.
    Refused(String),
    /// The way there was lost, or there was none.
    Lost,
}

/// How a stop has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopEnd {
    /// The service has answered.
    Answer(Vec<u8>),
    /// The service has refused it with this code.
    Refused(String),
    /// It surely didn't run.
    DidNotRun,
    /// Nobody knows.
    Unknown,
}

/// Something to do at Agent Foundational Toolkit of a computer. The computers call that service `aft`.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Make this call. It only reads.
    Ask {
        /// For the report.
        number: Number,
        /// To which computer.
        computer: ComputerId,
        /// In which session. When that is over, the order is void.
        session: Session,
        /// The operation.
        operation: &'static str,
        /// Its parameters.
        params: Value,
        /// How long it may take.
        patience: Millis,
    },
    /// Nobody waits for this call any more.
    Forget(Number),
    /// Open a watch.
    Watch {
        /// For the reports.
        number: Number,
        /// At which computer.
        computer: ComputerId,
        /// In which session.
        session: Session,
        /// The operation.
        operation: &'static str,
        /// Its parameters.
        params: Value,
    },
    /// Close a watch.
    Close(Number),
    /// Stop a command. It's a change, it waits behind nothing, and it's never sent again by itself. Twice does no harm, so nothing
    /// has to be written down before it leaves.
    Stop {
        /// For the report.
        number: Number,
        /// At which computer.
        computer: ComputerId,
        /// In which session.
        session: Session,
        /// The operation.
        operation: &'static str,
        /// Its parameters.
        params: Value,
        /// How long it may take.
        patience: Millis,
    },
}
