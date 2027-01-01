//! Finding a message of the open chat by its words.
//!
//! Magic Context looks for it. This is the field, the question that is under way, and the hits so far.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;

use phone_causes::Reasons;
use phone_documents::whole_letters;
use phone_words::signs::{belongs_to_the_last, is_control, is_invisible};
use phone_words::{Tags, one_line};
use serde_json::{Value, json};

use crate::asking::{self, Calls, Refused};
use crate::events::{Address, Failure, Millis, Number, PageId, Service};
use crate::names;
use crate::rows::{cut, units};
use crate::turn::Turn;

/// The question goes out so long after the last letter.
const RESTS: Millis = 300;

/// A row shows some words around the hit. More than this doesn't fit on any screen.
const WORDS: usize = 2_000;

/// What the person does in the search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchAct {
    /// The magnifier of this open page was tapped.
    Open(PageId),
    /// The field says something else now.
    Types(String),
    /// "More results".
    More,
    /// "Try again".
    Again,
    /// The person has gone to a hit, and the chat lies over the search, or they have come back from there. While it's covered it
    /// keeps its words and its hits and asks for nothing.
    Covered(bool),
    /// The search was closed. Nothing is asked for it any more.
    Closed,
}

/// The search, as it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search {
    /// How it stands.
    pub state: Finding,
    /// What it has found so far. Each message is there once.
    pub hits: Vec<Arc<Hit>>,
    /// There are more, to be had with [`SearchAct::More`].
    pub has_more: bool,
    /// Magic Context could not search some older messages, whether or not it could say why.
    pub gap: Option<Arc<SearchGap>>,
}

/// What Magic Context said about the part it couldn't search.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchGap {
    /// The service's codes, to be put into words when the page is drawn.
    pub reasons: Option<Reasons>,
    /// The service's own words, for a reason the app doesn't know.
    pub message: Option<String>,
}

impl SearchGap {
    fn read(cause: &Value) -> Self {
        let reasons = Reasons::in_value(cause).or_else(|| {
            Reasons::for_code(
                phone_wire::services::MAGIC_CONTEXT,
                cause.get("code")?.as_str()?,
            )
        });
        let message = cause.get("message").and_then(Value::as_str).filter(|text| {
            // Only visible, single-line prose belongs below the hits.
            text.chars().take(501).count() <= 500
                && text
                    .chars()
                    .any(|c| !c.is_whitespace() && !belongs_to_the_last(c))
                && !text.chars().any(|c| is_control(c) || is_invisible(c))
        });
        Self {
            reasons,
            message: message.map(str::to_owned),
        }
    }
}

/// How a search stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Finding {
    /// The field is empty.
    #[default]
    Nothing,
    /// It's being looked for.
    Looking,
    /// These are the hits. None means that there are none.
    Found,
    /// It didn't work this time. What was found before stays.
    Failed,
    /// Chats of this Fonso can't be searched.
    NotAvailable,
}

/// A message that was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Its id, with which [`Event::LookFor`](crate::Event::LookFor) goes there.
    pub message: String,
    /// Who has said it.
    pub from: Speaker,
    /// When, in milliseconds since 1970.
    pub at: Option<i64>,
    /// The words around the hit, without their Markdown marks.
    pub words: String,
    /// Which parts of them were looked for, in UTF-16 units: from the first one up to the one behind the last.
    pub marks: Vec<(u32, u32)>,
    /// The words go on.
    pub is_cut: bool,
}

/// Who has said something in a chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The person.
    You,
    /// The Fonso.
    Fonso,
    /// Somebody else, or nobody knows.
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Asked {
    /// The page of hits. None is the first one.
    cursor: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Searching {
    at: Option<Address>,
    runner: Option<String>,
    query: String,
    state: Finding,
    hits: Vec<Arc<Hit>>,
    seen: HashSet<String>,
    next: Option<String>,
    gap: Option<Arc<SearchGap>>,
    /// The question goes out at this moment.
    ask_at: Option<Millis>,
    /// What is to be asked as soon as that is possible.
    due: Option<Asked>,
    asking: Calls<Asked>,
    /// What failed last, for another try.
    failed: Option<Asked>,
    /// The page of hits was unknown to Magic Context once, and it was asked from the start.
    has_begun_anew: bool,
    is_new: bool,
    /// The chat lies over it, at a hit.
    is_covered: bool,
    is_in_back: bool,
}

impl Searching {
    pub fn new() -> Self {
        Self {
            at: None,
            runner: None,
            query: String::new(),
            state: Finding::Nothing,
            hits: Vec::new(),
            seen: HashSet::new(),
            next: None,
            gap: None,
            ask_at: None,
            due: None,
            asking: Calls::default(),
            failed: None,
            has_begun_anew: false,
            is_new: true,
            is_covered: false,
            is_in_back: false,
        }
    }

    pub fn close(mut self, turn: &mut Turn) {
        self.asking.give_up(turn);
    }

    /* ------------------------------------------------------------ the person */

    pub fn types(&mut self, query: &str, turn: &mut Turn) {
        let query = query.trim();
        if query == self.query {
            return;
        }
        // Nobody waits for the answer to the old words any more.
        self.asking.give_up(turn);
        self.forget_question();
        query.clone_into(&mut self.query);
        if query.is_empty() {
            self.clear();
            self.set(Finding::Nothing);
        } else {
            self.ask_at = Some(turn.now.display + RESTS);
            self.set(Finding::Looking);
        }
    }

    pub fn more(&mut self) {
        if self.state == Finding::Found
            && let Some(cursor) = &self.next
        {
            self.due = Some(Asked {
                cursor: Some(cursor.clone()),
            });
            self.set(Finding::Looking);
        }
    }

    pub fn again(&mut self) {
        if let Some(asked) = self.failed.take() {
            self.has_begun_anew = false;
            self.due = Some(asked);
            self.set(Finding::Looking);
        }
    }

    fn forget_question(&mut self) {
        self.ask_at = None;
        self.due = None;
        self.failed = None;
        self.has_begun_anew = false;
        self.is_new |= self.gap.take().is_some();
    }

    fn clear(&mut self) {
        self.is_new |= !self.hits.is_empty();
        self.hits.clear();
        self.seen.clear();
        self.next = None;
        self.is_new |= self.gap.take().is_some();
    }

    fn set(&mut self, state: Finding) {
        self.is_new |= self.state != state;
        self.state = state;
    }

    /* ----------------------------------------------------- after each event */

    /// Asks what is to be asked. `at` is where the chat is, and `runner` who runs it there. Magic Context wants to know
    /// that, so the question waits until the phone does.
    pub fn after(&mut self, at: Option<&Address>, runner: Option<&str>, turn: &mut Turn) {
        if self.at.as_ref() != at {
            let is_other_chat = |old: &Address| {
                at.is_some_and(|at| (&at.harness, &at.session) != (&old.harness, &old.session))
            };
            let was_elsewhere = self.at.as_ref().is_some_and(is_other_chat);
            self.failed = self.asking.give_up(turn).pop().or(self.failed.take());
            self.at = at.cloned();
            if was_elsewhere && !self.query.is_empty() && self.ask_at.is_none() {
                // What was found is in a session that the Fonso has left.
                self.forget_question();
                self.due = Some(Asked { cursor: None });
                self.set(Finding::Looking);
            } else {
                self.ask_again();
            }
        }
        self.runner = runner.map(str::to_owned);
        if self.is_resting() {
            return;
        }
        if self.ask_at.is_some_and(|at| turn.now.display >= at) {
            self.ask_at = None;
            self.due = Some(Asked { cursor: None });
        }
        self.ask(turn);
    }

    /// What was under way when the session ended is asked in the next one.
    fn ask_again(&mut self) {
        if self.state == Finding::Looking && self.ask_at.is_none() && self.due.is_none() {
            self.due = self.failed.take().or(Some(Asked { cursor: None }));
        }
    }

    fn ask(&mut self, turn: &mut Turn) {
        let Some(asked) = self.due.clone().filter(|_| self.asking.is_empty()) else {
            return;
        };
        if turn.session(self.at.as_ref()).is_none() {
            // It stays due, for when the computer is back.
            self.fail(asked);
            return;
        }
        let (Some(at), Some(runner)) = (&self.at, &self.runner) else {
            self.set(Finding::Looking);
            return;
        };
        let mut params = json!({
            "query": self.query,
            "scope": { "session": {
                "runner": runner,
                "harness": at.harness,
                "session": at.session,
            }},
            "sources": ["message"],
        });
        if let Some(cursor) = &asked.cursor {
            params["cursor"] = cursor.as_str().into();
        }
        let what = (Service::MagicContext, names::SEARCH);
        let at = self.at.clone();
        if self
            .asking
            .ask(asked, at.as_ref(), what, params, None, turn)
        {
            self.due = None;
            self.failed = None;
            self.set(Finding::Looking);
        }
    }

    pub fn session(&mut self, turn: &mut Turn) {
        if let Some(asked) = self.asking.give_up(turn).pop() {
            self.failed = Some(asked);
            self.ask_again();
        }
    }

    pub fn front(&mut self, turn: &mut Turn) {
        self.is_in_back = false;
        if self.asking.is_late(turn.now.display) {
            self.session(turn);
        }
    }

    /// What was under way is asked when the app is in front again.
    pub fn back(&mut self, turn: &mut Turn) {
        self.session(turn);
        self.is_in_back = true;
    }

    pub fn covered(&mut self, turn: &mut Turn) {
        self.session(turn);
        self.is_covered = true;
    }

    pub fn uncovered(&mut self) {
        self.is_covered = false;
    }

    /// Nobody looks at it, so nothing is asked for it.
    pub fn is_resting(&self) -> bool {
        self.is_covered || self.is_in_back
    }

    /* --------------------------------------------------------------- answers */

    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> bool {
        let Some(asked) = self.asking.answered(number, turn) else {
            return false;
        };
        match result {
            Ok(body) => self.found(&asked, body),
            Err(refusal) => match asking::code(refusal) {
                Some("cursor_invalid") if !self.has_begun_anew => {
                    self.has_begun_anew = true;
                    self.due = Some(Asked { cursor: None });
                }
                Some("cursor_invalid") => self.fail(Asked { cursor: None }),
                _ if Refused::of(refusal) == Refused::Passes => self.fail(asked),
                _ => {
                    self.clear();
                    self.failed = Some(Asked { cursor: None });
                    self.set(Finding::NotAvailable);
                }
            },
        }
        true
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        let asked = self.asking.too_slow(number, turn);
        let is_ours = asked.is_some();
        if let Some(asked) = asked {
            self.fail(asked);
        }
        is_ours
    }

    fn fail(&mut self, asked: Asked) {
        if asked.cursor.is_none() && !self.has_begun_anew {
            // What is there was found for other words.
            self.clear();
        }
        self.failed = Some(asked);
        self.set(Finding::Failed);
    }

    fn found(&mut self, asked: &Asked, body: &[u8]) {
        let answer = serde_json::from_slice::<Value>(body).ok();
        let answer = answer.map(|mut answer| match answer.get_mut("result") {
            Some(result) => result.take(),
            None => answer,
        });
        let Some((answer, hits)) = answer
            .as_ref()
            .and_then(|answer| Some((answer, answer.get("hits")?.as_array()?)))
        else {
            self.fail(asked.clone());
            return;
        };
        if asked.cursor.is_none() && !self.has_begun_anew {
            // The hits of the old words stay until there are others, so that the page doesn't go empty with each letter.
            self.clear();
        }
        for hit in hits {
            let Some(hit) = self.read(hit) else { continue };
            if self.seen.insert(hit.message.clone()) {
                self.hits.push(Arc::new(hit));
            }
        }
        let next = answer.get("next_cursor").and_then(Value::as_str);
        // One that leads to itself leads nowhere.
        self.next = next
            .filter(|next| asked.cursor.as_deref() != Some(next))
            .map(str::to_owned);
        if answer.get("complete").and_then(Value::as_bool) == Some(false) {
            let gap = answer.get("cause").map(SearchGap::read).unwrap_or_default();
            // A later page that can't explain the gap doesn't take away what an earlier page said.
            if self.gap.is_none() || gap.reasons.is_some() || gap.message.is_some() {
                self.gap = Some(Arc::new(gap));
            }
        }
        self.is_new = true;
        self.set(Finding::Found);
    }

    /// A hit, if it's a message of this chat. Magic Context was asked for nothing else, and what it says all the same must
    /// not lead into a foreign chat.
    fn read(&self, hit: &Value) -> Option<Hit> {
        let at = self.at.as_ref()?;
        let text = |value: &Value, key: &str| value.get(key)?.as_str().map(str::to_owned);
        let chat = hit.get("session")?;
        let is_ours = text(chat, "harness")? == at.harness
            && text(chat, "session")? == at.session
            && text(chat, "runner") == self.runner
            && text(hit, "source")? == "message";
        let message = text(hit, "message_id").filter(|id| is_ours && !id.is_empty())?;
        let ranges = hit.get("match_ranges").and_then(Value::as_array);
        let ranges = ranges.into_iter().flatten().filter_map(|range| {
            let place = |nth: usize| usize::try_from(range.get(nth)?.as_u64()?).ok();
            Some(place(0)?..place(1)?)
        });
        let ranges: Vec<Range<usize>> = ranges.collect();
        // Whoever finds it doesn't say by which rules the message was written. What looks like a tag and is one shows its words.
        let mut shown = one_line(&text(hit, "snippet")?, Tags::Ours, &ranges);
        for mark in &mut shown.marks {
            *mark = whole_letters(&shown.text, mark.clone());
        }
        let end = cut(&shown.text, WORDS);
        let is_cut = end < shown.text.len();
        shown.text.truncate(end);
        let marks = shown.marks.iter().filter(|mark| mark.end <= end);
        let place = |at: usize| units(&shown.text[..at]);
        Some(Hit {
            message,
            from: match hit.get("role").and_then(Value::as_str) {
                Some("user") => Speaker::You,
                Some("assistant") => Speaker::Fonso,
                _ => Speaker::Other,
            },
            at: hit.get("at_ms").and_then(Value::as_i64),
            marks: marks
                .map(|mark| (place(mark.start), place(mark.end)))
                .collect(),
            words: shown.text,
            is_cut,
        })
    }

    /* ---------------------------------------------------------------- moments */

    pub fn wake_at(&self) -> Option<Millis> {
        if self.is_resting() {
            return None;
        }
        self.ask_at.into_iter().chain(self.asking.wake_at()).min()
    }

    pub fn tick(&mut self, turn: &mut Turn) {
        self.asking.tick(turn);
    }

    pub fn has_news(&self) -> bool {
        self.is_new
    }

    pub fn view(&mut self) -> Search {
        self.is_new = false;
        Search {
            state: self.state,
            hits: self.hits.clone(),
            has_more: self.next.is_some(),
            gap: self.gap.clone(),
        }
    }
}
