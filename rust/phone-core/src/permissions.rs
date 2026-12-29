//! What goes between the screens and the page of the permissions: what may be done without asking, and ending it.
//!
//! The rows, the questions and the notes are those of [`phone_permissions`]. **They hold private words, and so does what the person
//! types into the search.** So nothing here shows them in its `Debug`.

use std::fmt;
use std::sync::Arc;

use phone_approval::NotHere;
use phone_permissions::{
    Asking, Found, HolderKey, HolderPage, Note, Page, QuestionId, RowKey, Said,
};
use phone_views::{ComputerKey, Millis};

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
    /// Where the question before a permission or a refusal is removed stands, over whichever form. `None` when nothing is asked.
    pub asking: Option<Asking>,
    /// Why this phone can't sign what stands in [`Asking::Sign`] at the moment, with the same sentences as on a signed card. Then the
    /// sheet has no button. `None` when it can, and when nothing is to be signed.
    pub cannot_sign: Option<NotHere>,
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
    /// Its list couldn't be read, for this reason. It quotes nothing.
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
