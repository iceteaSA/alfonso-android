//! What crosses the bridge for an addition.

use std::fmt;

use phone_add::{Field, Ground, Look, Press, RowKey, Says, Title, words::PageWords};
use phone_join::Secret;
use sentences::Sentence;

/// The service's offer and the sheet over the regular screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddingFacts {
    /// The phone can start adding with one code. Otherwise use the existing pairing actions.
    pub offered: bool,
    /// The sheet to show, if the person opened it and hasn't closed it.
    pub page: Option<AddingPage>,
    /// A removal that continues while its sheet is closed.
    pub pending_removal: Option<PendingAddRemoval>,
    /// Additions that the person wants taken back and whose card is closed: rows of their own, one for each. They don't keep anybody from adding
    /// another computer.
    pub wanted_removals: Vec<PendingAddRemoval>,
    /// Paired computers that joined through this phone's addition but have not connected to it yet.
    pub press_continue: Vec<phone_views::ComputerKey>,
    /// The subtitle for a computer in `press_continue`, in this app's language.
    pub press_continue_words: Option<sentences::Sentence>,
    /// How a computer shows its code, for the page from which the sheet opens. Only while `offered` is true.
    pub before: Option<BeforeAdding>,
}

/// What the setup page says above the button that opens the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeforeAdding {
    /// Where the code comes from.
    pub text: Sentence,
    /// The page on the other computer, as `text` names it.
    pub computers: Sentence,
    /// The button on that page, as `text` names it.
    pub add_phone: Sentence,
    /// The button that opens the sheet.
    pub button: Sentence,
}

/// A separate entry from the paired computers, for reopening a removal in progress.
#[derive(Clone, PartialEq, Eq)]
pub struct PendingAddRemoval {
    /// The addition to open on tap.
    pub life: u64,
    /// A pending removal replaces a paired row for the same key, if any.
    pub computer: phone_views::ComputerKey,
    /// The name of the computer being taken back.
    pub name: String,
    /// What the removal sheet says right now.
    pub words: Sentence,
    /// Ask for the person's decision when they enter the computers list.
    pub reopen_on_entry: bool,
}

impl fmt::Debug for PendingAddRemoval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PendingAddRemoval(..)")
    }
}

/// The complete sheet. A screen can redraw it without retaining input from the scanner or field.
#[derive(Clone, PartialEq, Eq)]
pub struct AddingPage {
    /// The identifier for this addition. Give it back with each input for this sheet.
    pub life: u64,
    /// Which question or outcome stands on the card.
    pub kind: Title,
    /// Whether the card is a warning.
    pub ground: Ground,
    /// The scanner or the field for digits, when either should be drawn.
    pub field: Option<Field>,
    /// All the words, drawn in order from the card to the buttons.
    pub words: PageWords,
    /// Alternate words for measuring only, while the question is open. Never read aloud or log these words.
    pub later: Option<PageWords>,
    /// The mark of each row, in the same order as the rows in `words`.
    pub marks: Vec<AddingMark>,
    /// The first button.
    pub main: Option<AddingButton>,
    /// The second button.
    pub second: Option<AddingButton>,
    /// The core opens the system's check over this sheet only after [`OnAdding::Shown`] has said that it was drawn.
    pub waits_to_be_drawn: bool,
}

impl fmt::Debug for AddingPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddingPage(..)")
    }
}

/// The status of one row, for drawing it alongside its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddingMark {
    /// The matching row's key in the sheet's words.
    pub key: RowKey,
    /// The row's status, if any.
    pub status: Option<Says>,
}

/// How a button looks and what to return when it's pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddingButton {
    /// The control from the current page; an earlier control doesn't count.
    pub number: u64,
    /// Which control this is, including the Continue button that submits digits.
    pub press: Press,
    /// The button's treatment.
    pub look: Look,
    /// Whether it can be pressed. For Continue, the field also needs a complete code.
    pub works: bool,
    /// The system's person check follows the press.
    pub checks: bool,
}

/// Inputs for the sheet. No input is saved or given to another core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnAdding {
    /// Open the sheet, with or without a camera.
    Open {
        /// Whether a camera that can read a code exists on the device.
        camera: bool,
        /// Localized Android names for ISO two-letter country codes.
        countries: Vec<Country>,
    },
    /// Open the card of a computer that was added on another device, from its row in the bell, or reopen a removal from its entry in the
    /// computers list.
    OpenPending {
        /// The addition that put the row there.
        life: u64,
    },
    /// The removal sheet is on screen and can explain a system check.
    Shown {
        /// The addition whose sheet has been drawn.
        life: u64,
        /// False when another surface prevented drawing the removal sheet.
        removal_drawn: bool,
    },
    /// Give the core a scan or pasted scanner text. The core picks which kind of code it is.
    Scanned {
        /// The addition that opened the scanner.
        life: u64,
        /// The text, which must not be stored or logged.
        text: Secret,
    },
    /// Submit the typed digits, not individual edits.
    Typed {
        /// The addition that opened the digits field.
        life: u64,
        /// The digits, which must not be stored or logged.
        text: Secret,
    },
    /// The system has answered about permission to use the camera.
    Camera {
        /// The addition that asked for the camera.
        life: u64,
        /// Whether the camera can be used.
        allowed: bool,
    },
    /// Press a displayed button other than Continue.
    Press {
        /// The addition that showed the button.
        life: u64,
        /// The button's number.
        button: u64,
    },
    /// The person closed the sheet.
    Close {
        /// The addition that showed the sheet.
        life: u64,
    },
}

/// A localized country name from Android, held only while the sheet is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Country {
    /// Two uppercase ISO letters.
    pub code: String,
    /// The country as Android writes it in the app's language.
    pub name: String,
}

/// The words for the addition's system prompt, with or without a signature.
/// A name chosen at the other computer is allowed only as a quoted name in
/// this title. It must not be able to pose as an instruction from this app.
#[derive(Clone, PartialEq, Eq)]
pub struct AddingPrompt {
    /// The question the person answered on the sheet, including the quoted name.
    pub title: Sentence,
    /// The fixed sentence about another network, if needed. No city or country.
    pub line: Option<Sentence>,
}

impl fmt::Debug for AddingPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddingPrompt(..)")
    }
}
