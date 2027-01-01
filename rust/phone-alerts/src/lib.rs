//! Turns a sealed alert into what the person sees, while the rest of the app isn't running.
//!
//! An alert arrives when the app is dead. Android starts a process for it, gives it a few seconds, and may end it right
//! after. So nothing here needs the core of the app, a connection or a page. What it needs lies in a small file of its
//! own, [`alerts.db`](AlertStore).
//!
//! # One alert
//!
//! 1. [`Alerts::key`] gives the wrapped key. Let Android open it. In a process that lives on, keep the [`OpenKey`] beside
//!    the wrapped one, and unwrap again only when the wrapped one has changed.
//! 2. [`Alerts::alert`] says what to do. Without a key, or when anything else goes wrong, it shows a fixed text.
//! 3. Do it.
//! 4. **Only then** [`Alerts::done`] with the receipt. The other way round, a process that ends in between would have
//!    remembered an alert that nobody has seen, and when the message comes again, nothing would show.
//!
//! A tap brings the ticket back; [`Alerts::tap`] says what it opens, once.
//!
//! One [`Alerts`] is for the whole process, and calls for messages come one after the other. The functions wait for the
//! storage, and for up to two seconds for an old process that still has the file. This crate has no thread, no clock and
//! no network. Moments come from the caller, see [`Now`].
//!
//! # An alert of the app's own
//!
//! When a message to a Fonso has stopped for good, no computer says so: the message has never reached one. [`Alerts::unsent`] makes that
//! alert. It's shown, remembered and tapped like every other one, so it survives the end of the process and comes once.
//!
//! # What the core does for it
//!
//! At each start [`Alerts::has_phone_keys`] and, if it says no, [`Alerts::put_phone_keys`], and in each new session with a computer [`Alerts::put_sender_keys`]. The
//! file can be lost at any time; these two make it whole again. What a computer has made of the acknowledgement goes to
//! [`Alerts::phone_key_was_taken`] and [`Alerts::secrets_were_taken`], and [`Alerts::let_old_keys_go`] looks which earlier keys of the phone nobody needs any more.
//! [`Alerts::forget_computer`] is for unpairing, and
//! [`Alerts::delete_everything`] for signing out and for whenever `sent.db` is a new file. [`Alerts::is_over`] finds the
//! notifications about things that were settled elsewhere, [`Alerts::of_seen_notices`] those about notices that don't wait any more,
//! and [`Alerts::of_read_rooms`] those about posts that the person has read on this phone.

mod clean;
mod inside;
mod markdown;
mod message;
mod open;
mod over;
mod own;
mod rules;
mod target;
mod words;

use std::collections::VecDeque;
use std::fmt;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use cortexkit_push_seal::{PresharedSecret, sender_key_id};
use phone_merge::{ApprovalKey, ComputerKey, FonsoId, Millis};
use phone_store::{AlertStore, Handled, KnownSecret, NamedKeys, NewSecret};

pub use message::Message;
pub use over::{List, RoomRead, SeenNotices, Waiting};
pub use own::Unsent;
pub use phone_store::{Error, OpenKey, PhoneKey, Zeroizing};
pub use target::{Target, Ticket};

/// The alerts of this phone. There is one for the whole process.
pub struct Alerts {
    store: AlertStore,
    kept: Mutex<Kept>,
}

/// The number that was given last, and the receipts that wait for their action.
#[derive(Default)]
struct Kept(u64, VecDeque<(u64, Receipt)>);

/// So many receipts wait at most. Alerts come one after the other, so usually it's one. Of an alert whose receipt is gone, the same
/// message would show once more.
const MOST_KEPT: usize = 256;

/// The time on two clocks, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that never jumps, goes on while the phone sleeps, and begins anew with each start of the phone. On Android
    /// that is `CLOCK_BOOTTIME`. What is compared or counted on the phone itself goes by it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds, for what a computer or the push service has dated.
    pub real: Millis,
}

/// A notification that has to go.
#[derive(Clone, PartialEq, Eq)]
pub struct Gone {
    /// Its tag.
    pub tag: String,
    /// The ticket that it carries. When the notification with this tag carries another one or none, a new alert has taken
    /// its place meanwhile, and that one stays.
    pub ticket: Ticket,
}

/// What to do with a message, and what to give back afterwards.
#[derive(Debug)]
pub struct Answer {
    /// What to do.
    pub action: Action,
    /// For [`Alerts::done`], whatever the action is.
    pub receipt: Receipt,
    /// What a core that runs in this process has to hear, whatever the action is.
    pub tells: Option<Tells>,
}

/// Something that has come and concerns what the core has open.
#[derive(Clone, PartialEq, Eq)]
pub enum Tells {
    /// An alert of the account itself.
    Account,
    /// An alert about answers in the review with this id.
    Review(String),
    /// An alert that another device has added a computer.
    Additions,
}

/// What to do with a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Show this notification. One that is there with the same tag is replaced without another sound.
    Show(Box<Show>),
    /// Take a notification away.
    Remove {
        /// Its tag.
        tag: String,
    },
    /// Do nothing. The reason is for the app's own record.
    Nothing(Why),
}

/// A notification.
#[derive(Clone, PartialEq, Eq)]
pub struct Show {
    /// The name of the notification. A later one with the same name takes its place.
    pub tag: String,
    /// Which of the groups it belongs to.
    pub group: Group,
    /// The title.
    pub title: AlertText,
    /// The text. It can have several lines.
    pub text: AlertText,
    /// The text for a locked screen on which the person hides content. The title is "Alfonso" there.
    pub public_text: AlertText,
    /// The Fonso whose picture it gets. It's a text from a computer, so never make the path of a file from it as it is.
    pub fonso: Option<FonsoId>,
    /// The file with the finished picture of that Fonso, by its name in the folder of the pictures. It can be gone or broken by now.
    pub face: Option<String>,
    /// What the notification carries for a tap. Without one, a tap opens the app where it was.
    pub ticket: Option<Ticket>,
    /// What it's about, and so what a tap with its ticket opens. It's for whoever has to know whether the person has just that on the
    /// screen. **It never goes into the notification,** see [`Ticket`].
    pub target: Option<Target>,
    /// How many milliseconds Android leaves it on the screen, independent of the phone's date.
    pub timeout: Option<Millis>,
    /// It stands there without a sound and without lighting up the screen.
    pub quiet: bool,
    /// Set when this is a fixed text because the message couldn't be used. For the app's own record.
    pub not_opened: Option<NotOpened>,
}

/// An alert can carry somebody's own words, a service's read phrases, or a sentence that Android writes.
#[derive(Clone, PartialEq, Eq)]
pub enum AlertText {
    /// A sentence supplied by the app's resources.
    Fixed(Fixed),
    /// A question, message or excerpt kept in the words of its author.
    Written {
        /// The words with nothing added.
        text: String,
    },
    /// Phrases read in the app's language, with the original where a phrase did not replace it.
    Read {
        /// The rendered service phrases.
        text: card_words::filed::NoticeText,
        /// The title to use if the reader did not replace it.
        written_title: String,
        /// The body to use if the reader did not replace it.
        written_body: Option<String>,
    },
}

/// The values that can go into a notification's fixed sentence. Android supplies the sentence and its grammar.
#[derive(Clone, PartialEq, Eq)]
pub enum Fixed {
    /// The app's name, used as the default alert title.
    App,
    /// The account has a security action to review.
    Security,
    /// A computer was added to the account.
    ComputerAdded,
    /// A question or approval needs the person to decide.
    Decision,
    /// A question has changed.
    Update,
    /// The person was mentioned in a room.
    Mention,
    /// A new notice, without identifying its sender or content.
    Notice,
    /// New notices, without identifying their senders or content.
    Notices,
    /// The computer is waiting for a confirmation.
    Confirmation,
    /// Something from a later version that this app does not know.
    Something,
    /// Who mentioned the person and in which room.
    InRoom {
        /// The Fonso's name.
        name: String,
        /// The room's name.
        room: String,
    },
    /// How many questions a form has in its first or a later round.
    AForm {
        /// The title the author wrote.
        title: String,
        /// The number of questions in this round.
        questions: u64,
        /// The person has seen an earlier round.
        is_later: bool,
    },
    /// An update, with the question that it is about.
    OnQuestion {
        /// The original question.
        question: String,
        /// A short passage of the update.
        excerpt: String,
    },
    /// The repository approval, without the repository's details.
    Repository {
        /// The Fonso that needs it, if known.
        name: Option<String>,
    },
    /// The settings approval, without the settings being changed.
    Settings,
    /// Who wants their command to run outside its sandbox, never the command itself.
    EscapeBy {
        /// Who asks, with no command details.
        asker: Asker,
    },
    /// A kind of approval that may show a second line about the request.
    Approve {
        /// The kind of request.
        kind: ApprovalKind,
        /// The optional subject on its own line.
        subject: Option<String>,
    },
    /// A reply about one or more review notes on a file.
    Replied {
        /// The file the notes are on.
        file: String,
        /// The number of notes replied to.
        notes: u64,
    },
    /// The count and first two known senders of notices.
    NoticesFrom {
        /// How many notices there are.
        count: u64,
        /// The first two senders, when known.
        names: Vec<String>,
        /// There are more senders than the two named.
        has_more: bool,
    },
    /// A message to a Fonso that could not be sent.
    UnsentTo {
        /// The intended recipient, if named.
        name: Option<String>,
    },
}

/// Types of approval whose alert can include the request's subject.
#[derive(Clone, PartialEq, Eq)]
pub enum ApprovalKind {
    /// Use a secret.
    Secret,
    /// Install an automation.
    Automation,
    /// Open a view.
    View,
    /// Give consent on this phone.
    OnThisPhone,
    /// The phone does not know the kind.
    Other,
}

/// Who wants a command to run outside its sandbox.
#[derive(Clone, PartialEq, Eq)]
pub enum Asker {
    /// A worker, sometimes with its Fonso's name.
    Worker {
        /// The Fonso whose worker asks.
        of: Option<String>,
    },
    /// A Fonso acting directly.
    Fonso {
        /// The Fonso that asks.
        name: Option<String>,
    },
}

impl From<Fixed> for AlertText {
    fn from(text: Fixed) -> Self {
        Self::Fixed(text)
    }
}

impl AlertText {
    fn written(text: String) -> Self {
        Self::Written { text }
    }
}

impl fmt::Debug for AlertText {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("AlertText(..)")
    }
}

/// The groups of notifications, which the person can switch off one by one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Questions and forms.
    Asks,
    /// Approvals, confirmations and what concerns the account.
    Approvals,
    /// Everything that only tells something.
    Notices,
}

/// Why nothing happens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The message has another version than this app knows.
    OtherVersion,
    /// A withdrawal that couldn't be used.
    NotOpened(NotOpened),
    /// The message couldn't be used, or is of the push service itself, and a notification with its id is there already.
    IsThere(Option<NotOpened>),
    /// A kind that this version of the app doesn't know, sent as one that shows nothing or under an id that is there
    /// already.
    UnknownKind,
    /// Something newer about the same thing has been here, or the same message.
    NotNewer,
    /// The person has already read the post that mentions them.
    AlreadyRead,
    /// There's nothing to take away. The receipt remembers that it's gone, for an alert that is still on its way.
    NothingThere,
    /// The notification with this id is about something else.
    OfAnother,
    /// The confirmation has ended.
    Ended,
    /// The person has this approval on the screen.
    InFront,
}

/// Why a message couldn't be used. None of them has anything in it from the message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotOpened {
    /// There's nothing sealed in it, or something that is no envelope.
    NoEnvelope,
    /// The envelope is of a version that proves no sender, or of one that this app doesn't know.
    OtherEnvelope,
    /// The phone's keys aren't there, or can't be opened with this key.
    NoKey,
    /// The file couldn't be read.
    File(Error),
    /// No paired computer has the key that it names.
    UnknownSender,
    /// The key ID belonged to a computer that was removed.
    RemovedSender,
    /// It's sealed with a secret that this phone doesn't have. The computer hears of that with the next acknowledgement, and seals
    /// without one until the two have met again.
    NoSecret,
    /// It was changed on the way, sealed for another phone, or by somebody who only says that he has the key.
    Broken,
    /// What was sealed isn't a JSON object.
    NoText,
    /// The text names another computer than the one whose key fits.
    OtherComputer,
    /// The text doesn't say what kind it is.
    NoKind,
    /// The text names nothing, more than one thing, or one that doesn't fit to its kind.
    NotOneThing,
    /// The text is about something else than the message says.
    OtherId,
    /// The text doesn't say when it happened, or until when it's good.
    NoTime,
}

/// What has to be remembered once the action was done.
#[must_use = "give it to `Alerts::done` after the action"]
pub struct Receipt {
    handled: Option<Handled>,
    /// The messages of the app's own alert beside the first one, each like a small alert that had no notification.
    more: Vec<Handled>,
}

impl From<Option<Handled>> for Receipt {
    fn from(handled: Option<Handled>) -> Self {
        Self {
            handled,
            more: Vec::new(),
        }
    }
}

/// A key that a computer signs its alerts with, as its answer to `push.sender_keys` has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SenderKey<'a> {
    /// `keyId`, 16 hex digits.
    pub id: &'a str,
    /// `publicKey`, 64 hex digits.
    pub public_key: &'a str,
}

/// An answer to `push.sender_keys`.
#[derive(Clone, Copy, Debug)]
pub struct SenderKeys<'a> {
    /// The computer that has answered.
    pub computer: &'a ComputerKey,
    /// The number of the pairing **in which it was asked,** and not of the one that is there when the answer comes. A
    /// later pairing with the same computer has a higher number. `phone-store` gives them out with `SavedComputer::pairing`.
    pub pairing: i64,
    /// What the computer calls itself, if that is known. `None` leaves what the file has.
    pub machine: Option<&'a str>,
    /// All its keys, whatever their state is.
    pub keys: &'a [SenderKey<'a>],
    /// Whether an acknowledgement for it may name the phone's own key: its `ack_members` have `sealKey`.
    pub takes_seal_key: bool,
    /// Now, on the clock of [`Now::steady`].
    pub steady: Millis,
}

/// What a computer may be told that this phone has. All of it stood in the file a moment ago.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acknowledgement {
    /// The ids of the computer's keys. There is one at least.
    pub ids: Vec<String>,
    /// The public half of the phone's newest key, in 64 small hex digits. `None` for a computer that doesn't take it from the
    /// phone.
    pub seal_key: Option<String>,
    /// The secrets with which this phone can open an alert just now: the id of a key among `ids`, and that of its secret. Empty for a
    /// computer that doesn't seal with any.
    pub secret_ids: Vec<(String, String)>,
}

/// A secret that a computer has named, for the key with this id. It has no `Debug`.
pub struct SenderSecret {
    /// 16 hex digits.
    pub key_id: String,
    /// The secret.
    pub secret: Zeroizing<[u8; 32]>,
}

/// Why the keys of a computer weren't taken. Those that were there stay, and nothing is to be acknowledged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeysRefused {
    /// There are none in the answer. No computer means that: without a key it could seal nothing.
    NoKeys,
    /// One of them isn't a key, or its id is that of another one.
    NotAKey,
    /// The computer isn't paired any more, or was paired again since it was asked.
    OldPairing,
    /// The file couldn't be written or read. What was written may be there all the same.
    File(Error),
}

/// The id under which it's told that Google has thrown alerts away. No computer sends one like it.
const DROPPED: &str = "dropped by Google";

impl Alerts {
    /// Says where `alerts.db` is, and touches nothing yet. The folder is its own: the one with `sent.db` has another lock.
    pub fn new(folder: &Path, app_version: &str) -> Self {
        Self {
            store: AlertStore::new(folder, app_version),
            kept: Mutex::default(),
        }
    }

    /// The key for the phone's keys, as Android has wrapped it. `None` when the core has to put the keys in first. In both
    /// cases, and after an error as well, go on with [`alert`](Self::alert).
    pub fn key(&self) -> Result<Option<Vec<u8>>, Error> {
        self.store.wrapped_key()
    }

    /// Says what to do with a message. `on_screen` has the tags of the notifications that are there.
    pub fn alert<T: AsRef<str>>(
        &self,
        message: &Message,
        key: Option<&OpenKey>,
        on_screen: &[T],
        now: Now,
    ) -> Answer {
        self.alert_beside(message, key, on_screen, None, now)
    }

    /// The same while the app runs. `in_front` is the approval on whose page the person is: the app's core, `phone-core`, says it
    /// with `Cores::card_in_front`. An alert about that one would only tell them what they see, so it doesn't show.
    pub fn alert_beside<T: AsRef<str>>(
        &self,
        message: &Message,
        key: Option<&OpenKey>,
        on_screen: &[T],
        in_front: Option<&ApprovalKey>,
        now: Now,
    ) -> Answer {
        self.alert_beside_in(message, key, on_screen, in_front, now, "en")
    }

    /// The app's resources choose the language, even when only the notification service is running.
    pub fn alert_beside_in<T: AsRef<str>>(
        &self,
        message: &Message,
        key: Option<&OpenKey>,
        on_screen: &[T],
        in_front: Option<&ApprovalKey>,
        now: Now,
        language: &str,
    ) -> Answer {
        rules::decide(&rules::Case {
            store: &self.store,
            message,
            key,
            is_there: on_screen.iter().any(|tag| tag.as_ref() == message.tag()),
            has_tag: &|name| on_screen.iter().any(|tag| tag.as_ref() == name),
            in_front,
            now,
            language: phone_causes::app_language(language),
        })
    }

    /// Remembers what was done. Call it after the notification is on the screen or gone.
    ///
    /// After an error, for example on a full phone, there's nothing to do. At worst the same alert shows once more.
    pub fn done(&self, receipt: Receipt) -> Result<(), Error> {
        let Receipt { handled, more } = &receipt;
        (handled.iter().chain(more)).try_for_each(|handled| self.store.remember(handled))
    }

    /// Keeps a receipt as long as somebody else does the action, who can only carry a number. It's for [`done_with`](Self::done_with).
    ///
    /// It isn't on the storage: when the process ends before the action is done, the same alert has to show again.
    pub fn keep(&self, receipt: Receipt) -> u64 {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.0 += 1;
        let number = kept.0;
        kept.1.push_back((number, receipt));
        if kept.1.len() > MOST_KEPT {
            kept.1.pop_front();
        }
        number
    }

    /// The action of the receipt with this number is done. A number that nobody knows changes nothing.
    pub fn done_with(&self, number: u64) -> Result<(), Error> {
        let receipt = {
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            let place = kept.1.iter().position(|(its, _)| *its == number);
            place.and_then(|place| kept.1.remove(place))
        };
        receipt.map_or(Ok(()), |(_, receipt)| self.done(receipt))
    }

    /// Google has thrown away the alerts that waited for this phone, because there were too many. The person hears that there are
    /// new notices, and [`tap`](Self::tap) leads to the bell, the page that lists everything that waits.
    pub fn were_dropped<T: AsRef<str>>(&self, on_screen: &[T], now: Now) -> Answer {
        // The same as a summary of notices that can't be opened: the text and the target are right, and nothing else is known.
        let message = Message::new([("v", "1"), ("kind", "notice_summary"), ("id", DROPPED)]);
        self.alert(&message, None, on_screen, now)
    }

    /// The fixed text for a message, without a look into the file: for whoever has failed to get an answer from
    /// [`alert`](Self::alert). A tap opens the app where it was.
    pub fn fixed(message: &Message) -> Show {
        rules::fixed(message)
    }

    /// The alert for messages to one Fonso that have stopped for good, if there's one among them that it hasn't told of yet. There's one
    /// notification for each chat, however many messages have stopped there.
    ///
    /// To be asked whenever a message has stopped, and at each start for all that are still there: the app can have ended before the
    /// alert was shown.
    pub fn unsent(&self, unsent: &Unsent<'_>, now: Now) -> Result<Option<Answer>, Error> {
        own::unsent(&self.store, unsent, now)
    }

    /// The person has the chat of these messages in front, so they see by themselves that the messages have stopped.
    pub fn unsent_were_seen(&self, messages: &[(String, Millis)], now: Now) -> Result<(), Error> {
        own::were_seen(&self.store, messages, now)
    }

    /// The notifications of [`unsent`](Self::unsent) that are over, because the chat isn't among `still`: nothing that has stopped is left
    /// there, or the person has it in front. Some may have left the screen long ago.
    ///
    /// Nothing in the file changes. After an error, all of them stay.
    pub fn of_unsent(&self, still: &[FonsoId]) -> Result<Vec<Gone>, Error> {
        over::of_unsent(&self.store, still)
    }

    /// Notes which file has the picture of a Fonso, and which files are gone. **Write the picture first, and say it here after that.**
    pub fn put_faces(&self, faces: &[(FonsoId, String)], gone: &[String]) -> Result<(), Error> {
        self.store.put_faces(faces, gone)
    }

    /// Gives what a tap opens. The ticket stays until [`was_opened`](Self::was_opened) so a tap can survive the end of the app.
    /// `None` for a ticket that is unknown, was used, or can't be looked up: then the app opens where it was.
    pub fn tap(&self, ticket: &str) -> Option<Target> {
        let ticket = Ticket::from_hex(ticket)?;
        Target::from_text(&self.store.ticket_target(ticket.0).ok()??)
    }

    /// The page is open or no longer wanted, so an old intent must not open it again.
    pub fn was_opened(&self, ticket: &str) -> Result<(), Error> {
        let Some(ticket) = Ticket::from_hex(ticket) else {
            return Ok(());
        };
        self.store.was_opened(ticket.0)
    }

    /// Makes a key for a file that has none. Let Android wrap it, and give both to
    /// [`put_phone_keys`](Self::put_phone_keys).
    pub fn new_key() -> Result<OpenKey, Error> {
        AlertStore::new_key()
    }

    /// Puts copies of the phone's private keys for alerts in, all that are good now, the newest first, in place of the old ones.
    /// `wrapped` is `key` as Android has wrapped it. When everything is there already, it writes nothing.
    ///
    /// The first one is what the computers hear of from now on. So it has to be the one that the account's service has.
    ///
    /// **Go on with the file's own key as long as Android opens it.** With another one, the secrets of all computers are lost, and alerts
    /// that are on their way are sealed with them.
    pub fn put_phone_keys(
        &self,
        key: &OpenKey,
        wrapped: &[u8],
        keys: &[PhoneKey],
    ) -> Result<(), Error> {
        self.store.put_phone_keys(key, wrapped, keys)
    }

    /// Whether exactly the phone's keys with these public halves are in, with the first one as the newest. Android isn't needed for it, so it can be
    /// asked at each start. When they aren't, [`put_phone_keys`](Self::put_phone_keys) is due.
    pub fn has_phone_keys(&self, public: &[String]) -> Result<bool, Error> {
        self.store.has_phone_keys(public)
    }

    /// Takes the keys that a computer has named in its answer to `push.sender_keys`. After a refusal of that call, don't come
    /// here: the old ones stay.
    ///
    /// What comes back is what the computer may hear now, see [`acknowledgement`](Self::acknowledgement), without a secret. After an
    /// error it hears nothing.
    ///
    /// A key that the computer doesn't name any more still opens alerts for seven days at least, because some may be on their
    /// way. It isn't among those that come back.
    pub fn put_sender_keys(
        &self,
        answer: &SenderKeys<'_>,
    ) -> Result<Option<Acknowledgement>, KeysRefused> {
        self.put_sender_keys_with_name(answer, None)
    }

    /// The new keys and the name belong to the same pairing.
    pub fn put_sender_keys_with_name(
        &self,
        answer: &SenderKeys<'_>,
        name: Option<&str>,
    ) -> Result<Option<Acknowledgement>, KeysRefused> {
        if answer.keys.is_empty() {
            return Err(KeysRefused::NoKeys);
        }
        let keys = (answer.keys.iter())
            .map(|key| {
                let id: [u8; 8] = target::from_hex(key.id)?;
                let public_key: [u8; 32] = target::from_hex(key.public_key)?;
                (sender_key_id(&public_key) == id).then_some((id, public_key))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(KeysRefused::NotAKey)?;
        let named = NamedKeys {
            computer: answer.computer,
            pairing: answer.pairing,
            machine: answer.machine.filter(|machine| !machine.is_empty()),
            keys: &keys,
            lists_seal_key: answer.takes_seal_key,
            steady: answer.steady,
        };
        let name = name.and_then(|name| clean::line(&clean::words(name), clean::NAME));
        if !(self
            .store
            .put_sender_keys_with_name(&named, name.as_deref()))
        .map_err(KeysRefused::File)?
        {
            return Err(KeysRefused::OldPairing);
        }
        (self.acknowledgement(answer.computer, answer.pairing, None)).map_err(KeysRefused::File)
    }

    /// The paired names can change even when the keys stay the same.
    pub fn rename_senders(
        &self,
        names: &[(ComputerKey, i64, Option<String>)],
    ) -> Result<(), Error> {
        let clean = names
            .iter()
            .map(|(key, pairing, name)| {
                let name = name
                    .as_deref()
                    .and_then(|name| clean::line(&clean::words(name), clean::NAME));
                (key.clone(), *pairing, name)
            })
            .collect::<Vec<_>>();
        self.store.rename_senders(&clean)
    }

    /// Takes the secrets that a computer has named in its answer to `push.secrets_read`, in the pairing with this number. After a refusal,
    /// or when the answer can't be read, don't come here: everything stays.
    ///
    /// `key` is the file's own key, and `wrapped` the same as Android has wrapped it: that of [`key`](Self::key). One for a key that the
    /// computer doesn't name in `push.sender_keys` is passed over, and a key without a secret keeps the one that it has. When a secret
    /// is another one than before, the earlier one goes on opening alerts until the computer surely doesn't seal with it any more, and
    /// seven days longer.
    pub fn put_secrets(
        &self,
        key: &OpenKey,
        wrapped: &[u8],
        computer: &ComputerKey,
        pairing: i64,
        secrets: &[SenderSecret],
    ) -> Result<(), Error> {
        let secrets: Vec<NewSecret<'_>> = (secrets.iter())
            .filter_map(|its| {
                Some(NewSecret {
                    key_id: target::from_hex(&its.key_id)?,
                    id: PresharedSecret::from_bytes(&its.secret).id(),
                    secret: &its.secret,
                })
            })
            .collect();
        self.store
            .put_secrets(key, wrapped, computer, pairing, &secrets)
    }

    /// Whether the file has a secret for one of the keys that this computer names. Then the file's key is needed for
    /// [`acknowledgement`](Self::acknowledgement).
    pub fn has_secrets(&self, computer: &ComputerKey, pairing: i64) -> Result<bool, Error> {
        self.store.has_secrets(computer, pairing)
    }

    /// What the phone has for this computer, read from the file: the keys that the computer has named last, and the phone's newest
    /// key if the computer takes it. Acknowledge exactly that. A computer that was told of a key that isn't there would seal its
    /// alerts for nobody, and no one would hear of it.
    ///
    /// `None` when there is nothing to acknowledge, or not yet: the file may still wait for the phone's own key. **Then a computer
    /// that takes it hears nothing at all.** Without that key in it, an acknowledgement would make the computer ask the account's
    /// service again.
    ///
    /// With `key`, which is the file's own, it also names every secret that opens with it at this moment. Give it for a computer that has
    /// `secretIds` in its `ack_members`, and for no other. One that opens no more isn't named, and the computer goes back to sealing without
    /// it.
    pub fn acknowledgement(
        &self,
        computer: &ComputerKey,
        pairing: i64,
        key: Option<&OpenKey>,
    ) -> Result<Option<Acknowledgement>, Error> {
        let kept = self.store.sender_keys(computer, pairing)?;
        if kept.is_empty() {
            return Ok(None);
        }
        let hex = |id: [u8; 8]| -> String { id.iter().map(|byte| format!("{byte:02x}")).collect() };
        let ids = kept.into_iter().map(|(id, _)| hex(id)).collect();
        let secrets = match key {
            Some(key) => self.store.named_secrets(key, computer, pairing)?,
            None => Vec::new(),
        };
        // The id is worked out once more from what was just opened. A computer that seals with another secret than this one would seal
        // for nobody.
        let is_it =
            |its: &KnownSecret| open::shared(&its.secret).is_some_and(|it| it.id() == its.id);
        let secret_ids = (secrets.iter().filter(|its| is_it(its)))
            .map(|its| (hex(its.key_id), hex(its.id)))
            .collect();
        if !self.store.lists_seal_key(computer, pairing)? {
            return Ok(Some(Acknowledgement {
                ids,
                seal_key: None,
                secret_ids,
            }));
        }
        let newest = self.store.newest_phone_key()?;
        // The computer refuses everything else, and with it the ids of its own keys.
        let newest = newest.filter(|key| {
            target::from_hex::<32>(key).is_some_and(|bytes| bytes.iter().any(|byte| *byte != 0))
        });
        Ok(newest.map(|key| Acknowledgement {
            ids,
            seal_key: Some(key),
            secret_ids,
        }))
    }

    /// A computer has said that it has taken an acknowledgement with this key of the phone. From now on it needs no earlier one.
    ///
    /// Only for an answer that surely says so. After any other one the computer may still have the earlier key.
    pub fn phone_key_was_taken(
        &self,
        computer: &ComputerKey,
        pairing: i64,
        seal_key: &str,
    ) -> Result<(), Error> {
        self.store.phone_key_was_taken(computer, pairing, seal_key)
    }

    /// The same for the secrets: the computer has said that it has taken an acknowledgement with exactly these ids of secrets, or with
    /// none. It seals with no other one from now on, and seven days later the earlier ones go. `steady` is now, on the clock of
    /// [`Now::steady`].
    pub fn secrets_were_taken(
        &self,
        computer: &ComputerKey,
        pairing: i64,
        secret_ids: &[(String, String)],
        steady: Millis,
    ) -> Result<(), Error> {
        let ids: Vec<[u8; 8]> = (secret_ids.iter())
            .filter_map(|(_, id)| target::from_hex(id))
            .collect();
        self.store
            .secrets_were_taken(computer, pairing, &ids, steady)
    }

    /// Lets the earlier keys of the phone go that nobody needs any more. That is so when each paired computer that takes the key from
    /// the phone has taken a newer one, and the account's service has one, and both for seven days: so long an alert can be on its
    /// way.
    ///
    /// `paired` are all computers that are paired, each with the number of its pairing. `delete` deletes these keys where the
    /// originals are. **That comes first.** When the app ends in between, or `delete` fails, the same keys are found again the next
    /// time.
    pub fn let_old_keys_go(
        &self,
        paired: &[(ComputerKey, i64)],
        steady: Millis,
        delete: impl FnOnce(&[String]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let over = self.store.phone_keys_over(paired, steady)?;
        if over.is_empty() {
            return Ok(());
        }
        delete(&over)?;
        self.store.forget_phone_keys(&over)
    }

    /// Says which notifications on the screen are about something that doesn't wait any more, because a computer's list
    /// doesn't have it. `on_screen` has the tags of those that are there.
    ///
    /// It's for the case that somebody has answered on another device and the message that takes the notification away got
    /// lost. Whatever isn't certain stays: a notification too many is a small harm, and a question that nobody sees is a
    /// large one. So a notification only goes when
    ///
    /// - this computer has sent it, and it's about something that this list has while it waits;
    /// - the list was right at a moment after the alert had arrived;
    /// - and the list doesn't have it: for an approval, neither this card nor this round of it.
    ///
    /// Nothing in the file changes. After an error, all of them stay.
    pub fn is_over<T: AsRef<str>>(
        &self,
        list: &List<'_>,
        on_screen: &[T],
    ) -> Result<Vec<Gone>, Error> {
        over::find(&self.store, list, on_screen)
    }

    /// The notifications about posts that the person has read on this phone, from whichever computer they came. Some of them may
    /// have left the screen long ago.
    ///
    /// To be asked when a room was read, and at each return for what was read before: Google can bring an alert late.
    ///
    /// Nothing in the file changes. After an error, all of them stay.
    pub fn of_read_rooms(&self, read: &[RoomRead]) -> Result<Vec<Gone>, Error> {
        over::of_read_rooms(&self.store, read)
    }

    /// The notifications about notices of this computer that don't wait for the person any more: somebody has read or put them away on
    /// another device, and the message that takes the notification away got lost. The one that sums up several notices of this computer goes,
    /// too, because the person has the list in front. Some of them may have left the screen long ago.
    ///
    /// Whatever isn't certain stays. So one only goes when it had arrived before the list was asked for, and
    ///
    /// - the list has the notice, and it doesn't wait there;
    /// - or the list doesn't have it, although it reaches back to the moment of the alert and a day further.
    ///
    /// Nothing in the file changes. After an error, all of them stay.
    pub fn of_seen_notices(&self, seen: &SeenNotices) -> Result<Vec<Gone>, Error> {
        over::of_seen_notices(&self.store, seen)
    }

    /// The notifications about this approval, in whichever round. To be asked when the person has come to its page by another way
    /// than a tap on them. Some of them may have left the screen long ago.
    ///
    /// Nothing in the file changes. After an error, all of them stay.
    pub fn of_the_approval(&self, approval: &ApprovalKey) -> Result<Vec<Gone>, Error> {
        over::of_the_approval(&self.store, approval)
    }

    /// Forgets the keys, the times and the tickets of a computer that isn't paired any more. What comes back has to be taken
    /// from the screen.
    ///
    /// `pairing` is the number of the pairing that is over. From then on nothing of it gets in any more, and when the
    /// computer was paired again meanwhile, nothing is forgotten.
    pub fn forget_computer(
        &self,
        computer: &ComputerKey,
        pairing: i64,
    ) -> Result<Vec<Gone>, Error> {
        let shown = self.store.forget(computer, pairing)?;
        let gone = shown.into_iter().map(|(tag, ticket)| Gone {
            tag,
            ticket: Ticket(ticket),
        });
        Ok(gone.collect())
    }

    /// Forgets every computer that isn't among these, as [`forget_computer`](Self::forget_computer) does. To be said at each start:
    /// the app may have ended between the end of a pairing and this file.
    ///
    /// `paired` has all computers that are paired, each with the number of its pairing. Use only a successfully read membership,
    /// never a list of reachable computers. When this file knows a higher number of one
    /// of them, it belongs to an earlier `sent.db`, and is deleted. See [`delete_everything`](Self::delete_everything) for why.
    pub fn forget_others(&self, paired: &[(ComputerKey, i64)]) -> Result<Vec<Gone>, Error> {
        let known = self.store.pairings()?;
        let now = |computer: &ComputerKey| {
            let mut paired = paired.iter();
            paired
                .find(|(its, _)| its == computer)
                .map(|(_, pairing)| *pairing)
        };
        if (known.iter())
            .any(|(computer, pairing, _)| now(computer).is_some_and(|it| it < *pairing))
        {
            self.delete_everything()?;
            return Ok(Vec::new());
        }
        self.store.clear_removed_senders(paired)?;
        let mut gone = Vec::new();
        for (computer, pairing, is_over) in known {
            if !is_over && now(&computer).is_none() {
                gone.extend(self.forget_computer(&computer, pairing)?);
            }
        }
        Ok(gone)
    }

    /// Which of the notifications with these tags belong to a computer that was forgotten. To be asked at each start and each return:
    /// the app may have ended before what [`forget_computer`](Self::forget_computer) has named was taken away.
    pub fn of_forgotten_computers<T: AsRef<str>>(
        &self,
        on_screen: &[T],
    ) -> Result<Vec<Gone>, Error> {
        let named = self.store.to_take_away()?.into_iter();
        let is_there = |tag: &str| on_screen.iter().any(|its| its.as_ref() == tag);
        let gone = named
            .filter(|(tag, _)| is_there(tag))
            .map(|(tag, ticket)| Gone {
                tag,
                ticket: Ticket(ticket),
            });
        Ok(gone.collect())
    }

    /// The notifications of the account itself that arrived before this moment on the clock of [`Now::steady`]. When the account was
    /// asked at that moment and nothing waits there, they are over. Some of them may have left the screen long ago.
    pub fn of_the_account(&self, before: Millis) -> Result<Vec<Gone>, Error> {
        self.shown_for(&Target::Account, before)
    }

    /// The same for the alerts that a computer was added, when the account's list was read at that moment and no addition waits.
    pub fn of_additions(&self, before: Millis) -> Result<Vec<Gone>, Error> {
        self.shown_for(&Target::Additions, before)
    }

    fn shown_for(&self, target: &Target, before: Millis) -> Result<Vec<Gone>, Error> {
        let shown = self.store.shown_for(&target.to_text())?;
        let old = shown
            .into_iter()
            .filter(|(_, _, arrived)| *arrived < before);
        let gone = old.map(|(tag, ticket, _)| Gone {
            tag,
            ticket: Ticket(ticket),
        });
        Ok(gone.collect())
    }

    /// Deletes the file. For signing out, after which all notifications go, too.
    ///
    /// **And whenever `sent.db` is a new file,** because it was damaged, for example. The pairings are numbered from 1 again
    /// then. This file remembers the higher numbers from before, and would take every answer for a late one, for good. Its
    /// copies of the phone's keys belong to the old `sent.db` as well.
    pub fn delete_everything(&self) -> Result<(), Error> {
        self.store.delete()
    }
}

impl fmt::Debug for Alerts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Alerts").finish_non_exhaustive()
    }
}

/// Leaves out the title, the text and the ids: a person's words don't belong into a log.
impl fmt::Debug for Show {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Show")
            .field("group", &self.group)
            .field("ticket", &self.ticket)
            .field("timeout", &self.timeout)
            .field("quiet", &self.quiet)
            .field("not_opened", &self.not_opened)
            .finish_non_exhaustive()
    }
}

/// Without the id.
impl fmt::Debug for Tells {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Account => "Account",
            Self::Review(_) => "Review(..)",
            Self::Additions => "Additions",
        })
    }
}

/// Without the tag, which can be the id of a thing.
impl fmt::Debug for Gone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Gone(..)")
    }
}

impl fmt::Debug for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Receipt(..)")
    }
}
