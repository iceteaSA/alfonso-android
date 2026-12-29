//! What a watch sends, as this version understands it.
//!
//! **The notice decides what kind of request it is:** a `review` in it, else `any_device`, else neither. A notice that is half
//! of one kind and half of another is none that could be answered with a yes. With an id that can be right it's still a
//! request, and the person can decline it. Otherwise whatever waits for it would wait until it expires.

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cingulate_grant::canonicalize;
use phone_approval::phone_signed::{Pairing, Session};
use phone_approval::{Millis, Paragraph, Part, paragraphs};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use sha2::{Digest as _, Sha256};

use crate::sheet::{Asks, Entry, Review, Scope, Section};

/// The largest whole number that every reader of JSON holds exactly.
const MAX_INTEGER: u64 = (1 << 53) - 1;

/// The contract's limit for a review, before it's written as base64url.
const LONGEST_REVIEW: usize = 65_536;

const HEAD_FORMAT: &str = "operator-review-canonical/v1";
const REVIEW_FORMAT: &str = "operator-review/v1";

/// A notice.
pub(crate) enum Notice {
    /// Somebody asks.
    Asked(Box<Asked>),
    /// The request with this id has ended.
    Ended(String, End),
    /// Everything that is open has been sent.
    Replayed,
    /// Nothing that anybody could do something with.
    Unreadable,
}

/// How a request has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    Answered,
    Expired,
    Withdrawn,
    /// A word that came after this version. It has ended all the same.
    Other,
}

/// A request as it came. Nothing in it changes afterwards: what is shown and what is signed both come from here.
pub(crate) struct Asked {
    /// Names it at its computer.
    pub id: String,
    /// Names it together with everything that is signed or shown, and with its computer. The same id with another text is
    /// another request.
    pub mark: String,
    pub reference: Option<String>,
    pub scope: Scope,
    /// It's a review, also one that can't be shown.
    pub is_review: bool,
    pub asked_by: Option<String>,
    pub asks: Asks,
    pub wording: Option<Wording>,
    pub expires_at_ms: Option<Millis>,
    pub remaining_ms: Option<Millis>,
    /// What a yes needs. `None` if the request can only be declined.
    pub signs: Option<Signs>,
}

/// Kept only in memory so that an open sheet can follow a change of language.
pub(crate) struct Wording {
    pub summary: String,
    pub filed_by: String,
    pub words: Value,
}

#[derive(Deserialize)]
struct Beside {
    words: Value,
}

fn wording(raw: &Raw, body: &[u8]) -> Option<Wording> {
    // Missing, oversized or malformed display metadata must not change whether the original can be shown and answered.
    if body.len() > 262_144 {
        return None;
    }
    let beside: Beside = serde_json::from_slice(body).ok()?;
    Some(Wording {
        summary: text(&raw.summary)?.to_owned(),
        filed_by: text(&raw.asked_by)?.to_owned(),
        words: beside.words,
    })
}

/// What a yes to a request names.
pub(crate) struct Signs {
    pub about: About,
    pub expires_at_ms: u64,
    pub computer: String,
    pub device_fingerprint: String,
    pub pairing_id: String,
}

pub(crate) enum About {
    /// The digest that came with the text, and whether it's the one of the text on the screen.
    Text { sha256: String, is_right: bool },
    /// The digest of a review. It was checked when it was read.
    Review { digest: String },
}

impl Signs {
    /// The three facts of the session that this request belongs to, if they can be right at all.
    pub fn session(&self) -> Option<Session> {
        let pairing = Pairing::new(&self.device_fingerprint)?;
        Session::new(&self.computer, pairing, &self.pairing_id)
    }
}

/// The members that count. The same one twice is an error: two readers could see two different requests.
#[derive(Deserialize)]
struct Raw {
    #[serde(default, deserialize_with = "there")]
    request_id: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    ended: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    replayed: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    any_device: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    computer_name: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    request_ref: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    asked_by: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    summary: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    summary_sha256: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    expires_at_ms: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    remaining_ms: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    computer: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    device_fingerprint: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    pairing_id: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    review: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    review_digest: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    opened_by: Option<Value>,
    #[serde(default, deserialize_with = "there")]
    scope: Option<Value>,
}

/// A member that is `null` is there, and it's wrong. Without this it would look like one that isn't there.
fn there<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(from).map(Some)
}

fn text(value: &Option<Value>) -> Option<&str> {
    value.as_ref()?.as_str()
}

fn whole(value: &Option<Value>) -> Option<u64> {
    value
        .as_ref()?
        .as_u64()
        .filter(|&number| number <= MAX_INTEGER)
}

/// Reads one notice from this computer.
pub(crate) fn read(computer: &str, body: &[u8]) -> Notice {
    let Ok(raw) = serde_json::from_slice::<Raw>(body) else {
        return Notice::Unreadable;
    };
    let Some(id) = text(&raw.request_id).filter(|id| is_hex(id, 32)) else {
        let is_end = raw.request_id.is_none() && raw.replayed == Some(Value::Bool(true));
        return if is_end {
            Notice::Replayed
        } else {
            Notice::Unreadable
        };
    };
    if let Some(ended) = &raw.ended {
        let end = match ended.as_str() {
            Some("answered") => End::Answered,
            Some("expired") => End::Expired,
            Some("withdrawn") => End::Withdrawn,
            _ => End::Other,
        };
        return Notice::Ended(id.to_owned(), end);
    }
    Notice::Asked(Box::new(asked(computer, id, &raw, body)))
}

fn asked(computer: &str, id: &str, raw: &Raw, body: &[u8]) -> Asked {
    let scope = scope(raw);
    let read = (scope.is_sound.then_some(())).and_then(|()| match &raw.review {
        Some(_) => review(id, raw),
        None => plain(raw),
    });
    let expires_at_ms = whole(&raw.expires_at_ms);
    let digest = [&raw.summary_sha256, &raw.review_digest].map(|one| text(one).unwrap_or_default());
    let facts = [&raw.computer, &raw.device_fingerprint, &raw.pairing_id];
    let facts = facts.map(|one| text(one).unwrap_or_default());
    // The digest that the computer names can be wrong. So what was made of the text itself goes in, too.
    let shown = text(&raw.summary).map(|summary| hex(summary.as_bytes()));
    let expires = expires_at_ms.map(|at| at.to_string());
    let parts = [
        computer,
        id,
        digest[0],
        digest[1],
        shown.as_deref().unwrap_or_default(),
        expires.as_deref().unwrap_or_default(),
        scope.scope.word(),
        facts[0],
        facts[1],
        facts[2],
        if read.is_some() {
            "readable"
        } else {
            "unreadable"
        },
    ];
    let asked_by = text(&raw.asked_by).map(shown_line);
    let (asks, signs) = match read {
        Some((asks, signs)) => (asks, Some(signs)),
        None => (Asks::CannotBeShown, None),
    };
    let wording = matches!(asks, Asks::Text(_))
        .then(|| wording(raw, body))
        .flatten();
    Asked {
        id: id.to_owned(),
        mark: mark(&parts),
        reference: (text(&raw.request_ref))
            .filter(|reference| is_hex(reference, 32))
            .map(str::to_owned),
        scope: scope.scope,
        is_review: raw.review.is_some(),
        asked_by: asked_by.filter(|name| !name.trim().is_empty()),
        asks,
        wording,
        expires_at_ms: expires_at_ms.map(millis),
        remaining_ms: whole(&raw.remaining_ms).map(millis),
        signs,
    }
}

struct Scoped {
    scope: Scope,
    /// Everything that says something about it says the same.
    is_sound: bool,
}

/// If one thing points to all devices, the request counts as one for all: then closing the sheet never declines anything
/// for somebody else.
fn scope(raw: &Raw) -> Scoped {
    let any = raw.any_device == Some(Value::Bool(true));
    let has_name = text(&raw.computer_name).is_some_and(|name| !name.trim().is_empty());
    if raw.review.is_some() {
        let is_any = text(&raw.scope) == Some("any");
        let is_device = text(&raw.scope) == Some("device");
        let is_only_device = raw.any_device.is_none() && raw.request_ref.is_none();
        return Scoped {
            scope: match is_any || !is_only_device {
                true => Scope::AllDevices,
                false => Scope::ThisDevice,
            },
            is_sound: has_name && ((is_any && any) || (is_device && is_only_device)),
        };
    }
    let members = [&raw.any_device, &raw.computer_name, &raw.request_ref];
    let points_to_all = members.iter().any(|member| member.is_some());
    Scoped {
        scope: match points_to_all {
            true => Scope::AllDevices,
            false => Scope::ThisDevice,
        },
        // Computers that are older than the reference send none.
        is_sound: !points_to_all || (any && has_name),
    }
}

fn signs(raw: &Raw, about: About) -> Option<Signs> {
    Some(Signs {
        about,
        expires_at_ms: whole(&raw.expires_at_ms)?,
        computer: text(&raw.computer)?.to_owned(),
        device_fingerprint: text(&raw.device_fingerprint)?.to_owned(),
        pairing_id: text(&raw.pairing_id)?.to_owned(),
    })
}

/// A request that is a text.
fn plain(raw: &Raw) -> Option<(Asks, Signs)> {
    let summary = text(&raw.summary)?;
    text(&raw.asked_by)?;
    let sha256 = text(&raw.summary_sha256)?;
    let shown = paragraphs(summary);
    let is_seen = |part: &Part| {
        let (Part::Words(part) | Part::Code(part) | Part::Lookalike(part)) = part;
        !part.trim().is_empty()
    };
    let mut parts = shown.iter().flat_map(|paragraph| &paragraph.parts);
    let has_something = parts.any(is_seen);
    let about = About::Text {
        sha256: sha256.to_owned(),
        is_right: sha256 == format!("sha256:{}", hex(summary.as_bytes())),
    };
    let signs = signs(raw, about)?;
    has_something.then(|| (Asks::Text(Arc::new(shown)), signs))
}

/// A request that is a full review. `None` if not all of it can be shown, or if it isn't what the notice says.
fn review(id: &str, raw: &Raw) -> Option<(Asks, Signs)> {
    let encoded = text(&raw.review)?;
    // Four letters are three bytes. What is longer isn't even decoded.
    if encoded.len() > LONGEST_REVIEW.div_ceil(3) * 4 {
        return None;
    }
    let bytes =
        (URL_SAFE_NO_PAD.decode(encoded).ok()).filter(|bytes| bytes.len() <= LONGEST_REVIEW)?;
    let digest = text(&raw.review_digest)?;
    if hex(&bytes) != digest || canonicalize(&bytes).ok()? != bytes {
        return None;
    }
    let head: Value = serde_json::from_slice(&bytes).ok()?;
    let head = closed(&head, &HEAD, &[])?;
    let is_same = (head["format"] == HEAD_FORMAT)
        && head["request_id"] == id
        && head["expires_at_ms"].as_u64() == Some(whole(&raw.expires_at_ms)?)
        && is_named(head, "computer_name", &raw.computer_name)
        && is_named(head, "asked_by", &raw.asked_by)
        && is_named(head, "opened_by", &raw.opened_by)
        && is_named(head, "summary", &raw.summary);
    if !is_same {
        return None;
    }
    whole(&raw.remaining_ms)?;
    let document = closed(&head["review"], &["format", "title", "sections"], &[])?;
    let title = shows(&document["title"], Limit::Signs)?;
    if document["format"] != REVIEW_FORMAT || head["summary"] != title.as_str() {
        return None;
    }
    let listed = document["sections"].as_array()?;
    let sections: Option<Vec<Section>> = listed.iter().map(section).collect();
    let sections = sections?;
    let count: usize = sections.iter().map(|section| section.entries.len()).sum();
    if !(1..=64).contains(&sections.len()) || count > 4_096 {
        return None;
    }
    let shown = Review {
        opened_by: shows(&head["opened_by"], Limit::None)?,
        title,
        sections,
        check_code: format!("{}-{}", &digest[..3], &digest[3..6]).to_uppercase(),
    };
    // They aren't drawn from here, but what can't be seen in them would still be signed.
    shows(&head["asked_by"], Limit::None)?;
    shows(&head["computer_name"], Limit::None)?;
    let about = About::Review {
        digest: digest.to_owned(),
    };
    Some((Asks::Review(Arc::new(shown)), signs(raw, about)?))
}

const HEAD: [&str; 8] = [
    "format",
    "computer_name",
    "asked_by",
    "opened_by",
    "request_id",
    "expires_at_ms",
    "summary",
    "review",
];

/// Whether the notice says the same as the head of the review about this member.
fn is_named(head: &Map<String, Value>, name: &str, said: &Option<Value>) -> bool {
    head[name].is_string() && Some(&head[name]) == said.as_ref()
}

fn section(value: &Value) -> Option<Section> {
    let section = closed(value, &["heading", "entries"], &[])?;
    let listed = section["entries"]
        .as_array()
        .filter(|all| all.len() <= 1_000)?;
    let entries: Option<Vec<Entry>> = listed.iter().map(entry).collect();
    Some(Section {
        heading: shows(&section["heading"], Limit::Signs)?,
        entries: entries?,
    })
}

fn entry(value: &Value) -> Option<Entry> {
    let entry = closed(value, &["label"], &["detail"])?;
    let detail = match entry.get("detail") {
        Some(detail) => Some(shows(detail, Limit::Bytes)?),
        None => None,
    };
    Some(Entry {
        label: shows(&entry["label"], Limit::Bytes)?,
        detail,
    })
}

/// An object with all of these members and no others. One that nobody knows would be signed without having been shown.
fn closed<'a>(
    value: &'a Value,
    needed: &[&str],
    optional: &[&str],
) -> Option<&'a Map<String, Value>> {
    let object = value.as_object()?;
    let is_known =
        |name: &String| needed.contains(&name.as_str()) || optional.contains(&name.as_str());
    let is_whole = needed.iter().all(|name| object.contains_key(*name));
    (is_whole && object.keys().all(is_known)).then_some(object)
}

/// How long a text of a review may be, by the rules of the computer that has made it.
enum Limit {
    /// 200 characters.
    Signs,
    /// 1,024 bytes.
    Bytes,
    None,
}

/// A text of a review, if the person sees all of it on one line.
fn shows(value: &Value, limit: Limit) -> Option<String> {
    let text = value.as_str()?;
    let fits = match limit {
        Limit::Signs => text.chars().count() <= 200,
        Limit::Bytes => text.len() <= 1_024,
        Limit::None => true,
    };
    let is_seen = match paragraphs(text).as_slice() {
        [Paragraph { parts }] => matches!(parts.as_slice(), [Part::Words(_)]),
        _ => false,
    };
    // A tab counts as seen in a text that has lines. Here it could push something out of sight.
    (fits && is_seen && text.trim() == text && !text.contains('\t')).then(|| text.to_owned())
}

/// A name on one line, with the codes of what can't be seen in it.
fn shown_line(text: &str) -> String {
    let lines = paragraphs(text).into_iter().map(|paragraph| {
        let parts = paragraph.parts.into_iter();
        parts
            .map(|(Part::Words(part) | Part::Code(part) | Part::Lookalike(part))| part)
            .collect::<String>()
    });
    lines.collect::<Vec<_>>().join(" ")
}

/// A digest of these parts, each with its length before it, so that no two lists look the same.
fn mark(parts: &[&str]) -> String {
    let mut all = Sha256::new();
    for part in parts {
        all.update((part.len() as u64).to_be_bytes());
        all.update(part);
    }
    format!("{:x}", all.finalize())
}

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// None of these numbers is above 2^53.
fn millis(number: u64) -> Millis {
    Millis::try_from(number).unwrap_or(Millis::MAX)
}

/// Whether it's a number of so many lowercase hex digits.
fn is_hex(text: &str, digits: usize) -> bool {
    let is_digit = |sign| matches!(sign, b'0'..=b'9' | b'a'..=b'f');
    text.len() == digits && text.bytes().all(is_digit)
}
