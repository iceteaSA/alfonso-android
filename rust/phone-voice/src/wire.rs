//! The calls and answers of `colliculus`, which turns speech into text, and of `striatum`, which chooses the engine.
//!
//! The parameters are made here and nowhere else, so the tests can hold them against the services' own samples. An answer is read
//! with what is needed of it and nothing more.

use std::collections::BTreeSet;

use phone_wire::Unexpected;
use phone_wire::services::{COLLICULUS, STRIATUM};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value, json};

/// Asks for a Fonso's word list and for its settings about speech.
pub(crate) const WORDS: &str = "context.for_agent";
/// Asks for an engine. It makes a decision that the computer keeps for a while, so it's a change.
pub(crate) const SELECT: &str = "route.select";
/// Says what comes. Each one makes a new upload.
pub(crate) const BEGIN: &str = "media.upload_begin";
/// Brings a piece.
pub(crate) const APPEND: &str = phone_wire::MEDIA_APPEND;
/// Asks how much is there.
pub(crate) const UPLOAD_STATUS: &str = "media.upload_status";
/// All of it is there.
pub(crate) const COMMIT: &str = "media.upload_commit";
/// Has it turned into text. This is what costs money.
pub(crate) const SUBMIT: &str = "media.submit";
/// Asks how a job is.
pub(crate) const STATUS: &str = "media.status";
/// Asks for the text of a job.
pub(crate) const RESULT: &str = "media.result";
/// Ends a job.
pub(crate) const CANCEL: &str = "media.cancel";

/// What a computer has to offer, or nothing that's said for one of its Fonsos can become text. Whoever shows a button to speak leaves
/// it out where one of these is missing for sure. The Fonso's word list isn't among them: a message goes without it, too.
pub const NEEDED: [(&str, &str); 7] = [
    (COLLICULUS, APPEND),
    (COLLICULUS, BEGIN),
    (COLLICULUS, COMMIT),
    (COLLICULUS, RESULT),
    (COLLICULUS, STATUS),
    (COLLICULUS, SUBMIT),
    (STRIATUM, SELECT),
];

/// The member of the parameters of [`APPEND`] for the bytes as base64.
pub(crate) const PIECE_MEMBER: &str = "data";

const CONSUMER: &str = "colliculus.voice_message";
const KIND: &str = "transcribe";
const MIME: &str = "audio/wav";

/// Whether speech may go to a provider in the cloud.
///
/// The stricter one is the smaller one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Privacy {
    /// It stays on the person's own devices. Their computer is one of them.
    LocalOnly,
    RemoteAllowed,
}

impl Privacy {
    fn as_str(self) -> &'static str {
        match self {
            Self::LocalOnly => "local_only",
            Self::RemoteAllowed => "remote_allowed",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Order {
    LocalFirst,
    #[default]
    OnlineFirst,
}

/// A word that the engine should know how to write.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Term {
    pub text: String,
    /// Exactly as the computer has said it.
    pub weight: Number,
}

/// A Fonso's word list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct WordList {
    pub version: String,
    pub terms: Vec<Term>,
    pub privacy: Privacy,
    #[serde(default)]
    pub order: Order,
    /// The words themselves may go to a provider, too.
    pub terms_may_leave: bool,
}

/// What the file is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Sound {
    pub bytes: u64,
    pub sha256: String,
}

/// The engine that was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Engine {
    pub decision: String,
    pub model: String,
    pub provider: Option<String>,
    /// It runs on the computer itself.
    pub is_local: bool,
    /// It runs on a phone. This app never offers such an engine.
    pub is_of_the_phone: bool,
}

impl Engine {
    pub fn name(&self) -> Option<String> {
        Some(format!("{}/{}", self.provider.as_ref()?, self.model))
    }
}

pub(crate) fn words(fonso: &str, version: Option<&str>) -> String {
    let mut params = json!({ "agent_id": fonso, "purpose": "bias" });
    if let Some(version) = version {
        params["if_version"] = version.into();
    }
    params.to_string()
}

/// The language isn't said: the phone's own language isn't the one that somebody has spoken, and nobody has chosen one.
pub(crate) fn select(
    privacy: Privacy,
    length: i64,
    has_terms: bool,
    exclude: Option<&BTreeSet<String>>,
) -> String {
    let mut requirements = json!({});
    if has_terms {
        requirements["bias"] = true.into();
    }
    requirements["duration_ms"] = length.into();
    requirements["format"] = MIME.into();
    let mut params = json!({ "consumer": CONSUMER });
    if let Some(exclude) = exclude.filter(|names| !names.is_empty()) {
        params["exclude"] = json!(exclude);
    }
    params["kind"] = KIND.into();
    params["privacy"] = privacy.as_str().into();
    params["requirements"] = requirements;
    params.to_string()
}

pub(crate) fn begin(sound: &Sound) -> String {
    json!({ "mime": MIME, "bytes": sound.bytes, "sha256": sound.sha256 }).to_string()
}

pub(crate) fn piece(upload: &str, offset: u64) -> String {
    json!({ "upload_id": upload, "offset": offset }).to_string()
}

pub(crate) fn upload(id: &str) -> String {
    json!({ "upload_id": id }).to_string()
}

pub(crate) fn job(id: &str) -> String {
    json!({ "job_id": id }).to_string()
}

/// What [`SUBMIT`] has to be told.
pub(crate) struct NewJob<'a> {
    pub client_job: &'a str,
    pub fonso: &'a str,
    pub engine: &'a Engine,
    pub upload: &'a str,
    pub sound: &'a Sound,
    pub terms: &'a [Term],
}

impl NewJob<'_> {
    pub fn params(&self) -> String {
        let mut input = json!({
            "audio": {
                "object_id": self.upload,
                "mime": MIME,
                "bytes": self.sound.bytes,
                "sha256": self.sound.sha256,
            },
        });
        if !self.terms.is_empty() {
            input["bias"] = json!({ "terms": self.terms });
        }
        json!({
            "client_job_id": self.client_job,
            "agent_id": self.fonso,
            "kind": KIND,
            "model": self.engine.model,
            "decision_id": self.engine.decision,
            "input": input,
        })
        .to_string()
    }
}

/// An answer can't be read. Its text never goes further, because it can be private.
#[derive(Debug)]
pub(crate) struct Unreadable;

impl From<Unexpected> for Unreadable {
    fn from(_: Unexpected) -> Self {
        Self
    }
}

type Read<T> = Result<T, Unreadable>;

/// The answer itself, out of its `{"result": ...}` if it stands in one.
fn object(body: &str) -> Read<Map<String, Value>> {
    let Ok(Value::Object(mut object)) = serde_json::from_str(body) else {
        return Err(Unreadable);
    };
    match object.get_mut("result") {
        Some(Value::Object(result)) => Ok(std::mem::take(result)),
        _ => Ok(object),
    }
}

fn text(object: &Map<String, Value>, name: &str) -> Read<String> {
    let text = object.get(name).and_then(Value::as_str);
    let text = text.filter(|text| !text.trim().is_empty());
    text.map(str::to_owned).ok_or(Unreadable)
}

fn number(object: &Map<String, Value>, name: &str) -> Read<u64> {
    object.get(name).and_then(Value::as_u64).ok_or(Unreadable)
}

/// `None` when the list that was named is still the right one.
///
/// Whatever isn't said about privacy, or in a word that nobody knows yet, counts as the strictest.
pub(crate) fn read_words(body: &str) -> Read<Option<WordList>> {
    let object = object(body)?;
    let version = text(&object, "version")?;
    if object.get("unchanged") == Some(&Value::Bool(true)) {
        return Ok(None);
    }
    let terms = object.get("terms").and_then(Value::as_array);
    let terms = terms.ok_or(Unreadable)?.iter().filter_map(|term| {
        let text = term.get("text")?.as_str().filter(|text| !text.is_empty())?;
        let weight = term.get("weight").and_then(Value::as_number).cloned();
        Some(Term {
            text: text.to_owned(),
            weight: weight.unwrap_or_else(|| 0.into()),
        })
    });
    let its = object.get("privacy").and_then(|all| all.get(KIND));
    let its = |name| its.and_then(|its| its.get(name));
    let is_allowed = its("media").and_then(Value::as_str) == Some(Privacy::RemoteAllowed.as_str());
    Ok(Some(WordList {
        version,
        terms: terms.collect(),
        privacy: if is_allowed {
            Privacy::RemoteAllowed
        } else {
            Privacy::LocalOnly
        },
        order: if its("order").and_then(Value::as_str) == Some("local_first") {
            Order::LocalFirst
        } else {
            Order::OnlineFirst
        },
        terms_may_leave: its("bias_remote") == Some(&Value::Bool(true)),
    }))
}

/// A choice that belongs to another service can't be used by `media.submit`.
pub(crate) fn read_engine(body: &str) -> Read<Option<Engine>> {
    let object = object(body)?;
    let engine = object.get("engine").and_then(Value::as_object);
    let engine = engine.ok_or(Unreadable)?;
    // Older routers didn't name the service. Only a choice known to belong elsewhere is rejected.
    if engine
        .get("module")
        .is_some_and(|module| module.as_str() != Some(COLLICULUS))
    {
        return Ok(None);
    }
    // An engine that doesn't say that it's local may be anywhere.
    let is = |name| engine.get(name) == Some(&Value::Bool(true));
    Ok(Some(Engine {
        decision: text(&object, "decision_id")?,
        model: text(engine, "model")?,
        provider: text(engine, "provider").ok(),
        is_local: is("local"),
        is_of_the_phone: is("caller_local"),
    }))
}

pub(crate) fn read_begun(body: &str) -> Read<String> {
    text(&object(body)?, "upload_id")
}

pub(crate) fn read_received(body: &str) -> Read<u64> {
    number(&object(body)?, "received")
}

/// How an upload is.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    Open { received: u64 },
    Committed,
}

pub(crate) fn read_upload(body: &str) -> Read<Standing> {
    let object = object(body)?;
    if object.get("state").and_then(Value::as_str) == Some("committed") {
        return Ok(Standing::Committed);
    }
    let received = number(&object, "received")?;
    Ok(Standing::Open { received })
}

/// What the computer has, when it has all of it.
pub(crate) fn read_committed(body: &str) -> Read<Sound> {
    let object = object(body)?;
    if text(&object, "state")? != "committed" || text(&object, "mime")? != MIME {
        return Err(Unreadable);
    }
    Ok(Sound {
        bytes: number(&object, "bytes")?,
        sha256: text(&object, "sha256")?,
    })
}

pub(crate) fn read_job(body: &str) -> Read<String> {
    text(&object(body)?, "job_id")
}

/// How a job is.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum JobIs {
    Running,
    Done,
    Failed(Refusal),
    /// Somebody has ended it.
    Cancelled,
}

pub(crate) fn read_job_status(body: &str) -> Read<JobIs> {
    let status = Value::Object(object(body)?);
    let state = status
        .get("status")
        .and_then(Value::as_str)
        .ok_or(Unreadable)?;
    Ok(match state {
        "queued" | "running" => JobIs::Running,
        "done" => JobIs::Done,
        "cancelled" | "canceled" => JobIs::Cancelled,
        "failed" => {
            let failure = status.get("failure");
            let member = |name| failure?.get(name);
            let code = member("code").and_then(Value::as_str).unwrap_or("failed");
            let mut refusal = Refusal::new(code, member("detail"));
            // Terminal answers carry causes beside the unchanged failure object.
            refusal.causes = causes(&status);
            let class = member("class").and_then(Value::as_str);
            refusal.is_transient |= class == Some("transient");
            JobIs::Failed(refusal)
        }
        _ => return Err(Unreadable),
    })
}

/// The words, or `None` when nothing was said.
pub(crate) fn read_result(body: &str) -> Read<Option<String>> {
    let object = object(body)?;
    let words = object.get("text").and_then(Value::as_str);
    let words = words.ok_or(Unreadable)?.trim();
    let is_silent = object.get("no_speech") == Some(&Value::Bool(true));
    Ok((!is_silent && !words.is_empty()).then(|| words.to_owned()))
}

/// A refusal, with what its detail says. The sentence that comes with it is for nobody's eyes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub code: String,
    /// It can be otherwise in a while.
    pub is_transient: bool,
    /// The service has said that it stays like this.
    pub is_permanent: bool,
    pub reason: Option<String>,
    pub language: Option<String>,
    /// What the service that chooses engines has said, when the other one asks it.
    pub routing_code: Option<String>,
    pub route_retry_delay: Option<i64>,
    /// The approval that would lift a spending limit.
    pub card: Option<String>,
    pub causes: Option<Box<Value>>,
}

impl Refusal {
    pub fn read(code: &str, detail: Option<&str>) -> Self {
        let detail = detail.and_then(|detail| serde_json::from_str(detail).ok());
        Self::new(code, detail.as_ref())
    }

    fn new(code: &str, detail: Option<&Value>) -> Self {
        let fields = detail.and_then(Value::as_object);
        let its = |name| fields.and_then(|detail| text(detail, name).ok());
        let class = its("class");
        Self {
            code: code.to_owned(),
            is_transient: class.as_deref() == Some("transient"),
            is_permanent: class.as_deref() == Some("permanent"),
            reason: its("reason"),
            language: its("language").filter(|tag| {
                tag.len() <= 35
                    && tag.split('-').all(|part| {
                        !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
                    })
            }),
            routing_code: its("routing_code"),
            route_retry_delay: phone_wire::route_retry_delay(code, fields),
            card: its("card_id"),
            causes: detail.and_then(causes),
        }
    }
}

fn causes(entry: &Value) -> Option<Box<Value>> {
    phone_causes::Reasons::in_value(entry)?;
    entry.get("causes").cloned().map(Box::new)
}

#[cfg(test)]
#[test]
fn recorded_causes_leave_the_voice_refusal_reader_unchanged() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/cause-refusals-v1");
    let subdir = "phone-voice-message";
    let read = |file: &std::path::Path| {
        let sample: serde_json::Value =
            serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let answer = &sample["answer"];
        let detail = answer.get("detail").map(serde_json::Value::to_string);
        Refusal::read(answer["code"].as_str().unwrap(), detail.as_deref())
    };
    for file in std::fs::read_dir(dir.join("after").join(subdir)).unwrap() {
        let file = file.unwrap();
        let before = read(&dir.join("before").join(subdir).join(file.file_name()));
        let mut after = read(&file.path());
        assert!(after.causes.take().is_some());
        assert_eq!(before, after);
    }
}
