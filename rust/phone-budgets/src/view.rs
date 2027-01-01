//! From the reply that counts to what the screen shows, at one moment.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use phone_merge::{FonsoId, Millis};

use crate::{
    budgets::{Answered, Budgets, Lane, Reply},
    media,
    rows::{
        Amount, Amounts, AtLimit, Bar, CannotRead, CheckPage, CheckState, ChosenFonso,
        ChosenProject, Difference, Nanos, Note, Outcome, Page, Reported, Row, RowKey, Section,
        ShortList, Shown, Span, Tone, What, WhenUnreachable, WhichComputer, Who, Why,
    },
    wire::{Happened, Period, Report, Spend, Status, Sums},
    words,
};

/// A report that is older is out of date. The Tracker has the same number. It's counted here as well, because a page can stand
/// open for longer than that.
const OUT_OF_DATE: Millis = 5 * 60_000;

impl Budgets {
    /// The page. `now` is the time of day, in Unix milliseconds.
    pub fn page(&self, now: Millis) -> Page {
        let shown = (self.chosen_lane())
            .and_then(|lane| Some((lane, lane.reply.as_ref()?)))
            .map(|(lane, reply)| self.shown(lane, reply, now));
        let cannot_read = self.cannot_read();
        Page {
            is_reading: shown.is_none() && cannot_read.is_none() && !self.lanes.is_empty(),
            cannot_read,
            shown,
        }
    }

    /// Only when every computer has failed. The reason of one that says more than silence goes before the others.
    fn cannot_read(&self) -> Option<CannotRead> {
        let all = (self.lanes.iter()).map(|lane| Some((lane.trouble?, lane)));
        let all: Vec<(Why, &Lane)> = all.collect::<Option<_>>()?;
        let says_more = all.iter().find(|(why, _)| *why != Why::NotAnswering);
        let (why, lane) = says_more.or_else(|| all.first())?;
        Some(CannotRead {
            why: *why,
            computer: lane.name.clone(),
            computers: self.lanes.len(),
        })
    }

    fn shown(&self, lane: &Lane, reply: &Reply, now: Millis) -> Shown {
        let mut rows = Rows::default();
        let status = &reply.status;
        let marks = at_limit(&status.at_limit).unwrap_or(AtLimit::Refuses);
        let no_limits = has_no_limits(status);
        let is_other = |report: &&Report| !differences(report).is_empty();
        rows.add(
            Section::About,
            "",
            What::About {
                time_zone: words::readable(&status.time_zone).unwrap_or_else(|| "".into()),
                no_limits,
                differ: (status.reports.iter().filter(is_other))
                    .map(|report| self.which(&report.machine, report.name.as_deref()))
                    .collect(),
            },
        );
        for key in &status.uncounted {
            let what = What::Uncounted {
                credential: key.credential_id.as_str().into(),
                name: self.names.key(&key.credential_id),
                calls: key.calls,
            };
            rows.add(Section::Uncounted, &key.credential_id, what);
        }
        let row = rows.add(Section::Overall, "", What::Overall);
        row.amounts = Some(amounts(&status.overall, marks));
        let held = status.overall.day.spend().held;
        if held > 0 {
            row.notes.push(Note::HeldToday {
                nano_usd: held.into(),
            });
        }
        if status.not_priced > 0 {
            row.notes.push(Note::NotPriced {
                calls: status.not_priced,
            });
        }
        let changes_at = self.computers(&mut rows, reply, now);
        self.fonsos(&mut rows, status, marks);
        self.projects(&mut rows, status, marks);
        self.sign_ins(&mut rows, status, marks);
        self.media(&mut rows, status);
        if !no_limits {
            self.reached(&mut rows, lane);
        }
        what_happens(&mut rows, status);
        Shown {
            computer: lane.name.clone(),
            read_at: reply.read_at.real,
            read_at_steady: reply.read_at.steady,
            synced_at: status.synced_at,
            answers: lane.trouble.is_none(),
            rows: rows.all,
            changes_at,
        }
    }

    fn which(&self, machine: &str, reported: Option<&str>) -> WhichComputer {
        let mut paired =
            (self.lanes.iter()).filter(|lane| lane.machine.as_deref() == Some(machine));
        // Two can have the same id, after a restore from a backup or because one has taken it from the other. Then it's the name of neither.
        let is_paired = paired.next().map(|lane| (lane, paired.next().is_none()));
        WhichComputer {
            paired: match is_paired {
                Some((lane, true)) => Some(lane.name.clone()),
                _ => None,
            },
            reported: match is_paired {
                Some((_, false)) => None,
                _ => reported.and_then(words::readable),
            },
        }
    }

    /// Each computer's part. Gives the next moment at which a report is out of date.
    fn computers(&self, rows: &mut Rows, reply: &Reply, now: Millis) -> Option<Millis> {
        let status = &reply.status;
        let mut machines: Vec<(&Arc<str>, Option<&Report>)> = (status.reports.iter())
            .map(|report| (&report.machine, Some(report)))
            .collect();
        let shares: BTreeSet<&Arc<str>> =
            (status.day_shares.keys().chain(status.month_shares.keys())).collect();
        let is_new =
            |machine: &&Arc<str>| status.reports.iter().all(|one| one.machine != **machine);
        machines.extend(shares.into_iter().filter(is_new).map(|one| (one, None)));

        let is_listed = |lane: &Lane| {
            (machines.iter()).any(|(machine, _)| lane.machine.as_deref() == Some(&***machine))
        };
        // A paired computer whose id nobody knows may be one of those that are listed under their own names. Then it would stand
        // there twice, once with its amounts and once as if it had reported nothing.
        let is_every_one_paired = (machines.iter()).all(|(machine, _)| {
            (self.lanes.iter()).any(|lane| lane.machine.as_ref() == Some(machine))
        });
        let missing: Vec<&Lane> = (self.lanes.iter())
            .filter(|lane| !is_listed(lane) && (lane.machine.is_some() || is_every_one_paired))
            .collect();
        if machines.len() + missing.len() < 2 {
            return None;
        }
        let mut changes_at: Option<Millis> = None;
        for (machine, report) in machines {
            let day = status.day_shares.get(machine).copied();
            let month = status.month_shares.get(machine).copied();
            let is_this = report.is_some_and(|report| report.itself);
            let has_part = day.is_some() || month.is_some();
            let written_at = report.and_then(|report| report.written_at);
            // The computer whose reply it is needn't have published its own totals to have counted them.
            let at = written_at.or_else(|| (is_this && has_part).then_some(reply.read_at.real));
            let is_old = report.is_some_and(|report| report.is_stale)
                || at.is_some_and(|at| now.saturating_sub(at) > OUT_OF_DATE);
            let waits_for_the_others =
                when_unreachable(status) == Some(WhenUnreachable::StopsPaidWork);
            let reported = match at {
                _ if waits_for_the_others && is_this && status.synced_at.is_none() => {
                    Reported::NotSynced
                }
                None => Reported::Nothing,
                Some(at) if is_old => Reported::OutOfDate { at },
                Some(at) => {
                    let ends = at.saturating_add(OUT_OF_DATE + 1);
                    changes_at = Some(changes_at.map_or(ends, |known| known.min(ends)));
                    Reported::At { at }
                }
            };
            let what = What::Computer {
                computer: self.which(machine, report.and_then(|report| report.name.as_deref())),
                report: reported,
                differs: report.map(differences).unwrap_or_default(),
            };
            let row = rows.add(Section::Computers, machine, what);
            row.amounts = Some(Amounts {
                today: part(day),
                month: part(month),
                mark: None,
            });
            let notes = [
                parts(day, month),
                match (written_at, day, month) {
                    (Some(_), None, None) => Some(Note::CountsForNothing),
                    (Some(_), Some(_), None) => Some(Note::CountsOnlyFor(Span::Day)),
                    (Some(_), None, Some(_)) => Some(Note::CountsOnlyFor(Span::Month)),
                    _ if is_old && has_part => Some(Note::IncludesLastReport),
                    _ => None,
                },
            ];
            row.notes = notes.into_iter().flatten().collect();
        }
        for lane in missing {
            let what = What::Computer {
                computer: WhichComputer {
                    paired: Some(lane.name.clone()),
                    reported: None,
                },
                report: Reported::Nothing,
                differs: Vec::new(),
            };
            let key = format!("paired\n{}", lane.computer.key.as_str());
            let row = rows.add(Section::Computers, &key, what);
            row.amounts = Some(Amounts {
                today: Amount::default(),
                month: Amount::default(),
                mark: None,
            });
        }
        changes_at
    }

    fn fonsos(&self, rows: &mut Rows, status: &Status, marks: AtLimit) {
        let limit = |nanos: Option<u64>| Amount {
            limit: nanos.map(Into::into),
            ..Amount::default()
        };
        let row = rows.add(Section::Fonsos, "every", What::EveryFonso);
        row.amounts = Some(Amounts {
            today: limit(status.defaults.day),
            month: limit(status.defaults.month),
            mark: None,
        });
        let all = all_of(&status.fonsos, self.names.fonsos.keys(), |id, sums| {
            let own = sums.is_some_and(|sums| sums.day.is_its_own() || sums.month.is_its_own());
            let name = self.names.fonso(id);
            let order = name.clone();
            let what = move |folded| What::Fonso {
                id: FonsoId::from(&**id),
                name,
                own_limits: own,
                folded,
            };
            (order, own, what)
        });
        self.list(rows, Section::Fonsos, ShortList::Fonsos, all, marks);
    }

    fn projects(&self, rows: &mut Rows, status: &Status, marks: AtLimit) {
        let all = all_of(&status.projects, self.names.projects.keys(), |id, sums| {
            let name = self.names.project(id);
            let order = name.clone();
            let project = self.names.projects.get(id);
            let workspace = project.and_then(|project| project.workspace.clone());
            let what = move |folded| What::Project {
                name,
                workspace,
                folded,
            };
            (order, sums.is_some_and(Sums::has_a_limit), what)
        });
        self.list(rows, Section::Projects, ShortList::Projects, all, marks);
    }

    /// Only those that the Tracker names: the vault also has subscriptions and keys that have nothing to do with it.
    fn sign_ins(&self, rows: &mut Rows, status: &Status, marks: AtLimit) {
        let all = all_of(&status.sign_ins, [].into_iter(), |id, sums| {
            let name = self.names.sign_in(id);
            let order = name.as_ref().map(|name| name.name.clone());
            let what = move |folded| What::SignIn { name, folded };
            (order, sums.is_some_and(Sums::has_a_limit), what)
        });
        self.list(rows, Section::SignIns, ShortList::SignIns, all, marks);
    }

    /// Those that have spent this month or have limits of their own, the most expensive first. The others are one row, and stand
    /// below it by name when it's open.
    fn list<W: FnOnce(bool) -> What>(
        &self,
        rows: &mut Rows,
        section: Section,
        list: ShortList,
        mut all: Vec<Entry<'_, W>>,
        marks: AtLimit,
    ) {
        all.sort_by(|one, other| one.order.cmp(&other.order));
        let (mut visible, folded): (Vec<_>, Vec<_>) = all
            .into_iter()
            .partition(|one| one.spent > 0 || one.has_own_limit);
        visible.sort_by_key(|one| std::cmp::Reverse(one.spent));
        let add = |rows: &mut Rows, entry: Entry<'_, W>, is_folded| {
            let row = rows.add(
                section,
                &format!("one\n{}", entry.id),
                (entry.what)(is_folded),
            );
            row.amounts = entry.sums.map(|sums| amounts(sums, marks));
        };
        for entry in visible {
            add(rows, entry, false);
        }
        if folded.is_empty() {
            return;
        }
        let is_open = self.unfolded.contains(&list);
        let count = folded.len();
        let what = What::More {
            list,
            count,
            is_open,
        };
        rows.add(section, "more", what);
        if is_open {
            for entry in folded {
                add(rows, entry, true);
            }
        }
    }

    fn media(&self, rows: &mut Rows, status: &Status) {
        // Without the list the Tracker is too old for such rules. To say that there are none would be wrong.
        let Some(rules) = &status.media else {
            return;
        };
        let about = What::AboutMedia {
            across_computers: media::across_computers(rules),
            unreadable: rules.unreadable,
            is_unreadable: rules.is_unreadable,
        };
        rows.add(Section::Media, "", about);
        if rules.rules.is_empty() && rules.unreadable == 0 && !rules.is_unreadable {
            rows.add(Section::Media, "none", What::NoMediaRule);
        }
        for rule in &rules.rules {
            let key = format!("rule\n{}", rule.rule_id.as_deref().unwrap_or_default());
            let what = What::MediaRule(media::rule(rule, &self.names, true));
            rows.add(Section::Media, &key, what);
        }
    }

    fn reached(&self, rows: &mut Rows, lane: &Lane) {
        let mut events: Vec<&Happened> = lane.history.shown.iter().rev().collect();
        // The cursors say in which order they were stored. That is nearly always the same.
        events.sort_by_key(|event| std::cmp::Reverse(event.at));
        for event in events {
            let limit = &event.limit;
            let id = limit.id.as_ref().or(match &*limit.scope {
                "alfonso" => event.fonso.as_ref(),
                "project" => event.project.as_ref(),
                _ => None,
            });
            let whose = (self.names.who(&limit.scope, id.map(|id| &**id))).unwrap_or(Who::Some);
            let computer = &lane.computer.key;
            let waits = (event.card.as_ref())
                .filter(|card| self.cards.contains(&(computer.clone(), (*card).clone())));
            let outcome = match (&*event.decision, waits) {
                ("pending", Some(card)) => Outcome::Waits {
                    computer: computer.clone(),
                    card: card.clone(),
                },
                ("pending", None) => Outcome::AskedFirst,
                _ => Outcome::Refused,
            };
            let what = What::Reached {
                whose,
                span: if limit.period == "day" {
                    Span::Day
                } else {
                    Span::Month
                },
                limit: limit.nanos.into(),
                at: event.at,
                outcome,
            };
            rows.add(Section::Reached, &event.cursor, what);
        }
    }

    /// The check of one Fonso.
    pub fn check(&self) -> CheckPage {
        let mut fonsos: Vec<(FonsoId, Arc<str>)> = (self.names.fonsos.iter())
            .map(|(id, name)| (FonsoId::from(&**id), name.clone()))
            .collect();
        fonsos.sort_by_cached_key(|(_, name)| words::folded(name));
        let mut projects: Vec<crate::Project> = self.names.projects.values().cloned().collect();
        projects.sort_by_cached_key(|project| words::folded(&project.name));
        let chosen = self.chosen_lane();
        CheckPage {
            computer: chosen.map(|lane| lane.name.clone()),
            fonso: self.check.fonso.as_ref().map(|id| ChosenFonso {
                id: FonsoId::from(&**id),
                name: self.names.fonso(id),
            }),
            project: self.check.project.as_ref().map(|id| ChosenProject {
                id: id.clone(),
                name: self.names.project(id),
            }),
            state: self.check_state(chosen, fonsos.is_empty()),
            fonsos,
            projects,
        }
    }

    fn check_state(&self, chosen: Option<&Lane>, knows_nobody: bool) -> CheckState {
        let Some(reply) = chosen.and_then(|lane| lane.reply.as_ref()) else {
            return CheckState::NoComputer;
        };
        let Some(subject) = self.check.subject() else {
            return if knows_nobody {
                CheckState::NoFonsos
            } else {
                CheckState::NotChosen
            };
        };
        match &self.check.answered {
            Answered::NotYet => CheckState::Checking,
            Answered::Unreadable => CheckState::Unreadable,
            Answered::Failed(why) => CheckState::CannotRead(*why),
            Answered::Checked(checked, at) => CheckState::Checked {
                at: *at,
                kinds: media::kinds(checked, reply.status.media.as_ref(), &subject, &self.names).0,
            },
        }
    }
}

/// The rows so far, and which keys they have.
#[derive(Default)]
struct Rows {
    all: Vec<Row>,
    keys: BTreeSet<RowKey>,
}

impl Rows {
    /// Two rows of one key would break the list on the screen, whatever a computer sends.
    fn add(&mut self, section: Section, id: &str, what: What) -> &mut Row {
        let mut key = RowKey(format!("{section:?}\n{id}").into());
        let mut count = 1;
        while !self.keys.insert(key.clone()) {
            count += 1;
            key = RowKey(format!("{section:?}\n{id}\n{count}").into());
        }
        self.all.push(Row {
            key,
            section,
            what,
            amounts: None,
            notes: Vec::new(),
        });
        self.all.last_mut().expect("just added")
    }
}

/// One Fonso, project or sign-in before it's a row.
struct Entry<'a, W> {
    id: &'a Arc<str>,
    /// Those without a name come after the others, and two of one name always stand in the same order.
    order: (bool, String, &'a Arc<str>),
    /// This month.
    spent: Nanos,
    has_own_limit: bool,
    /// `None` if the Tracker hasn't said anything about it.
    sums: Option<&'a Sums>,
    what: W,
}

/// Everyone whom the Tracker names or the app knows. `make` gives the name, whether it has limits of its own, and the row.
fn all_of<'a, W>(
    sent: &'a BTreeMap<Arc<str>, Sums>,
    known: impl Iterator<Item = &'a Arc<str>>,
    make: impl Fn(&'a Arc<str>, Option<&'a Sums>) -> (Option<Arc<str>>, bool, W),
) -> Vec<Entry<'a, W>> {
    let ids: BTreeSet<&Arc<str>> = sent.keys().chain(known).collect();
    let entry = |id: &'a Arc<str>| {
        let sums = sent.get(id);
        let (name, has_own_limit, what) = make(id, sums);
        Entry {
            id,
            order: (
                name.is_none(),
                name.as_deref().map(words::folded).unwrap_or_default(),
                id,
            ),
            spent: sums.map_or(0, |sums| sums.month.spend().whole()),
            has_own_limit,
            sums,
            what,
        }
    };
    ids.into_iter().map(entry).collect()
}

fn amounts(sums: &Sums, marks: AtLimit) -> Amounts {
    let (today, month) = (amount(&sums.day), amount(&sums.month));
    Amounts {
        today,
        month,
        mark: (today.reached || month.reached).then_some(marks),
    }
}

fn amount(period: &Period) -> Amount {
    let spent = period.spend().whole();
    let limit = period.limit.map(Nanos::from);
    let reached = limit.is_some_and(|limit| spent >= limit);
    Amount {
        spent: Some(spent),
        limit,
        reached,
        bar: limit.map(|limit| Bar {
            filled: filled(spent, limit),
            tone: match () {
                () if reached => Tone::Red,
                () if spent * 5 >= limit * 4 => Tone::Amber,
                () => Tone::Green,
            },
        }),
    }
}

/// In thousandths. Whole numbers all the way: the largest amounts have more digits than a floating number can hold.
fn filled(spent: Nanos, limit: Nanos) -> u16 {
    let part = match limit {
        0 if spent > 0 => 1_000,
        0 => 0,
        limit => (spent * 1_000 / limit).min(1_000),
    };
    u16::try_from(part).expect("at most 1,000")
}

/// A computer's part of an amount. One that isn't there was not reported.
fn part(spend: Option<Spend>) -> Amount {
    Amount {
        spent: spend.map(Spend::whole),
        ..Amount::default()
    }
}

/// The parts of today's amount, or else of the month's, if not all of it is charged.
fn parts(day: Option<Spend>, month: Option<Spend>) -> Option<Note> {
    let is_open = |spend: &Spend| spend.held > 0 || spend.estimated > 0;
    let day = day.filter(is_open).map(|spend| (Span::Day, spend));
    let (of, spend) = day.or_else(|| Some((Span::Month, month.filter(is_open)?)))?;
    Some(Note::Parts {
        of,
        charged: spend.priced.into(),
        held: spend.held.into(),
        estimated: spend.estimated.into(),
    })
}

fn has_no_limits(status: &Status) -> bool {
    let lists = [&status.fonsos, &status.projects, &status.sign_ins];
    let mut all = lists.into_iter().flat_map(BTreeMap::values);
    status.defaults.day.is_none()
        && status.defaults.month.is_none()
        && !status.overall.has_a_limit()
        && !all.any(Sums::has_a_limit)
}

fn at_limit(word: &str) -> Option<AtLimit> {
    match word {
        "refuse" => Some(AtLimit::Refuses),
        "card" => Some(AtLimit::AsksFirst),
        _ => None,
    }
}

/// The Tracker says `stop`. The settings of the desktop call the same `stop_paid_work`.
fn unreachable(word: &str) -> Option<WhenUnreachable> {
    match word {
        "keep_going" => Some(WhenUnreachable::KeepsGoing),
        "stop" | "stop_paid_work" => Some(WhenUnreachable::StopsPaidWork),
        _ => None,
    }
}

fn when_unreachable(status: &Status) -> Option<WhenUnreachable> {
    unreachable(status.when_unreachable.as_deref()?)
}

/// A word that this version doesn't know, here or there, leaves its entry out: half of a comparison says nothing.
fn differences(report: &Report) -> Vec<Difference> {
    let known = report.differs.iter().filter_map(|one| {
        let both = || Some((one.here.as_deref()?, one.there.as_deref()?));
        Some(match &*one.what {
            "limits" => Difference::Limits,
            "at_limit" => {
                let (here, there) = both()?;
                Difference::AtLimit {
                    here: at_limit(here)?,
                    there: at_limit(there)?,
                }
            }
            "when_unreachable" => {
                let (here, there) = both()?;
                Difference::WhenUnreachable {
                    here: unreachable(here)?,
                    there: unreachable(there)?,
                }
            }
            "time_zone" => {
                let (here, there) = both()?;
                Difference::TimeZone {
                    here: words::readable(here)?,
                    there: words::readable(there)?,
                }
            }
            _ => return None,
        })
    });
    let mut known: Vec<Difference> = known.collect();
    if known.is_empty() && !report.limits_match {
        known.push(Difference::Something);
    }
    known
}

fn what_happens(rows: &mut Rows, status: &Status) {
    if let Some(does) = at_limit(&status.at_limit) {
        rows.add(Section::AtLimit, "limit", What::AtLimit(does));
    }
    if let Some(does) = when_unreachable(status) {
        let together = (status.media.as_ref()).and_then(media::across_computers) == Some(true);
        let what = What::WhenUnreachable {
            does,
            media_goes_on: does == WhenUnreachable::StopsPaidWork && together,
        };
        rows.add(Section::AtLimit, "unreachable", what);
    }
}
