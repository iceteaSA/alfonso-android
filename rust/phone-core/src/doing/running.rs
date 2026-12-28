//! The way of a run of a command to its computer, and of its end back to the card in the chat.
//!
//! What it means is decided in `phone_commands`, and how often it goes in `phone_changes`. Here the run only becomes a tap like that of
//! any other page. **Its line and what a new start has to know of it are written in one step,** and before that nothing leaves. So a
//! start finds either both, or a run that surely never left.

use std::collections::BTreeMap;

use phone_changes::{Answer, End, Kind, RunCommand, Tap, Why};
use phone_commands::{Kept, Run, RunEnd};
use phone_store::{KeptRun, Unfinished};
use phone_views::Now;

use super::taps::{Owner, PageTap};
use super::{Do, Doing, Number};
use crate::commanding::record_of;
use crate::kotlin::CommandId;
use crate::replies::{id_of, text_of};
use crate::storing::OneRun;

#[derive(Default)]
pub(super) struct Running {
    /// What a new start has to know of each run that has no end.
    records: BTreeMap<CommandId, String>,
}

/// The lines of runs that no page will ever say anything about: their pairing is over, or an earlier version of the app has written them.
/// They would be told at each start otherwise.
pub(super) fn without_a_page(lines: &[Unfinished], kept: &[KeptRun]) -> Vec<CommandId> {
    let is_one = |line: &&Unfinished| {
        line.kind == Kind::RunCommand.word() && !kept.iter().any(|run| run.id == line.id)
    };
    let ids = lines.iter().filter(is_one).map(|line| id_of(&line.id));
    ids.flatten().collect()
}

impl Doing {
    /// The person has pressed "Run".
    pub fn runs(&mut self, run: Run, kept: &Kept, now: Now) {
        let id = run.press.0;
        let Some(computer) = self.number_of(&run.computer.as_str().into()) else {
            return self.act(Do::RunEnded(id, RunEnd::NotSent));
        };
        self.running.records.insert(id, record_of(kept));
        let tap = Tap::RunCommand(RunCommand {
            module: run.command.service,
            command: run.command.id,
            subject: run.subject,
            args: run.args,
            preview: run.preview,
        });
        let tap = PageTap {
            id,
            owner: Owner::Run,
            computer,
            fonso: None,
            tap,
            at: None,
            until: None,
            settles: None,
        };
        self.page_taps(tap, now);
    }

    /// Its chat has moved, and a new start has to look for it there.
    pub fn run_is_kept_as(&mut self, kept: &Kept) {
        if let Some(record) = self.running.records.get_mut(&kept.press.0) {
            *record = record_of(kept);
        }
    }

    /// What goes into the storage together with the line of this tap, if it's a run.
    pub(super) fn is_kept_with_its_line(&self, id: CommandId, computer: Number) -> Option<OneRun> {
        let record = self.running.records.get(&id)?.clone();
        let others = self.taps.open.iter().filter(|(its, tap)| {
            // Any of these may still send something, and then nobody can tell whose line is whose.
            **its != id && tap.owner == Owner::Run && tap.computer == computer
        });
        Some(OneRun {
            record,
            others: others.map(|(id, _)| text_of(*id)).collect(),
        })
    }

    /// The phone was locked, and this run was allowed by a check of the person. If nothing of it has left, nothing will. One that may have
    /// arrived goes on: only the same request once more finds out what became of it, and it never runs a second time.
    pub fn voids_a_run(&mut self, id: CommandId) {
        if let Some(tap) = self.taps.open.get_mut(&id)
            && tap.owner == Owner::Run
        {
            tap.is_void |= !tap.has_been_out;
        }
    }

    /// `answer` is what the service has said last, if that has ended it. The table for it stands in the documentation of `phone_commands`.
    pub(super) fn run_ended(&mut self, id: CommandId, end: End, answer: Option<&Answer>) {
        self.running.records.remove(&id);
        let said = || match answer {
            Some(Answer::Body(body)) => RunEnd::Answered(body.clone()),
            Some(Answer::Refused { code, detail, .. }) => RunEnd::Refused {
                code: code.clone(),
                detail: detail.clone(),
            },
            None => RunEnd::Open { body: None },
        };
        let end = match end {
            End::Done(_) => said(),
            End::Refused(refused) => match refused.why {
                Why::Storage | Why::StorageFull => RunEnd::NotStored,
                _ => said(),
            },
            End::NotSent | End::Restoring | End::TakenBack => RunEnd::NotSent,
            End::MaybeArrived { .. } => RunEnd::Open {
                body: match answer {
                    Some(Answer::Body(body)) => Some(body.clone()),
                    _ => None,
                },
            },
        };
        self.act(Do::RunEnded(id, end));
    }
}
