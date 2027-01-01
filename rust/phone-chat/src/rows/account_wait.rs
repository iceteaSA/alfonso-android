//! Timed waits look alike whether the computer or this phone still holds the message.

use alfonso_chat::clock::Zone;
use alfonso_chat::list::shared::{Held, Kind};
use alfonso_chat::transcript::{AccountLimitReset, QueuedSend};

use super::{Line, entry_of};
use crate::events::{Millis, Now};

pub(super) fn could_have_one(line: &Line) -> bool {
    matches!(line, Line::Waits(..) | Line::Own(..))
}

/// A watched entry supplies the complete line. For a local refusal we add
/// only the reset so the outbox keeps its own reason and formatted retry time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Timed {
    Watched(String),
    Reset(String),
}

impl Timed {
    pub(super) fn watched(&self) -> Option<&str> {
        match self {
            Self::Watched(line) => Some(line),
            Self::Reset(_) => None,
        }
    }
}

/// A recent chat entry has the computer's own wording. A local message has its own sentence pieces.
fn read(line: &Line, held: Option<&Held>) -> Option<QueuedSend> {
    let id = entry_of(line.key(), Kind::Person)?;
    QueuedSend::of_entry(held?.entry(id)?)
}

pub(super) fn words(
    line: &Line,
    held: Option<&Held>,
    whose: &str,
    now: Now,
    zone: Zone,
    language: sentences::Language,
) -> Option<(Timed, Option<Millis>)> {
    let display = |at: Millis| now.display.saturating_add(at.saturating_sub(now.real));
    let send = read(line, held);
    if let Line::Own(_, own) = line
        && !send.as_ref().is_some_and(QueuedSend::runner_queued)
    {
        let reset = AccountLimitReset::from_pool_time(own.says.state.account_reset_at_ms()?)?;
        let line = reset.sentence(now.real, zone, language)?;
        return Some((
            Timed::Reset(line),
            reset.next_wake(now.real, zone).map(display),
        ));
    }
    let send = send?;
    let wait = send.awaits.as_ref().filter(|_| send.runner_queued())?;
    // Other waits still use the existing Android status and its actions.
    let at = match (wait.party.as_str(), wait.reason.as_deref()) {
        ("runner", Some("account_limit" | "account_free")) => wait.next_ms,
        ("runner", Some("spend_check")) => wait.deadline_ms,
        ("person", Some("auth_required")) => None,
        _ => return None,
    };
    let line = send.waits(whose, now.real, zone, language)?.line;
    let reset = send
        .account_limit_reset()
        .and_then(|it| it.next_wake(now.real, zone));
    let wake = at
        .into_iter()
        .chain(reset)
        .filter(|at| *at > now.real)
        .min()
        .map(|at| {
            let at = midnight(now.real, zone).map_or(at, |midnight| at.min(midnight));
            display(at)
        });
    Some((Timed::Watched(line), wake))
}

/// A retry tomorrow is named with its day, until that day begins.
fn midnight(now: Millis, zone: Zone) -> Option<Millis> {
    let tomorrow = zone.at(now)?.date_naive().succ_opt()?;
    let start = tomorrow.and_hms_opt(0, 0, 0)?;
    // A zone can skip its first hour. Wake at its first representable hour instead.
    (0..24)
        .filter_map(|hour| start.date().and_hms_opt(hour, 0, 0))
        .find_map(|time| time.and_local_timezone(zone).earliest())
        .map(|time| time.timestamp_millis())
}
