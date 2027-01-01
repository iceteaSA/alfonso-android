//! `ask.list_pending_for_user` and `ask.watch_pending_for_user`: the questions that wait for the person.

use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};

use crate::{
    answer::{Fields, Json, Listed, Unexpected, Unreadable, body, filled, object, plain},
    shown::Row,
    watched_list::{WatchNotice, Watched, WatchedList},
};

/// What this version can read of a question that older ones can't: the titles of the changes in a proposed hire.
///
/// A computer leaves them out for everybody who doesn't name this. So the list, its watch and each single reading have to name the
/// same: the open page compares the question of one with that of another, and a title that comes and goes would look like a change.
pub const ASK_FEATURES: [&str; 1] = ["hire-change-titles"];

/// The parameters of `ask.get` for this question.
///
/// With `with_recipient`, a computer also gives a question that went to another Fonso and not to the person. Without it the answer is
/// null. A computer that doesn't know the member ignores it.
pub fn ask_get(question: &str) -> Value {
    json!({ "requestID": question, "clientFeatures": ASK_FEATURES, "with_recipient": true })
}

open_words! {
    /// What happens to a question that nobody answers.
    SilenceMode {
        /// It waits for the person for as long as it takes.
        Block => "block",
        /// The Fonso goes on by its own default at [`SilencePolicy::wait_until_ms`], unless the person answers first.
        VetoWindow => "veto_window",
    }
}

/// What happens to a question that nobody answers, and when.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SilencePolicy {
    /// What happens.
    pub mode: SilenceMode,
    /// When it happens, in Unix milliseconds. Absent for a question that just waits.
    #[serde(rename = "waitUntil")]
    pub wait_until_ms: Option<i64>,
}

/// One question of a Fonso to the person, with what a list shows of it.
///
/// The options, forms, files and the talk about it are in [`raw`](Self::raw).
#[derive(Clone, Debug, PartialEq)]
pub struct AskRow {
    /// The question's id.
    pub id: String,
    /// Which version of the question this is. It is 1 at first and goes up with each change, and an answer has to
    /// name it.
    pub revision: u64,
    /// The session that asked. It may be a worker's.
    pub asker_session_id: Option<String>,
    /// The Fonso whose session asked. `None` if the computer doesn't know.
    pub asker_agent_id: Option<String>,
    /// For a worker's question, the Fonso the worker works for.
    pub head_agent_id: Option<String>,
    /// The asking call itself is waiting for the answer. It doesn't say what silence does; that is
    /// [`silence`](Self::silence). `None` if the computer didn't say.
    pub blocking: Option<bool>,
    /// What happens if nobody answers. `None` if the computer didn't say.
    pub silence: Option<SilencePolicy>,
    /// How easily what follows from the answer can be undone, from 0 (not at all) to 1. `None` if the Fonso didn't say.
    pub reversibility: Option<f64>,
    /// Whether the Fonso warns that a wrong answer does real damage. `None` if the computer didn't say.
    pub material_damage: Option<bool>,
    /// The person has put it aside for later. It is still open.
    pub kept_for_later: bool,
    /// Since when, in Unix milliseconds. `None` if it isn't, or if the computer didn't say it readably.
    pub kept_since_ms: Option<i64>,
    /// The question. For a form with several questions it is the form's title.
    pub question: String,
    /// When it was asked, in Unix milliseconds.
    pub asked_at_ms: i64,
    /// What the service names about this question's reviews and attachment replacements.
    pub review_facts: Option<Arc<AskReviewFacts>>,
    /// The whole row as it came.
    ///
    /// It also holds where the list stood when it was read (`asOf`), which moves with every change of any question.
    /// So two readings of an unchanged question can differ here and nowhere else.
    pub raw: Json,
}

/// Optional review and document identities read from an ask list, watch, or get row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AskReviewFacts {
    /// Reviews on the question.
    pub reviews: Vec<AskReview>,
    /// The artifact versions of the top-level attachments.
    pub files: Vec<AskReviewFile>,
}

/// A review and its last known reply, by the computer's clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskReview {
    /// The review's id.
    pub id: String,
    /// The version the review is on, if any.
    pub artifact: Option<String>,
    /// When the Fonso last replied, without inferring it from counts or text.
    pub answered_at: Option<i64>,
}

/// A current artifact and the earlier versions the service links to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskReviewFile {
    /// The current artifact.
    pub artifact: String,
    /// Versions it replaced, oldest first.
    pub earlier: Vec<String>,
}

fn review_facts(
    reviews: Option<&RawValue>,
    attachments: Option<&RawValue>,
) -> Option<Arc<AskReviewFacts>> {
    fn rows(raw: Option<&RawValue>) -> Vec<&RawValue> {
        raw.and_then(|raw| serde_json::from_str(raw.get()).ok())
            .unwrap_or_default()
    }
    let reviews: Vec<_> = (rows(reviews).into_iter())
        .filter_map(|raw| {
            let fields = Fields::of(raw);
            let artifact = match fields.one("artifact").map(RawValue::get) {
                None | Some("null") => None,
                Some(_) => Some(filled(fields.text("artifact")?)?),
            };
            Some(AskReview {
                id: filled(fields.text("id")?)?,
                artifact,
                answered_at: fields
                    .one("lastAgentReplyAtMs")
                    .and_then(|at| plain(at).ok()),
            })
        })
        .collect();
    let files: Vec<_> = (rows(attachments).into_iter())
        .filter_map(|raw| {
            let fields = Fields::of(raw);
            if fields.text("kind").as_deref() == Some("link") {
                return None;
            }
            let artifact = filled(fields.text("artifactId")?)?;
            let mut earlier = Vec::new();
            for before in rows(fields.one("earlier")) {
                if let Some(before) = Fields::of(before).text("artifactId").and_then(filled)
                    && before != artifact
                    && !earlier.contains(&before)
                {
                    earlier.push(before);
                }
            }
            Some(AskReviewFile { artifact, earlier })
        })
        .collect();
    (!reviews.is_empty() || !files.is_empty()).then(|| Arc::new(AskReviewFacts { reviews, files }))
}

impl AskRow {
    /// The Fonso the question counts for: the one a worker works for, or else the one that asked. `None` if the row
    /// names neither.
    pub fn agent_id(&self) -> Option<&str> {
        self.head_agent_id
            .as_deref()
            .or(self.asker_agent_id.as_deref())
    }
}

/// The questions as one computer has them, kept up to date with the notices of `ask.watch_pending_for_user`.
pub type AskList = WatchedList<AskRow>;

/// One notice of `ask.watch_pending_for_user`. [`AskList::apply`](WatchedList::apply) takes it over.
pub type AskNotice = WatchNotice<AskRow>;

impl Row for AskRow {
    fn key(&self) -> &str {
        &self.id
    }

    fn json(&self) -> &Json {
        &self.raw
    }

    /// Without `asOf`, which is another one in every answer and missing in a notice.
    fn same(one: &RawValue, other: &RawValue) -> bool {
        if one.get() == other.get() {
            return true;
        }
        let (one, other) = (Fields::of(one), Fields::of(other));
        one.without("asOf").eq(other.without("asOf"))
    }
}

impl Watched for AskRow {
    const STAMPED: bool = true;

    type Answer = Listed<Self>;
    type Beside = ();

    fn read(raw: &RawValue) -> Result<Self, Unreadable> {
        read_ask(raw)
    }

    fn beside(_: &RawValue) -> Result<(), String> {
        Ok(())
    }

    fn parts(answer: Listed<Self>) -> (Listed<Self>, ()) {
        (answer, ())
    }
}

/// Reads a notice of `ask.watch_pending_for_user`.
///
/// If it can't be read, tell the list with [`notice_lost`](WatchedList::notice_lost).
pub fn read_ask_notice(bytes: &[u8]) -> Result<AskNotice, Unexpected> {
    WatchNotice::read(bytes)
}

/// Reads an answer of `ask.list_pending_for_user`, which is a bare list.
pub fn read_asks(bytes: &[u8]) -> Result<Listed<AskRow>, Unexpected> {
    let raw = body(bytes)?;
    if !raw.get().starts_with('[') {
        return Err(Unexpected::new("not a list"));
    }
    let rows: Vec<&RawValue> = serde_json::from_str(raw.get())?;
    Ok(Listed::read(rows, read_ask))
}

/// Reads one question, in the shape that the list, `ask.get` and the notices of the watch share.
pub fn read_ask(raw: &RawValue) -> Result<AskRow, Unreadable> {
    row(raw).map_err(|reason| {
        let fields = Fields::of(raw);
        Unreadable {
            id: fields.text("requestID"),
            agent_id: fields.first_text(&["headAgentId", "askerAgentID"]),
            reason,
            raw: Json::copy(raw),
        }
    })
}

fn row(raw: &RawValue) -> Result<AskRow, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire<'a> {
        #[serde(rename = "requestID")]
        id: String,
        /// Left out for the first version. Null and zero are no versions, and an answer that named a guessed one
        /// could settle a question the person hasn't seen.
        #[serde(default = "first")]
        revision: u64,
        #[serde(rename = "askerSessionID")]
        asker_session_id: Option<String>,
        #[serde(rename = "askerAgentID")]
        asker_agent_id: Option<String>,
        head_agent_id: Option<String>,
        blocking: Option<bool>,
        #[serde(borrow)]
        silence_policy: Option<&'a RawValue>,
        // The two that warn. A row in which one is broken can't be read: without it the question would look harmless.
        reversibility: Option<f64>,
        material_damage: Option<bool>,
        #[serde(borrow, rename = "kept_for_later")]
        kept_for_later: Option<&'a RawValue>,
        question: String,
        asked_at: i64,
        #[serde(borrow)]
        reviews: Option<&'a RawValue>,
        #[serde(borrow)]
        attachments: Option<&'a RawValue>,
    }
    fn first() -> u64 {
        1
    }
    let wire: Wire<'_> = object(raw)?;
    // The mark is an object with a moment and an optional note. A mark of another kind doesn't hide the question.
    let mark = (wire.kept_for_later).filter(|mark| mark.get().starts_with('{'));
    if wire.revision == 0 {
        return Err("revision is zero".to_owned());
    }
    Ok(AskRow {
        id: filled(wire.id).ok_or("requestID is empty")?,
        revision: wire.revision,
        asker_session_id: wire.asker_session_id.and_then(filled),
        asker_agent_id: wire.asker_agent_id.and_then(filled),
        head_agent_id: wire.head_agent_id.and_then(filled),
        blocking: wire.blocking,
        silence: wire
            .silence_policy
            .map(|policy| object(policy).map_err(|reason| format!("silencePolicy: {reason}")))
            .transpose()?,
        reversibility: wire.reversibility,
        material_damage: wire.material_damage,
        kept_for_later: mark.is_some(),
        kept_since_ms: mark
            .and_then(|mark| Fields::of(mark).one("at_ms"))
            .and_then(|at| plain(at).ok()),
        question: wire.question,
        asked_at_ms: wire.asked_at,
        review_facts: review_facts(wire.reviews, wire.attachments),
        raw: Json::copy(raw),
    })
}
