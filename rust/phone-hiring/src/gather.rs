//! Where the [`Names`] behind the ids of a hire come from: the rows of the Fonsos, which the app has anyway, and three questions to a
//! computer.
//!
//! The form and the page of a proposal both need them. How the questions are written and read and which answer counts stands here once.
//! When somebody is asked, and again after a failure, each caller decides itself.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::FonsoId;
use phone_views::Asker;
use phone_wire::services::{ENTORHINAL, OCCIPITAL, PREFRONTAL};
use phone_wire::{Activity, FleetRow};
use serde_json::{Value, json};

use crate::json::{body, text};
use crate::names::{AtWork, Names};
use crate::proposal::Proposal;
use crate::wire::{Inventory, Member};
use crate::words::Words;

/// The programs that can run a new Fonso, the first one chosen at the beginning, by the words that a computer takes when it's asked to hire one. No
/// computer has a list of them for somebody who doesn't exist yet.
pub const RUNNERS: [&str; 3] = ["broca", "opencode2", "claude-code"];

/// A question for a computer. Its answer changes nothing there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The service.
    pub service: &'static str,
    /// Its operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

impl Ask {
    /// The places of a computer. [`read_inventory`](crate::read_inventory) reads the answer.
    pub fn places() -> Self {
        Self {
            service: ENTORHINAL,
            operation: "enumerate",
            params: json!({}).to_string(),
        }
    }

    /// What these models are called, each as `provider/model`. [`read_model_names`] reads the answer. The computer refuses a question
    /// about more than 64.
    pub fn model_names(ids: &[Arc<str>]) -> Self {
        let ids: Vec<&str> = ids.iter().map(|id| &**id).collect();
        Self {
            service: OCCIPITAL,
            operation: "display.model_names",
            params: json!({ "ids": ids }).to_string(),
        }
    }

    /// What this Fonso is in charge of, as its own page asks for it. [`read_purpose`] reads the answer.
    pub fn purpose(fonso: &FonsoId) -> Self {
        Self {
            service: PREFRONTAL,
            operation: "agent.details",
            params: json!({ "agentId": fonso.as_str(), "limit": 1 }).to_string(),
        }
    }
}

/// What a computer calls a model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelName {
    /// The name.
    pub name: Arc<str>,
    /// What the one who offers it is called.
    pub provider: Option<Arc<str>>,
    /// The effort that the id names, if it names one.
    pub variant: Option<Arc<str>>,
}

/// Reads the answer to [`Ask::model_names`]: the names of those models that have one. `None` if it isn't such an answer.
pub fn read_model_names(bytes: &[u8]) -> Option<BTreeMap<Arc<str>, ModelName>> {
    let body = body(bytes)?;
    let models = body.get("models")?.as_object()?;
    let named = models.iter().filter_map(|(id, its)| {
        let word = |name| text(its, name).map(Into::into);
        let name = ModelName {
            name: word("name")?,
            provider: word("provider"),
            variant: word("variant"),
        };
        Some((id.as_str().into(), name))
    });
    Some(named.collect())
}

/// Reads the answer to [`Ask::purpose`]. The outer `None` stands for one that isn't such an answer, the inner one for a Fonso without a
/// purpose.
pub fn read_purpose(bytes: &[u8]) -> Option<Option<Words>> {
    let body = body(bytes)?;
    if !body.is_object()
        || !matches!(
            body.get("purpose"),
            None | Some(Value::Null | Value::String(_))
        )
    {
        return None;
    }
    Some(text(&body, "purpose").map(Words::from))
}

/// A Fonso as the lists have it.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed<'a> {
    /// Who it is.
    pub asker: Asker,
    /// Its project.
    pub project_id: Option<&'a str>,
    /// What that is called.
    pub project: Option<&'a Arc<str>>,
    /// It leads its project.
    pub leads: bool,
    /// The row that its computer has of it, if it has one.
    pub row: Option<&'a FleetRow>,
}

impl Listed<'_> {
    fn member(&self) -> Member {
        self.row.map(Member::of).unwrap_or_else(|| Member {
            fonso: self.asker.fonso.clone(),
            project: self.project_id.map(str::to_owned),
            project_name: self.project.cloned(),
            folders: Vec::new(),
            workspace: None,
            leads: None,
            workspace_name: None,
            is_under_another: !self.leads,
            has_a_seat: false,
        })
    }
}

impl Names {
    /// The names out of what is known just now: the Fonsos, what computers have said about their places, and the names of models.
    pub fn gather<'a>(
        fonsos: impl IntoIterator<Item = Listed<'a>>,
        inventories: impl IntoIterator<Item = &'a Inventory>,
        models: impl IntoIterator<Item = (&'a Arc<str>, &'a Arc<str>)>,
    ) -> Self {
        let mut names = Self::default();
        for its in fonsos {
            let member = its.member();
            let id = its.asker.fonso.clone();
            names.fonsos.insert(id.clone(), its.asker);
            if let Some(project) = member.project {
                if !member.is_under_another && !member.has_a_seat {
                    names.heads.insert(project.clone(), id);
                }
                if let Some(name) = member.project_name {
                    names.projects.insert(project, name);
                }
            }
            if let Some((id, name)) = member.leads.zip(member.workspace_name) {
                names.workspaces.insert(id, name);
            }
        }
        for inventory in inventories {
            let projects = inventory.projects.iter();
            (names.projects).extend(projects.map(|its| (its.id.clone(), its.name.clone())));
            let workspaces = inventory.workspaces.iter();
            let named = workspaces.filter_map(|its| Some((its.id.clone(), its.name.clone()?)));
            names.workspaces.extend(named);
        }
        let models = models.into_iter();
        (names.models).extend(models.map(|(id, name)| (id.to_string(), name.clone())));
        names
    }

    /// Adds what this Fonso does and where, for the page of a proposal to retire it.
    pub fn looks_at(&mut self, its: &Listed<'_>, purpose: Option<Words>) {
        let place = Place::of(its);
        let named = |place: &Place| {
            let list = match place.is_workspace {
                true => &self.workspaces,
                false => &self.projects,
            };
            list.get(&place.id).cloned()
        };
        // The row can bring a name along that is older than the one of the list.
        let link = its.row.and_then(|row| row.reports_to.as_ref());
        let supervisor = its.row.and_then(|row| row.supervisor_agent_id.as_deref());
        let head = link.map(|link| link.agent_id.as_str()).or(supervisor);
        let head = head.and_then(|id| self.fonsos.get(&FonsoId::from(id))?.name.clone());
        let head = head.or_else(|| {
            let name = link.map(|link| link.name.trim())?;
            (!name.is_empty()).then(|| name.into())
        });
        let at_work = AtWork {
            purpose,
            place: place.as_ref().and_then(named),
            is_workspace: place.is_some_and(|place| place.is_workspace),
            reports_to: head,
            is_busy: match its.row.map(|row| &row.activity) {
                Some(Activity::Busy) => Some(true),
                Some(Activity::Idle) => Some(false),
                Some(Activity::Unknown | Activity::Other(_)) | None => None,
            },
        };
        self.working.insert(its.asker.fonso.clone(), at_work);
    }
}

/// Where a Fonso stands.
struct Place {
    is_workspace: bool,
    id: String,
}

impl Place {
    fn of(its: &Listed<'_>) -> Option<Self> {
        let member = its.member();
        let (is_workspace, id) = match member.leads {
            Some(workspace) => (true, workspace),
            None => (false, member.project?),
        };
        Some(Self { is_workspace, id })
    }
}

/// What the page of a proposal lacks and a computer can say.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lacks {
    /// The name of the project or of the workspace with this id. [`Ask::places`] brings those of all.
    Place(Arc<str>),
    /// The name of this model.
    Model(Arc<str>),
    /// What this Fonso is in charge of.
    Purpose(FonsoId),
}

impl Lacks {
    /// The question for it.
    pub fn ask(&self) -> Ask {
        match self {
            Self::Place(_) => Ask::places(),
            Self::Model(id) => Ask::model_names(std::slice::from_ref(id)),
            Self::Purpose(fonso) => Ask::purpose(fonso),
        }
    }
}

impl Proposal {
    /// What of its page is missing among these names and can be asked for. `its` is the Fonso that would be retired, as the lists have it.
    pub fn lacks(&self, names: &Names, its: Option<&Listed<'_>>) -> Vec<Lacks> {
        let mut lacks = Vec::new();
        let place = match self.placement() {
            Some(placement) => Some(Place {
                is_workspace: placement.is_workspace,
                id: placement.id.clone(),
            }),
            None => its.and_then(Place::of),
        };
        if let Some(Place { is_workspace, id }) = place {
            let list = match is_workspace {
                true => &names.workspaces,
                false => &names.projects,
            };
            if !list.contains_key(&id) {
                lacks.push(Lacks::Place(id.into()));
            }
        }
        if let Some(model) = self.model().map(|model| model.id())
            && !names.models.contains_key(&model)
        {
            lacks.push(Lacks::Model(model.into()));
        }
        if let Some(fonso) = self.retires() {
            let at_work = names.working.get(fonso);
            if at_work.is_none_or(|its| its.purpose.is_none()) {
                lacks.push(Lacks::Purpose(fonso.clone()));
            }
        }
        lacks
    }

    /// Whether a Fonso on the page has no name yet. The lists bring it, and nobody can be asked for it.
    pub fn lacks_a_fonso(&self, names: &Names) -> bool {
        let is_known = |id: &FonsoId| {
            let its = names.fonsos.get(id);
            its.is_some_and(|its| its.name.is_some())
        };
        if let Some(placement) = self.placement() {
            return match &placement.reports_to {
                Some(head) => !is_known(&head.as_str().into()),
                None if placement.under_the_head => {
                    !names.heads.get(&placement.id).is_some_and(is_known)
                }
                None => false,
            };
        }
        self.retires().is_some_and(|fonso| !is_known(fonso))
    }

    /// Only those of these names that stand on its page, so that a change of another one isn't one of the page.
    pub fn its_names(&self, mut names: Names) -> Names {
        let place = self.placement().map(|placement| placement.id.clone());
        let is_place = |id: &String| place.as_ref() == Some(id);
        names.projects.retain(|id, _| is_place(id));
        names.workspaces.retain(|id, _| is_place(id));
        names.heads.retain(|id, _| is_place(id));
        let retired = self.retires();
        let head = self.placement().and_then(|its| its.reports_to.as_deref());
        let head = (head.map(FonsoId::from)).or_else(|| names.heads.values().next().cloned());
        names.fonsos.retain(|id, asker| {
            if retired != Some(id) {
                // Of the one that somebody reports to, the page has no picture.
                asker.face = phone_views::Face::default();
            }
            retired == Some(id) || head.as_ref() == Some(id)
        });
        names.working.retain(|id, _| retired == Some(id));
        let model = self.model().map(|model| model.id());
        names.models.retain(|id, _| model.as_ref() == Some(id));
        names
    }
}
