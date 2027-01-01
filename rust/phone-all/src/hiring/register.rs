//! Makes a project only for an explicit press, then gives the registry's answer to the same form.

use super::*;

use new_fonso::{Problem, making};
use phone_feature::{Change, LONGEST_CHECK, Lane, Tap, TapEnd};
use phone_hiring::{ProjectAnswer, ProjectProblem};

/// What the registry asks the person before it makes something.
const REGISTER_QUESTIONS: phone_feature::ExpectedQuestions = &[
    (RegisterRequest::SERVICE, "ask_create_project"),
    (RegisterRequest::SERVICE, "ask_create_project_in"),
    (RegisterRequest::SERVICE, "ask_create_project_and_workspace"),
];

/// Words around the project step that aren't part of the editable form.
#[derive(Clone, Debug, PartialEq)]
pub enum RegisterWords {
    /// What is being made.
    Making(Sentence),
    /// The answer could not settle whether anything was made.
    TryAgain(Sentence),
    /// An error at the Project row.
    AtProject(Sentence),
    /// An error at the Workspace row.
    AtWorkspace(Sentence),
    /// Verification ended without making anything.
    NotVerified(Sentence),
    /// The request could not be sent.
    NotSent,
    /// The service refused the request for another reason.
    Refused {
        /// The code, when it has a specific sentence on the phone.
        code: Arc<str>,
        /// A service reason in the same format as a refused hire.
        trouble: Option<Box<Trouble>>,
    },
    /// The project was made, but the next step did not succeed.
    Made(Sentence),
}

pub(super) fn offers_register(computer: &Computer) -> bool {
    offers_hiring(computer) == Offer::Yes
        && computer
            .offers
            .of(RegisterRequest::SERVICE, RegisterRequest::OPERATION)
            == Offer::Yes
}

impl Hiring {
    pub(super) fn can_edit_place(&self) -> bool {
        matches!(&self.at, At::Form(here) if !matches!(here.form.page().register, Some(RegisterStatus::Making { .. } | RegisterStatus::Unknown)))
    }

    pub(super) fn can_choose_place(&self) -> bool {
        self.can_pick() && self.can_edit_place()
    }

    pub(super) fn new_place(&self) -> Option<(&NewProject, &NewWorkspace)> {
        let At::Form(here) = &self.at else {
            return None;
        };
        match &here.form.page().place.as_ref()?.kind {
            PlaceKind::New { project, workspace } => Some((project, workspace)),
            _ => None,
        }
    }

    pub(super) fn workspace_for_register(&self) -> Option<NewWorkspace> {
        if let Some((_, workspace)) = self.new_place() {
            return (!matches!(workspace, NewWorkspace::Missing)).then(|| workspace.clone());
        }
        match self.workspace_now()? {
            InWorkspace::In { id, name } => Some(NewWorkspace::There { id, name }),
            InWorkspace::Nowhere | InWorkspace::Unknown => None,
        }
    }

    fn knows_workspace(&self, key: &ComputerKey, workspace: &NewWorkspace) -> bool {
        let NewWorkspace::There { id, .. } = workspace else {
            return true;
        };
        self.said
            .get(key)
            .and_then(|said| said.inventory.as_ref())
            .is_some_and(|inventory| {
                inventory
                    .workspaces
                    .iter()
                    .any(|workspace| workspace.id == *id)
            })
    }

    pub(super) fn register_computers<'a>(
        &self,
        facts: &'a Facts,
        workspace: &NewWorkspace,
    ) -> Vec<&'a Computer> {
        let mut computers: Vec<_> = facts
            .computers
            .iter()
            .filter(|its| {
                answers(its) && offers_register(its) && self.knows_workspace(&its.key, workspace)
            })
            .collect();
        computers.sort_by_cached_key(|its| {
            (
                its.name.name.to_lowercase(),
                its.name.name.clone(),
                its.key.clone(),
            )
        });
        computers
    }

    pub(super) fn can_send_register(&self, facts: &Facts) -> bool {
        let Some((_, workspace)) = self.new_place() else {
            return true;
        };
        let At::Form(here) = &self.at else {
            return false;
        };
        here.form
            .computer()
            .and_then(|key| facts.computer_with_key(key))
            .is_some_and(|computer| {
                offers_register(computer) && self.knows_workspace(&computer.key, workspace)
            })
    }

    pub(super) fn new_at(
        &self,
        project: NewProject,
        workspace: NewWorkspace,
        computer: &Computer,
        facts: &Facts,
    ) -> Where {
        let name = match &project {
            NewProject::Named(name) => name.clone(),
            NewProject::LikeTheFonso => "".into(),
        };
        let at = match &workspace {
            NewWorkspace::There { id, name } => InWorkspace::In {
                id: id.clone(),
                name: name.clone(),
            },
            _ => InWorkspace::Unknown,
        };
        Where::Here(Box::new(Chosen {
            computer: computer.key.clone(),
            computer_name: computer.name.clone(),
            place: Place {
                kind: PlaceKind::New { project, workspace },
                name,
                workspace: at,
                folders: Vec::new(),
                has_own_folder: true,
            },
            reports_to: None,
            taken_names: taken_names(facts),
            runners: runners(),
        }))
    }

    pub(super) fn chooses_new(
        &self,
        project: NewProject,
        workspace: NewWorkspace,
        facts: &Facts,
    ) -> Option<Where> {
        let At::Form(here) = &self.at else {
            return None;
        };
        let current = here.form.computer().or_else(|| {
            let fonso = facts.fonso(here.begun_at.as_ref()?)?;
            Some(&facts.computer(fonso.on?)?.key)
        });
        let computers = self.register_computers(facts, &workspace);
        let computer = computers
            .iter()
            .copied()
            .find(|its| Some(&its.key) == current)
            .or_else(|| computers.first().copied())?;
        Some(self.new_at(project, workspace, computer, facts))
    }

    pub(super) fn defaults_to_a_new_project(&mut self, facts: &Facts, now: Now) -> Orders {
        let At::Form(here) = &self.at else {
            return Vec::new();
        };
        if !here.unpicked
            || self
                .register_computers(facts, &NewWorkspace::Missing)
                .is_empty()
        {
            return Vec::new();
        }
        let settled = facts.computers.iter().all(|computer| {
            !answers(computer)
                || offers_hiring(computer) == Offer::No
                || self.read_now(&What::Places, computer) != ReadNow::NotYet
                || self
                    .said
                    .get(&computer.key)
                    .is_some_and(|said| said.inventory.is_some())
        });
        // A single answer isn't proof that there is only one workspace. Never take a workspace away as more answers come in.
        if !matches!(here.form.at(), Where::Nowhere) && !settled {
            return Vec::new();
        }
        if here.begun_at.is_some() && !settled {
            return Vec::new();
        }
        let workspace = if settled {
            let from_fonso = here
                .begun_at
                .as_ref()
                .and_then(|id| facts.fonso(id))
                .and_then(|fonso| {
                    let member = fonso.row.as_deref().map(Member::of);
                    if let Some(workspace) = member.as_ref().and_then(|its| its.leads.as_deref()) {
                        return self.places.workspace(workspace);
                    }
                    let project = fonso
                        .project_id
                        .as_deref()
                        .or_else(|| member.as_ref()?.project.as_deref())?;
                    match &self.places.project(project)?.first()?.workspace {
                        InWorkspace::In { id, .. } => self.places.workspace(id),
                        _ => None,
                    }
                });
            from_fonso
                .or(match self.places.workspaces.as_slice() {
                    [only] => Some(only),
                    _ => None,
                })
                .map_or(NewWorkspace::Missing, |its| NewWorkspace::There {
                    id: its.id.clone(),
                    name: its.name.clone(),
                })
        } else {
            NewWorkspace::Missing
        };
        let picked_a_workspace = matches!(workspace, NewWorkspace::There { .. });
        let to = self
            .chooses_new(NewProject::LikeTheFonso, workspace, facts)
            .or_else(|| self.chooses_new(NewProject::LikeTheFonso, NewWorkspace::Missing, facts));
        if let Some(to) = to.filter(|to| to != here.form.at()) {
            if picked_a_workspace
                && matches!(&to, Where::Here(chosen) if matches!(chosen.place.kind, PlaceKind::New { workspace: NewWorkspace::There { .. }, .. }))
                && let At::Form(here) = &mut self.at
            {
                here.unpicked = false;
            }
            self.form_hears(Its::Place(to), facts, now)
        } else {
            Vec::new()
        }
    }

    pub(super) fn picks_something_new(
        &mut self,
        choice: PlaceToMake,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        if !self.can_choose_place()
            || !self.picker_page(facts).is_some_and(|picker| {
                picker
                    .sections
                    .iter()
                    .flat_map(|section| &section.rows)
                    .any(|row| matches!(&row.picks, Picks::Make(shown) if *shown == choice))
            })
        {
            return Vec::new();
        }
        let (project, workspace) = match choice {
            PlaceToMake::LikeTheFonso => (NewProject::LikeTheFonso, self.workspace_for_register()),
            PlaceToMake::Project(name) => (NewProject::Named(name), self.workspace_for_register()),
            PlaceToMake::Workspace(name) => (
                self.new_place()
                    .map_or(NewProject::LikeTheFonso, |(project, _)| project.clone()),
                Some(NewWorkspace::Named(name)),
            ),
        };
        let to = self.chooses_new(project, workspace.unwrap_or(NewWorkspace::Missing), facts);
        self.picks(to, facts, now)
    }

    pub(super) fn sends_register(
        &mut self,
        request: RegisterRequest,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let Some(computer) = facts.computer_with_key(&request.computer) else {
            return self.form_hears(
                Its::Registered {
                    computer: request.computer,
                    key: request.key,
                    answer: ProjectAnswer::NotMade(ProjectProblem::NotSent),
                    continues: false,
                },
                facts,
                now,
            );
        };
        let At::Form(here) = &mut self.at else {
            return Vec::new();
        };
        here.picker = None;
        let call = Call {
            service: RegisterRequest::SERVICE,
            operation: RegisterRequest::OPERATION,
            params: request.params.clone(),
        };
        // A replay waits for the earlier send of this press on the same computer. The hire itself can't leave before this reply.
        let lane = Lane::InTurn(format!("hire {}", request.key));
        let number = self.numbers.give(Ordered::Register(request));
        here.register = Some(number);
        vec![Order::TapOnce(Tap {
            number,
            computer: computer.id,
            change: Change::Call {
                call,
                lane,
                check: Some(LONGEST_CHECK),
                expects: REGISTER_QUESTIONS,
            },
            until: None,
        })]
    }

    pub(super) fn withdraws_register(&mut self) -> Option<Order<OpenHiring, HiringPage>> {
        let At::Form(here) = &mut self.at else {
            return None;
        };
        let number = here.register.take()?;
        self.numbers.take(number);
        Some(Order::TakeBack(number))
    }

    pub(super) fn heard_register(
        &mut self,
        number: Number,
        end: TapEnd,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let At::Form(here) = &mut self.at else {
            return Vec::new();
        };
        if here.register != Some(number) {
            return Vec::new();
        }
        let Some(Ordered::Register(request)) = self.numbers.take(number) else {
            return Vec::new();
        };
        here.register = None;
        let answer = match end {
            TapEnd::Done(body) => ProjectAnswer::read(&body),
            TapEnd::MayHaveRun => ProjectAnswer::Unknown,
            TapEnd::NotSent | TapEnd::NotStored { .. } => {
                ProjectAnswer::NotMade(ProjectProblem::NotSent)
            }
            // What the service says beside its code is meant for developers.
            TapEnd::Refused { code, detail, .. } => ProjectAnswer::refused(code, detail.as_deref()),
        };
        let continues = self.page.is_some_and(|page| facts.is_seen(page));
        self.form_hears(
            Its::Registered {
                computer: request.computer,
                key: request.key,
                answer,
                continues,
            },
            facts,
            now,
        )
    }

    pub(super) fn register_words(&self, facts: &Facts) -> Option<RegisterWords> {
        let At::Form(here) = &self.at else {
            return None;
        };
        let form = here.form.page();
        let language = facts.language;
        let says = |problem: Problem, name: &str| problem.says(name, language);
        let project_name = match self.new_place() {
            Some((NewProject::Named(name), _)) => name,
            _ => form.name.text.as_str().trim(),
        };
        // Only a project that gets the Fonso's name can be too long: the picker takes no more than a project's name can have.
        let not_taken = if project_name.chars().count() > new_fonso::LONGEST_NAME {
            Problem::TooLong
        } else {
            Problem::Characters
        };
        let workspace_name = match self.new_place() {
            Some((_, NewWorkspace::Named(name) | NewWorkspace::There { name, .. })) => name,
            _ => "",
        };
        Some(match &form.register {
            Some(RegisterStatus::Making { with_workspace, .. }) => {
                RegisterWords::Making(making(*with_workspace, language))
            }
            Some(RegisterStatus::Unknown) => RegisterWords::TryAgain(says(Problem::MaybeMade, "")),
            Some(RegisterStatus::Problem(why)) => match why {
                ProjectProblem::ProjectTaken => {
                    let problem = if matches!(self.new_place(), Some((NewProject::LikeTheFonso, _)))
                    {
                        Problem::NoProjectTaken
                    } else {
                        Problem::ProjectTaken
                    };
                    RegisterWords::AtProject(says(problem, project_name))
                }
                ProjectProblem::WorkspaceTaken => {
                    RegisterWords::AtWorkspace(says(Problem::WorkspaceTaken, workspace_name))
                }
                ProjectProblem::WorkspaceGone => {
                    RegisterWords::AtWorkspace(says(Problem::WorkspaceGone, workspace_name))
                }
                ProjectProblem::InvalidName { workspace: true } => {
                    RegisterWords::AtWorkspace(says(Problem::Characters, workspace_name))
                }
                ProjectProblem::InvalidName { workspace: false } => {
                    RegisterWords::AtProject(says(not_taken, project_name))
                }
                ProjectProblem::NotVerified => {
                    RegisterWords::NotVerified(says(Problem::NotMade, ""))
                }
                ProjectProblem::NotSent => RegisterWords::NotSent,
                ProjectProblem::Refused { code, reasons } => RegisterWords::Refused {
                    code: code.as_str().into(),
                    trouble: here.form.computer().zip(reasons.as_ref()).and_then(
                        |(computer, reasons)| {
                            causes::say(facts, computer, ENTORHINAL, Wanted::Change, reasons)
                                .map(Box::new)
                        },
                    ),
                },
            },
            Some(RegisterStatus::Made(name))
                if form.hire.as_ref().is_some_and(|hire| {
                    hire.rests
                        && matches!(hire.said, Some(Said::Reason(_)))
                        && hire.exists.is_none()
                }) =>
            {
                RegisterWords::Made(says(Problem::MadeNotHired, name))
            }
            _ if form.can == Err(NotYet::ProjectName) => {
                RegisterWords::AtProject(says(not_taken, project_name))
            }
            _ => return None,
        })
    }
}
