//! How a chat is read: which calls go to the services for what [`phone_chat`] asks, and what their answers mean to it.
//!
//! This is the only place in the loop that knows it. [`order`] is the way out and [`event`] the way back. Both only change the
//! form: what is asked, how often and what an answer means is decided in [`phone_chat`].

use phone_changes::Answer;
use phone_chat::{Event, Failure, Number, Order, Service, held_for_restore, refused};
use phone_link::ComputerId;
use phone_views::{ComputerKey, Millis};
use phone_wire::operations::{self, Kind};
use phone_wire::services::{AFT, ENTORHINAL, MAGIC_CONTEXT, OCCIPITAL, PREFRONTAL};
use serde_json::Value;

use super::{ChatOrder, ChatRefusal, ChatReport};
use crate::calls::Call;
use crate::driver::{ChangeEnd, SessionId, UnknownCause};

/// A call that changes something on a computer. The driver takes it only through its record of changes, and not as a question.
pub(crate) struct ChatChange {
    /// The answer belongs to this number.
    pub number: Number,
    pub computer: ComputerKey,
    pub call: Call,
    pub time: Millis,
}

/// Whether the chat wants to have something changed, and what.
pub(super) fn change(
    order: &Order,
    key: impl Fn(ComputerId) -> Option<ComputerKey>,
) -> Option<ChatChange> {
    let Order::Ask {
        number,
        computer,
        request,
        patience,
        ..
    } = order
    else {
        return None;
    };
    let call = call(request.service, request.operation, &request.params);
    let is_change = operations::kind_of(call.service, call.operation) == Some(Kind::Change);
    is_change.then_some(ChatChange {
        number: *number,
        computer: key(*computer)?,
        call,
        time: *patience,
    })
}

/// What the end of such a change says to the chat, as if it were the answer to a question.
pub(crate) fn end_of_change(number: Number, end: ChangeEnd) -> ChatReport {
    let lost = |why: String| ChatReport::Answered(number, Err(ChatRefusal::WayLost(why)));
    match end {
        ChangeEnd::Ran(Answer::Body(body)) => ChatReport::Answered(number, Ok(body)),
        ChangeEnd::Ran(Answer::Refused {
            code,
            detail,
            message,
        }) => {
            let refusal = ChatRefusal::Service {
                code,
                message: message.unwrap_or_default(),
                detail: detail.and_then(|detail| serde_json::from_slice(&detail).ok()),
            };
            ChatReport::Answered(number, Err(refusal))
        }
        ChangeEnd::Unknown(UnknownCause::DeadlinePassed) => ChatReport::TooSlow(number),
        ChangeEnd::DidNotRun(_) => ChatReport::DidNotRun(number),
        // It has run, and asked once more its answer would be too long again. So the chat hears a refusal. The
        // messages that the chat shows then say whether it was done.
        ChangeEnd::Unknown(UnknownCause::AnswerLeftOut) => {
            let refusal = ChatRefusal::Service {
                code: "fed_body_too_large".to_owned(),
                message: String::new(),
                detail: None,
            };
            ChatReport::Answered(number, Err(refusal))
        }
        // Asking once more does no harm: what is taken back twice is gone all the same.
        ChangeEnd::Unknown(why) => lost(format!("{why:?}")),
    }
}

/// What the driver has to do for this. `None` if it's for a computer that isn't paired any more, or not for a driver.
pub(super) fn order(
    order: Order,
    key: impl Fn(ComputerId) -> Option<ComputerKey>,
) -> Option<ChatOrder> {
    Some(match order {
        Order::Ask {
            number,
            computer,
            session,
            request,
            patience,
        } => ChatOrder::Call {
            number,
            computer: key(computer)?,
            session: SessionId(session),
            call: call(request.service, request.operation, &request.params),
            patience,
        },
        Order::Forget(number) => ChatOrder::Forget(number),
        Order::Watch {
            number,
            computer,
            session,
            service,
            operation,
            params,
        } => ChatOrder::Watch {
            number,
            computer: key(computer)?,
            session: SessionId(session),
            call: call(service, operation, &params),
        },
        Order::Close(number) => ChatOrder::Close(number),
        Order::Load { .. } | Order::Keep(_) | Order::Cards(_) => return None,
    })
}

/// What this report says to the chat.
pub(super) fn event(report: ChatReport) -> Event {
    match report {
        ChatReport::Answered(number, result) => Event::Answer {
            number,
            result: result.map_err(meaning),
        },
        ChatReport::TooSlow(number) => Event::TooSlow { number },
        ChatReport::DidNotRun(number) => Event::DidNotRun { number },
        ChatReport::WatchStands(number) => Event::WatchStands { number },
        ChatReport::Notice(number, body) => Event::Notice { number, body },
        ChatReport::WatchEnded(number, result) => Event::WatchEnded {
            number,
            result: result.map_err(meaning),
        },
    }
}

fn call(service: Service, operation: &'static str, params: &Value) -> Call {
    Call {
        service: match service {
            Service::Entorhinal => ENTORHINAL,
            Service::Occipital => OCCIPITAL,
            Service::CodeTools => AFT,
            Service::MagicContext => MAGIC_CONTEXT,
            Service::Prefrontal => PREFRONTAL,
        },
        operation,
        params: params.to_string(),
    }
}

/// What a refusal says to the chat. It keeps the words of a computer that is being brought back from a backup, because the chat has a sentence
/// for that. Every other computer that can't reach its service has only lost the way.
fn meaning(refusal: ChatRefusal) -> Failure {
    match refusal {
        ChatRefusal::Service {
            code,
            message,
            detail,
        } => refused(code, message, detail),
        ChatRefusal::WayLost(_) => Failure::RouteDead,
        ChatRefusal::NotThere { code, detail, .. } => {
            let failure = refused(code, String::new(), detail.map(|detail| *detail));
            if held_for_restore(&failure) {
                failure
            } else {
                Failure::RouteDead
            }
        }
    }
}
