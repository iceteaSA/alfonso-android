//! The programs that some models only work through: which one is missing on which computer, and installing it.
//!
//! When a chat needs a program that isn't ready on the computer, the person can ask the computer to install it or to set up a
//! copy they already have. **Nothing is installed without a press, one press sends one install, and "ready" is only said when
//! the computer has said it.**
//!
//! [`Programs`] is a state machine without a connection, a clock, a thread or a file. Events go in with the time, and orders
//! come out. The pages are asked for: [the sheet](Programs::sheet), [the card of a message](Programs::card) and
//! [what a sign-in needs](Programs::needs). They're made of codes, bytes and names. The sentences are the screen's.
//!
//! ```
//! use phone_programs::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let mut programs = Programs::new();
//! programs.handle(Event::Paired(vec![studio.clone()]), 0);
//! programs.handle(Event::SessionUp(studio.clone()), 0);
//! programs.handle(Event::Offers(studio.clone(), Offers { status: true, install: true }), 0);
//!
//! // A message is refused, and its card is on the screen. So the computer is asked how the program stands.
//! let card = CardId("m1".into());
//! let refused = Event::Refused {
//!     card: card.clone(), computer: studio.clone(), harness: "claude-code".into(), is_broken: false,
//! };
//! programs.handle(refused, 0);
//! let orders = programs.handle(Event::InSight(vec![Shown::Card(card.clone())]), 0);
//! let [Order::Read { id, .. }] = orders[..] else { panic!("it's read") };
//! assert_eq!(programs.card(&card).unwrap().line.button, Some(OpenWith::Install));
//! let row = r#"{"harness": "claude-code", "can_install": true, "download_bytes": 231000000, "state": "not_installed"}"#;
//! programs.handle(Event::Read(id, Came::Answer(format!(r#"{{"harnesses": [{row}]}}"#).into())), 100);
//!
//! // "Install…" opens the sheet, and only "Install" there sends something.
//! programs.handle(Event::Open { computer: studio, program: Program::ClaudeCode }, 5_000);
//! let sheet = programs.sheet().unwrap();
//! assert_eq!(sheet.page, Page::Asks { size: Some(231_000_000) });
//! let orders = programs.handle(Event::Press(sheet.id, Button::Install), 6_000);
//! let [Order::Install { id, call, .. }] = &orders[..] else { panic!("it's asked for") };
//! assert_eq!(call.params, r#"{"harness":"claude-code"}"#);
//!
//! let row = r#"{"harness": "claude-code", "state": "installing", "received_bytes": 0}"#;
//! programs.handle(Event::Ended(*id, End::Answer(row.into())), 6_100);
//! assert_eq!(programs.sheet().unwrap().page, Page::Runs(Bar::Starting));
//! assert!(!programs.card(&card).unwrap().send_again);
//! ```
//!
//! # The rules in short
//!
//! - **One press, one request.** While one is out there's no button for a second one, and a press counts only for the page that
//!   it was made on. Nothing here sends a request without a press.
//! - **After a lost answer the state decides.** One reading says whether the install runs. If it doesn't, nobody knows whether
//!   the request may still arrive, and the page says so. A new press is harmless then: the computer joins two requests for the
//!   same program.
//! - **An install that somebody else has started is joined** by looking: what the page shows is the computer's state, whoever
//!   has pressed.
//! - **What the computer said before a refusal isn't "ready" any more.** The refusal is its newer word.
//! - **Only what was asked for later is surely newer.** An answer that was overtaken never turns a page back. Within one
//!   download the bar only grows. A smaller number in a newer answer is another download.
//! - **A sign-in needs what the computer says it needs** (`sign_ins`). The phone has no table for that.
//! - **A computer that doesn't let a phone do this** offers nothing here. The person installs the program there, as before.
//!
//! # When a computer is read
//!
//! | When | How often |
//! |---|---|
//! | a row, a card or the sheet comes into sight, also because the app comes to the front | once |
//! | the computer has a new session while one of them is in sight | once |
//! | the computer has answered the request for an install, or that answer was lost | once |
//! | somebody sees an install that runs | once a second |
//!
//! Nothing else, and **nothing at all while nobody looks.** Without a session the phone doesn't hear what changes on the
//! computer, so an old answer isn't enough for a new session. A reading that brings nothing is made again in the next session
//! of the computer, or when the person presses "Try again" or looks again. It's never repeated by the clock.
//!
//! # What the caller has to do
//!
//! 1. Tell everything that [`Event`] names, as it happens, and carry out each [`Order`] once.
//! 2. Send an install as a tap that never goes a second time, and let it take 300 seconds: the computer may ask first who is
//!    there.
//! 3. Send [`Event::Tick`] at [`Programs::wake_at`].
//! 4. Make the pages anew after each event.
//! 5. Send a message again only when the person presses "Send again".
//!
//! # The way through the crate
//!
//! `names` knows the programs and `wire` reads the answers. `lane` has all rules about one computer, and `machine` joins the
//! computers with what is on the screen. `events` and `show` are what goes in and out, and `limits` has every number.

mod events;
mod lane;
mod limits;
mod machine;
mod names;
mod show;
mod wire;

pub use events::{Call, Came, CardId, End, Event, InstallId, Millis, Offers, Order, ReadId, Shown};
pub use machine::Programs;
pub use names::Program;
pub use show::{
    Bar, Broken, Button, Card, DownloadConnection, Explanation, ExplanationPlace, FailedWhy,
    InstallKind, Line, ModelsWhy, Needs, NoInstall, OpenWith, Page, PageId, ProgramStatus, Refusal,
    Says, Sheet, TheirWords,
};
pub use wire::Unexpected;

/// What a computer is, as in the crate below.
pub use phone_merge::ComputerKey;

/// Reads the chosen program from a `harness.status` answer with the same line rules as [`Programs::needs`].
/// `None` means the answer didn't identify a known state for the program. A local install press isn't in the answer.
pub fn status_line(
    body: &[u8],
    computer: ComputerKey,
    program: &Program,
    offers: Option<Offers>,
    view: Option<&phone_causes::View<'_>>,
) -> Option<ProgramStatus> {
    lane::Lane::status_line(computer, program, body, offers, view)
}

/// A parsed `harness.status` answer kept by a sheet that reads it without opening the programs page.
#[derive(Debug)]
pub struct CatalogOfPrograms(lane::Lane);

impl CatalogOfPrograms {
    /// Reads the computer's status without rendering the words of its causes.
    pub fn read(computer: ComputerKey, body: &[u8], offers: Option<Offers>) -> Option<Self> {
        lane::Lane::from_status(computer, body, offers).map(Self)
    }

    /// What the answer establishes about one program, without translating its cause.
    pub fn status(&self, program: &Program) -> Option<ProgramStatus> {
        self.0.chosen_status(program, None)
    }

    /// Keeps only the row whose explanation a model picker could show.
    pub fn keep_cause_for(mut self, program: &Program) -> Option<Self> {
        self.0.keep_cause_for(program).then_some(self)
    }

    /// Explains why the program couldn't be used, in the language of the current page.
    pub fn explain_line(&self, line: &mut Line, view: &phone_causes::View<'_>) {
        self.0.explain_line(line, view);
    }

    /// What a sign-in needs, with the cause words in the current language.
    pub fn needs(&self, sign_in: &str, view: &phone_causes::View<'_>) -> Needs {
        let mut needs = self.0.needs(sign_in);
        for line in &mut needs.lines {
            self.0.explain_line(line, view);
        }
        needs
    }
}
