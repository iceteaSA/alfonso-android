//! The cards that a tool's maker draws for its calls: a row in the chat, and a page behind it.
//!
//! Whoever makes a tool can say how a call of it looks. A search says "12 matches in 4 files", and an edit has a page with the
//! changed lines. This crate decides which card draws which call, what of it is asked for and kept, and makes finished lists
//! of it that a screen can draw. **A card shows more than the plain row, never less, and never something that the computer
//! hasn't recorded. A row on the screen never changes its height.** When anything about a card is wrong or unknown, the plain
//! row or page stands there, without a word.
//!
//! [`Cards`] is a state machine without a connection, a clock, a thread or a file. It takes what has happened and the time, and
//! says what to do next. Its caller owns the rest.
//!
//! # How it's used
//!
//! At its start the app gives the names of what the store holds to [`Cards::start`]. From then on it calls [`Cards::handle`]
//! with each [`Event`] and the time, and does the [`Action`]s in their order. It waits for the next event at most until
//! [`Cards::wake_at`], and then sends [`Event::Tick`].
//!
//! ```
//! use std::sync::Arc;
//! use phone_display::*;
//! use phone_merge::ComputerKey;
//! use phone_views::Now;
//! use serde_json::{Value, json};
//!
//! # fn body(file: &str) -> Body {
//! #     let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/phone-reader-tool-live-v2/");
//! #     Body(std::fs::read(format!("{folder}{file}.json")).unwrap())
//! # }
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let (mut cards, _) = Cards::start(Found::default(), now);
//! let studio = ComputerKey::from("key-of-studio");
//! cards.handle(Event::Answers(studio.clone()), now);
//!
//! // The person opens a chat with one call that runs.
//! let chat = ChatId("a chat".into());
//! // As the entry of the call says it: the tool, a checksum of what it takes, and a version.
//! let pin: Pin = "tp1:bash:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb:1".into();
//! let opening = Opening {
//!     chat: chat.clone(),
//!     computer: Some(studio),
//!     pins: vec![pin.clone()],
//!     previews: true,
//! };
//! let actions = cards.handle(Event::Opened(opening), now);
//! // Nothing of it is in the store, so the chat can be drawn at once, and the computer is asked.
//! let [Action::Ask { question, .. }, Action::Ready(_)] = &actions[..] else { panic!("{actions:?}") };
//!
//! let call = Call {
//!     input: Some(Arc::new(json!({ "command": "cargo test" }))),
//!     runs: true,
//!     ..Call::default()
//! };
//! let mut want = Want {
//!     name: "the call".into(),
//!     pin: Some(pin),
//!     call: Arc::new(call.clone()),
//!     on_screen: true,
//! };
//! let actions = cards.handle(Event::Rows(chat.clone(), vec![want.clone()]), now);
//! let [Action::Show { row, .. }] = &actions[..] else { panic!("{actions:?}") };
//! assert_eq!(row.card, None);
//! let height = row.form;
//!
//! // The view names two templates.
//! let actions = cards.handle(Event::Answered(*question, Some(body("02-views"))), now);
//! let [Action::KeepView(_), Action::Ask { question, .. }, _] = &actions[..] else { panic!("{actions:?}") };
//!
//! // With the first of them, the row gets its card, and keeps its height.
//! let actions = cards.handle(Event::Answered(*question, Some(body("12-template-row"))), now);
//! let [Action::KeepTemplate(..), Action::Show { row, .. }] = &actions[..] else { panic!("{actions:?}") };
//! let Some(card) = &row.card else { panic!("{row:?}") };
//! assert_eq!((&*card.title, &card.end, row.form), ("cargo test", &None, height));
//!
//! // It ends.
//! want.call = Arc::new(Call {
//!     runs: false,
//!     end: Some(End::Answered { failed: false }),
//!     record: Some(Arc::new(json!({ "exitCode": 0, "outcome": "success" }))),
//!     ..call
//! });
//! let actions = cards.handle(Event::Rows(chat, vec![want]), now);
//! let [Action::Show { row, .. }] = &actions[..] else { panic!("{actions:?}") };
//! let Some(card) = &row.card else { panic!("{row:?}") };
//! let end = card.end.as_ref().unwrap();
//! assert_eq!(end.parts[0].shows, Shows::Badge { text: "Done".into(), tone: Tone::Plain });
//! ```
//!
//! # The rules in short
//!
//! **What is asked for.** Every pin of a chat once since the chat was opened, with the revision that the phone has, so that a
//! card that got better comes along. 64 pins stand in a question, and a computer has one such question at a time. Then the
//! templates that the phone doesn't have, four at a time and those of the rows first. What is on its way isn't asked for
//! again, also not at another computer. What a computer couldn't give is asked for again in its next session, or when a chat
//! is opened.
//!
//! **What is kept.** A pin names its view for good, and a digest its template. So both go into the store and stay there. Only
//! a better view takes the place of the old one, once its templates are here. Beyond 256 views, the longest unused go. In
//! memory is what the open chats need, 4 MB of templates at most.
//!
//! **Which card a row has.**
//!
//! 1. A template's bytes have to be those that its digest names, and pass the check that the computers make, too. Then it
//!    draws every call of its pin.
//! 2. A row's height is one line and a box of up to three lines below it. The box comes from what the template says around the
//!    content, so it's there before the content, and also when the content never comes.
//! 3. While a row is on the screen, its height stays, and so does the template that it has. A plain row can still get its card
//!    if that fits into its height; the box below is left out for that.
//! 4. A row with a card that suddenly can't be made shows the plain words in the same height.
//!
//! **What a card may say.**
//!
//! - How a call stands comes from its result, or from the word of the runner or of the maker that it runs. For a call of which
//!   nobody says either, there's the plain row.
//! - Without a result, a template doesn't see the record, unless that says that the call waits. The place at the end of the
//!   line belongs to the plain row's word then.
//! - A call that failed has a red sign, whatever its maker thinks.
//! - Long texts are cut, and signs that nobody can see are written as codes. A link in words is only its words. A tap opens the
//!   app's own pages, and only those that can be opened now.
//! - A part that isn't known here makes the whole card the plain one.
//!
//! **Which page a call has.** The one that the tool's maker has drawn. Without one it's the page that all our apps have for this tool,
//! if they have one: a shared crate says what it shows, and it becomes the same parts as a maker's page. Commands, read files and
//! changes aren't among these, because the app has pages of its own for them. Everything else has the plain page. While something
//! is on its way that decides this, the answer is [`Page::Comes`], and **a page of such a tool never becomes one of another kind.**
//!
//! **Notices.** A message that a module has sent to the chat can have a view, too, with its data in the place of a call's
//! arguments ([`Call::is_notice`]). It has arrived, so it has no phase and no result. Everything else is the same.
//! Such a message about a voice call that is over isn't for this crate: the shared rules of the chat have a card for it.
//!
//! **What is made when.** All rows on the screen at once, and then those of the 20 calls on each side, at most eight in one turn.
//! A row is made again when its call has changed and not otherwise. A word of a reply is no event here.
//!
//! # What the caller has to do
//!
//! - **The plain row** stays the caller's. A row has it when [`Row::card`] is `None`. A card leaves parts of it to the caller,
//!   too: the word or the spinner at the end of the line if [`RowCard::end`] is `None`, its text below if [`RowCard::below`]
//!   is `None`, how long the call took, and whether its result was dropped. Both kinds of row are drawn in the height that
//!   [`Row::form`] says.
//! - **The rows.** Send [`Event::Rows`] when the entries on the screen, near it, or in one of these calls have changed. Keep
//!   what [`Action::Show`] says for each call. Take the same `Arc` for a call that is the same: that saves comparing it.
//! - **The start of a chat.** Send [`Event::Opened`] with its pins, then its first rows, and draw it after [`Action::Ready`].
//!   That takes 50 ms at most.
//! - **The page.** Send all that is known of the call with [`Event::Page`], and again when more is known. Detail, live output
//!   and what the view declares to be read are questions of their own, which this crate doesn't ask. [`Action::PageNeeds`] says
//!   which of them the page reads, and [`PageCall::rest`] is how they stand: by it an empty place on the page says that
//!   something comes, or that it wasn't kept. [`PageCall::tool`] is for the tools whose makers have drawn no page. The head of the page names the tool as Service Connections names it, and never as
//!   the card does.
//! - **The store.** Two tables: views with their pin, revision, two digests, moment of the last use and body, and templates
//!   with their digest and bytes. [`Found`] has everything but the bodies and the bytes. Any number that rises with each use
//!   will do for the moment. Reading and writing may fail: what isn't there is asked for again.
//! - **The computers.** Send [`Event::Answers`] for each new session, also when the old one wasn't missed, and
//!   [`Event::Silent`] when there is none, or [`Event::AllSilent`] when that's so for all of them. Each [`Action::Ask`] gets one
//!   [`Event::Answered`]. A refusal is a `None`.
//!
//! # The way through the crate
//!
//! What parts there are, and what may stand in them, is written in the catalog of `cortexkit-occipital-lang`
//! (`catalog/catalog-v1.json` and `catalog-tool-v1.1.json`).
//!
//! `events` is what goes in and out, `card` what a screen draws, and `facts` a call and what a template sees of it. `reply`
//! writes the questions and reads the answers, `asks` decides who is asked, and `shelf` has the views and templates.
//! `template` checks one and lets the library make a tree with it. `parts`, `row` and `page` make flat lists of the tree,
//! `tool` says which calls have a page although no maker has drawn one, and `built` makes the same list of what the shared crate says.
//! `fonsos` finds the Fonsos in such a list, `seen` makes a stranger's texts fit for the screen, and `opens` says what a
//! tap leads to. `rows` knows which row has which card, `machine` joins them, and `limits` has every number.

// The tests in this crate share their helpers with those outside of it, which name the crate.
#[cfg(test)]
extern crate self as phone_display;

mod asks;
mod built;
mod card;
mod events;
mod facts;
mod fonsos;
mod limits;
mod machine;
mod opens;
mod page;
mod parts;
mod reply;
mod row;
mod rows;
#[cfg(test)]
mod samples;
mod seen;
mod shelf;
#[cfg(test)]
mod strange;
mod template;
mod tool;
mod turn;
mod written;

pub use card::*;
pub use events::{
    Action, Ask, Body, CallName, ChatId, Digest, Event, KeptView, Opening, Pin, QuestionId, Stored,
    Want,
};
pub use facts::{Answer, Call, End, Media, Needs, PageCall, Rest, ToolCall};
pub use fonsos::fonsos_in;
pub use machine::Cards;
// They are in what goes in and out here, so whoever uses this crate needs them.
pub use opens::{CallFile, CallOrigin, CanOpen, FileReader, Opens, Spot, Works, file_to_open};
pub use phone_merge::ComputerKey;
pub use phone_views::Now;
pub use shelf::{Found, FoundView};
pub use written::WordContext;
