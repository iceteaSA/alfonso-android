//! The form as Android keeps it when it ends the app, and the form made out of it again.
//!
//! The form's own id is in it from the first moment on, and out of that the keys of its hires are made. So a form that comes back from
//! before a press, because the app has crashed, hires nobody a second time. What the person has read about the last hire is in it, too:
//! once they have seen how it has ended, nobody else on the phone knows it any more.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::FonsoId;
use phone_pictures::Creature;
use phone_views::{Asker, ComputerName, Face};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::answer::{Heard, Reason};
use crate::form::{Runner, Saved};
use crate::hire::{HireNow, Stage};
use crate::hiring::{Hiring, Last, Output, Parts, Pick, Proposed, print_of_the_long_parts};
use crate::key::Standing;
use crate::limits::SAVED;
use crate::places::{Place, PlaceKind};
use crate::proposal::Proposal;

/// The form in which it's kept. One of another version counts as nothing.
const VERSION: u32 = 2;

#[derive(Serialize, Deserialize)]
struct Kept {
    version: u32,
    id: [u8; 32],
    computer: String,
    computer_name: (String, Option<String>),
    is_workspace: bool,
    place: String,
    place_name: String,
    /// The head of the project, or the heads of the workspace. Their pictures come back with the lists.
    heads: Vec<(String, Option<String>)>,
    folders: Vec<String>,
    runners: Vec<(String, String)>,
    purpose: String,
    name: String,
    persona: KeptPersona,
    harness: String,
    model: Option<(String, String)>,
    reports_to: Option<String>,
    creature: (String, u32, [u8; 32]),
    proposal: Option<KeptProposal>,
    last: Option<KeptHire>,
    refusals: Vec<(u64, u32)>,
    is_hiring: bool,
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
        let asker = |asker: &Asker| {
            let name = asker.name.as_deref().map(str::to_owned);
            (asker.fonso.as_str().to_owned(), name)
        };
        let (is_workspace, place, heads) = match &self.place.kind {
            PlaceKind::Project { id, head } => (false, id.clone(), vec![asker(head)]),
            PlaceKind::Workspace { id, heads } => {
                (true, id.clone(), heads.iter().map(asker).collect())
            }
        };
        let name = &self.computer_name;
        Kept {
            version: VERSION,
            id: self.id,
            computer: self.computer.as_str().to_owned(),
            computer_name: (
                name.name.to_string(),
                name.mark.as_deref().map(str::to_owned),
            ),
            is_workspace,
            place,
            place_name: self.place.name.to_string(),
            heads,
            folders: self.place.folders.iter().map(|it| it.to_string()).collect(),
            runners: (self.runners.iter())
                .map(|runner| (runner.harness.to_string(), runner.name.to_string()))
                .collect(),
            purpose: self.purpose.text.as_str().to_owned(),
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
                print: last.print,
                refusals: last.refusals,
                standing: last.standing.clone(),
                instead_of: last.instead_of.clone(),
                end: (self.now.as_ref())
                    .filter(|_| self.is_hiring)
                    .and_then(KeptEnd::of),
            }),
            refusals: self
                .refusals
                .iter()
                .map(|(print, count)| (*print, *count))
                .collect(),
            is_hiring: self.is_hiring,
        }
    }

    /// Opens the form again as it was. `None` if this isn't the saved state of a form, or of another version of the app.
    ///
    /// Nothing can be sent before [`Event::HiresAreKnown`](crate::Event::HiresAreKnown): the form can have been sent already. If a hire
    /// was on its way, the page says so until then.
    pub fn restore(saved: &Saved) -> Option<(Self, Output)> {
        let kept: Kept = serde_json::from_slice(saved.bytes()).ok()?;
        if kept.version != VERSION {
            return None;
        }
        let asker = |(id, name): &(String, Option<String>)| Asker {
            fonso: FonsoId::from(id.as_str()),
            name: name.as_deref().map(Arc::from),
            face: Face::default(),
        };
        let kind = match kept.is_workspace {
            true => PlaceKind::Workspace {
                id: kept.place,
                heads: kept.heads.iter().map(asker).collect(),
            },
            false => PlaceKind::Project {
                id: kept.place,
                head: kept.heads.first().map(asker)?,
            },
        };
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
            computer: kept.computer.into(),
            computer_name: Arc::new(ComputerName {
                name: kept.computer_name.0.into(),
                mark: kept.computer_name.1.map(Into::into),
            }),
            place: Place {
                kind,
                name: kept.place_name.into(),
                folders: kept.folders.into_iter().map(Into::into).collect(),
            },
            runners: (kept.runners.into_iter())
                .map(|(harness, name)| Runner {
                    harness: harness.into(),
                    name: name.into(),
                })
                .collect(),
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
            last: last.map(|last| Last {
                key: last.key,
                print: last.print,
                refusals: last.refusals,
                standing: last.standing,
                instead_of: last.instead_of,
            }),
            refusals: BTreeMap::from_iter(kept.refusals),
            is_hiring: kept.is_hiring,
            now,
        });
        form.is_checking = true;
        form.is_restored = true;
        Some(form.begins())
    }
}
