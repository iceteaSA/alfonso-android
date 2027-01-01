//! Where a new Fonso can belong: into a project, or at the head of a workspace, and which computers can hire it there.
//!
//! **A project that somebody leads is hired into by the computer that has its head,** because only that one can put a Fonso under it. A
//! project without a head gets its first one from any computer that has the project, and a workspace from any computer on which the person
//! has allowed its folder. The computer belongs to the place: the form never shows one without the other.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId};
use phone_views::{Asker, ComputerName};

use crate::names::Names;
use crate::proposal::Proposal;
use crate::wire::{Elsewhere, Inventory, Member, ProjectThere};

/// Everything that is known about where Fonsos can be hired.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Around {
    /// The paired computers, in the order of pairing.
    pub computers: Vec<ComputerThere>,
    /// Which computer each Fonso is on. One that is moving, or of which nobody knows it, is missing.
    pub holders: BTreeMap<FonsoId, ComputerKey>,
    /// The Fonsos with their names and pictures.
    pub fonsos: BTreeMap<FonsoId, Asker>,
    /// The projects that a Fonso leads, wherever it is: also on a computer that isn't paired or doesn't answer. Nobody else can become the
    /// first Fonso of such a project.
    pub led: BTreeSet<String>,
}

/// One paired computer, and what it has said.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputerThere {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// What the computers call it among each other, if that is known.
    pub machine: Option<String>,
    /// It answers. What one has said that doesn't answer any more leads to no place.
    pub answers: bool,
    /// It lets this phone hire (`agent.hire`).
    pub can_hire: bool,
    /// Its Fonsos.
    pub members: Vec<Member>,
    /// Its workspaces and projects.
    pub inventory: Option<Inventory>,
    /// What it knows about the other computers.
    pub elsewhere: Option<Elsewhere>,
}

/// Everything that can be picked, each project and each workspace once, whatever the number of computers that have it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places {
    /// The projects, by their ids.
    pub projects: Vec<ProjectToPick>,
    /// The workspaces, by their ids.
    pub workspaces: Vec<WorkspaceToPick>,
}

/// A project into which somebody can be hired.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectToPick {
    /// Its id.
    pub id: String,
    /// Where it can be done, **never empty.** The first one counts until the person takes another.
    pub offers: Vec<Offer>,
}

/// A workspace that some computer lists.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceToPick {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: Arc<str>,
    /// Where a head can be hired for it, in the order of [`ProjectToPick::offers`]. Empty as long as no computer has a folder for it that the
    /// person has allowed.
    pub offers: Vec<Offer>,
}

/// A place at one computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    /// The place.
    pub place: Place,
    /// The computer that would hire.
    pub computer: ComputerKey,
    /// Its name.
    pub computer_name: Arc<ComputerName>,
}

/// Where a new Fonso belongs.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// The project or the workspace.
    pub kind: PlaceKind,
    /// Its name.
    pub name: Arc<str>,
    /// The workspace that a project belongs to, or the workspace itself.
    pub workspace: InWorkspace,
    /// The folders that the new Fonso works in, only to look at.
    pub folders: Vec<Arc<str>>,
    /// The project surely has no folder, so the computer gives the new Fonso one of its own.
    pub has_own_folder: bool,
}

/// What a place is.
#[derive(Clone, Debug, PartialEq)]
pub enum PlaceKind {
    /// A project.
    Project {
        /// The project's id.
        id: String,
        /// Its head, to whom the new Fonso reports. `None`: nobody leads it yet. The new Fonso becomes its head and reports to the person.
        head: Option<Asker>,
    },
    /// At the head of a workspace.
    Workspace {
        /// The workspace's id.
        id: String,
        /// The heads that it has already, by their names.
        heads: Vec<Asker>,
    },
    /// A project and possibly a workspace to make before hiring their first Fonso.
    New {
        /// How the project gets its name.
        project: NewProject,
        /// Where the project will belong.
        workspace: NewWorkspace,
    },
}

/// How a project to be made is named.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NewProject {
    /// The person picked this name in the project picker.
    Named(Arc<str>),
    /// "No project": the project will be called like its first Fonso.
    LikeTheFonso,
}

/// The workspace of a project to be made.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NewWorkspace {
    /// The person still has to pick a workspace before anything can be made.
    Missing,
    /// One that is already there.
    There {
        /// Its id.
        id: String,
        /// Its name.
        name: Arc<str>,
    },
    /// A workspace to be made together with the project.
    Named(Arc<str>),
}

/// The workspace of a project.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum InWorkspace {
    /// Nobody has said it.
    #[default]
    Unknown,
    /// It belongs to none.
    Nowhere,
    /// This one.
    In {
        /// Its id.
        id: String,
        /// Its name.
        name: Arc<str>,
    },
}

impl InWorkspace {
    /// Whether these are the same, whatever their names.
    pub fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::In { id: one, .. }, Self::In { id: other, .. }) => one == other,
            _ => self == other,
        }
    }
}

impl Place {
    /// Whether it's a workspace.
    pub fn is_workspace(&self) -> bool {
        matches!(self.kind, PlaceKind::Workspace { .. })
    }

    /// Whether a hire into `other` would say the same: the same project under the same head, or the same workspace. Their pictures, names and
    /// folders can be newer ones.
    pub(crate) fn is(&self, other: &Self) -> bool {
        let head = |head: &Option<Asker>| head.as_ref().map(|head| head.fonso.clone());
        match (&self.kind, &other.kind) {
            (
                PlaceKind::Project { id, head: one },
                PlaceKind::Project {
                    id: its,
                    head: another,
                },
            ) => id == its && head(one) == head(another),
            (PlaceKind::Workspace { id, .. }, PlaceKind::Workspace { id: its, .. }) => id == its,
            (PlaceKind::New { .. }, PlaceKind::New { .. }) => self.kind == other.kind,
            _ => false,
        }
    }

    /// The place of a proposal, for "Change first…". The computer that has the proposal hires, whatever the list of places says.
    /// `None` as long as a name in it isn't known.
    pub fn of_proposal(proposal: &Proposal, names: &Names) -> Option<Self> {
        let placement = proposal.placement()?;
        let folders = proposal.starts_in().cloned().into_iter().collect();
        let asker = |id: &FonsoId| names.fonsos.get(id).cloned();
        if placement.is_workspace {
            let head = placement.reports_to.as_deref().map(FonsoId::from);
            let name = names.workspaces.get(&placement.id)?.clone();
            return Some(Self {
                workspace: InWorkspace::In {
                    id: placement.id.clone(),
                    name: name.clone(),
                },
                name,
                kind: PlaceKind::Workspace {
                    id: placement.id.clone(),
                    heads: head.iter().filter_map(asker).collect(),
                },
                folders,
                has_own_folder: false,
            });
        }
        let head = names.heads.get(&placement.id)?;
        Some(Self {
            name: names.projects.get(&placement.id)?.clone(),
            kind: PlaceKind::Project {
                id: placement.id.clone(),
                head: Some(asker(head)?),
            },
            workspace: InWorkspace::Unknown,
            folders,
            has_own_folder: false,
        })
    }
}

impl Places {
    /// This project.
    pub fn project(&self, id: &str) -> Option<&ProjectToPick> {
        self.projects.iter().find(|its| its.id == id)
    }

    /// This workspace.
    pub fn workspace(&self, id: &str) -> Option<&WorkspaceToPick> {
        self.workspaces.iter().find(|its| its.id == id)
    }
}

impl ProjectToPick {
    /// The place that counts until the person takes another computer.
    pub fn first(&self) -> Option<&Place> {
        self.offers.first().map(|offer| &offer.place)
    }
}

/// Everything that can be picked by what the computers have said.
pub fn places(around: &Around) -> Places {
    let facts = Facts::of(around);
    let hiring = around.computers.iter().enumerate();
    let hiring: Vec<usize> = hiring
        .filter(|(_, its)| its.answers && its.can_hire)
        .map(|(at, _)| at)
        .collect();
    let mut projects: BTreeMap<String, Vec<(usize, Place)>> = BTreeMap::new();
    let mut workspaces: BTreeMap<String, Vec<(usize, Place)>> = BTreeMap::new();
    for at in hiring.iter().copied() {
        for (id, place) in facts.with_a_head(at) {
            let its = projects.entry(id).or_default();
            // Two computers can both list a Fonso for a while after it has moved, and only the one that has it can hire under it.
            if its.is_empty() {
                its.push((at, place));
            }
        }
        for (id, place) in facts.without_a_head(at) {
            projects.entry(id).or_default().push((at, place));
        }
        for (id, place) in facts.heads(at) {
            workspaces.entry(id).or_default().push((at, place));
        }
    }
    let offers = |mut its: Vec<(usize, Place)>| -> Vec<Offer> {
        let name = |at: usize| around.computers[at].name.name.clone();
        its.sort_by_key(|(at, _)| (name(*at), *at));
        let offer = |(at, place): (usize, Place)| Offer {
            place,
            computer: around.computers[at].key.clone(),
            computer_name: around.computers[at].name.clone(),
        };
        its.into_iter().map(offer).collect()
    };
    let mut named = BTreeMap::new();
    for at in hiring {
        let all = around.computers[at].inventory.iter();
        for its in all.flat_map(|its| &its.workspaces) {
            if let Some(name) = facts.names.get(&its.id) {
                named.entry(its.id.clone()).or_insert_with(|| name.clone());
            }
        }
    }
    Places {
        projects: (projects.into_iter())
            .map(|(id, its)| ProjectToPick {
                id,
                offers: offers(its),
            })
            .collect(),
        workspaces: (named.into_iter())
            .map(|(id, name)| WorkspaceToPick {
                offers: offers(workspaces.remove(&id).unwrap_or_default()),
                id,
                name,
            })
            .collect(),
    }
}

/// What all computers together say, also those that don't answer now.
struct Facts<'a> {
    around: &'a Around,
    /// The names of the workspaces.
    names: BTreeMap<String, Arc<str>>,
    /// The workspace of each project, as far as somebody has said it. The inner `None` is a project that surely belongs to none.
    workspaces: BTreeMap<String, Option<String>>,
    /// The projects that have a folder on some computer.
    with_a_folder: BTreeSet<String>,
    /// The projects that somebody leads.
    led: BTreeSet<&'a String>,
}

impl<'a> Facts<'a> {
    fn of(around: &'a Around) -> Self {
        let mut facts = Self {
            around,
            names: BTreeMap::new(),
            workspaces: BTreeMap::new(),
            with_a_folder: BTreeSet::new(),
            led: around.led.iter().collect(),
        };
        for computer in &around.computers {
            for its in computer.inventory.iter().flat_map(|its| &its.workspaces) {
                if let Some(name) = &its.name {
                    let known = facts.names.entry(its.id.clone());
                    known.or_insert_with(|| name.clone());
                }
            }
            for its in computer.inventory.iter().flat_map(|its| &its.projects) {
                let known = facts.workspaces.entry(its.id.clone()).or_default();
                // One computer can know of the workspace before another one does.
                *known = known.take().or_else(|| its.workspace.clone());
                if its.folders.as_ref().is_some_and(|its| !its.is_empty()) {
                    facts.with_a_folder.insert(its.id.clone());
                }
            }
            for (id, machines) in computer.elsewhere.iter().flat_map(|its| &its.projects) {
                if !machines.is_empty() {
                    facts.with_a_folder.insert(id.clone());
                }
            }
        }
        for member in around.computers.iter().flat_map(|its| &its.members) {
            if !member.is_under_another && !member.has_a_seat {
                facts.led.extend(member.project.as_ref());
            }
            if let Some(((id, name), project)) =
                member.workspace.as_ref().zip(member.project.as_ref())
            {
                let known = facts.workspaces.entry(project.clone()).or_default();
                *known = known.take().or_else(|| Some(id.clone()));
                if let Some(name) = name {
                    let known = facts.names.entry(id.clone());
                    known.or_insert_with(|| name.clone());
                }
            }
            if let Some((id, name)) = member.leads.as_ref().zip(member.workspace_name.as_ref()) {
                let known = facts.names.entry(id.clone());
                known.or_insert_with(|| name.clone());
            }
        }
        facts
    }

    fn workspace_of(&self, project: &str) -> InWorkspace {
        match self.workspaces.get(project) {
            None => InWorkspace::Unknown,
            Some(None) => InWorkspace::Nowhere,
            Some(Some(id)) => match self.names.get(id) {
                Some(name) => InWorkspace::In {
                    id: id.clone(),
                    name: name.clone(),
                },
                None => InWorkspace::Unknown,
            },
        }
    }

    fn listed(&self, at: usize) -> impl Iterator<Item = &'a ProjectThere> {
        let its = self.around.computers[at].inventory.iter();
        its.flat_map(|its| &its.projects)
    }

    /// The projects of one computer that a Fonso there leads. Such a Fonso was hired by no other one and leads no workspace.
    fn with_a_head(&self, at: usize) -> Vec<(String, Place)> {
        let there = &self.around.computers[at];
        let its = there.members.iter().filter_map(|member| {
            let id = member.project.clone()?;
            if member.is_under_another || member.has_a_seat {
                return None;
            }
            if self.around.holders.get(&member.fonso) != Some(&there.key) {
                return None;
            }
            let listed = self.listed(at).find(|its| its.id == id);
            let name = listed
                .map(|its| &its.name)
                .or(member.project_name.as_ref())?;
            let said = listed.and_then(|its| its.folders.as_ref());
            let folders = match (&member.folders[..], said) {
                ([], Some(said)) => said.clone(),
                (its, _) => its.to_vec(),
            };
            let place = Place {
                name: name.clone(),
                workspace: self.workspace_of(&id),
                has_own_folder: folders.is_empty()
                    && said.is_some()
                    && !self.with_a_folder.contains(&id),
                folders,
                kind: PlaceKind::Project {
                    head: Some(self.around.fonsos.get(&member.fonso)?.clone()),
                    id: id.clone(),
                },
            };
            Some((id, place))
        });
        its.collect()
    }

    /// The projects of one computer that nobody leads.
    fn without_a_head(&self, at: usize) -> Vec<(String, Place)> {
        let its = self.listed(at).filter_map(|its| {
            if self.led.contains(&its.id) {
                return None;
            }
            let has_a_folder_somewhere = self.with_a_folder.contains(&its.id);
            let folders = its.folders.clone().unwrap_or_default();
            // Without its folder here, the computer would refuse the hire. A project that has none anywhere needs none.
            if has_a_folder_somewhere && its.folders.is_some() && folders.is_empty() {
                return None;
            }
            let place = Place {
                name: its.name.clone(),
                workspace: self.workspace_of(&its.id),
                has_own_folder: !has_a_folder_somewhere && its.folders.is_some(),
                folders,
                kind: PlaceKind::Project {
                    id: its.id.clone(),
                    head: None,
                },
            };
            Some((its.id.clone(), place))
        });
        its.collect()
    }

    /// The workspaces for which this computer can hire a head.
    fn heads(&self, at: usize) -> Vec<(String, Place)> {
        let there = &self.around.computers[at];
        let all = there.inventory.iter().flat_map(|its| &its.workspaces);
        let its = all.filter_map(|workspace| {
            let folder = workspace.folder.as_ref().filter(|_| workspace.is_allowed)?;
            let name = self.names.get(&workspace.id)?.clone();
            let heads = there.members.iter();
            let heads = heads.filter(|member| member.leads.as_ref() == Some(&workspace.id));
            let mut heads: Vec<_> = heads
                .filter_map(|head| self.around.fonsos.get(&head.fonso).cloned())
                .collect();
            heads.sort_by(|one, other| one.name.cmp(&other.name));
            let place = Place {
                workspace: InWorkspace::In {
                    id: workspace.id.clone(),
                    name: name.clone(),
                },
                name,
                kind: PlaceKind::Workspace {
                    id: workspace.id.clone(),
                    heads,
                },
                folders: vec![folder.clone()],
                has_own_folder: false,
            };
            Some((workspace.id.clone(), place))
        });
        its.collect()
    }
}
