//! What another computer says that it allowed, and asking the page's vault to end it.
//!
//! The vault doesn't know the device that signed such a permission, so it can't check it, and says only what the other computer has
//! reported. **A report proves neither who has approved something nor that it still works, and a missing one proves nothing at
//! all.** So it never becomes a [`Row`](crate::Row), and nothing here ever says that a permission has ended.
//!
//! One mistake would be bad: a yes that ends another permission than the one that the person has read. So a request names the
//! computer, the permission and its record together, as they stood in the report, and it's looked at once more before the question,
//! at the yes and right before it leaves. If anything about it is another one by then, nothing goes out.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, MemberComputer};
use phone_permissions::{folded, readable};
use serde::Deserialize;
use serde_json::json;

use crate::{
    limits,
    list::{List, Report},
    orders::{CallId, Params},
    rows::{
        Ended, Holder, ReportKey, ReportQuestion, ReportState, ReportedBy, ReportedComputer,
        ReportedRow, ReportedScope, ReportedSecret, SheetId,
    },
    secrets::{For, Heard, Lane, Open, Secrets, Sheet},
};

/// So many digits at the end of a fingerprint tell two computers apart, as everywhere in the app.
const MARK: usize = 8;

/// A request to end a reported permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Attempt {
    call: CallId,
    /// The computer whose vault was asked. Only its own list can say what became of it.
    vault: ComputerKey,
    /// What the person confirmed, including names resolved outside the report.
    sheet: ReportSheet,
    state: AttemptState,
    /// Only a list that was asked for later than this knows of it.
    after: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttemptState {
    Sending,
    Started,
    NotKnown,
    /// It surely came to nothing. "Revoke" is back with the next list and not before.
    NotStarted,
}

/// The question on the sheet, with the report that it's about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportSheet {
    report: Report,
    fonso_name: Option<String>,
    session: u64,
    asks: ReportQuestion,
}

impl ReportSheet {
    pub fn question(&self, id: SheetId) -> ReportQuestion {
        ReportQuestion {
            id,
            ..self.asks.clone()
        }
    }
}

/// A report beside all others of the same page.
struct Seen<'a> {
    report: &'a Report,
    /// Another report is about the same secret and the same holder.
    has_others: bool,
    /// Reports with identical details need the automation installation ID to tell them apart.
    needs_install: bool,
    /// A person can tell it from every other report, and so can the vault.
    is_sure: bool,
}

impl Seen<'_> {
    fn scope(&self) -> ReportedScope {
        let grant = &self.report.grant;
        ReportedScope {
            lasts: grant.lasts.clone(),
            ends_at: grant.ends_at,
            methods: grant.methods.clone(),
            sign_in: grant.sign_in,
            program: grant.program.clone(),
            install: (self.report.install.clone()).filter(|_| self.needs_install),
        }
    }
}

/// Everything that a row says about how far a permission reaches. **When it ends isn't in it,** only whether it does: of two moments
/// that are close together the page says the same words.
fn as_read(report: &Report) -> String {
    let grant = &report.grant;
    let mut methods = grant.methods.clone();
    methods.sort();
    let version = match &grant.holder {
        Holder::Automation { version, .. } => Some(version),
        _ => None,
    };
    let ends = grant.ends_at.is_some();
    let what = (&grant.lasts, ends, version, methods);
    format!("{what:?} {} {:?}", grant.sign_in, grant.program)
}

/// How many times each value is there.
fn counted<T: Ord>(all: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
    let mut counts = BTreeMap::new();
    for one in all {
        *counts.entry(one).or_insert(0) += 1;
    }
    counts
}

impl Secrets {
    /// The page's vault with its list.
    fn page_list(&self) -> Option<(&Lane, &List)> {
        self.list_of(self.vault.as_ref()?)
    }

    /// Who has a permission, as a person reads it: two Fonsos with one name read the same, and so do two without any.
    fn holder_as_read(&self, holder: &Holder) -> String {
        match holder {
            Holder::Fonso { id, workers } => {
                let name = id.as_ref().and_then(|id| self.fonso_name(id));
                format!("fonso {workers} {}", folded(&name.unwrap_or_default()))
            }
            Holder::Automation { id, .. } => format!("automation {}", folded(id)),
            Holder::Worker { .. } | Holder::Other => String::new(),
        }
    }

    fn fonso_name(&self, id: &phone_merge::FonsoId) -> Option<String> {
        readable(self.fonso_names.get(id)?, limits::TEXT)
    }

    /// The computer with this vault. It's found by its fingerprint alone: what its machine is called says nothing about who it is.
    fn reporting(&self, vault: &Arc<str>) -> ReportedComputer {
        let pairing = self.of_vault(vault).map(|at| (at.key, at.name));
        let mut member = MemberComputer::resolve(vault.clone(), pairing, &self.account_members);
        member.name = (member.name).filter(|name| readable(name, limits::TEXT).is_some());
        let is_taken = |name: &Arc<str>| {
            let name = folded(name);
            let paired = (self.lanes.iter()).map(|lane| (&lane.computer.vault, &lane.at.name));
            let known = self.account_members.iter().map(|(id, name)| (id, name));
            (paired.chain(known)).any(|(id, other)| id != vault && folded(other) == name)
        };
        let needs_mark = member.name.as_ref().is_none_or(is_taken);
        ReportedComputer {
            mark: needs_mark.then(|| vault[vault.len() - MARK..].into()),
            member,
        }
    }

    /// Every report of the page, without those that the page shows as a permission already.
    fn seen(&self) -> Vec<Seen<'_>> {
        let Some((lane, list)) = self.page_list() else {
            return Vec::new();
        };
        if list.reports.is_empty() {
            return Vec::new();
        }
        let checked = list.grants(&lane.computer.vault);
        let beside = (self.others_with_lists())
            .flat_map(|(lane, held)| held.list.grants(&lane.computer.vault));
        // Only the very same record is the same permission. The same name or holder says nothing.
        let shown: BTreeSet<(&str, &str, &str)> = (checked.chain(beside))
            .filter_map(|(on, _, grant)| Some((on, &*grant.id, grant.digest.as_deref()?)))
            .collect();
        let reports: Vec<&Report> = (list.reports.iter())
            .filter(|report| !shown.contains(&report.target()))
            .collect();

        let ids: BTreeSet<&Arc<str>> = reports.iter().map(|report| &report.computer).collect();
        let names: BTreeMap<&Arc<str>, String> = (ids.into_iter())
            .map(|id| {
                let ReportedComputer { member, mark } = self.reporting(id);
                let name = folded(member.name.as_deref().unwrap_or_default());
                (id, format!("{name} {mark:?}"))
            })
            .collect();
        let same_computer = counted(names.values());
        let same_target = counted(reports.iter().map(|report| report.target()));

        let whose = |report: &Report| {
            let holder = self.holder_as_read(&report.grant.holder);
            (report.computer.clone(), report.name.clone(), holder)
        };
        let whose: Vec<_> = reports.iter().map(|report| whose(report)).collect();
        let reads: Vec<String> = reports.iter().map(|report| as_read(report)).collect();
        let installs: Vec<String> = (reports.iter())
            .map(|report| folded(report.install.as_deref().unwrap_or_default()))
            .collect();
        let same_holder = counted(whose.iter());
        let same_words = counted(whose.iter().zip(&reads));
        let same_all = counted(whose.iter().zip(&reads).zip(&installs));

        (reports.iter().enumerate())
            .map(|(at, report)| {
                let (whose, reads) = (&whose[at], &reads[at]);
                Seen {
                    report,
                    has_others: same_holder[whose] > 1,
                    needs_install: same_words[&(whose, reads)] > 1,
                    is_sure: same_all[&((whose, reads), &installs[at])] == 1
                        && same_target[&report.target()] == 1
                        && same_computer[&names[&report.computer]] == 1
                        // An unknown holder would leave the question unable to say who loses access.
                        && report.grant.holder != Holder::Other
                        // A computer doesn't report to itself.
                        && report.computer != lane.computer.vault,
                }
            })
            .collect()
    }

    /// What was asked for this permission. Its id is enough: a request ends the permission on every computer that has it.
    fn attempt(&self, report: &Report) -> Option<&Attempt> {
        (self.attempts.iter()).find(|one| one.sheet.report.grant.id == report.grant.id)
    }

    /// Whether the vault would begin to end it now, as far as this phone can know.
    fn is_open_to(&self, seen: &Seen<'_>) -> bool {
        let lane = self.page_list().map(|(lane, _)| lane);
        let can_ask = lane.is_some_and(|lane| {
            lane.is_here && lane.computer.offers_revoke && lane.no_changes.is_none()
        });
        can_ask
            && self.reports_from.is_some()
            && seen.is_sure
            && seen.report.can_revoke
            && !seen.report.grant.is_removing
    }

    /// The sections of the page, only with the rows for which the person searches.
    pub(crate) fn reported(&self) -> Vec<ReportedBy> {
        let Some(vault) = self.vault.as_ref() else {
            return Vec::new();
        };
        let mut computers: BTreeMap<&Arc<str>, (ReportedComputer, Vec<ReportedSecret>)> =
            BTreeMap::new();
        for seen in self.seen() {
            let report = seen.report;
            let (computer, secrets) = (computers.entry(&report.computer))
                .or_insert_with(|| (self.reporting(&report.computer), Vec::new()));
            let holder = match &report.grant.holder {
                Holder::Fonso { id: Some(id), .. } => self.fonso_name(id),
                Holder::Automation { id, .. } => Some(id.to_string()),
                _ => None,
            };
            let texts = [
                Some(&*report.name),
                computer.member.name.as_deref(),
                computer.mark.as_deref(),
                holder.as_deref(),
            ];
            if !self.fits(&texts.into_iter().flatten().collect::<Vec<_>>()) {
                continue;
            }
            let attempt = self.attempt(report);
            let row = ReportedRow {
                key: ReportKey {
                    vault: vault.clone(),
                    reading: self.reports_from.unwrap_or_default(),
                    computer: report.computer.clone(),
                    id: report.grant.id.clone(),
                    digest: report.digest.clone(),
                },
                holder: report.grant.holder.clone(),
                scope: seen.scope(),
                state: match attempt.map(|attempt| attempt.state) {
                    // What the vault says itself is all that counts.
                    _ if report.grant.is_removing => ReportState::Started,
                    Some(AttemptState::Started) => ReportState::Started,
                    Some(AttemptState::Sending) => ReportState::Asking,
                    Some(AttemptState::NotKnown) => ReportState::NotKnown,
                    Some(AttemptState::NotStarted) | None => ReportState::Reported,
                },
                can_revoke: attempt.is_none() && self.is_open_to(&seen),
            };
            match secrets.iter_mut().find(|one| one.name == report.name) {
                Some(secret) => secret.rows.push(row),
                None => secrets.push(ReportedSecret {
                    name: report.name.clone(),
                    rows: vec![row],
                }),
            }
        }
        let mut all: Vec<ReportedBy> = (computers.into_values())
            .filter(|(_, secrets)| !secrets.is_empty())
            .map(|(computer, mut secrets)| {
                secrets.sort_by_cached_key(|one| (folded(&one.name), one.name.clone()));
                ReportedBy { computer, secrets }
            })
            .collect();
        // One without a name comes last, and two with the same stay in the order of their fingerprints.
        all.sort_by_cached_key(|one| {
            let name = one.computer.member.name.as_deref().map(folded);
            (name.is_none(), name)
        });
        all
    }

    /// The question for this report, if it can be asked now.
    fn report_sheet(&self, target: (&str, &str, &str)) -> Option<ReportSheet> {
        let seen = self.seen();
        let seen = seen.iter().find(|seen| seen.report.target() == target)?;
        if self.attempt(seen.report).is_some() {
            return None;
        }
        self.reviewed_report(seen)
    }

    fn reviewed_report(&self, seen: &Seen<'_>) -> Option<ReportSheet> {
        let (lane, list) = self.page_list()?;
        if !self.is_open_to(seen) {
            return None;
        }
        Some(ReportSheet {
            report: seen.report.clone(),
            fonso_name: match &seen.report.grant.holder {
                Holder::Fonso { id: Some(id), .. } => self.fonso_name(id),
                _ => None,
            },
            session: lane.session,
            asks: ReportQuestion {
                id: SheetId(0),
                name: seen.report.name.clone(),
                holder: seen.report.grant.holder.clone(),
                computer: self.reporting(&seen.report.computer),
                vault: lane.at.clone(),
                has_same_name: list.secret(&seen.report.name).is_some(),
                scope: seen.has_others.then(|| seen.scope()),
            },
        })
    }

    /// The person has tapped "Revoke" on a reported permission. Then [`sheet`](Self::sheet) has the question. `None` if the row comes
    /// from an earlier reading or doesn't offer it any more.
    pub fn press_revoke_reported(&mut self, row: &ReportKey) -> Option<SheetId> {
        if self.vault.as_ref() != Some(&row.vault) || self.reports_from != Some(row.reading) {
            return None;
        }
        let sheet = self.report_sheet((&row.computer, &row.id, &row.digest))?;
        Some(self.opens(row.vault.clone(), Sheet::RevokeReported(Box::new(sheet))))
    }

    fn is_still_asked(&self, vault: &ComputerKey, sheet: &ReportSheet) -> bool {
        self.vault.as_ref() == Some(vault)
            && self.report_sheet(sheet.report.target()).as_ref() == Some(sheet)
    }

    /// Close a question that no longer describes the permission so the person sees the new row first.
    pub(crate) fn look_at_report(&mut self, reads_again: bool) {
        let Some(Open {
            vault,
            what: Sheet::RevokeReported(sheet),
            ..
        }) = &self.sheet
        else {
            return;
        };
        if !self.is_still_asked(vault, sheet) {
            self.end_sheet();
            if reads_again {
                self.reads_reports_again();
            }
        }
    }

    fn reads_reports_again(&mut self) {
        // The next one who opens the page has it read anyway.
        if self.is_open && !self.is_reading() {
            self.ask_list();
        }
    }

    /// The person has said yes. It goes out once, and only for what they have read.
    pub(crate) fn confirms_report(&mut self, vault: &ComputerKey, sheet: &ReportSheet) {
        if !self.is_still_asked(vault, sheet) {
            return self.reads_reports_again();
        }
        let (computer, id, digest) = sheet.report.target();
        let shown = json!({"computer": computer, "grant_id": id, "record_digest": digest});
        let call = self.call(
            vault,
            "secret.revoke_grant",
            Params(json!({"shown": shown}).to_string().into()),
            For::RevokeReported,
        );
        self.attempts.push(Attempt {
            call,
            vault: vault.clone(),
            sheet: sheet.clone(),
            state: AttemptState::Sending,
            after: 0,
        });
    }

    /// Whether a change may still leave. It can have waited, and a request about a report counts only in the session of the yes and for
    /// the report as it stood there. If not, it ends as [`End::NotSent`](crate::End::NotSent).
    pub(crate) fn may_dispatch_reported(&self, call: CallId) -> bool {
        let Some(attempt) = self.attempts.iter().find(|one| one.call == call) else {
            return true;
        };
        attempt.state == AttemptState::Sending
            && self.vault.as_ref() == Some(&attempt.vault)
            && (self.seen().iter())
                .find(|seen| seen.report.target() == attempt.sheet.report.target())
                .and_then(|seen| self.reviewed_report(seen))
                .as_ref()
                == Some(&attempt.sheet)
    }

    /// How such a request has ended.
    pub(crate) fn has_revoked_report(&mut self, call: CallId, heard: &Heard<'_>) {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Outcome {
            outcome: String,
        }
        let after = self.number();
        let Some(attempt) = self.attempts.iter_mut().find(|one| one.call == call) else {
            return;
        };
        attempt.after = after;
        attempt.state = match heard {
            Heard::Done(raw) => match serde_json::from_str::<Outcome>(raw.get()) {
                Ok(end) if end.outcome == "revoked" => AttemptState::Started,
                Ok(end) if end.outcome == "not_found" => AttemptState::NotStarted,
                _ => AttemptState::NotKnown,
            },
            // A temporary storage failure can come after the write began. Only a
            // refusal before pairing or authorization proves a non-start.
            Heard::Refused(why) if why.before_write => AttemptState::NotStarted,
            Heard::Refused(_) | Heard::Lost => AttemptState::NotKnown,
            Heard::NotSent | Heard::NotStored => AttemptState::NotStarted,
        };
        if attempt.state == AttemptState::NotStarted {
            let (name, vault) = (attempt.sheet.report.name.clone(), attempt.vault.clone());
            self.says(&name, &vault, Ended::RevocationNotStarted);
        }
        if self.is_open {
            self.ask_list();
        }
    }

    /// The page's vault has been read. Its word about a permission replaces what this phone remembers, but never what another vault was
    /// asked: that one could have begun, and nobody else knows it.
    pub(crate) fn has_reports(&mut self, computer: &ComputerKey, list: &List, asked: u64) {
        let is_here = self.lane(computer).is_some_and(|lane| lane.is_here);
        if !is_here || !list.is_shared || list.is_catching_up {
            return;
        }
        self.reports_from = Some(asked);
        self.attempts.retain(|one| match one.state {
            AttemptState::Sending => true,
            AttemptState::NotStarted => asked <= one.after,
            AttemptState::Started | AttemptState::NotKnown => {
                asked <= one.after || one.vault != *computer
            }
        });
    }

    /// The computer is unpaired. What became of the requests that were still on their way to its vault stays unknown.
    pub(crate) fn attempts_are_unpaired(&mut self, computer: &ComputerKey) {
        for one in &mut self.attempts {
            if one.vault == *computer && one.state == AttemptState::Sending {
                one.state = AttemptState::NotKnown;
            }
        }
    }
}
