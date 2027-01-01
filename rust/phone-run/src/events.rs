//! What goes in and what comes out.

use std::sync::Arc;

use phone_details::OwnWords;
use phone_link::{Millis, Refusal, WatchEnd};

use crate::{
    picture::Picture,
    rows::{RunKind, Whole},
};

/// The number of a call or a watch. Numbers go up and are never used twice in one [`Run`](crate::Run).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub u64);

/// Something that has happened.
///
/// An event about a call or a watch that nobody waits for any more changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Whether the page is in front of the person: it's the page on top, and the app is in front. Until this is said, it isn't.
    InFront(bool),
    /// There is a session with the run's computer, and it's a new one: nothing of an earlier session goes on in it.
    SessionUp,
    /// There is no session any more. Whatever was open in it is over, and no report about it has to come.
    SessionDown,
    /// The computer offers other operations than before.
    OperationsChanged,
    /// The watch has brought something.
    Notice {
        /// The watch.
        number: Number,
        /// The notice as it came.
        body: Vec<u8>,
    },
    /// The watch has ended or wasn't opened.
    WatchEnded {
        /// The watch.
        number: Number,
        /// Why.
        end: WatchEnd,
        /// The code of the service's own error, if it was the service that has refused or ended it.
        code: Option<String>,
    },
    /// The answer to a call has come.
    Answered {
        /// The call.
        number: Number,
        /// The answer as it came. Its length decides when the next one is asked for.
        body: Vec<u8>,
    },
    /// The computer has refused a call.
    Refused {
        /// The call.
        number: Number,
        /// What the refusal means.
        why: Refusal,
        /// Its code.
        code: String,
    },
    /// A call has ended without an answer.
    Failed(Number),
    /// A call got no answer in the time that its order has named. The caller measures that, and leaves out the time in which a
    /// long answer was arriving.
    TooSlow(Number),
    /// Whether a finger is on the picture.
    Finger(bool),
    /// The size of the person's text in percent. The cards grow with it from 100 to 160.
    TextSize(u16),
    /// Nothing but the time. To be sent when [`Run::wake_at`](crate::Run::wake_at) has come.
    Tick,
}

/// Something to be done, in the order given. The service is always `prefrontal`, at the computer of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Open the watch. It ends with [`Event::WatchEnded`], or with the session.
    Watch {
        /// Its number.
        number: Number,
        /// The operation.
        operation: &'static str,
        /// Its parameters, as JSON.
        params: String,
    },
    /// Close the watch. No report has to come.
    Close(Number),
    /// Ask. Every call ends with an event, unless it's [forgotten](Self::Forget) or its session ends before.
    Ask {
        /// Its number.
        number: Number,
        /// The operation.
        operation: &'static str,
        /// Its parameters, as JSON.
        params: String,
        /// How long the computer may take. Then the call is [too slow](Event::TooSlow).
        patience: Millis,
    },
    /// Nobody waits for this call any more.
    Forget(Number),
    /// A question has been open for ten seconds, or ten more, and the computer has said nothing to it. Its link should be
    /// checked.
    CheckLink,
}

/// The whole page.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// How well what is shown is known.
    pub stands: Stands,
    /// The run as it was in the last answer. `None` until there is one.
    pub shown: Option<Arc<Shown>>,
}

/// How well a page is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// The computer was asked, and nothing has gone wrong. Without a run, that is the first reading.
    Good,
    /// It couldn't be read, and is tried again. The run, if there is one, is as it was when it was last read.
    NotRefreshed,
    /// The computer doesn't show this run, and it isn't asked again.
    Over(Over),
}

/// Why nothing is asked for any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// The computer has no record of this run any more.
    NoRecord,
    /// The computer is older than this page, and doesn't show how runs went. That's over when it offers other operations.
    NotOffered,
    /// The computer doesn't take this phone for one that it's paired with.
    NotThisPhone,
    /// The computer can't make sense of the question.
    NotUnderstood,
}

/// A run as a page shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// What was asked for.
    pub kind: RunKind,
    /// Its title.
    pub title: OwnWords,
    /// The line about the whole of it.
    pub whole: Whole,
    /// Its picture.
    pub picture: Picture,
}

impl Shown {
    /// Words for TalkBack are made separately, so a change of language need not rearrange a run.
    /// `before` must be a rendering of this same picture, if there is one.
    pub fn with_cause_words(
        self: &Arc<Self>,
        view: &phone_causes::View<'_>,
        before: Option<&Arc<Self>>,
    ) -> Arc<Self> {
        let before = before.unwrap_or(self);
        let mut new = None;
        for (card, reasons) in self.picture.causes() {
            let sentence = reasons.known_sentence(view);
            if before.picture.cards[card].cause != sentence {
                let new = new.get_or_insert_with(|| (**before).clone());
                new.picture.cards[card].cause = sentence;
            }
        }
        new.map_or_else(|| before.clone(), Arc::new)
    }
}
