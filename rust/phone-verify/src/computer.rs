//! What is known of one computer, and when it's watched.

use phone_approval::{Millis, NotHere, Signer, SigningHere};
use serde_json::{Map, Value};

use crate::limits::KEY;
use crate::turn::Turn;

/// It takes a watch that asks for reviews.
const REVIEWS: &str = "presence-review-v1";
/// It says how much time is left, and when it has sent all that is open.
const MARKS: &str = "presence-marks-v1";
/// It takes a watch that asks for the words beside the summary.
const WORDS: &str = "presence-words-v1";

/// A watch that should be open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watch {
    /// Its number. **With another number it's another watch,** also when nothing else has changed: the open one is closed
    /// then and opened anew, so that the computer sends everything once more.
    pub number: u64,
    /// The parameters of `callosum.presence_watch`, as JSON.
    pub params: String,
}

#[derive(Debug, Default)]
pub(crate) struct Computer {
    pub session: Option<u64>,
    pub offers_watch: bool,
    has_reviews: bool,
    pub has_marks: bool,
    has_words: bool,
    /// What was said about the key in this session.
    pub key: Option<SigningHere>,
    pub standing: approval_standing::Standing,
    /// How far its clock is ahead of the steady one.
    pub ahead: Option<Millis>,
    up_since: Millis,
    /// The watch needn't wait for the key any more. That stays so for the whole session.
    is_released: bool,
    /// The number of the watch that is wanted.
    pub number: u64,
    /// Since when it's open.
    pub opened: Option<Millis>,
    /// It has sent everything that was open.
    pub has_replayed: bool,
}

impl Computer {
    /// A computer without a session. `number` is that of its first watch.
    pub fn new(number: u64) -> Self {
        Self {
            number,
            ..Self::default()
        }
    }

    pub fn session_up(
        &mut self,
        session: u64,
        features: &[String],
        offers_watch: bool,
        now: Millis,
    ) {
        let lists = |name: &str| features.iter().any(|feature| feature == name);
        self.session = Some(session);
        self.offers_watch = offers_watch;
        self.has_reviews = lists(REVIEWS);
        self.has_marks = lists(MARKS);
        self.has_words = lists(WORDS);
        self.key = None;
        self.up_since = now;
        self.is_released = false;
        self.watch_ended();
    }

    pub fn session_down(&mut self) {
        self.session = None;
        self.key = None;
        self.standing = approval_standing::Standing::NotKnown;
        self.watch_ended();
    }

    pub fn watch_ended(&mut self) {
        self.opened = None;
        self.has_replayed = false;
    }

    /// Whether the watch may be opened, as far as the key goes.
    ///
    /// A request to all devices that began before the key was known isn't offered to this phone. So the key comes first. But
    /// without one, requests can still be declined, so nobody waits for a key that doesn't come.
    pub fn settle(&mut self, turn: &mut Turn) {
        if self.session.is_none() || self.is_released {
            return;
        }
        let is_decided = !matches!(self.key, None | Some(SigningHere::Not(NotHere::Preparing)));
        self.is_released = is_decided || turn.has_come(self.up_since.saturating_add(KEY));
    }

    pub fn watch(&self) -> Option<Watch> {
        if self.session.is_none() || !self.offers_watch || !self.is_released {
            return None;
        }
        // The computer remembers the last choice of this phone, so a watch without one of these would take it back. And an older
        // one opens a watch with a member that it doesn't know as if it had none at all.
        let mut params = Map::new();
        params.insert("any_device".to_owned(), Value::Bool(true));
        if self.has_reviews {
            params.insert("reviews".to_owned(), Value::Bool(true));
        }
        if self.has_marks {
            params.insert("marks".to_owned(), Value::Bool(true));
        }
        if self.has_words {
            params.insert("words".to_owned(), Value::Bool(true));
        }
        Some(Watch {
            number: self.number,
            params: Value::Object(params).to_string(),
        })
    }

    /// With what the phone signs there, if it may.
    pub fn signer(&self) -> Option<&Signer> {
        match &self.key {
            Some(SigningHere::Ready(signer)) if self.session.is_some() => Some(signer),
            _ => None,
        }
    }

    /// Why it may not. `None` as long as that isn't decided.
    pub fn no_signer(&self) -> Option<&NotHere> {
        match &self.key {
            Some(SigningHere::Not(why)) if *why != NotHere::Preparing => Some(why),
            _ => None,
        }
    }
}
