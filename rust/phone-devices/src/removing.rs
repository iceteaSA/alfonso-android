//! The local roster facts that accompany the shared lost-computer page.

mod roster;

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use fed_core::pairing::display_safe;
use remove_computer::{Card, Entry, KeyList, Listed, Page, Removal, Roster, Say};
use sentences::Language;

use crate::System;
use roster::is_device_id;

pub use roster::{AccountRoster, RosterDevice, RosterIdentity, RosterPlatform};

/// A row to draw in the shared Other connections card. It does not say what runs on the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtherConnection {
    /// The display-safe account name, if it has anything to read.
    pub name: Option<String>,
    /// The desktop platform reported by the registry.
    pub platform: System,
    /// Unix milliseconds of last contact with the service.
    pub last_seen_ms: i64,
    /// The short or full display mark for a repeated or missing name, never a lookup key.
    pub key_mark: Option<String>,
    /// An opaque row action. It is not a request, proof or authorization.
    pub handle: u64,
}

/// The shared page, with drawing facts for its Other connections card if present.
#[derive(Clone, PartialEq, Eq)]
pub struct RemovalPage {
    /// The shared words and controls in their draw order.
    pub page: Page,
    /// Rows for `Card::Others`, in roster order.
    pub others: Vec<OtherConnection>,
}

impl fmt::Debug for RemovalPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RemovalPage").finish_non_exhaustive()
    }
}

/// One caller-owned removal visit. Drop it on dismissal or account change; never persist it.
/// The caller still owns each shared `Removal`, verified challenge and receipt, and loss checks.
pub struct RemovalVisit {
    account_id: String,
    target: RosterDevice,
    // Keep the distinguishing mark the person saw, even when the roster changes under the question.
    target_mark: Option<String>,
    revision: u64,
    roster: Option<AccountRoster>,
    excluded: Vec<Entry>,
    shown: Option<Shown>,
}

struct Shown {
    result: Removal,
    language: Language,
    rows: Vec<OtherConnection>,
    targets: HashMap<u64, RosterIdentity>,
}

// Old UI events can arrive after dismissal. A handle is never issued again in this process,
// even when a new visit renders the same row for the same account.
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);

impl RemovalVisit {
    /// Captures the initial target from the verified reading, matching both keys and enrollment.
    pub fn new(roster: &AccountRoster, target: &RosterIdentity) -> Option<Self> {
        let target = roster.find(target)?;
        target.platform.desktop()?;
        Some(Self {
            account_id: roster.account_id.clone(),
            target: target.clone(),
            target_mark: None,
            revision: roster.revision,
            roster: Some(roster.clone()),
            excluded: Vec::new(),
            shown: None,
        })
    }

    /// The reviewed Rust-side target of the current removal, including its original account name.
    pub fn target(&self) -> &RosterDevice {
        &self.target
    }

    /// The target's display name, including any distinguishing mark. When empty, the shared
    /// pages supply their usual fallback.
    pub fn target_name(&self) -> String {
        match (shown_name(&self.target.name), self.target_mark.as_deref()) {
            (Some(name), Some(mark)) => format!("{name} · {mark}"),
            (None, Some(mark)) => mark.to_owned(),
            (name, None) => name.unwrap_or_default(),
        }
    }

    pub(crate) fn excluded_entries(&self) -> &[Entry] {
        &self.excluded
    }

    /// Call on reconnect. Keep confirmed removals, but wait for a fresh verified reading with a
    /// larger visit revision before showing or accepting row actions again.
    pub fn invalidate_roster(&mut self) {
        self.shown = None;
        self.roster = None;
    }

    /// Renders the active shared removal using the captured target's name and the caller's current
    /// language and loss facts. Pass the latest verified reading, or `None` when it is unavailable.
    pub fn page(
        &mut self,
        removal: &Removal,
        say: &Say<'_>,
        current: Option<&AccountRoster>,
    ) -> RemovalPage {
        // A caller's display facts cannot establish that these names came from this removal.
        self.page_with_checklist(removal, say, current, None)
    }

    pub(crate) fn page_with_checklist(
        &mut self,
        removal: &Removal,
        say: &Say<'_>,
        current: Option<&AccountRoster>,
        keys: Option<&KeyList>,
    ) -> RemovalPage {
        let name = self.target_name();
        let say = Say {
            name: &name,
            keys,
            ..*say
        };
        let mut page = removal.page(&say);
        let roster = self.use_roster(current);
        let receipt = self.receipt(removal);
        if let Some(receipt) = receipt {
            for entry in receipt {
                if !self.excluded.contains(entry) {
                    self.excluded.push(entry.clone());
                }
            }
        }
        match (receipt, roster) {
            (Some(_), Some(roster)) => {
                if self
                    .shown
                    .as_ref()
                    .is_none_or(|shown| &shown.result != removal || shown.language != say.language)
                {
                    self.shown =
                        Shown::new(say.language, removal, roster, &self.target, &self.excluded);
                }
            }
            _ => self.shown = None,
        }
        let others = self
            .shown
            .as_ref()
            .map_or_else(Vec::new, |shown| shown.rows.clone());
        if others.is_empty() {
            page.cards
                .retain(|card| !matches!(card, Card::Others { .. }));
        }
        RemovalPage { page, others }
    }

    /// Opens a fresh shared removal at its ordinary question. It accepts a handle only for the
    /// active result and exactly the verified roster reading used to draw it. A successful press
    /// discards all the old result's handles. The caller must pass the latest reading, not the one
    /// it used to draw, and continue through the shared question and all the usual loss checks.
    pub fn press(
        &mut self,
        handle: u64,
        removal: &Removal,
        current: Option<&AccountRoster>,
        now: i64,
    ) -> Option<(RosterDevice, Removal)> {
        let roster = self.use_roster(current)?;
        let shown = self.shown.as_ref()?;
        if removal != &shown.result {
            return None;
        }
        let target = roster.find(shown.targets.get(&handle)?)?.clone();
        let next = Removal::new(target.id(), now)?;
        self.target_mark = shown
            .rows
            .iter()
            .find(|row| row.handle == handle)?
            .key_mark
            .clone();
        self.shown = None;
        self.target = target.clone();
        Some((target, next))
    }

    fn use_roster<'a>(&mut self, current: Option<&'a AccountRoster>) -> Option<&'a AccountRoster> {
        let current =
            current.filter(|r| r.account_id == self.account_id && r.revision >= self.revision);
        let Some(current) = current else {
            self.shown = None;
            return None;
        };
        if current.revision > self.revision {
            self.revision = current.revision;
            self.roster = Some(current.clone());
            self.shown = None;
        } else if self.roster.as_ref() != Some(current) {
            // Two different readings at the same revision cannot both be current.
            self.invalidate_roster();
            return None;
        }
        Some(current)
    }

    fn receipt<'a>(&self, removal: &'a Removal) -> Option<&'a [Entry]> {
        let entries = removal.removed()?;
        let first = entries.first()?;
        if first.roster != Roster::Devices || first.id != self.target.id() {
            return None;
        }
        valid_device_entries(entries).then_some(entries)
    }
}

impl Shown {
    fn new(
        language: Language,
        removal: &Removal,
        roster: &AccountRoster,
        target: &RosterDevice,
        excluded: &[Entry],
    ) -> Option<Self> {
        let listed: Vec<_> = roster
            .devices
            .iter()
            .map(|row| Listed {
                id: row.id(),
                platform: row.platform.as_registry(),
                serves: row.serves,
            })
            .collect();
        let remaining: HashSet<_> = removal.others_left(&listed).into_iter().collect();
        let removed: HashSet<_> = removed_devices(excluded).collect();
        let eligible: Vec<_> = roster
            .devices
            .iter()
            .filter_map(|row| {
                if !remaining.contains(row.id()) || removed.contains(row.id()) {
                    return None;
                }
                Some((row, row.platform.desktop()?, shown_name(&row.name)))
            })
            .collect();

        // The name just shown on the result still counts, even if its row has already gone.
        let removed_name = shown_name(&target.name);
        let mut names = HashMap::new();
        for name in eligible
            .iter()
            .filter_map(|(_, _, name)| name.as_deref())
            .chain(removed_name.as_deref())
        {
            *names.entry(name).or_insert(0) += 1;
        }
        let marked = |name: Option<&str>| name.is_none_or(|name| names[name] > 1);
        let mut marks = HashMap::new();
        for (row, _, name) in &eligible {
            if marked(name.as_deref()) {
                *marks.entry(short(row.id())).or_insert(0) += 1;
            }
        }
        if marked(removed_name.as_deref()) {
            *marks.entry(short(target.id())).or_insert(0) += 1;
        }

        let mut rows = Vec::with_capacity(eligible.len());
        let mut targets = HashMap::with_capacity(eligible.len());
        for (row, platform, name) in &eligible {
            let key_mark = marked(name.as_deref()).then(|| {
                let short = short(row.id());
                if marks[short] > 1 { row.id() } else { short }.to_owned()
            });
            let handle = NEXT_HANDLE
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .ok()?;
            rows.push(OtherConnection {
                name: name.clone(),
                platform: *platform,
                last_seen_ms: row.last_seen_ms(),
                key_mark,
                handle,
            });
            targets.insert(handle, row.identity.clone());
        }
        Some(Self {
            result: removal.clone(),
            language,
            rows,
            targets,
        })
    }
}

fn short(id: &str) -> &str {
    // RosterIdentity has already checked that this is a canonical hex string.
    &id[..8]
}

fn removed_devices(entries: &[Entry]) -> impl Iterator<Item = &str> {
    entries
        .iter()
        .filter(|entry| entry.roster == Roster::Devices)
        .map(|entry| entry.id.as_str())
}

pub(crate) fn valid_device_entries(entries: &[Entry]) -> bool {
    let mut ids = HashSet::new();
    removed_devices(entries).all(|id| is_device_id(id) && ids.insert(id))
}

fn shown_name(name: &str) -> Option<String> {
    let safe = display_safe(name);
    let safe = safe.trim();
    (!safe.is_empty()).then(|| safe.to_owned())
}
