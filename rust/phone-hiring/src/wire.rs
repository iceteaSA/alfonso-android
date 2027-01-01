//! What the computers say about places and personas, read as far as a hire needs it.

use std::sync::Arc;

use phone_merge::FonsoId;
use phone_wire::{FleetRow, Seat};
use serde_json::Value;

use crate::json::{body, list, text};

/// A Fonso, as `fleet.status` of one computer has it, with what matters for a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The Fonso.
    pub fonso: FonsoId,
    /// The project it works in.
    pub project: Option<String>,
    /// The name of this project, if this computer says one.
    pub project_name: Option<Arc<str>>,
    /// The folders of this project on this computer.
    pub folders: Vec<Arc<str>>,
    /// The workspace that it belongs to, and the name of that if this computer says one.
    pub workspace: Option<(String, Option<Arc<str>>)>,
    /// The workspace that it leads.
    pub leads: Option<String>,
    /// The name of this workspace, if this computer says one.
    pub workspace_name: Option<Arc<str>>,
    /// It was hired under another Fonso.
    pub is_under_another: bool,
    /// It has a place in a workspace, whichever.
    pub has_a_seat: bool,
}

/// What a computer has in its list of workspaces and projects (`enumerate`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    /// The workspaces.
    pub workspaces: Vec<WorkspaceThere>,
    /// The projects.
    pub projects: Vec<ProjectThere>,
}

/// A project on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectThere {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: Arc<str>,
    /// The workspace that it belongs to.
    pub workspace: Option<String>,
    /// Its folders on this computer. `None` when the computer doesn't say them.
    pub folders: Option<Vec<Arc<str>>>,
}

/// A workspace on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceThere {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: Option<Arc<str>>,
    /// Its folder on this computer.
    pub folder: Option<Arc<str>>,
    /// The person has allowed this folder there.
    pub is_allowed: bool,
}

/// Which computers have a project or a workspace (`project.computers`), as one of them knows it. It says nothing about whether the
/// folder is allowed there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Elsewhere {
    /// The projects.
    pub projects: Vec<(String, Vec<Machine>)>,
    /// The workspaces.
    pub workspaces: Vec<(String, Vec<Machine>)>,
}

/// A computer in that answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    /// What the computers call it.
    pub id: String,
    /// The name that it has given itself.
    pub name: Option<Arc<str>>,
}

/// A persona that a computer knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonaChoice {
    /// Its id.
    pub id: String,
    /// Its title.
    pub title: Arc<str>,
    /// What it's for.
    pub description: Option<Arc<str>>,
    /// Where it comes from, when that is worth a line.
    pub from: Option<From>,
    /// The computer's title and source, without the hiring list's display rules.
    pub info: phone_wire::PersonaInfo,
    /// A Fonso can be hired with it.
    pub can_be_chosen: bool,
    /// The computer proposes it.
    pub is_default: bool,
}

/// Where a persona comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// "Built in."
    BuiltIn,
    /// "From @example." For everything that isn't from CortexKit.
    Publisher {
        /// The publisher's name.
        name: Arc<str>,
    },
}

impl Member {
    /// Takes what matters for a place out of a row.
    pub fn of(row: &FleetRow) -> Self {
        let project = row.project.as_ref();
        let workspace = row.workspace.as_ref();
        let leads = row.seat.as_ref() == Some(&Seat::WorkspaceHead);
        let name = |name: &Option<String>| name.as_deref().map(Arc::from);
        Self {
            fonso: row.agent_id.as_str().into(),
            project: project.map(|project| project.id.clone()),
            project_name: project.and_then(|project| name(&project.name)),
            folders: (project.and_then(|project| project.folder.as_deref()))
                .map(Arc::from)
                .into_iter()
                .collect(),
            workspace: workspace.map(|it| (it.id.clone(), name(&it.name))),
            leads: workspace.filter(|_| leads).map(|it| it.id.clone()),
            workspace_name: workspace.and_then(|workspace| name(&workspace.name)),
            is_under_another: row.supervisor_agent_id.is_some(),
            has_a_seat: row.seat.is_some(),
        }
    }
}

/// A member under either of two names. One service writes `project_id`, and what passes through another one can have become
/// `projectId`.
fn either(from: &Value, one: &str, other: &str) -> Option<String> {
    text(from, one).or_else(|| text(from, other))
}

/// Reads the answer to `enumerate`. `None` if it isn't one. A row that can't be read is left out.
pub fn read_inventory(bytes: &[u8]) -> Option<Inventory> {
    let body = body(bytes)?;
    if !body.get("workspaces")?.is_array() {
        return None;
    }
    let name = |row: &Value| text(row, "name").map(Arc::from);
    let workspaces = list(&body, "workspaces").iter().filter_map(|row| {
        let approval = row
            .get("approval")
            .and_then(|approval| approval.get("state"));
        Some(WorkspaceThere {
            id: either(row, "workspace_id", "workspaceId")?,
            name: name(row),
            folder: text(row, "root").map(Into::into),
            is_allowed: approval.and_then(Value::as_str) == Some("approved"),
        })
    });
    let projects = list(&body, "projects").iter().filter_map(|row| {
        let folders = row.get("roots").and_then(Value::as_array);
        Some(ProjectThere {
            id: either(row, "project_id", "projectId")?,
            name: name(row)?,
            workspace: either(row, "workspace_id", "workspaceId").filter(|id| !id.is_empty()),
            folders: folders.map(|its| {
                let its = its.iter().filter_map(Value::as_str);
                its.map(Arc::from).collect()
            }),
        })
    });
    Some(Inventory {
        workspaces: workspaces.collect(),
        projects: projects.collect(),
    })
}

/// Reads the answer to `project.computers`. `None` if it isn't one. A row that can't be read is left out.
pub fn read_elsewhere(bytes: &[u8]) -> Option<Elsewhere> {
    let body = body(bytes)?;
    body.get("generation")?.as_u64()?;
    let rows = |list_name: &str, id: &str| {
        let rows = list(&body, list_name).iter().filter_map(|row| {
            let machines = list(row, "computers").iter().filter_map(|machine| {
                Some(Machine {
                    id: text(machine, "machine")?,
                    name: text(machine, "name").map(|name| name.trim().into()),
                })
            });
            Some((text(row, id)?, machines.collect()))
        });
        rows.collect()
    };
    Some(Elsewhere {
        projects: rows("projects", "projectId"),
        workspaces: rows("workspaces", "workspaceId"),
    })
}

/// Reads the answer to `agent.persona_choices`, those that the computer has built in first. `None` if it isn't one.
pub fn read_personas(bytes: &[u8]) -> Option<Vec<PersonaChoice>> {
    let body = body(bytes)?;
    body.get("choices")?.as_array()?;
    let choices = list(&body, "choices").iter().filter_map(|row| {
        let title = text(row, "title")?;
        Some(PersonaChoice {
            id: text(row, "id")?,
            from: (row.get("source")).and_then(|source| From::read(source, &title)),
            info: phone_wire::PersonaInfo::read(row)?,
            title: title.into(),
            description: text(row, "description").map(Into::into),
            can_be_chosen: row.get("selectable").and_then(Value::as_bool) == Some(true),
            is_default: row.get("default").and_then(Value::as_bool) == Some(true),
        })
    });
    let (built_in, others): (Vec<_>, Vec<_>) =
        choices.partition(|choice| choice.from == Some(From::BuiltIn));
    Some(built_in.into_iter().chain(others).collect())
}

impl From {
    fn read(source: &Value, title: &str) -> Option<Self> {
        match source.get("kind").and_then(Value::as_str)? {
            "builtin" => Some(Self::BuiltIn),
            "catalog" => {
                let package = text(source, "package").filter(|package| package != title)?;
                let (scope, rest) = package.split_once('/')?;
                let is_foreign = scope.len() > 1 && scope.starts_with('@') && scope != "@cortexkit";
                let is_one = !rest.is_empty() && !rest.contains('/');
                (is_foreign && is_one).then(|| Self::Publisher { name: scope.into() })
            }
            _ => None,
        }
    }
}
