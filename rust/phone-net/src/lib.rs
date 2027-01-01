//! The driver that talks to real computers: a thin layer between the work loop in `phone-core` and the client library.
//!
//! **It decides nothing.** The library dials, waits, connects again and records what is changed. The keeper in `phone-link`
//! decides what is wanted. This crate carries the orders of the one to the other and tells what comes of them. When it seems
//! to need a rule of its own, the rule belongs into the keeper, where hours pass in a test in no time.
//!
//! **It never lies.** What a report says has surely happened, everything that owes a report gets exactly one, and nothing is
//! said after an end. The promises stand at [`phone_core::Driver`].
//!
//! # The thread and its tasks
//!
//! One thread, named `net`, with a small Tokio runtime. The library runs there, too. Beside it are at most eight threads for
//! what blocks: the store and the look-up of names.
//!
//! | Task | How many | Does | Ends |
//! |---|---|---|---|
//! | the desk (`driver`) | 1 | gives each order to the task it's for | with the last order, or when a task has died |
//! | the account (`account`) | 1 | the connection to the account's service, its lists | with the desk's list of orders for it |
//! | a request (`requests`) | 1 for each | one request to the account service for signing in, one report | with its report |
//! | a question to the catalog (`web`) | 1 for each | one request to the public catalog, one report | with its report, or when it's given up |
//! | something for an address (`posts`) | 1 for each | one request to an address that the work loop names, one report | with its report |
//! | joining (`enrolling`, `leaving`) | 1 | the library's calls to join the account and to leave it, one after the other | with the desk's list of orders for it, after the call under way |
//! | a look at a code (`pairing`) | 1 for each | what the store knows of a scanned code, one report | with its report |
//! | the pairings (`pairing`, `confirming`) | 1 | one pairing after the other, whichever way it began, and asking again about one without an answer | with the desk's list of orders for it: at once, or after the computer is saved when the person has said yes |
//! | a call about new devices (`approving`) | 1 for each | the lists, the renewal of the token, a registration or an answer, one report | with its report, or at once when the rules drop it |
//! | Google's address of this app (`routes`) | 1 for each | one to three calls to the account's service, one report | with its report |
//! | the departures (`departing`) | 1, and none while they're switched off | tells computers that were removed that the phone has left, one attempt after the other | with the runtime, after the attempt under way |
//! | the links (`links`) | 1 for each computer | link, session, list of operations, check, goodbye | with the runtime |
//! | the watches (`watches`) | 1 for each computer, and 1 for each open watch | opening and closing in order; handing on notices | the first with the runtime, the others with the watch or the session |
//! | the offers (`offers`) | 1 for each session | listens for what the computer offers, one offer after the other | with the session, or when the computer has nothing to offer. An offer with the person's yes outlives its session until the library has ended it |
//! | a reading, a look (`readings`) | 1 for each | its calls, one report | with its report, or with the session |
//! | the changes (`changes`) | 1 for each computer and sequence | hands them to the library one after the other | with the runtime |
//!
//! **A session has one owner,** the task of the links. Everybody else who finds out that a session takes nothing any more
//! tells that task, and only it reports the end. It notes the end first, and from that moment on no task of the session says
//! anything. All of them run on one thread, so there is no moment in between.
//!
//! **Whoever dies takes all with them.** A panic in a task ends the thread; the work loop hears it because the only copy of
//! its [`Reports`](phone_core::Reports) is gone then, and the app starts anew.
//!
//! **The first report says how the phone stands with its account.** Before it, `enrolling` finishes what an end of the app has
//! interrupted. No order is looked at earlier.
//!
//! **Whatever writes something about the account or a computer reads the roster again** (`Shared::members_changed` in `roster`),
//! one after the other. So the work loop knows a new membership before it hears of the event that has brought it.
//!
//! `proxy` tells the client library which proxy the phone's network has, and has the ways of this crate's own requests over it. **Until the
//! work loop has said that word, nothing goes to the internet,** see [`phone_core::Order::Network`]. Only `posts` goes past every proxy.
//!
//! `proofs` carries the questions for the proof to the work loop and back. At a pairing the library asks on a task of its own, which
//! lives on after a pairing that was given up, because Android may still make the key.
//!
//! `approving` carries the library's question for a signature to the work loop and the signature back, and it's the only way for
//! one. Only `leaving`, with which the phone takes itself off the account, has a way of its own. `signatures` has the one form in
//! which any signature leaves the phone. `notices` holds each notice of the account until the rules have said a word about it, on
//! the task of the account.
//!
//! **While somebody pairs, joins the account or leaves it, no departure runs.** Each of them ends one that does and waits for it, see
//! `departing`. A new link to its computer waits, too.
//!
//! `meanings` has the tables that translate the library's words. `record` has the lines for the app's record.
//!
//! # A computer has places for sixteen watches
//!
//! It counts them over all sessions of this phone, and refuses the next one with `fed_subscription_limit`. The library knows the number
//! and mostly doesn't even ask. **Whoever adds a watch adds it here.** These can be open on one computer at the same time:
//!
//! | Whose | Which | How many |
//! |---|---|---|
//! | `phone-link`, always | names, places, the fleet, questions, approvals, rooms | 6 |
//! | the presence of `phone-verify`, always | `callosum.presence_watch` | 1 |
//! | this crate (`offers`), always | `callosum.remote_pairing_offer_watch` | 1 |
//! | the open chat | `session.chat_watch`, and `context.watch` for its summary | 2 |
//! | the open step of a running command, over the chat | `shells.watch`, `shells.output` | 2 |
//! | a call that runs | `realtime.watch` | 1 |
//! | the pages of features, also those that lie below others | whatever they watch | at most 4, see `features/places.rs` in `phone-core` |
//! | | | **17** |
//!
//! For moments there are more. The board of a Fonso and the posts of a room, which no page shows together with a chat, keep theirs for 15
//! seconds after the person has left. The chat before this one stays for a moment, too. And a closed watch has its place until the
//! computer has said so.
//!
//! Whoever finds no place: a thing of `phone-link` rests for a second and then twice as long each time, up to a minute, and is read from
//! time to time meanwhile. A chat hears that its way is lost and opens it anew after a pause. A feature hears that its watch has ended.
//! The offers wait for a minute, up to ten. Nobody tells the person.
//!
//! # For tests
//!
//! With the feature `fakes` there is a computer and an account service on this machine, see `fakes`.

mod account;
pub mod adding;
mod approving;
mod changes;
mod chats;
mod computer;
mod confirming;
mod content_reporting;
mod deleting;
mod departing;
mod driver;
mod enrolling;
mod leaving;
mod links;
mod meanings;
mod notices;
mod offers;
mod outlet;
mod pairing;
mod places;
mod posts;
mod proofs;
mod proxy;
mod readings;
mod record;
mod removing;
mod requests;
mod roster;
mod routes;
mod secrets;
mod signatures;
mod signing_keys;
mod tasks;
mod watches;
mod web;
mod words;

#[cfg(feature = "fakes")]
pub mod fakes;

pub use driver::{MoreAddresses, NetDriver, Numbered, Parts, maker};
pub use signing_keys::SigningKeys;
#[cfg(feature = "traffic")]
mod traffic;
#[cfg(feature = "traffic")]
pub use driver::maker_with_traffic;
pub use record::{
    AccountLine, ComputerNumber, DevicesLine, JoiningLine, Lacks, Line, LinkLine, ProxyLine,
    Receipt, Record,
};
#[cfg(feature = "traffic")]
pub use traffic::{Traffic, TrafficEnd, TrafficObserver, TrafficTicket};
pub use words::record;
