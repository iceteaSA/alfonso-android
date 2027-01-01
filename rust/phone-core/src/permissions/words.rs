//! What the app says itself on the page of the permissions, in the person's language. The crate `permission-words` has the sentences, for
//! all apps.
//!
//! **What a computer has written about a permission isn't here:** what it's about, how far it goes, who holds it and what is wrong with it. The
//! screen takes that from the rows and puts it among these sentences. Only the names of what a signed permission allows have a translation here.

use std::fmt;

use phone_permissions::{OtherRow, RowKey};
use phone_views::ComputerKey;
use sentences::Sentence;

/// The words for one [`PermissionsFacts`](crate::PermissionsFacts).
#[derive(Clone, PartialEq, Eq)]
pub struct PermissionsWords {
    /// Around the list of everybody who has something, and around a search. `None` on the page of one holder and for a question alone.
    pub list: Option<ListWords>,
    /// Those of a page about one holder.
    pub holder: Option<HolderPageWords>,
    /// What isn't known, one for each note of the page, in the same order. What stands in the place of an empty list isn't among them, and
    /// not among the notes of the page either.
    pub notes: Vec<PermissionLines>,
    /// The name of the computer of each sentence that a module has said after a revoke, in the same order.
    pub said: Vec<Sentence>,
    /// One for each permission on the page.
    pub rows: Vec<PermissionWords>,
    /// In the place of a list or a question that isn't there yet.
    pub reading: Sentence,
    /// What [`asking`](crate::PermissionsFacts::asking) says.
    pub asking: Option<AskingWords>,
}

/// Without the words. They can name somebody.
impl fmt::Debug for PermissionsWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PermissionsWords(..)")
    }
}

/// The words around the first level of the page.
#[derive(Clone, PartialEq, Eq)]
pub struct ListWords {
    /// The title of the page.
    pub title: Sentence,
    /// What the page is about.
    pub intro: Sentence,
    /// How old the list is, as a line of its own. `None` as long as no computer has answered.
    pub checked: Option<Sentence>,
    /// In the empty field of the search.
    pub search: Sentence,
    /// Above the Fonsos.
    pub fonsos: Sentence,
    /// Above everybody else.
    pub others: Sentence,
    /// What stands in the place of a list without anybody, or of a search that has found nothing. `None` also as long as nothing can be said
    /// about such a list, because the first answers are still on their way or none has come.
    pub empty: Option<Sentence>,
    /// One for each list that a computer took from a backup, in the order of the page.
    pub went_back: Vec<WentBackWords>,
    /// One for each holder on the page, in the same order.
    pub holders: Vec<HolderWords>,
}

/// Without the words.
impl fmt::Debug for ListWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListWords(..)")
    }
}

/// That a computer has an older list again.
#[derive(Clone, PartialEq, Eq)]
pub struct WentBackWords {
    /// What has happened, and what can follow from it.
    pub notice: Sentence,
    /// The button that puts it away. `None` when this computer doesn't take that.
    pub dismiss: Option<Sentence>,
}

/// Without the words.
impl fmt::Debug for WentBackWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WentBackWords(..)")
    }
}

/// The words of one holder.
#[derive(Clone, PartialEq, Eq)]
pub struct HolderWords {
    /// Who it is.
    pub title: Sentence,
    /// How many permissions that are.
    pub count: Sentence,
    /// That it's a plugin which calls itself so. `None` for all others.
    pub note: Option<Sentence>,
}

/// Without the words.
impl fmt::Debug for HolderWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HolderWords(..)")
    }
}

/// The words around the permissions of one holder.
#[derive(Clone, PartialEq, Eq)]
pub struct HolderPageWords {
    /// Whose page it is.
    pub holder: HolderWords,
    /// What stands in the place of the permissions when there are none. When a computer is still starting, it's that.
    pub empty: Option<Sentence>,
    /// One for each computer on which several of them wait for the person, in the order of the page.
    pub confirm_all: Vec<ConfirmAllWords>,
}

/// Without the words.
impl fmt::Debug for HolderPageWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HolderPageWords(..)")
    }
}

/// That several permissions wait for the person on one computer.
#[derive(Clone, PartialEq, Eq)]
pub struct ConfirmAllWords {
    /// What they wait for, and on which computer.
    pub title: Sentence,
    /// How many they are.
    pub count: Option<Sentence>,
    /// The button for all of them.
    pub button: Sentence,
}

/// Without the words.
impl fmt::Debug for ConfirmAllWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConfirmAllWords(..)")
    }
}

/// A line, and what stands below it.
#[derive(Clone, PartialEq, Eq)]
pub struct PermissionLines {
    /// What stands first.
    pub title: Sentence,
    /// What stands below it.
    pub text: Option<Sentence>,
}

/// Without the words.
impl fmt::Debug for PermissionLines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PermissionLines(..)")
    }
}

/// What the app says about one permission or refusal, in the order in which it stands on its card.
#[derive(Clone, PartialEq, Eq)]
pub struct PermissionWords {
    /// The permission.
    pub row: RowKey,
    /// What has to be known before anything else: that it allows a lot, that it's a refusal, or that nobody can say what it allows.
    pub mark: Option<Sentence>,
    /// That a worker of the Fonso has it, and not the Fonso itself.
    pub worker: Option<Sentence>,
    /// Whom a rule about mail is about, one line for each thing.
    pub mail: Vec<Sentence>,
    /// The kinds of requests that it's limited to.
    pub methods: Option<Sentence>,
    /// On which computers it simply counts, and when it ends by itself.
    pub reach: Vec<Sentence>,
    /// That its Fonso has moved away and left it behind.
    pub left: Option<Sentence>,
    /// That it allows nothing at the moment.
    pub doesnt_count: Option<Sentence>,
    /// How old the word of a computer is that hasn't answered.
    pub old: Vec<Sentence>,
    /// What is going on with it.
    pub states: Vec<StateWords>,
    /// What else has to be known about its computers: where it waits, where it still counts, and where else it's known.
    pub also: Vec<Sentence>,
    /// That it can only be changed on a computer.
    pub on_computer: Option<Sentence>,
    /// What keeps it from counting.
    pub stopped: Vec<StoppedWords>,
    /// Where the person can confirm it.
    pub confirms: Vec<ConfirmWords>,
    /// One for each computer that has a problem with it, in the order of [`places`](phone_permissions::Row::places).
    pub problems: Vec<ProblemWords>,
    /// The button that ends it, or that takes the refusal away.
    pub button: Option<Sentence>,
}

/// Without the words.
impl fmt::Debug for PermissionWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PermissionWords(..)")
    }
}

/// Something that is going on with a permission.
#[derive(Clone, PartialEq, Eq)]
pub struct StateWords {
    /// What it is.
    pub words: Sentence,
    /// The computer whose [state](phone_permissions::Place::state) it says. `None` for a line that says how far a removal is somewhere else.
    pub computer: Option<ComputerKey>,
}

/// Without the words.
impl fmt::Debug for StateWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StateWords(..)")
    }
}

/// What keeps a permission from counting.
#[derive(Clone, PartialEq, Eq)]
pub struct StoppedWords {
    /// What it is.
    pub words: Sentence,
    /// The refusal, if it's on the page, too.
    pub leads_to: Option<OtherRow>,
}

/// Without the words.
impl fmt::Debug for StoppedWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StoppedWords(..)")
    }
}

/// Where the person can confirm a permission.
#[derive(Clone, PartialEq, Eq)]
pub struct ConfirmWords {
    /// The computer.
    pub computer: ComputerKey,
    /// What it waits for there.
    pub waits: Option<Sentence>,
    /// The button.
    pub button: Sentence,
}

/// Without the words.
impl fmt::Debug for ConfirmWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConfirmWords(..)")
    }
}

/// What stands in front of a problem in the words of its computer.
#[derive(Clone, PartialEq, Eq)]
pub struct ProblemWords {
    /// The name of the computer. `None` where the card has it already.
    pub from: Option<Sentence>,
}

/// Without the words.
impl fmt::Debug for ProblemWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProblemWords(..)")
    }
}

/// What a question says, or what stands in its place.
#[derive(Clone, PartialEq, Eq)]
pub enum AskingWords {
    /// Before something is taken back.
    Question(QuestionWords),
    /// Before something is signed.
    Sheet(SheetWords),
    /// There's nothing to ask, or not yet.
    Instead(InsteadWords),
}

/// The words of a question.
#[derive(Clone, PartialEq, Eq)]
pub struct QuestionWords {
    /// What the person is about to do.
    pub title: Sentence,
    /// Who has it.
    pub whom: Sentence,
    /// The question's own [sentence](phone_permissions::Question::sentence) in the person's language. It's there when that only names what a
    /// signed permission allows, such as "Read, Send", and all of the names are known. Otherwise the screen shows the computer's words.
    pub sentence: Option<Sentence>,
    /// Whom a rule about mail is about, one line for each thing. A computer that isn't paired has its id beside its name here.
    pub mail: Vec<Sentence>,
    /// What a yes leads to, and where it doesn't reach.
    pub afterwards: Vec<Sentence>,
    /// One for each of the [choices](phone_permissions::Question::choices), in the same order.
    pub choices: Vec<ChoiceWords>,
}

/// Without the words.
impl fmt::Debug for QuestionWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuestionWords(..)")
    }
}

/// The words of one choice.
#[derive(Clone, PartialEq, Eq)]
pub struct ChoiceWords {
    /// Where it would happen.
    pub title: Sentence,
    /// Which computers that are, or what stays as it is on the others.
    pub text: Option<Sentence>,
    /// The button for the yes. It always says where.
    pub button: Sentence,
}

/// Without the words.
impl fmt::Debug for ChoiceWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChoiceWords(..)")
    }
}

/// The words around what is signed.
#[derive(Clone, PartialEq, Eq)]
pub struct SheetWords {
    /// What the person is about to do.
    pub title: Sentence,
    /// How many of those that wait are on this sheet, when it's not all of them.
    pub some: Option<Sentence>,
    /// One for each of [`parts`](phone_permissions::Sheet::parts), in the same order.
    pub parts: Vec<PartWords>,
    /// One for each of [`left_out`](phone_permissions::Sheet::left_out), in the same order.
    pub left_out: Vec<LeftOutWords>,
    /// What a yes leads to.
    pub afterwards: Vec<Sentence>,
    /// The button that signs, or that Android is asking the person. `None` when this phone can't sign.
    pub button: Option<Sentence>,
    /// The button until the end of the sheet was in sight.
    pub scroll: Option<Sentence>,
    /// Why this phone can't sign.
    pub blocked: Option<Sentence>,
    /// Why nothing was signed.
    pub not_signed: Option<Sentence>,
}

/// Without the words.
impl fmt::Debug for SheetWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SheetWords(..)")
    }
}

/// Below the lines of one part that is signed.
#[derive(Clone, PartialEq, Eq)]
pub struct PartWords {
    /// On which computers it counts then, and when it ends.
    pub reach: Vec<Sentence>,
}

/// Without the words.
impl fmt::Debug for PartWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PartWords(..)")
    }
}

/// What stands in the place of a question.
#[derive(Clone, PartialEq, Eq)]
pub struct InsteadWords {
    /// Why there's nothing to ask. `None` when each row has a reason of its own.
    pub title: Option<Sentence>,
    /// One for each row that was left out, in the order of the rows. Empty when one reason holds for all of them.
    pub left_out: Vec<LeftOutWords>,
}

/// A permission that can't be signed together with the others.
#[derive(Clone, PartialEq, Eq)]
pub struct LeftOutWords {
    /// Its [words](phone_permissions::OtherRow::words) in the person's language, when they only name what a signed permission allows and all of
    /// the names are known. Otherwise the screen shows the computer's words.
    pub name: Option<Sentence>,
    /// Why it's left out.
    pub reason: Sentence,
}

/// Without the words.
impl fmt::Debug for LeftOutWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LeftOutWords(..)")
    }
}

/// Without the words.
impl fmt::Debug for InsteadWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InsteadWords(..)")
    }
}

/// Without the words.
impl fmt::Debug for AskingWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Question(_) => "Question(..)",
            Self::Sheet(_) => "Sheet(..)",
            Self::Instead(_) => "Instead(..)",
        })
    }
}
