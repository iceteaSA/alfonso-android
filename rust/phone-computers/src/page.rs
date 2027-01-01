//! Everything that the four pages show, ready to be drawn. All sentences are finished, in the person's language.

use std::sync::Arc;

use phone_views::ComputerKey;
use phone_words::Written;
use sentences::Sentence;

/// The four pages. They share one answer of each computer, so they're told together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// Whether they can be pulled down.
    pub pulls: Pulls,
    /// In the list of the computers, above all of them. `None` when no computer has an update.
    pub updates_row: Option<UpdatesRow>,
    /// In the same list, at the end of the rows of these computers.
    pub list: Vec<InList>,
    /// What each paired computer has, in the order of pairing.
    pub computers: Vec<ComputerParts>,
    /// The page with the updates. `None` as long as no computer has ever told of itself.
    pub updates: Option<UpdatesPage>,
}

/// What pulling a page down does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pulls {
    /// Nothing, because no computer can be asked. The page can't be pulled.
    #[default]
    Not,
    /// The computers are asked anew.
    Offered,
    /// The person has done it, and the computers are being asked.
    UnderWay,
}

/// The row that leads to the page with the updates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdatesRow {
    /// "Updates".
    pub title: Sentence,
    /// For which computers.
    pub below: Sentence,
}

/// A few words in a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndWord {
    /// The words.
    pub words: Sentence,
    /// Whether the person should look at it. Then the words are in amber, and otherwise quiet.
    pub needs_attention: bool,
}

/// At the end of a computer's row in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InList {
    /// Which computer.
    pub computer: ComputerKey,
    /// The one thing that is most important there.
    pub end: EndWord,
}

/// The parts of CortexKit on one computer: the row on its page, and the page that this row opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerParts {
    /// Which computer.
    pub computer: ComputerKey,
    /// "CortexKit", the title of the row and of the page.
    pub name: String,
    /// The version of CortexKit there. `None` when it isn't known.
    pub version: Option<String>,
    /// In the row below the title: what is wrong there, or how much is older than elsewhere.
    pub below: Option<EndWord>,
    /// On the page below the title: on which computer.
    pub on: Sentence,
    /// On the page below that, when what it shows isn't how things are now: since when the computer is off, or why it tells nothing.
    pub stands: Option<Sentence>,
    /// The parts. **Without any, the row isn't on the computer's page.**
    pub groups: Vec<PartsGroup>,
    /// It hasn't told anything yet, and it's being asked.
    pub is_awaited: bool,
}

/// Some parts below a heading. There's at least one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartsGroup {
    /// The heading.
    pub heading: Sentence,
    /// The parts.
    pub rows: Vec<PartLine>,
}

/// One part on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartLine {
    /// Tells it from every other row of this page. Empty for CortexKit itself.
    pub part: String,
    /// What it's called. The same in every language.
    pub name: String,
    /// Its version, or what stands there for one without a version.
    pub version: Option<Sentence>,
    /// It's older than on another computer.
    pub is_older: bool,
    /// Which computer has the newest version, if this one is older.
    pub newest_on: Option<Sentence>,
    /// What is wrong with it, in the person's language: first that it doesn't run, then why.
    pub wrong: Vec<Sentence>,
    /// The same in the computer's own words, where there are no others.
    pub served: Option<Served>,
}

/// What a computer has written, in English. It's drawn apart from the app's own words.
#[derive(Clone, PartialEq, Eq)]
pub struct Served {
    /// The words.
    pub text: String,
}

/// Only its length, so that it stays out of every record.
impl std::fmt::Debug for Served {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "Served({} bytes)", self.text.len())
    }
}

/// The page with the updates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdatesPage {
    /// Its title.
    pub title: Sentence,
    /// Above the computers.
    pub your_computers: Sentence,
    /// Every paired computer.
    pub computers: Vec<UpdatesOf>,
    /// Above what the updates bring.
    pub whats_new: Sentence,
    /// One row for each part that some computer can update.
    pub new: Vec<NewPart>,
}

/// A computer on that page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdatesOf {
    /// Which one.
    pub computer: ComputerKey,
    /// At the end of its row: how many updates it has, that it has none, or how far one is.
    pub end: Option<Sentence>,
    /// Below its name, what is too long for the end.
    pub below: Option<Sentence>,
    /// Below that, the reason in the computer's own words.
    pub served: Option<Served>,
    /// It isn't there, so the row says how long it has been away, as in the list of the computers.
    pub is_away: bool,
}

/// A part that can be updated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewPart {
    /// Its id, which is there once.
    pub part: String,
    /// What it's called.
    pub name: String,
    /// From which version to which.
    pub versions: Sentence,
    /// Below the name: that what is new stands in the row of another part.
    pub comes_with: Option<Sentence>,
    /// Whether the row can be opened.
    pub opens: bool,
    /// What stands below it while it's open.
    pub opened: Option<Opened>,
}

/// What an update brings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opened {
    /// A computer is being asked for it.
    pub is_awaited: bool,
    /// Each version, the newest first.
    pub notes: Vec<VersionNotes>,
    /// That older versions have changed something, too.
    pub older: Option<Sentence>,
    /// That it all stands in the row of another part.
    pub comes_with: Option<Sentence>,
    /// Which version each computer has.
    pub others: Option<Sentence>,
}

/// What one version brings.
#[derive(Clone, PartialEq, Eq)]
pub struct VersionNotes {
    /// The version.
    pub version: String,
    /// The computer's words, in English. Nothing in them leads anywhere.
    pub words: Arc<Written>,
}

/// Without the words.
impl std::fmt::Debug for VersionNotes {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            to,
            "VersionNotes({}, {} blocks)",
            self.version,
            self.words.blocks.len()
        )
    }
}
