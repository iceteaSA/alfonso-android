//! Timed waits look alike whether the computer or this phone still holds the message.

use alfonso_chat::clock::Zone;
use alfonso_chat::list::shared::{Held, Kind};
use alfonso_chat::transcript::{Awaits, QueuedSend};
use chat_outbox::{ForNow, State, WaitsFor};

use super::{Line, entry_of};
use crate::events::{Millis, Now};

pub(super) fn could_have_one(line: &Line) -> bool {
    matches!(line, Line::Waits(..) | Line::Own(..))
}

/// A recent entry wins over the outbox, which may not have heard that the wait ended yet.
fn read(line: &Line, held: Option<&Held>) -> Option<QueuedSend> {
    let id = entry_of(line.key(), Kind::Person)?;
    if let Some(entry) = held.and_then(|held| held.entry(id)) {
        return QueuedSend::of_entry(entry);
    }
    let Line::Own(_, own) = line else { return None };
    let (reason, since_ms, next_ms, deadline_ms) = match &own.says.state {
        State::Waiting {
            what:
                WaitsFor::Refusal {
                    by: ForNow::AccountLimit,
                    next,
                    ..
                },
            since,
            may_have_arrived: false,
        } => ("account_limit", *since, *next, None),
        State::Taken { awaits: Some(wait) }
            if wait.party == "runner"
                && matches!(wait.reason.as_str(), "account_limit" | "spend_check")
                && wait.without_end.is_none() =>
        {
            (
                wait.reason.as_str(),
                wait.since.unwrap_or(own.written),
                wait.next,
                wait.deadline,
            )
        }
        _ => return None,
    };
    // The local outbox has the same facts as a runner queue, before it gets an entry in the chat's list.
    Some(QueuedSend {
        client_message_id: id.into(),
        state: "queued".into(),
        held: None,
        awaits: Some(Awaits {
            party: "runner".into(),
            reason: Some(reason.into()),
            since_ms,
            next_ms,
            cause: None,
            path: None,
            deadline_ms,
            attempt: None,
            person: None,
            message: None,
        }),
        reason: None,
        ended_at_ms: None,
        runner_code: None,
        retry_after_ms: None,
        cause: None,
        path: None,
        detail: None,
    })
}

pub(super) fn words(
    line: &Line,
    held: Option<&Held>,
    whose: &str,
    now: Now,
    zone: Zone,
    language: sentences::Language,
) -> Option<(String, Option<Millis>)> {
    let send = read(line, held)?;
    let wait = send.awaits.as_ref().filter(|_| send.runner_queued())?;
    // Other waits still use the existing Android status and its actions.
    let at = match (wait.party.as_str(), wait.reason.as_deref()) {
        ("runner", Some("account_limit")) => wait.next_ms,
        ("runner", Some("spend_check")) => wait.deadline_ms,
        ("person", Some("auth_required")) => None,
        _ => return None,
    };
    let line = send.waits(whose, now.real, zone, language)?.line;
    let wake = at.filter(|at| *at > now.real).map(|at| {
        let at = midnight(now.real, zone).map_or(at, |midnight| at.min(midnight));
        now.display.saturating_add(at.saturating_sub(now.real))
    });
    Some((line, wake))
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
