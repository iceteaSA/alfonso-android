//! The page of one question: a Fonso, the AI partner that works on the person's computer, wants to know something, and the
//! person reads it, answers, asks back, puts it off or dismisses it.
//!
//! [`Question`] is a state machine without a connection, a clock, a thread or a file. It takes what the computers say,
//! what the person does and the time, and says what to do next and what the page shows. Its caller owns the rest. There
//! is one machine for each opened question.
//!
//! # How it's used
//!
//! The caller opens a [`Question`] with everything that is known, calls [`Question::handle`] with each [`Event`] and the
//! time, does the [`Action`]s in their order, and hands [`Question::page`] to the screen when the [`Output`] says that it
//! has changed. It waits for the next event at most until [`Question::wake_at`], and then sends [`Event::Tick`]. When
//! Android has stopped the app for a while, everything that waits is handled first and the `Tick` last.
//!
//! ```
//! use std::sync::Arc;
//! use phone_question::*;
//!
//! let record = r#"{"requestID":"ask-1","question":"Which build?","askedAt":1,"answerKind":"single",
//!     "options":[{"label":"Staging"},{"label":"Production"}]}"#;
//! let studio = ComputerKey::from("key-of-studio");
//! let opening = Opening {
//!     question: "ask-1".into(),
//!     listed: Some(Listed {
//!         computer: studio.clone(),
//!         record: serde_json::value::RawValue::from_string(record.to_owned())?.into(),
//!         moving: false,
//!     }),
//!     sender: None,
//!     around: Around {
//!         computers: vec![Computer {
//!             key: studio,
//!             name: Arc::new(ComputerName { name: "studio".into(), mark: None }),
//!             reach: Reach::Answering,
//!             offers: Offers::ALL,
//!         }],
//!         fonso: None,
//!         recipient: None,
//!         runs: None,
//!     },
//!     kept: None,
//!     decimal_mark: DecimalMark::Point,
//!     in_back: false,
//! };
//! let (mut question, output) = Question::open(opening, Now { steady: 0, real: 1_800_000_000_000 });
//! // The list has it whole. It's read once beside that.
//! assert_eq!(question.page().state, State::Open);
//! assert!(matches!(output.actions[..], [Action::Read { .. }]));
//!
//! // The first tap chooses, the second one sends.
//! let staging = Event::Chose { question: None, option: "Staging".into() };
//! question.handle(staging, Now { steady: 5_000, real: 1_800_000_005_000 });
//! assert_eq!(question.page().armed, Some(Armed::Answer));
//! let page = question.page().number;
//! let output = question.handle(Event::Send { page }, Now { steady: 6_000, real: 1_800_000_006_000 });
//! // What was chosen is kept before anything leaves the phone.
//! let [Action::Keep { .. }, Action::Send { command, .. }] = &output.actions[..] else {
//!     panic!("it sends");
//! };
//! assert_eq!(command.operation(), "ask.persist_answer");
//! assert_eq!(question.page().state, State::Sending);
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # The rules in short
//!
//! - **"Sent" is only said when the recorded answer is the one that went out from here.** Everything else is "not sent",
//!   "already answered" or "nobody knows".
//! - **An answer names the version that the person saw.** A tap names the page that was tapped. If the question has
//!   changed since, nothing is sent, and the page says so.
//! - **What ends the question takes two taps,** the second one half a second after the first and on a page that has asked
//!   for it.
//! - **Nothing is sent a second time by itself.** Whoever sends repeats where that is right. After "nobody knows" the
//!   question is read again, and then the person decides.
//! - **Typed words are never lost.** They're in a field, or among [`Page::own_words`] when there's no field for them any
//!   more, or recorded. They outlive a new version, the end of the question and the end of the app.
//! - **A field is written only when its [number](TextField::number) goes up.**
//! - **What is on its way follows its Fonso.** When that one moves to another computer, whoever sends goes after it. The page
//!   says so after three seconds, and what the person has written stays where it is until it's surely there.
//! - **"No such question" is certain only when no computer can have got it since it was asked.** A question that moves can
//!   have been at the other computer each time.
//! - **The person's notes on the question's document never stay behind in silence.** The page says how many go along before
//!   anything is sent. If they can't go, the answer doesn't go either, until the person has chosen to answer without them.
//! - **Notes on a version that was replaced are counted, too.** They stay with that version and never go with the answer, so the page
//!   says that they're there and which version to open. See [`Page::waiting`].
//! - **An answer goes with exactly the photos that the page shows, or not at all.** Whoever sends brings them first. If they can't
//!   go, everything stands in its fields again, and the photo that was the reason says so. When the question is over, the photos
//!   go and the words stay.
//! - **A page that looks for its question asks nobody while the app is in the back,** and looks at once after the return. In front it
//!   asks every five seconds at first and once a minute later. News about the question, its Fonso or a computer, and everything
//!   that the person does on the page, make it five seconds again.
//! - **A yes to a proposal names the page that showed the whole of it.** When anything of it has changed since, nothing is sent, and
//!   the page says so. What it shows and whether there's a yes at all is decided in `phone-hiring`.
//! - **A row that vanishes says nothing by itself.** The computer is asked before the page says how the question ended.
//! - **Whatever can come back late has a number.** What comes for an old number does nothing.
//!
//! The texts here are private: [`Event`], [`Command`] and [`Page`] show them in `Debug`, so none of the three belongs in a
//! log.
//!
//! # The states, and what leads out of each
//!
//! | State | On | |
//! |---|---|---|
//! | `Looking` | a record: `Open` or `Settled` | every computer says no: `Gone`; one doesn't answer: `Away` |
//! | `Away` | its computer answers: `Open`, `Settled` or `Gone` | |
//! | `Gone` | a list has it again: `Open` | |
//! | `Open` | the second tap: `Sending` | a closed record: `Settled`; every computer says no: `Gone` |
//! | `Sending` | our answer is recorded, or there's another end: `Settled` | refused, surely not sent, or a new version: `Open`; nobody knows: `Unsure` |
//! | `Unsure` | a reading or a row shows the end: `Settled` | still open: `Open`; every computer says no: `Gone` |
//! | `Settled` | a higher revision that is open: `Open` | |
//!
//! Asking back, putting off and dismissing leave the state as it is while they're on their way. [`Can`] says
//! [`NotYet::Busy`] meanwhile.
//!
//! # A question that went to another Fonso
//!
//! A Fonso that was hired by another one asks its head first. The person can read such a question, and [`Page::recipient`] says who
//! answers it. Nothing is offered, and whatever the person taps does nothing. No list has it, so an open page reads it again now
//! and then. That's how it learns of the answer, and also that the question was passed on to the person: from then on it's an ordinary
//! one.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `record` reads the question, `form` has the rules of a form, `half` what is
//! typed and not sent. `machine` has the events, `taps` what is sent and how it ends, `look` the search for the question,
//! `notes` and `photos` what goes along with an answer, `hiring` the yes and the no to a proposal, and `show` builds the page. `wire` writes the requests and reads the replies.
//! `outcome` is for others: how a question stands, for a row that only names it.

mod again;
mod answer;
mod events;
mod form;
mod half;
mod hiring;
mod limits;
mod look;
mod machine;
mod notes;
mod outcome;
mod page;
mod photos;
mod record;
mod review_news;
mod show;
mod spoken;
mod taps;
mod turn;
mod wire;

pub use again::{AgainAction, AgainBlocked, ClosedActions, EarlierOutcome, Previous, ReopenedBy};
pub use answer::{Answer, Given};
pub use events::{
    Action, AnswerError, Around, Command, Computer, DecimalMark, Event, Field, HalfWritten, Listed,
    NotSent, NotesAre, NotesNow, NotesWaiting, Offers, Opening, Progress, ReadEnd, ReadingId,
    Recorded, TapEnd, TapId,
};
pub use machine::{Output, Question};
pub use outcome::{NotARecord, Outcome, OutcomeRecipient, OutcomeStands};
pub use page::{
    About, Along, AnsweredBy, Answering, Armed, AskedBy, Attachment, AttachmentKind,
    AttachmentNews, Can, Canceled, CannotAnswer, ChosenBy, DocumentNotes, EarlierNotes, Entry,
    FormField, FormOption, FormRow, HowFar, Kept, Leaves, NoPhoto, NotYet, Notice, Opens,
    OptionRow, OwnWords, OwnWordsFor, Page, PhotoProblem, PhotoRow, Photos, Problem,
    QuestionReviewNews, QuestionText, Recipient, RecordedAnswer, RecordedItem, RecordedWhole,
    ReviewedDocument, Round, Says, Sending, Settled, Silence, Speaker, State, TextField,
    WaitingNotes, Way, What, Who, Why,
};

pub use photos::{KeptPhotos, Photo, PhotosOf};
pub use spoken::{Said, SpokenInto};

pub use phone_hiring::{Names, Proposal, ProposalPage};

/// The types of the crates below that the events and the page are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId};
pub use phone_notes::{Count, Problem as NotesProblem, ReviewId, RunsOn, VerdictEnd, WithAnAnswer};
pub use phone_views::{Asker, ComputerName, Now, Picture, Reach};
pub use phone_voice::RecordingId;
pub use phone_wire::Json;
