//! What the Fonsos may do with the connections of the plugins, and what was done in the person's name.
//!
//! A plugin connects a Fonso to a service: mail, a calendar, tickets. On each computer a service called Service Connections (the
//! module `plexus`) keeps the connections with their settings, rules and tools, and writes down each use. This crate decides about
//! the pages that show and change them: the list of all connections, one connection, its tools, the draft of a rule, and the
//! history of what was done.
//!
//! **What matters most:**
//!
//! - A page never shows more freedom, or less, than the computer has. What isn't known is said, and never looks complete.
//! - A change never goes to another sign-in than the one on the screen.
//! - Nothing disappears from the history.
//!
//! The crate has no connection, clock, thread or storage. It returns facts, [the words of others](TheirWords) and explanations
//! in the person's language. There's one [`Connections`] for the whole life of the app. [Events](Event) go in,
//! and [orders](Order) come out. What the screen shows is asked for after each event.
//!
//! ```
//! use phone_connections::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let mut all = Connections::new();
//! let _ = all.handle(Event::Computers(vec![Computer { key: studio.clone(), name: "studio".into() }]));
//!
//! // The list comes to the front, so every computer is read.
//! let orders = all.handle(Event::Front(Some(Front::List)));
//! let [Order::Ask(ask)] = &orders[..] else { panic!("one computer is asked") };
//! assert_eq!(ask.operation, "connections.overview");
//! let answer = br#"{"digest": "sha256:1", "connections": [{"connection_id": "mail", "app_key": "gmail", "name": "Gmail",
//!     "account": "work", "owner": "direct", "state": "active", "credential": "oauth:gmail:work"}]}"#;
//! let orders = all.handle(Event::Heard(ask.id, Came::Answer(answer)));
//! assert!(matches!(orders[..], [Order::Watch { .. }]));
//! let row = &all.list(phone_causes::Language::English).rows[0];
//! assert_eq!(row.title.name.as_ref().map(TheirWords::as_str), Some("Gmail"));
//!
//! // The person opens it. The list is read once more, and then its settings, its rules and the last uses.
//! let _ = all.handle(Event::Open { key: row.key.clone(), seen: Some(row.seen.clone()) });
//! let orders = all.handle(Event::Front(Some(Front::Connection)));
//! let Order::Ask(ask) = &orders[0] else { panic!("the computer is asked") };
//! let orders = all.handle(Event::Heard(ask.id, Came::Answer(answer)));
//! let operations: Vec<&str> = orders.iter().filter_map(|order| match order {
//!     Order::Ask(ask) => Some(ask.operation),
//!     _ => None,
//! }).collect();
//! assert_eq!(operations, ["policies.list", "audit.list"]);
//! ```
//!
//! # The rules in short
//!
//! - **A connection is its computer, its id, its server and its sign-in.** Two computers can use one id, and one id can lead to
//!   another server or another account tomorrow. When that happens under an open page, the page is over.
//! - **Each change reads the list first.** No call of the computer can say whose sign-in it means, so the phone looks right before
//!   it whether it's still the one on the screen. What happens between that answer and the change, it can't see.
//! - **A tap is about what stood on the screen.** It brings a [`Stamp`] or a [`ToolKey`] back, and does nothing when that looks
//!   different by now.
//! - **Changes of one connection go one after the other, once.** After a doubt the list is read, and nothing is sent again by
//!   itself. "Saved" is said only on the word of the computer or of a list that was asked for afterwards.
//! - **What isn't confirmed any more isn't shown as allowed.** When a computer falls silent, its settings, rules and tools go from
//!   the page. The uses stay, because what was done is done.
//! - **"Always allow" says how far it reaches before it's added.** The computer is asked first. A rule for one tool and one Fonso can count
//!   on all computers: then the person reads the [sheet](RuleSheet) and signs it, and it goes to the other computers only when Service
//!   Connections has said that exactly this permission counts. A rule that counts on one computer although there are others needs a second
//!   "Add", with [`OnlyHere`] beside the button.
//! - **A use is there once, and a hole is said.** Pages of the history become one only when they overlap. Where they don't, an
//!   entry says that there's more.
//! - **New tools are never chosen by themselves** while the person looks at the list.
//! - **Nothing is read or watched for a page that isn't in front.**
//!
//! # What the caller has to do
//!
//! 1. Give the paired computers and the Fonsos at the start and whenever they change, and what the page of the permissions says
//!    about the rules of Service Connections: [`Event::Computers`], [`Event::Fonsos`], [`Event::Removals`].
//! 2. Say which page is in front, each time that this changes, also when the app goes to the back and when it returns:
//!    [`Event::Front`]. Opening a connection is [`Event::Open`], with a `Front` after it.
//! 3. Bring every [`Order::Ask`] back exactly once with [`Event::Heard`], also when nothing has come.
//! 4. Make every [`Order::Change`] once, and never again by itself. After a doubt find out what became of it, and bring the end back
//!    with [`Event::Ended`]. With [`Call::may_ask_the_person`] the answer can take 300 seconds.
//!    Before a waiting one leaves, ask [`Connections::may_dispatch`].
//! 5. Send [`Event::Now`] before the other events, and [`Event::Here`] for the open connection's computer. Ask each [`Order::Prepare`], do
//!    each [`Order::Sign`] and [`Order::Wait`], and send each [`Order::Publish`] once. Say when the phone is locked: [`Event::Locked`].
//! 6. Hand an [`Order::Remove`] to the page of the permissions, and open the approval of an [`Order::OpenCard`].
//! 7. Open and close the watches. A computer that doesn't list `connections.watch` for this phone needs no call: its
//!    [`Event::WatchEnded`] is a [`WatchEnd::Refused`].
//! 8. Make the shown page anew after each event.
//! 9. Keep rows, orders and answers out of every log: they hold addresses, and their `Debug` shows them. [`Order::Record`] is made
//!    for the record, and so is the code in [`Refused::Other`].
//!
//! # The way through the crate
//!
//! `json` and `words` read what is common to all answers. `overview`, `policies`, `tools`, `audit` and `sandbox` each read one.
//! `history` puts pages of uses together, `draft` makes a rule, and `changes` goes from a tap to its end. `connections` joins them:
//! it says what is asked for and when. `sharing` has the way of an "Always allow" from "Add" to the other computers. `view` makes the pages of `rows`, and `limits` says how much is taken from outside.

mod audit;
mod changes;
mod connections;
mod draft;
mod history;
mod json;
mod limits;
mod overview;
mod policies;
mod rows;
mod sandbox;
mod sharing;
mod tools;
mod view;
mod words;

pub use changes::{End, Operation};
pub use connections::{
    Ask, AskId, Call, Came, ChangeId, Computer, Connections, Event, Fonso, Front, Order, WatchEnd,
    WatchId,
};
pub use draft::Edit;
pub use json::Unexpected;
pub use rows::*;
pub use sharing::{Here, OnlyHere, Publish, RuleSharing, RuleSheet, SendOn, Signs, TapSigns};
pub use words::TheirWords;

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};
/// What the sheet is made of, and the key that signs.
pub use phone_permissions::{
    ComputerName as SheetComputer, NotSigned, QuestionId, Sheet, SheetState, SignEnd, SigningId,
    phone_signed,
};
