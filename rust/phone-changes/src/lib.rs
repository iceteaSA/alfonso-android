//! Decides how a change that the person makes gets to its computer, what happens when nobody knows whether it arrived, and
//! what the person hears of it.
//!
//! Answers get lost. The computer may have done what the person wanted, and the phone doesn't know it. For each kind of
//! tap another thing is right then: do it again, look how it stands, or say honestly that nobody can know. **Nothing runs
//! twice that mustn't, and "done" is only said when it is.**
//!
//! [`Changes`] is a state machine without a connection, a clock, a thread or a file. It takes what the person did, what
//! came back and the time, and says what to do next. Its caller owns the rest. It has five parts:
//!
//! - **The lanes:** which changes for one computer wait for each other. Each send has an [`Order`], and the client library
//!   keeps it. The names of all lanes stand in `lanes`, also those of what other crates send, such as messages.
//! - **The taps:** from a [`Command`] to exactly one [`Reply`].
//! - **The vault's answers:** a [`VaultYes`] that one computer's vault has to grant before another one's card hears of it.
//! - **The hires:** a [`Hire`] goes out again with the same bytes until its computer has said what became of it, also at the next
//!   start of the app.
//! - **The [`Owed`] things:** small ones that a computer only has to hear some time.
//!
//! # How it's used
//!
//! At its start the app gives what the store has kept to [`Changes::start`], and what was sealed follows in an
//! [`Event::VaultFound`], an [`Event::HiresFound`] and an [`Event::RecordsFound`] once the key is there. From then on it calls [`Changes::handle`]
//! with each [`Event`] and the time, and does the [`Action`]s in their order. It waits for the next event at most until
//! [`Changes::wake_at`], and then sends [`Event::Tick`]. When Android has stopped the app for a while, everything that
//! waits is handled first and the `Tick` last.
//!
//! ```
//! use phone_changes::{
//!     Action, Answer, Changes, Command, CommandId, ComputerId, Done, End, Event, Found, Given, Now, Outcome, Stop, Tap,
//! };
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000, lasting: 1_800_000_000_000 };
//! let (mut changes, actions) = Changes::start(Found::default(), now);
//! assert!(actions.is_empty());
//! let computer = ComputerId(1);
//! changes.handle(Event::SessionUp(computer), now);
//!
//! let tap = Tap::Stop(Stop { harness: "broca".into(), session: "ses_1".into(), run: "run_7".into() });
//! let id = CommandId(5);
//! let actions = changes.handle(Event::Tap(Command { id, computer, given: Given::First, tap, until: None }), now);
//! // Nothing goes out before the line of the command is on the storage.
//! assert!(matches!(actions[..], [Action::StoreLine { .. }]));
//! let actions = changes.handle(Event::LineStored(id), now);
//! let [Action::Send { change, .. }] = actions[..] else {
//!     panic!("it goes out");
//! };
//!
//! let answer = Answer::Body(br#"{"result":{"runId":"run_7","state":"stopped"}}"#.to_vec());
//! let actions = changes.handle(Event::Ended(change, Outcome::Ran(answer)), now);
//! let [Action::Reply(reply)] = &actions[..] else {
//!     panic!("the person hears of it");
//! };
//! assert_eq!(reply.end, End::Done(Done::Stopped { was_running: true }));
//! assert_eq!(changes.wake_at(), None);
//! ```
//!
//! # The rules in short
//!
//! - **Everything goes to the library at once, and nothing waits here for something else.** The one exception are the small
//!   things that are only owed: one after the other, because they rest together after a lost answer. Of these, where the person is
//!   waits only for an earlier word about it.
//! - **A change that hasn't had its turn when its time is over was never sent.** The library reports that as "didn't run".
//! - **A line before the first byte.** [`Action::Send`] for a tap comes only after [`Event::LineStored`].
//! - **A doubt stays.** When the end of one send isn't known, no later "it didn't run" makes it "not sent" again.
//! - **A look isn't a change.** It has no order.
//! - **A command can have a last moment** ([`Command::until`]). From then on no send of it begins, whatever else holds.
//! - **A refusal after a doubt is no proof,** unless it's about the thing itself: a computer can refuse a repeat before it
//!   sees that it has done the first one.
//! - **A tap follows its Fonso.** While a Fonso moves to another computer, the old one refuses, and afterwards it knows
//!   nothing any more. The same request then goes again there, or to the new computer, for three minutes at most. "Not
//!   found" is only believed of the computer that runs the Fonso.
//! - **Nothing goes without its photos.** They are brought to the computer first, and once more to the next one.
//! - **A tap can be taken back** as long as nothing of it is out or in doubt: an answer, a question back, a dismissal.
//! - **One hold uses one saved reset.** A repeat is the same request at the same computer, and no other computer is asked for the
//!   account while nobody knows what became of the last one. After a day the request isn't repeated any more.
//! - **A yes to a vault never changes.** The same bytes go each time, and there's no second envelope while the first may
//!   count. "Nothing was allowed" is only said when that's certain.
//! - **Two changes go again by themselves after a doubt, for as long as it takes: a hire and [signed records](Records).** Their
//!   bytes never change, and the computer does nothing a second time, however often they go.
//! - **Nothing waits without a moment at which it ends.** `limits` has every span.
//!
//! # The table of taps
//!
//! It stands in `table`, one entry for each kind. A kind without an entry doesn't compile. A new one needs its entry, its
//! type with what the entry names, and a line in the tests for each recorded answer.
//!
//! | After a doubt | Kinds |
//! |---|---|
//! | the same again, while the time lasts | the rooms, unmuting; stopping a reply, three times in all |
//! | look, and once more if it isn't done | an answer, a dismissal, "keep for later", do not disturb, sleep, stopping a move to another harness |
//! | look, and never a second time | a clarification, applying a waiting plan, starting a move to another harness |
//! | the same again under its id, for five and a half minutes; after a start never | running a command |
//! | say that it may have run | answering an approval |
//! | leave it to its page, which reads the thing | revoking a permission, a change of a feature |
//! | the person repeats it, and until then nothing else goes for the same thing | using a saved reset |
//!
//! **A service that can know more in a moment is asked again.** It stops a whole chat, for example, and the reply is still ending. Then the
//! same command goes up to three times more within seven seconds, and the last answer counts. Nobody hears of it before that. When one of
//! these answers is lost, it's a doubt like any other.
//!
//! A refusal that names a wait is tried again after it. **One isn't:** a room that the computer can't make yet, because the person
//! decides about that. And after a start, a tap that never went out goes only if it does no harm then, see `AfterAStart`.
//!
//! **A doubt has several causes, and no rule here asks for them:**
//!
//! - The computer hasn't answered in time, or the connection was lost and hasn't come back in time. The change may still be running.
//!   The library goes on asking, and lets the next one of the same [`Order`] go only when this one has really ended. So "the same
//!   again" and "once more" never run beside the first one there. The kinds without an order name one reply or one version of a
//!   question, so they do no harm beside it. What the library finds out later it tells nobody. That's why a look comes at once and
//!   doesn't wait for it.
//! - The computer has no end of it and isn't working on it. Then nothing more comes, and what a look shows as not done would stay so.
//!   But an older computer says the same of a change that still runs, and nobody can tell the two apart. So a clarification
//!   doesn't go a second time here either. A command does: its service keeps the answer under the id, and gives a repeat that one, or
//!   says that the first is still running.
//!
//! **An answer that was left out because of its length is another thing** ([`Outcome::LeftOut`]): the change has run. No tap goes again
//! then, because an answer that was too long once would be too long again. Those with a look are looked at, and one that isn't done
//! was refused. The others end as after a doubt. A repeat only makes sense where the second answer is a short one: a [`VaultYes`]
//! and its card go once more, because their computer does nothing a second time and says in a word that it has them already.
//! The library also ends one that has run in this way when this phone never writes its answer down and lost it with the connection. Nothing
//! that goes through here has such an answer.
//!
//! # The way through the crate
//!
//! `events` and `ends` are what goes in and out. `table` has the kinds, and `questions`, `approve`, `stop`, `dnd`, `rooms`,
//! `commands`, `plan`, `harness`, `revoke`, `resets` and `feature` what is special about each. `reading` says what an answer means.
//! `lanes`, `taps`, `vault`, `records`, `hire` and `owed` are the six parts, and `machine` joins them. In `taps`, `moves` is
//! about a Fonso that moves in the middle of a tap, and `photos` about what has to be there before one goes.

mod all_read;
mod approve;
mod commands;
mod dnd;
mod ends;
mod events;
mod feature;
mod harness;
mod hire;
mod lanes;
mod limits;
mod machine;
mod owed;
mod plan;
mod publish_permission;
mod questions;
mod reading;
mod resets;
mod revoke;
mod rooms;
mod signed;
mod stop;
mod table;
mod taps;
mod turn;
mod vault;
mod words;

pub use all_read::{AllRead, HowRead};
pub use approve::Approve;
pub use commands::{LastRun, RunCommand, Unmute};
pub use dnd::{ClearDnd, SetDnd, Whom};
pub use ends::{Done, End, Problem, QuestionNow, QuestionState, Refused, Reply, RunState, Why};
pub use events::{
    Action, Answer, Call, ChangeId, Command, CommandId, ComputerId, Event, Given, LookId, Millis,
    NotBrought, Now, Outcome, Progress, Runs, StorageTrouble, Ticket, Untold, WhyNot,
};
pub use feature::OfAFeature;
pub use harness::{EarlierMove, Model, StartMove, StopMove};
pub use hire::{Hire, HireLine};
pub use lanes::Order;
pub use machine::{Changes, Found, FoundLine};
pub use owed::{CardAnswer, Gone, HereHeard, KeysHeard, MuteScope, MuteTime, Owed, OwedLine};
/// Where a person is.
pub use phone_wire::PersonIs;
/// The saved reset that a person wants to use.
pub use phone_wire::SavedReset;
pub use plan::{ApplyPlan, When};
pub use publish_permission::PublishPermission;
pub use questions::{
    AgainQuestion, AnswerQuestion, Answers, Choice, Clarify, Dismiss, FormAnswer, Keep,
    KeepForLater, Notes, Photo,
};
pub use resets::{
    MayUse, OpenReset, OpenResets, ResetState, UseSavedReset, reading_after_question,
};
pub use revoke::Revoke;
pub use rooms::{AgreeToPost, CreateRoom, EndRoom, Invite, Leave, Member, Remove};
pub use signed_answers::{
    Card, NotGranted, Records, RecordsLine, RecordsState, Said, VaultCall, VaultEnd, VaultState,
    VaultYes,
};
pub use stop::Stop;
pub use table::{Kind, Tap};
pub use vault::VaultLine;
pub use words::Words;
