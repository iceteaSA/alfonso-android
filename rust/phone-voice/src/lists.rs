//! The word lists: one for each Fonso on each computer, kept by its version.
//!
//! A list says which words the engine should know, and where speech may go. It belongs to the computer that has said it, because a
//! person's settings there are that computer's.

use std::collections::BTreeMap;

use chat_outbox::{ComputerId, FonsoId, Millis};
use upload_pieces::Pause;

use crate::events::{CallId, Change, Record, WriteId};
use crate::failure::Failure;
use crate::recording::{read, record};
use crate::wire::WordList;

pub(crate) type Key = (ComputerId, FonsoId);

#[derive(Debug, Default)]
pub(crate) struct Lists {
    all: BTreeMap<Key, Held>,
}

#[derive(Debug, Default)]
pub(crate) struct Held {
    pub list: Option<WordList>,
    /// Somebody wants to know whether it's still the right one.
    pub is_wanted: bool,
    pub call: Option<CallId>,
    pub pause: Pause,
    /// The computer doesn't give it.
    pub trouble: Option<Failure>,
    is_changed: bool,
    writing: Option<WriteId>,
    /// Its computer isn't paired any more.
    is_over: bool,
}

impl Lists {
    pub fn found(&mut self, key: Key, kept: &Record) {
        let held = self.all.entry(key).or_default();
        held.list = read(kept);
    }

    pub fn computers(&self) -> impl Iterator<Item = &ComputerId> {
        self.all.keys().map(|(computer, _)| computer)
    }

    pub fn list(&self, key: &Key) -> Option<&WordList> {
        self.all.get(key)?.list.as_ref()
    }

    pub fn get(&mut self, key: &Key) -> Option<&mut Held> {
        self.all.get_mut(key)
    }

    /// The list is asked for once more, whatever was answered before.
    pub fn read_again(&mut self, key: Key) {
        let held = self.all.entry(key).or_default();
        held.is_wanted = true;
        held.is_over = false;
        held.trouble = None;
    }

    /// A recording can't go on without it. Gives back why it doesn't come, if the computer has refused it.
    pub fn is_needed(&mut self, key: Key) -> Option<Failure> {
        let held = self.all.entry(key).or_default();
        held.is_wanted = held.trouble.is_none();
        held.is_over = false;
        held.trouble.clone()
    }

    /// Takes an answer. `None` says that nothing has changed since the version that was named. `false` when there was none.
    pub fn has_come(&mut self, key: &Key, list: Option<WordList>) -> bool {
        let Some(held) = self.all.get_mut(key) else {
            return true;
        };
        held.pause.goes_well();
        held.is_wanted = false;
        if let Some(list) = list {
            held.is_changed |= held.list.as_ref() != Some(&list);
            held.list = Some(list);
        }
        held.list.is_some()
    }

    pub fn new_session(&mut self, computer: &ComputerId) {
        for ((its, _), held) in &mut self.all {
            if its == computer {
                held.pause.goes_well();
            }
        }
    }

    pub fn is_unpaired(&mut self, computer: &ComputerId) {
        for ((its, _), held) in &mut self.all {
            if its == computer {
                *held = Held {
                    is_changed: true,
                    is_over: true,
                    writing: held.writing,
                    ..Held::default()
                };
            }
        }
    }

    /// Those that have to be asked for, apart from the time and the computer.
    pub fn wanted(&self) -> Vec<(Key, Pause)> {
        let is_due = |held: &Held| held.is_wanted && held.call.is_none();
        let all = self.all.iter().filter(|(_, held)| is_due(held));
        all.map(|(key, held)| (key.clone(), held.pause)).collect()
    }

    pub fn has_to_be_stored(&self) -> bool {
        self.all.values().any(Held::is_due)
    }

    pub fn store(&mut self, number: WriteId, changes: &mut Vec<Change>) {
        for ((computer, fonso), held) in &mut self.all {
            if !held.is_due() {
                continue;
            }
            held.is_changed = false;
            held.writing = Some(number);
            let (computer, fonso) = (computer.clone(), fonso.clone());
            changes.push(match &held.list {
                Some(list) => Change::KeepList {
                    computer,
                    fonso,
                    record: record(list),
                },
                None => Change::ForgetList { computer, fonso },
            });
        }
    }

    /// `true` if one of them was in this write.
    pub fn stored(&mut self, number: WriteId, is_stored: bool) -> bool {
        let mut is_ours = false;
        for held in self.all.values_mut() {
            if held.writing.take_if(|its| *its == number).is_some() {
                is_ours = true;
                held.is_changed |= !is_stored;
            }
        }
        let is_left = |held: &Held| !held.is_over || held.is_changed || held.writing.is_some();
        self.all.retain(|_, held| is_left(held));
        is_ours
    }

    pub fn pauses(&mut self, key: &Key, now: Millis) {
        if let Some(held) = self.all.get_mut(key) {
            held.pause.pauses(now);
        }
    }
}

impl Held {
    fn is_due(&self) -> bool {
        self.is_changed && self.writing.is_none()
    }
}
