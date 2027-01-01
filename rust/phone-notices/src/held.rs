//! One page of a computer's list, read once. What no other page and no tap can change is decided here.

use std::sync::Arc;

use phone_views::{ComputerKey, FonsoId, Millis};
use serde_json::value::RawValue;

use crate::attachments;
use crate::json::{Members, Unexpected};
use crate::limits;
use crate::rows::Attachment;
use crate::words::{line, paragraph, prose};

/// How a notice stands at its computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Unread,
    Read,
    Resolved,
    /// A word that this version doesn't know.
    Other,
}

/// The kinds of senders that matter here. Every other word is kept as [`Other`](Self::Other).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SenderKind {
    Fonso,
    Automation,
    App,
    Module,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Sender {
    pub kind: SenderKind,
    pub id: Option<Arc<str>>,
    pub name: Arc<str>,
}

/// A notice as its computer has said it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    pub id: i64,
    pub sender: Sender,
    /// The Fonso that an automation is about.
    pub about: Option<FonsoId>,
    /// The word by which the sender's notices of this kind can be muted. It's never shown.
    pub prefix: Option<Arc<str>>,
    pub label: Option<Arc<str>>,
    pub title: Option<Arc<str>>,
    pub body: Option<Arc<str>>,
    pub excerpt: Option<Arc<str>>,
    /// What the reader needs to draw the notice again after a language change.
    pub phrases: Option<Arc<serde_json::Value>>,
    pub is_said: bool,
    pub is_urgent: bool,
    pub state: State,
    pub resolution: Option<Arc<str>>,
    pub attachments: Arc<[Attachment]>,
    pub created_at: Option<Millis>,
    pub updated_at: Millis,
}

/// The order of a list: the newest change first, and of two in the same moment the one with the larger id.
pub(crate) type Place = (std::cmp::Reverse<Millis>, std::cmp::Reverse<i64>);

impl Held {
    pub fn place(&self) -> Place {
        (
            std::cmp::Reverse(self.updated_at),
            std::cmp::Reverse(self.id),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mute {
    pub id: i64,
    pub sender: Sender,
    pub prefix: Option<Arc<str>>,
    pub label: Option<Arc<str>>,
    pub until: Option<Millis>,
}

/// A page of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Sent {
    /// In the order of the list, each id once.
    pub rows: Vec<Arc<Held>>,
    /// The ids of rows that can't be read otherwise.
    pub unreadable: Vec<i64>,
    /// Every row could be read, so what isn't among them isn't on this page.
    pub is_whole: bool,
    pub mutes: Vec<Mute>,
    pub next: Option<Arc<str>>,
}

impl Sent {
    /// Whether a notice with this place would stand on this page. Only then does its absence say that it's gone.
    pub fn covers(&self, place: Place) -> bool {
        let is_above = |last: &Arc<Held>| place < last.place();
        self.is_whole && (self.next.is_none() || self.rows.last().is_some_and(is_above))
    }
}

pub(crate) fn read_answer(body: &[u8], computer: &ComputerKey) -> Result<Sent, Unexpected> {
    read_page(&Members::of_answer(body)?, computer)
}

/// What a watch has said: a whole new page, or `None` when it has only said that something may be new.
pub(crate) fn read_frame(body: &[u8], computer: &ComputerKey) -> Result<Option<Sent>, Unexpected> {
    let frame = Members::of_answer(body)?;
    match frame.text("kind").as_deref() {
        Some("resync" | "changes") => {}
        _ => return Err(Unexpected::new("a frame of another kind")),
    }
    let Some(changed) = frame
        .list("changed")
        .and_then(|changed| changed.last().copied())
    else {
        return Ok(None);
    };
    let row = Members::of(changed).and_then(|changed| changed.object("row"));
    row.map(|row| read_page(&row, computer)).transpose()
}

fn read_page(page: &Members<'_>, computer: &ComputerKey) -> Result<Sent, Unexpected> {
    let all = page
        .list("notices")
        .ok_or(Unexpected::new("no list of notices"))?;
    let mut sent = Sent {
        rows: Vec::with_capacity(all.len().min(limits::ROWS)),
        unreadable: Vec::new(),
        is_whole: true,
        mutes: Vec::new(),
        next: page.id("nextCursor"),
    };
    // A cursor that nobody can send back leads nowhere. It still says that this isn't the end.
    if sent.next.is_none() && page.get("nextCursor").is_some() {
        sent.is_whole = false;
    }
    // More than a page may have. What is behind the last one that counts isn't known then.
    sent.is_whole &= all.len() <= limits::ROWS;
    for raw in all.into_iter().take(limits::ROWS) {
        match read_row(raw, computer) {
            Ok(row) if sent.rows.iter().any(|known| known.id == row.id) => {}
            Ok(row) => sent.rows.push(Arc::new(row)),
            Err(id) => {
                sent.unreadable.extend(id);
                sent.is_whole = false;
            }
        }
    }
    sent.rows.sort_by_key(|row| row.place());
    let mutes = page.list("mutes").unwrap_or_default();
    let mutes = mutes.into_iter().take(limits::MUTES);
    sent.mutes = mutes.filter_map(read_mute).collect();
    Ok(sent)
}

fn sender(from: &Members<'_>) -> Sender {
    let name = from.text("senderName");
    let name = name.and_then(|name| line(&name, limits::NAME));
    Sender {
        kind: match from.text("senderKind").as_deref() {
            Some("agent") => SenderKind::Fonso,
            Some("flow") => SenderKind::Automation,
            Some("system") => SenderKind::App,
            Some("module") => SenderKind::Module,
            _ => SenderKind::Other,
        },
        id: from.id("senderId"),
        name: name.unwrap_or_default().into(),
    }
}

fn words(from: &Members<'_>, name: &str, most: usize) -> Option<Arc<str>> {
    line(&from.text(name)?, most).map(Arc::from)
}

/// With an error, the id is there if at least that can be read.
fn read_row(raw: &RawValue, computer: &ComputerKey) -> Result<Held, Option<i64>> {
    let row = Members::of(raw).ok_or(None)?;
    let id = row.number("id").ok_or(None)?;
    let sender = sender(&row);
    let is_said = row.get("message").is_some();
    let title = words(&row, "title", limits::TITLE).ok_or(Some(id))?;
    let body = row.text("body");
    let resolution = row.text("resolution");
    let phrases = row.get("words").and_then(|words| {
        let phrases = card_words::filed::phrases(words.get())?;
        Some(Arc::new(serde_json::json!({
            "title": &*title, "body": &body, "resolution": &resolution, "words": phrases,
        })))
    });
    let excerpt = (body.as_deref()).and_then(|body| paragraph(body, limits::EXCERPT));
    let body = body.and_then(|body| prose(&body, limits::BODY));
    let state = match row.text("state").ok_or(Some(id))?.as_str() {
        "unread" => State::Unread,
        "read" => State::Read,
        "resolved" => State::Resolved,
        _ => State::Other,
    };
    let about = match sender.kind {
        SenderKind::Automation => row.id("subjectAgentId").map(|id| FonsoId::from(&*id)),
        _ => None,
    };
    // In whose folder a file is looked for.
    let fonso = match sender.kind {
        SenderKind::Fonso => sender.id.as_deref().map(FonsoId::from),
        _ => about.clone(),
    };
    let attached = row.list("attachments").unwrap_or_default().into_iter();
    let attached =
        attached.filter_map(|raw| attachments::read(&Members::of(raw)?, computer, fonso.as_ref()));
    let key = row.text("key");
    let prefix = key.as_deref().and_then(|key| key.split(':').next());
    let prefix = prefix.filter(|prefix| !prefix.trim().is_empty());
    Ok(Held {
        id,
        about,
        prefix: prefix.map(Arc::from),
        label: words(&row, "prefixLabel", limits::NAME),
        // The body of a sentence that was said has all of it. Without one, the title is better than nothing.
        title: (!is_said || body.is_none()).then_some(title),
        body: body.map(Arc::from),
        excerpt: excerpt.map(Arc::from),
        phrases,
        is_said,
        is_urgent: row.text("severity").as_deref() == Some("urgent"),
        state,
        resolution: words(&row, "resolution", limits::TITLE),
        attachments: attached.take(limits::ATTACHMENTS).collect(),
        created_at: row.number("createdAt"),
        updated_at: row.number("updatedAt").ok_or(Some(id))?,
        sender,
    })
}

fn read_mute(raw: &RawValue) -> Option<Mute> {
    let mute = Members::of(raw)?;
    // One that can't be read is still only for a kind, and never for everything of the sender.
    let prefix = mute
        .get("prefix")
        .map(|_| mute.text("prefix").unwrap_or_default());
    Some(Mute {
        id: mute.number("muteId")?,
        sender: sender(&mute),
        prefix: prefix.map(Arc::from),
        label: words(&mute, "prefixLabel", limits::NAME),
        until: mute.number("until"),
    })
}
