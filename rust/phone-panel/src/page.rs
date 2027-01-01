//! What the screen shows. It's always whole, and has no sentence.

use std::sync::Arc;

use phone_causes::Sentence;

use crate::answers::NotChanged;
use crate::choice::STANDARD;
use crate::models::Empty;

/// The line of the model with what stands below it, and the list behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The line of the model.
    pub line: Line,
    /// For now another model answers in place of the chosen one. It stands right below the line, beside everything else.
    pub stands_in: Option<StandsIn>,
    /// The one quiet line below that.
    pub below: Below,
    /// A waiting change, in the place of the quiet line.
    pub change: Option<ChangeRow>,
    /// The open question about changing the model.
    pub sheet: Option<ChangeSheet>,
    /// The list, also while it isn't open, so that it's there at once.
    pub list: List,
    /// The computer has said all of this since the panel was opened, and nothing more is asked. Names of models can still come. **The
    /// screen shows nothing for it.** It's for whoever has to know that this isn't what was known before.
    pub is_current: bool,
}

/// Identifies what the person saw, not just which button they pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecisionId(pub u64);

/// An accepted change that has not taken effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeRow {
    /// What this row was made from.
    pub seen: DecisionId,
    /// What it says when read or spoken.
    pub text: Sentence,
    /// The change was tried and didn't happen.
    pub problem: bool,
    /// The direct action for a screen reader.
    pub keep: Sentence,
}

/// The words and actions of the open question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeSheet {
    /// The version of the question that was drawn, including its costs.
    pub seen: DecisionId,
    /// The question or the state of a waiting change.
    pub title: Sentence,
    /// Lines shared by the offered actions.
    pub lines: Vec<ChangeLine>,
    /// The actions in the order they are shown.
    pub buttons: Vec<ChangeButton>,
}

/// A line in the model change sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeLine {
    /// What the person reads or hears.
    pub says: Sentence,
    /// How to mark the line.
    pub kind: ChangeLineKind,
}

/// The mark beside a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeLineKind {
    /// A reading is in progress.
    Reading,
    /// The current model is held by a limit.
    Holds,
    /// A model or the reading is unavailable, or a change failed.
    Problem,
    /// A consequence of applying the change.
    Cost,
}

/// One action in the open question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeButton {
    /// The id the screen gives back.
    pub id: Arc<str>,
    /// What the button says.
    pub title: Sentence,
    /// The consequences or explanations for this action alone.
    pub below: Vec<Sentence>,
    /// Whether this action is filled.
    pub filled: bool,
}

/// The line of the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// Nobody has said anything yet. The line keeps its room.
    NotKnown,
    /// The Fonso's program chooses its model itself, so a tap does nothing. `None` when nobody has said which one it is.
    Fixed(Option<Shown>),
    /// A tap opens the list.
    Chosen(Shown),
}

/// A model on the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The id of who offers it, for its mark.
    pub provider: Arc<str>,
    /// The model by its id there.
    pub model: Arc<str>,
    /// What the model is called, or its whole id when nobody has a name for it.
    pub name: Arc<str>,
    /// The effort, also one that nobody has chosen and that is sent anyway.
    pub effort: Option<Arc<str>>,
    /// The speed. `None` for the standard one, which nobody mentions.
    pub speed: Option<Speed>,
}

/// One model answers for another one. Both by their names, or by their ids when nobody has a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandsIn {
    /// The one that was chosen.
    pub requested: Arc<str>,
    /// The one that answers.
    pub answered: Arc<str>,
}

/// The quiet line below the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Below {
    /// Nothing, and nothing will come by itself.
    Nothing,
    /// What tells the model apart isn't known yet. The line keeps its room.
    Room,
    /// A change is on its way.
    Changing,
    /// The answer to a change was lost, and it's being read what the Fonso runs with.
    Checking,
    /// It wasn't changed.
    NotChanged(NotChanged),
    /// The model of the line applies from the next message.
    FromTheNextMessage,
    /// What tells the model apart from others in the list.
    Apart(Apart),
}

/// What tells a model apart. At least one of the two is there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Apart {
    /// Who offers it, when another model in the list has the same name.
    pub provider: Option<Provider>,
    /// Each use of it costs money.
    pub per_token: bool,
}

/// Who offers a model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provider {
    /// Its id.
    pub id: Arc<str>,
    /// What it's called.
    pub name: Arc<str>,
    /// The catalog has that name. Otherwise it's made out of the id, and somebody else may have a better one.
    pub is_named: bool,
}

/// The list of models.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// It's open. A tap on a row closes it by itself, and one on a chip doesn't.
    pub is_open: bool,
    /// What there is to see.
    pub is: ListIs,
    /// The models in the computer's order, as far as the search finds them.
    pub rows: Arc<[Row]>,
}

/// What there is to see in the place of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListIs {
    /// No list has ever come, and one is being read.
    Reading,
    /// No list has ever come, and the last try has failed.
    Failed,
    /// The computer has no model to choose from, and says why if it knows it.
    NothingToChoose(Option<Empty>),
    /// The search finds nothing for these words.
    NothingFound(Arc<str>),
    /// Rows.
    Here,
}

/// A model in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The id of who offers it, for its mark and for a tap.
    pub provider: Arc<str>,
    /// The model by its id there, for a tap.
    pub model: Arc<str>,
    /// What it's called, or its whole id when nobody has a name for it.
    pub name: Arc<str>,
    /// What tells it apart. Its line has its room in every row.
    pub apart: Option<Apart>,
    /// It's the current one, or the one that the person has just chosen. The list opens here.
    pub is_current: bool,
    /// Its efforts, from none to the most.
    pub efforts: Vec<EffortChip>,
    /// Its speeds. None when there's only the standard one.
    pub speeds: Vec<SpeedChip>,
}

/// An effort of a model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffortChip {
    /// The computer's word for it, which is what the chip says, too.
    pub effort: Arc<str>,
    /// It's sent when nobody chooses one.
    pub is_default: bool,
    /// It's the choice of the current model.
    pub is_chosen: bool,
}

/// A speed of a model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeedChip {
    /// Which one.
    pub speed: Speed,
    /// It's the choice of the current model.
    pub is_chosen: bool,
}

/// How fast a model answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speed {
    /// "Standard"
    Standard,
    /// "Fast"
    Fast,
    /// "Ultrafast"
    Ultrafast,
    /// One that this version doesn't know.
    Other {
        /// The computer's word for it.
        word: Arc<str>,
        /// The same with a capital first letter, to be shown.
        name: Arc<str>,
    },
}

impl Speed {
    /// The speed of this word of a computer.
    pub(crate) fn of(word: &str) -> Self {
        match word {
            STANDARD => Self::Standard,
            "fast" => Self::Fast,
            "ultrafast" => Self::Ultrafast,
            other => Self::Other {
                word: other.into(),
                name: capitalized(other).into(),
            },
        }
    }

    /// The computer's word for it.
    pub fn word(&self) -> &str {
        match self {
            Self::Standard => STANDARD,
            Self::Fast => "fast",
            Self::Ultrafast => "ultrafast",
            Self::Other { word, .. } => word,
        }
    }

    /// Its place among the chips. Those that this version doesn't know stay in the computer's order.
    pub(crate) fn place(&self) -> usize {
        match self {
            Self::Standard => 0,
            Self::Fast => 1,
            Self::Ultrafast => 2,
            Self::Other { .. } => 3,
        }
    }
}

pub(crate) fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}
