//! Making a room, and who is in it: the sheet "New room", the members, inviting, removing, leaving, ending and repairing.
//!
//! In a room, Fonsos and people write to each other. A Fonso is one of the person's AI partners, and it lives on one of their computers.
//! Several computers can share a room, and a hub puts their copies together. So a change can be done at once, wait for the hub, or be
//! refused there much later. Three rules follow from that, and everything else here serves them:
//!
//! 1. **Who is in a room is what the room says.** [`RoomPage::members`] comes from [`OpenRoom`] alone. After a tap has ended, the room has ten
//!    seconds to show it, and then the page shows what the room says, whatever the tap has hoped for. While the hub hasn't said yes, no
//!    note says "added" or "removed".
//! 2. **A room that a computer has refused to make doesn't exist.** The sheet stays with everything in it, and another try is a new tap.
//! 3. **A repair goes exactly once.** It has no id, and one of its ends keeps a room on one computer for good. When its answer is lost, the
//!    room itself shows how it ended. The other changes carry an id, and `phone-changes` repeats them under that for as long as the
//!    person waits. The computer does each once.
//!
//! The crate has no connection, clock, thread or file, and no sentences either. There's one [`Members`] for the whole life of the app,
//! because a tap can outlive its page.
//!
//! ```
//! use phone_changes::Tap;
//! use phone_members::*;
//!
//! let offers = Offers { create: Some(true), ..Offers::default() };
//! let studio = Computer { key: "studio".into(), answers: true, offers };
//! let mut members = Members::new();
//! let around = Around { computers: vec![studio], ..Around::default() };
//! let _ = members.handle(Event::Around(around), 0);
//! let _ = members.handle(Event::Open(Open::NewRoom(Draft::default())), 0);
//! let _ = members.handle(Event::Did(Did::Title("Release planning".into())), 0);
//!
//! let orders = members.handle(Event::Did(Did::Create), 0);
//! let [Order::Tap { id, tap, .. }] = &orders[..] else { panic!("one tap") };
//! assert!(matches!(&**tap, Tap::CreateRoom(room) if room.title.as_str() == "Release planning"));
//!
//! // The computer isn't connected to the hub yet, and says for how long the phone should wait.
//! let detail = Some(&br#"{"retry_after_ms": 1000}"#[..]);
//! let _ = members.handle(Event::Ended(*id, End::Refused { code: "invalid_state", detail }), 5);
//! let Some(Page::NewRoom(page)) = members.page() else { panic!("the sheet stays") };
//! assert!(!page.can_create);
//! assert_eq!(page.ended, Some(NotMade::Refused { why: Refusal::NotReady, whom: None }));
//! assert_eq!(members.wake_at(), Some(1_005));
//! let _ = members.handle(Event::Tick, 1_005);
//!
//! // Nothing was made, so the next one is a tap of its own.
//! let orders = members.handle(Event::Did(Did::Create), 1_100);
//! let [Order::Tap { id, .. }] = orders[..] else { panic!("another tap") };
//! let answer = br#"{"roomId": "rm_1", "eventId": "ev_1", "state": "committed"}"#;
//! let _ = members.handle(Event::Ended(id, End::Answer(answer)), 1_200);
//! let Some(Page::Made(made)) = members.page() else { panic!("it's made") };
//! assert_eq!((made.room, made.is_there), ("rm_1".into(), true));
//! ```
//!
//! # The rules in short
//!
//! - **Another computer keeps everything in the sheet,** also the Fonsos: one that lives elsewhere can come into a shared room. If it
//!   can't, the refusal says so. Nobody but the computer knows whether a room will be shared.
//! - **A refusal names a Fonso only when that's certain.** The computers don't say which of several they mean.
//! - **One tap invites one and leads back to the members.** Above them stands who is being invited: by the room's own word, and as long as
//!   the tap is out, by that.
//! - **One removal at a time.**
//! - **What was refused is said once.** The answer to a tap says it at once, and as soon as the room lists it itself, with "Dismiss", the note
//!   goes.
//! - **"Not known" goes with the next word of the room,** whichever way it is. The room is read once more for that.
//! - **A room that is being copied anew stays like that** until a reading has it without its fault, also when its page was closed meanwhile.
//!   The computers show the fault until the copy is finished, and say nowhere on this way that one has failed. So after two minutes the
//!   room is read once more, and with its fault it can be repaired again. A computer that still copies it refuses that.
//!
//! # What the caller has to do
//!
//! 1. Send [`Event::Around`] at the start and whenever a computer, a Fonso or the open room changes.
//! 2. Do every [`Order`]. Each [`Order::Tap`] and [`Order::Repair`] gets exactly one [`Event::Ended`], with the computer's answer unread.
//! 3. Show [`Members::page`] after each event, when it differs from the last one. [`Page::Made`] is the last word of the sheet: close it.
//! 4. Send [`Event::Tick`] at [`Members::wake_at`].
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `form` is the sheet "New room", `room` makes the page of a room, `doing` knows what was
//! tapped there until the room has had its word, and `machine` joins them. `wire` reads the answers of the computers.

mod doing;
mod events;
mod form;
mod limits;
mod machine;
mod names;
mod page;
mod room;
mod wire;

pub use events::{Around, Computer, Did, End, Event, Fonso, Offers, Open, Order, TapId};
pub use limits::Millis;
pub use machine::{Members, UnknownRefusals};
pub use page::{
    Act, Choice, ComputerChoice, Deed, Draft, How, Inviting, Joins, Look, Made, MemberRow, Named,
    NewRoomPage, NotMade, Note, Page, Refusal, RefusedChange, Repair, RepairEnd, RoomPage, TitleIs,
};

/// The words of a title and of a search.
pub use phone_changes::Words;
/// The types of the crates below that the pages are made of.
pub use phone_merge::{ComputerKey, FonsoId, RoomId};
/// The open room.
pub use phone_rooms::{HubTrouble, OpenRoom, RoomKind, RoomState, Rsvp};
