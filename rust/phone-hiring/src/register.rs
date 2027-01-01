//! The request the registry replays and the minimum needed from its answer.

use std::fmt;
use std::sync::Arc;

use phone_causes::Reasons;
use phone_merge::ComputerKey;
use serde_json::{Value, json};

use crate::json::{body, text};
use crate::key::project_key_of;
use crate::{NewProject, NewWorkspace};

/// An exact request to make a project, and the computer that can replay it.
#[derive(Clone, PartialEq, Eq)]
pub struct RegisterRequest {
    /// What identifies this request on the computer.
    pub key: String,
    /// Where it can be sent.
    pub computer: ComputerKey,
    /// The exact JSON to send each time.
    pub params: String,
}

impl fmt::Debug for RegisterRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegisterRequest").finish_non_exhaustive()
    }
}

impl RegisterRequest {
    /// The registry.
    pub const SERVICE: &str = "entorhinal";
    /// The registry's idempotent project creation operation.
    pub const OPERATION: &str = "register";

    pub(crate) fn new(
        form: &[u8; 32],
        computer: ComputerKey,
        name: &str,
        workspace: &NewWorkspace,
    ) -> Option<Self> {
        let mut words = json!({"name": name, "roots": []});
        match workspace {
            NewWorkspace::There { id, .. } => words["workspaceId"] = json!(id),
            NewWorkspace::Named(name) => words["workspace"] = json!({"name": name}),
            NewWorkspace::Missing => return None,
        }
        let key = project_key_of(form, &computer, &words.to_string());
        words["requestKey"] = json!(key);
        Some(Self {
            key,
            computer,
            params: words.to_string(),
        })
    }
}

/// What the registry said about making the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectAnswer {
    /// Both ids are known, so the hire can name its placement.
    Made {
        /// The new project's id.
        project: String,
        /// Its workspace's id.
        workspace: String,
        /// The project's name as it now stands on the computer, when the reply says it.
        name: Option<String>,
    },
    /// The answer could not establish whether the project exists.
    Unknown,
    /// The registry made nothing.
    NotMade(ProjectProblem),
}

/// Why the register step did not make anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectProblem {
    /// The project name is taken.
    ProjectTaken,
    /// The workspace name is taken.
    WorkspaceTaken,
    /// The chosen workspace is no longer there.
    WorkspaceGone,
    /// The service didn't accept a name.
    InvalidName {
        /// The service identified the workspace field rather than the project.
        workspace: bool,
    },
    /// The person didn't complete verification.
    NotVerified,
    /// The phone knows the call didn't leave.
    NotSent,
    /// The operation did not succeed for another reason.
    Refused {
        /// The service's code.
        code: String,
        /// More about why it was refused, when the service sent it.
        reasons: Option<Reasons>,
    },
}

impl ProjectAnswer {
    /// Read a successful reply. Without both ids, the form can't proceed to the hire.
    pub fn read(bytes: &[u8]) -> Self {
        let Some(body) = body(bytes) else {
            return Self::Unknown;
        };
        match (text(&body, "projectId"), text(&body, "workspaceId")) {
            (Some(project), Some(workspace)) => Self::Made {
                project,
                workspace,
                name: text(&body, "name"),
            },
            _ => Self::Unknown,
        }
    }

    /// Read a refusal, distinguishing absence of an answer from a refusal to make anything.
    pub fn refused(code: String, detail: Option<&[u8]>) -> Self {
        let detail_value: Value = detail
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or_default();
        let problem = match code.as_str() {
            "hub_write_unsettled" | "hub_not_ready" | "module_timeout" => return Self::Unknown,
            "operator_declined" | "operator_presence_unavailable" => ProjectProblem::NotVerified,
            "unknown_workspace" => ProjectProblem::WorkspaceGone,
            "name_taken" if text(&detail_value, "project_id").is_some() => {
                ProjectProblem::ProjectTaken
            }
            "name_taken" if text(&detail_value, "workspace_id").is_some() => {
                ProjectProblem::WorkspaceTaken
            }
            "invalid_name" => ProjectProblem::InvalidName {
                workspace: detail_value.get("field").and_then(Value::as_str) == Some("workspace"),
            },
            "request_key_conflict" => ProjectProblem::Refused {
                code,
                reasons: detail.and_then(Reasons::of),
            },
            _ => {
                let reasons = detail.and_then(Reasons::of);
                if reasons.as_ref().is_some_and(Reasons::may_have_changed) {
                    return Self::Unknown;
                }
                ProjectProblem::Refused { code, reasons }
            }
        };
        Self::NotMade(problem)
    }
}

/// What the form knows about the project step of the press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterStatus {
    /// The phone is waiting for the registry's answer.
    Making {
        /// Whether it also creates the workspace.
        with_workspace: bool,
        /// A previous send of the same words could already have made the project.
        retrying: bool,
    },
    /// Only the exact request can tell whether the project was made.
    Unknown,
    /// It wasn't made, and the person can edit the form.
    Problem(ProjectProblem),
    /// It is now an existing project, also if the hire itself did not work.
    Made(Arc<str>),
}

pub(crate) fn project_name<'a>(project: &'a NewProject, fonso: &'a str) -> &'a str {
    match project {
        NewProject::Named(name) => name,
        NewProject::LikeTheFonso => fonso,
    }
}

/// A project named after the Fonso doesn't go through the picker that cleans typed project names.
pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= 80 && !name.chars().any(|sign| {
        sign.is_control() || matches!(sign, '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    })
}
