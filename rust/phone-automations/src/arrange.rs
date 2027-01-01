//! What the rules that all apps share have to know of each automation, and the order that they make of it.
//!
//! They live in the crate `automations-page`: which automation stands where, how many there are of a kind, and what a search finds.

use std::{collections::HashMap, sync::Arc};

use automations_page::{
    Automation, Automations as Ordered, Fonso, Key, Kind, LastRun, Need as Its,
};

use crate::{
    automations::{Automations, InWorkspace},
    cards::{From, Made},
    held::{Held, Off, Resume, State},
    rows::{AutomationKey, NamePart, Need, Outcome, Reaches, TheirWords, Update},
};

/// All automations in their order. It's made anew only when something that the order goes by is another one.
#[derive(Clone, Debug)]
pub(crate) struct Arranged {
    pub all: Arc<Ordered>,
    /// What it was made of. One that is the same is the same object.
    from: Vec<Arc<Automation>>,
    keys: Arc<HashMap<Key, AutomationKey>>,
}

impl Arranged {
    /// The card that a key of the shared rules is about.
    pub(crate) fn key(&self, key: &Key) -> Option<&AutomationKey> {
        self.keys.get(key)
    }
}

/// The words as the shared rules have them. The text is the same object.
fn shared(words: &TheirWords) -> automations_page::TheirWords {
    automations_page::TheirWords(words.0.clone())
}

/// The words as this crate has them.
pub(crate) fn ours(words: &automations_page::TheirWords) -> TheirWords {
    TheirWords(words.0.clone())
}

impl std::convert::From<Its> for Need {
    fn from(need: Its) -> Self {
        match need {
            Its::Approval => Self::Approval,
            Its::UpdateApproval => Self::UpdateApproval,
            // No computer says yet whether it's a key or a sign-in that is missing.
            Its::Key | Its::SignIn => Self::Key,
            Its::RunFailed => Self::RunFailed,
            Its::Decision => Self::Decision,
            Its::StoppedByComputer => Self::StoppedByComputer,
            Its::StoppedByMove => Self::StoppedByMove,
        }
    }
}

/// The id of the kind of an automation. An older computer doesn't send one, so it's what the automation was made of.
pub(crate) fn kind_of(row: &Held) -> Option<&Arc<str>> {
    let package = || row.comes_with().map(|persona| &persona.package);
    let sent = row.kind.as_ref().map(|kind| &kind.id);
    sent.or_else(package).or(row.template.as_ref())
}

/// One automation for the shared rules.
pub(crate) fn automation(
    key: &AutomationKey,
    row: &Held,
    made: &crate::rows::Card,
    from: &From,
) -> Automation {
    let mut name = String::new();
    for part in made.name.parts.iter() {
        if let NamePart::Text(text) = part {
            name.push_str(text.as_str());
        }
    }
    let state = from.says.as_ref().unwrap_or(&row.state);
    Automation {
        line: row.summary.as_ref().map(shared),
        purpose: row.purpose.as_ref().map(shared),
        kind: kind_of(row).map(|id| {
            let sent = row.kind.as_ref();
            let title = sent.and_then(|kind| kind.title.as_ref());
            Kind {
                id: id.clone(),
                title: title.or(from.kind_title.as_ref()).map(shared),
                line: sent.and_then(|kind| kind.summary.as_ref()).map(shared),
            }
        }),
        fonso: belongs_to(row, from),
        reaches_everyone: row.reaches == Reaches::EveryFonso,
        values: (row.said.split('\n'))
            .filter(|value| !value.is_empty())
            .map(Into::into)
            .collect(),
        needs: needs(row, state),
        held_by_review: from.is_on_card,
        // The order doesn't go by when it was, so a run that ended well changes nothing in it.
        last_run: (row.last_run.as_ref()).map(|run| LastRun {
            at: 0,
            failed: run.outcome == Outcome::Failed,
        }),
        next_run_at: row.runs_once_at,
        runs_once: row.runs_once_at.is_some(),
        ..Automation::new(
            format!("{}\n{}", key.computer.as_str(), key.id),
            name.trim().to_owned(),
            &*from.computer_name,
            stands(row, from.says.as_ref()),
        )
    }
}

/// The Fonso that an automation belongs to, with its name and its workspace.
fn belongs_to(row: &Held, from: &From) -> Option<Fonso> {
    let id = row.belongs_to().map(|id| Arc::from(id.as_str()));
    let (name, workspace) = match &from.belongs_to {
        Some((name, workspace)) => (Some(automations_page::TheirWords(name.clone())), workspace),
        None => (None, &None),
    };
    // One for a whole workspace is found by that, whoever has set it up.
    if let Reaches::Workspace { id: Some(its), .. } = &row.reaches {
        return Some(Fonso {
            id: id.unwrap_or_default(),
            name,
            workspace: Some(its.clone()),
        });
    }
    Some(Fonso {
        id: id?,
        name,
        workspace: workspace.clone(),
    })
}

/// Whether it runs, and otherwise who has decided that it doesn't. `says` is what its computer has said about it beside the list.
fn stands(row: &Held, says: Option<&State>) -> automations_page::Stands {
    use automations_page::Stands::{Off as Is, On, Paused, Unknown};
    if row.persona.as_ref().is_some_and(|persona| persona.is_off) {
        // Somebody has turned the switch of its persona.
        return Paused;
    }
    match says.unwrap_or(&row.state) {
        State::Enabled | State::NeedsReconciling => On,
        // It can be running, and nobody may miss that.
        State::Other(_) | State::Removed => Unknown,
        // The reason in the row is that of an earlier time if the computer has just answered to a tap.
        State::Disabled if says.is_some() => Paused,
        State::Disabled => match row.off {
            Off::Moved | Off::Resume(Resume::Card) => Is(Its::Approval),
            Off::Resume(Resume::Key) => Is(Its::Key),
            Off::AfterMove { .. } | Off::Replaced => Is(Its::StoppedByMove),
            Off::ByComputer | Off::Resume(Resume::Ended) => Is(Its::StoppedByComputer),
            Off::ByOwner | Off::Other | Off::Resume(Resume::Declined) => Paused,
        },
        State::Pending => Is(match row.off {
            _ if row.decline.is_some() => Its::StoppedByComputer,
            _ if row.waits_for_key => Its::Key,
            Off::AfterMove { .. } => Its::StoppedByMove,
            _ => Its::Approval,
        }),
    }
}

/// What one that is on needs from the person. That its last run failed is said beside it.
fn needs(row: &Held, state: &State) -> Option<Its> {
    match row.update {
        Some(Update::WaitsForApproval { .. }) => return Some(Its::UpdateApproval),
        Some(Update::WaitsForKey { .. } | Update::NeedsKey { .. }) => return Some(Its::Key),
        Some(Update::NotAsked { .. } | Update::NotInstalled(_)) | None => {}
    }
    (*state == State::NeedsReconciling).then_some(Its::Decision)
}

impl Automations {
    /// The order of all automations, and the cards that it's about.
    pub(crate) fn arranged(&mut self) -> Arranged {
        let mut rows = Vec::new();
        for lane in &self.lanes {
            for row in lane.list.iter().flat_map(|list| list.rows.values()) {
                let key = AutomationKey {
                    computer: lane.computer.key.clone(),
                    id: row.id.clone(),
                };
                rows.push((key, row.clone()));
            }
        }
        let all: Vec<(AutomationKey, Made)> = (rows.into_iter())
            .filter_map(|(key, row)| Some((key.clone(), self.made(&key, &row)?)))
            .collect();
        let is_same = self.arranged.as_ref().filter(|before| {
            let its = all.iter().map(|(_, made)| &made.its);
            before.from.len() == all.len()
                && its
                    .zip(&before.from)
                    .all(|(one, other)| Arc::ptr_eq(one, other))
        });
        if let Some(before) = is_same {
            return before.clone();
        }
        self.work.count(|work| work.arranged += 1);
        if self.has_cards() > all.len() {
            let used: std::collections::HashSet<&AutomationKey> =
                all.iter().map(|(key, _)| key).collect();
            self.cards.keep(|key| used.contains(key));
        }
        let from: Vec<Arc<Automation>> = all.iter().map(|(_, made)| made.its.clone()).collect();
        let keys = (all.into_iter()).map(|(key, made)| (made.its.key.clone(), key));
        let arranged = Arranged {
            all: Arc::new(Ordered::new(
                from.iter().map(|its| Automation::clone(its)).collect(),
            )),
            from,
            keys: Arc::new(keys.collect()),
        };
        self.arranged = Some(arranged.clone());
        arranged
    }

    /// Whether an automation is for a Fonso. `None` if nobody can tell.
    pub(crate) fn reaches(
        &self,
        lane: &crate::lane::Lane,
        row: &Held,
        fonso: &phone_merge::FonsoId,
    ) -> Option<bool> {
        let known = self.fonsos.get(fonso);
        match &row.reaches {
            // Every Fonso of its computer. One on another computer isn't among them.
            Reaches::EveryFonso => {
                let on = known.and_then(|known| known.on.as_ref());
                Some(on.is_none_or(|on| *on == lane.computer.key))
            }
            Reaches::Fonso(id) => Some(id == fonso),
            Reaches::Workspace { id, .. } => match (id, known.map(|known| &known.workspace)) {
                (None, _) | (_, None | Some(InWorkspace::NotKnown)) => None,
                (Some(_), Some(InWorkspace::None)) => Some(false),
                (Some(id), Some(InWorkspace::One(its))) => Some(id == its),
            },
            Reaches::Nobody => Some(false),
            Reaches::Unknown => None,
        }
    }
}
