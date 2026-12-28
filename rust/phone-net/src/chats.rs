//! The calls of an open chat and those of the features, which differ only in how they wait for a place. Their watches are in `watches`, with those of the keeper, because a computer has one number of
//! places for all of them.

use std::sync::Arc;

use phone_core::phone_chat::Number;
use phone_core::{Call, ChatReport, Millis, Report};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::computer::{Computer, Session, Shared, deadline, lock, since};
use crate::meanings::{self, NoChatAnswer};
use crate::places::Who;
use crate::readings;
use crate::record::Line;

/// Whose call it is, by a number of the chat or by one of the features.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum CallOf {
    Chat(Number),
    Feature(Number),
}

/// The two ways to stop a call that is under way.
pub(crate) struct Stops {
    /// Nobody waits for it any more.
    given_up: CancellationToken,
    /// It mustn't leave any more. Once it has, this changes nothing.
    taken_back: CancellationToken,
}

impl Stops {
    pub fn gives_up(&self) {
        self.given_up.cancel();
    }

    pub fn takes_back(&self) {
        self.taken_back.cancel();
    }
}

/// Makes a call and reports once, unless the session ends or the call is given up.
pub(crate) fn begin(
    shared: &Arc<Shared>,
    computer: Arc<Computer>,
    session: Arc<Session>,
    its: CallOf,
    call: Call,
    patience: Millis,
) {
    let given_up = CancellationToken::new();
    let taken_back = CancellationToken::new();
    let stops = Stops {
        given_up: given_up.clone(),
        taken_back: taken_back.clone(),
    };
    lock(&session.chats).insert(its, stops);
    let (number, who) = match its {
        CallOf::Chat(number) => (number, Who::Chat),
        CallOf::Feature(number) => (number, Who::Feature),
    };
    let shared = shared.clone();
    let tasks = shared.tasks.clone();
    tasks.spawn(async move {
        let begun = Instant::now();
        let tell = |report: ChatReport| {
            shared.outlet.tell(match its {
                CallOf::Chat(_) => Report::Chat(report),
                CallOf::Feature(_) => Report::Feature(report),
            });
        };
        let place = tokio::select! {
            biased;
            () = session.over() => return,
            () = given_up.cancelled() => return,
            () = taken_back.cancelled() => None,
            place = computer.places.take(who) => Some(place),
        };
        let Some(_place) = place else {
            lock(&session.chats).remove(&its);
            return tell(ChatReport::DidNotRun(number));
        };
        let answer = async {
            // The library leaves out the time in which a long answer arrives, so the patience is measured there.
            let time = deadline(patience);
            #[cfg(feature = "traffic")]
            let ticket = match its {
                CallOf::Chat(number) => crate::TrafficTicket::Chat(number.0),
                CallOf::Feature(number) => crate::TrafficTicket::Feature(number.0),
            };
            meanings::chat_answer(
                readings::call(
                    &shared,
                    &session.wire,
                    &call,
                    time,
                    #[cfg(feature = "traffic")]
                    Some((computer.number, ticket)),
                )
                .await,
                &computer.key,
                call.service,
            )
        };
        let result = tokio::select! {
            biased;
            () = session.over() => return,
            () = given_up.cancelled() => return,
            result = answer => result,
        };
        lock(&session.chats).remove(&its);
        // A call of a session that has died says nothing of its own. Its end is what counts.
        let is_session_over = match &result {
            Err(NoChatAnswer::SessionOver) => true,
            Err(NoChatAnswer::TooSlow | NoChatAnswer::WayLost(_)) => session.is_closed(),
            _ => false,
        };
        shared.note(Line::Called {
            computer: computer.number,
            operation: call.operation,
            end: match &result {
                Ok(_) => "Answered",
                Err(_) if is_session_over => "SessionOver",
                Err(NoChatAnswer::Refused(_)) => "Refused",
                Err(NoChatAnswer::TooSlow) => "TooSlow",
                Err(_) => "Failed",
            }
            .to_owned(),
            took: since(begun),
        });
        if is_session_over {
            return session.lose();
        }
        let report = match result {
            Ok(body) => ChatReport::Answered(number, Ok(body)),
            Err(NoChatAnswer::TooSlow) => ChatReport::TooSlow(number),
            Err(NoChatAnswer::Refused(why) | NoChatAnswer::WayLost(why)) => {
                ChatReport::Answered(number, Err(why))
            }
            Err(NoChatAnswer::SessionOver) => return session.lose(),
        };
        tell(report);
    });
}
