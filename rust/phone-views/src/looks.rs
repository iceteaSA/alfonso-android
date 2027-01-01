//! Looks into the lists, for what is made elsewhere: the page of a single question or approval, which needs the rows as they
//! came, and whoever reads a Fonso's chat or writes to it, which needs its address.

use std::{collections::HashMap, sync::Arc};

use phone_merge::{
    ApprovalId, ApprovalKey, ComputerKey, FonsoId, FonsoRow, Location, PlaceStatus, QuestionId,
};
use phone_wire::{FleetRow, Json, Repository};

use crate::{
    bell::Asker,
    computers::{self, ComputerName},
    faces::{Face, FaceIn},
    facts::{Facts, Who},
    input::{PairedComputer, Part, Reach},
    said::Said,
    settled::Settled,
    views::Views,
};

/// A question as the common list of all computers has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedQuestion {
    /// The computer that gets the answer.
    pub computer: ComputerKey,
    /// The whole row as it came. `None` while no computer lists it, because its Fonso is just moving, and for a row that
    /// this version can't read.
    pub record: Option<Json>,
    /// The Fonso is moving, and for the moment no computer lists the question.
    pub moving: bool,
    /// The Fonso that it counts for.
    pub fonso: Option<FonsoId>,
}

/// Where the chat of a Fonso is, by the last word of the computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatOf {
    /// Here. The Fonso needn't be at work, or even awake.
    At {
        /// The computer.
        computer: ComputerKey,
        /// The program that runs it, as the computer calls it.
        harness: String,
        /// The session, as the computer names it.
        session: String,
    },
    /// The Fonso is on its way to another computer or another program.
    Moving,
    /// The Fonso lives on a computer that this phone isn't paired with.
    OutOfReach,
    /// It rests in an archive.
    Archived,
    /// Nobody can say it: no computer has told it since the start, the computers contradict each other, or the Fonso has no
    /// session at the moment.
    Unknown,
}

/// A Fonso as [`Views::known_fonsos`] gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownFonso {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Its name, if some computer has said it.
    pub name: Option<Arc<str>>,
    /// What its project is called.
    pub project: Option<Arc<str>>,
    /// Which project that is.
    pub project_id: Option<Arc<str>>,
    /// It leads its project.
    pub leads: bool,
    /// What its computer says about it, whole. `None` when that one has no row of it, or none that this version can read.
    pub row: Option<Arc<FleetRow>>,
    /// Its face in the rows of the home page.
    pub face: Face,
    /// The paired computer that it's on.
    pub on: Option<ComputerKey>,
    /// Where its chat is.
    pub chat: ChatOf,
}

/// Where a Fonso runs, by the last word of the computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Runs {
    /// On this computer.
    On {
        /// The computer.
        computer: ComputerKey,
        /// How often it had moved when it came there. With the same number it has been there all the while. `None` if the
        /// computers don't count it.
        moves: Option<i64>,
    },
    /// It's just on its way from one computer to another.
    Moving,
    /// On a computer that this phone isn't paired with.
    NotPaired,
    /// Nobody can say it: the computers contradict each other, it rests in an archive, or it has never run.
    Unknown,
}

impl Views {
    /// Read the current holder, not the filtered dock. A chat can also open from a notice.
    pub fn admission(&self, fonso: &FonsoId) -> Option<(&ComputerKey, &str, bool)> {
        let row = self.merged.fonsos.iter().find(|row| row.fonso == *fonso)?;
        let Location::On(key) = &row.location else {
            return None;
        };
        let run = row.run.as_ref()?;
        let held = run.carry.held.as_ref()?;
        let reason = held.admission.as_deref()?;
        let said = self.said.iter().find(|said| said.paired.key == *key)?;
        (run.carry.readable
            && run.carry.switch.is_none()
            && !matches!(row.place, Some(Some(_)))
            && said.fleet_is_new()
            && said.reach == Reach::Answering)
            .then_some((key, reason, held.why != crate::HeldBack::CouldntStart))
    }

    /// Where this Fonso runs. A change of the program that it runs in is no move here: everything of it stays on its
    /// computer.
    pub fn runs(&self, fonso: &FonsoId) -> Runs {
        let Some(row) = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso) else {
            return Runs::Unknown;
        };
        match &row.location {
            Location::On(_) if matches!(&row.place, Some(Some(_))) => Runs::Moving,
            Location::On(computer) => Runs::On {
                computer: computer.clone(),
                moves: row.epoch,
            },
            Location::Elsewhere {
                not_paired: true, ..
            } => Runs::NotPaired,
            Location::Elsewhere { .. }
            | Location::Archived
            | Location::NotRunning
            | Location::Unknown => Runs::Unknown,
        }
    }

    /// Every Fonso that is on a paired computer, with this computer and how often the Fonso had moved when it came there. A Fonso
    /// that is just leaving is still where it was.
    pub fn places(&self) -> Vec<(FonsoId, ComputerKey, Option<i64>)> {
        let rows = self.merged.fonsos.iter();
        let place = rows.filter_map(|row| match &row.location {
            Location::On(computer) => Some((row.fonso.clone(), computer.clone(), row.epoch)),
            _ => None,
        });
        place.collect()
    }

    /// The same for one Fonso. `None` when it's on no paired computer, or nobody knows it.
    pub fn place_of(&self, fonso: &FonsoId) -> Option<(ComputerKey, Option<i64>)> {
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso)?;
        match &row.location {
            Location::On(computer) => Some((computer.clone(), row.epoch)),
            _ => None,
        }
    }

    /// The Fonsos that run on one of these computers and aren't just moving, in the order of the home page's list.
    pub fn settled_on(&self, computers: &[ComputerKey]) -> impl Iterator<Item = &FonsoId> {
        let there = self.merged.fonsos.iter().filter(|row| {
            let on = match &row.location {
                Location::On(computer) => computers.contains(computer),
                _ => false,
            };
            let is_moving = row.place.as_ref().is_some_and(Option::is_some);
            on && !is_moving
        });
        there.map(|row| &row.fonso)
    }

    /// Where the chat of this Fonso is.
    ///
    /// **Only what a computer has said since the start counts,** because an address from the disk can be that of a chat that
    /// the Fonso has left. A computer that has fallen silent since then keeps its Fonsos.
    pub fn chat_of(&self, fonso: &FonsoId) -> ChatOf {
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso);
        row.map_or(ChatOf::Unknown, |row| self.chat_in(row))
    }

    /// Whether an unknown chat location is news from the computers, rather than a lack of answers at startup.
    pub fn has_read_chat_place(&self, fonso: &FonsoId) -> bool {
        let holder = self.computer_of(fonso);
        let mut computers = self.said.iter().zip(&self.known.computers);
        computers.any(|(said, known)| {
            holder.as_ref() == Some(&said.paired.key) && said.fleet_is_new()
                || said.places_are_new()
                    && known
                        .places
                        .iter()
                        .flatten()
                        .any(|place| &place.fonso == fonso)
        }) || !self.said.is_empty() && self.said.iter().all(Said::places_are_new)
    }

    fn chat_in(&self, row: &FonsoRow<Facts>) -> ChatOf {
        let fonso = &row.fonso;
        let holder = match &row.location {
            Location::On(computer) => computer,
            Location::Archived if self.was_told(fonso, PlaceStatus::Archived) => {
                return ChatOf::Archived;
            }
            Location::Elsewhere {
                not_paired: true, ..
            } if self.was_told(fonso, PlaceStatus::HeldElsewhere) => return ChatOf::OutOfReach,
            Location::Archived
            | Location::Elsewhere { .. }
            | Location::NotRunning
            | Location::Unknown => return ChatOf::Unknown,
        };
        let said = self.said.iter().find(|said| said.paired.key == *holder);
        if matches!(&row.place, Some(Some(_))) && said.is_some_and(Said::places_are_new) {
            return ChatOf::Moving;
        }
        if !said.is_some_and(Said::fleet_is_new) {
            return ChatOf::Unknown;
        }
        let run = row.run.as_ref().map(|run| &*run.carry);
        let switches = run.is_some_and(|run| run.switch.is_some());
        if switches {
            return ChatOf::Moving;
        }
        let address = run.and_then(|run| run.harness.clone().zip(run.session.clone()));
        address.map_or(ChatOf::Unknown, |(harness, session)| ChatOf::At {
            computer: holder.clone(),
            harness,
            session,
        })
    }

    /// Whether a computer has said this about the place of a Fonso since the start.
    fn was_told(&self, fonso: &FonsoId, status: PlaceStatus) -> bool {
        let mut computers = self.said.iter().zip(&self.known.computers);
        computers.any(|(said, known)| {
            let mut places = known.places.iter().flatten();
            said.places_are_new()
                && places.any(|place| place.fonso == *fonso && place.status == status)
        })
    }
}

/// Everything that waits in the list of one computer, for whoever has to know what is *not* in it any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WholeList {
    /// The questions. They move with their Fonso, so these are the ones of all computers.
    Questions {
        /// Their ids, also of those that are kept for later and those that are on their way between two computers.
        ids: Vec<QuestionId>,
        /// A question of any computer can wait although it isn't among these: a Fonso has moved to a computer whose questions
        /// weren't read since, or another computer has one whose id can't be read.
        may_be_missing: bool,
    },
    /// The approvals of this computer, each with its round. One that can't be read has none.
    Approvals(Vec<(ApprovalId, Option<u64>)>),
}

impl Views {
    /// This computer has still to say where the Fonsos are, or to say it once more.
    pub fn places_are_wanted(&self, computer: &ComputerKey) -> bool {
        let said = (self.said.iter()).find(|said| said.paired.key == *computer);
        said.is_some_and(|said| said.is_wanted(Part::Places))
    }

    /// A question of any computer can wait although no list has it. See [`WholeList::Questions`].
    pub fn questions_may_be_missing(&self) -> bool {
        self.merged.questions_may_be_missing
            || self
                .said
                .iter()
                .any(crate::said::Said::has_a_nameless_question)
    }

    /// Whether [`whole_list`](Self::whole_list) has something to say. This makes no list.
    pub fn is_whole_list(&self, computer: &ComputerKey, part: Part) -> bool {
        let said = (self.said.iter()).find(|said| said.paired.key == *computer);
        said.is_some_and(|said| said.is_whole(part))
    }

    /// Whether the fleet watch has a complete list, without making a copy of it.
    pub fn fleet_watch_has_list(&self, computer: &ComputerKey) -> bool {
        (self.said.iter())
            .find(|said| said.paired.key == *computer)
            .is_some_and(Said::fleet_watch_has_list)
    }

    /// What waits in this computer's list of questions or approvals, if it's surely the whole list. `None` when it was never read,
    /// when it's just being read or has to be read once more, and when a row has no readable id. For other parts it's always
    /// `None`.
    pub fn whole_list(&self, computer: &ComputerKey, part: Part) -> Option<WholeList> {
        let said = (self.said.iter()).find(|said| said.paired.key == *computer)?;
        if !said.is_whole(part) {
            return None;
        }
        Some(match part {
            Part::Questions => WholeList::Questions {
                ids: (self.merged.questions.iter())
                    .map(|row| row.question.clone())
                    .collect(),
                may_be_missing: self.questions_may_be_missing(),
            },
            Part::Approvals => {
                let rows = self.merged.approvals.iter();
                let its = rows.filter(|row| row.key.computer == *computer);
                let round = |round: i64| u64::try_from(round).ok();
                WholeList::Approvals(
                    its.map(|row| (row.key.id.clone(), row.round.and_then(round)))
                        .collect(),
                )
            }
            _ => return None,
        })
    }

    /// What was settled from this phone, for whoever reads a list of a computer without these pages.
    pub fn settled(&self) -> &Settled {
        &self.settled
    }

    /// The question with this id, if the pages show one.
    pub fn listed_question(&self, id: &QuestionId) -> Option<ListedQuestion> {
        let row = self.merged.question(id)?;
        let said = (self.said.iter()).find(|said| said.paired.key == row.computer)?;
        Some(ListedQuestion {
            computer: row.computer.clone(),
            record: (said.question(id.as_str())).map(|row| row.raw.clone()),
            moving: !row.listed,
            fonso: row.fonso.clone(),
        })
    }

    /// Whether the questions of every computer are known, so that one which isn't listed isn't there.
    pub fn questions_are_read(&self) -> bool {
        let is_read = |said: &Said| {
            said.questions_are_read() && !said.needed().any(|part| part == Part::Questions)
        };
        self.said.iter().all(is_read)
    }

    /// Whether the whole list of this computer's questions has come since the start, and isn't just being read anew.
    pub fn questions_are_here(&self, computer: &ComputerKey) -> bool {
        let said = (self.said.iter()).find(|said| said.paired.key == *computer);
        said.is_some_and(|said| said.questions_are_read() && !said.is_wanted(Part::Questions))
    }

    /// Whether any computer still lists this revision of the question or an older one, also when the pages leave it out.
    pub fn has_question(&self, id: &QuestionId, revision: i64) -> bool {
        let rows = (self.said.iter()).filter_map(|said| said.question(id.as_str()));
        rows.into_iter()
            .any(|row| i64::try_from(row.revision).is_ok_and(|its| its <= revision))
    }

    /// The same for a round of an approval, which only one computer can list.
    pub fn has_approval(&self, key: &ApprovalKey, round: i64) -> bool {
        let said = (self.said.iter()).find(|said| said.paired.key == key.computer);
        let row = said.and_then(|said| said.approval(key.id.as_str()));
        row.is_some_and(|row| i64::try_from(row.round).is_ok_and(|its| its <= round))
    }

    /// The approvals that wait for the person, those of all computers.
    pub fn waiting_approvals(&self) -> impl Iterator<Item = &ApprovalKey> {
        let rows = self.merged.approvals.iter();
        rows.filter(|row| row.counts).map(|row| &row.key)
    }

    /// The questions of the bell, each with the Fonso that it counts for, also what the person has kept for later.
    pub fn questions_of_fonsos(&self) -> impl Iterator<Item = (&FonsoId, &QuestionId)> {
        let rows = self.merged.questions.iter();
        rows.filter_map(|row| Some((row.fonso.as_ref()?, &row.question)))
    }

    /// All approvals that this computer lists, as they came, also those that can't be read. `None` while the list isn't
    /// there.
    pub fn listed_approvals(&self, computer: &ComputerKey) -> Option<Vec<Json>> {
        let said = (self.said.iter()).find(|said| said.paired.key == *computer)?;
        said.listed_approvals()
    }

    /// The Fonso with its name and picture as the pages show it.
    pub fn asker(&self, fonso: &FonsoId) -> Option<Asker> {
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso)?;
        Some(Asker {
            fonso: row.fonso.clone(),
            name: row.name.who.name.clone(),
            face: self.face(fonso, crate::FaceIn::Sheet),
        })
    }

    /// Whether this Fonso is on its way to another computer, by the word of the one that has it.
    pub fn is_moving(&self, fonso: &FonsoId) -> bool {
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso);
        let place = row.and_then(|row| row.place.as_ref());
        place.is_some_and(Option::is_some)
    }

    /// Whether this computer has said since the start of the app which Fonsos there are. One that is missing before that can still come.
    pub fn fonsos_are_read(&self, computer: &ComputerKey) -> bool {
        let said = (self.said.iter()).find(|said| said.paired.key == *computer);
        said.is_some_and(Said::fonsos_are_read)
    }

    /// What this computer's fleet row says about sleep, not the merged choice of a computer for the Fonso.
    pub fn sleep_of(&self, computer: &ComputerKey, fonso: &FonsoId) -> Option<crate::Quiet> {
        let said = self.said.iter().find(|said| said.paired.key == *computer)?;
        let row = said.fleet_row(fonso.as_str())?;
        crate::facts::quiet(&row)
            .filter(|quiet| matches!(quiet, crate::Quiet::Asleep | crate::Quiet::AsleepForRestart))
    }

    /// Everything that a page of its own may need to know of each Fonso, in one pass.
    pub fn known_fonsos(&self) -> impl Iterator<Item = KnownFonso> {
        self.merged.fonsos.iter().map(|row| KnownFonso {
            fonso: row.fonso.clone(),
            name: row.name.who.name.clone(),
            project: row.name.who.project.clone(),
            project_id: row.name.who.project_id.clone(),
            leads: row.name.who.leads,
            face: self.face(&row.fonso, FaceIn::Home),
            row: match &row.location {
                Location::On(computer) => {
                    let said = self.said.iter().find(|said| said.paired.key == *computer);
                    said.and_then(|said| said.fleet_row(row.fonso.as_str()))
                }
                _ => None,
            },
            on: match &row.location {
                Location::On(computer) => Some(computer.clone()),
                _ => None,
            },
            chat: self.chat_in(row),
        })
    }

    /// The repository that this Fonso works in, if a computer says so.
    pub fn repository_of(&self, fonso: &FonsoId) -> Option<&Arc<Repository>> {
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso)?;
        row.run.as_ref()?.carry.repository.as_ref()
    }

    /// Every Fonso with its name, if the name is known.
    pub fn fonso_names(&self) -> impl Iterator<Item = (&FonsoId, Option<&Arc<str>>)> {
        let rows = self.merged.fonsos.iter();
        rows.map(|row| (&row.fonso, row.name.who.name.as_ref()))
    }

    /// Every Fonso whose name is known, with the name that counts where something is allowed for it: the one of the computer that it
    /// lives on, and else the one that the pages have.
    ///
    /// The pages have the newest name of all computers. But the person allows something for a certain Fonso, and another computer that
    /// somebody has taken over could give it the name of a different one.
    pub fn names_at_home(&self) -> Vec<(FonsoId, Arc<str>)> {
        let homes: HashMap<&ComputerKey, HashMap<&FonsoId, &Who>> = (self.said.iter())
            .map(|said| {
                let named = said.names.iter().flat_map(|names| &names.rows);
                let named = named.map(|(fonso, who)| (fonso, &**who));
                (&said.paired.key, named.collect())
            })
            .collect();
        let name = |row: &phone_merge::FonsoRow<Facts>| {
            let at_home = match &row.location {
                Location::On(computer) => homes.get(computer).and_then(|its| its.get(&row.fonso)),
                _ => None,
            };
            let name = at_home.and_then(|who| who.name.clone());
            Some((
                row.fonso.clone(),
                name.or_else(|| row.name.who.name.clone())?,
            ))
        };
        self.merged.fonsos.iter().filter_map(name).collect()
    }

    /// How many Fonsos are on each paired computer, in the same order as [`computers`](Self::computers).
    pub fn fonsos_on_each(&self) -> Vec<u32> {
        let mut counts = vec![0; self.said.len()];
        for row in &self.merged.fonsos {
            let Location::On(computer) = &row.location else {
                continue;
            };
            let at = self
                .said
                .iter()
                .position(|said| said.paired.key == *computer);
            if let Some(count) = at.and_then(|at| counts.get_mut(at)) {
                *count += 1;
            }
        }
        counts
    }

    /// The paired computers in the order of pairing, each with what the person calls it and whether it can be talked to.
    pub fn computers(&self) -> Vec<(ComputerKey, Arc<ComputerName>, Reach)> {
        let paired: Vec<PairedComputer> =
            self.said.iter().map(|said| said.paired.clone()).collect();
        (self.said.iter().zip(computers::names(&paired)))
            .map(|(said, name)| (said.paired.key.clone(), name, said.reach))
            .collect()
    }
}
