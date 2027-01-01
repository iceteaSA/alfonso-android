//! The record of a question, read as far as the page needs it.
//!
//! [`phone_wire`] reads what a list shows. The rest is read here, just as tolerantly: an unknown member is ignored, an
//! unknown word keeps its own value, and a part that can't be read is left out or named, but never a reason to stop.

use std::sync::Arc;

use phone_hiring::{Proposal, Words};
use phone_merge::{FonsoId, Millis};
use phone_notes::ReviewId;
use phone_wire::{Json, SilenceMode, read_ask};
use phone_words::{Alone, Growing, Tags, Written};
use serde_json::{Value, value::RawValue};

use crate::{
    again::{AgainBlocked, Previous},
    answer::word,
    events::DecimalMark,
    form::{self, Form},
    half::{Sent, SentAnswer, print},
    page::{
        About, AskedBy, Attachment, AttachmentKind, Canceled, CannotAnswer, Kept, Opens,
        QuestionText, RecordedWhole, Round, Says, Speaker,
    },
};

/// Below this it counts as hard to undo.
const HARD_TO_UNDO: f64 = 0.4;

/// One version of the question at one moment.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Record {
    /// The question's id, if it can be read.
    pub id: Option<String>,
    /// `None` if it can't be read. Then nothing that names it can be sent.
    pub revision: Option<u64>,
    pub asked_by: AskedBy,
    /// It went to another Fonso, which answers it. The person can only read it.
    pub recipient: Option<Recipient>,
    pub about: Arc<About>,
    /// What silence does by itself.
    pub proceeds_at: Option<Millis>,
    pub asks: Asks,
    /// The review of the document that it wants a verdict on.
    pub review: Option<ReviewId>,
    /// Review facts read from the same ask row as the list uses.
    pub review_facts: Option<Arc<phone_wire::AskReviewFacts>>,
    /// The artifacts among its attachments, in their order.
    pub versions: Vec<Versions>,
    /// An answer can have photos with it.
    pub takes_photos: bool,
    pub thread: Vec<Said>,
    pub kept: Option<Kept>,
    pub closed: Option<Closed>,
    pub reopenable: bool,
    pub reopen_blocked: Option<AgainBlocked>,
    pub previous: Option<Previous>,
    /// All rounds of a form that have recorded answers.
    pub rounds: Arc<[Round]>,
    /// The record itself, to compare a recorded answer.
    whole: Arc<Value>,
}

/// The Fonso that answers in the person's place, as the record names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Recipient {
    /// `None` if it can't be read. Even then the question isn't for the person.
    pub fonso: Option<FonsoId>,
    pub name: Option<Arc<str>>,
}

/// An artifact that hangs on the question, and what it has replaced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Versions {
    pub artifact: String,
    /// The artifacts that had its place before it, the oldest first.
    pub earlier: Vec<String>,
}

/// How it's answered.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Asks {
    Plain(Vec<PlainOption>),
    Form(Form),
    /// It proposes to hire or to retire a Fonso.
    Proposal(Proposal),
    Cannot(CannotAnswer),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlainOption {
    /// It is the answer, too.
    pub label: Arc<str>,
    pub description: Option<Arc<str>>,
    pub tradeoff: Option<Arc<str>>,
    pub is_recommended: bool,
}

/// One entry of the talk about the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Said {
    pub who: Speaker,
    pub says: Says,
    /// The answer to a follow-up can replace the talk without replacing the question's record.
    markdown: Option<Words>,
    pub at: Option<Millis>,
    pub reached_at: Option<Millis>,
    pub attachments: Arc<[Attachment]>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Closed {
    Answered {
        whole: Option<RecordedWhole>,
        is_delivered: bool,
    },
    WentAhead {
        whole: Option<RecordedWhole>,
    },
    Dismissed {
        note: Option<Arc<str>>,
    },
    Canceled(Canceled),
}

/// What became of an answer that this phone has sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fate {
    /// It's the recorded one.
    Recorded,
    /// Another one was recorded in its place.
    Another,
    /// The question ended without any answer, or can't take this one any more.
    Lost,
    /// The question still waits for it.
    Open,
}

impl Record {
    pub fn read(raw: &RawValue, mark: DecimalMark) -> Option<Self> {
        let whole: Value = serde_json::from_str(raw.get()).ok()?;
        if !whole.is_object() {
            return None;
        }
        let row = read_ask(raw).ok();
        let is_form = whole.get("answerKind").and_then(Value::as_str) == Some("form");
        let asks = match &row {
            Some(_) => asks(&whole, is_form),
            None => Asks::Cannot(CannotAnswer::Unreadable),
        };
        let rounds = if is_form {
            form::rounds(&whole, mark, |_| true)
        } else {
            Vec::new()
        };
        let revision = match (&row, whole.get("revision")) {
            (Some(row), _) => Some(row.revision),
            (None, None) => Some(1),
            (None, Some(revision)) => revision.as_u64().filter(|revision| *revision > 0),
        };
        let id = |name| text(&whole, name).map(|id| FonsoId::from(id.as_str()));
        let head = id("headAgentId");
        let is_waiting = |silence: &&phone_wire::SilencePolicy| silence.mode != SilenceMode::Block;
        let silence = (row.as_ref()).and_then(|row| row.silence.as_ref());
        let previous = whole.get("previous").and_then(|previous| {
            let round = match &asks {
                Asks::Form(form) => Some(form.round),
                _ => None,
            };
            Previous::read(previous, round, &rounds)
        });
        Some(Self {
            id: text(&whole, "requestID"),
            revision,
            asked_by: AskedBy {
                is_worker: head.is_some(),
                fonso: head.or_else(|| id("askerAgentID")),
                session: text(&whole, "askerSessionID"),
            },
            recipient: recipient(&whole),
            about: Arc::new(about(&whole, &asks)),
            proceeds_at: silence
                .filter(|_| previous.is_none())
                .filter(is_waiting)
                .and_then(|silence| silence.wait_until_ms)
                .filter(|at| *at > 0),
            review: text(&whole, "review").map(ReviewId::from),
            review_facts: row.and_then(|row| row.review_facts),
            versions: (list(&whole, "attachments").iter())
                .filter_map(versions)
                .collect(),
            // The service says it of a proposal, too, and refuses them then.
            takes_photos: whole.get("answerPhotos").and_then(Value::as_bool) == Some(true)
                && !matches!(asks, Asks::Proposal(_)),
            asks,
            thread: thread(list(&whole, "thread")),
            kept: whole.get("kept_for_later").and_then(kept),
            closed: closed(&whole, &rounds),
            reopenable: whole.get("reopenable").and_then(Value::as_bool) == Some(true)
                && whole
                    .get("revision")
                    .and_then(Value::as_u64)
                    .is_some_and(|revision| revision > 0),
            reopen_blocked: whole
                .get("reopen_blocked")
                .and_then(Value::as_str)
                .map(AgainBlocked::read),
            previous,
            rounds: rounds.into(),
            whole: Arc::new(whole),
        })
    }

    pub(crate) fn words_of(&self, at: QuestionText) -> Option<(&str, &Written)> {
        let (field, shown) = match at {
            QuestionText::Question => ("question", &self.about.question),
            QuestionText::Context => ("context", &self.about.context),
            QuestionText::Why => ("whyItMatters", &self.about.why),
            QuestionText::Scope => ("scope", &self.about.scope),
            QuestionText::Thread(index) => {
                let said = self.thread.get(index as usize)?;
                let Says::Written(shown) = &said.says else {
                    return None;
                };
                return Some((said.markdown.as_ref()?.as_str(), shown));
            }
        };
        Some((self.whole.get(field)?.as_str()?, shown.as_deref()?))
    }

    pub fn is_open(&self) -> bool {
        self.closed.is_none()
    }

    pub fn form(&self) -> Option<&Form> {
        match &self.asks {
            Asks::Form(form) => Some(form),
            _ => None,
        }
    }

    pub fn proposal(&self) -> Option<&Proposal> {
        match &self.asks {
            Asks::Proposal(proposal) => Some(proposal),
            _ => None,
        }
    }

    pub fn round(&self) -> Option<i64> {
        self.form().map(|form| form.round)
    }

    /// Whether the question has certainly moved on from this record to the other one. A question that was closed opens
    /// again only with a higher revision.
    pub fn is_older_than(&self, other: &Self) -> bool {
        match (self.revision, other.revision) {
            (Some(one), Some(other_one)) if one != other_one => one < other_one,
            _ => self.is_open() && !other.is_open(),
        }
    }

    /// The title of a form's question, also of one that this version doesn't ask any more.
    pub fn title(&self, round: i64, id: &str) -> Option<Arc<str>> {
        let of_round = |one: &&Value| whole(one, "round") == Some(round);
        let rounds = list(&self.whole, "rounds").iter().filter(of_round);
        let versions = list(&self.whole, "revisions").iter().rev();
        let questions = rounds
            .chain(versions)
            .flat_map(|one| list(one, "questions"));
        let is_it = |asked: &&Value| asked.get("id").and_then(Value::as_str) == Some(id);
        let mut found = questions.filter(is_it);
        found.find_map(|asked| text(asked, "title")).map(Into::into)
    }

    /// Whether the talk has this question of the person, by its words and its moment.
    pub fn has_said(&self, words: &str, at: Millis) -> bool {
        self.thread.iter().any(|said| {
            let typed = match &said.says {
                Says::Typed(text) => text.trim(),
                Says::Written(_) => return false,
            };
            said.who == Speaker::Person && said.at == Some(at) && typed == words
        })
    }

    /// Whether the recorded answer has as many photos as this one had. The same word without our photos came from somebody else.
    /// Their ids are new ones, so only their number can be compared.
    fn has_photos_of(&self, sent: &Sent) -> bool {
        list(&self.whole, "answerAttachments").len() == sent.photos.len()
    }

    /// What this record says about an answer.
    pub fn fate(&self, sent: &Sent) -> Fate {
        let is_newer = self.revision.is_none_or(|own| own > sent.revision);
        if let (SentAnswer::Form(answers), Some(round)) = (&sent.answer, sent.round) {
            let rounds = list(&self.whole, "rounds");
            let its = |one: &&Value| whole(one, "round") == Some(round);
            let recorded = (rounds.iter().find(its)).and_then(|round| round.get("answers"));
            if let Some(recorded) = recorded.and_then(Value::as_object) {
                let is_same = answers.iter().all(|(id, given)| {
                    let entry = recorded.get(id);
                    let by = entry.and_then(|entry| entry.get("source"));
                    let value = entry.and_then(|entry| entry.get("value"));
                    by.and_then(Value::as_str) == Some("person")
                        && value.is_some_and(|value| given.is(value))
                });
                // The same answers to a later version of this round are somebody else's.
                let answered = whole(&self.whole, "answeredRevision")
                    .filter(|_| whole(&self.whole, "round") == Some(round));
                let is_ours = answered.is_none_or(|revision| {
                    u64::try_from(revision).is_ok_and(|revision| revision == sent.revision)
                });
                // The recorded photos are those of the last round.
                let is_last = rounds.last().and_then(|last| whole(last, "round")) == Some(round);
                let has_ours = !is_last || self.has_photos_of(sent);
                return if is_same && is_ours && has_ours {
                    Fate::Recorded
                } else {
                    Fate::Another
                };
            }
        } else if let Some(Closed::Answered { .. }) = self.closed {
            let recorded = self.whole.get("answer").and_then(Value::as_str);
            let is_same = recorded.is_some_and(|recorded| match &sent.answer {
                SentAnswer::Option(chosen) => print(recorded) == *chosen,
                SentAnswer::Words(words) => recorded.trim() == words,
                SentAnswer::Proposal { yes, reply } => {
                    let decision = self.whole.get("hireDecision");
                    let theirs = decision.and_then(|decision| text(decision, "reply"));
                    recorded == word(*yes) && theirs.as_deref().map(str::trim) == reply.as_deref()
                }
                SentAnswer::Form(_) => false,
            });
            return if is_same && self.has_photos_of(sent) && !is_newer {
                Fate::Recorded
            } else {
                Fate::Another
            };
        }
        if self.is_open() && !is_newer {
            Fate::Open
        } else {
            Fate::Lost
        }
    }
}

fn asks(whole: &Value, is_form: bool) -> Asks {
    match whole.get("purpose").and_then(Value::as_str) {
        None | Some("general" | "campaign_approval" | "provider_consent" | "tool_permission") => {}
        Some(Proposal::PURPOSE) => {
            // What can't be read is never answered with a bare "Approve", which could end a Fonso.
            let proposal = Proposal::read(whole);
            return proposal.map_or(Asks::Cannot(CannotAnswer::Hiring), Asks::Proposal);
        }
        Some(other) => return Asks::Cannot(CannotAnswer::OtherPurpose(other.into())),
    }
    if is_form {
        return Form::read(whole).map_or(Asks::Cannot(CannotAnswer::Unreadable), Asks::Form);
    }
    match whole.get("answerKind").and_then(Value::as_str) {
        None | Some("single" | "multi" | "free_form" | "confirm") => {}
        Some(_) => return Asks::Cannot(CannotAnswer::Unreadable),
    }
    let option = |option: &Value| {
        Some(PlainOption {
            label: text(option, "label")?.into(),
            description: text(option, "description").map(Into::into),
            tradeoff: text(option, "tradeoff").map(Into::into),
            is_recommended: option.get("recommended").and_then(Value::as_bool) == Some(true),
        })
    };
    let options: Option<_> = list(whole, "options").iter().map(option).collect();
    // To leave out only the broken one would hide a choice.
    options.map_or(Asks::Cannot(CannotAnswer::Unreadable), Asks::Plain)
}

/// What a Fonso has written for a question. It has no tags, and an `@` calls nobody here.
fn written(text: &str) -> Arc<Written> {
    Arc::new(Growing::stored(text, Tags::None, &Alone).into_written())
}

fn about(whole: &Value, asks: &Asks) -> About {
    let words = |name| text(whole, name).map(Arc::<str>::from);
    let drawn = |name| text(whole, name).map(|text| written(&text));
    let says = |name| whole.get(name).and_then(Value::as_bool) == Some(true);
    About {
        question: drawn("question"),
        context: drawn("context"),
        why: match asks {
            Asks::Proposal(proposal) => proposal.reason().cloned(),
            _ => drawn("whyItMatters"),
        },
        scope: drawn("scope"),
        stops: says("blocking"),
        damage: says("materialDamage"),
        hard_to_undo: number(whole, "reversibility").is_some_and(|degree| degree < HARD_TO_UNDO),
        urgency: words("urgency").filter(|urgency| !urgency.eq_ignore_ascii_case("normal")),
        asked_at: self::whole(whole, "askedAt"),
        default_decision: words("defaultDecision"),
        attachments: list(whole, "attachments").iter().map(attachment).collect(),
    }
}

fn attachment(from: &Value) -> Attachment {
    let kind = match from.get("kind").and_then(Value::as_str) {
        Some("file") => AttachmentKind::File,
        Some("artifact") => AttachmentKind::Artifact,
        Some("link") => AttachmentKind::Link,
        other => AttachmentKind::Other(other.unwrap_or_default().into()),
    };
    let opens = if kind == AttachmentKind::Link {
        text(from, "url").filter(|url| is_web(url)).map(Opens::Web)
    } else {
        let artifact = text(from, "artifactId").or_else(|| text(from, "artifactID"));
        let index = || whole(from, "index").and_then(|index| u64::try_from(index).ok());
        artifact
            .map(Opens::Artifact)
            .or_else(|| index().map(Opens::Inline))
    };
    Attachment {
        title: text(from, "title").map(Into::into),
        kind,
        mime: text(from, "mime").map(Into::into),
        bytes: from.get("byteCount").and_then(Value::as_u64),
        pixels: pixels(from),
        opens,
        review_news: None,
    }
}

/// What can't be read of the versions before this one is left out. Without them the page only says less.
fn versions(from: &Value) -> Option<Versions> {
    let Some(Opens::Artifact(artifact)) = attachment(from).opens else {
        return None;
    };
    let mut earlier = Vec::new();
    for before in list(from, "earlier") {
        if let Some(before) = text(before, "artifactId")
            && before != artifact
            && !earlier.contains(&before)
        {
            earlier.push(before);
        }
    }
    Some(Versions { artifact, earlier })
}

fn pixels(from: &Value) -> Option<(u32, u32)> {
    let side = |name| {
        let side = from.get(name).and_then(Value::as_u64)?;
        u32::try_from(side).ok().filter(|&side| side > 0)
    };
    side("width").zip(side("height"))
}

/// The address comes from a Fonso. Any other scheme could start another app or open a file of this phone.
fn is_web(url: &str) -> bool {
    let has = |scheme: &str| {
        let start = url.trim().get(..scheme.len());
        start.is_some_and(|start| start.eq_ignore_ascii_case(scheme))
            && url.trim()[scheme.len()..]
                .starts_with(|sign: char| sign.is_alphanumeric() || sign == '[')
    };
    has("https://") || has("http://")
}

pub(crate) fn thread(entries: &[Value]) -> Vec<Said> {
    let said = |entry: &Value| {
        let attachments = list(entry, "attachments");
        let words = entry.get("text").and_then(Value::as_str);
        if words.is_none() && attachments.is_empty() {
            return None;
        }
        let who = match entry.get("who").and_then(Value::as_str) {
            Some("user") => Speaker::Person,
            Some("agent") => Speaker::Fonso,
            other => Speaker::Other(other.unwrap_or_default().into()),
        };
        let words = words.unwrap_or_default();
        Some(Said {
            says: match who {
                Speaker::Fonso => Says::Written(written(words)),
                _ => Says::Typed(words.into()),
            },
            markdown: (who == Speaker::Fonso).then(|| words.into()),
            who,
            at: whole(entry, "atMs"),
            reached_at: whole(entry, "deliveredMs"),
            attachments: attachments.iter().map(attachment).collect(),
        })
    };
    entries.iter().filter_map(said).collect()
}

/// The mark is an object with an optional note. A mark of another kind counts as none, as in the lists.
pub(crate) fn kept(mark: &Value) -> Option<Kept> {
    mark.is_object().then(|| Kept {
        at: whole(mark, "at_ms"),
        note: text(mark, "note").map(Into::into),
    })
}

/// The Fonso that has the question in the person's place.
pub(crate) fn recipient(whole: &Value) -> Option<Recipient> {
    let its = whole.get("recipient").filter(|its| its.is_object())?;
    Some(Recipient {
        fonso: text(its, "agentId").map(|id| id.as_str().into()),
        name: text(its, "name").map(Into::into),
    })
}

/// How a question ended, each with the moment. It's 0 when that can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    Answered { at: Millis, is_delivered: bool },
    Dismissed { at: Millis },
    Canceled { at: Millis, why: Option<String> },
    WentAhead { at: Millis },
}

/// `None` while the question is open.
pub(crate) fn ending(whole: &Value) -> Option<Ending> {
    let at = |names: &[&str]| {
        let is_set = |name: &&&str| whole.get(**name).is_some_and(|value| !value.is_null());
        let mut set = names.iter().filter(is_set).peekable();
        set.peek()?;
        Some(set.find_map(|name| self::whole(whole, name)).unwrap_or(0))
    };
    let resolution = text(whole, "resolution");
    let canceled = at(&["canceledAt"]);
    // In this order: a question that has an answer was answered, whatever happened to it later.
    if let Some(at) = at(&["answeredAt", "answeredAtMs"]) {
        return Some(Ending::Answered {
            at,
            is_delivered: resolution.is_some() || canceled.is_some(),
        });
    }
    if let Some(at) = canceled {
        return Some(match resolution {
            Some(word) if word == "dismissed" => Ending::Dismissed { at },
            why => Ending::Canceled { at, why },
        });
    }
    at(&["autoProceededAt"]).map(|at| Ending::WentAhead { at })
}

fn closed(whole: &Value, rounds: &[Round]) -> Option<Closed> {
    let answer = || text(whole, "answer").map(Arc::from);
    let recorded = || {
        if rounds.is_empty() {
            answer().map(RecordedWhole::Words)
        } else {
            Some(RecordedWhole::Rounds(rounds.into()))
        }
    };
    Some(match ending(whole)? {
        Ending::Answered { is_delivered, .. } => Closed::Answered {
            whole: recorded(),
            is_delivered,
        },
        // The service writes the note of a dismissal where an answer would stand.
        Ending::Dismissed { .. } => Closed::Dismissed { note: answer() },
        Ending::Canceled { why, .. } => Closed::Canceled(match why.as_deref() {
            Some("execution_completed") => Canceled::WorkEnded,
            None => Canceled::Unsaid,
            Some(other) => Canceled::Other(other.into()),
        }),
        Ending::WentAhead { .. } => Closed::WentAhead { whole: recorded() },
    })
}

/// The items of a member that is a list, or none.
pub(crate) fn list<'a>(from: &'a Value, name: &str) -> &'a [Value] {
    from.get(name)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// A text that isn't blank.
pub(crate) fn text(from: &Value, name: &str) -> Option<String> {
    let text = from.get(name)?.as_str()?;
    (!text.trim().is_empty()).then(|| text.to_owned())
}

pub(crate) fn number(from: &Value, name: &str) -> Option<f64> {
    from.get(name)?.as_f64()
}

/// A whole number. The service writes some of them as 15.0.
pub(crate) fn whole(from: &Value, name: &str) -> Option<i64> {
    let value = from.get(name)?;
    value.as_i64().or_else(|| {
        let number = value.as_f64().filter(|number| number.fract() == 0.0)?;
        // What is too large ends at the largest number, and no moment or round is that large.
        #[allow(clippy::cast_possible_truncation)]
        Some(number as i64)
    })
}

/// The record in the answer to a reading, as it came: `Ok(None)` if the computer says that there is no such question.
pub(crate) fn in_answer(body: &[u8]) -> Result<Option<&RawValue>, ()> {
    #[derive(serde::Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow, default, deserialize_with = "present")]
        result: Option<&'a RawValue>,
    }
    fn present<'de, D: serde::Deserializer<'de>>(
        from: D,
    ) -> Result<Option<&'de RawValue>, D::Error> {
        serde::Deserialize::deserialize(from).map(Some)
    }
    let whole: &RawValue = serde_json::from_slice(body).map_err(drop)?;
    let envelope: Option<Envelope<'_>> = serde_json::from_str(whole.get()).ok();
    let raw = envelope
        .and_then(|envelope| envelope.result)
        .unwrap_or(whole);
    Ok(Some(raw).filter(|raw| raw.get() != "null"))
}

/// The same with the whole record read.
pub(crate) fn read_answer(body: &[u8], mark: DecimalMark) -> Result<Option<Record>, ()> {
    let Some(raw) = in_answer(body)? else {
        return Ok(None);
    };
    // Any object that names a question is one, however little else of it can be read. An error isn't.
    let record = Record::read(raw, mark).ok_or(())?;
    if record.id.is_none() {
        return Err(());
    }
    Ok(Some(record))
}

/// A record that came as part of something else.
pub(crate) fn read_record(json: &Json, mark: DecimalMark) -> Option<Record> {
    Record::read(json, mark)
}
