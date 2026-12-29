//! What the features have to know from the lists and the connections.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use phone_approval::{NotHere, SigningHere};
use phone_feature::{Computer, Fonso, NextModel, Offers, OpenRoom};
use phone_views::{ApprovalKey, BoardTrouble, ComputerKey, FonsoId, QuestionId};

use super::Meeting;

type Waiting = Arc<[(ComputerKey, Arc<str>)]>;
type Questions = Arc<[(FonsoId, QuestionId)]>;

impl Meeting {
    /// What the lists already call the projects. Keep the same piece when nothing changed.
    pub fn project_names_for_features(
        &self,
        known: &Arc<BTreeMap<Arc<str>, Arc<str>>>,
    ) -> Arc<BTreeMap<Arc<str>, Arc<str>>> {
        let projects = self.views.approval_places().projects;
        if projects == **known {
            known.clone()
        } else {
            Arc::new(projects)
        }
    }

    /// Whether the Fonsos can be others since the last call. It looks at nothing.
    pub fn fonsos_may_differ(&mut self) -> bool {
        std::mem::take(&mut self.fonsos_may_differ)
    }

    /// `next_model` is what the open chat says about its next message, and whose chat it is.
    pub fn fonsos_for_features(
        &self,
        next_model: Option<&(FonsoId, Arc<NextModel>)>,
    ) -> Vec<Fonso> {
        let mut at_home: HashMap<FonsoId, Arc<str>> =
            self.views.names_at_home().into_iter().collect();
        // What a computer has said in an earlier session can be over by now.
        let is_new = |key: &ComputerKey| {
            let its = self.find(key).map(|its| (its.session, its.places_from));
            its.is_some_and(|(session, from)| session.is_some() && session == from)
        };
        let mut now = self.views.where_now(is_new);
        let fonsos = self.views.known_fonsos().map(|its| Fonso {
            name_at_home: at_home.remove(&its.fonso),
            now: now.remove(&its.fonso).unwrap_or_default(),
            on: (its.on.as_ref()).and_then(|key| self.find(key).map(|computer| computer.id)),
            next_model: (next_model.filter(|(of, _)| *of == its.fonso))
                .map(|(_, model)| model.clone()),
            id: its.fonso,
            name: its.name,
            face: its.face,
            chat: its.chat,
            project: its.project,
            project_id: its.project_id,
            leads: its.leads,
            row: its.row,
        });
        fonsos.collect()
    }

    /// The approvals that wait, by computer and card. It's this piece again if they are still the same.
    pub fn waiting_for_features(&self, known: &Waiting) -> Waiting {
        let waiting = || self.views.waiting_approvals();
        let is_same = |(new, old): (&ApprovalKey, &(ComputerKey, Arc<str>))| {
            new.computer == old.0 && new.id.as_str() == &*old.1
        };
        if waiting().count() == known.len() && waiting().zip(known.iter()).all(is_same) {
            return known.clone();
        }
        let its = waiting().map(|key| (key.computer.clone(), key.id.as_str().into()));
        its.collect()
    }

    /// The questions that wait, each with its Fonso. It's this piece again if they are still the same.
    pub fn questions_for_features(&self, known: &Questions) -> Questions {
        let waiting = || self.views.questions_of_fonsos();
        let is_known = known.iter().map(|(fonso, question)| (fonso, question));
        if waiting().eq(is_known) {
            return known.clone();
        }
        let its = waiting().map(|(fonso, question)| (fonso.clone(), question.clone()));
        its.collect()
    }

    /// The room whose page is open. A page of a feature that lies over it leaves it open.
    pub fn open_room_for_features(&self) -> Option<Arc<OpenRoom>> {
        self.views.whole_room().cloned()
    }

    /// Why nothing newer comes of it, as its page says.
    pub fn room_trouble_for_features(&self) -> Option<BoardTrouble> {
        self.views.room_trouble()
    }

    /// The paired computers. What they offer and whether the phone may sign for them, others know.
    pub fn computers_for_features(&self) -> Vec<Computer> {
        let seen = self.views.computers().into_iter();
        let computers = seen.filter_map(|(key, name, reach)| {
            let its = self.find(&key)?;
            Some(Computer {
                id: its.id,
                name,
                vault: its.vault.clone(),
                machine: its.machine.as_deref().map(Into::into),
                session: (self.session_for_all(its.id, its.session)).map(|session| session.0),
                reach,
                offers: Offers::default(),
                extras: Default::default(),
                reviews_presence: false,
                marks_presence: false,
                words_presence: false,
                signing: SigningHere::Not(NotHere::Preparing),
                signs_at_vault: SigningHere::Not(NotHere::Preparing),
                clock_ahead: None,
                key,
            })
        });
        computers.collect()
    }
}
