//! Readings and looks: calls that change nothing.

use std::sync::Arc;
use std::time::Duration;

use cortexkit_fed_client::{ClientStore as _, OriginCallError, OriginSession, Terminal};
use fed_core::frame::CallSurface;
use futures_util::StreamExt as _;
use futures_util::stream::FuturesUnordered;
use phone_core::{Call, LookNumber, Millis, ReadingId, Report, Said, SessionId};
use phone_store::{ExactPairing, PairingBinding};
use phone_wire::COMPUTER_PAGE_READ;
use phone_wire::services::CALLOSUM;
use tokio::time::{Instant, timeout_at};
use tokio_util::sync::CancellationToken;

use crate::computer::{Computer, Session, Shared, body_of, deadline, lock, since};
use crate::meanings::{self, NoAnswer};
use crate::places::Who;
use crate::record::Line;

/// The only place where a call that changes nothing is handed to the library.
///
/// The library measures the time from here on, without the time in which a long answer arrives. So there is no other clock around
/// a call.
pub(crate) async fn call(
    shared: &Shared,
    wire: &OriginSession,
    call: &Call,
    time: u64,
    #[cfg(feature = "traffic")] measured: Option<(crate::ComputerNumber, crate::TrafficTicket)>,
) -> Result<Terminal, OriginCallError> {
    let body = body_of(call);
    #[cfg(feature = "traffic")]
    let measuring = shared
        .traffic
        .as_ref()
        .zip(measured)
        .map(|(observe, measured)| {
            crate::traffic::Question::begins(observe, measured, call, body.len())
        });
    let result = (shared.library)
        .call_unary(wire, call.service, CallSurface::Management, body, time)
        .await;
    #[cfg(feature = "traffic")]
    if let Some(mut measuring) = measuring {
        measuring.answered(&result);
    }
    result
}

/// Makes all calls of a reading and reports once: all answers, or the first end without one, or nothing at all when the
/// session ends or the reading is given up.
pub(crate) fn begin(
    shared: &Arc<Shared>,
    computer: &Arc<Computer>,
    session: Arc<Session>,
    reading: ReadingId,
    calls: Vec<Call>,
    patience: Millis,
) {
    let given_up = CancellationToken::new();
    lock(&session.readings).insert(reading, given_up.clone());
    let (shared, computer) = (shared.clone(), computer.clone());
    let tasks = shared.tasks.clone();
    tasks.spawn(async move {
        let begun = Instant::now();
        let operation = calls.first().map_or("", |call| call.operation);
        let answers = read(
            &shared,
            &computer,
            &session,
            &calls,
            deadline(patience),
            #[cfg(feature = "traffic")]
            reading,
        );
        let result = tokio::select! {
            biased;
            () = session.over() => return,
            () = given_up.cancelled() => return,
            result = answers => result,
        };
        // Before the report, because the next page comes with the same number.
        lock(&session.readings).remove(&reading);
        // When the session has died, only that is reported. A failure of each reading before it would look as if nothing
        // had been open at the end.
        let is_session_over = matches!(result, Err(NoAnswer::SessionOver))
            || matches!(result, Err(NoAnswer::Failed | NoAnswer::TooSlow)) && session.is_closed();
        shared.note(Line::Called {
            computer: computer.number,
            operation,
            end: match &result {
                Ok(_) => "Answered".to_owned(),
                Err(_) if is_session_over => "SessionOver".to_owned(),
                // The code and reason may contain private text. Record only the refusal category.
                Err(NoAnswer::Refused(refusal, ..)) => format!("Refused({refusal:?})"),
                Err(end) => format!("{end:?}"),
            },
            took: since(begun),
        });
        if is_session_over {
            return session.lose();
        }
        shared.outlet.tell(match result {
            Ok(answers) => Report::Answered(reading, answers),
            Err(NoAnswer::Refused(refusal, code, why)) => {
                Report::Refused(reading, refusal, code, why)
            }
            Err(NoAnswer::TooSlow) => Report::TooSlow(reading),
            Err(NoAnswer::Failed | NoAnswer::SessionOver) => Report::Failed(reading),
        });
    });
}

/// All answers in the order of the calls. With the first call that brings none, the others are given up, and the library
/// tells the computer so.
async fn read(
    shared: &Shared,
    computer: &Computer,
    session: &Session,
    calls: &[Call],
    time: u64,
    #[cfg(feature = "traffic")] reading: ReadingId,
) -> Result<Vec<Vec<u8>>, NoAnswer> {
    let mut open: FuturesUnordered<_> = (calls.iter().enumerate())
        .map(|(index, its)| async move {
            let _place = computer.places.take(Who::Reading).await;
            let result = call(
                shared,
                &session.wire,
                its,
                time,
                #[cfg(feature = "traffic")]
                Some((computer.number, crate::TrafficTicket::Read(reading, index))),
            )
            .await;
            (index, meanings::answer(result))
        })
        .collect();
    let mut answers = vec![Vec::new(); calls.len()];
    while let Some((index, answer)) = open.next().await {
        answers[index] = answer?;
    }
    Ok(answers)
}

/// Makes a look or a fetch and reports once, unless it's given up. Without a session, or when that ends, there's no answer. `who`
/// says how it waits for its place.
pub(crate) fn look(
    shared: &Arc<Shared>,
    computer: Arc<Computer>,
    look: LookNumber,
    call: Call,
    time: Millis,
    who: Who,
    session: Option<SessionId>,
) {
    let given_up = CancellationToken::new();
    lock(&shared.looks).insert(look, given_up.clone());
    let shared = shared.clone();
    let tasks = shared.tasks.clone();
    tasks.spawn(async move {
        let begun = Instant::now();
        let answer = tokio::select! {
            biased;
            () = given_up.cancelled() => return,
            answer = look_for(&shared, &computer, &call, deadline(time), who, session, #[cfg(feature = "traffic")] look) => answer,
        };
        lock(&shared.looks).remove(&look);
        let not_sent = answer.is_err();
        let (answer, session) = answer.ok().flatten().unzip();
        shared.note(Line::Called {
            computer: computer.number,
            operation: call.operation,
            end: match &answer {
                Some(Said::Body(_)) => "Answered",
                Some(Said::Refused { .. }) => "Refused",
                None => "NoAnswer",
            }
            .to_owned(),
            took: since(begun),
        });
        let report = if not_sent {
            Report::LookNotSent(look)
        } else {
            Report::Looked(look, answer, session)
        };
        shared.outlet.tell(report);
    });
}

struct NotSent;

async fn look_for(
    shared: &Shared,
    computer: &Computer,
    its: &Call,
    time: u64,
    who: Who,
    session: Option<SessionId>,
    #[cfg(feature = "traffic")] look: LookNumber,
) -> Result<Option<(Said, SessionId)>, NotSent> {
    let pairing_page =
        session.is_some() && its.service == CALLOSUM && its.operation == COMPUTER_PAGE_READ;
    let before_send = if session.is_some() {
        Err(NotSent)
    } else {
        Ok(None)
    };
    // A replacement session may already be installed before the work loop hears SessionUp.
    // Identify the wire we actually use, not the one current when the order was issued or the reply delivered.
    let current = match session {
        Some(asked_in) => computer.session_with(asked_in),
        None => computer.session(),
    };
    let Some(session) = current else {
        return before_send;
    };
    let until = Instant::now() + Duration::from_millis(time);
    let mut handed_to_wire = false;
    let result = async {
        // The wait for a place counts, too: afterwards nobody needs the answer.
        let _place = timeout_at(until, computer.places.take(who)).await.ok()?;
        if pairing_page {
            // The local pairing may have changed while this look waited, even on a live session.
            let number = session.pairing?;
            let peer = computer.peer;
            let check = shared.with_store(move |store| {
                let Ok(identity) = store.local_identity() else {
                    return false;
                };
                matches!(
                    store.pairing_binding(&ExactPairing {
                        file_name: identity.incarnation,
                        computer: peer,
                        number,
                    }),
                    Ok(PairingBinding::Missing)
                )
            });
            let binding_missing = timeout_at(until, check).await.ok()??;
            if !binding_missing || Instant::now() >= until {
                return None;
            }
            computer.session_with(session.id)?;
        }
        let left = until.saturating_duration_since(Instant::now());
        let left = deadline(left.as_millis().try_into().unwrap_or(Millis::MAX));
        handed_to_wire = true;
        Some(
            call(
                shared,
                &session.wire,
                its,
                left,
                #[cfg(feature = "traffic")]
                Some((computer.number, crate::TrafficTicket::Look(look.0))),
            )
            .await,
        )
    };
    let result = tokio::select! {
        biased;
        () = session.over() => None,
        result = result => result,
    };
    let Some(result) = result else {
        return if handed_to_wire {
            Ok(None)
        } else {
            before_send
        };
    };
    if let Err(OriginCallError::SessionClosed) = result {
        session.lose();
    }
    Ok(meanings::look(result).map(|answer| (answer, session.id)))
}
