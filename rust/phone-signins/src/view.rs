//! From what is held to what the screen shows, at one moment. Nothing is read again here, and no text is copied.

use std::sync::Arc;

use phone_merge::{ComputerKey, MemberComputer, Millis};

use crate::{
    ChangeKind,
    change::{Change, is_removable},
    held::{Basis, Check, Held, Kind, Reason, State},
    join::Entry,
    limits,
    rows::{
        Access, AccessPage, Action, ConditionReason, Details, Fix, Group, GroupKind, HomeCheck,
        KeptOn, Line, Note, Page, Paid, Place, Plan, Row, Seen, ServiceCopy, ShownCost, Shows,
        SignInPage, Standing, What,
    },
    sheets::is_withdrawn,
    signins::{Lane, ListedRow, SignIns, Trouble},
    taps::TapKey,
    words::folded,
};

const GROUPS: [GroupKind; 5] = [
    GroupKind::AiModels,
    GroupKind::Search,
    GroupKind::Cloud,
    GroupKind::Communication,
    GroupKind::Other,
];

impl SignIns {
    /// The page with all sign-ins and keys. `now` is on the steady clock, in milliseconds.
    pub fn page(&self, now: Millis) -> Page {
        self.page_of(now, |_| true)
    }

    /// The same page with only the rows in which each word of the text stands somewhere: in a name, a label, the account, the
    /// provider, the plan or the name of a computer. Capitals and accents don't matter. A text without words leaves
    /// everything there. It's made for each letter: nothing is read or joined again. `now` is on the steady clock.
    pub fn search(&self, text: &str, now: Millis) -> Page {
        let text: String = text.chars().take(limits::SEARCH).collect();
        let text = folded(&text);
        let words: Vec<&str> = text.split_whitespace().take(limits::WORDS).collect();
        self.page_of(now, |entry| {
            self.work.count(|work| work.searched += 1);
            words.iter().all(|word| entry.search.contains(word))
        })
    }

    fn page_of(&self, now: Millis, is_wanted: impl Fn(&Entry) -> bool) -> Page {
        let mut groups: Vec<Group> = Vec::from(GROUPS.map(|kind| Group {
            kind,
            rows: Vec::new(),
        }));
        for entry in self.entries.iter().filter(|entry| is_wanted(entry)) {
            groups[entry.kind as usize].rows.push(self.row_of(entry));
        }
        groups.retain(|group| !group.rows.is_empty());
        let notes: Vec<Note> = self.lanes.iter().flat_map(notes).collect();
        let answering = self.lanes.iter().filter(|lane| lane.is_fresh());
        let oldest = answering
            .filter_map(|lane| lane.checked_at.map(|at| at.steady))
            .min();
        let is_old = |at: &Millis| now.saturating_sub(*at) >= limits::FRESH;
        Page {
            nothing: self.entries.is_empty() && notes.is_empty() && !self.lanes.is_empty(),
            groups,
            notes,
            checked_at: oldest.filter(is_old),
            changes_at: (oldest.filter(|at| !is_old(at)))
                .map(|at| at.saturating_add(limits::FRESH)),
            is_reading: self.lanes.iter().any(Lane::is_reading),
        }
    }

    /// The row of the page on which this one stands, with all its computers. `None` if it isn't there any more.
    pub fn row(&self, place: &Place) -> Option<Row> {
        Some(self.row_of(self.entry(place)?))
    }

    fn entry(&self, place: &Place) -> Option<&Entry> {
        let is_it = |&(lane, at): &(usize, usize)| {
            let lane = &self.lanes[lane];
            let row = &lane.rows()[at];
            lane.computer.key == place.computer && row.held.id == place.id && row.nth == place.nth
        };
        self.entries
            .iter()
            .find(|entry| entry.members.iter().any(is_it))
    }

    /// What each vault's own list can establish about a copy of the selected sign-in.
    pub fn service_copies<'a>(
        &'a self,
        place: &Place,
    ) -> impl Iterator<Item = (&'a ComputerKey, ServiceCopy<'a>)> {
        let entry = self.entry(place);
        self.lanes.iter().enumerate().map(move |(at, lane)| {
            let copy = entry.and_then(|entry| entry.members.iter().find(|(on, _)| *on == at));
            let status = if !lane.has_a_list() {
                ServiceCopy::None
            } else if lane.is_fresh() && lane.is_proof() {
                match copy.map(|&(_, row)| &lane.rows()[row]) {
                    Some(row) if !row.is_doubled => ServiceCopy::Unique(&row.held.id),
                    _ => ServiceCopy::None,
                }
            } else if lane.trouble.is_some() || lane.unreadable > 0 {
                ServiceCopy::Unavailable
            } else {
                ServiceCopy::Reading
            };
            (&lane.computer.key, status)
        })
    }

    fn row_of(&self, entry: &Entry) -> Row {
        self.work.count(|work| work.made += 1);
        let parts = entry.members.iter().map(|&(lane, at)| {
            let lane = &self.lanes[lane];
            (lane, &lane.rows()[at])
        });
        let lines: Vec<Line> = parts
            .clone()
            .map(|(lane, row)| self.line(lane, row))
            .collect();
        let mut names: Vec<Arc<str>> = Vec::new();
        for (_, row) in parts.clone() {
            if !names.contains(&row.held.name) {
                names.push(row.held.name.clone());
            }
        }
        // Of two that are equally bad the first counts.
        let mut worst = &lines[0].standing;
        for line in &lines {
            if line.standing.rank() > worst.rank() {
                worst = &line.standing;
            }
        }
        let plan = match &lines[..] {
            [only] if only.standing == Standing::Works => only.plan.clone(),
            _ => None,
        };
        Row {
            place: lines[0].place.clone(),
            names,
            provider: parts.clone().find_map(|(_, row)| row.held.provider.clone()),
            standing: worst.clone(),
            plan,
            lines,
        }
    }

    fn line(&self, lane: &Lane, row: &ListedRow) -> Line {
        let place = place(lane, row);
        let held = &row.held;
        Line {
            computer: lane.name.clone(),
            only_here: held.this_computer_only,
            what: self.what(lane, held),
            standing: self.standing(lane, held),
            fix: fix(held),
            plan: plan(held).filter(|_| held.copy.is_none()),
            change: self.changing(lane, &TapKey::Row(place.clone())),
            place,
        }
    }

    fn standing(&self, lane: &Lane, row: &Held) -> Standing {
        let Some(moving) = &row.moving else {
            return standing(lane, row);
        };
        Standing::Moving {
            to: moving.to.as_ref().map(|id| {
                let pairing = self.lanes.iter().find(|lane| lane.vault() == Some(id));
                let pairing = pairing.map(|lane| (lane.name.key.clone(), lane.name.name.clone()));
                MemberComputer::resolve(id.clone(), pairing, &self.account_members)
            }),
            since_ms: moving.since_ms,
        }
    }

    fn what(&self, lane: &Lane, row: &Held) -> What {
        let label = row.label.clone();
        if let Some(copy) = &row.copy {
            return What::Copy {
                home: self.home(copy.home.as_deref(), &row.id, &lane.computer.key),
                check: match copy.check {
                    Check::Done => HomeCheck::Done,
                    Check::Problem => HomeCheck::Problem,
                    Check::NotYet => HomeCheck::NotYet,
                },
            };
        }
        match row.kind {
            Kind::Account => What::Account { label },
            Kind::ApiKey => What::Key {
                label,
                added_at: row.added_at,
            },
            Kind::Other => What::Other { label },
        }
    }

    fn changing(&self, lane: &Lane, key: &TapKey) -> Option<crate::Changing> {
        // There are never many, and mostly none.
        self.taps.get(key).map(|tap| tap.shown(Some(lane)))
    }

    /// The page of one sign-in or key on one computer. A change always belongs to one vault, so a row with several computers
    /// has as many of these pages. It's there for each place, also for one that is gone.
    pub fn sign_in(&self, place: &Place) -> SignInPage {
        let lane = self.lane(&place.computer);
        let shows = match (self.find(place), lane) {
            (Some((lane, row)), _) => Shows::Row(Box::new(self.details(lane, row))),
            (None, Some(lane)) if !lane.is_proof() => Shows::NotKnown,
            (None, _) => Shows::Gone,
        };
        SignInPage {
            place: place.clone(),
            computer: lane.map(|lane| lane.name.clone()),
            shows,
            change: lane.and_then(|lane| self.changing(lane, &TapKey::Row(place.clone()))),
            notes: lane.map(notes).unwrap_or_default(),
            is_reading: lane.is_some_and(Lane::is_reading),
        }
    }

    fn details(&self, lane: &Lane, row: &ListedRow) -> Details {
        self.work.count(|work| work.made += 1);
        let place = place(lane, row);
        let held = &row.held;
        let own = held.copy.is_none();
        let can_edit = own && held.moving.is_none();
        let lets = |kind| can_edit && lane.lets_change(kind);
        let withdrawn = is_withdrawn(held, lane);
        let provider = held.provider.as_deref();
        let has_plans = provider.is_some_and(|provider| lane.book.draft(provider).is_some());
        let has_prices = lane.computer.offers.as_ref().is_some_and(|its| its.prices);
        let versions = held.choices().len();
        let is_busy = self.is_busy(&TapKey::Row(place.clone()), &place);
        let can_change = can_edit && lane.is_fresh() && !row.is_doubled && !is_busy;
        let condition = held.open_condition();
        let kept_on = self.kept_on(&place.computer, held);
        let ends_a_copy = |kind| matches!(kind, ChangeKind::Delete | ChangeKind::KeepOnlyHere);
        let account = (held.kind == Kind::Account && own)
            .then(|| held.account.clone().or_else(|| held.label.clone()));
        Details {
            seen: Seen {
                place: place.clone(),
                revision: row.revision,
            },
            name: held.name.clone(),
            provider: held.provider.clone(),
            what: self.what(lane, held),
            account: held.account.clone(),
            signed_in_as: account.flatten(),
            only_here: held.this_computer_only,
            standing: self.standing(lane, held),
            fix: fix(held),
            link: condition.filter(|_| own).and_then(|one| one.link.clone()),
            plan: plan(held).filter(|_| own),
            plan_opens: lets(ChangeKind::SetPlan) && has_prices && has_plans,
            cost: own.then(|| cost(held, withdrawn)),
            cost_opens: lets(ChangeKind::SetCost),
            prices_withdrawn: withdrawn,
            versions: if own {
                u32::try_from(versions).unwrap_or(u32::MAX)
            } else {
                0
            },
            versions_open: lets(ChangeKind::KeepVersion) && versions > 0,
            access: if own {
                self.accesses(lane, &place, held)
            } else {
                Vec::new()
            },
            access_unnamed: if own { held.unnamed_permissions } else { 0 },
            actions: actions(held)
                .into_iter()
                .filter(|(kind, _)| lets(*kind))
                .filter(|(kind, _)| kept_on.is_none() || !ends_a_copy(*kind))
                .map(|(_, action)| action)
                .collect(),
            can_change,
            read_only: (lane.computer.offers.as_ref())
                .is_some_and(|offers| own && offers.changes.is_empty()),
            kept_on: kept_on.map(|(lane, is_done)| KeptOn {
                computer: lane.name.clone(),
                is_done,
            }),
        }
    }

    fn accesses(&self, lane: &Lane, place: &Place, row: &Held) -> Vec<Access> {
        let one = |one: &crate::held::Permission| {
            let key = TapKey::Access(place.computer.clone(), one.id.clone());
            Access {
                grant: one.id.clone(),
                name: one.label.clone(),
                can_remove: is_removable(&one.id)
                    && self.lets_change(place, ChangeKind::RemoveAccess)
                    && !self.is_busy(&key, place),
                change: self.changing(lane, &key),
            }
        };
        row.permissions.iter().map(one).collect()
    }

    /// The page of one access that the person has given on this sign-in or key.
    pub fn access(&self, place: &Place, grant: &str) -> AccessPage {
        let Some(lane) = self.lane(&place.computer) else {
            return AccessPage {
                access: None,
                is_gone: true,
                change: None,
            };
        };
        let found = self.find(place).filter(|(_, row)| row.held.copy.is_none());
        let access = found.and_then(|(_, row)| {
            let all = self.accesses(lane, place, &row.held);
            all.into_iter().find(|one| *one.grant == *grant)
        });
        let is_gone = match (&access, found) {
            (Some(_), _) => false,
            (None, Some((_, row))) => row.held.unnamed_permissions == 0,
            (None, None) => lane.is_proof(),
        };
        let key = TapKey::Access(place.computer.clone(), grant.into());
        AccessPage {
            access,
            is_gone,
            change: self.changing(lane, &key),
        }
    }
}

pub(crate) fn place(lane: &Lane, row: &ListedRow) -> Place {
    Place {
        computer: lane.computer.key.clone(),
        id: row.held.id.clone(),
        nth: row.nth,
    }
}

fn notes(lane: &Lane) -> Vec<Note> {
    let computer = || lane.name.clone();
    // The moment is only worth something beside rows.
    let since = lane
        .checked_at
        .filter(|_| !lane.rows().is_empty())
        .map(|at| at.real);
    let mut notes = Vec::new();
    if !lane.has_a_list() {
        notes.push(Note::NotOffered(computer()));
        return notes;
    }
    match lane.trouble {
        Some(Trouble::NoAnswer) => notes.push(Note::Silent {
            computer: computer(),
            since,
        }),
        Some(Trouble::CantRead) => notes.push(Note::CantRead {
            computer: computer(),
            since,
        }),
        Some(Trouble::AccessOff) => notes.push(Note::PhoneAccessOff(computer())),
        None if !lane.is_fresh() => notes.push(Note::NotYetRead(computer())),
        None => {}
    }
    if lane.unreadable > 0 {
        notes.push(Note::RowsUnreadable {
            computer: computer(),
            count: lane.unreadable,
        });
    }
    notes
}

fn standing(lane: &Lane, row: &Held) -> Standing {
    if let Some(condition) = row.open_condition() {
        let provider = row.provider.as_deref();
        let provider = provider.and_then(|provider| lane.book.name(provider));
        return Standing::Condition {
            reason: match condition.reason {
                Reason::Verification => ConditionReason::Verification,
                Reason::Ineligible => ConditionReason::Ineligible,
                Reason::Other => ConditionReason::Other,
            },
            provider: provider.unwrap_or(&row.name).clone(),
        };
    }
    match row.state {
        State::Ok => Standing::Works,
        State::SignedOut => Standing::SignedOut,
        State::KeyRefused => Standing::KeyRefused,
        State::NeedsSignIn => Standing::NeedsSignIn,
        State::Damaged => Standing::Damaged,
        State::Other => Standing::Unknown,
    }
}

fn fix(row: &Held) -> Option<Fix> {
    match row.state {
        _ if row.copy.is_some() || row.moving.is_some() => None,
        State::NeedsSignIn => Some(Fix::SignInAgain),
        State::KeyRefused => Some(Fix::ReplaceKey),
        _ => None,
    }
}

fn plan(row: &Held) -> Option<Plan> {
    row.plan.as_ref().map(|plan| Plan {
        name: plan.name.as_ref().unwrap_or(&plan.tier).clone(),
        by_person: plan.by_person,
    })
}

fn cost(row: &Held, withdrawn: bool) -> ShownCost {
    let basis = row.cost.filter(|_| row.cost_is_chosen || !withdrawn);
    ShownCost {
        cost: match basis {
            Some(Basis::PayPerUse) => Some(Paid::PerUse),
            Some(Basis::CoveredByPlan) => Some(Paid::ByPlan),
            Some(Basis::Other) | None => None,
        },
        by_person: row.cost_is_chosen,
    }
}

/// The card at the bottom, in its order.
fn actions(row: &Held) -> Vec<(ChangeKind, Action)> {
    let mut actions = Vec::new();
    if let Some(condition) = row.open_condition() {
        let confirmed = condition.reason == Reason::Verification;
        actions.push((
            ChangeKind::ClearCondition,
            Action::ClearCondition { confirmed },
        ));
    }
    actions.push(if row.state == State::SignedOut {
        (ChangeKind::TurnBackOn, Action::TurnBackOn)
    } else {
        (ChangeKind::SignOut, Action::SignOut)
    });
    if Change::OnlyHere(true).fits(row) {
        actions.push((ChangeKind::KeepOnlyHere, Action::KeepOnlyHere));
    } else if Change::OnlyHere(false).fits(row) {
        actions.push((ChangeKind::ShareAgain, Action::ShareAgain));
    }
    actions.push((ChangeKind::Delete, Action::Delete));
    actions
}
