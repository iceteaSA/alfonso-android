//! The rows of the page: what they say, and how they get to the screen.
//!
//! `row` has the finished rows, `line` what each is made from, `made` makes them, `text` is the one place where a text
//! becomes what the screen shows, `fonsos` counts who is named in the rows, `unclosed` gives a text that is being written without the marks that the shared rules add to it, and
//! `list` knows what the screen has already and what it still needs.

mod account_wait;
mod colors;
mod fonsos;
mod line;
mod list;
mod made;
mod named;
mod row;
mod text;
mod unclosed;
mod whole;

pub(crate) use fonsos::{Fonsos, NamedIn};
pub(crate) use line::{Deletes, Line, OwnRow, entry_in, entry_of};
pub(crate) use list::{List, Share};
pub(crate) use made::{Fetched, call as call_of, call_of_input};
pub(crate) use named::Names;
pub use row::{
    Above, Answer, ArrivalOpens, Call, CallState, Changes, File, FileKey, FileOpens, Flow, Fresh,
    Key, Letter, Note, Notice, OnRefused, Own, PeerThread, Person, Picture, ProgramCard, Question,
    Remark, Row, Says, Sign, Stands, Stays, Stretch, Tone, VoiceCall, Who, Words,
};
pub(crate) use text::{cut, units};
pub(crate) use unclosed::{Sources, Unclosed, is_cut};
pub use whole::{AllOf, RowCopy, WholeText};

use crate::events::Millis;

/// One step from the page that the screen has to the next one.
///
/// Done in their order, each finds the rows that it names. [`apply`] is their plain meaning.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// A new row, right after the one with the key `after`, or at the top.
    Put {
        /// The row.
        row: Row,
        /// The row before it.
        after: Option<Key>,
        /// The row that it goes on for, which has had this key until now. That one goes without a change of its own. A
        /// list that holds the page still by the key of its first visible row has to follow it here.
        was: Option<Key>,
    },
    /// The row with this key says something else, in its place.
    Replace {
        /// The row.
        row: Row,
    },
    /// The row with this key goes.
    Remove {
        /// Its key.
        key: Key,
    },
    /// Something of the row beside its words is new. The words stay, and `row` comes without them.
    Beside {
        /// The row.
        row: Row,
    },
    /// The words of a row go on, or something of them has changed.
    Words {
        /// The row.
        key: Key,
        /// The steps from the words that the screen has to the new ones. There are none when only the flow is another.
        changes: Vec<phone_words::Change>,
        /// How the words go on from here.
        flow: Flow,
    },
    /// The next part of a long text that the person has typed, or of a line of the app.
    Typed {
        /// The row.
        key: Key,
        /// Where the new part begins, in UTF-16 units. That's always the end of the text that the screen has.
        from: u32,
        /// The new part.
        text: String,
    },
}

impl Change {
    fn weight(&self) -> usize {
        match self {
            Change::Put { row, after, was } => {
                let key = |key: &Option<Key>| key.as_ref().map_or(0, |key| key.len());
                row.weight() + key(after) + key(was)
            }
            Change::Replace { row } | Change::Beside { row } => row.weight(),
            Change::Remove { key } => 8 + key.len(),
            Change::Words { key, changes, .. } => {
                let changes = changes.iter().map(phone_words::Change::weight);
                24 + key.len() + changes.sum::<usize>()
            }
            Change::Typed { key, text, .. } => 24 + key.len() + text.len(),
        }
    }
}

/// What a change says that the screen can't have received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Astray(pub String);

/// Does the changes of a batch to the rows that the screen has.
///
/// This is what a batch means. The app does the same in its own list, and the tests hold everything to this.
///
/// # Errors
///
/// When a change names a row that isn't there, puts one that is there already, or adds words elsewhere than at the end.
pub fn apply(rows: &mut Vec<Row>, changes: &[Change]) -> Result<(), Astray> {
    let place = |rows: &[Row], key: &Key| {
        let mut all = rows.iter();
        all.position(|row| row.key == *key)
            .ok_or_else(|| Astray(format!("there is no row {key}")))
    };
    for change in changes {
        match change {
            Change::Put { row, after, was } => {
                if let Some(was) = was {
                    rows.remove(place(rows, was)?);
                }
                if place(rows, &row.key).is_ok() {
                    return Err(Astray(format!("there is a row {} already", row.key)));
                }
                let at = match after {
                    Some(after) => place(rows, after)? + 1,
                    None => 0,
                };
                rows.insert(at, row.clone());
            }
            Change::Replace { row } => {
                let at = place(rows, &row.key)?;
                rows[at] = row.clone();
            }
            Change::Remove { key } => {
                rows.remove(place(rows, key)?);
            }
            Change::Beside { row } => {
                let at = place(rows, &row.key)?;
                let words = rows[at].words_mut().map(std::mem::take);
                rows[at] = row.clone();
                match (rows[at].words_mut(), words) {
                    (Some(new), Some(words)) => *new = words,
                    _ => return Err(Astray(format!("{} has no words to keep", row.key))),
                }
            }
            Change::Words { key, changes, flow } => {
                let at = place(rows, key)?;
                let row = &mut rows[at];
                let held = row
                    .words_mut()
                    .ok_or_else(|| Astray(format!("{key} has no words")))?;
                phone_words::apply(held, changes)
                    .map_err(|its| Astray(format!("in {key}: {}", its.0)))?;
                if let Some(held) = row.flow_mut() {
                    *held = *flow;
                }
            }
            Change::Typed { key, from, text } => {
                let at = place(rows, key)?;
                let row = &mut rows[at];
                let held = row
                    .typed_mut()
                    .ok_or_else(|| Astray(format!("{key} has no text")))?;
                if text::units(held) != *from {
                    return Err(Astray(format!("the text of {key} doesn't end at {from}")));
                }
                held.push_str(text);
            }
        }
    }
    Ok(())
}

/// What the rows of one page have cost so far. The tests hold these numbers, and never a time, to their limits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// How many times the shared rules have named a row as new, changed or gone.
    pub named: u64,
    /// How many rows were made for the screen.
    pub made: u64,
    /// How many bytes of text were copied for the screen.
    pub letters: u64,
    /// How many rows of the page were passed on the way to another one.
    pub passed: u64,
    /// How many entries of the chat the shared rules have made into parts. Only counted with the feature `counts`.
    pub entries: u64,
    /// The same for the parts of the chat that were folded.
    pub parts: u64,
}

/// The limits of one batch.
pub(crate) const MOST: Share = Share {
    rows: 200,
    bytes: 256 * 1024,
};

/// The first batch of a page has the rows around the place where the chat opens, about two screens of them, so that
/// there are words on the screen before the rest is made.
pub(crate) const FIRST: Share = Share {
    rows: 60,
    bytes: 256 * 1024,
};

/// After so long without a new word, nothing waits for the next one any more.
pub(crate) const PAUSE: Since = 1_000;

/// When a text's new words came: see [`Fresh`].
pub(crate) type Since = Millis;
