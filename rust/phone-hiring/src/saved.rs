//! The form as Android keeps it when it ends the app, and the form made out of it again.
//!
//! The form's own id is in it from the first moment on, and out of that the keys of its hires are made. So a form that comes back from
//! before a press, because the app has crashed, hires nobody a second time. What the person has read about the last hire is in it, too:
//! once they have seen how it has ended, nobody else on the phone knows it any more.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId};
use phone_pictures::Creature;
use phone_views::{Asker, ComputerName, Face};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::answer::{Heard, Reason};
use crate::form::{Chosen, Runner, Saved, Where};
use crate::hire::{HireNow, Stage};
use crate::hiring::{Hiring, Last, Output, Parts, Pick, Proposed, Wish, print_of_the_long_parts};
use crate::key::Standing;
use crate::limits::SAVED;
use crate::places::{InWorkspace, Place, PlaceKind};
use crate::proposal::Proposal;

/// The form in which it's kept. One of another version counts as nothing.
const VERSION: u32 = 3;

/// The version before, in which a form always had its place, and that never changed. An update of the app may not lose what the person has
/// written, so [`Old`] is still read.
const WITH_A_PLACE: u32 = 2;

/// What says of which version a form is.
#[derive(Deserialize)]
struct OfVersion {
    version: u32,
}

/// The place as version 2 kept it, beside everything else.
#[derive(Deserialize)]
struct Old {
    computer: String,
    computer_name: (String, Option<String>),
    is_workspace: bool,
    place: String,
    place_name: String,
    heads: Vec<(String, Option<String>)>,
    folders: Vec<String>,
    runners: Vec<(String, String)>,
}

/// The rest of version 2, whose members are still called the same. Its refusals were all of its one computer.
#[derive(Deserialize)]
struct OldRest {
    refusals: Vec<(u64, u32)>,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    version: u32,
    id: [u8; 32],
    #[serde(default)]
    at: KeptAt,
    #[serde(default)]
    made_name: Option<String>,
    #[serde(default)]
    wish: KeptWish,
    purpose: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    said: Vec<String>,
    name: String,
    persona: KeptPersona,
    harness: String,
    model: Option<(String, String)>,
    reports_to: Option<String>,
    creature: (String, u32, [u8; 32]),
    proposal: Option<KeptProposal>,
    last: Option<KeptHire>,
    /// By the computer and the print of what was sent.
    #[serde(default)]
    refused: Vec<(String, u64, u32)>,
    is_hiring: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    register: Option<KeptRegister>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KeptRegister {
    Unanswered,
    Made,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KeptAt {
    #[default]
    Nowhere,
    Workspace(KeptWorkspace),
    Here {
        computer: String,
        computer_name: (String, Option<String>),
        is_workspace: bool,
        place: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        new: Option<Box<(crate::NewProject, crate::NewWorkspace)>>,
        place_name: String,
        workspace: Box<KeptWorkspace>,
        /// The head of the project if it has one, or the heads of the workspace. Their pictures come back with the lists.
        heads: Vec<(String, Option<String>)>,
        folders: Vec<String>,
        has_own_folder: bool,
        runners: Vec<(String, String)>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KeptWorkspace {
    Unknown,
    Nowhere,
    In(String, String),
}

#[derive(Default, Serialize, Deserialize)]
struct KeptWish {
    persona: Option<String>,
    harness: Option<String>,
    model: Option<(String, String, String)>,
    reports_to: Option<String>,
}

impl KeptWorkspace {
    fn of(workspace: &InWorkspace) -> Self {
        match workspace {
            InWorkspace::Unknown => Self::Unknown,
            InWorkspace::Nowhere => Self::Nowhere,
            InWorkspace::In { id, name } => Self::In(id.clone(), name.to_string()),
        }
    }

    fn back(self) -> InWorkspace {
        match self {
            Self::Unknown => InWorkspace::Unknown,
            Self::Nowhere => InWorkspace::Nowhere,
            Self::In(id, name) => InWorkspace::In {
                id,
                name: name.into(),
            },
        }
    }
}

impl From<Old> for KeptAt {
    fn from(old: Old) -> Self {
        Self::Here {
            workspace: Box::new(match old.is_workspace {
                true => KeptWorkspace::In(old.place.clone(), old.place_name.clone()),
                false => KeptWorkspace::Unknown,
            }),
            computer: old.computer,
            computer_name: old.computer_name,
            is_workspace: old.is_workspace,
            place: old.place,
            new: None,
            place_name: old.place_name,
            heads: old.heads,
            folders: old.folders,
            has_own_folder: false,
            runners: old.runners,
        }
    }
}

impl KeptAt {
    fn of(at: &Where) -> Self {
        let chosen = match at {
            Where::Nowhere => return Self::Nowhere,
            Where::Workspace(its) => return Self::Workspace(KeptWorkspace::of(its)),
            Where::Here(chosen) => chosen,
        };
        let asker = |asker: &Asker| {
            let name = asker.name.as_deref().map(str::to_owned);
            (asker.fonso.as_str().to_owned(), name)
        };
        let (is_workspace, place, heads, new) = match &chosen.place.kind {
            PlaceKind::Project { id, head } => {
                (false, id.as_str(), head.iter().map(asker).collect(), None)
            }
            PlaceKind::Workspace { id, heads } => {
                (true, id.as_str(), heads.iter().map(asker).collect(), None)
            }
            PlaceKind::New { project, workspace } => (
                false,
                "",
                Vec::new(),
                Some(Box::new((project.clone(), workspace.clone()))),
            ),
        };
        let name = &chosen.computer_name;
        let folders = chosen.place.folders.iter();
        Self::Here {
            computer: chosen.computer.as_str().to_owned(),
            computer_name: (
                name.name.to_string(),
                name.mark.as_deref().map(str::to_owned),
            ),
            is_workspace,
            place: place.to_owned(),
            new,
            place_name: chosen.place.name.to_string(),
            workspace: Box::new(KeptWorkspace::of(&chosen.place.workspace)),
            heads,
            folders: folders.map(|it| it.to_string()).collect(),
            has_own_folder: chosen.place.has_own_folder,
            runners: (chosen.runners.iter())
                .map(|runner| (runner.harness.to_string(), runner.name.to_string()))
                .collect(),
        }
    }

    fn back(self) -> Where {
        let Self::Here {
            computer,
            computer_name: (name, mark),
            is_workspace,
            place,
            new,
            place_name,
            workspace,
            heads,
            folders,
            has_own_folder,
            runners,
        } = self
        else {
            return match self {
                Self::Workspace(its) => Where::Workspace(its.back()),
                Self::Nowhere | Self::Here { .. } => Where::Nowhere,
            };
        };
        let mut heads = heads.into_iter().map(|(id, name)| Asker {
            fonso: FonsoId::from(id),
            name: name.map(Into::into),
            face: Face::default(),
        });
        Where::Here(Box::new(Chosen {
            computer: computer.into(),
            computer_name: Arc::new(ComputerName {
                name: name.into(),
                mark: mark.map(Into::into),
            }),
            place: Place {
                kind: match (new.map(|draft| *draft), is_workspace) {
                    (Some((project, workspace)), _) => PlaceKind::New { project, workspace },
                    (None, true) => PlaceKind::Workspace {
                        id: place,
                        heads: heads.collect(),
                    },
                    (None, false) => PlaceKind::Project {
                        id: place,
                        head: heads.next(),
                    },
                },
                name: place_name.into(),
                workspace: workspace.back(),
                folders: folders.into_iter().map(Into::into).collect(),
                has_own_folder,
            },
            reports_to: None,
            taken_names: Vec::new(),
            runners: (runners.into_iter())
                .map(|(harness, name)| Runner {
                    harness: harness.into(),
                    name: name.into(),
                })
                .collect(),
        }))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KeptPersona {
    Everywhere,
    Proposed,
    Chosen(String),
}

#[derive(Serialize, Deserialize)]
struct KeptProposal {
    question: String,
    decision: Value,
    missing: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct KeptHire {
    key: String,
    /// Version 2 doesn't say it: there it's the one of the form.
    #[serde(default)]
    computer: Option<String>,
    print: u64,
    refusals: u32,
    standing: Standing,
    instead_of: Option<String>,
    /// How it has ended, while its page stands in front.
    end: Option<KeptEnd>,
}

/// The two ends after which the page offers no way back to the form.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KeptEnd {
    Started {
        fonso: Option<String>,
    },
    Abandoned {
        fonso: Option<String>,
        code: Option<String>,
    },
}

impl KeptEnd {
    fn of(now: &HireNow) -> Option<Self> {
        let named = |fonso: &Option<FonsoId>| fonso.as_ref().map(|id| id.as_str().to_owned());
        match &now.stage {
            Stage::Rests(Heard::Started { fonso }) => Some(Self::Started {
                fonso: named(fonso),
            }),
            Stage::Rests(Heard::Abandoned { why, fonso }) => Some(Self::Abandoned {
                fonso: named(fonso),
                code: why.code.clone(),
            }),
            _ => None,
        }
    }

    fn heard(self) -> Heard {
        match self {
            Self::Started { fonso } => Heard::Started {
                fonso: fonso.map(FonsoId::from),
            },
            Self::Abandoned { fonso, code } => Heard::Abandoned {
                why: Reason {
                    code,
                    name_taken: false,
                    reasons: None,
                },
                fonso: fonso.map(FonsoId::from),
            },
        }
    }
}

impl Hiring {
    /// What Android keeps of the form. It's asked for whenever Android wants it, and it's never longer than 64 KB.
    pub fn save(&self) -> Saved {
        let mut kept = self.kept();
        let mut bytes = serde_json::to_vec(&kept).unwrap_or_default();
        if bytes.len() > SAVED
            && let Some(proposal) = &mut kept.proposal
        {
            // A Fonso can write a persona as long as it likes. The question still has it.
            proposal.missing =
                (proposal.missing).or_else(|| Some(print_of_the_long_parts(&proposal.decision)));
            for name in ["persona", "configuration"] {
                if let Some(members) = proposal.decision.as_object_mut() {
                    members.shift_remove(name);
                }
            }
            bytes = serde_json::to_vec(&kept).unwrap_or_default();
        }
        if bytes.len() > SAVED {
            // Only a computer whose names of folders or Fonsos are endless could bring it here.
            bytes.clear();
        }
        Saved::new(bytes)
    }

    fn kept(&self) -> Kept {
        let word = |word: &Arc<str>| word.to_string();
        Kept {
            version: VERSION,
            id: self.id,
            at: KeptAt::of(&self.at),
            made_name: self.made_name.clone(),
            wish: KeptWish {
                persona: self.wish.persona.clone(),
                harness: self.wish.harness.as_ref().map(word),
                model: (self.wish.model.as_ref())
                    .map(|(harness, provider, model)| (word(harness), word(provider), word(model))),
                reports_to: (self.wish.reports_to.as_ref()).map(|id| id.as_str().to_owned()),
            },
            purpose: self.purpose.text.as_str().to_owned(),
            said: self.said.clone(),
            name: self.name.text.as_str().to_owned(),
            persona: match &self.persona {
                Pick::Everywhere => KeptPersona::Everywhere,
                Pick::Proposed => KeptPersona::Proposed,
                Pick::Chosen(id) => KeptPersona::Chosen(id.clone()),
            },
            harness: self.harness.to_string(),
            model: (self.model.as_ref())
                .map(|(provider, model)| (provider.to_string(), model.to_string())),
            reports_to: self.reports_to.as_ref().map(|id| id.as_str().to_owned()),
            creature: (
                self.creature.kind.to_string(),
                self.creature.version,
                self.creature.seed,
            ),
            proposal: self.proposal.as_ref().map(|proposed| KeptProposal {
                question: proposed.question.as_str().to_owned(),
                decision: proposed.proposal.decision().clone(),
                missing: proposed.missing,
            }),
            last: self.last.as_ref().map(|last| KeptHire {
                key: last.key.clone(),
                computer: Some(last.computer.as_str().to_owned()),
                print: last.print,
                refusals: last.refusals,
                standing: last.standing.clone(),
                instead_of: last.instead_of.clone(),
                end: (self.now.as_ref())
                    .filter(|_| self.is_hiring)
                    .and_then(KeptEnd::of),
            }),
            refused: (self.refusals.iter())
                .map(|((computer, print), count)| (computer.as_str().to_owned(), *print, *count))
                .collect(),
            is_hiring: self.is_hiring,
            register: match self.register {
                Some(crate::RegisterStatus::Making { .. } | crate::RegisterStatus::Unknown) => {
                    Some(KeptRegister::Unanswered)
                }
                Some(crate::RegisterStatus::Made(_)) => Some(KeptRegister::Made),
                _ => None,
            },
        }
    }

    /// Opens the form again as it was. `None` if this isn't the saved state of a form, or of another version of the app.
    ///
    /// Nothing can be sent before [`Event::HiresAreKnown`](crate::Event::HiresAreKnown): the form can have been sent already. If a hire
    /// was on its way, the page says so until then.
    /// An older snapshot can still hold the text of a form that ended. It is just form text now; a snapshot taken after pressing Hire
    /// has the final purpose and can recognize the completed hire even after its recordings have gone.
    pub fn restore(saved: &Saved) -> Option<(Self, Output)> {
        let OfVersion { version } = serde_json::from_slice(saved.bytes()).ok()?;
        let mut kept: Kept = match version {
            VERSION | WITH_A_PLACE => serde_json::from_slice(saved.bytes()).ok()?,
            _ => return None,
        };
        if version == WITH_A_PLACE {
            let old: Old = serde_json::from_slice(saved.bytes()).ok()?;
            let rest: OldRest = serde_json::from_slice(saved.bytes()).ok()?;
            let refused = rest.refusals.into_iter();
            kept.refused = refused
                .map(|(print, count)| (old.computer.clone(), print, count))
                .collect();
            kept.at = old.into();
        }
        let at = kept.at.back();
        let home = match &at {
            Where::Here(chosen) => Some(chosen.computer.clone()),
            Where::Nowhere | Where::Workspace(_) => None,
        };
        if kept.is_hiring && home.is_none() {
            // This app never writes it, and nobody could say what is hired where.
            return None;
        }
        let proposal = match kept.proposal {
            None => None,
            Some(proposal) => Some(Proposed {
                question: proposal.question.into(),
                proposal: Proposal::of(proposal.decision)?,
                missing: proposal.missing,
            }),
        };
        let (kind_of_creature, version, seed) = kept.creature;
        let mut last = kept.last;
        let end = last.as_mut().and_then(|last| last.end.take());
        let now = end.zip(last.as_ref()).map(|(end, last)| HireNow {
            standing: last.standing.clone(),
            stage: Stage::Rests(end.heard()),
        });
        let mut form = Self::with(Parts {
            id: kept.id,
            at,
            made_name: kept.made_name,
            wish: Wish {
                persona: kept.wish.persona,
                harness: kept.wish.harness.map(Into::into),
                model: (kept.wish.model).map(|(harness, provider, model)| {
                    (harness.into(), provider.into(), model.into())
                }),
                reports_to: kept.wish.reports_to.map(FonsoId::from),
            },
            proposal,
            purpose: kept.purpose.into(),
            name: kept.name.into(),
            persona: match kept.persona {
                KeptPersona::Everywhere => Pick::Everywhere,
                KeptPersona::Proposed => Pick::Proposed,
                KeptPersona::Chosen(id) => Pick::Chosen(id),
            },
            harness: kept.harness.into(),
            model: (kept.model).map(|(provider, model)| (provider.into(), model.into())),
            reports_to: kept.reports_to.map(FonsoId::from),
            creature: Creature {
                kind: kind_of_creature.into(),
                version,
                seed,
            },
            last: last.and_then(|last| {
                let computer = last.computer.map(ComputerKey::from).or(home)?;
                Some(Last {
                    key: last.key,
                    computer,
                    print: last.print,
                    refusals: last.refusals,
                    standing: last.standing,
                    instead_of: last.instead_of,
                })
            }),
            refusals: (kept.refused.into_iter())
                .map(|(computer, print, count)| ((computer.into(), print), count))
                .collect(),
            is_hiring: kept.is_hiring,
            now,
        });
        form.said = kept.said;
        form.is_checking = true;
        form.is_restored = true;
        if let Where::Here(chosen) = &form.at {
            form.register = match (kept.register, &chosen.place.kind) {
                // A saved press never sends anything by itself after Android has ended the app.
                (Some(KeptRegister::Unanswered), PlaceKind::New { .. }) => {
                    Some(crate::RegisterStatus::Unknown)
                }
                (Some(KeptRegister::Made), PlaceKind::Project { .. }) => {
                    Some(crate::RegisterStatus::Made(chosen.place.name.clone()))
                }
                _ => None,
            };
        }
        Some(form.begins())
    }
}
