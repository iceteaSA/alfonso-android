//! An open chat: what is held of it, and the rows that a screen draws.
//!
//! The computer serves **one finished list** for each chat, with names, places and versions. What is asked for and when, which
//! entry is the newest version, where it stands and what a row of it says is decided by the rules that the apps for phones and
//! computers share (`alfonso-chat`, `occipital-chat-list`). This crate adds what a phone needs around them: which chats are held,
//! what happens when a service doesn't answer, what is kept, where a page opens, the person's messages that are still in the
//! outbox, and how rows get to the screen in small steps. One more word costs the same in a chat with a thousand messages as in one
//! with ten.
//!
//! It has no connection, thread or file, and its time is handed in.
//!
//! # How it's used
//!
//! The caller has one loop. Whatever happens, it calls [`Chats::handle`] with the [`Event`] and the time, does the
//! [`Order`]s in their sequence, and waits for the next event, at most until [`Chats::wake_at`]. Then it sends
//! [`Event::Tick`]. When [`Chats::has_news`] and the screen has taken its last batch, it fetches the next one with
//! [`Chats::batch`].
//!
//! ```
//! use phone_chat::{Address, Aim, Chats, ComputerId, Event, Level, Now, Order, Shows, Zone};
//!
//! let mut chats = Chats::new(Zone::Utc, sentences::Language::English);
//! let now = Now { display: 0, steady: 0, real: 1_794_700_000_000 };
//! let studio = ComputerId(1);
//! chats.handle(Event::Session { computer: studio, session: Some(7) }, now);
//! let at = Address { computer: Some(studio), harness: "opencode2".into(), session: "ses_1".into() };
//! let out = chats.handle(
//!     Event::Open { page: "ada".into(), at: Some(at), level: Level::Activity, aim: Aim::Usual },
//!     now,
//! );
//! // First it wants to know what is kept. There is nothing.
//! let [Order::Load { number, .. }] = out.orders[..] else { panic!() };
//! let out = chats.handle(Event::Loaded { number, ready: None }, now);
//! // Then one watch brings everything: its first answer has the newest entries, and each notice what has changed since.
//! let [Order::Watch { operation: "session.chat_watch", .. }] = out.orders[..] else { panic!() };
//! // The page is there from the first moment, also with nothing on it.
//! let batch = chats.batch().unwrap();
//! assert!(batch.is_new && batch.changes.is_empty());
//! assert_eq!(batch.facts.shows, Shows::Nothing);
//! ```
//!
//! - **A session** is told with the number that the driver has given it. When it ends, everything that was open in it is
//!   over, and no report comes for it. A report for something that was given up is thrown away here. **A call that is still wanted
//!   always ends with a report,** if need be with [`Event::TooSlow`]: the shared rules wait for it and ask nothing twice.
//! - **[`Order::Load`]** is for the thread that reads the disk: it hands the bytes to [`Recipe::read`], which reads them there.
//! - **[`Output::unknown`]** names what rows want to know from other services, each once. The caller looks it up and hands
//!   it in with [`Event::Names`] or [`Event::Waiting`], now or whenever it learns it.
//! - **The person's own messages** that wait in the outbox come with [`Event::Own`], whole, each time that they change, and
//!   before [`Event::Open`] for a page that is opened. They stand below everything, in the order of sending. What the chat says
//!   of them goes back to the outbox with [`Output::shown`].
//! - **The cards of the tools** are kept in two tables of the caller. It says once what is in them, with [`Event::CardsFound`] and before
//!   the first page is opened, does each [`CardJob`], and hands in what was read with [`Event::CardsRead`].
//! - **[`Output::signs`]** is for the keeper of the connections.
//! - **Colors of code** come after the words. [`Chats::near`] says which rows are near the screen, [`Chats::take_code`] gives the next
//!   piece for a thread that may take its time, and [`Chats::colored`] takes what it has found. They belong to the words of a piece, so
//!   they stay when its row is made anew. Letters, answers and what a call has given get none.
//! - **"Show all"** is [`Chats::whole`]: a copy of what a row has now, which is read on another thread.
//!
//! # One stretch, without a hole
//!
//! A page shows one stretch of the chat: its end, or what stands around a message that somebody went to with [`Event::LookFor`].
//! [`Facts::above`] and [`Facts::below`] say whether the chat goes on there. More comes by itself when the reader gets near an edge,
//! so [`Event::Sees`] is what keeps a page going. When a stretch has grown together with the chat's end, the page is at the end again,
//! and nothing moves. [`Event::ToEnd`] leads there at once.
//!
//! # The cards of the tools
//!
//! Whoever makes a tool can say how a call of it looks, and `phone-display` decides which card draws which call. The screen never asks for
//! one: the row of a call has [`Call::card`] when there is one, beside everything that the plain row says, and a message of a module comes as
//! [`Says::Notice`]. **[`Call::form`] is the height of the row, with or without a card, and it stays for as long as the row is on the
//! screen.** The first batch of a page waits for its cards from the storage, 50 ms at most. Cards are made for the calls on the screen that
//! [`Event::Sees`] names, for twenty on each side, and in the back of the app for none.
//!
//! [`Facts::fonsos`] names all Fonsos that the rows show, so that whoever has their pictures knows which are needed.
//!
//! # Questions
//!
//! A row that names a question says how that stands. Whether it waits for the person is known by the caller, from the list of all
//! computers ([`Event::Waiting`]). How it ended, or that another Fonso has it, is read here with one call for each question, and only for the
//! rows that [`Event::Sees`] names, four at a time. A computer that isn't there is asked for nothing, and the row says only that it
//! was asked.
//!
//! # Leaving, and what isn't leaving
//!
//! The shown chat and the one that was shown before it keep their watch, so going back and forth between two chats changes nothing
//! in them, and the first frame is what stood there. In the back of the app ([`Event::Back`]) nothing is watched, and what is held
//! stays. **A page that only covers the chat isn't leaving it:** a picture, a file or a step that was opened from a row, or the
//! search. [`Event::Covered`] says so, and all that follows is that the chat is drawn less often.
//!
//! # The transcript of a work
//!
//! [`Event::OpenWork`] opens what somebody has written who works for a Fonso. It has the same rows, and the same words grow in it, but it can
//! only be read ([`Facts::whose`]). Nothing of it is kept on the phone, so no [`Order::Load`] and no [`Order::Keep`] comes for it, and
//! nothing is said about messages. **When it's left, it's gone:** its watch is closed, and the chat that was shown before it keeps its own.
//! Only the place where the person has left it is remembered, like that of a chat.
//!
//! # What the person opens over the chat
//!
//! Two pages can lie over the open chat. They read what it holds and never change it, and they ask through the same
//! [`Order`]s and are answered with the same [`Event`]s. When one is closed, whatever it has open is given up, and nothing
//! is asked for it any more. Both are closed when the chat is left or opened anew.
//!
//! - **One step of the work.** [`StepAct::Open`] with the name that the row of a call has ([`Call::call`]). While
//!   [`Chats::is_step_open`], [`Chats::step`] gives the page each time that something of it is new. It holds no long text,
//!   only how many lines each has. The screen fetches the lines that it shows with [`Chats::step_lines`] and
//!   [`Chats::step_lines_before`]. [`Step::page`] is what stands in the place of all that: the page of the tool's maker, or what was said on a
//!   voice call that is over, which is opened in the same way ([`VoiceCall::call`]).
//! - **The search.** [`SearchAct::Open`], and then [`SearchAct::Types`] with each letter. [`Chats::search`] gives it. A tap on a
//!   hit is [`Event::LookFor`] with [`Hit::message`]. The chat lies over the search then, and [`SearchAct::Covered`] says so.
//!
//! In the back of the app both keep what they have and ask for nothing.
//!
//! [`Chats::has_news_behind`] says whether any of them has something to fetch.
//!
//! **The output of a step** comes from two places. The stored one is read with the whole call. While a command runs, or goes
//! on in the background, Agent Foundational Toolkit tells what it prints: at first the last 64 KB, then each further piece. At most 256 KB
//! of that are held, and [`Printing::earlier`] says how much came before. When the stored form takes over, the page stays
//! the same, and [`Printing::shift`] says where a line has gone.
//!
//! **Whatever is missing says so:** [`StepLine::missing`] for a long line, [`What::Lost`] and [`What::Withheld`] in the
//! middle of an output, [`Step::is_shortened`] for arguments, [`Hit::is_cut`] for the words of a hit.
//!
//! # The way of a word
//!
//! ```text
//! bytes -> Follow (what is held) -> Shown (one stretch, up to the pace) -> Making (parts) -> View (rows) -> List (batches)
//! ```
//!
//! `chats` holds the pages and joins the shared parts: the lists, and what each page draws of them. `carrier` brings their questions
//! to the network and the answers back. `page` is one page, `rows` has its rows, what the screen has of them, and the batches.
//! `own` has the person's messages that are still in the outbox, `back` deletes those of other devices that wait (one that was refused goes
//! into the outbox, too, before it's edited or sent again: [`Chats::refused_elsewhere`]; `rest` reads the end of its words where the list
//! has only their beginning), `known` answers what rows ask about other services, `questions` reads how a
//! question ended that a row on the screen names, `why` says
//! why nothing new comes, `cards` joins the calls to the cards of their makers, and `open` reads what was kept.
//!
//! `behind` holds the pages over the chat and hands events on to them: `step` and `search`, and `runner` finds out who runs the
//! chat, which only the search has to know. `asking` keeps their open calls and watches. What is written in Markdown is turned into blocks
//! by `phone-words`, one text for each row, and `rows` keeps it for as long as the row is on the screen.

mod asking;
mod behind;
mod cards;
mod carrier;
mod chats;
mod events;
mod facts;
#[cfg(feature = "fakes")]
pub mod fakes;
mod known;
mod names;
mod open;
mod own;
mod page;
mod questions;
mod rest;
mod rows;
mod runner;
mod search;
mod step;
mod thinking;
mod turn;
mod why;

pub use alfonso_chat::clock::Zone;
pub use alfonso_chat::list::words::held_for_restore;
pub use alfonso_chat::transcript::{FallbackRound, NextModel};
pub use cards::CardJob;
pub use chats::Chats;
pub use events::*;
pub use facts::{
    Admission, AdmissionPage, ApprovalGlances, Edge, Facts, Looking, NamedFonso, Shows, Stops,
    Whose,
};
pub use names::NOT_ANSWERING;
pub use open::{Ready, Recipe};
pub use page::Batch;
pub use phone_display;
pub use phone_words;
pub use rows::*;
pub use search::{Finding, Hit, Search, SearchAct, SearchGap, Speaker};
pub use step::{
    Conversation, Copied, DetailState, End, Field, FileChange, First, Head, How, Origin, PassedOn,
    Printing, SpokenLine, Step, StepAct, StepLine, StepLines, StepPage, Text, TextId, What, Whole,
};
pub use why::Why;
