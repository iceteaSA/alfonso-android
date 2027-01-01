//! Taps on a question: answering it, asking something about it, putting it aside, dismissing it.

use std::fmt;

use phone_wire::{AskRow, ask_get, read_ask};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};

use crate::ends::{Done, End, Problem, QuestionNow, QuestionState, Refused};
use crate::events::{Answer, Millis};
use crate::reading::{Read, Seen, body, object};
use crate::table::Stamp;
use crate::words::Words;

const CONFLICT: &str = "conflict";
const REVISED: &str = "ask_revised";
const CANCELED: &str = "canceled";
const NOT_OPEN: &str = "ask_not_open";
const ALREADY_ANSWERED: &str = "already_answered";
const ALREADY_RESOLVED: &str = "already_resolved";

/// An answer to a question.
#[derive(Clone, Debug, PartialEq)]
pub struct AnswerQuestion {
    /// The question's id.
    pub question: String,
    /// The version of the question that the person saw.
    pub revision: u64,
    /// The answer.
    pub answer: Answers,
    /// The photos that go along. It never goes without them.
    pub photos: Vec<Photo>,
    /// The notes on the question's document that go along, as `phone-notes` has written them.
    pub notes: Option<Notes>,
}

/// Notes on a document that go with an answer, as JSON (`reviewRound`). The computer takes both or nothing.
#[derive(Clone, PartialEq, Eq)]
pub struct Notes(pub String);

/// Without the words.
impl fmt::Debug for Notes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Notes({} bytes)", self.0.len())
    }
}

/// What the person has answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Answers {
    /// One answer: the label of an option, or words.
    One(Words),
    /// The person's word on a Fonso that proposes to hire or to retire one.
    Proposal {
        /// Yes or no.
        yes: bool,
        /// What the person says about a no.
        reply: Option<Words>,
    },
    /// The answers of a form.
    Form {
        /// The round that the person has answered. A form can get another one after its first was answered.
        round: u64,
        /// The answers by the ids of the questions. For one that is left out, the Fonso's own proposal counts.
        answers: Vec<(String, FormAnswer)>,
    },
}

/// The answer to one question of a form.
#[derive(Clone, PartialEq)]
pub enum FormAnswer {
    /// One of the options.
    One(Choice),
    /// Any number of the options.
    Several(Vec<Choice>),
    /// Words.
    Text(Words),
    /// A number.
    Number(f64),
}

/// Only the kind, because the rest is the person's.
impl fmt::Debug for FormAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::One(_) => "One",
            Self::Several(_) => "Several",
            Self::Text(_) => "Text",
            Self::Number(_) => "Number",
        })
    }
}

/// One option of a question, or something else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// The option with this id.
    Option(String),
    /// The person's own words in place of the options.
    Own(Words),
}

/// A photo that goes along with an answer or a question back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photo {
    /// The id under which the phone's storage has it. The computers never see it: each gives the photo an id of its own
    /// when it's brought there.
    pub file: String,
    /// The name of the file, as the Fonso sees it.
    pub name: String,
}

/// A line to the Fonso about its question, which stays open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clarify {
    /// The question's id.
    pub question: String,
    /// What the person asks.
    pub text: Words,
    /// The photos that go along. It never goes without them.
    pub photos: Vec<Photo>,
}

/// Puts a question aside for later, or takes that back. It stays open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeepForLater {
    /// The question's id.
    pub question: String,
    /// What the person wants.
    pub keep: Keep,
}

/// Whether a question is put aside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keep {
    /// It is, with a note or without one.
    Yes(Option<Words>),
    /// It isn't any more.
    No,
}

/// Brings back a closed question, optionally parking it in the same step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgainQuestion {
    /// The question's id.
    pub question: String,
    /// The version of the closed question that the person saw.
    pub revision: u64,
    /// Why the person wants it back, if they said.
    pub note: Option<Words>,
}

impl AgainQuestion {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        let mut params = json!({ "id": self.question, "revision": self.revision });
        if let Some(note) = &self.note {
            params["note"] = note.as_str().into();
        }
        params
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        if let Some(code) = Answer::refusal_in_the_body(raw) {
            return Read::refused(Refused::with_code(code));
        }
        let Ok(value) = serde_json::from_str::<Value>(raw.get()) else {
            return Read::Unclear(None);
        };
        let is_ours = value.get("id").and_then(Value::as_str) == Some(self.question.as_str());
        let reopened = value
            .get("revision")
            .and_then(Value::as_u64)
            .is_some_and(|revision| revision > self.revision)
            && value.get("previous").is_some_and(Value::is_object);
        let parked = value.get("kept_for_later").is_some_and(Value::is_object);
        if is_ours && (reopened || parked) {
            Read::Done(Done::Plain)
        } else {
            Read::Unclear(None)
        }
    }
}

/// Closes a question without an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dismiss {
    /// The question's id.
    pub question: String,
    /// The version of the question that the person saw.
    pub revision: u64,
    /// Why, if the person says so.
    pub words: Option<Words>,
}

/// The word for a yes or a no to a proposal.
fn word(yes: bool) -> &'static str {
    match yes {
        true => phone_hiring::YES,
        false => phone_hiring::NO,
    }
}

/// Adds the photos to the parameters. A service that doesn't know them mustn't get an empty list.
fn attach(mut params: Value, photos: &[Photo], stamp: &Stamp) -> Value {
    if !photos.is_empty() {
        params["attachments"] = photos
            .iter()
            .zip(&stamp.uploads)
            .map(|(photo, upload)| json!({ "attachment_id": upload, "filename": photo.name }))
            .collect();
    }
    params
}

impl AnswerQuestion {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        let mut params = json!({
            "requestID": self.question,
            "expectedRevision": self.revision,
            "answeredAt": stamp.at,
        });
        match &self.answer {
            Answers::One(words) => params["answer"] = words.as_str().into(),
            Answers::Proposal { yes, reply } => {
                params["answer"] = word(*yes).into();
                if let Some(reply) = reply {
                    params["reply"] = reply.as_str().into();
                }
            }
            Answers::Form { answers, .. } => {
                let answers: Map<_, _> = answers
                    .iter()
                    .map(|(id, answer)| (id.clone(), answer.value()))
                    .collect();
                params["answers"] = answers.into();
            }
        }
        let notes = self.notes.as_ref();
        if let Some(notes) = notes.and_then(|notes| serde_json::from_str(&notes.0).ok()) {
            params["reviewRound"] = notes;
        }
        attach(params, &self.photos, stamp)
    }

    pub(crate) fn look(&self) -> Value {
        ask_get(&self.question)
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        let Some(said) = Said::read(raw) else {
            return Read::Unclear(None);
        };
        if said.ok {
            return Read::Done(Done::Plain);
        }
        let record = said.record();
        // Our own answer comes first, whatever the code says: the first send may have brought it.
        if record.as_ref().is_some_and(|record| record.holds(self)) {
            return Read::Done(Done::Plain);
        }
        let is_open = record
            .as_ref()
            .is_some_and(|record| record.state() == QuestionState::Open);
        let code = match said.code.as_str() {
            // An older computer says this about a question that is still open and has changed.
            CONFLICT if is_open => REVISED,
            code => code,
        };
        let refused = Refused {
            question: record.map(Record::now),
            problems: said.problems(),
            ..Refused::with_code(code)
        };
        match code {
            CONFLICT | REVISED | CANCELED | "invalid_answers" => Read::settled(refused),
            _ => Read::refused(refused),
        }
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        let record = match Record::read(bytes) {
            Ok(record) => record,
            Err(seen) => return seen,
        };
        if record.holds(self) {
            return Seen::Settled(End::Done(Done::Plain));
        }
        match record.state() {
            QuestionState::Answered | QuestionState::WentAhead => record.refuses(CONFLICT),
            QuestionState::Closed => record.refuses(CANCELED),
            QuestionState::Open if record.row.revision != self.revision => record.refuses(REVISED),
            QuestionState::Open => Seen::NotDone,
        }
    }
}

impl Clarify {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        let params = json!({
            "requestID": self.question,
            "requestText": self.text.as_str(),
            "atMs": stamp.at,
        });
        attach(params, &self.photos, stamp)
    }

    pub(crate) fn look(&self) -> Value {
        ask_get(&self.question)
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        struct Thread<'a> {
            #[serde(borrow)]
            #[allow(dead_code, reason = "it only has to be there")]
            thread: Vec<&'a RawValue>,
        }
        if let Some(code) = Answer::refusal_in_the_body(raw) {
            return Read::refused(Refused::with_code(code));
        }
        match object::<Thread<'_>>(raw) {
            Some(_) => Read::Done(Done::Plain),
            None => Read::Unclear(None),
        }
    }

    /// The time is a part of what makes the line ours, because the person may ask the same thing twice.
    pub(crate) fn see(&self, stamp: &Stamp, bytes: &[u8]) -> Seen {
        let record = match Record::read(bytes) {
            Ok(record) => record,
            Err(seen) => return seen,
        };
        let is_ours = |line: &Line| {
            line.who == "user" && line.at_ms == Some(stamp.at) && self.text.is(&line.text)
        };
        if record.wire.thread.iter().flatten().any(is_ours) {
            Seen::Settled(End::Done(Done::Plain))
        } else {
            Seen::NotDone
        }
    }
}

impl KeepForLater {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        let mut params = json!({ "id": self.question });
        match &self.keep {
            // Without the member it's kept without a note, and with null it isn't kept any more.
            Keep::Yes(None) => {}
            Keep::Yes(Some(note)) => params["note"] = note.as_str().into(),
            Keep::No => params["note"] = Value::Null,
        }
        params
    }

    pub(crate) fn look(&self) -> Value {
        ask_get(&self.question)
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        struct Kept {
            #[allow(dead_code, reason = "it only has to be there")]
            id: String,
        }
        if let Some(code) = Answer::refusal_in_the_body(raw) {
            return Read::refused(Refused::with_code(code));
        }
        match object::<Kept>(raw) {
            Some(_) => Read::Done(Done::Plain),
            None => Read::Unclear(None),
        }
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        let record = match Record::read(bytes) {
            Ok(record) => record,
            Err(seen) => return seen,
        };
        if record.state() != QuestionState::Open {
            return record.refuses(NOT_OPEN);
        }
        let is_as_wished = match (&self.keep, &record.wire.kept_for_later) {
            (Keep::No, mark) => mark.is_none(),
            (Keep::Yes(_), None) => false,
            (Keep::Yes(note), Some(mark)) => {
                let theirs = mark.note.as_deref().unwrap_or_default();
                match note {
                    Some(note) => note.is(theirs),
                    None => theirs.is_empty(),
                }
            }
        };
        if is_as_wished {
            Seen::Settled(End::Done(Done::Plain))
        } else {
            Seen::NotDone
        }
    }
}

impl Dismiss {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        let mut params = json!({
            "requestID": self.question,
            "expectedRevision": self.revision,
            "at": stamp.at,
        });
        if let Some(words) = &self.words {
            params["resolution"] = words.as_str().into();
        }
        params
    }

    pub(crate) fn look(&self) -> Value {
        ask_get(&self.question)
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        let Some(said) = Said::read(raw) else {
            return Read::Unclear(None);
        };
        if said.ok {
            return Read::Done(Done::Plain);
        }
        let record = said.record();
        if record.as_ref().is_some_and(|record| self.is_done(record)) {
            return Read::Done(Done::Plain);
        }
        let has_record = record.is_some();
        let refused = Refused {
            question: record.map(Record::now),
            ..Refused::with_code(said.code.as_str())
        };
        match said.code.as_str() {
            REVISED | ALREADY_ANSWERED => Read::settled(refused),
            // Without the question nobody can say whether it was closed by our own first send.
            ALREADY_RESOLVED if has_record => Read::settled(refused),
            _ => Read::refused(refused),
        }
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        let record = match Record::read(bytes) {
            Ok(record) => record,
            Err(seen) => return seen,
        };
        if self.is_done(&record) {
            return Seen::Settled(End::Done(Done::Plain));
        }
        match record.state() {
            QuestionState::Answered => record.refuses(ALREADY_ANSWERED),
            QuestionState::WentAhead | QuestionState::Closed => record.refuses(ALREADY_RESOLVED),
            QuestionState::Open if record.row.revision != self.revision => record.refuses(REVISED),
            QuestionState::Open => Seen::NotDone,
        }
    }

    /// Whether it was dismissed, and with our words if there are any.
    fn is_done(&self, record: &Record) -> bool {
        record.state() == QuestionState::Closed
            && record.wire.resolution.as_deref() == Some("dismissed")
            && self
                .words
                .as_ref()
                .is_none_or(|words| words.is(record.wire.answer.as_deref().unwrap_or_default()))
    }
}

impl FormAnswer {
    /// As the computer takes it.
    fn value(&self) -> Value {
        match self {
            Self::One(choice) => choice.value(),
            Self::Several(choices) => choices.iter().map(Choice::value).collect(),
            Self::Text(words) => words.as_str().into(),
            // A question for whole numbers may not take 15.0.
            Self::Number(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
                (*number as i64).into()
            }
            Self::Number(number) => (*number).into(),
        }
    }

    /// Whether the computer has recorded the same. It cuts off blanks, puts options into the order of the question, and
    /// writes 15 as 15.0.
    fn is(&self, theirs: &Value) -> bool {
        match self {
            Self::One(choice) => choice.is(theirs),
            Self::Several(choices) => theirs.as_array().is_some_and(|theirs| {
                theirs.len() == choices.len()
                    && (choices.iter()).all(|choice| theirs.iter().any(|value| choice.is(value)))
            }),
            Self::Text(words) => theirs.as_str().is_some_and(|theirs| words.is(theirs)),
            Self::Number(number) => theirs.as_f64() == Some(*number),
        }
    }
}

impl Choice {
    fn value(&self) -> Value {
        match self {
            Self::Option(id) => id.as_str().into(),
            Self::Own(words) => json!({ "own": words.as_str() }),
        }
    }

    fn is(&self, theirs: &Value) -> bool {
        match self {
            Self::Option(id) => theirs.as_str() == Some(id),
            Self::Own(words) => theirs["own"]
                .as_str()
                .is_some_and(|theirs| words.is(theirs)),
        }
    }
}

/// The answer to an answer or a dismissal.
#[derive(Deserialize)]
struct Said<'a> {
    ok: bool,
    #[serde(default)]
    code: String,
    #[serde(borrow)]
    request: Option<&'a RawValue>,
    #[serde(borrow)]
    errors: Option<&'a RawValue>,
}

impl<'a> Said<'a> {
    fn read(raw: &'a RawValue) -> Option<Self> {
        object(raw)
    }

    fn record(&self) -> Option<Record> {
        Record::of(self.request?)
    }

    /// What is wrong with single answers of a form. One that can't be read is left out, and the code still says that
    /// something is wrong.
    fn problems(&self) -> Vec<Problem> {
        #[derive(Deserialize)]
        struct Wire {
            question_id: Option<String>,
            reason: String,
        }
        let errors = self.errors.map(RawValue::get).unwrap_or("[]");
        let errors: Vec<Value> = serde_json::from_str(errors).unwrap_or_default();
        (errors.into_iter())
            .filter_map(|error| {
                let Wire {
                    question_id,
                    reason,
                } = serde_json::from_value(error).ok()?;
                Some(Problem {
                    question: question_id?,
                    reason,
                })
            })
            .collect()
    }
}

/// A question with what has become of it. `phone-wire` reads the part that a list shows.
struct Record {
    row: AskRow,
    wire: Wire,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wire {
    answer: Option<String>,
    answered_at: Option<Millis>,
    auto_proceeded_at: Option<Millis>,
    canceled_at: Option<Millis>,
    resolution: Option<String>,
    answer_attachments: Option<Vec<Value>>,
    #[serde(rename = "kept_for_later")]
    kept_for_later: Option<Mark>,
    thread: Option<Vec<Line>>,
    rounds: Option<Vec<Round>>,
    hire_decision: Option<Decision>,
}

/// What the person has said about a proposal.
#[derive(Deserialize)]
struct Decision {
    reply: Option<String>,
}

#[derive(Deserialize)]
struct Mark {
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    who: String,
    #[serde(default)]
    text: String,
    at_ms: Option<Millis>,
}

/// One round of a form.
#[derive(Deserialize)]
struct Round {
    #[serde(default)]
    round: u64,
    #[serde(default)]
    answers: Map<String, Value>,
}

impl Record {
    /// Reads an answer of `ask.get`. For a question that the computer doesn't have, the answer is null.
    fn read(bytes: &[u8]) -> Result<Self, Seen> {
        let raw = body(bytes).ok_or(Seen::Unclear)?;
        if raw.get() == "null" {
            return Err(Seen::NotHere);
        }
        Self::of(raw).ok_or(Seen::Unclear)
    }

    fn of(raw: &RawValue) -> Option<Self> {
        Some(Self {
            row: read_ask(raw).ok()?,
            wire: object(raw)?,
        })
    }

    fn state(&self) -> QuestionState {
        let wire = &self.wire;
        if wire.answered_at.is_some() {
            QuestionState::Answered
        } else if wire.auto_proceeded_at.is_some() {
            QuestionState::WentAhead
        } else if wire.canceled_at.is_some() || wire.resolution.is_some() {
            QuestionState::Closed
        } else {
            QuestionState::Open
        }
    }

    /// Whether the computer has recorded what this tap has answered. When the question went ahead on silence with
    /// exactly the same, things are as the person wanted them, too.
    fn holds(&self, ours: &AnswerQuestion) -> bool {
        // The ids of the recorded photos are new ones, so only their number can be compared.
        let photos = self.wire.answer_attachments.as_ref().map_or(0, Vec::len);
        let is_answered = matches!(
            self.state(),
            QuestionState::Answered | QuestionState::WentAhead
        );
        match &ours.answer {
            Answers::One(words) => {
                let theirs = self.wire.answer.as_deref();
                is_answered && photos == ours.photos.len() && theirs.is_some_and(|it| words.is(it))
            }
            Answers::Proposal { yes, reply } => {
                let decision = self.wire.hire_decision.as_ref();
                let theirs = decision.and_then(|decision| decision.reply.as_deref());
                let ours = reply.as_ref().map_or("", Words::as_str);
                is_answered
                    && self.wire.answer.as_deref() == Some(word(*yes))
                    && theirs.unwrap_or_default().trim() == ours.trim()
            }
            Answers::Form { round, answers } => {
                let mut rounds = self.wire.rounds.iter().flatten().rev().peekable();
                let is_last = rounds.peek().is_some_and(|last| last.round == *round);
                // The recorded photos are those of the last round.
                let photos_fit = !is_last || photos == ours.photos.len();
                photos_fit && rounds.any(|it| it.round == *round && it.holds(answers))
            }
        }
    }

    fn now(self) -> Box<QuestionNow> {
        Box::new(QuestionNow {
            state: self.state(),
            answer: self.wire.answer,
            row: self.row,
        })
    }

    fn refuses(self, code: &str) -> Seen {
        Seen::Settled(End::Refused(Refused {
            question: Some(self.now()),
            ..Refused::with_code(code)
        }))
    }
}

impl Round {
    /// Whether it was answered with these answers and with no other one of a person.
    fn holds(&self, ours: &[(String, FormAnswer)]) -> bool {
        let is_ours = |id: &str| ours.iter().any(|(ours, _)| ours == id);
        !self.answers.is_empty()
            && (ours.iter()).all(|(id, answer)| {
                let theirs = self.answers.get(id);
                theirs.is_some_and(|theirs| answer.is(&theirs["value"]))
            })
            && (self.answers.iter()).all(|(id, theirs)| is_ours(id) || theirs["source"] != "person")
    }
}
