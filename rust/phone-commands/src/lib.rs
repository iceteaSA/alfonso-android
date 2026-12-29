//! Commands with `/` in the message field of a chat.
//!
//! The services of a computer can do things in a chat, for example summarize its history. The person types `/`, chooses one, sees what
//! it would do, and runs it. Nothing of it goes to the Fonso as a message.
//!
//! [`Commands`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what a computer
//! said and the time, and says what to do next and what the page shows. Its caller owns the rest. There are no sentences either: what
//! comes out are codes, numbers and the words of the services. Three rules stand above everything else:
//!
//! 1. **What runs is what the preview on the screen has shown.** A run carries the values and the version of that preview. While a newer
//!    one is on its way, there's nothing to press.
//! 2. **One press runs once.** It has one number, and only a press of the person makes a run.
//! 3. **An end is told as its service says it.** "Taken" isn't "done", a word that isn't known is no success, and "nobody knows" is
//!    said when nobody knows.
//!
//! # How it's used
//!
//! There's one [`Commands`] for the whole life of the app. It begins with what [`Order::Keep`] has kept. The caller gives it each
//! [`Event`] with the time, does the [`Order`]s in their order, and shows [`Commands::page`] when it differs from the last one. It waits
//! for the next event at most until [`Commands::wake_at`], and then sends [`Event::Tick`]. When Android has stopped the app for a while,
//! everything that waits is handled first and the `Tick` last.
//!
//! ```
//! use phone_commands::*;
//!
//! let mut now = Now { steady: 0, real: 1_800_000_000_000 };
//! let (mut commands, _) = Commands::start(Vec::new(), '.', now);
//! let chat = Chat { computer: "studio".into(), harness: "broca".into(), session: "ses_1".into() };
//! commands.handle(Event::Session("studio".into(), true), now);
//! commands.handle(Event::Open(chat), now);
//!
//! // Somebody has to answer what is asked. Here it's always the same three answers.
//! let answers = |orders: Vec<Order>| orders.into_iter().find_map(|order| {
//!     let Order::Ask(ask) = order else { return None };
//!     let body: &[u8] = match ask.operation {
//!         "session.details" => br#"{"subject": {"runner": "broca", "harness": "broca", "session": "ses_1"}}"#,
//!         "commands.list" => br#"{"commands": [{"module": "garden", "command": {"id": "water", "title": "Water the garden",
//!             "summary": "Opens the tap.", "subject": "session", "args": [], "effects": ["reversible"], "run": {}}}]}"#,
//!         _ => br#"{"version": "v1", "available": true, "facts": [{"label": "Beds", "value": 3}]}"#,
//!     };
//!     Some(Event::Heard(ask.id, Came::Answer(body.to_vec())))
//! });
//! let mut orders = commands.handle(Event::Draft { text: "/wa".into(), has_more: false }, now);
//! while let Some(answer) = answers(orders) {
//!     orders = commands.handle(answer, now);
//! }
//! let row = commands.page().list.remove(0);
//! assert_eq!(row.title, "Water the garden");
//!
//! let orders = commands.handle(Event::Pick(row.key), now);
//! commands.handle(answers(orders).unwrap(), now);
//! let card = commands.page().card.unwrap();
//! let shown = card.preview.shown.unwrap();
//! assert_eq!(shown.facts[0].text.as_deref(), Some("3"));
//! assert!(card.run.unwrap().is_on);
//!
//! now.steady += 5_000;
//! let press = Event::Press { id: PressId(7), seen: shown.id, held: false };
//! let orders = commands.handle(press, now);
//! let [Order::Keep(_), Order::Run(run)] = &orders[..] else { panic!("it runs") };
//! assert_eq!((run.press, &run.preview[..]), (PressId(7), "v1"));
//!
//! let end = RunEnd::Answered(br#"{"outcome": "applied"}"#.to_vec());
//! commands.handle(Event::Ended(PressId(7), end), now);
//! assert_eq!(commands.page().end.unwrap().how, How::Applied);
//! ```
//!
//! # The list
//!
//! What a chat's commands are about has three names, and Chat Views gives them in the chat's details. They're handed on as they came:
//! one of them is a name that the app doesn't know. A chat without them has no commands. The list is read when the chat itself has
//! everything, or when somebody types `/` before that. It's kept as long as the chat is open, and read anew when its Fonso
//! [moves](Event::Moved).
//!
//! A command counts when it's for a chat and the card can show all of its values. One value that this version can't show is
//! no trouble as long as it has a default, which then stands. An effect that isn't known takes the button away and leaves the preview.
//!
//! # The previews
//!
//! | A preview is read | Meanwhile |
//! |---|---|
//! | when the card opens | there is none |
//! | 400 ms after the last change of a value | there is none, because the last one was about other values |
//! | when the person or the connection comes back | the last one stays, and can't be run |
//! | after "things have changed", "not ready yet" and "the reply hasn't ended yet" | there is none |
//! | after a press, when the last one is older than a minute | the last one stays |
//!
//! Only the last one that was asked for counts. An answer to an earlier one is thrown away, whenever it comes. After a press on an old
//! one, the run goes on by itself when the new one looks the same. Otherwise the new one stands there, and the person presses again.
//!
//! # The way of a run
//!
//! ```text
//! rests ─ press ─┬─ an old preview is read once more ─┬─ Android checks the person ─ out ─┬─ an end
//!   ▲            └────────────────────────────────────┘                                   ├─ a summary goes on
//!   └── nothing has gone out: other facts, no answer, nobody checked                      └─ nothing ran: rests
//! ```
//!
//! From [`Order::Run`] on, the rules for changes have it: `phone-changes` writes it down, sends it, and sends the same again under its
//! number when that can't do harm. They also ask again for a few seconds when the service says that the reply is still ending, or that it
//! doesn't know yet what has happened. Until then the card only says that the command runs. Its reply becomes one [`Event::Ended`]:
//!
//! | `phone_changes::End` | [`RunEnd`] |
//! |---|---|
//! | `Done`, `Refused` with a code | the last answer that has come: [`Answered`](RunEnd::Answered) or [`Refused`](RunEnd::Refused) |
//! | `Refused` by the storage | [`NotStored`](RunEnd::NotStored) |
//! | `NotSent` | [`NotSent`](RunEnd::NotSent) |
//! | `MaybeArrived` | [`Open`](RunEnd::Open), with the body of the last answer if that was one |
//!
//! While a run is out, its card stays, and comes back when the person leaves the chat and opens it again. The end of a run that nobody
//! was there to see is kept for ten minutes. A new start only [looks](Order::Look) what became of a run, once, and never sends it again.
//!
//! # A summary
//!
//! Summarizing a chat's history takes minutes, and Magic Context tells how far it is in its section `summarizer`. This crate says
//! [whether it wants that read](Commands::wants_summary) and doesn't read it by itself, because the page behind the chat shows it, too.
//! The card shows an end only when it can be the end of this summary: that of an earlier one stays readable for a while.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `machine` holds everything, `open` the chat that is open, and `card` the way from the
//! first preview to the end of a run. `list` filters, `values` knows what the person has changed, and `press` how a command is run.
//! `wire` and `reply` read what a computer has sent, `facts` words it with the shared library, and `summary` has the section of Magic
//! Context. `limits` has every span of time.

mod card;
mod events;
mod facts;
mod json;
mod limits;
mod list;
mod machine;
mod open;
mod page;
mod press;
mod reply;
mod summary;
mod turn;
mod values;
mod wire;

pub use events::{
    Ask, AskId, Came, Chat, Checked, CommandKey, Event, Given, Kept, Millis, Now, Order, PressId,
    PreviewId, Run, RunEnd,
};
pub use facts::{Fact, FactKind, Figure, Table, TableRow};
pub use machine::{Commands, SummaryWish};
pub use page::{
    Card, ChoiceOption, Doing, Ended, Field, How, ListRow, Notice, OpenRun, Opens, OpensKind, Page,
    Preview, PreviewState, Row, RunButton, Shown, WhyNothing,
};
pub use press::{HOLD, HowPressed};
pub use summary::{Summary, SummaryStep};

/// How a [`Fact`] looks. The shared library decides it.
pub use occipital_lang::Tone;
