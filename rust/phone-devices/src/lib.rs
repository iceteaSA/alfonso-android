//! New devices, removals and links: somebody signs in to the person's account on another device, a device is being removed, or
//! the account is being linked with another one, and this phone can answer. And the deletion of the whole account, which this phone
//! can stop.
//!
//! [`Devices`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what the
//! account said and the time, and says what to do next and what the screens show. Its caller owns the rest.
//!
//! The client library does the hard half: it reads the lists, checks each card, computes its 12 digits from the device's keys,
//! compares what the account wants signed with the card, sends an answer once and the same bytes once more, and looks
//! afterwards what is true. **Only the library can make a card,** so what is answered here is what it has checked.
//!
//! **Whoever gets in reads everything of the person.** So these rules stand above everything else here:
//!
//! 1. **A yes to a new device needs its 12 digits, typed from that device's own screen.** They never leave this crate: not in a
//!    fact for the page, not in an action by itself, not in a `Debug` text. The page only says whether what was typed is right.
//! 2. **A removal shows its code and has it typed again.** A lost device has no screen to compare with; this only slows down a
//!    tap that nobody meant. It isn't shown while the same device also wants to join, because the digits are the same.
//! 3. **What is answered is what was on the screen.** Another request under the same id closes the field and says so.
//! 4. **A link can only be stopped, and without an answer it happens.** So its page always says when, and never offers a yes.
//! 5. **Nothing is ever answered by itself,** and nothing again by itself.
//! 6. **"Nothing is waiting" is said only by the account.** A reading that failed leaves the last list and says that it failed.
//! 7. **A device's name is its own word.** It's shown in quotation marks, and never in Android's prompt.
//! 8. **Nothing of it is written down** but the registration of the approval key, the marks of the notices, and a deletion of the
//!    account that waits.
//! 9. **A deletion of the account that is known stays on the page until the account says that it's over.** Not knowing how it stands
//!    never takes it away, and a cancelling whose answer was lost is never told as a failure before the account was asked.
//!
//! # How it's used
//!
//! There is one [`Devices`] for the whole life of the app. The caller gives it each [`Event`] with the time, does the
//! [`Action`]s in their order, and shows [`Devices::section`], [`Devices::deletion`], [`Devices::page`], [`Devices::arrival`] and
//! [`Devices::approvals`] when they differ from the last ones. It waits for the next event at most until
//! [`Devices::wake_at`], and then sends [`Event::Tick`]. When Android has stopped the app for a while, everything that waits is
//! handled first and the `Tick` last.
//!
//! ```
//! use cortexkit_fed_client::approvals::{ApprovalError, PendingCards};
//! use phone_devices::{Action, Check, Devices, Event, Member, Now, Private};
//!
//! let mut now = Now { steady: 0, real: 1_800_000_000_000 };
//! let mut devices = Devices::new(now);
//! let own_device = "ab".repeat(32);
//! let member = Member { own_device, registration: None, seen: Vec::new(), deletion: None };
//! devices.handle(Event::SignedIn(member), now);
//! let actions = devices.handle(Event::Front, now);
//! let [Action::Read(first)] = actions[..] else { panic!("the lists are read") };
//!
//! // The phone couldn't ask. So it doesn't say that nothing waits.
//! devices.handle(Event::Read(first, Private(Err(ApprovalError::Transport)), Box::new(Ok(None))), now);
//! assert_eq!(devices.section().check, Check::Failed);
//! assert!(!devices.section().nothing_waits);
//!
//! now.steady += 1_000;
//! let actions = devices.handle(Event::LookAgain, now);
//! let [Action::Read(second)] = actions[..] else { panic!("the person has asked") };
//! devices.handle(Event::Read(second, Private(Ok(PendingCards::default())), Box::new(Ok(None))), now);
//! assert!(devices.section().nothing_waits);
//! ```
//!
//! # The states of a page, and what leads out of each
//!
//! | State | On | Back, or an end |
//! |---|---|---|
//! | `Waiting` | the yes: `Typing`; the no: `Answering` | it isn't in the lists any more: `Ended`; it can't be read: `Unreadable` |
//! | `Typing` | the button below a right code: `Answering`; the no: `Answering` | the request has changed, the key is lost, or [`Event::CloseField`]: `Waiting`; otherwise as `Waiting` |
//! | `Answering` | the account has confirmed it: `Ended` | cancelled, refused, not arrived: as before; nobody knows: `Unsure`; another request, before the signature: `Waiting` |
//! | `Unsure` | [`Event::LookAgain`] and a reading: `Waiting` or `Ended` | |
//! | `Unreadable` | a readable card comes: `Waiting` | it isn't in the lists any more: `Ended` |
//! | `Ended` | [`Event::Close`]. The page stays until then | a newer list has the card again: `Waiting` |
//!
//! # Where a yes can leave
//!
//! Only in [`Action::Answer`], which is made in a single function, and with a yes only after [`Event::Confirm`] on the version of
//! the page that is on the screen, at least 700 ms after it has appeared, while the field holds the right code **of the very
//! request on the page**, no other call waits for a signature, and the key is registered. The field is emptied whenever the
//! request becomes another one.
//!
//! And then nothing has happened yet: the library asks for a signature, Android asks the person, and only
//! [`Action::GiveSignature`] hands it over. Until then, leaving the page takes everything back.
//!
//! # What the caller has to do
//!
//! - **Give each action of the kind "answered with" exactly one end.**
//! - **Never put a signature into the library but by [`Action::GiveSignature`],** and drop the library's call at
//!   [`Action::Abandon`].
//! - **Tell when the library has dropped its question for a signature,** with [`Event::SigningOver`]. Otherwise a prompt stays
//!   open that leads to nothing.
//! - **Not say [`Event::Back`] while a prompt is open.**
//! - **Store nothing of a card and write nothing of it into a log.** The `Debug` of everything here is safe in that respect. The
//!   `Debug` of the library's own cards and outcomes is not.
//! - **Give a notice its receipt only on [`Action::Confirm`],** after the mark is on the disk.
//! - The screen has rules of its own: windows of other apps over the page, and buttons that have just moved.
//!
//! # The way through the crate
//!
//! `events` and `facts` are what goes in and out, and `private` is what a record never shows. `cards` reads the library's cards,
//! `failures` its errors, `notices` the account's notices, and `code` compares the digits. `machine` has the page and joins
//! everything, `calls` has what needs a signature, `deletion` the deletion of the account and `answers` what the account answers about
//! it, `reading` the lists, and `show` makes the facts. `limits` has every span of
//! time.

pub mod account_removal;
mod answers;
mod calls;
mod cards;
pub mod checklist;
mod code;
mod deletion;
mod events;
mod facts;
mod failures;
mod limits;
mod machine;
mod notices;
mod private;
mod reading;
mod removing;
mod show;
mod turn;

pub use answers::{deletion_asked, deletion_cancelled, deletion_looked_at, deletion_read};
pub use events::{
    Action, Button, CallId, Device, Event, KeptDeletion, KeyLook, Member, Millis, NoKey, Now,
    Place, PromptFor, ReadId, Tap, ToAnswer,
};
pub use facts::{
    About, AdditionRow, Approvals, Arrival, Cancelled, CardId, CardRow, Check, Deletion,
    DeletionStands, Doubt, Ended, Entry, Hold, How, Key, Kind, Line, Page, Replaced, Row, Section,
    SetUpLine, SignIn, Silence, Start, State, Step, System, Then, Version, Who, Yes,
};
pub use machine::Devices;
pub use notices::{Mark, Notice};
pub use private::{Digits, Private, Typed};
pub use removing::{
    AccountRoster, OtherConnection, RemovalPage, RemovalVisit, RosterDevice, RosterIdentity,
    RosterPlatform,
};

/// The library's own types that a caller has to make or read: the public half of the approval key, why there's no signature, and
/// why the account is over. And what the account says about its deletion.
pub use cortexkit_fed_client::{
    account_deletion::{
        AppleRevocation, DeletionError, DeletionReadReply, DeletionRequestReply,
        DeletionRequestStatus, DeletionState, DeletionView,
    },
    approvals::{P256PublicKey, PhoneRegistration, SignerError},
    renewal::TerminalReason,
};
