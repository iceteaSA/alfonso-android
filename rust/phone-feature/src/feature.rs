//! The trait.

use std::fmt::Debug;
use std::sync::Arc;

use phone_views::{ComputerKey, Millis, Now};
use phone_words::Written;

use crate::PageNumber;
use crate::events::{Event, Order};
use crate::facts::Facts;
use crate::random::Random;
use crate::told::ToldKind;
use crate::waits::Waits;

/// Permission to start one queued change. A later receipt can still be recovered
/// on a new connection, but that connection must never issue a session-bound request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dispatch {
    /// Cancel before sending.
    Refuse,
    /// Any connection to this pairing may start the change.
    Paired,
    /// Use the same connection that supplied the facts the person agreed to.
    Only(crate::Session),
}

/// A retained message that can lend one of its blocks to a local document.
pub struct MessageWords<'a> {
    /// What was written.
    pub source: &'a str,
    /// The displayed blocks, which decide what can open.
    pub shown: &'a Written,
    /// Where it was read, for the document's attribution.
    pub computer: &'a ComputerKey,
}

/// A page of the app that the core doesn't know, with everything that keeps it right.
///
/// It hears events and gives orders. **It never waits, and it has no clock, no thread and no file:** it runs on the thread of the
/// core's one loop, and whatever it takes there everybody waits for.
///
/// There is one of each for the whole life of a core. When the core ends in whatever way, it ends without a word, and the next core
/// begins with a new one. So what it has to know then, it has to [keep](Order::Keep).
///
/// # What a feature may rely on
///
/// The core sees to all of this, and no feature has to:
///
/// - Each [`Ask`](Order::Ask), [`Fetch`](Order::Fetch), [`Tap`](Order::Tap), [`Sign`](Order::Sign), [`Check`](Order::Check),
///   [`Register`](Order::Register), [`DepositKey`](Order::DepositKey) and [`Find`](Order::Find) gets exactly one answer, whatever happens.
///   Only what was [forgotten](Order::Forget) gets none.
/// - An [`Android`](Order::Android) has its one end also when it was forgotten and when the page is gone.
/// - The end of a session ends every question and watch in it, with [`Lost`](crate::Failure::Lost). The facts have changed by then.
/// - Nothing else comes for a number that is over, or for a page that isn't open.
/// - A tap is written down before it goes and never runs twice. What was kept before a tap is written before the tap leaves.
/// - While the person signs out, nothing goes out.
/// - What is kept about a computer goes with it when it's unpaired, and everything goes when the person signs out.
/// - The chat, the lists and the person's answers never wait for a feature. All features share three questions and four watches at
///   a computer, and the page that lies uppermost goes first.
/// - A computer that is asked and says nothing for ten seconds is looked after, so a page beside a silent one hears of it from the facts
///   long before its patience is over.
pub trait Feature: Send + 'static {
    /// Its name, for ever: what it keeps stands under this name. Small letters.
    const NAME: &'static str;

    /// The changes that it makes with a [call](crate::Change::Call) of its own, each with its service. A tap with another one never leaves.
    /// No two features make the same change, or one could undo what the other one shows.
    const CHANGES: &'static [(&'static str, &'static str)];

    /// So many bytes it may keep for a [while](crate::Place::Passing). When it's more, what wasn't used for the longest goes.
    const KEEPS: usize;

    /// So many bytes it may keep [for good](crate::Place::Lasting), all keys and values together. Most features need none, or a few for
    /// a choice of the person.
    const LASTS: usize = 0;

    /// A watch, with its service, that this feature has open at every computer all the time, whether or not somebody sees its page. **It has a
    /// place of its own** beside the four that all features share, and gives it to nobody. Only one feature of the app may have such a
    /// one: a computer that waits for the person must always be heard.
    const ALWAYS: Option<(&'static str, &'static str)> = None;

    /// Whether it seals what the person types, and so gets [the key for that](crate::Order::DepositKey). Only one feature of the app may:
    /// whoever has this key can save something in a vault in the name of this phone.
    const SEALS: bool = false;

    /// Whether its page covers only a part of the chat, like the small panel beside the message field, so that the person still has the newest
    /// words in front of them. While such a page lies uppermost over a chat, the computers go on hearing that the person looks at that chat,
    /// and send no alert for a reply in it. Any other page hides the chat.
    const LIES_OVER_THE_CHAT: bool = false;

    /// Whether it may [ask the public catalog](crate::Order::Fetch) in the web.
    const FETCHES: bool = false;

    /// What it [tells](crate::Order::Tells) the whole app. Each kind belongs to one feature.
    const TELLS: &'static [ToldKind] = &[];

    /// What the screen says when it opens the page, for example whose.
    type Open: Clone + Debug + Send + Sync + 'static;
    /// What the person does on the page.
    type Input: Clone + Debug + Send + Sync + 'static;
    /// The page, always whole. Long lists belong into an [`Arc`], so that a page costs nothing to copy.
    type Page: Clone + Debug + Send + Sync + 'static;

    /// A new one, for a new core. It keeps `random` if it needs numbers that never come twice.
    fn new(random: Random) -> Self
    where
        Self: Sized;

    /// Takes an event, and says what to do, in this order.
    ///
    /// `facts` are those of this moment. They can be newer than the last [`Event::Facts`], and are never older.
    fn hears(
        &mut self,
        event: Event<Self::Open, Self::Input>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<Self::Open, Self::Page>>;

    /// Whether a queued [`Change::Call`](crate::Change::Call) is still valid just before the core hands it to the driver.
    /// The number is the feature's own tap number. Returning false ends the tap without sending it.
    /// A [`Change::Known`](crate::Change::Known) follows its built-in rules and is not checked here.
    fn may_dispatch(&self, _number: crate::Number) -> bool {
        true
    }

    /// The last check at driver handoff. A feature with a one-use authorization can consume it
    /// here, not when it queues the change. A refusal still gets a terminal not-sent event.
    fn begin_dispatch(&mut self, number: crate::Number, _now: Now) -> Dispatch {
        if self.may_dispatch(number) {
            Dispatch::Paired
        } else {
            Dispatch::Refuse
        }
    }

    /// What waits for the person here, as rows of the bell. It's asked after every event. **Give the same [`Arc`] again as long as nothing has
    /// changed.** Then it costs nothing.
    fn waits(&self) -> Arc<[Waits<Self::Open>]> {
        Arc::default()
    }

    /// With what the page of an approval of this kind is opened, if this feature has the page for it. The core has read the card, and
    /// opens this page in the place of its own, whichever way has led there. **It hands nothing of the card over:** the page reads it again.
    fn of_a_card(kind: &str, computer: &ComputerKey, card: &str) -> Option<Self::Open>
    where
        Self: Sized,
    {
        let _ = (kind, computer, card);
        None
    }

    /// Whether a known artifact in an open list is a web page. Without a row the document reader uses its own stat.
    fn listed_artifact_is_page(&self, _computer: &ComputerKey, _id: &str) -> Option<bool> {
        None
    }

    /// The source, displayed words and computer of a message still on this page, for opening a local copy of a block.
    fn words_of_message(&self, _page: PageNumber, _message: &str) -> Option<MessageWords<'_>> {
        None
    }

    /// Display names already read for the model picker. The outbox needs no separate catalog read.
    fn outbox_model_names(&self) -> Option<&Arc<crate::causes::outbox::ModelNames>> {
        None
    }

    /// The moment on the steady clock at which it wants to hear [`Event::Wakes`]. It's asked after every event. A moment that has
    /// passed is due at once. After the event it has to name a later one or none.
    fn wake_at(&self) -> Option<Millis>;
}
