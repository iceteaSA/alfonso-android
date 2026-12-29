//! One entry as its computer has written it down, and a part of the list. Names aren't decided here: they can change later.

use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

use phone_approval::{CardText, Kind, Target};
use phone_merge::Millis;
use serde_json::Value;

use crate::{
    json::{self, Object, Unexpected, answer, id},
    limits,
    rows::{DeviceKind, Effect, What},
    words::one_line,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub id: Arc<str>,
    pub at: Millis,
    pub what: What,
    pub asker: Asker,
    /// The Fonsos that it's for and that didn't ask themselves, each once.
    pub for_whom: Vec<Arc<str>>,
    pub summary: Option<Box<str>>,
    pub title: Option<Box<str>>,
    pub prompt: Option<Box<str>>,
    pub target: Option<Target>,
    pub facts: Vec<Told>,
    pub details: Vec<Told>,
    pub refused: Vec<Told>,
    pub picked: Vec<CardText>,
    pub effect: Effect,
    /// The finished word for the answer.
    pub answer: Option<CardText>,
    /// It was given to last, and not for a single time.
    pub is_standing: bool,
    pub by: AnsweredBy,
    pub is_verified: bool,
    pub is_shortened: bool,
    pub is_whole: bool,
    /// Kept only for display. The fields above are authoritative even if the phrases can't be read.
    pub filed: Option<DisplaySource>,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct DisplaySource(pub Arc<Value>);

impl std::fmt::Debug for DisplaySource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("DisplaySource").finish_non_exhaustive()
    }
}

/// Who asked, in the words of the computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Asker {
    /// The Fonso, also when one of its workers has asked.
    pub fonso: Option<Arc<str>>,
    pub label: Option<Box<str>>,
    pub is_worker: bool,
    pub worker_title: Option<CardText>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    pub label: Option<CardText>,
    pub text: Box<str>,
    pub is_command: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AnsweredBy {
    Person {
        device: Option<Arc<str>>,
        name: Option<Arc<str>>,
        kind: DeviceKind,
        is_removed: bool,
        /// In Alfonso on the computer itself, which has no id of a device.
        is_at_the_computer: bool,
    },
    Fonso(Option<Arc<str>>),
    NotKnown,
}

/// One answer to `consent.history`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Part {
    /// Newest first, each once.
    pub entries: Vec<Arc<Entry>>,
    /// A number for each entry that has no place in the list, because its id or its time can't be read. The same entry has the
    /// same one in another answer.
    pub unreadable: HashSet<u64>,
    /// Where the next part begins. Only this says whether there is one, never the number of entries.
    pub next: Option<Arc<str>>,
    pub names: Vec<(Arc<str>, Arc<str>)>,
    pub served: Option<Millis>,
}

/// The surface that the computer's own Alfonso answers through.
const AT_THE_COMPUTER: &str = "operator_app";

pub(crate) fn read_part(body: &[u8]) -> Result<Part, Unexpected> {
    let mut members = answer(body)?;
    let Some(Value::Array(entries)) = members.remove("entries") else {
        return Err(Unexpected::new("`entries` isn't a list"));
    };
    let next = match members.get("next_before") {
        None | Some(Value::Null) => None,
        // Taken for the end, it would hide everything older without a word.
        Some(next) => {
            Some(id(next).ok_or_else(|| Unexpected::new("`next_before` isn't a cursor"))?)
        }
    };
    let names = members.get("names").and_then(Value::as_object);
    let name = |(fonso, name): (&String, &Value)| {
        let name = phone_permissions::readable(name.as_str()?, limits::NAME)?;
        // A computer that doesn't know the name may put the id there.
        (name != *fonso).then(|| (Arc::from(&**fonso), Arc::from(name)))
    };
    let mut part = Part {
        next,
        names: names.into_iter().flatten().filter_map(name).collect(),
        served: members.get("servedAtMs").and_then(Value::as_i64),
        ..Part::default()
    };
    let mut ids = HashSet::with_capacity(entries.len());
    for value in entries {
        let Some(mut entry) = Entry::read(&value) else {
            let mut number = DefaultHasher::new();
            value.to_string().hash(&mut number);
            part.unreadable.insert(number.finish());
            continue;
        };
        // The lists of several computers are joined by time, so a list without an order can't be shown without a hole.
        if part.entries.last().is_some_and(|last| last.at < entry.at) {
            return Err(Unexpected::new("`entries` aren't in the order of time"));
        }
        if ids.insert(entry.id.clone()) {
            // Partial entries can lose rows from their lists, so their text paths might not match the filed entry.
            if entry.is_whole && value.get("words").is_some_and(Value::is_object) {
                entry.filed = Some(DisplaySource(Arc::new(value)));
            }
            part.entries.push(Arc::new(entry));
        }
    }
    Ok(part)
}

impl Entry {
    /// `None` if it has no place in the list. Everything else that can't be read is only left out.
    fn read(value: &Value) -> Option<Self> {
        let entry = &mut Object::of(value)?;
        let id = entry.id("id")?;
        let at = entry.take("answeredAtMs", Value::as_i64)?;
        let boxed = |text: &str| Box::from(text);
        let what = match entry.text("kind") {
            Some("permission_given") => What::PermissionGiven,
            Some("denial_lifted") => What::DenialLifted,
            Some("permission_removed") => What::PermissionRemoved,
            Some("history_deleted") => What::HistoryDeleted,
            word => What::Request(Kind::from(word.unwrap_or_default().to_owned())),
        };
        let (answer, effect, is_standing) = entry
            .inner("choice", |choice| {
                Some((
                    choice
                        .text("answer")
                        .and_then(|text| one_line(text, limits::ASKED)),
                    choice.text("effect"),
                    choice.is_true("standing"),
                ))
            })
            .unwrap_or_default();
        let was_allowed = entry.text("was") == Some("allow");
        let effect = match (&what, effect) {
            (What::DenialLifted, _) => Effect::AllowedAgain,
            (What::PermissionRemoved, _) if was_allowed => Effect::Revoked,
            (What::PermissionRemoved, _) => Effect::Removed,
            (What::HistoryDeleted, _) => Effect::Deleted,
            (What::Request(_) | What::PermissionGiven, Some("grant")) => Effect::Allowed,
            (What::Request(_), Some("decline")) => Effect::NotAllowed,
            // Of a kind that this version doesn't know.
            (What::Request(_), Some("lift")) => Effect::AllowedAgain,
            (What::Request(_), Some("remove")) => Effect::Removed,
            (What::Request(_), Some("delete")) => Effect::Deleted,
            (What::Request(_) | What::PermissionGiven, _) => Effect::NotKnown,
        };
        let asker = entry
            .inner("subject", |subject| Some(Asker::read(subject)))
            .unwrap_or_default();
        let mut for_whom: Vec<Arc<str>> = Vec::new();
        for fonso in entry.list("about", json::id) {
            if asker.fonso.as_ref() != Some(&fonso) && !for_whom.contains(&fonso) {
                for_whom.push(fonso);
            }
        }
        let mut read = Self {
            id,
            at,
            what,
            asker,
            for_whom,
            summary: entry.text("summary").map(boxed),
            title: entry.text("title").map(boxed),
            prompt: entry.text("prompt").map(boxed),
            target: entry.inner("target", |target| {
                Some(Target {
                    kind: target.text("kind").unwrap_or_default().to_owned(),
                    label: one_line(target.text("label")?, usize::MAX)?,
                    id: target.id("id").map(|id| id.to_string()),
                })
            }),
            facts: entry.list("facts", Told::read),
            details: entry.list("details", Told::read),
            refused: entry.list("refused", Told::read),
            picked: entry.list("picked", picked),
            effect,
            answer,
            is_standing,
            by: entry
                .inner("answeredBy", |by| Some(AnsweredBy::read(by)))
                .unwrap_or(AnsweredBy::NotKnown),
            is_verified: false,
            is_shortened: entry.is_true("shortened"),
            is_whole: true,
            filed: None,
        };
        read.is_verified = entry
            .inner("answeredBy", |by| Some(by.is_true("verified")))
            .unwrap_or(false);
        read.is_whole = entry.is_whole;
        Some(read)
    }
}

impl Asker {
    /// As on a card.
    fn read(subject: &mut Object<'_>) -> Self {
        let (fonso, head) = (subject.id("agentId"), subject.id("headAgentId"));
        let is_worker =
            subject.is_true("viaWorker") || (fonso.is_some() && head.is_some() && fonso != head);
        Self {
            fonso: head.or(fonso),
            label: subject.text("label").map(Into::into),
            is_worker,
            worker_title: (subject.text("workerTitle"))
                .and_then(|title| one_line(title, limits::ASKED)),
        }
    }
}

impl AnsweredBy {
    fn read(by: &mut Object<'_>) -> Self {
        match by.text("kind") {
            Some("person") => Self::Person {
                device: by.id("device"),
                name: (by.text("deviceName"))
                    .and_then(|name| phone_permissions::readable(name, limits::NAME))
                    .map(Into::into),
                kind: match by.text("deviceKind") {
                    Some("computer") => DeviceKind::Computer,
                    Some("phone") => DeviceKind::Phone,
                    _ => DeviceKind::NotKnown,
                },
                is_removed: by.is_true("deviceRemoved"),
                is_at_the_computer: by.text("surface") == Some(AT_THE_COMPUTER),
            },
            Some("fonso") => Self::Fonso(by.id("agentId")),
            _ => Self::NotKnown,
        }
    }
}

impl Told {
    fn read(value: &Value) -> Option<Self> {
        let mut told = Object::of(value)?;
        let label = told.text("label");
        let text = told.take("value", Value::as_str)?;
        told.is_whole.then(|| Self {
            label: label.and_then(|label| one_line(label, usize::MAX)),
            text: text.into(),
            // One that can't be read costs only the look, and not the text.
            is_command: value.get("code") == Some(&Value::Bool(true)),
        })
    }
}

/// What was chosen, by its words.
fn picked(value: &Value) -> Option<CardText> {
    one_line(value.as_str()?, usize::MAX)
}
