//! From what is held to what the page shows, at one moment. Nothing is read again here.

use std::{collections::BTreeSet, sync::Arc};

use phone_merge::{MemberComputer, Millis};
use phone_permissions::folded;

use crate::{
    home, limits,
    list::{Grant, Grants, List, Other, Secret},
    rows::{
        Card, CardKey, Elsewhere, ElsewhereKey, Holder, Kept, OnOther, Page, ProgramElsewhere, Row,
        RowKey, Sheet, Shown, SshKey, Used,
    },
    secrets::{self, Lane, Secrets},
};

impl Secrets {
    /// What the page shows now. `now` is the time of day, in Unix milliseconds.
    pub fn page(&self, now: Millis) -> Page {
        // One that has answered without knowing it is no help either, as long as nobody else knows.
        let is_unknown = matches!(self.kept, None | Some(Kept::NotFound));
        let is_silent = |lane: &&Lane| {
            lane.asking.is_none()
                && lane.computer.keeps_secrets != Some(false)
                && match lane.said {
                    None | Some(home::Said::NoAnswer) => true,
                    Some(home::Said::CantTell) => is_unknown,
                    Some(_) => false,
                }
        };
        let lane = self.vault.as_ref().and_then(|vault| self.lane(vault));
        let list = self.held.as_ref().zip(lane);
        let list = list.map(|(held, lane)| self.shown(&held.list, held.checked_at, lane, now));
        let row_ends = list.iter().flat_map(|list| {
            let cards = list.cards.iter().flat_map(|card| {
                let others = card.others.iter().flat_map(|one| &one.rows);
                card.here.iter().chain(others)
            });
            let others = list.elsewhere.iter().flat_map(|one| &one.others);
            let keys = list.ssh_keys.iter().flat_map(|key| &key.rows);
            (cards.chain(keys)).chain(others.flat_map(|one| &one.rows))
        });
        let ends = row_ends
            .filter_map(|row| row.ends_at)
            .filter(|at| *at > now);
        Page {
            kept: self.kept.clone().unwrap_or(Kept::NotFound),
            asking: (self.lanes.iter().filter(|lane| lane.asking.is_some()))
                .map(|lane| lane.at.clone())
                .collect(),
            silent: (self.lanes.iter().filter(is_silent))
                .map(|lane| lane.at.clone())
                .collect(),
            no_changes: lane.and_then(|lane| lane.no_changes),
            is_reading: self.is_reading(),
            trouble: self.trouble.clone(),
            can_add: self.changeable().is_some(),
            said: self.said.clone(),
            changes_at: ends.chain(self.removals_change_at(now)).min(),
            list,
        }
    }

    /// The sheet over the page. `None` if there's none, or while the vault hasn't said yet what it would delete.
    pub fn sheet(&self) -> Option<Sheet> {
        let open = self.sheet.as_ref()?;
        Some(match &open.what {
            secrets::Sheet::Revoke(sheet) => Sheet::Revoke(self.revoke_question(open, sheet)),
            secrets::Sheet::RevokeReported(sheet) => {
                Sheet::RevokeReported(Box::new(sheet.question(open.id)))
            }
            secrets::Sheet::Keep(sheet) => Sheet::Keep(self.keep_question(open, sheet)),
            secrets::Sheet::Delete(sheet) => {
                Sheet::Delete(self.delete_question(open.id, open, sheet)?)
            }
            secrets::Sheet::Add(form, why) => {
                Sheet::Add(Box::new(self.form_page(open, form, why.as_ref())?))
            }
            secrets::Sheet::Edit(sheet) => Sheet::Edit(Box::new(self.edit_page(open, sheet)?)),
            secrets::Sheet::Service(service) => {
                Sheet::Service(Box::new(self.service_page(open, service)?))
            }
        })
    }

    /// The person searches. Every word has to be there: in the name of a secret, in an address of it, or in the id of an
    /// automation that may use it. A Fonso's name isn't looked for, because then a secret that it may *not* use would be missing. In a
    /// report it is, and so is the name of the computer that reports: there each row is a permission, and not a secret.
    pub fn search(&mut self, text: &str) {
        let text: String = text.chars().take(limits::SEARCH).collect();
        self.search = (text.split_whitespace().take(limits::WORDS))
            .map(folded)
            .collect();
    }

    pub(crate) fn fits(&self, texts: &[&str]) -> bool {
        if self.search.is_empty() {
            return true;
        }
        let all: Vec<String> = texts.iter().map(|text| folded(text)).collect();
        (self.search.iter()).all(|word| all.iter().any(|text| text.contains(word.as_str())))
    }

    fn shown(&self, list: &List, checked_at: Millis, lane: &Lane, now: Millis) -> Shown {
        let own = &lane.computer.vault;
        let rows = |grants: &Grants, on: &Arc<str>| self.rows(grants, on, lane, now);
        let beside = || {
            self.others_with_lists()
                .map(|(lane, held)| (lane, &held.list))
        };
        let mut cards: Vec<Card> = (std::iter::once((lane, list)).chain(beside()))
            .flat_map(|(lane, list)| list.secrets.iter().map(move |secret| (lane, list, secret)))
            .filter(|(_, _, secret)| self.fits(&searched(secret)))
            .map(|(lane, list, secret)| self.card(list, secret, lane, now))
            .collect();
        // Of two with one name that of the page's own vault comes first.
        cards.sort_by_cached_key(|card| (folded(&card.key.name), card.key.name.clone()));
        let ssh_keys = (list.ssh_keys.iter())
            .filter(|key| self.fits(&[&key.id, &key.fingerprint]))
            .map(|key| SshKey {
                id: key.id.clone(),
                fingerprint: key.fingerprint.clone(),
                rows: rows(&key.grants, own),
                unreadable: key.grants.unreadable,
            })
            .collect();
        // A signed permission can be for an earlier key that had a local password's name.
        let links_permissions = |secret: &Secret| &*secret.kind != "local_program";
        let is_here = |name: &str| list.secret(name).is_some_and(links_permissions);
        // It has a card of its own, with more on it.
        let has_a_card = |name: &str| {
            let mut its = list.others.iter().filter(|other| *other.name == *name);
            let (first, more) = (its.next(), its.next());
            first.is_some_and(|only| {
                more.is_none()
                    && beside().any(|(lane, list)| {
                        lane.computer.vault == only.computer
                            && list.secret(name).is_some_and(links_permissions)
                    })
            })
        };
        let mut names: Vec<&Arc<str>> = (list.others.iter())
            .map(|other| &other.name)
            .filter(|name| !is_here(name) && !has_a_card(name) && self.fits(&[name]))
            .collect();
        names.sort_by_cached_key(|name| (folded(name), (*name).clone()));
        names.dedup();
        let mut programs: Vec<_> = self.reports().collect();
        let has_programs_elsewhere = !programs.is_empty();
        programs.retain(|(_, one)| self.fits(&[&one.name]));
        programs.sort_by_cached_key(|(_, one)| (folded(&one.name), &*one.name, &*one.computer));
        let programs_elsewhere = programs
            .into_iter()
            .map(|(source, one)| {
                let delete = one.versions.as_ref().map(|items| ElsewhereKey {
                    vault: source.computer.key.clone(),
                    computer: one.computer.clone(),
                    name: one.name.clone(),
                    items: items.clone(),
                });
                ProgramElsewhere {
                    computer: self.program_computer(&one.computer),
                    name: one.name.clone(),
                    targets: one.targets.clone(),
                    delete: delete.filter(|key| self.offers_visible_elsewhere(key)),
                }
            })
            .collect();
        Shown {
            checked_at,
            is_catching_up: list.is_catching_up,
            cards,
            ssh_keys,
            programs_elsewhere,
            reported: self.reported(),
            elsewhere: (names.into_iter())
                .map(|name| Elsewhere {
                    name: name.clone(),
                    others: self.others(list, name, lane, now),
                })
                .collect(),
            unreadable: beside().map(|(_, list)| list.unreadable).sum::<u32>()
                + list.unreadable
                + list.unreadable_reports,
            is_empty: beside().all(|(_, list)| list.secrets.is_empty() && list.unreadable == 0)
                && list.secrets.is_empty()
                && list.ssh_keys.is_empty()
                && list.others.is_empty()
                && !has_programs_elsewhere
                && list.reports.is_empty()
                && list.unreadable + list.unreadable_reports == 0,
            shown_grants_incomplete: list.shown_grants_incomplete,
        }
    }

    pub(crate) fn reports(&self) -> impl Iterator<Item = (&Lane, &crate::list::OtherProgram)> {
        let primary = self.vault.as_ref().and_then(|vault| self.list_of(vault));
        let sources = || {
            primary.into_iter().chain(
                self.others_with_lists()
                    .map(|(lane, held)| (lane, &held.list)),
            )
        };
        // An empty own list is as conclusive as one that still contains the password.
        let read: BTreeSet<&str> = sources().map(|(lane, _)| &*lane.computer.vault).collect();
        let mut seen = BTreeSet::new();
        sources()
            .flat_map(|(lane, list)| list.programs_elsewhere.iter().map(move |one| (lane, one)))
            .filter(move |(_, one)| {
                !read.contains(&*one.computer) && seen.insert((&*one.computer, &*one.name))
            })
    }

    pub(crate) fn program_computer(&self, id: &Arc<str>) -> MemberComputer {
        let pairing = self.of_vault(id).map(|at| (at.key, at.name));
        MemberComputer::resolve(id.clone(), pairing, &self.account_members)
    }

    fn card(&self, list: &List, secret: &Secret, lane: &Lane, now: Millis) -> Card {
        let own = &lane.computer.vault;
        let is_beside = self.vault.as_ref() != Some(&lane.computer.key);
        let key = CardKey {
            name: secret.name.clone(),
            incarnation: secret.incarnation.clone(),
            vault: lane.computer.key.clone(),
        };
        Card {
            kind: secret.secret_kind(),
            used: secret.used.clone(),
            broken: secret.broken.clone(),
            only_on: secret.only_here.then(|| lane.at.clone()),
            is_silent: is_beside && !self.is_there(lane),
            is_catching_up: list.is_catching_up,
            waiting: secret.waiting.iter().map(|id| self.of_vault(id)).collect(),
            here: self.rows(&secret.grants, own, lane, now),
            others: if &*secret.kind == "local_program" {
                Vec::new()
            } else {
                self.others(list, &secret.name, lane, now)
            },
            unreadable: secret.grants.unreadable,
            on_the_way: secret.told.on_the_way.clone(),
            edit: self.edit_button(lane, secret, &key),
            keeping: self.keeping(lane, secret),
            delete: self.delete_offer(&key),
            key,
        }
    }

    fn others(&self, list: &List, name: &str, lane: &Lane, now: Millis) -> Vec<OnOther> {
        let its = list.others.iter().filter(|other| *other.name == *name);
        its.map(|other: &Other| OnOther {
            computer: self.of_vault(&other.computer),
            may_differ: other.may_differ,
            rows: self.rows(&other.grants, &other.computer, lane, now),
            unreadable: other.grants.unreadable,
        })
        .collect()
    }

    /// `lane` is the computer from whose list they come.
    fn rows(&self, grants: &Grants, on: &Arc<str>, lane: &Lane, now: Millis) -> Vec<Row> {
        let row = |grant: &Grant| Row {
            key: RowKey {
                id: grant.id.clone(),
                digest: grant.digest.clone(),
                on: on.clone(),
                vault: lane.computer.key.clone(),
            },
            holder: grant.holder.clone(),
            lasts: grant.lasts.clone(),
            ends_at: grant.ends_at,
            has_ended: grant.ends_at.is_some_and(|at| at <= now),
            used_at: grant.used_at,
            methods: grant.methods.clone(),
            covers: grant.covers.clone(),
            sign_in: grant.sign_in,
            program: grant.program.clone(),
            state: self.state(grant, on, now),
            can_revoke: self.can_revoke(grant, on, &lane.computer.key, now),
        };
        grants.rows.iter().map(row).collect()
    }
}

/// Everything on a card that a search looks through.
fn searched(secret: &Secret) -> Vec<&str> {
    let mut all: Vec<&str> = vec![&secret.name];
    match &secret.used {
        Used::Key { to, .. } => {
            for one in to {
                all.push(&one.address);
                all.extend(one.path.as_deref());
            }
        }
        Used::Login(sites) => all.extend(sites.iter().map(|site| &**site)),
        Used::Sudo(users) => all.extend(users.iter().map(|user| &**user)),
        Used::Unreadable => {}
    }
    all.extend(
        secret
            .grants
            .rows
            .iter()
            .filter_map(|row| match &row.holder {
                Holder::Automation { id, .. } => Some(&**id),
                _ => None,
            }),
    );
    all
}
