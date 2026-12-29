//! From what is held to what the screen shows, in the app's current language.

use std::sync::Arc;

use phone_causes::filed::{self, RowWords};
use phone_merge::{FonsoId, Millis};

use crate::{
    held::{HeldKept, Holder, Kind, Removal, Stop, Told},
    join::{Copy, Group, HolderGroup, name_is_unclear, place_of},
    limits,
    list::Standing,
    mail::MailScope,
    permissions::{Ids, Lane, Permissions, Trouble},
    rows::{
        AllowedOn, AllowedState, ComputerName, Effect, Elsewhere, Ends, EndsWith, Found, HolderKey,
        HolderPage, HolderRow, Kept, Mail, MailRule, NotHere, Note, OtherRow, Page, PermissionText,
        Place, PlaceState, RemovalOn, Row, Seen, StoppedBy, WentBackNotice, WhichComputer,
    },
    tap::TapState,
    words::folded,
};

/// How many characters of a computer's id stand for its name.
const SHORT: usize = 8;

impl Permissions {
    /// The first level of the page.
    pub fn page(&self) -> Page {
        let is_complete = |lane: &Lane| {
            let modules = lane.modules.as_deref().unwrap_or_default();
            lane.is_read && lane.trouble.is_none() && modules.iter().all(|one| one.is_complete())
        };
        Page {
            holders: self
                .holders
                .iter()
                .map(|holder| holder.row.clone())
                .collect(),
            nothing: self.holders.is_empty()
                && !self.lanes.is_empty()
                && self.lanes.iter().all(is_complete),
            checked_at: self.checked_at(),
            notes: self.notes(),
            said: self.said.clone(),
            went_back: self
                .lanes
                .iter()
                .filter_map(|lane| {
                    let notice = lane.visible_went_back()?;
                    Some(WentBackNotice {
                        computer: lane.name.clone(),
                        to_ms: notice.to_ms,
                        noticed_at_ms: notice.noticed_at_ms,
                        can_dismiss: lane.can_dismiss_went_back,
                    })
                })
                .collect(),
        }
    }

    /// The second level: what one holder may do. `now` is the time of day, in Unix milliseconds. It's there for each holder,
    /// also for one that has nothing.
    pub fn holder(&self, key: &HolderKey, now: Millis) -> HolderPage {
        let holder = self.holders.iter().find(|holder| holder.row.key == *key);
        let groups = holder.map(|holder| &holder.groups[..]).unwrap_or_default();
        let ends = groups
            .iter()
            .filter_map(|group| group.first().text.expires_at);
        HolderPage {
            confirm_all: self.confirm_all(groups),
            holder: holder.map_or_else(|| self.without_any(key), |holder| holder.row.clone()),
            rows: self.rows(key, groups.iter(), now),
            checked_at: self.checked_at(),
            notes: self.notes(),
            said: self.said.clone(),
            changes_at: ends.filter(|at| *at > now).min(),
        }
    }

    /// Looks through everything. A permission is found if each word of the text stands somewhere on its row, in the names of
    /// its computers and its module, or in the name of its holder. Capitals and accents don't matter. A text without words
    /// finds nothing.
    pub fn search(&self, text: &str, now: Millis) -> Vec<Found> {
        let text: String = text.chars().take(limits::SEARCH).collect();
        let text = folded(&text);
        let words: Vec<&str> = text.split_whitespace().take(limits::WORDS).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let computers: Vec<String> = (self.lanes.iter())
            .map(|lane| folded(&lane.computer.name))
            .collect();
        let find = |holder: &HolderGroup| {
            let left: Vec<&str> = (words.iter().copied())
                .filter(|word| !holder.search.contains(word))
                .collect();
            let is_found = |group: &&Group| {
                self.work.count(|work| work.searched += 1);
                if group.copies.iter().any(|copy| copy.row.phrases.is_some()) {
                    let shown = self.localized_search(group);
                    return left.iter().all(|word| {
                        shown.contains(word)
                            || group.copies.iter().any(|copy| {
                                computers[copy.lane].contains(word)
                                    || copy.module_search.contains(word)
                            })
                    });
                }
                left.iter().all(|word| {
                    group.first().search.contains(word)
                        || (group.copies.iter()).any(|copy| {
                            computers[copy.lane].contains(word)
                                || copy.module_search.contains(word)
                                // All else that a search looks through is the same on each computer.
                                || (copy.row.line.is_some() || copy.row.problem.is_some())
                                    && copy.row.search.contains(word)
                        })
                })
            };
            let found = holder.groups.iter().filter(is_found);
            let rows = self.rows(&holder.row.key, found, now);
            (!rows.is_empty()).then(|| Found {
                holder: holder.row.clone(),
                rows,
            })
        };
        self.holders.iter().filter_map(find).collect()
    }

    fn without_any(&self, key: &HolderKey) -> HolderRow {
        let name = match key {
            HolderKey::Fonso(id) | HolderKey::FonsoAndWorkers(id) => {
                self.fonso(id).map(|fonso| fonso.name.clone())
            }
            _ => None,
        };
        HolderRow {
            needs_id: name_is_unclear(key, name.as_deref(), &place_of(&self.fonsos)),
            key: key.clone(),
            name,
            count: 0,
        }
    }

    fn fonso(&self, id: &FonsoId) -> Option<&crate::Fonso> {
        self.fonsos.iter().find(|fonso| fonso.id == *id)
    }

    /// The oldest moment of those that answer. The others have a note with their own.
    fn checked_at(&self) -> Option<Millis> {
        let answering = self.lanes.iter().filter(|lane| lane.trouble.is_none());
        answering.filter_map(|lane| lane.checked_at).min()
    }

    fn notes(&self) -> Arc<[Note]> {
        let mut notes = Vec::new();
        for lane in &self.lanes {
            let computer = || lane.name.clone();
            let modules = lane.modules.as_deref().unwrap_or_default();
            // The moment is only worth something beside rows.
            let has_rows =
                (modules.iter()).any(|one| !one.rows.is_empty() || !one.carried.is_empty());
            let since = lane.checked_at.filter(|_| has_rows);
            match lane.trouble {
                Some(Trouble::NotAllowed) => notes.push(Note::NotAllowed {
                    computer: computer(),
                }),
                Some(Trouble::NoAnswer) => notes.push(Note::Silent {
                    computer: computer(),
                    since,
                }),
                None if !lane.is_read => notes.push(Note::NotYetRead {
                    computer: computer(),
                    since,
                }),
                None => {}
            }
            for held in modules {
                let module = lane.module_name(&held.id);
                match held.standing {
                    Standing::Listed => {}
                    Standing::Remembered { read_at } => notes.push(Note::ModuleOff {
                        computer: computer(),
                        module: module.clone(),
                        read_at,
                    }),
                    Standing::Unread | Standing::Unnamed => notes.push(Note::ModuleUnread {
                        computer: computer(),
                        module: module.clone(),
                    }),
                }
                if held.not_kept > 0 {
                    notes.push(Note::NotKept {
                        computer: computer(),
                        module: module.clone(),
                        count: held.not_kept,
                    });
                }
                if held.incomplete {
                    notes.push(Note::ModuleIncomplete {
                        computer: computer(),
                        module: module.clone(),
                    });
                }
                if held.unreadable > 0 {
                    notes.push(Note::RowsUnreadable {
                        computer: computer(),
                        module,
                        count: held.unreadable,
                    });
                }
            }
        }
        notes.into()
    }

    fn rows<'a>(
        &self,
        holder: &HolderKey,
        groups: impl Iterator<Item = &'a Group>,
        now: Millis,
    ) -> Vec<Row> {
        let fonso_is_on = match holder {
            HolderKey::Fonso(id) | HolderKey::FonsoAndWorkers(id) => (self.fonso(id))
                .and_then(|fonso| fonso.on.as_ref())
                .and_then(|on| self.lane(on)),
            _ => None,
        };
        let row = |group| self.row(holder, group, fonso_is_on, now);
        groups.map(row).collect()
    }

    fn row(&self, holder: &HolderKey, group: &Group, on: Option<&Lane>, now: Millis) -> Row {
        self.work.count(|work| work.made += 1);
        let text = &group.first().text;
        let places: Vec<Place> = group.copies.iter().map(|copy| self.place(copy)).collect();
        let elsewhere = self.elsewhere(group);
        let is_over = |place: &Place| {
            matches!(
                place.state,
                PlaceState::Revoked { .. } | PlaceState::Kept(Kept::Here | Kept::Everywhere { .. })
            )
        };
        Row {
            key: group.key.clone(),
            holder: holder.clone(),
            held_by: text.held_by.clone(),
            through_worker: matches!(text.holder, Holder::Worker(_)),
            subject: text.subject.clone(),
            sentence: text.sentence.clone(),
            line: line(group).cloned(),
            read: self.read_group(group),
            module: group.copies[0].module.clone(),
            broad: text.broad,
            effect: text.effect,
            everywhere: (group.first().shared.as_ref()).is_some_and(|shared| shared.everywhere),
            counts: self.counts(group),
            methods: text.methods.clone(),
            mail: self.mail(group, Ids::OfTheList),
            ends: Ends {
                at: text.expires_at,
                over: text.expires_at.is_some_and(|at| at <= now),
                with: match text.holder {
                    Holder::Worker(_) if text.ends_with_holder => Some(EndsWith::Worker),
                    _ if text.ends_with_holder => Some(EndsWith::Itself),
                    // Every permission of an automation ends with its installed version, and the row doesn't repeat it.
                    Holder::Flow if text.expires_at.is_none() => Some(EndsWith::FlowVersion),
                    _ => None,
                },
            },
            fonso_is_on: on.and_then(|on| self.left_behind(group, on)),
            revoked: elsewhere.is_empty() && !has_more(group) && places.iter().all(is_over),
            places,
            elsewhere,
            offer: self.offer(group),
        }
    }

    fn read_copy(&self, copy: &Copy) -> Option<RowWords> {
        let computer = &self.lanes[copy.lane].computer;
        filed::row(
            copy.row.phrases.as_deref()?,
            &copy.module.id,
            &computer.name,
            computer.key.as_str(),
            self.language,
        )
    }

    fn read_group(&self, group: &Group) -> Option<PermissionText> {
        let first = &group.copies[0];
        let words = self.read_copy(first);
        let has_line = group.copies.iter().find(|copy| copy.row.line.is_some());
        let read_line = |words: &RowWords| words.forbids().and_then(filed::paragraphs);
        let line = match has_line {
            Some(copy) if std::ptr::eq(copy, first) => words.as_ref().and_then(read_line),
            Some(copy) => self.read_copy(copy).as_ref().and_then(read_line),
            None => None,
        };
        if words.is_none() && line.is_none() {
            return None;
        }
        Some(PermissionText {
            subject: words
                .as_ref()
                .and_then(|words| filed::paragraphs(words.subject()?)),
            scope: words
                .as_ref()
                .and_then(|words| filed::paragraphs(words.scope()?)),
            removal_note: words
                .as_ref()
                .and_then(|words| filed::paragraphs(words.removal_note()?)),
            line,
        })
    }

    fn localized_search(&self, group: &Group) -> String {
        let first = group.first();
        let text = &first.text;
        let read = self.read_group(group).unwrap_or_default();
        let mut shown = String::new();
        let mut add = |read: Option<&filed::Paragraphs>, written: Option<&crate::TheirWords>| {
            shown.push('\n');
            if let Some(read) = read {
                shown.push_str(&folded(&filed::plain(read)));
            } else if let Some(written) = written {
                shown.push_str(&folded(written.as_str()));
            }
        };
        add(read.subject.as_ref(), Some(&text.subject));
        if let Some(line) = line(group) {
            add(read.line.as_ref(), Some(line));
        } else if !matches!(text.kind, Kind::Mail(Some(_))) {
            add(read.scope.as_ref(), text.sentence.as_ref());
        }
        add(None, text.held_by.as_ref());
        for copy in &group.copies {
            if let Some(problem) = copy.problem() {
                let replacement = self
                    .read_copy(copy)
                    .and_then(|words| filed::paragraphs(words.problem()?));
                add(replacement.as_ref(), Some(problem));
            }
        }
        first.add_search_names(&mut shown);
        shown
    }

    /// Whether it may count anywhere. What is known only from others, or not at all, may count.
    pub(crate) fn counts(&self, group: &Group) -> bool {
        !group.counts_nowhere() || has_more(group) || !self.elsewhere(group).is_empty()
    }

    fn stopped_by(&self, copy: &Copy) -> Option<StoppedBy> {
        let Stop::By(id) = copy.stop()? else {
            return Some(StoppedBy::Another);
        };
        let key = (copy.lane, copy.module.id.clone(), id.clone());
        let Some((holder, group)) = self.stoppers.get(&key) else {
            return Some(StoppedBy::Another);
        };
        let holder = &self.holders[*holder];
        let refusal = self.other_row(&holder.row.key, &holder.groups[*group], Ids::OfTheList);
        Some(StoppedBy::Refusal(refusal))
    }

    /// A row as another one or a question speaks about it.
    pub(crate) fn other_row(&self, holder: &HolderKey, group: &Group, ids: Ids) -> OtherRow {
        let text = &group.first().text;
        OtherRow {
            row: group.key.clone(),
            holder: holder.clone(),
            words: (line(group).or(text.sentence.as_ref()))
                .unwrap_or(&text.subject)
                .clone(),
            mail: self.mail(group, ids),
        }
    }

    /// The computer that the Fonso is on, if this permission was left behind on another one. What counts on several
    /// computers isn't left behind anywhere.
    fn left_behind(&self, group: &Group, on: &Lane) -> Option<Arc<ComputerName>> {
        let [only] = &group.copies[..] else {
            return None;
        };
        let was_on = &self.lanes[only.lane].computer.key;
        let is_shared = only.row.shared.is_some() || only.row.needs_a_lift;
        let is_left = !is_shared && *was_on != on.computer.key;
        is_left.then(|| on.name.clone())
    }

    /// The words about a rule for mail. By the pairing alone, the computer that the mail goes out from is left out only when it's certain that
    /// it's the one that sent the row. Otherwise it stands there with its id, so that no computer can hide it by claiming to be it.
    pub(crate) fn mail(&self, group: &Group, ids: Ids) -> Option<Mail> {
        let first = group.first();
        let own = self.lanes[group.copies[0].lane].machine_by(ids);
        let names_the_sender = |computer: &Arc<str>| match own {
            Some(own) => own != computer || self.is_shared(own, ids),
            None => ids == Ids::OfThePairing,
        };
        match &first.text.kind {
            Kind::Mail(Some(MailScope {
                account,
                from,
                to,
                connection,
                computer,
            })) => Some(Mail::Rule(MailRule {
                account: account.clone(),
                from: if from.len() > 1 {
                    from.clone()
                } else {
                    Arc::default()
                },
                to: to.clone(),
                connection: connection.clone(),
                sent_from: names_the_sender(computer).then(|| self.which(computer, None, ids)),
                reads_like_another: group.reads_like_another,
            })),
            Kind::Mail(None) => Some(Mail::Unreadable {
                id: first.id.clone(),
            }),
            Kind::Ordinary | Kind::ServiceRule => None,
        }
    }

    fn place(&self, copy: &Copy) -> Place {
        let lane = &self.lanes[copy.lane];
        let standing = lane.module(&copy.module.id).map(|module| module.standing);
        let seen = match (copy.carried, standing) {
            (Some(seen_at), _) => Seen::NotSince(seen_at),
            (None, Some(Standing::Remembered { read_at })) => Seen::NotSince(read_at),
            _ if lane.trouble.is_some() => Seen::NotSince(lane.checked_at),
            _ => Seen::WithTheList,
        };
        let row = &copy.row;
        let tap = self.tap(copy);
        let state = match (tap.map(|tap| &tap.state), &row.kept, row.pending) {
            (Some(TapState::Sending), ..) => PlaceState::Revoking {
                // What was sent decides, and not what stands there meanwhile.
                asks_the_person: tap
                    .is_some_and(|tap| tap.target.row.text.effect != Effect::Allowed),
            },
            (_, Some(kept), _) => PlaceState::Kept(self.kept(kept, copy)),
            (Some(TapState::Revoked { stopping }), ..) => PlaceState::Revoked {
                stopping: *stopping,
            },
            (Some(TapState::Pending { message }), _, kept) => PlaceState::Pending {
                since: kept.and_then(|kept| kept.since),
                message: message.clone(),
            },
            (_, _, Some(kept)) => PlaceState::Pending {
                since: kept.since,
                message: None,
            },
            (Some(TapState::NotKnown), ..) => PlaceState::NotKnown,
            (Some(TapState::NotReached), ..) => PlaceState::NotReached,
            (Some(TapState::NotRevoked(why)), ..) => PlaceState::NotRevoked(why.clone()),
            (None, ..) => match self.given(copy) {
                Some(given) => PlaceState::Signed {
                    change: given.change(),
                    state: given.state,
                },
                None => PlaceState::Allowed,
            },
        };
        Place {
            computer: lane.name.clone(),
            seen,
            state,
            stopped_by: self.stopped_by(copy),
            waiting: copy.waiting(),
            can_confirm: self.can_confirm(copy),
            problem: copy.problem().cloned(),
            read_problem: copy
                .problem()
                .and_then(|_| self.read_copy(copy))
                .and_then(|words| filed::paragraphs(words.problem()?)),
        }
    }

    fn kept(&self, kept: &HeldKept, copy: &Copy) -> Kept {
        let removals = |all: &[Removal]| {
            (all.iter())
                .map(|one| RemovalOn {
                    computer: self.which(&one.machine, one.name.as_ref(), Ids::OfTheList),
                    state: one.state,
                })
                .collect()
        };
        match kept {
            HeldKept::Here => Kept::Here,
            HeldKept::Removing(on) => Kept::Removing { on: removals(on) },
            HeldKept::Everywhere(on) => Kept::Everywhere { on: removals(on) },
            HeldKept::Failed { .. } => {
                let told = copy
                    .row
                    .shared
                    .iter()
                    .flat_map(|shared| shared.computers.iter());
                let on = told.map(|one| AllowedOn {
                    computer: self.which(&one.machine, one.name.as_ref(), Ids::OfTheList),
                    state: match self.own_word(copy, &one.machine) {
                        OwnWord::HasIt => AllowedState::Active,
                        OwnWord::HasItNot => AllowedState::Removed,
                        OwnWord::NotRead | OwnWord::NotPaired => one.state,
                    },
                });
                Kept::Failed { on: on.collect() }
            }
            HeldKept::Unreadable => Kept::Unreadable,
        }
    }

    /// The paired computer with this id, if there's exactly one. Of two that claim it, one may have taken it from the other.
    fn lane_of(&self, machine: &str, ids: Ids) -> Option<&Lane> {
        let mut lanes = self.lanes_with(machine, ids);
        lanes.next().filter(|_| lanes.next().is_none())
    }

    /// Whether two paired computers have this id. Then it names neither of them.
    fn is_shared(&self, machine: &str, ids: Ids) -> bool {
        self.lanes_with(machine, ids).count() > 1
    }

    fn lanes_with(&self, machine: &str, ids: Ids) -> impl Iterator<Item = &Lane> {
        let lanes = self.lanes.iter();
        lanes.filter(move |lane| lane.machine_by(ids).is_some_and(|its| **its == *machine))
    }

    fn which(&self, machine: &Arc<str>, name: Option<&Arc<str>>, ids: Ids) -> WhichComputer {
        // Nor does a name help that some computer has written beside it: it can be that of the wrong one.
        let name = name.filter(|_| !self.is_shared(machine, ids));
        WhichComputer {
            paired: self.lane_of(machine, ids).map(|lane| lane.name.clone()),
            name: name.cloned(),
            short_id: machine.chars().take(SHORT).collect::<String>().into(),
        }
    }

    /// What a computer itself says about a permission that another one speaks about. It counts more than the other's word.
    fn own_word(&self, copy: &Copy, machine: &str) -> OwnWord {
        let Some(lane) = self.lane_of(machine, Ids::OfTheList) else {
            return OwnWord::NotPaired;
        };
        if (copy.row.grant()).is_some_and(|grant| lane.grants.contains(grant)) {
            return OwnWord::HasIt;
        }
        // An answer that doesn't name the module at all proves nothing.
        let module = lane.module(&copy.module.id);
        let is_proof = module.is_some_and(|module| module.is_proof());
        if lane.trouble.is_none() && lane.is_read && is_proof {
            OwnWord::HasItNot
        } else {
            OwnWord::NotRead
        }
    }

    /// Where else a permission counts, as far as its computers know: what they say about computers that aren't on the row
    /// themselves.
    pub(crate) fn elsewhere(&self, group: &Group) -> Vec<Elsewhere> {
        let mut known: Vec<&Told> = Vec::new();
        for copy in &group.copies {
            // These have their own list of computers, with how far the removal is on each.
            if matches!(
                copy.row.kept,
                Some(HeldKept::Removing(_) | HeldKept::Everywhere(_) | HeldKept::Failed { .. })
            ) {
                return Vec::new();
            }
            for told in copy
                .row
                .shared
                .iter()
                .flat_map(|shared| shared.computers.iter())
            {
                match known.iter_mut().find(|other| other.machine == told.machine) {
                    // The newer answer of that computer counts. Of two that are equally old it's the one that says more.
                    Some(other) => {
                        let is_newer = told.revision > other.revision
                            || told.revision == other.revision
                                && other.state.is_over()
                                && !told.state.is_over();
                        if is_newer {
                            *other = told;
                        }
                    }
                    None => known.push(told),
                }
            }
        }
        let is_every_id_known = self.lanes.iter().all(|lane| lane.machine.is_some());
        let copy = &group.copies[0];
        let missing = self.not_there_yet(copy, &known);
        (known.into_iter())
            .filter(|told| !told.itself && !told.state.is_over())
            .filter_map(|told| {
                let why = match self.own_word(copy, &told.machine) {
                    OwnWord::HasIt | OwnWord::HasItNot => return None,
                    OwnWord::NotRead => NotHere::NotRead,
                    OwnWord::NotPaired
                        if is_every_id_known && !self.is_shared(&told.machine, Ids::OfTheList) =>
                    {
                        NotHere::NotPaired
                    }
                    OwnWord::NotPaired => NotHere::NotKnown,
                };
                Some(Elsewhere {
                    computer: self.which(&told.machine, told.name.as_ref(), Ids::OfTheList),
                    state: told.state,
                    why,
                })
            })
            .chain(missing)
            .collect()
    }

    /// The paired computers for which a refusal is, and whose own complete lists don't have it. One without the module has
    /// nothing that could be forbidden there.
    fn not_there_yet(&self, copy: &Copy, known: &[&Told]) -> Vec<Elsewhere> {
        let shared = copy.row.shared.as_ref();
        let Some(shared) = shared.filter(|shared| shared.grant.refuses) else {
            return Vec::new();
        };
        let missing = self.lanes.iter().filter_map(|lane| {
            let is_missing = lane.is_read
                && lane.trouble.is_none()
                && !lane.grants.contains(&shared.grant)
                && lane.module(&copy.module.id)?.is_proof();
            if !is_missing {
                return None;
            }
            let machine = lane.machine.as_ref();
            let told = known.iter().find(|told| Some(&told.machine) == machine);
            let state = match told.map(|told| told.state) {
                // Its own list knows better.
                Some(AllowedState::Active) => AllowedState::NotConfirmed,
                Some(state) if state.is_over() => return None,
                Some(state) => state,
                None if shared.everywhere => AllowedState::NotConfirmed,
                None => return None,
            };
            let id = machine.map_or(lane.computer.key.as_str(), |machine| machine);
            Some(Elsewhere {
                computer: WhichComputer {
                    paired: Some(lane.name.clone()),
                    name: told.and_then(|told| told.name.clone()),
                    short_id: id.chars().take(SHORT).collect::<String>().into(),
                },
                state,
                why: NotHere::NotThereYet,
            })
        });
        missing.collect()
    }
}

/// Whether there are more computers with it than can be read.
fn has_more(group: &Group) -> bool {
    let mut shared = group
        .copies
        .iter()
        .filter_map(|copy| copy.row.shared.as_ref());
    shared.any(|shared| shared.more)
}

enum OwnWord {
    HasIt,
    HasItNot,
    NotRead,
    NotPaired,
}

/// The whole sentence about a refusal, from the first computer that says it.
fn line(group: &Group) -> Option<&crate::rows::TheirWords> {
    group.copies.iter().find_map(|copy| copy.row.line.as_ref())
}
