//! What a person reads of a command: codes, numbers and names. The sentences are those of the screen.

use std::cmp::Reverse;
use std::sync::Arc;

use crate::events::Millis;
use crate::shell::Shell;

/// So long a command may print nothing before it's called quiet.
const QUIET_AFTER: Millis = 60_000;

/// One command, for the list. Two rows that are equal look the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellRow {
    /// Its name. No other row has the same.
    pub task: Arc<str>,
    /// What the Fonso says that it's for. None when it has said nothing: then the command stands in its place.
    pub title: Option<Arc<str>>,
    /// The command on one line. Its secrets are masked, and one that Agent Foundational Toolkit has cut ends with "…".
    pub command: Arc<str>,
    /// Who has started it.
    pub who: Who,
    /// Where it runs.
    pub place: Place,
    /// How it stands.
    pub how: How,
    /// When it began, in milliseconds since 1970.
    pub began: i64,
    /// When it ended, if it's over and Agent Foundational Toolkit knows it.
    pub ended: Option<i64>,
}

/// Who has started a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// The Fonso itself.
    Fonso,
    /// One of its workers. What the work is called is known where the work is listed, by one of these.
    Worker {
        /// The work.
        execution: Option<Arc<str>>,
        /// The session of the worker.
        session: Option<Arc<str>>,
    },
}

/// Where a command runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On the computer itself.
    Computer,
    /// On a build server. None for a phase that this version doesn't know.
    BuildServer(Option<Phase>),
}

/// How far a command is on its way through a build server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// It's being sent there.
    Sending,
    /// No server is free yet.
    WaitsForServer,
    /// It's in the line.
    Queued,
    /// It runs.
    Running,
    /// It's done.
    Done,
}

/// How a command stands. All moments are in milliseconds since 1970, and the screen counts from them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// It runs, and has printed something in the last minute.
    Running {
        /// Since when it runs.
        since: i64,
    },
    /// It runs, and has printed nothing for a minute or longer.
    Quiet {
        /// When it has last printed something. When it never has, its beginning.
        since: i64,
    },
    /// "Waiting to start".
    Waiting,
    /// It isn't over, and this version has no word for how it stands.
    Open,
    /// It has ended with this code. Everything but zero is red.
    Exit(i64),
    /// A signal has ended it.
    Signal(i64),
    /// It has ended by itself, and nobody knows with which code.
    Finished,
    /// Its time was over.
    TimedOut,
    /// Somebody has stopped it who isn't the person.
    Stopped,
    /// The person has stopped it, on this device or on another one.
    StoppedByYou,
    /// Nobody knows what became of it.
    Lost,
    /// It's over, and this version has no word for how.
    Ended,
}

impl How {
    /// Whether it's over.
    pub fn is_over(self) -> bool {
        !matches!(
            self,
            Self::Running { .. } | Self::Quiet { .. } | Self::Waiting | Self::Open
        )
    }

    /// Whether it's drawn in red.
    pub fn is_red(self) -> bool {
        matches!(self, Self::Exit(code) if code != 0)
    }

    /// `at` is the time of day at which this was surely so.
    pub(crate) fn of(shell: &Shell, at: i64) -> Self {
        if shell.has_ended {
            return Self::ended(shell);
        }
        match shell.state.as_str() {
            "running" => {
                let since = last_sign(shell);
                if at.saturating_sub(since) >= QUIET_AFTER {
                    Self::Quiet { since }
                } else {
                    Self::Running { since: shell.began }
                }
            }
            "queued" => Self::Waiting,
            _ => Self::Open,
        }
    }

    fn ended(shell: &Shell) -> Self {
        let why = shell.end.why.as_deref();
        match why {
            // A stop that nobody could confirm has the person's name on it, too.
            Some("lost") => Self::Lost,
            _ if shell.stopped_by.as_deref() == Some("person") => Self::StoppedByYou,
            Some("exited") => match (shell.end.code, shell.end.signal) {
                (Some(code), _) => Self::Exit(code),
                (None, Some(signal)) => Self::Signal(signal),
                (None, None) => Self::Finished,
            },
            Some("timed_out") => Self::TimedOut,
            Some("killed" | "cancelled" | "folder_access_revoked") => Self::Stopped,
            _ => Self::Ended,
        }
    }
}

fn last_sign(shell: &Shell) -> i64 {
    shell.printed_at.unwrap_or(shell.began)
}

/// At which time of day this command becomes quiet, if it prints nothing until then. None for one that is over, waits, or is
/// quiet already.
pub(crate) fn quiet_at(shell: &Shell, at: i64) -> Option<i64> {
    let is_running = matches!(How::of(shell, at), How::Running { .. });
    is_running.then(|| last_sign(shell).saturating_add(QUIET_AFTER))
}

impl ShellRow {
    pub(crate) fn of(shell: &Shell, at: i64) -> Self {
        let title = shell.title.as_deref().map(on_one_line);
        let mut command = on_one_line(&shell.command);
        if shell.is_command_cut {
            command.push('…');
        }
        Self {
            task: shell.task.as_str().into(),
            title: title.filter(|title| !title.is_empty()).map(Into::into),
            command: command.into(),
            who: if shell.holder.is_fonso {
                Who::Fonso
            } else {
                Who::Worker {
                    execution: shell.holder.execution.as_deref().map(Into::into),
                    session: shell.session.as_deref().map(Into::into),
                }
            },
            place: if shell.is_remote {
                Place::BuildServer(shell.phase.as_deref().and_then(phase))
            } else {
                Place::Computer
            },
            how: How::of(shell, at),
            began: shell.began,
            ended: shell.end.at.filter(|_| shell.has_ended),
        }
    }

    /// How long it has taken, in milliseconds, once it's over. An end before the beginning is a mistake and not a short command.
    pub fn took(&self) -> Option<Millis> {
        let took = self.ended?.checked_sub(self.began)?;
        (took >= 0).then_some(took)
    }

    /// By this the list is ordered: what isn't over first, then what is, each the newest first.
    pub(crate) fn order(&self) -> impl Ord + use<> {
        let is_over = self.how.is_over();
        let at = self.ended.filter(|_| is_over).unwrap_or(self.began);
        (is_over, Reverse(at), self.task.clone())
    }
}

fn on_one_line(text: &str) -> String {
    let lines = text.split(['\n', '\r']).map(str::trim);
    let lines: Vec<&str> = lines.filter(|line| !line.is_empty()).collect();
    lines.join(" ")
}

fn phase(word: &str) -> Option<Phase> {
    Some(match word {
        "submitting" => Phase::Sending,
        "waiting_on_runner" => Phase::WaitsForServer,
        "queued" => Phase::Queued,
        "running" => Phase::Running,
        "ended" => Phase::Done,
        _ => return None,
    })
}
