//! Names from the computer that owns a spending approval. None of these names authorizes a spend.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_feature::{KeyLabels, SavedLabels, Session};
use phone_views::{ApprovalKey, ComputerKey};
use phone_wire::services::{CLAUSTRUM, ENTORHINAL};

use crate::calls::Call;
use crate::driver::LookNumber;

#[derive(Default)]
pub(super) struct NamedSpending {
    projects: BTreeMap<ComputerKey, (LookNumber, KeyLabels)>,
    pub saved: Arc<SavedLabels>,
    /// Opening the same card again doesn't reread its lists, even if a read failed.
    pub asked: BTreeMap<ApprovalKey, [bool; 2]>,
    /// The sign-ins of paused chats for which the list was read, once in each session with their computer.
    pub asked_for_chats: BTreeMap<ComputerKey, (Session, BTreeSet<String>)>,
}

#[derive(Clone, Copy)]
pub(super) enum NamesOf {
    Projects,
    Saved,
}

impl NamesOf {
    pub const ALL: [Self; 2] = [Self::Projects, Self::Saved];

    pub fn call(self) -> Call {
        let (service, operation) = match self {
            Self::Projects => (ENTORHINAL, "enumerate"),
            Self::Saved => (CLAUSTRUM, "connectors.list"),
        };
        Call {
            service,
            operation,
            params: "{}".to_owned(),
        }
    }
}

impl NamedSpending {
    pub fn forget(&mut self, computer: &ComputerKey) {
        self.projects.remove(computer);
        if self.saved.contains_key(computer) {
            Arc::make_mut(&mut self.saved).remove(computer);
        }
        self.asked.retain(|card, _| &card.computer != computer);
        self.asked_for_chats.remove(computer);
    }

    pub fn project(&self, computer: &ComputerKey, id: &str) -> Option<&Arc<str>> {
        self.projects.get(computer)?.1.get(id)
    }

    pub fn read(
        &mut self,
        computer: ComputerKey,
        which: NamesOf,
        look: LookNumber,
        body: &[u8],
    ) -> bool {
        match which {
            NamesOf::Projects => {
                if self
                    .projects
                    .get(&computer)
                    .is_some_and(|(last, _)| *last > look)
                {
                    return false;
                }
                let Some(places) = phone_budgets::read_places(body) else {
                    return false;
                };
                self.projects.insert(
                    computer,
                    (
                        look,
                        places
                            .projects
                            .into_iter()
                            .map(|one| (one.id, one.name))
                            .collect(),
                    ),
                );
            }
            NamesOf::Saved => {
                let Some(labels) = phone_signins::saved_labels(body) else {
                    return false;
                };
                Arc::make_mut(&mut self.saved).insert(computer, labels);
            }
        }
        true
    }
}
