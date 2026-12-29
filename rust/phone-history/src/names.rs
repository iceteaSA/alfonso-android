//! Who and where, in the words of the person: the names of Fonsos and devices behind the ids of the computers.

use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

use phone_merge::FonsoId;
use phone_permissions::{ComputerName, Fonso};

use crate::{
    entry::{AnsweredBy, Asker, Entry},
    lane::Lane,
    limits,
    rows::{Answer, By, Detail, Device, DeviceKind, Given, Named, Row, Who},
    words::{one_line, whole},
};

/// A name that a module of a computer has for itself, such as `reserved:aft`. Nobody should read it.
const RAW: &str = "reserved:";

/// What the phone knows.
#[derive(Debug, Default)]
pub(crate) struct Names {
    pub fonsos: Vec<Fonso>,
    /// The id of this phone, as the computers write it down.
    pub own_device: Option<Arc<str>>,
    pub language: phone_causes::Language,
}

impl Names {
    /// The phone's own name for a Fonso is the newest. One that it doesn't have any more is called as its computer calls it.
    fn fonso(&self, id: &str, lane: &Lane) -> Named {
        let known = self.fonsos.iter().find(|fonso| fonso.id.as_str() == id);
        let name = known.map(|fonso| &fonso.name);
        Named {
            id: id.into(),
            name: name.or_else(|| lane.names.get(id)).cloned(),
        }
    }

    fn who(&self, asker: &Asker, lane: &Lane) -> Who {
        let label = asker.label.as_deref();
        let Some(id) = &asker.fonso else {
            let label = label.filter(|label| !label.starts_with(RAW));
            let label = label.and_then(|label| one_line(label, limits::NAME));
            return label.map_or(Who::NotNamed, Who::Other);
        };
        let mut fonso = self.fonso(id, lane);
        if fonso.name.is_none() {
            // A computer that doesn't know the name puts the id there.
            let label = label.filter(|label| **label != **id);
            let label = label.and_then(|label| phone_permissions::readable(label, limits::NAME));
            fonso.name = label.map(Into::into);
        }
        match asker.is_worker {
            true => Who::Worker {
                of: fonso,
                title: asker.worker_title.clone(),
            },
            false => Who::Fonso(fonso),
        }
    }

    fn by(&self, by: &AnsweredBy, lane: &Lane) -> By {
        match by {
            AnsweredBy::NotKnown | AnsweredBy::Fonso(None) => By::NotKnown,
            AnsweredBy::Fonso(Some(id)) => By::Fonso(self.fonso(id, lane)),
            AnsweredBy::Person {
                device,
                name,
                kind,
                is_removed,
                is_at_the_computer,
            } => By::You(if device.is_some() && *device == self.own_device {
                Device::ThisPhone
            } else if *is_removed {
                Device::NoLongerPaired {
                    name: name.clone(),
                    kind: *kind,
                }
            } else if let Some(name) = name {
                Device::Other {
                    name: name.clone(),
                    kind: *kind,
                }
            } else if *is_at_the_computer && device.is_none() {
                Device::AlfonsoOn(lane.name.name.clone())
            } else {
                Device::NotKnown
            }),
        }
    }

    fn for_whom(&self, entry: &Entry, lane: &Lane) -> Vec<Named> {
        let ids = entry.for_whom.iter();
        ids.map(|id| self.fonso(id, lane)).collect()
    }

    /// The row, without its computer, and a number that is the same for two rows that read the same.
    pub fn row(&self, entry: &Entry, lane: &Lane) -> (Row, u64) {
        let words = entry.summary.as_ref().or(entry.title.as_ref());
        let row = Row {
            key: lane.key_of(entry),
            at: entry.at,
            who: self.who(&entry.asker, lane),
            for_whom: self.for_whom(entry, lane),
            what: entry.what.clone(),
            asked: words.and_then(|words| one_line(words, limits::ASKED)),
            given: entry.given(),
            by: self.by(&entry.by, lane),
            computer: None,
            wording: self.wording(entry, lane, true),
        };
        let mut reads = DefaultHasher::new();
        (&row.who, &row.for_whom).hash(&mut reads);
        (&row.asked, &row.given.answer, row.given.effect).hash(&mut reads);
        match &row.by {
            By::Fonso(fonso) => fonso.hash(&mut reads),
            // "Alfonso on studio" reads the same, whether it happened on studio or was only answered there.
            By::You(
                Device::AlfonsoOn(name)
                | Device::Other {
                    name,
                    kind: DeviceKind::Computer,
                },
            ) => (2, name).hash(&mut reads),
            By::You(Device::Other { name, .. }) => (1, name).hash(&mut reads),
            By::You(Device::ThisPhone) => 3.hash(&mut reads),
            By::You(Device::NoLongerPaired { name, .. }) => (4, name).hash(&mut reads),
            By::You(Device::NotKnown) => 5.hash(&mut reads),
            By::NotKnown => 6.hash(&mut reads),
        }
        (row, reads.finish())
    }

    pub fn answer(&self, entry: &Entry, lane: &Lane) -> Answer {
        let details = |all: &[crate::entry::Told]| {
            let one = |told: &crate::entry::Told| Detail {
                label: told.label.clone(),
                text: whole(&told.text),
                is_command: told.is_command,
            };
            all.iter().map(one).collect::<Vec<_>>()
        };
        let line = |text: &Option<Box<str>>| one_line(text.as_deref()?, usize::MAX);
        let who = self.who(&entry.asker, lane);
        let for_whom = self.for_whom(entry, lane);
        let asker = match &who {
            Who::Fonso(fonso) | Who::Worker { of: fonso, .. } => Some(fonso),
            Who::Other(_) | Who::NotNamed => None,
        };
        let permissions_of = match entry.is_standing {
            true => asker.into_iter().chain(&for_whom).cloned().collect(),
            false => Vec::new(),
        };
        Answer {
            key: lane.key_of(entry),
            at: entry.at,
            computer: lane.name.clone(),
            who,
            for_whom,
            what: entry.what.clone(),
            summary: line(&entry.summary),
            title: line(&entry.title),
            prompt: entry.prompt.as_deref().map(whole).unwrap_or_default(),
            target: entry.target.clone(),
            facts: details(&entry.facts),
            details: details(&entry.details),
            refused: details(&entry.refused),
            picked: entry.picked.clone(),
            given: entry.given(),
            by: self.by(&entry.by, lane),
            is_verified: entry.is_verified,
            is_shortened: entry.is_shortened,
            is_incomplete: !entry.is_whole,
            permissions_of,
            wording: self.wording(entry, lane, false),
        }
    }

    fn wording(&self, entry: &Entry, lane: &Lane, for_list: bool) -> Option<crate::EntryWording> {
        crate::EntryWording::read(
            &entry.filed.as_ref()?.0,
            &lane.name,
            lane.computer.machine.as_deref(),
            self.language,
            for_list,
        )
    }

    /// Everybody that can be chosen, by name.
    pub fn choices(&self, lanes: &[Lane]) -> Arc<[Named]> {
        let mut all: BTreeMap<&str, &Arc<str>> = BTreeMap::new();
        for lane in lanes.iter().rev() {
            all.extend(lane.names.iter().map(|(id, name)| (&**id, name)));
        }
        all.extend((self.fonsos.iter()).map(|fonso| (fonso.id.as_str(), &fonso.name)));
        let mut all: Vec<(String, Named)> = (all.into_iter())
            .map(|(id, name)| {
                let id = FonsoId::from(id);
                let name = Some(name.clone());
                (
                    phone_permissions::folded(name.as_deref().unwrap_or_default()),
                    Named { id, name },
                )
            })
            .collect();
        all.sort_by(|(one, _), (other, _)| one.cmp(other));
        all.into_iter().map(|(_, named)| named).collect()
    }
}

impl Entry {
    fn given(&self) -> Given {
        Given {
            effect: self.effect,
            answer: self.answer.clone(),
        }
    }
}

impl Row {
    /// The same row, with the computer named or not.
    pub(crate) fn on(&self, computer: Option<Arc<ComputerName>>) -> Self {
        Self {
            computer,
            ..self.clone()
        }
    }
}
