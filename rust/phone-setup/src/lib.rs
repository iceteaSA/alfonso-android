//! The page behind the chat with a Fonso: with whom it works, and what it runs on.
//!
//! A Fonso is an AI partner on a person's computer. The page to the left of its board says what it has done; this one says what it
//! is. The person sees its team, the program and the model that run it, a new plan that waits, a move to another program, and
//! whether it's quiet or asleep, and can change some of that. The tab "Context" of the same page isn't here.
//!
//! **Three promises:**
//!
//! 1. **Nothing is applied that wasn't on the screen.** A tap on a plan carries that plan's number. A yes to a move belongs to one
//!    question, and a question whose words change is another one.
//! 2. **A move is never started twice.** Each yes leaves this crate once, whatever becomes of its answer.
//! 3. **The page never says how something ended before its computer has said so.** After each tap the plan or the move is read
//!    anew, and what the page says is what that reading says.
//!
//! The crate has no connection, clock, thread, storage or sentence. There's one [`Setup`] for the whole life of the app. It takes
//! an [`Event`] with the time and gives [`Order`]s; what the screen shows is its [`Page`].
//!
//! ```
//! use phone_setup::*;
//!
//! let now = |steady| Now { steady, real: 1_800_000_000_000 + steady };
//! let studio = ComputerKey::from("the key of studio");
//! let mut setup = Setup::new();
//! setup.handle(Event::Computer(studio.clone(), Standing::Here { lacks: vec![] }), now(0));
//! let fonso = Fonso { id: "ag_fay".into(), name: Some("Fay".into()), on: Some(studio), row: None, is_leaving: false };
//! setup.handle(Event::Fonsos([fonso].into()), now(0));
//!
//! // The page opens. It rests a moment before anything is read.
//! let front = Front { fonso: "ag_fay".into(), place: Place::Setup };
//! assert!(setup.handle(Event::Front(Some(front)), now(0)).is_empty());
//! let orders = setup.handle(Event::Tick, now(setup.wake_at().unwrap()));
//! let plan = orders.iter().find_map(|order| match order {
//!     Order::Read { id, call, .. } if call.operation == "runner_head.pending_changes" => Some(*id),
//!     _ => None,
//! });
//! let answer = br#"{"agent_id": "ag_fay", "pending": true, "generation": 7, "apply_mode": "free_points",
//!     "next_view_supported": true, "tools_added": ["search"], "tools_changed": [], "tools_removed": []}"#;
//! setup.handle(Event::Read(plan.unwrap(), Came::Answer(answer.to_vec())), now(400));
//! assert_eq!(setup.page().unwrap().setup.plan, Some(PlanRow::Waits));
//!
//! // The person looks at the plan and has it applied.
//! let _ = setup.handle(Event::OpenPlan, now(500));
//! let Some(PlanSheet::Waits(plan)) = setup.page().unwrap().setup.plan_sheet else { panic!("a plan") };
//! assert_eq!(plan.buttons, [ApplyButton::AtReduction, ApplyButton::Now]);
//! let tap = Event::Apply { generation: plan.generation.unwrap(), when: plan.buttons[1].when() };
//! let orders = setup.handle(tap, now(600));
//! assert!(matches!(&orders[..], [Order::Tap { tap: Tap::ApplyPlan { generation: 7, .. }, .. }]));
//! ```
//!
//! # When it's read
//!
//! | When | What |
//! |---|---|
//! | the page has rested in front for 300 ms | the details; for "Setup" also the plan, the harnesses to move to unless something moves, and the state of the last move |
//! | the Fonso's row in the list is different | the same, ten seconds after the last time at the earliest |
//! | a sheet is opened, a tap has ended, or the person asks | what belongs to it, at once |
//! | "Setup" is in front and something moves, or the chat is and the list says so | the watch of the move |
//! | that watch isn't offered, has ended, or hasn't said anything yet | the state of the move every five seconds |
//! | the details stand, and "Team" is in front | the purposes of the others in the project, one after the other, ten at most |
//! | a model list for the move says its program is still starting | that list every ten seconds, while the model sheet is open and in front |
//! | no page is in front | nothing |
//!
//! What a computer doesn't offer isn't asked for again until its next session. The last three Fonsos stay in memory.
//!
//! # The rules in short
//!
//! - **The details count more than the list of Fonsos,** because they were asked for, also in what they leave out. For the plan the
//!   list wins as soon as it says something else than when the plan was read: then the buttons rest until it was read again.
//! - **A refusal with `pending_changed`** brings the new plan onto the sheet, with a word that says so. Nothing goes out until the
//!   person taps again.
//! - **A notice is on the screen when the screen says so** ([`Event::NoticeShown`]). Before that there's no yes. After every yes
//!   that came to nothing there's a new question, and its notice has to be shown again.
//! - **"Try again" at a stuck move** claims no notice.
//! - **What can't be read isn't offered:** a harness whose notice or whose word about the older messages isn't understood can't be
//!   chosen.
//! - **On another computer everything about the plan and the move begins anew,** and an end of a tap that went to the old one is
//!   ignored.
//! - **The end of a move is shown** if it moved while somebody was on the page, or if it was started here. The one of last week
//!   isn't news.
//! - **A change of "Do not disturb" or "Sleep" that the computer has taken** is shown at once, and after ten seconds or with the next
//!   change of the row the list counts again.
//!
//! # What the caller has to do
//!
//! 1. Do each [`Order`] once, and give back exactly one end for each reading and each tap.
//! 2. Send [`Event::Tick`] at [`Setup::wake_at`], after everything else that waits.
//! 3. Compare [`Setup::page`] after each event, and show it if it's another one.
//! 4. Keep pages, orders and events out of every log: they hold private words, and their `Debug` shows them. [`Unexpected`] is made
//!    for the record.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `details`, `plan` with `diff`, `moves` and `quiet` read and explain what a computer
//! says. `team` makes the cards of the first tab. `applying`, `moving` and `quieting` go from a tap to its end. `held` is one Fonso,
//! `machine` all of them. `slot` and `limits` say when something is read, `desk` hands out the numbers, and `zone` knows when it's
//! eight in the morning.

mod applying;
mod desk;
mod details;
mod diff;
mod events;
mod held;
mod json;
mod limits;
mod machine;
mod moves;
mod moving;
mod page;
mod plan;
mod quiet;
mod quieting;
mod slot;
mod team;
mod zone;

pub use diff::Line;
pub use events::{
    Call, Came, End, Event, Fonso, Front, Model, ModelList, Now, Order, Place, QuestionId, ReadId,
    Refusal, Runner, Standing, Tap, TapId, WatchId, When,
};
pub use json::Unexpected;
pub use machine::Setup;
pub use moves::{
    Harness, History, Offered, Step, StepName, StepState, Target, WaitsFor, WayBack, WhyNot,
};
pub use page::{
    Known, MoveCard, MoveExplanation, MoveQuestion, MoveSheet, MoveState, OnItsWay, Page, Plan,
    PlanNews, PlanSheet, QuietRow, Refused, SetupTab, Start, StartState, StopNews, Trouble,
};
pub use plan::{
    Also, ApplyButton, Begins, Change, PlanChanges, PlanRow, TextChange, TextPart, ToolChange,
};
pub use quiet::{Quiet, QuietKind, Until};
pub use team::{Member, ReportsTo, Role, Sign, Team};
pub use zone::{Zone, ZoneChange};

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};
/// Why a model list is empty, from the computer's answer.
pub use phone_programs::ModelsWhy;

/// Every operation that this page needs, all of the service that runs the Fonsos. [`Standing::Here`] names those that a computer
/// doesn't offer.
pub const OPERATIONS: [&str; 8] = [
    held::DETAILS,
    applying::PENDING,
    applying::FLUSH,
    moving::TARGETS,
    moving::STATUS,
    moving::STATUS_WATCH,
    moving::START,
    moving::STOP,
];
