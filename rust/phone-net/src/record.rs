//! The lines for the app's record of what has happened.
//!
//! A phone on a train can't be debugged any other way, so there is a line for each thing that happens. **None of them holds
//! an address, a key, a name or a word of a body.** The types here have no place for one: a computer is its number, an
//! operation is one of the words that this app itself is made of.

use std::fmt::{self, Debug, Write as _};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use phone_wire::operations::Kind;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record as Values};
use tracing::{Event, Level, Metadata, Subscriber};

/// Takes the lines. It's called on the driver's threads, so it must not wait for anything.
pub type Record = Arc<dyn Fn(Line) + Send + Sync>;

/// The number of a computer in the record. It's given out anew in each run of the driver.
pub type ComputerNumber = u32;

/// Something that has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The driver runs.
    Begun,
    /// The driver has ended.
    Ended,
    /// The driver can't go on. The app starts anew.
    Died(String),
    /// What the phone has said about the proxy of its network. **Never its name, its port or its exceptions:** they tell where somebody works.
    Proxy(ProxyLine),
    /// What the app says of its version has no form that the computers take, so they aren't told. This is what is wrong.
    NoVersion(&'static str),
    /// About the connection to the account's service.
    Account(AccountLine),
    /// About signing in, joining the account and pairing.
    Joining(JoiningLine),
    /// About new devices and removals of the account.
    Devices(DevicesLine),
    /// The account's service was told at which address of Google's this app is to be found (`on`), or that it has none (`off`), and has
    /// answered with this HTTP code, or not at all.
    Route(&'static str, Option<u16>),
    /// The public catalog was asked, and has answered with this HTTP code, or not at all. What was asked for stands nowhere.
    Catalog(Option<u16>),
    /// Something was sent to an address that the work loop has named, and the answer had this HTTP code, or there was none. Neither the
    /// address nor what was sent stands anywhere.
    Posted(Option<u16>),
    /// About the link to a computer.
    Link(ComputerNumber, LinkLine),
    /// A watch was opened by the computer.
    WatchOpened(ComputerNumber, &'static str),
    /// A watch is over.
    WatchEnded {
        /// The computer.
        computer: ComputerNumber,
        /// What it has watched.
        operation: &'static str,
        /// How it ended, as a word of this app.
        end: String,
        /// How long it was there, in milliseconds.
        lasted: u64,
    },
    /// A reading, a look or a change is over.
    Called {
        /// The computer.
        computer: ComputerNumber,
        /// The first operation of it.
        operation: &'static str,
        /// How it ended, as a word of this app.
        end: String,
        /// How long it took, in milliseconds.
        took: u64,
    },
    /// The client library has said something.
    Library {
        /// How serious it is.
        level: Level,
        /// Where in the library, as file and line. What it says there isn't kept, because it can hold an address.
        place: String,
        /// Those of its values that surely say nothing about a person.
        values: Vec<(&'static str, String)>,
    },
}

/// The proxy of the network that the phone is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProxyLine {
    /// The network has none.
    None,
    /// It has one, and everything to the internet goes over it.
    There,
    /// It names one that can't be one. What was said before goes on counting.
    CannotBeUsed,
}

/// Something about the connection to the account's service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountLine {
    /// It was asked for.
    Opened,
    /// It was closed because nobody needs it.
    Closed,
    /// The library has a new state for it.
    Is(cortexkit_fed_client::control::ControlStatus),
    /// A check has ended.
    Checked(cortexkit_fed_client::LinkCheck),
    /// A new list was taken in.
    List,
    /// The service refuses to renew the token, for this reason in the library's words.
    Refused(String),
    /// A computer has refused the phone, so the account was asked whether it still has it. It does, or it hasn't said anything that helps.
    StillIn(bool),
    /// The phone doesn't belong to the account any more.
    Over(phone_core::AccountEnd),
    /// The library has given it up for this run.
    GivenUp,
    /// A notice has come, about this in the library's word (`approval`, `removal`, `merge`, `account_deletion`).
    Notice(&'static str, Receipt),
}

/// What became of the receipt for a notice of the account. Without one, the account sends the notice again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    /// The notice's mark is on the storage, and the receipt goes out.
    Given,
    /// The rules have said nothing in time, or the connection was closed meanwhile.
    NoWord,
    /// The notice isn't one that this app can read.
    Unreadable,
    /// The storage has failed.
    NotKept,
}

/// Something about new devices and removals of the account. **There is no place in it for a code, a name or an id.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DevicesLine {
    /// The lists were read. They have this many requests that wait, and this many that can't be read.
    Listed {
        /// Those that wait.
        cards: usize,
        /// Those that can't be read.
        unreadable: usize,
    },
    /// A call has ended as it should.
    Done(&'static str),
    /// An answer was sent, or there was no use in sending it, and this has become of it in words of this app.
    Answered(String),
    /// A call has ended with nothing, for this reason in the library's own words.
    NotDone(&'static str, String),
    /// A call was dropped, because the person has left its page.
    Dropped,
    /// The token of the account can't be read from the storage.
    NoToken,
}

/// Something about signing in, joining the account and pairing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JoiningLine {
    /// The account service was asked at this path, and has answered with this HTTP code, or not at all.
    Asked(&'static str, Option<u16>),
    /// A call of the library has ended as it should.
    Done(&'static str),
    /// A call of the library has ended with nothing, for this reason in words of this app or a code of the service.
    NotDone(&'static str, String),
    /// The library checks whether CortexKit vouches for the account's key, and has asked for the list of keys that may vouch: the one
    /// that is `kept` on the phone, or the `newest` of the service. It got the list with this number, or none.
    /// `Done("join")` after it means that the key is vouched for: without that nobody joins.
    KeyList(&'static str, Option<u64>),
    /// Something that was saved can't be read any more, and was deleted.
    ThrownAway(&'static str),
    /// A pairing has begun.
    PairingBegun,
    /// A pairing goes on.
    Pairing(&'static str),
    /// A pairing has ended, or it was given up.
    PairingEnded(Option<phone_join::PairingResult>),
    /// Comparing a code has begun.
    ComparingBegun,
    /// It goes on.
    Comparing(&'static str),
    /// It has ended, or the driver has.
    ComparingEnded(Option<phone_join::ConfirmResult>),
    /// A computer was asked what has become of a pairing.
    LookedAgain(phone_join::Looked),
    /// Something about an offer to pair with several computers.
    Offer(&'static str),
}

/// Something about the link to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkLine {
    /// The library was told to make sessions.
    Opened,
    /// The goodbye was said, or nobody was there who could hear it.
    Closed,
    /// The library has a new state for it. The reasons are the library's own words.
    Is(String),
    /// There is a session.
    Up,
    /// The session is over after this many milliseconds.
    Down(u64),
    /// The computer offers other operations.
    Offers,
    /// It doesn't offer everything that this app calls. Said for a new session, and when it's something else than before.
    Lacks(Lacks),
    /// A check has ended.
    Checked(cortexkit_fed_client::LinkCheck),
    /// The library got other addresses, this many.
    Addresses(usize),
}

/// What this app calls, and what a computer doesn't offer or offers as something else. Such a call never arrives there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lacks {
    /// The services of which it offers nothing that this app calls.
    pub services: Vec<&'static str>,
    /// Single operations of the other services, each with what the computer says that it is. `None` when it doesn't offer it.
    pub operations: Vec<(&'static str, Option<Kind>)>,
}

/// Hands the library's own lines to the record.
///
/// A library's line is a text with everything in it: the names of devices, the number of the account, the reason of a
/// failure in the words of the system. So the text is never read, and of the values only those with a name in
/// [`HARMLESS`].
pub(crate) struct Library {
    record: Record,
    spans: AtomicU64,
}

/// The names of values that are a count, a code of the protocol or a word of the library itself. **Never `detail`, `error`, `name`,
/// `peer_id` or `pubkey`.**
const HARMLESS: [&str; 16] = [
    "code",
    "failure_count",
    "generation",
    "http_status",
    "is_quantum_safe",
    "kind",
    "proxy_code",
    "queue",
    "reason",
    "refusal_code",
    "repeated_failures",
    "result",
    "retry_after_ms",
    "retry_count",
    "stage",
    "unreported_failures",
];

impl Library {
    pub fn new(record: Record) -> Self {
        Self {
            record,
            spans: AtomicU64::new(1),
        }
    }
}

impl Subscriber for Library {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        // The levels are ordered by how much they say.
        metadata.is_event() && *metadata.level() <= Level::INFO
    }

    fn event(&self, event: &Event<'_>) {
        let metadata = event.metadata();
        let file = metadata.file().unwrap_or(metadata.target());
        // Only the end of the path, because the beginning names the folder of whoever has built the app.
        let file = file.rsplit("/src/").next().unwrap_or(file);
        let mut values = Harmless(Vec::new());
        event.record(&mut values);
        (self.record)(Line::Library {
            level: *metadata.level(),
            place: format!("{file}:{}", metadata.line().unwrap_or(0)),
            values: values.0,
        });
    }

    // Spans aren't kept, but each needs a number of its own.
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(self.spans.fetch_add(1, Ordering::Relaxed))
    }

    fn record(&self, _: &Id, _: &Values<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

struct Harmless(Vec<(&'static str, String)>);

impl Visit for Harmless {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if HARMLESS.contains(&field.name()) {
            let mut text = String::new();
            // Writing to a text can't fail.
            let _ = write!(text, "{value:?}");
            self.0.push((field.name(), text));
        }
    }
}

impl fmt::Debug for Library {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Library")
    }
}
