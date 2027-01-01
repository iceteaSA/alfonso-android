//! The sheet of one automation: what stands there from the list, and its details.

use std::sync::Arc;

use automations_page::words as shared;
use phone_causes::{Piece, Reasons, Sentence, Trouble, View};
use phone_merge::{ComputerKey, Millis};
use sentences::Language;

use crate::{
    answer::ReadDetails,
    automations::{AskId, Automations, Now},
    held::{Held, Off, Over, Resume, State},
    lane::Clock,
    limits,
    page::is_silent,
    rows::{
        Approval, AutomationKey, CameFrom, Card, Details, Full, InstallState, KeptBy, LastRun,
        LastRuns, Offer, Outcome, Run, RunsInShort, Sheet, Standing,
    },
};

/// What makes the details of a row old: another state, version or last run.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Mark {
    state: State,
    version: Option<i64>,
    last_run: Option<LastRun>,
    resume: Option<Resume>,
}

impl Mark {
    fn of(row: &Held) -> Self {
        Self {
            state: row.state.clone(),
            version: row.version,
            last_run: row.last_run.clone(),
            resume: match row.off {
                Off::Resume(status) => Some(status),
                _ => None,
            },
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct OpenSheet {
    pub key: AutomationKey,
    /// The row that counts now.
    pub row: Arc<Held>,
    details: Details,
    detail_over: Option<Box<Over>>,
    detail_refusal: Option<Reasons>,
    run_reasons: Vec<(Arc<str>, Reasons)>,
    read: Option<AskId>,
    read_at: Option<Millis>,
    /// The row for which the details were asked for last.
    read_for: Option<Mark>,
}

impl OpenSheet {
    pub(crate) fn new(key: AutomationKey, row: Arc<Held>) -> Self {
        Self {
            key,
            row,
            details: Details::Reading,
            detail_over: None,
            detail_refusal: None,
            run_reasons: Vec::new(),
            read: None,
            read_at: None,
            read_for: None,
        }
    }

    pub(crate) fn is_due(&self, row: &Held, clock: &mut Clock) -> bool {
        let is_new = self.read_for.as_ref() != Some(&Mark::of(row));
        !row.is_projected
            && self.read.is_none()
            && is_new
            && (self.read_at).is_none_or(|at| clock.has_come(at + limits::DETAILS_EVERY))
    }

    pub(crate) fn asked(&mut self, id: AskId, row: &Arc<Held>, now: Now) {
        self.read = Some(id);
        self.read_at = Some(now.steady);
        self.read_for = Some(Mark::of(row));
        if !matches!(self.details, Details::Here(_)) {
            self.details = Details::Reading;
            self.detail_refusal = None;
        }
    }

    pub(crate) fn is_asked(&self, id: AskId) -> bool {
        self.read == Some(id)
    }

    pub(crate) fn here(
        &mut self,
        ReadDetails {
            row,
            full,
            run_reasons,
        }: ReadDetails,
    ) {
        self.read = None;
        // The list can replace the sheet's row without replacing its details.
        self.detail_over = row.over.clone();
        self.row = Arc::new(row);
        self.run_reasons = run_reasons;
        self.detail_refusal = None;
        let is_same = matches!(&self.details, Details::Here(before) if **before == full);
        if !is_same {
            self.details = Details::Here(Arc::new(full));
        }
    }

    pub(crate) fn failed(&mut self, details: Details, reasons: Option<Reasons>) {
        self.read = None;
        // What was read before is still right, only older.
        if details == Details::Gone || !matches!(self.details, Details::Here(_)) {
            self.details = details;
            self.detail_over = None;
            self.detail_refusal = reasons;
            self.run_reasons.clear();
        }
    }

    pub(crate) fn try_again(&mut self) {
        if self.read.is_none() && self.details == Details::NotRead {
            self.details = Details::Reading;
            self.detail_refusal = None;
            self.read_for = None;
            self.read_at = None;
        }
    }

    pub(crate) fn end_session(&mut self) {
        self.read = None;
        self.read_at = None;
        self.read_for = None;
        if self.details == Details::NotRead {
            self.details = Details::Reading;
            self.detail_refusal = None;
        }
    }
}

impl Over {
    fn show(&self, view: &View<'_>) -> Option<Trouble> {
        let says = self
            .reasons
            .as_ref()
            .and_then(|reasons| reasons.known_sentence(view))
            .or_else(|| {
                Some(Sentence {
                    language: view.language,
                    pieces: vec![Piece::Words(self.says.as_ref()?.as_str().into())],
                })
            })?;
        // The reason explains what already happened; there is nothing to retry or fix.
        Some(Trouble {
            says,
            short: None,
            help: None,
            doubt: None,
            reason: None,
            command: None,
            link: None,
            quotes: Vec::new(),
            step: None,
            can_try_again: false,
            code: None,
            details: None,
            computer: view.computer_id.map(str::to_owned),
        })
    }
}

/// How the runs went that the computer has told of. Nobody can say that all is fine of runs that can't be read.
fn in_short(full: &Full, language: Language) -> Option<RunsInShort> {
    let runs = &full.runs;
    let says = if runs.is_empty() {
        if full.unreadable > 0 {
            return None;
        }
        LastRuns::Never(shared::never_ran(language))
    } else {
        // Of one that needs a decision nobody knows how it ended, and that isn't fine either.
        let is_wrong = |run: &&Run| {
            matches!(
                run.outcome,
                Some(Outcome::Failed | Outcome::NeedsReconciling)
            )
        };
        let count = |number: usize| u64::try_from(number).unwrap_or(u64::MAX);
        let failed = runs.iter().filter(is_wrong).count();
        LastRuns::Ran {
            label: shared::last_runs(language, count(runs.len())),
            result: match failed {
                0 => shared::all_fine(language),
                _ => shared::runs_failed(language, count(failed)),
            },
            has_failed: failed > 0,
            last_failure: runs
                .iter()
                .find(is_wrong)
                .and_then(|run| run.ended_at.or(run.at)),
        }
    };
    Some(RunsInShort {
        heading: shared::runs_heading(language),
        says,
    })
}

/// Why an automation is off, or why its last run failed, if its computer has said so.
fn explanation(row: &Held, standing: &Standing, view: &View<'_>) -> Option<Trouble> {
    match standing {
        Standing::AfterMove { says } => row
            .off_reasons
            .as_ref()?
            .show_explanation(view, Some(says.as_str())),
        Standing::Paused { by: None } if row.state == State::Disabled => {
            row.off_reasons.as_ref()?.show_explanation(view, None)
        }
        Standing::LastRunFailed if row.last_run.as_ref()?.outcome == Outcome::Failed => {
            row.last_run_reasons.as_ref()?.show_explanation(view, None)
        }
        _ => None,
    }
}

impl Automations {
    /// Why an automation stopped, is off, or failed on its last run, as it stands on the sheet.
    pub fn standing_explanation(&self, sheet: &Sheet, view: &View<'_>) -> Option<Trouble> {
        let open = self.sheet.as_ref()?;
        let row = &open.row;
        if sheet.card.standing == Standing::Removed {
            return open
                .detail_over
                .iter()
                .chain(&row.over)
                .find_map(|over| over.show(view));
        }
        // The link beside Resume already explains that the automation needs approval.
        if row.off == Off::Resume(Resume::Card)
            && self
                .refused_changes()
                .any(|(key, _, id)| key == &sheet.card.key && id.is_some())
        {
            return None;
        }
        explanation(row, &sheet.card.standing, view)
    }

    /// Why an automation stands among those that need the person, for its row in the list.
    pub fn need_explanation(&self, card: &Card, view: &View<'_>) -> Option<Trouble> {
        explanation(self.row(&card.key)?, &card.standing, view)
    }

    /// The explanations for removed rows already read from this computer, in list order.
    pub fn removed_explanations<'a>(
        &'a self,
        computer: &'a ComputerKey,
        view: &'a View<'_>,
    ) -> impl Iterator<Item = (AutomationKey, Trouble)> + 'a {
        self.lane(computer)
            .into_iter()
            .flat_map(|lane| &lane.removed.rows)
            .filter_map(move |row| {
                let trouble = row.over.as_deref()?.show(view)?;
                let key = AutomationKey {
                    computer: computer.clone(),
                    id: row.id.clone(),
                };
                Some((key, trouble))
            })
    }

    /// Why the details could not be read, when the computer sent a known reason.
    pub fn details_explanation(&self, sheet: &Sheet, view: &View<'_>) -> Option<Trouble> {
        if sheet.details != Details::NotRead {
            return None;
        }
        self.sheet
            .as_ref()?
            .detail_refusal
            .as_ref()?
            .show_explanation(view, None)
    }

    /// Failed runs on the sheet that have a shared sentence. The run's own error is separate.
    pub fn run_explanations<'a>(
        &'a self,
        view: &'a View<'_>,
    ) -> impl Iterator<Item = (Arc<str>, Trouble)> + 'a {
        self.sheet
            .iter()
            .flat_map(|sheet| &sheet.run_reasons)
            .filter_map(|(id, reasons)| Some((id.clone(), reasons.show_explanation(view, None)?)))
    }

    /// Gives the sheet the row that counts now.
    pub(crate) fn look_at_sheet(&mut self) {
        let Some(sheet) = &self.sheet else {
            return;
        };
        let row = match self.row(&sheet.key) {
            Some(row) => row.clone(),
            None => {
                let lane = self.lane(&sheet.key.computer);
                let Some(list) = lane.and_then(|lane| lane.list.as_ref()) else {
                    return;
                };
                // The list has everything that is left, so it was removed there, unless its row can't be read any more.
                let state = if list.has_unreadable(&sheet.key.id) {
                    State::Other(None)
                } else {
                    State::Removed
                };
                if sheet.row.state == state {
                    return;
                }
                Arc::new(Held {
                    state,
                    allowed: Some(Offer::default()),
                    ..Held::clone(&sheet.row)
                })
            }
        };
        if let Some(sheet) = &mut self.sheet {
            sheet.row = row;
        }
    }

    pub(crate) fn make_sheet(&mut self, language: Language) -> Option<Sheet> {
        let sheet = self.sheet.as_ref()?;
        let (key, row) = (sheet.key.clone(), sheet.row.clone());
        let details = match &sheet.details {
            _ if row.is_projected => Details::NotYet,
            // The computer may never have been able to show them, and one that is silent can't. They are read when it's back.
            Details::Reading
                if (self.lane(&key.computer)).is_some_and(|lane| {
                    lane.is_refused() || is_silent(lane) || lane.is_here() && !lane.offers().details
                }) =>
            {
                Details::NotRead
            }
            details => details.clone(),
        };
        let mut card = self.card(&key, &row)?;
        let words = crate::cards::words_of(&row, &card.name, false);
        if words != card.words {
            Arc::make_mut(&mut card).words = words;
        }
        let lane = self.lane(&key.computer)?;
        let full = match &details {
            Details::Here(full) => Some(&**full),
            _ => None,
        };
        let came_from = self.came_from(lane, &row, full);
        let kept_by = row.kept_by.clone().or_else(|| {
            let persona = row.comes_with()?;
            Some(KeptBy::Persona(persona.name.clone()))
        });
        Some(Sheet {
            card,
            computer: lane.name.clone(),
            came_from,
            fires: row.fires.clone(),
            ends_with_first_match: row.ends_with_first_match,
            ends_at: row.ends_at,
            runs: full.and_then(|full| in_short(full, language)),
            keys: row.keys.clone(),
            kept_by,
            asking: (self.press.as_ref())
                .filter(|press| press.question.key == key)
                .map(|press| press.question.clone()),
            details,
        })
    }

    fn came_from(&self, lane: &crate::lane::Lane, row: &Held, full: Option<&Full>) -> CameFrom {
        if let Some(persona) = row.comes_with() {
            return CameFrom::Persona(persona.name.clone());
        }
        if let Some(name) = &row.template {
            let template = self.template(lane, name);
            return CameFrom::Template {
                name: name.clone(),
                title: template.and_then(|template| template.title.clone()),
                by: row.made_by.clone(),
            };
        }
        let Some(owner) = row.installer() else {
            return CameFrom::NotKnown;
        };
        let is_the_one = |version: i64, state: &InstallState, approval: Option<&Approval>| {
            Some(version) == row.version
                && *state == InstallState::Approved
                && approval == Some(&Approval::Card)
        };
        let approved_at = full.and_then(|full| {
            let mut installs = full.installs.iter();
            installs
                .find(|one| is_the_one(one.version, &one.state, one.approval.as_ref()))?
                .decided_at
        });
        CameFrom::Installed {
            by: owner.clone(),
            approved_at,
        }
    }
}
