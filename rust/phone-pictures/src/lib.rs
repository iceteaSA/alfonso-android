//! Decides which picture of a Fonso, the AI partner that works on the person's computer, is fetched and drawn next, and
//! which one a row on the screen may name.
//!
//! A picture is drawn on the phone, from 16 KB of data that a computer has: its *genome*. On a cheap phone one drawing takes
//! up to a tenth of a second, and thirty of them stand in the dock that moves under the person's finger. So the finished
//! ones are files, and the screens only show files. **A row never names a file that isn't there, and a Fonso that had a
//! face never loses it.** Everything else is a matter of a tenth of a second.
//!
//! [`Pictures`] is a state machine without a connection, a clock, a thread or a file. It draws nothing itself, either. It
//! takes what is wanted, what has come and the time, and says what to do next. Its caller owns the rest.
//!
//! # How it's used
//!
//! At its start the app gives what the folder and the store hold to [`Pictures::start`]. From then on it calls
//! [`Pictures::handle`] with each [`Event`] and the time, and does the [`Action`]s in their order. It waits for the next
//! event at most until [`Pictures::wake_at`], and then sends [`Event::Tick`]. When Android has stopped the app for a while,
//! everything that waits is handled first and the `Tick` last.
//!
//! ```
//! use std::sync::Arc;
//! use phone_merge::ComputerKey;
//! use phone_pictures::*;
//! use phone_views::{Mood, Now, Picture};
//!
//! let found = Found {
//!     files: Vec::new(),
//!     genomes: Vec::new(),
//!     kinds: vec![Kind { name: "creature.classic".into(), versions: vec![1, 2] }],
//!     sizes: Sizes {
//!         dock: 132, sheet: 76, list: 80,
//!         call: 500, look: 296,
//!     },
//!     in_front: true,
//! };
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let (mut pictures, _) = Pictures::start(found, now);
//!
//! let studio = ComputerKey::from("key-of-studio");
//! let mira = Want {
//!     fonso: "agent_0000000000000001".into(),
//!     place: Use::Dock,
//!     picture: Arc::new(Picture {
//!         kind: "creature.classic".into(),
//!         version: Some(2),
//!         fingerprint: "b4c04a5d931e65a4".into(),
//!         computers: [studio.clone()].into(),
//!     }),
//!     mood: Mood::Neutral,
//!     effort: Effort::Make,
//! };
//! assert!(pictures.handle(Event::Wants(vec![mira]), now).is_empty());
//!
//! // The computer answers, and it's asked for the genome.
//! let actions = pictures.handle(Event::Answers(studio), now);
//! let [Action::Look { look, .. }] = actions[..] else { panic!("it asks") };
//! let body = br#"{"result":{"avatars":[{"agentId":"agent_0000000000000001","type":"creature.classic",
//!     "version":2,"fingerprint":"b4c04a5d931e65a4","genome":"0a0b0c"}]}}"#;
//! let actions = pictures.handle(Event::Looked(look, Some(Body(body.to_vec()))), now);
//! let [Action::KeepGenome(..), Action::Draw(drawing)] = &actions[..] else { panic!("it draws") };
//! assert_eq!(&*drawing.file, "b4c04a5d931e65a4-neutral-132");
//!
//! // Only when the file is there, the row names it.
//! let end = Drawn::Written { color: Some([90, 120, 200]) };
//! let actions = pictures.handle(Event::Drawn(drawing.file.clone(), end), now);
//! let face = Face { file: Some(drawing.file.clone()), color: Some([90, 120, 200]) };
//! assert!(matches!(&actions[..], [Action::KeepColor(..), Action::Show { face: shown, .. }] if *shown == face));
//! assert_eq!(pictures.wake_at(), None);
//! ```
//!
//! # The rules in short
//!
//! **What a row shows** is the first of these that is there:
//!
//! 1. the right one: this genome, this mood, this size;
//! 2. the same in the size of the dock;
//! 3. another mood of the same genome, the one that is shown already before all others;
//! 4. any other size of the same genome, so that a change of the sizes costs no face;
//! 5. the last face that the Fonso had, when its picture has changed. It stays for good if this version can't draw the new
//!    one;
//! 6. nothing, which the screen shows as a quiet circle.
//!
//! The color belongs to the picture that is shown, so both change together. If the color of a picture isn't known yet, the
//! picture is shown without one.
//!
//! **What is fetched:**
//!
//! - Only for wants with [`Effort::Make`], in their order, and only kinds and versions that can be drawn here.
//! - At most four Fonsos in one call, and one call at a time for each computer. A Fonso is asked for at the first of its
//!   computers that has nothing else to do, so one that hangs holds up nobody.
//! - After a call without a usable answer the computer rests for 5 seconds, then for 30, then until its next session. After
//!   a row that can't be used, the same holds for this Fonso's picture at this computer alone.
//! - A computer that has another picture than the wanted one, or none, isn't asked for it again before it has another list
//!   of names. Two computers that disagree would be asked in turns for ever otherwise.
//!
//! **What is drawn:** the first want whose genome is here, one after the other. The list counts anew after each.
//!
//! - What the library refuses isn't tried again before the next start.
//! - When a picture can't be written, fetching and drawing rest until something new is wanted or the app comes back to the
//!   front.
//! - A file that vanishes is made again three times at most before the app comes back to the front.
//! - In the back nothing is begun. What is on its way still comes in.
//!
//! **What is kept:** 256 genomes, the longest unused go first. Files go when the app leaves the front: those that nobody has
//! needed for 14 days, and beyond 24 MB the oldest. Unneeded pictures in the size of [`Use::Call`] or [`Use::Look`] go there first of all, without
//! waiting for the 14 days or the 24 MB. A row with [`Effort::IfThere`] doesn't hold its file, but it's told before the file
//! goes.
//!
//! # What the caller has to do
//!
//! - **The rows.** Keep what [`Action::Show`] says for each Fonso and place, and put it into the rows. The names come from
//!   nowhere else.
//! - **The wants.** Send the whole list whenever a row, a mood or the dock has changed: first the page in front, then the
//!   dock from its middle outwards, thirty to each side, then the bell, all to [make](Effort::Make). All other Fonsos with
//!   a row follow with [`Effort::IfThere`]. When a computer has sent new names, send the wants first and
//!   [`Event::NamesChanged`] after them. The other way round, the old picture would be asked for once more.
//! - **The start.** Read the names of the folder and the fingerprints of the store before the first batch goes to the
//!   screens, and send the wants from the disk before anything else.
//! - **The folder.** Give all its files to [`Found::files`]; what isn't the name of a picture is deleted. So write a
//!   picture under its name with `.new` behind it and rename it. Make the folder anew if it isn't there. Keep nothing else
//!   in it. A file has eight bytes and then four for each pixel; one of another length is deleted at the start, too.
//! - **The drawing thread.** One, with the lowest priority, that exists only while there is something to draw. Catch a panic
//!   around the call of the library, and say [`Drawn::CannotBeDrawn`]. The caller's record names the kind and the version,
//!   never the Fonso or the fingerprint. Work out the color along with a picture when [`Drawing::with_color`] asks for it.
//! - **The store.** A table with the fingerprint, the bytes, the color and the moment of the last use, which is written by
//!   [`Action::KeepGenome`] and [`Action::ReadGenome`]. It gives the order of [`Found::genomes`]. Any number that rises
//!   with each use will do for the moment.
//! - **The order.** Files are deleted before anything that comes later is drawn, because a later picture can have the same
//!   name.
//! - **The computers.** Send [`Event::Answers`] for each new session, also when the old one wasn't missed, and
//!   [`Event::Silent`] when there is none. Each [`Action::Look`] gets one [`Event::Looked`]. A refusal is a `None`.
//! - **A file that can't be read.** Send [`Event::FileGone`] once for each loss, however many views show the file. If
//!   something is there under the name but isn't a picture, delete it first. A name from outside becomes a path only after
//!   [`Pictures::has`] has said that it's one of the pictures here.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out, `sizes` the places on the screens, and `names` the names of the files. `faces` chooses
//! what each row shows, from what `folder` says is there. `genomes` has what is drawn from, and the colors. `fetch` decides
//! who is asked, and `reply` writes the call and reads the answer. `machine` joins them and decides what is drawn, and
//! `limits` has every number. `creature` makes a new one for a Fonso that is hired from this phone.

mod creature;
mod events;
mod faces;
mod fetch;
mod folder;
mod genomes;
mod limits;
mod machine;
mod names;
mod reply;
mod sizes;
mod turn;

pub use creature::{Creature, Offered};
pub use events::{
    Action, Body, Call, Color, Drawing, Drawn, Effort, Event, FileName, Fingerprint, Genome, Kind,
    LookId, Want,
};
pub use machine::{Found, FoundFile, FoundGenome, Pictures};
pub use names::are_of_the_same_creature;
pub use sizes::{Sizes, Use};

/// What a row may show. It's a part of the rows, so it belongs to the crate that makes them.
pub use phone_views::Face;
