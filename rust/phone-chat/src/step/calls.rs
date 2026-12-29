//! One call of a tool, as the chat holds it.
//!
//! The shared rules tell the entries of a chat as messages with parts, and name each call by its entry
//! ([`Messages::call`](alfonso_chat::list::messages::Messages::call)). That name stays from the moment in which the call begins.

use alfonso_chat::list::messages::Call as Told;
use alfonso_chat::rows::ending::{ended_note, stored_failed};
use alfonso_chat::rows::tools::{AskTo, Input, row};
use alfonso_chat::rows::{fold, items};
use alfonso_chat::transcript::{Message, Part};

use super::first::Arguments;
use crate::rows::{Call, call_of_input};

/// By what a call is found in its message when that is read whole: such an answer doesn't name entries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Name {
    pub key: Option<String>,
    pub id: Option<String>,
}

impl Name {
    pub fn of(part: &Part) -> Self {
        let key = match part {
            Part::Tool { call_key, .. } => call_key.clone(),
            _ => None,
        };
        Self {
            key,
            id: model_call_id(part).map(str::to_owned),
        }
    }
}

/// With a runner that gives a call no key, its model id still identifies it within the exact stored message.
fn model_call_id(part: &Part) -> Option<&str> {
    let Part::Tool { call_id, .. } = part else {
        return None;
    };
    call_id.as_deref().filter(|id| !id.is_empty())
}

pub(crate) fn tool_of(part: &Part) -> &str {
    match part {
        Part::Tool { tool, .. } => tool,
        _ => "",
    }
}

/// How large its output is.
pub(crate) fn size_of(part: &Part) -> Option<u64> {
    match part {
        Part::Tool { output_bytes, .. } => *output_bytes,
        _ => None,
    }
}

pub(crate) fn is_unanswered(call: &Told) -> bool {
    !call.runs
        && matches!(
            call.part,
            Part::Tool {
                unanswered: Some(_),
                ..
            }
        )
}

/// What the row of a call says that the chat doesn't show as work, such as a question to the person, or that the level leaves
/// out. `name_of` is the name of a Fonso by its id.
/// `ask_to` is whom the questions of the chat go to.
pub(crate) fn own_row(
    call: Told,
    ask_to: &AskTo,
    name_of: &dyn Fn(&str) -> Option<String>,
    language: sentences::Language,
) -> Call {
    let arguments = arguments_of(call.part, call.runs);
    let json = arguments.json.filter(|_| !arguments.is_cut);
    let read = || json.and_then(|json| serde_json::from_str::<Input>(json).ok());
    let input = arguments.input.cloned().or_else(read).unwrap_or_default();
    let (unanswered, began, ended) = match call.part {
        Part::Tool {
            unanswered,
            started_at_ms,
            finished_at_ms,
            ..
        } => (unanswered.as_deref(), *started_at_ms, *finished_at_ms),
        _ => (None, None, None),
    };
    let has_failed = stored_failed(call.part);
    let state = if call.runs {
        Some(items::Trailing::Running { elapsed: None })
    } else {
        ended_note(unanswered, has_failed, language)
    };
    let took = (began.zip(ended)).and_then(|(began, ended)| ended.checked_sub(began));
    let took = took.and_then(|took| i64::try_from(took).ok());
    let mut row = call_of_input(
        row(tool_of(call.part), &input, ask_to, name_of, language),
        state,
        has_failed,
        took.map(|took| fold::lasted(took, language))
            .unwrap_or_default(),
        (began.and_then(|began| i64::try_from(began).ok())).unwrap_or(0),
    );
    row.unanswered = is_unanswered(&call);
    row.call = Some(call.entry.to_owned());
    row
}

pub(crate) fn arguments_of(part: &Part, runs: bool) -> Arguments<'_> {
    match part {
        Part::Tool {
            arguments,
            arguments_truncated,
            input,
            ..
        } => Arguments {
            json: arguments.as_deref(),
            is_cut: *arguments_truncated,
            input: input.as_deref(),
            runs,
        },
        _ => Arguments::default(),
    }
}

/// The call in a message that was read whole. Two that can't be told apart are none.
pub(crate) fn part_of<'a>(message: &'a Message, name: &Name) -> Option<&'a Part> {
    let mut found = message.parts.iter().filter(|part| {
        let Part::Tool { call_key, .. } = part else {
            return false;
        };
        match (&name.key, call_key) {
            (Some(named), Some(key)) => named == key,
            _ => name.id.is_some() && model_call_id(part) == name.id.as_deref(),
        }
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}
