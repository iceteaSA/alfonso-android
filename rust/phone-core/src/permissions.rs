//! What goes between the screens and the page of the permissions: what may be done without asking, and ending it.
//!
//! The rows, the questions and the notes are those of [`phone_permissions`]. **They hold private words, and so does what the person
//! types into the search.** So nothing here shows them in its `Debug`.

mod words;

use std::fmt;
use std::sync::Arc;

use card_words::filed::Paragraphs;
use phone_approval::NotHere;
use phone_feature::causes::Trouble;
use phone_permissions::{
    Asking, Found, HolderKey, HolderPage, Note, Page, QuestionId, RowKey, Said,
};
use phone_views::{ComputerKey, Millis};
use sentences::Sentence;

pub use words::{
    AskingWords, ChoiceWords, ConfirmAllWords, ConfirmWords, HolderPageWords, HolderWords,
    InsteadWords, LeftOutWords, ListWords, PartWords, PermissionLines, PermissionWords,
    PermissionsWords, ProblemWords, QuestionWords, SheetWords, StateWords, StoppedWords,
    WentBackWords,
};

pub(crate) const WENT_BACK_SEEN: &str = "permissions.went_back_seen";

/// The form in which the page of the permissions is shown. Only this one is made.
#[derive(Clone, PartialEq, Eq)]
pub enum PermissionsForm {
    /// Who has something.
    Holders,
    /// What one holder may do. It can be opened for each Fonso, also for one that has nothing.
    Holder(HolderKey),
    /// The search, with the whole text of its field.
    Search(String),
    /// Only the question before one row is removed, which another page has named. It's a sheet over that page. **When
    /// [`PermissionsFacts::asking`] is `None`, the sheet closes by itself:** the answer is on its way, or there's nothing to ask any more, and
    /// the page below says what became of it.
    Removal {
        /// The computer that has the row.
        computer: ComputerKey,
        /// The module that keeps it.
        module: Arc<str>,
        /// Its id there.
        id: Arc<str>,
    },
}

/// Without the holder, the text and the row.
impl fmt::Debug for PermissionsForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Holders => f.write_str("Holders"),
            Self::Holder(_) => f.write_str("Holder(..)"),
            Self::Search(text) => write!(f, "Search({} bytes)", text.len()),
            Self::Removal { .. } => f.write_str("Removal(..)"),
        }
    }
}

/// What the person does on the page of the permissions.
#[derive(Clone, PartialEq, Eq)]
pub enum OnPermissions {
    /// They look at it in another form. For the search after each letter. Nothing is read for it.
    Look(PermissionsForm),
    /// "Revoke" or "Allow again" on a row. Nothing changes yet: [`PermissionsFacts::asking`] leads to the question.
    Press(RowKey),
    /// "Confirm…" at this computer of a row, with the same way on.
    PressConfirm(RowKey, ComputerKey),
    /// "Confirm all…" at this computer above the rows of a holder.
    PressConfirmAll(HolderKey, ComputerKey),
    /// "Try again" in the place of a question that came to nothing.
    Again,
    /// They have said yes to this question: on this one of its computers, or with `None` on
    /// [several](phone_permissions::Question::on_several), as far as the question offers that.
    Confirm(QuestionId, Option<ComputerKey>),
    /// They have said yes to this [`Sheet`](phone_permissions::Sheet), and Android asks who they are. Nothing happens as long as
    /// [`PermissionsFacts::cannot_sign`] has a reason.
    Sign(QuestionId),
    /// They have closed the question, or what stands in its place.
    Dismiss,
    /// They have read this [sentence of a module](Said) and put it away.
    PutAway(u64),
    /// They dismissed the restored permissions notice that showed this number.
    DismissWentBack(ComputerKey, Millis),
}

/// Without what it's about.
impl fmt::Debug for OnPermissions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Look(_) => "Look(..)",
            Self::Press(_) => "Press(..)",
            Self::PressConfirm(..) => "PressConfirm(..)",
            Self::PressConfirmAll(..) => "PressConfirmAll(..)",
            Self::Again => "Again",
            Self::Confirm(..) => "Confirm(..)",
            Self::Sign(_) => "Sign(..)",
            Self::Dismiss => "Dismiss",
            Self::PutAway(_) => "PutAway(..)",
            Self::DismissWentBack(..) => "DismissWentBack(..)",
        })
    }
}

/// The content of [`View::Permissions`](crate::View::Permissions). Always whole.
#[derive(Clone, PartialEq, Eq)]
pub struct PermissionsFacts {
    /// The page in the form that the person looks at.
    pub shown: PermissionsShown,
    /// What the app says on it, in the person's language.
    pub words: PermissionsWords,
    /// Where the question before a permission or a refusal is removed stands, over whichever form. `None` when nothing is asked.
    pub asking: Option<Asking>,
    /// Why this phone can't sign what stands in [`Asking::Sign`] at the moment, with the same sentences as on a signed card. Then the
    /// sheet has no button. `None` when it can, and when nothing is to be signed.
    pub cannot_sign: Option<NotHere>,
    /// Why some of this is so, where a computer has said it. Only what has a reason is here, and each at most once. **A reason explains
    /// and decides nothing:** what is allowed, and what can be done, stands in the other members alone.
    pub troubles: Arc<[PermissionTrouble]>,
    /// The words above the permissions that end with another one on this page, once for each such
    /// [parent](phone_permissions::Row::parent).
    pub headings: Arc<[LinkedHeading]>,
    /// What a yes to the question in [`asking`](Self::asking) ends beside what it's about. `None` when that's nothing. **It only says so:** the
    /// computer does it by itself, and nothing more is sent for it.
    pub also_ends: Option<AlsoEnds>,
    /// What could not be read on computers where the displayed sheet lifts a refusal.
    pub warnings: Vec<PermissionWarning>,
}

/// Without the content.
impl fmt::Debug for PermissionsFacts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match &self.shown {
            PermissionsShown::Holders(_) => "PermissionsFacts(Holders)",
            PermissionsShown::Holder(_) => "PermissionsFacts(Holder)",
            PermissionsShown::Search(_) => "PermissionsFacts(Search)",
            PermissionsShown::Question => "PermissionsFacts(Question)",
        })
    }
}

/// Words to read before lifting a refusal, separate from what is signed.
#[derive(Clone, PartialEq, Eq)]
pub struct PermissionWarning {
    /// What the phone has not been able to read.
    pub heading: Sentence,
    /// Further explanation when the shared words have one.
    pub text: Option<Sentence>,
    /// The computers' own explanations of why, translated where possible.
    pub reasons: Vec<Trouble>,
}

impl fmt::Debug for PermissionWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PermissionWarning(..)")
    }
}

/// The words between a permission and those that end with it.
#[derive(Clone, PartialEq, Eq)]
pub struct LinkedHeading {
    /// The permission that the others stand below.
    pub parent: RowKey,
    /// What stands above the first of them.
    pub heading: Sentence,
}

/// Without the row.
impl fmt::Debug for LinkedHeading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LinkedHeading(..)")
    }
}

/// The other permissions that a yes to a question ends.
#[derive(Clone, PartialEq, Eq)]
pub struct AlsoEnds {
    /// The question that they belong to. Beside another one they mustn't be shown.
    pub question: QuestionId,
    /// What stands above them.
    pub heading: Sentence,
    /// For each of the [choices](phone_permissions::Question::choices) of the question, in the same order.
    pub choices: Vec<EndsWithChoice>,
}

/// Without what ends.
impl fmt::Debug for AlsoEnds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlsoEnds(..)")
    }
}

/// What ends with one choice of a question.
#[derive(Clone, PartialEq, Eq)]
pub struct EndsWithChoice {
    /// Each of these permissions, in the order of the page. Empty if this choice ends none.
    pub ends: Vec<AlsoEnding>,
}

/// Only how many.
impl fmt::Debug for EndsWithChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EndsWithChoice({})", self.ends.len())
    }
}

/// A permission that ends with a choice.
#[derive(Clone, PartialEq, Eq)]
pub struct AlsoEnding {
    /// What it allows.
    pub words: AlsoEndingWords,
    /// The computers on which it ends. `None` when it ends wherever the choice reaches.
    pub places: Option<Sentence>,
}

/// Without the permission.
impl fmt::Debug for AlsoEnding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlsoEnding(..)")
    }
}

/// Who has written what a permission allows.
#[derive(Clone, PartialEq, Eq)]
pub enum AlsoEndingWords {
    /// The app, in the person's language: a whole rule about mail.
    Ours {
        /// All of its lines.
        paragraphs: Paragraphs,
    },
    /// The computer. It's shown as it is, and nobody knows its language.
    AsWritten {
        /// Its words.
        text: String,
    },
}

/// Without the words.
impl fmt::Debug for AlsoEndingWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ours { .. } => "Ours(..)",
            Self::AsWritten { .. } => "AsWritten(..)",
        })
    }
}

/// A reason that a computer gave.
#[derive(Clone, PartialEq, Eq)]
pub struct PermissionTrouble {
    /// What it's about.
    pub about: AboutPermission,
    /// The reason. **It stands below the words about the same thing,** because they say what happened. Where it has no
    /// [`code`](Trouble::code), it takes the place of a sentence of the module, and of a general one in the place of a question.
    pub trouble: Trouble,
}

/// Without the reason, which can name somebody.
impl fmt::Debug for PermissionTrouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PermissionTrouble(..)")
    }
}

/// What a reason is about. It's always on the same page.
#[derive(Clone, PartialEq, Eq)]
pub enum AboutPermission {
    /// The note that this computer is [silent](Note::Silent), or [doesn't show](Note::NotAllowed) its permissions.
    List {
        /// The computer.
        computer: ComputerKey,
    },
    /// The note that this module of the computer is [off](Note::ModuleOff), or [couldn't be read](Note::ModuleUnread).
    Module {
        /// The computer.
        computer: ComputerKey,
        /// The id of the module.
        module: Arc<str>,
    },
    /// What became of ending this permission on this computer.
    Place {
        /// The permission.
        row: RowKey,
        /// The computer.
        computer: ComputerKey,
    },
    /// What a [module said](Said) after a revoke.
    Said {
        /// Which of them.
        id: u64,
    },
    /// What stands in the place of the [question](PermissionsFacts::asking), because it can't be asked.
    Question,
}

/// Without what it's about.
impl fmt::Debug for AboutPermission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AboutPermission(..)")
    }
}

/// One form of the page.
#[derive(Clone, PartialEq, Eq)]
pub enum PermissionsShown {
    /// For [`PermissionsForm::Holders`].
    Holders(Page),
    /// For [`PermissionsForm::Holder`].
    Holder(HolderPage),
    /// For [`PermissionsForm::Search`].
    Search(PermissionsFound),
    /// For [`PermissionsForm::Removal`]: nothing beside [`PermissionsFacts::asking`].
    Question,
}

/// What a search has found, with what isn't known: without that, an empty result would say too much.
#[derive(Clone, PartialEq, Eq)]
pub struct PermissionsFound {
    /// The text that it's for.
    pub text: String,
    /// What was found.
    pub found: Vec<Found>,
    /// As in [`Page::checked_at`].
    pub checked_at: Option<Millis>,
    /// As in [`Page::notes`].
    pub notes: Arc<[Note]>,
    /// As in [`Page::said`].
    pub said: Vec<Said>,
}

/// Something about the permissions of one computer for the app's record. The codes are made of small letters, digits and
/// underscores. Another one is left out, because nobody could say that it's no private text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PermissionsNote {
    /// Its list couldn't be read, for this reason, or something in a list that counts isn't as it has to be. It quotes nothing.
    Unreadable(String),
    /// It has refused to show its list, with this code. Told once, until it answers or refuses with another one.
    NotShown(String),
    /// Its answer to a revoke couldn't be read, for this reason. It quotes nothing.
    AnswerUnreadable(String),
    /// It has refused to prepare something that the person wanted to sign, with this code.
    NotPrepared(String),
    /// It hasn't taken what the person has signed, with this code.
    NotPublished(String),
    /// It has refused to remove a permission or a refusal, with this code.
    NotRevoked(String),
}
