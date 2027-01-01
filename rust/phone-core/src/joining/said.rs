//! What goes between the screens and the part that signs in, pairs, removes and signs out.

use std::fmt;

use phone_join::{Event, OfferId, RandomBytes, Secret, SignInWith};
use phone_notes::{Count, Document};
use phone_store::Field;
use phone_views::{ComputerKey, FonsoId, QuestionId, RoomId};
use serde::{Deserialize, Serialize};

/// What the person does while they sign in or pair. The meaning of each stands at the event of the same name in
/// [`phone_join::Event`].
///
/// One for a step that has just ended does nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(
    missing_docs,
    reason = "each stands in phone_join::Event under the same name"
)]
pub enum OnJoining {
    SignIn(SignInWith),
    SecondAccount(RandomBytes),
    EnterCode(Secret),
    SendAgain,
    TryAgain,
    StopWaiting,
    Scanned(Secret),
    PairItToo,
    Accepted(bool),
    /// Pair with this computer by comparing a code on another one. Its name is the one of the account's list.
    Confirm(ComputerKey),
    Compared {
        code: String,
        same: bool,
    },
    Stop,
    LookAgain(ComputerKey),
    Rename(String),
    AcceptOffer {
        offer: OfferId,
        computers: Vec<ComputerKey>,
    },
    CloseOffer(OfferId),
    Close,
    /// The browser has opened the app's return address. **Keep this command until it has its reply, also across an end of the
    /// app:** nothing else brings the person's sign-in back. It's the only one that waits even while nothing can be opened.
    Returned(Secret),
}

impl OnJoining {
    /// `name_of` says what the account's list calls a computer that isn't paired.
    pub(crate) fn event(self, name_of: impl Fn(&ComputerKey) -> Option<String>) -> Event {
        match self {
            Self::Confirm(computer) => Event::Confirm {
                name: name_of(&computer),
                computer,
            },
            Self::Compared { code, same } => Event::Compared { code, same },
            Self::Stop => Event::Stop,
            Self::LookAgain(computer) => Event::LookAgain(computer),
            Self::Rename(name) => Event::Rename(name),
            Self::AcceptOffer { offer, computers } => Event::AcceptOffer { offer, computers },
            Self::CloseOffer(offer) => Event::CloseOffer(offer),
            Self::SignIn(with) => Event::SignIn(with),
            Self::SecondAccount(random) => Event::SecondAccount(random),
            Self::EnterCode(code) => Event::EnterCode(code),
            Self::SendAgain => Event::SendAgain,
            Self::TryAgain => Event::TryAgain,
            Self::StopWaiting => Event::StopWaiting,
            Self::Scanned(text) => Event::Scanned(text),
            Self::PairItToo => Event::PairItToo,
            Self::Accepted(yes) => Event::Accepted(yes),
            Self::Close => Event::Close,
            Self::Returned(address) => Event::Returned(address),
        }
    }
}

/// The steps of signing out and of removing one computer. [`LeavingFacts`] is the page for both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnLeaving {
    /// The person wants to. The page says what would be lost.
    Ask,
    /// Remove one computer after reading the losses, or refresh a failed phone review without removing anything.
    Yes,
    /// Sign out although the phone may stay on the account's list. It counts only after [`LeavingStep::Refused`] or
    /// [`LeavingStep::NotConfirmed`], with the offer from [`LeavingFacts::anyway`].
    Anyway(u64),
    /// "Keep it". Nothing has changed.
    Keep,
}

/// The page that stands before something is thrown away. While it's there, Kotlin shows it before every other one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeavingFacts {
    /// What goes.
    pub what: Leaves,
    /// What the person has written or sent and what would be lost with it.
    pub lost: WouldBeLost,
    /// How far it is.
    pub step: LeavingStep,
    /// The one-use local sign-out action for the losses shown here, when offered.
    pub anyway: Option<u64>,
}

/// What goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leaves {
    /// The phone leaves its account.
    Phone,
    /// This computer is removed from the phone.
    Computer(ComputerKey),
}

/// How far it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeavingStep {
    /// The person decides whether to remove a computer.
    Asks,
    /// The phone is reading the losses or preparing a removal that has not been authorized yet.
    Checking,
    /// Both the phone's losses and the service's review are ready for a numbered press.
    Reviewed {
        /// The only number that can confirm this review.
        review: u64,
        /// The service says removing this phone would leave no device that can approve a new one.
        warned: bool,
    },
    /// It's being done. It can't be stopped, and nothing new goes out.
    UnderWay,
    /// The account's service has said no, or the phone couldn't sign. The word is for the details and no text for a person.
    /// Nothing has changed.
    Refused(String),
    /// Nobody knows whether the phone is off the account's list: there was no connection, no answer, or the service doesn't know
    /// such a phone.
    NotConfirmed,
}

/// What would be lost. Each list is in the order in which it was written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WouldBeLost {
    /// Posts that haven't arrived.
    pub posts: Vec<LostPost>,
    /// Messages to Fonsos that haven't arrived.
    pub messages: Vec<LostMessage>,
    /// Things that were sent to a computer and of which nobody knows yet whether they were done.
    pub changes: Vec<LostChange>,
    /// Approvals on their way whose vault hasn't answered yet, or whose card hasn't heard it: "2 approvals are still on their
    /// way". Whether they count is decided at the computers, and this phone won't hear it any more.
    pub approvals: usize,
    /// Answers to questions that are half written.
    pub answers: Vec<LostAnswer>,
    /// Words in a field that weren't sent.
    pub drafts: Vec<LostDraft>,
    /// Notes on documents that weren't sent, or of which nobody knows yet whether they have arrived.
    pub notes: Vec<LostNotes>,
    /// So many voice messages that aren't text yet.
    pub recordings: usize,
}

impl WouldBeLost {
    /// Whether there's something in it that the other one doesn't name. Two that look the same on the page, such as the same words
    /// posted twice, are still two. A post or message that has gone out since is no more than before. One of which the page has
    /// said that it may have arrived, and that surely hasn't, is more.
    pub(crate) fn has_more_than(&self, other: &Self) -> bool {
        fn more<T: PartialEq>(these: &[T], those: &[T]) -> bool {
            let count = |all: &[T], it: &T| all.iter().filter(|its| *its == it).count();
            these.iter().any(|it| count(these, it) > count(those, it))
        }
        /// All of them, and those that are surely lost. In both lists `may_have_arrived` is cleared, so that the same words are equal whether
        /// or not they have gone out.
        fn sorted<T: Clone>(all: &[T], unsure: fn(&mut T) -> &mut bool) -> [Vec<T>; 2] {
            let mut sorted = [Vec::new(), Vec::new()];
            for it in all {
                let mut it = it.clone();
                if !std::mem::take(unsure(&mut it)) {
                    sorted[1].push(it.clone());
                }
                sorted[0].push(it);
            }
            sorted
        }
        fn more_words<T: Clone + PartialEq>(
            these: &[T],
            those: &[T],
            unsure: fn(&mut T) -> &mut bool,
        ) -> bool {
            let [these, those] = [these, those].map(|all| sorted(all, unsure));
            these
                .iter()
                .zip(&those)
                .any(|(these, those)| more(these, those))
        }
        more_words(&self.posts, &other.posts, |post| &mut post.may_have_arrived)
            || more_words(&self.messages, &other.messages, |message| {
                &mut message.may_have_arrived
            })
            || more(&self.changes, &other.changes)
            || self.approvals > other.approvals
            || more(&self.answers, &other.answers)
            || more(&self.drafts, &other.drafts)
            || more(&self.notes, &other.notes)
            || self.recordings > other.recordings
    }
}

/// See [`WouldBeLost::posts`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostPost {
    /// The computer through which it goes.
    pub computer: ComputerKey,
    /// The room.
    pub room: RoomId,
    /// How it begins.
    pub words: Beginning,
    /// It has gone out, and nobody knows whether it has arrived. **Say of it only that it's still on its way,** and not that it's lost.
    pub may_have_arrived: bool,
}

/// See [`WouldBeLost::messages`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostMessage {
    /// The computer that has the Fonso. `None` when nobody knows where it is.
    pub computer: Option<ComputerKey>,
    /// The Fonso.
    pub fonso: FonsoId,
    /// How it begins. Empty when it has only files.
    pub words: Beginning,
    /// How many files go with it.
    pub files: usize,
    /// As in [`LostPost`].
    pub may_have_arrived: bool,
}

/// See [`WouldBeLost::changes`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostChange {
    /// The computer it went to. `None` if it isn't paired any more.
    pub computer: Option<ComputerKey>,
    /// What it does.
    pub kind: phone_changes::Kind,
}

/// See [`WouldBeLost::answers`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostAnswer {
    /// The computer that asks.
    pub computer: ComputerKey,
    /// The question.
    pub question: QuestionId,
}

/// See [`WouldBeLost::drafts`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostDraft {
    /// The computer where the Fonso or the room is.
    pub computer: ComputerKey,
    /// The field.
    pub field: Field,
    /// How it begins. Empty when it has only files.
    pub words: Beginning,
    /// How many files are attached to it.
    pub files: usize,
}

/// See [`WouldBeLost::notes`]. One for each document: "3 notes to Juniper aren't sent".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostNotes {
    /// The computer that would get them.
    pub computer: ComputerKey,
    /// The document. `None` if another version of the app has written its name.
    pub document: Option<Document>,
    /// The Fonso that would get them, if it's known.
    pub fonso: Option<FonsoId>,
    /// So much isn't sent.
    pub drafts: Count,
    /// So much is on its way.
    pub on_their_way: Count,
}

/// How something begins that the person has written, enough to recognize it: 80 characters at most. It's for the page alone
/// and never for a record.
#[derive(Clone, PartialEq, Eq)]
pub struct Beginning(pub String);

impl Beginning {
    pub(crate) fn of(text: &str) -> Self {
        Self(text.trim_start().chars().take(80).collect())
    }
}

/// Without the words.
impl fmt::Debug for Beginning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Beginning(..)")
    }
}

/// Why the phone belongs to no account since the last time, and how much was still open then. It stands on the sign-in page until
/// the person has read it, see [`Kind::ForgetLost`](crate::Kind::ForgetLost).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedOut {
    /// Why.
    pub why: WhySignedOut,
    /// Posts in rooms **and messages to Fonsos** that surely hadn't arrived, both counted together.
    pub posts: u32,
    /// Things of which nobody knows whether they were done. Approvals that were on their way are among them, and posts and messages that
    /// had gone out without an answer. **Never say that these are lost.**
    pub changes: u32,
    /// Half-written answers.
    pub answers: u32,
    /// Words in fields.
    pub drafts: u32,
    /// Notes on documents.
    #[serde(default)]
    pub notes: u32,
    /// Voice messages that weren't text yet.
    #[serde(default)]
    pub recordings: u32,
}

/// Why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhySignedOut {
    /// The person has signed out on this phone, and the account has taken it off its list.
    ByThePerson,
    /// The person has signed out, and the phone may still be on the account's list. They can remove it there on another
    /// device.
    StillListed,
    /// The phone was removed from the account, on another device.
    DeviceRemoved,
    /// The account was deleted.
    AccountDeleted,
}

impl SignedOut {
    /// The note that the new `sent.db` keeps. It has a reason and numbers and nothing else, because nothing is sealed there.
    pub(crate) fn note(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub(crate) fn read(note: &str) -> Option<Self> {
        serde_json::from_str(note).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The note of an earlier version of the app is read by the next one, or nobody would hear what was lost.
    #[test]
    fn an_older_note_can_be_read() {
        let old = r#"{"why":"device_removed","posts":2,"changes":1,"answers":1,"drafts":0}"#;
        let note = SignedOut::read(old).expect("it's one of ours");
        assert_eq!((note.why, note.posts), (WhySignedOut::DeviceRemoved, 2));
        assert_eq!((note.notes, note.recordings), (0, 0));
        assert_eq!(SignedOut::read(&note.note()), Some(note));
    }

    /// While the page asks, the phone goes on sending.
    #[test]
    fn only_what_is_surely_lost_since_then_asks_once_more() {
        let post = |may_have_arrived| LostPost {
            computer: "studio".into(),
            room: "rm_1".into(),
            words: Beginning("Hello".into()),
            may_have_arrived,
        };
        let with = |posts: &[bool]| WouldBeLost {
            posts: posts.iter().map(|unsure| post(*unsure)).collect(),
            ..WouldBeLost::default()
        };
        for (now, before, asks) in [
            (&[true][..], &[false][..], false),
            (&[false], &[true], true),
            (&[false, true], &[true, false], false),
            (&[true, true], &[true], true),
            (&[], &[true], false),
        ] {
            assert_eq!(
                with(now).has_more_than(&with(before)),
                asks,
                "{now:?}, {before:?}"
            );
        }
    }
}
