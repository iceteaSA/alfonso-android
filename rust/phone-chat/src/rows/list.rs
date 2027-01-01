//! The rows of a page in their order, what the screen has of them, and what it still needs.
//!
//! Only the last state counts. However much happens before the screen takes a batch, the batch leads from what the screen
//! has to what is there now. Nothing here walks over the whole page: every row has a number that says where it stands,
//! and whatever is asked is found through sorted sets of these numbers.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use alfonso_chat::clock::Zone;
use alfonso_chat::list::shared::{Held, State};
use alfonso_chat::rows::steps::{Change as SharedChange, Parts, Row as SharedRow};
use phone_display::Row as Drawn;

use super::made::{self, Beside, Fetched, Long};
use super::text::{self, TOO_SMALL};
use super::unclosed::set_words;
use super::whole::{AllOf, RowCopy};
use super::{
    Change, FIRST, Flow, Fonsos, Fresh, Key, Line, MOST, NamedIn, Names, OwnRow, PAUSE, Since,
    Sources, Unclosed, Work,
};
use super::{account_wait, line::Deletes};
use crate::events::{Millis, Now, Repository};

/// Where a row stands. Between two neighbors there is room for others.
type Place = i64;

/// The room between two rows that come one after the other.
const APART: Place = 1 << 32;

/// So many rows are more than a screen has, also a large one with the smallest letters. Until the screen has said what it shows, so many
/// count as seen.
const SCREEN: usize = 30;

/// So many calls before and after those on the screen get their cards, too.
const AROUND: usize = 20;

/// How much a batch may hold.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Share {
    pub rows: usize,
    pub bytes: usize,
}

/// What the screen has of a row.
#[derive(Debug)]
struct Told {
    row: Line,
    at: Option<Millis>,
    grows: bool,
    /// How much of a plain text, in bytes and in the units of the screen. A long text goes out in several batches.
    bytes: usize,
    units: u32,
    /// The words of a Fonso.
    words: Option<text::Told>,
    /// Somebody is known by a name in it now, and the row has to be made anew for that.
    is_stale: bool,
    card: Option<Arc<Drawn>>,
    account_wait: Option<account_wait::Timed>,
}

#[derive(Debug)]
struct Entry {
    row: Line,
    at: Option<Millis>,
    unanswered: bool,
    moment_source: Option<Key>,
    peer: Option<super::PeerThread>,
    /// The list has only the beginning of its words.
    is_cut: bool,
    grows: bool,
    told: Option<Told>,
    /// A row that the screen still has, and in whose place this one comes.
    was: Option<Key>,
    /// Since when words wait here for the screen.
    since: Option<Since>,
    /// When the last words came.
    grown: Since,
    /// What the maker of the tool says about how it looks. `None` until that was asked.
    card: Option<Arc<Drawn>>,
    account_wait: Option<account_wait::Timed>,
}

fn set_account_candidate(places: &mut BTreeSet<Place>, place: Place, entry: &mut Entry) {
    if account_wait::could_have_one(&entry.row) {
        places.insert(place);
    } else {
        places.remove(&place);
        entry.account_wait = None;
    }
}

impl Entry {
    fn fonsos(&self) -> BTreeSet<String> {
        let mut fonsos = made::fonsos_of(&self.row);
        fonsos.extend(self.peer.as_ref().map(|one| one.other.clone()));
        fonsos
    }

    fn length(&self) -> usize {
        text::typed(&self.row).map_or(0, str::len)
    }

    /// Whether the screen has it as it is.
    fn is_told(&self) -> bool {
        self.told.as_ref().is_some_and(|told| {
            told.bytes >= self.length()
                && told.grows == self.grows
                && !told.is_stale
                && told.words.as_ref().is_none_or(text::Told::is_whole)
                && told.row == self.row
                && told.at == self.at
                && told.card == self.card
                && told.account_wait == self.account_wait
        })
    }
}

/// A row that can have a card and that is on the screen or near it.
#[derive(Debug)]
pub(crate) struct Near {
    pub key: Key,
    pub on_screen: bool,
    /// So many lines its plain form has below the first one.
    pub below: u8,
}

#[derive(Debug)]
pub(crate) struct List {
    /// The person can do nothing about the messages in it.
    pub is_only_read: bool,
    rows: BTreeMap<Place, Entry>,
    places: HashMap<Key, Place>,
    /// An entry can get its time after its words are complete, without the shared view replacing the row.
    by_moment: HashMap<Key, Vec<Key>>,
    moments_seen: u64,
    /// Only undelivered messages can need their account line redrawn when the clock changes.
    can_wait_for_account: BTreeSet<Place>,
    pub account_wait_at: Option<Millis>,
    #[cfg(feature = "counts")]
    pub account_clock: Option<Now>,
    /// Rows that the screen has.
    told: BTreeSet<Place>,
    /// Rows that it needs, new or anew.
    owed: BTreeSet<Place>,
    /// Those of them that take the place of another row.
    in_place: BTreeSet<Place>,
    /// Rows that it still has and that are gone.
    gone: Vec<Key>,
    /// Rows whose text grows.
    growing: BTreeSet<Key>,
    /// The first and the last row that the reader sees.
    window: Option<(Key, Key)>,
    /// The screen has nothing that a batch could lead on from.
    is_new: bool,
    /// What the Fonso does, for the line that says so.
    doing: String,
    /// What the screen has of it.
    doing_told: String,
    /// The messages of the person that the outbox has, and those that it had until they arrived, by the keys of their rows.
    own: HashMap<Key, Arc<OwnRow>>,
    /// Messages that the person has given up and that their computer still has. Nobody wants to see them for that moment.
    given_up: BTreeSet<Key>,
    /// What the person can delete of other devices, or has.
    deletes: Deletes,
    /// Rows that are about to come, each with the row that it goes on for.
    renamed: HashMap<Key, Key>,
    /// Who is meant by the names in the rows.
    pub names: Names,
    /// How much of a growing text was shown although nobody could say yet what becomes of it, because no more came for a while.
    released: HashMap<Key, usize>,
    unclosed: Unclosed,
    /// Rows that can have a card, whether or not they have one.
    can_have: BTreeSet<Place>,
    /// The cards by their rows. A row that is moved goes and comes again, and keeps its card.
    cards: HashMap<Key, Arc<Drawn>>,
    /// Rows with a card that went since the cards were last looked at.
    without_row: Vec<Key>,
    /// One of the rows that can have a card came, went or says something else.
    pub is_new_to_cards: bool,
    /// The questions of those rows that are one, by their ids.
    questions: BTreeMap<Place, String>,
    /// The undelivered messages of which the list has only the beginning, by their ids.
    cut: BTreeMap<Place, String>,
    /// Those of them whose other words were read apart from the list.
    whole: BTreeMap<Key, Fetched>,
    retrying: BTreeSet<Key>,
    /// Who is named in the rows.
    fonsos: Fonsos,
    pub work: Work,
}

impl List {
    pub fn new() -> Self {
        Self {
            is_only_read: false,
            rows: BTreeMap::new(),
            places: HashMap::new(),
            by_moment: HashMap::new(),
            moments_seen: 0,
            can_wait_for_account: BTreeSet::new(),
            account_wait_at: None,
            #[cfg(feature = "counts")]
            account_clock: None,
            told: BTreeSet::new(),
            owed: BTreeSet::new(),
            in_place: BTreeSet::new(),
            gone: Vec::new(),
            growing: BTreeSet::new(),
            window: None,
            is_new: true,
            doing: String::new(),
            doing_told: String::new(),
            own: HashMap::new(),
            given_up: BTreeSet::new(),
            deletes: Deletes::default(),
            renamed: HashMap::new(),
            names: Names::default(),
            released: HashMap::new(),
            unclosed: Unclosed::default(),
            can_have: BTreeSet::new(),
            cards: HashMap::new(),
            without_row: Vec::new(),
            is_new_to_cards: false,
            questions: BTreeMap::new(),
            cut: BTreeMap::new(),
            whole: BTreeMap::new(),
            retrying: BTreeSet::new(),
            fonsos: Fonsos::default(),
            work: Work::default(),
        }
    }

    /// There is nothing to reword for a new time or time zone unless a message can still be waiting.
    pub fn has_account_candidates(&self) -> bool {
        !self.can_wait_for_account.is_empty()
    }

    /// Refresh the timed status of waiting messages, without walking delivered messages or asking for anything.
    pub fn account_waits(
        &mut self,
        held: Option<&Held>,
        whose: &str,
        now: Now,
        zone: Zone,
        language: sentences::Language,
    ) {
        #[cfg(feature = "counts")]
        {
            self.account_clock = Some(now);
        }
        let mut next = None;
        let mut changed = Vec::new();
        for &place in &self.can_wait_for_account {
            let Some(entry) = self.rows.get_mut(&place) else {
                continue;
            };
            let shown = account_wait::words(&entry.row, held, whose, now, zone, language);
            let line = shown.map(|(line, at)| {
                next = next.into_iter().chain(at).min();
                line
            });
            if entry.account_wait != line {
                entry.account_wait = line;
                changed.push(place);
            }
        }
        self.account_wait_at = next;
        for place in changed {
            self.owe(place);
        }
    }

    /// Takes what the shared rules have changed in their rows. `from` is what these are made from.
    pub fn take(&mut self, changes: Vec<SharedChange>, from: Sources, now: Since) {
        self.work.named += changes.len() as u64;
        let mut changes = changes.into_iter().peekable();
        while let Some(change) = changes.next() {
            match change {
                SharedChange::Remove { key } => {
                    self.unclosed.forget(&key);
                    self.remove(&key);
                }
                SharedChange::Replace { row } => {
                    let row = self.unclosed.row(row, from);
                    self.replace(row, from, now);
                }
                SharedChange::Put { row, after, was } => {
                    // Rows that come one after the other get their numbers together. One by one, each would take half of
                    // the room that is left.
                    let mut run = vec![(self.unclosed.row(row, from), was)];
                    while let Some(SharedChange::Put { after, .. }) = changes.peek()
                        && after.as_ref() == run.last().map(|(row, _)| &row.key)
                    {
                        if let Some(SharedChange::Put { row, was, .. }) = changes.next() {
                            run.push((self.unclosed.row(row, from), was));
                        }
                    }
                    self.put(run, after, from, now);
                }
            }
        }
        self.look_after_growing(from.parts);
    }

    /// Takes the marks and blanks that have come behind the last word of a growing text. No row has changed by them.
    pub fn takes_what_is_behind(&mut self, from: Sources, now: Since) {
        for (key, words) in self.unclosed.go_on(from) {
            let entry = self.places.get(&key).and_then(|at| self.rows.get(at));
            if let Some(Line::Shared(row)) = entry.map(|entry| &entry.row) {
                let mut row = row.clone();
                set_words(&mut row.what, words);
                self.replace(row, from, now);
            }
        }
    }

    /// Refresh only rows whose source changed, even when the shared view kept their old words.
    pub fn take_moments(&mut self, held: Option<&Held>) {
        let Some(held) = held else {
            self.moments_seen = 0;
            return;
        };
        let seen = held.changes();
        if self.moments_seen == seen {
            return;
        }
        let changed = held.changed_since(self.moments_seen);
        self.moments_seen = seen;
        let all = changed.is_none().then_some(&self.by_moment);
        let sources = changed.into_iter().flatten().chain(
            all.into_iter()
                .flat_map(|by_moment| by_moment.keys().map(AsRef::as_ref)),
        );
        let mut owed = Vec::new();
        for source in sources {
            let Some(keys) = self.by_moment.get(source) else {
                continue;
            };
            let entry = held.entry(source);
            let at = entry.and_then(|entry| entry.at_ms);
            let unanswered = entry.is_some_and(|entry| entry.state == State::Unanswered);
            for key in keys {
                let Some(place) = self.places.get(key) else {
                    continue;
                };
                if let Some(entry) = self.rows.get_mut(place)
                    && (entry.at != at || entry.unanswered != unanswered)
                {
                    entry.at = at;
                    if entry.unanswered != unanswered
                        && let Some(told) = &mut entry.told
                    {
                        told.is_stale = true;
                    }
                    entry.unanswered = unanswered;
                    owed.push(*place);
                }
            }
        }
        for place in owed {
            self.owe(place);
        }
    }

    #[cfg(feature = "counts")]
    pub fn moments_are_current(&self, held: Option<&Held>) -> bool {
        self.moments_seen == held.map_or(0, Held::changes)
    }

    /// A text can end without a word more. Then no row has changed, but it doesn't grow any more.
    pub fn look_after_growing(&mut self, parts: &Parts) {
        let ended = |key: &&Key| !grows(parts, key);
        let ended: Vec<Key> = self.growing.iter().filter(ended).cloned().collect();
        for key in ended {
            self.growing.remove(&key);
            if let Some(place) = self.places.get(&key).copied() {
                if let Some(entry) = self.rows.get_mut(&place) {
                    if let Line::Shared(row) = &mut entry.row {
                        self.unclosed.ends(row);
                    }
                    entry.grows = false;
                }
                self.owe(place);
            }
        }
    }

    fn line(&self, row: SharedRow) -> Line {
        let own = self.own.get(&row.key);
        Line::new(row, own, &self.deletes)
    }

    fn put(
        &mut self,
        run: Vec<(SharedRow, Option<Key>)>,
        after: Option<Key>,
        from: Sources,
        now: Since,
    ) {
        let parts = from.parts;
        // The row that these come after can be one that they take the place of. One whose entry the computer still has stays in
        // the list.
        let mut after = after;
        while let Some(above) = &after
            && parts.get(above).is_none()
            && run
                .iter()
                .any(|(row, _)| self.renamed.get(&row.key) == Some(above))
        {
            let place = self.places.get(above).copied();
            let before = place.and_then(|place| self.rows.range(..place).next_back());
            after = before.map(|(_, entry)| entry.row.key().clone());
        }
        // First the rows go whose places are taken, because one of them can be the row after these.
        let mut here = Vec::with_capacity(run.len());
        for (row, was) in run {
            if let Some(was) = was.as_ref().filter(|was| **was != row.key) {
                self.unclosed.forget(was);
            }
            let was = was.and_then(|was| self.take_out(&was, Some(&row.key)));
            let was = was.or_else(|| self.was_before(&row.key, parts));
            // The shared rules take a row out before they put it elsewhere, so this is only a safeguard.
            self.remove(&row.key);
            here.push((row, was));
        }
        let places = self.places_after(after.as_ref(), here.len());
        for ((row, was), place) in here.into_iter().zip(places) {
            self.insert(place, row, was, now, from);
        }
    }

    /// The outbox has given a message another id, so its row gets another key. It's still the same message for the person.
    pub fn renames(&mut self, from: Key, to: Key) {
        // A name that the list has never had is still to come, and there the row has the one before it.
        let is_to_come = !self.places.contains_key(&from);
        let older = self.renamed.remove(&from).filter(|_| is_to_come);
        let from = older.unwrap_or(from);
        if from != to {
            self.renamed.insert(to, from);
        }
    }

    /// The row that the screen has of the message that a new row is about.
    ///
    /// The computer can still have an entry for the old id, until it hears that the person has given that one up. Then its row
    /// stays in the list, because others are put after it, and only the screen goes over to the new one.
    fn was_before(&mut self, key: &Key, parts: &Parts) -> Option<Key> {
        let old = self.renamed.remove(key)?;
        if let Some(at) = self.gone.iter().position(|gone| *gone == old) {
            return Some(self.gone.swap_remove(at));
        }
        if parts.get(&old).is_none() {
            return self.take_out(&old, Some(key));
        }
        let place = *self.places.get(&old)?;
        let shown = self.hide(place, &old);
        self.owe(place);
        shown
    }

    /// The screen shall not have this row any more. Gives the row that it has for it.
    fn hide(&mut self, place: Place, key: &Key) -> Option<Key> {
        self.told.remove(&place);
        self.owed.remove(&place);
        self.in_place.remove(&place);
        let entry = self.rows.get_mut(&place)?;
        let was = entry.was.take();
        entry.told.take().map(|_| key.clone()).or(was)
    }

    fn insert(
        &mut self,
        place: Place,
        row: SharedRow,
        was: Option<Key>,
        now: Since,
        from: Sources,
    ) {
        let grows = grows(from.parts, &row.key);
        let peer = from.sent_peer(&row);
        let question = from.question(&row);
        let cut = from.cut_and_undelivered(&row);
        let source = from.moment_source(&row);
        let at = from.moment(source);
        let unanswered = from.unanswered(source);
        let is_cut = from.is_cut(&row);
        let row = self.line(row);
        let key = row.key().clone();
        let grows = grows && text::can_grow(&row);
        if grows {
            self.growing.insert(key.clone());
        }
        if let Some(was) = &was {
            self.names.colors.goes_on_as(was, &key);
        }
        let entry = Entry {
            row,
            at,
            unanswered,
            moment_source: source.map(Arc::from),
            peer,
            is_cut,
            grows,
            told: None,
            since: (grows && !self.is_new).then_some(now),
            grown: now,
            was,
            card: self.cards.get(&key).cloned(),
            account_wait: None,
        };
        if account_wait::could_have_one(&entry.row) {
            self.can_wait_for_account.insert(place);
        }
        if made::can_have_a_card(&entry.row) {
            self.can_have.insert(place);
            self.is_new_to_cards = true;
        }
        self.questions.extend(question.map(|its| (place, its)));
        self.cut.extend(cut.map(|its| (place, its)));
        self.fonsos.are_in(&key, NamedIn::Letters, entry.fonsos());
        if self.has_row(&entry.row) {
            self.owed.insert(place);
            if entry.was.is_some() {
                self.in_place.insert(place);
            }
        } else {
            self.gone.extend(entry.was.clone());
        }
        if let Some(source) = &entry.moment_source {
            self.by_moment
                .entry(source.clone())
                .or_default()
                .push(key.clone());
        }
        self.places.insert(key, place);
        self.rows.insert(place, entry);
    }

    fn has_row(&self, line: &Line) -> bool {
        made::has_row(line) && !self.given_up.contains(line.key())
    }

    /// Takes the messages of the person that the outbox has, all of them. Those that it doesn't have any more are forgotten,
    /// but for those that have arrived: their rows keep the words and the files that were sent.
    ///
    /// The shared rules put the rows in their places. Here only what a row says is made anew.
    pub fn set_own(&mut self, own: Vec<Arc<OwnRow>>, held: Option<&Held>) -> bool {
        let new: HashMap<Key, Arc<OwnRow>> =
            own.into_iter().map(|own| (own.key.clone(), own)).collect();
        let old = std::mem::take(&mut self.own);
        let keys: Vec<Key> = (new.iter())
            .filter(|(key, own)| old.get(*key) != Some(own))
            .map(|(key, _)| key.clone())
            .collect();
        self.own = new;
        let mut again = keys;
        for (key, own) in old {
            if self.own.contains_key(&key) {
                continue;
            }
            let line = self.places.get(&key).and_then(|at| self.rows.get(at));
            let arrived = held.is_some_and(|held| {
                crate::own::stands(held, own.says.id.as_str()) == Some(chat_outbox::Shows::Arrived)
            });
            if matches!(line.map(|entry| &entry.row), Some(Line::Sent(..))) {
                self.own.insert(key, own);
            } else if arrived {
                // The outbox can settle an arrival before the list draws its first committed row.
                self.own
                    .insert(crate::own::key_of(own.says.id.as_str()), own);
                again.push(key);
            } else {
                again.push(key);
            }
        }
        let changed = !again.is_empty();
        for key in again {
            self.make_anew(&key);
        }
        changed
    }

    /// The person has given these messages up, by the keys of their rows, and their computer hasn't heard of it yet.
    pub fn set_given_up(&mut self, given_up: BTreeSet<Key>) {
        let old = std::mem::replace(&mut self.given_up, given_up);
        let differ: Vec<Key> = self.given_up.symmetric_difference(&old).cloned().collect();
        for key in differ {
            let Some(place) = self.places.get(&key).copied() else {
                continue;
            };
            if self.given_up.contains(&key) {
                let shown = self.hide(place, &key);
                self.gone.extend(shown);
            } else {
                self.owe(place);
            }
        }
    }

    /// How it stands with the messages of other devices that the person can delete.
    pub fn set_deletes(&mut self, deletes: Deletes) {
        if self.deletes == deletes {
            return;
        }
        let old = std::mem::replace(&mut self.deletes, deletes);
        let keys: Vec<Key> = if old.is_offered == self.deletes.is_offered {
            let new = self.deletes.wanted.keys();
            new.chain(old.wanted.keys()).cloned().collect()
        } else {
            // It can be otherwise for every message that waits. That comes with a change of the harness, and not with a word.
            self.work.passed += self.rows.len() as u64;
            let lines = self.rows.values().map(|entry| &entry.row);
            let waiting = lines.filter(|line| matches!(line, Line::Waits(..)));
            waiting.map(|line| line.key().clone()).collect()
        };
        for key in keys {
            self.make_anew(&key);
        }
    }

    /// What the outbox says of this row is something else now.
    fn make_anew(&mut self, key: &Key) {
        let Some(place) = self.places.get(key).copied() else {
            return;
        };
        let own = self.own.get(key).cloned();
        if let Some(entry) = self.rows.get_mut(&place) {
            entry.row = Line::new(entry.row.row().clone(), own.as_ref(), &self.deletes);
            set_account_candidate(&mut self.can_wait_for_account, place, entry);
            self.owe(place);
        }
    }

    /// An empty list that knows the same of the person's messages. For the tests.
    #[cfg(feature = "counts")]
    pub fn like(other: &Self) -> Self {
        Self {
            is_only_read: other.is_only_read,
            doing: other.doing.clone(),
            own: other.own.clone(),
            given_up: other.given_up.clone(),
            deletes: other.deletes.clone(),
            whole: other.whole.clone(),
            retrying: other.retrying.clone(),
            names: Names::like(&other.names),
            released: other.released.clone(),
            unclosed: other.unclosed.clone(),
            cards: other.cards.clone(),
            ..Self::new()
        }
    }

    /// Numbers for some rows after the one with this key, or at the top.
    fn places_after(&mut self, after: Option<&Key>, count: usize) -> Vec<Place> {
        for _ in 0..2 {
            let above = after.and_then(|after| self.places.get(after)).copied();
            let below = match above {
                Some(above) => self.next(above),
                None => self.rows.keys().next().copied(),
            };
            let steps = Place::try_from(count).unwrap_or(Place::MAX - 1) + 1;
            let (from, step) = match (above, below) {
                (None, None) => (0, APART),
                (Some(above), None) => (above, APART),
                (None, Some(below)) => (below.saturating_sub(steps.saturating_mul(APART)), APART),
                (Some(above), Some(below)) => (above, (below - above) / steps),
            };
            let last = step
                .checked_mul(steps)
                .and_then(|all| from.checked_add(all));
            if step > 0 && last.is_some() {
                return (1..steps).map(|nth| from + step * nth).collect();
            }
            self.number_anew();
        }
        // With new numbers there is room for four thousand million rows between any two.
        Vec::new()
    }

    /// Gives every row a new number, because there was none left between two of them.
    fn number_anew(&mut self) {
        let rows = std::mem::take(&mut self.rows);
        self.work.passed += rows.len() as u64;
        let mut told = BTreeSet::new();
        let mut owed = BTreeSet::new();
        let mut in_place = BTreeSet::new();
        let mut can_have = BTreeSet::new();
        let mut can_wait_for_account = BTreeSet::new();
        let (mut questions, mut cut) = (BTreeMap::new(), BTreeMap::new());
        for ((old, entry), nth) in rows.into_iter().zip(1..) {
            let place = nth * APART;
            for (from, to) in [
                (&self.told, &mut told),
                (&self.owed, &mut owed),
                (&self.in_place, &mut in_place),
                (&self.can_have, &mut can_have),
                (&self.can_wait_for_account, &mut can_wait_for_account),
            ] {
                if from.contains(&old) {
                    to.insert(place);
                }
            }
            if let Some(question) = self.questions.remove(&old) {
                questions.insert(place, question);
            }
            if let Some(its) = self.cut.remove(&old) {
                cut.insert(place, its);
            }
            self.places.insert(entry.row.key().clone(), place);
            self.rows.insert(place, entry);
        }
        (self.questions, self.cut) = (questions, cut);
        (self.told, self.owed) = (told, owed);
        (self.in_place, self.can_have) = (in_place, can_have);
        self.can_wait_for_account = can_wait_for_account;
    }

    fn next(&self, place: Place) -> Option<Place> {
        let mut after = self.rows.range(place + 1..);
        after.next().map(|(place, _)| *place)
    }

    fn remove(&mut self, key: &Key) {
        if let Some(shown) = self.take_out(key, None) {
            // A message can get two new names before the screen hears of the first one. The row of the last name still goes on for the
            // one that the screen has.
            for old in self.renamed.values_mut().filter(|old| *old == key) {
                old.clone_from(&shown);
            }
            self.gone.push(shown);
        }
    }

    /// Takes a row out, and says which row the screen has for it. `heir` is the one that comes in its place.
    fn take_out(&mut self, key: &Key, heir: Option<&Key>) -> Option<Key> {
        let place = self.places.remove(key)?;
        self.growing.remove(key);
        self.released.remove(key);
        self.names.forget(key);
        self.told.remove(&place);
        self.owed.remove(&place);
        self.in_place.remove(&place);
        self.is_new_to_cards |= self.can_have.remove(&place);
        self.can_wait_for_account.remove(&place);
        self.questions.remove(&place);
        self.cut.remove(&place);
        self.fonsos.are_in(key, NamedIn::Letters, BTreeSet::new());
        if self.cards.contains_key(key) {
            self.without_row.push(key.clone());
        }
        self.keep_window(key, place, heir);
        let entry = self.rows.remove(&place)?;
        if let Some(source) = entry.moment_source {
            self.forget_moment(&source, key);
        }
        entry.told.map(|_| key.clone()).or(entry.was)
    }

    fn forget_moment(&mut self, source: &str, key: &Key) {
        if let Some(keys) = self.by_moment.get_mut(source) {
            keys.retain(|one| one != key);
            if keys.is_empty() {
                self.by_moment.remove(source);
            }
        }
    }

    /// What the reader sees begins or ends with a row that goes. Its heir or its neighbor takes its part.
    fn keep_window(&mut self, key: &Key, place: Place, heir: Option<&Key>) {
        let Some((first, last)) = &mut self.window else {
            return;
        };
        if first != key && last != key {
            return;
        }
        let heir = heir.cloned().or_else(|| {
            let below = self.rows.range(place + 1..).next();
            let beside = below.or_else(|| self.rows.range(..place).next_back());
            beside.map(|(_, entry)| entry.row.key().clone())
        });
        match heir {
            Some(heir) => {
                for edge in [first, last] {
                    if edge == key {
                        *edge = heir.clone();
                    }
                }
            }
            None => self.window = None,
        }
    }

    fn replace(&mut self, row: SharedRow, from: Sources, now: Since) {
        let Some(place) = self.places.get(&row.key).copied() else {
            return;
        };
        let grows = grows(from.parts, &row.key);
        let peer = from.sent_peer(&row);
        match from.question(&row) {
            Some(question) => _ = self.questions.insert(place, question),
            None => _ = self.questions.remove(&place),
        }
        match from.cut_and_undelivered(&row) {
            Some(cut) => _ = self.cut.insert(place, cut),
            None => _ = self.cut.remove(&place),
        }
        let source = from.moment_source(&row);
        let at = from.moment(source);
        let unanswered = from.unanswered(source);
        let is_cut = from.is_cut(&row);
        let row = self.line(row);
        let Some(entry) = self.rows.get_mut(&place) else {
            return;
        };
        let grows = grows && text::can_grow(&row);
        if grows {
            self.growing.insert(row.key().clone());
        } else {
            self.growing.remove(row.key());
        }
        let has_grown = match (text::markdown(&entry.row), text::markdown(&row)) {
            (Some((old, _)), Some((new, _))) => new.len() > old.len() && new.starts_with(old),
            _ => false,
        };
        if has_grown {
            entry.grown = now;
        } else if !grows {
            self.released.remove(row.key());
        }
        if has_grown && (grows || entry.grows) && !self.is_new {
            entry.since.get_or_insert(now);
        }
        entry.row = row;
        set_account_candidate(&mut self.can_wait_for_account, place, entry);
        entry.at = at;
        let sources = (entry.moment_source.as_deref() != source).then(|| {
            let new = source.map(Arc::from);
            let old = std::mem::replace(&mut entry.moment_source, new.clone());
            (old, new)
        });
        // A send's record can make its conversation available without changing the displayed words.
        // The rest of a text can come without changing them, too.
        if (entry.peer != peer || entry.is_cut != is_cut || entry.unanswered != unanswered)
            && let Some(told) = &mut entry.told
        {
            told.is_stale = true;
        }
        (entry.peer, entry.is_cut) = (peer, is_cut);
        entry.unanswered = unanswered;
        entry.grows = grows;
        let key = entry.row.key().clone();
        let can = made::can_have_a_card(&entry.row);
        let fonsos = entry.fonsos();
        if let Some((old, new)) = sources {
            if let Some(old) = old {
                self.forget_moment(&old, &key);
            }
            if let Some(new) = new {
                self.by_moment.entry(new).or_default().push(key.clone());
            }
        }
        let could = self.can_have.contains(&place);
        self.is_new_to_cards |= can || could;
        if can {
            self.can_have.insert(place);
        } else if could {
            // A call that turned out to be something else, such as a question.
            self.can_have.remove(&place);
            self.set_card(&key, None);
        }
        self.fonsos.are_in(&key, NamedIn::Letters, fonsos);
        self.owe(place);
    }

    /// This is how the row looks from now on.
    pub fn set_card(&mut self, key: &Key, card: Option<Drawn>) {
        let fonsos = card.as_ref().and_then(|drawn| drawn.card.as_ref());
        let fonsos = fonsos.map(|card| {
            let end = card.end.iter().flat_map(|end| &end.parts);
            let parts = end.chain(card.below.iter().flatten());
            phone_display::fonsos_in(parts)
        });
        self.fonsos
            .are_in(key, NamedIn::Card, fonsos.unwrap_or_default());
        let card = card.map(Arc::new);
        match &card {
            Some(card) => _ = self.cards.insert(key.clone(), card.clone()),
            None => _ = self.cards.remove(key),
        }
        if let Some(place) = self.places.get(key).copied() {
            if let Some(entry) = self.rows.get_mut(&place) {
                entry.card = card;
            }
            self.owe(place);
        }
    }

    /// Lets go of the cards whose rows are gone. They would be made again if a row came back.
    fn tidy_cards(&mut self) {
        for key in std::mem::take(&mut self.without_row) {
            if !self.places.contains_key(&key) {
                self.set_card(&key, None);
            }
        }
    }

    /// The rows with calls that are on the screen, and those before and after them, in their order. The screen has said what it
    /// shows if `is_at_end` is there, and else it opens at the row `opens`, or at the end.
    pub fn near(&mut self, is_at_end: Option<bool>, opens: Option<&Key>) -> Vec<Near> {
        self.tidy_cards();
        self.is_new_to_cards = false;
        let (first, last) = self.in_sight(is_at_end, opens);
        let above = self.can_have.range(..first).rev().take(AROUND);
        let mut all: Vec<(Place, bool)> = above.map(|place| (*place, false)).collect();
        all.reverse();
        if first <= last {
            let within = self.can_have.range(first..=last);
            all.extend(within.map(|place| (*place, true)));
        }
        let below = (std::ops::Bound::Excluded(last), std::ops::Bound::Unbounded);
        let below = self.can_have.range(below).take(AROUND);
        all.extend(below.map(|place| (*place, false)));
        let near = all.into_iter().filter_map(|(place, on_screen)| {
            let row = &self.rows.get(&place)?.row;
            Some(Near {
                key: row.key().clone(),
                on_screen,
                below: made::lines_below(row),
            })
        });
        near.collect()
    }

    /// The questions of the rows on the screen, the last one first, because new rows come at the end. `is_at_end` and `opens` are as for
    /// [`near`](Self::near).
    pub fn questions_in_sight(
        &self,
        is_at_end: Option<bool>,
        opens: Option<&Key>,
    ) -> impl Iterator<Item = &str> + use<'_> {
        let sight = (!self.questions.is_empty()).then(|| self.in_sight(is_at_end, opens));
        let sight = sight.filter(|(first, last)| first <= last);
        let rows = sight.map(|(first, last)| self.questions.range(first..=last).rev());
        rows.into_iter().flatten().map(|(_, question)| &**question)
    }

    /// The undelivered messages on the screen of which the list has only the beginning, in the same way.
    pub fn cut_in_sight(
        &self,
        is_at_end: Option<bool>,
        opens: Option<&Key>,
    ) -> impl Iterator<Item = &str> + use<'_> {
        let sight = (!self.cut.is_empty()).then(|| self.in_sight(is_at_end, opens));
        let sight = sight.filter(|(first, last)| first <= last);
        let rows = sight.map(|(first, last)| self.cut.range(first..=last).rev());
        rows.into_iter().flatten().map(|(_, id)| &**id)
    }

    /// Keep a listed message in place, without any actions that could race its replacement.
    pub fn set_retrying(&mut self, keys: BTreeSet<Key>) {
        let previous = std::mem::replace(&mut self.retrying, keys);
        let changed: Vec<_> = previous
            .symmetric_difference(&self.retrying)
            .cloned()
            .collect();
        for key in changed {
            self.actions_changed(&key);
        }
    }

    /// An unchanged chat entry can have different actions after a local read or write.
    fn actions_changed(&mut self, key: &Key) {
        let Some(place) = self.places.get(key).copied() else {
            return;
        };
        if let Some(told) = self.rows.get_mut(&place).and_then(|it| it.told.as_mut()) {
            told.is_stale = true;
        }
        self.owe(place);
    }

    /// All words of these messages are there, although the list has only their beginning.
    pub fn set_whole(&mut self, whole: BTreeMap<Key, Fetched>) {
        if self.whole == whole {
            return;
        }
        let old = std::mem::replace(&mut self.whole, whole);
        let changed = self
            .whole
            .iter()
            .filter(|(k, v)| old.get(*k) != Some(*v))
            .map(|(k, _)| k);
        let missing = old.keys().filter(|k| !self.whole.contains_key(*k));
        let differ: Vec<Key> = changed.chain(missing).cloned().collect();
        for key in differ {
            self.actions_changed(&key);
        }
    }

    fn in_sight(&self, is_at_end: Option<bool>, opens: Option<&Key>) -> (Place, Place) {
        let at = |key: &Key| self.places.get(key).copied();
        let from_end = |rows: usize| {
            let first = self.rows.keys().rev().nth(rows - 1);
            first.copied().unwrap_or(Place::MIN)
        };
        let seen = is_at_end.and_then(|is_at_end| {
            let (first, last) = self.window.as_ref()?;
            let (first, last) = (at(first)?, at(last)?);
            // A page that follows its end shows what comes, and says so only when somebody scrolls. What it showed first can be far
            // above by then.
            Some(match is_at_end {
                true => (first.max(from_end(2 * SCREEN)), Place::MAX - 1),
                false => (first, last),
            })
        });
        let opens = || {
            let first = opens.and_then(at)?;
            let last = self.rows.range(first..).nth(SCREEN - 1);
            Some((first, last.map_or(Place::MAX - 1, |(place, _)| *place)))
        };
        seen.or_else(opens)
            .unwrap_or_else(|| (from_end(SCREEN), Place::MAX - 1))
    }

    /// The Fonsos that are named in the rows, each once, if they are others than the last time.
    pub fn take_news_of_fonsos(&mut self) -> Option<BTreeSet<String>> {
        let is_new = self.fonsos.take_news() | self.names.take_news();
        is_new.then(|| {
            let mut all = self.fonsos.all();
            all.extend(self.names.fonsos());
            all
        })
    }

    /// The screen needs this row, unless it has it as it is.
    fn owe(&mut self, place: Place) {
        let Some(entry) = self.rows.get(&place) else {
            return;
        };
        let is_told = entry.is_told() && !(entry.row.is_now() && self.doing != self.doing_told);
        if self.has_row(&entry.row) && !is_told {
            self.owed.insert(place);
        } else {
            self.owed.remove(&place);
        }
    }

    /// Says what the Fonso does now.
    pub fn set_doing(&mut self, doing: String) {
        if self.doing == doing {
            return;
        }
        self.doing = doing;
        let last = self.rows.iter().rev().take(2);
        let now = last
            .filter(|(_, entry)| entry.row.is_now())
            .map(|(place, _)| *place);
        for place in now.collect::<Vec<_>>() {
            self.owe(place);
        }
    }

    /// Whether something that the Fonso has written or done stands below the row with this key. `has_begun` says that the chat has
    /// something like that there: the line of a stretch of work alone can also stand for things that have only reached the Fonso.
    pub fn is_answered_below(&self, key: &str, has_begun: bool) -> bool {
        let Some(place) = self.places.get(key) else {
            return false;
        };
        let below = self.rows.range(place + 1..);
        let mut below = below.map(|(_, entry)| &entry.row);
        below.any(|line| made::is_of_an_answer(line, has_begun))
    }

    pub fn holds(&self, key: &str) -> bool {
        self.places.contains_key(key)
    }

    /// The key of the last row that somebody has written or that says something of the chat. None on an empty page.
    pub fn last_key(&self) -> Option<Key> {
        let mut rows = self.rows.values().rev();
        rows.find(|entry| !entry.row.is_tail())
            .map(|entry| entry.row.key().clone())
    }

    /// The reader sees the rows from `first` to `last`.
    pub fn see(&mut self, first: Key, last: Key) {
        if self.holds(&first) && self.holds(&last) {
            self.window = Some((first, last));
        }
    }

    /// The key of the first row.
    pub fn first_key(&self) -> Option<Key> {
        let first = self.rows.values().next();
        first.map(|entry| entry.row.key().clone())
    }

    pub fn has_news(&self) -> bool {
        !self.owed.is_empty() || !self.gone.is_empty()
    }

    /// The screen has lost its page.
    pub fn start_over(&mut self) {
        self.is_new = true;
        self.gone.clear();
        self.told.clear();
        self.in_place.clear();
        self.owed.clear();
        self.work.passed += self.rows.len() as u64;
        for (place, entry) in &mut self.rows {
            entry.told = None;
            entry.was = None;
            entry.since = None;
            if made::has_row(&entry.row) && !self.given_up.contains(entry.row.key()) {
                self.owed.insert(*place);
            }
        }
    }

    /// The next steps for the screen, and whether they begin a new page. The rows nearest to what the reader sees come
    /// first; without that, those nearest to `place`, or to the end.
    pub fn next_changes(&mut self, place: Option<&Key>) -> (bool, Vec<Change>) {
        let is_new = std::mem::take(&mut self.is_new);
        let share = if is_new { FIRST } else { MOST };
        let mut bytes = 0;
        let mut changes = Vec::new();
        // A row that goes costs its key and nothing else. All of them come before any other change, because a row that was
        // moved goes from its old place and is put into its new one.
        while let Some(key) = self.gone.last() {
            let weight = 8 + key.len();
            if bytes + weight > share.bytes {
                return (is_new, changes);
            }
            bytes += weight;
            changes.extend(self.gone.pop().map(|key| Change::Remove { key }));
        }

        let mut steps: BTreeMap<Place, (Vec<Change>, Told)> = BTreeMap::new();
        for at in self.nearest(place, share.rows) {
            let left = share.bytes - bytes;
            let step = self.step(at, left, steps.is_empty());
            let Step::Goes(step) = step else {
                if matches!(step, Step::NoNeed) {
                    self.owed.remove(&at);
                    continue;
                }
                break;
            };
            let (made, told) = *step;
            let weight: usize = made.iter().map(Change::weight).sum();
            // A row can't be cut unless it's one long text. One that is larger than a batch goes alone. Steps of words were made to fit,
            // and they are taken out of what waits for the screen, so they always go.
            let is_a_row = matches!(made[..], [Change::Put { .. } | Change::Replace { .. }]);
            if weight > left && is_a_row && !steps.is_empty() {
                break;
            }
            bytes = (bytes + weight).min(share.bytes);
            steps.insert(at, (made, told));
        }
        for (at, (mut made, told)) in steps {
            if let Some(Change::Put { after, .. }) = made.first_mut() {
                let above = self.told.range(..at).next_back();
                let above = above.and_then(|above| self.rows.get(above));
                *after = above.map(|entry| entry.row.key().clone());
            }
            self.told.insert(at);
            self.in_place.remove(&at);
            if let Some(entry) = self.rows.get_mut(&at) {
                if entry.row.is_now() {
                    self.doing_told.clone_from(&self.doing);
                }
                entry.told = Some(told);
                entry.was = None;
                entry.since = None;
            }
            self.owe(at);
            changes.append(&mut made);
        }
        (is_new, changes)
    }

    /// The rows that the screen needs, at most `most` of them, those first that it needs most.
    fn nearest(&self, place: Option<&Key>, most: usize) -> Vec<Place> {
        let at = |key: &Key| self.places.get(key).copied();
        let seen = (self.window.as_ref())
            .and_then(|(first, last)| at(first).zip(at(last)))
            .filter(|(first, last)| first <= last)
            .or_else(|| place.and_then(at).map(|place| (place, place)))
            .unwrap_or((Place::MAX, Place::MAX));
        // What takes another row's place comes before everything else. Until then the screen has a row that isn't there
        // any more, and new rows beside it would stand on the wrong side of it.
        let first: Vec<Place> = self.in_place.iter().take(most).copied().collect();
        let within = self.owed.range(seen.0..=seen.1).copied();
        let mut above = self.owed.range(..seen.0).rev().copied();
        let mut below = self.owed.range((
            std::ops::Bound::Excluded(seen.1),
            std::ops::Bound::Unbounded,
        ));
        let mut turn = false;
        let around = std::iter::from_fn(|| {
            turn = !turn;
            let mut below = || below.next().copied();
            if turn {
                below().or_else(|| above.next())
            } else {
                above.next().or_else(below)
            }
        });
        let others = within.chain(around);
        let others = others.filter(|place| !self.in_place.contains(place));
        let few = most - first.len();
        first.into_iter().chain(others.take(few)).collect()
    }

    /// What leads from the row that the screen has to the one that is there, with at most `left` bytes.
    fn step(&mut self, at: Place, left: usize, is_first: bool) -> Step {
        let Some(entry) = self.rows.get(&at) else {
            return Step::NoNeed;
        };
        if entry.is_told() && !(entry.row.is_now() && self.doing != self.doing_told) {
            return Step::NoNeed;
        }
        if text::markdown(&entry.row).is_some() {
            return self.step_of_words(at, left, is_first);
        }
        let around = self.names.for_row(entry.row.key());
        let typed = text::typed(&entry.row).unwrap_or_default();
        let begins = |from: usize| {
            let rest = &typed[from..];
            let is_too_much = rest.len() > left && left < TOO_SMALL && !is_first;
            (!is_too_much).then(|| from + text::cut(rest, left))
        };
        let told_to = |to: usize, units: u32| Told {
            row: entry.row.clone(),
            at: entry.at,
            grows: entry.grows,
            bytes: to,
            units,
            words: None,
            is_stale: false,
            card: entry.card.clone(),
            account_wait: entry.account_wait.clone(),
        };
        if let Some(told) = &entry.told
            && told.row == entry.row
            && told.at == entry.at
            && !told.is_stale
            && told.card == entry.card
            && told.account_wait == entry.account_wait
            && told.bytes < typed.len()
        {
            // What a person has typed doesn't grow. A long text may still be on its way.
            let Some(to) = begins(told.bytes) else {
                return Step::NoRoom;
            };
            let new = text::shown(typed, told.bytes, to);
            self.work.letters += new.len() as u64;
            let units = told.units.saturating_add(text::units(&new));
            let change = Change::Typed {
                key: entry.row.key().clone(),
                from: told.units,
                text: new,
            };
            return Step::Goes(Box::new((vec![change], told_to(to, units))));
        }
        let Some(to) = begins(0) else {
            return Step::NoRoom;
        };
        let long = Long {
            typed: to,
            ..Long::default()
        };
        let fetched = self.whole.get(entry.row.key()).copied();
        let beside = Beside {
            at: entry.at,
            grows: entry.grows,
            doing: &self.doing,
            around: &around,
            card: entry.card.as_deref(),
            peer: entry.peer.as_ref(),
            is_cut: entry.is_cut && fetched.is_none(),
            fetched,
            unanswered: entry.unanswered,
            is_only_read: self.is_only_read || self.retrying.contains(entry.row.key()),
            account_wait: entry.account_wait.as_ref(),
        };
        self.names.asks_anew(entry.row.key());
        let Some(row) = made::row(&entry.row, long, beside) else {
            return Step::NoNeed;
        };
        self.work.made += 1;
        self.work.letters += to as u64;
        let change = match entry.told {
            Some(_) => Change::Replace { row },
            None => Change::Put {
                row,
                after: None,
                was: entry.was.clone(),
            },
        };
        let told = told_to(to, text::units(&typed[..to]));
        Step::Goes(Box::new((vec![change], told)))
    }

    /// The same for a row with the words of a Fonso.
    fn step_of_words(&mut self, at: Place, left: usize, is_first: bool) -> Step {
        let released = &self.released;
        let Some(entry) = self.rows.get_mut(&at) else {
            return Step::NoNeed;
        };
        let Some((source, tags)) = text::markdown(&entry.row) else {
            return Step::NoNeed;
        };
        let key = entry.row.key().clone();
        let around = self.names.for_words(&key);
        let beside = Beside {
            at: entry.at,
            grows: entry.grows,
            doing: &self.doing,
            around: &around,
            card: None,
            peer: None,
            is_cut: false,
            fetched: None,
            unanswered: false,
            is_only_read: self.is_only_read,
            account_wait: None,
        };
        let since = entry.since;
        let flow = |from: u32| Flow {
            grows: beside.grows,
            fresh: since.map(|since| Fresh { from, since }),
        };
        let mut had = entry.told.take();
        if let Some(told) = &mut had
            && let Some(words) = &mut told.words
            && text::goes_on(&told.row, &entry.row)
        {
            let before = words.letters();
            let is_followed = (told.row == entry.row && told.grows == entry.grows)
                || words.follows(source, entry.grows, &around);
            if is_followed {
                let old = text::markdown(&told.row);
                if old.is_some_and(|(old, _)| !source.starts_with(old)) {
                    // The text was written anew, and only the part that differs was read again. Whom the text names now, and whom not any
                    // more, is only known after reading all of it.
                    self.names.asks_anew(&key);
                    phone_words::whole_reply(source, tags, &self.names.for_row(&key));
                }
                let mut out = Vec::new();
                let mut left = left;
                if (told.at != entry.at || !text::are_alike(&told.row, &entry.row))
                    && let Some(mut row) = made::row(&entry.row, Long::default(), beside)
                {
                    if let Some(its) = row.flow_mut() {
                        *its = flow(before);
                    }
                    self.work.made += 1;
                    let change = Change::Beside { row };
                    left = left.saturating_sub(change.weight());
                    out.push(change);
                }
                let changes = words.goes_on(left, is_first && out.is_empty());
                let has_flow = told.grows != entry.grows;
                told.row = entry.row.clone();
                told.at = entry.at;
                told.grows = entry.grows;
                if changes.is_empty() && out.is_empty() && !has_flow {
                    let is_whole = words.is_whole();
                    entry.told = had;
                    return if is_whole { Step::NoNeed } else { Step::NoRoom };
                }
                let letters = changes.iter().map(|its| its.letters() as u64);
                self.work.letters += letters.sum::<u64>();
                if !changes.is_empty() || has_flow {
                    out.push(Change::Words {
                        key,
                        changes,
                        flow: flow(before),
                    });
                }
                let Some(told) = had else {
                    return Step::NoNeed;
                };
                return Step::Goes(Box::new((out, told)));
            }
        }
        // Words that the screen has already aren't new to it, though the row is.
        let kept = had.as_ref().and_then(|told| {
            let (before, _) = text::markdown(&told.row)?;
            let words = told.words.as_ref()?;
            source.starts_with(before).then(|| words.letters())
        });
        let released = released.get(&key).copied().unwrap_or(0);
        self.names.asks_anew(&key);
        let mut words = text::Told::new(source, tags, entry.grows, released, &around);
        let Some(written) = words.begins(left, is_first) else {
            entry.told = had;
            return Step::NoRoom;
        };
        let letters = written.blocks.iter().map(|its| {
            let texts = its.block.texts();
            texts.iter().map(|its| its.text.len() as u64).sum::<u64>()
        });
        let letters: u64 = letters.sum();
        let long = Long {
            words: written,
            typed: 0,
        };
        let Some(mut row) = made::row(&entry.row, long, beside) else {
            entry.told = had;
            return Step::NoNeed;
        };
        self.work.made += 1;
        self.work.letters += letters;
        if let Some(held) = row.flow_mut() {
            *held = match (&had, kept) {
                (Some(_), None) => Flow {
                    grows: beside.grows,
                    fresh: None,
                },
                (_, kept) => flow(kept.unwrap_or(0)),
            };
        }
        let told = Told {
            row: entry.row.clone(),
            at: entry.at,
            grows: entry.grows,
            bytes: 0,
            units: 0,
            words: Some(words),
            is_stale: false,
            card: None,
            account_wait: None,
        };
        let change = match had {
            Some(_) => Change::Replace { row },
            None => Change::Put {
                row,
                after: None,
                was: entry.was.clone(),
            },
        };
        // It may not fit any more, and then the screen still has this.
        entry.told = had;
        Step::Goes(Box::new((vec![change], told)))
    }

    fn entry(&self, key: &str) -> Option<&Entry> {
        self.rows.get(self.places.get(key)?)
    }

    /// The person has stopped the Fonso in the middle of this row's words.
    pub fn is_stopped(&self, key: &str) -> bool {
        self.entry(key).is_some_and(|entry| entry.row.row().stopped)
    }

    /// What the screen has of a row, or of a block in it, to be read with everything that it leaves out.
    pub fn copy(&self, key: &str, what: &AllOf) -> Option<RowCopy> {
        let told = self.entry(key)?.told.as_ref()?;
        // What the screen has, and not what has come since: the number of a block belongs to that.
        let (source, tags) = text::markdown(&told.row)?;
        let words = told.words.as_ref()?;
        let mut is_a_table = false;
        let (place, language) = match what {
            AllOf::Reply => (None, None),
            AllOf::Block { block, within } => {
                let place = words.place(*block)?;
                let (language, is_long) = words.long(place, within)?;
                is_long.then_some(())?;
                is_a_table = language.is_none();
                (Some((place, within.clone())), language)
            }
        };
        Some(RowCopy {
            language: language.filter(|word| !word.is_empty()),
            is_a_table,
            source: source.to_owned(),
            tags,
            place,
            called: self.names.called(),
        })
    }

    /// A name is somebody's now, or nobody's. Only the rows that have it are made anew.
    pub fn is_called(&mut self, name: &str, fonso: Option<String>) {
        let rows = self.names.is_called(name, fonso);
        for key in rows {
            self.names_somebody(&key);
        }
    }

    pub fn word_context(&self) -> phone_display::WordContext {
        self.names.word_context()
    }

    /// The Fonso works in this repository, so "PR 12" leads somewhere.
    pub fn works_on(&mut self, repository: Option<Repository>) {
        if self.names.works_on(repository) {
            // It comes when the page is opened, and hardly ever changes after that.
            let keys: Vec<Key> = self.places.keys().cloned().collect();
            for key in keys {
                self.names_somebody(&key);
            }
        }
    }

    fn names_somebody(&mut self, key: &Key) {
        let Some(place) = self.places.get(key).copied() else {
            return;
        };
        let Some(told) = (self.rows.get_mut(&place)).and_then(|entry| entry.told.as_mut()) else {
            return;
        };
        match (&mut told.words, text::markdown(&told.row)) {
            (Some(words), Some((source, _))) => {
                words.names_somebody(source, &self.names.for_words(key));
            }
            _ => told.is_stale = true,
        }
        self.owe(place);
    }

    /// The next piece of code for which somebody should work out the colors: its language and its words. Rows on the screen come first.
    pub fn next_code(&mut self) -> Option<(String, String)> {
        for key in self.names.colors.candidates() {
            let words = self
                .entry(&key)
                .and_then(|its| its.told.as_ref()?.words.as_ref());
            let colors = &self.names.colors;
            let missing = words.and_then(|words| {
                words.codes().find(|(language, text)| {
                    !language.is_empty() && !text.is_empty() && !colors.is_known(language, text)
                })
            });
            if let Some((language, text)) = missing {
                return Some((language, text));
            }
            self.names.colors.has_all(&key);
        }
        None
    }

    /// These are the colors of such a piece. Every row that has it gets them.
    pub fn colored(&mut self, language: String, text: String, inks: Vec<phone_words::Styled>) {
        let rows = (self.names.colors).are(language.clone(), text.clone(), inks.clone());
        for key in rows {
            let Some(place) = self.places.get(&key).copied() else {
                continue;
            };
            let told = (self.rows.get_mut(&place)).and_then(|entry| entry.told.as_mut());
            if let Some(words) = told.and_then(|told| told.words.as_mut()) {
                words.colored(&language, &text, &inks);
                self.owe(place);
            }
        }
    }

    /// When the words that wait for the next one are to be shown without it.
    pub fn rests_at(&self) -> Option<Since> {
        let growing = self.growing.iter().filter_map(|key| self.waiting(key));
        growing.map(|(_, at)| at).min()
    }

    fn waiting(&self, key: &Key) -> Option<(Place, Since)> {
        let place = *self.places.get(key)?;
        let entry = self.rows.get(&place)?;
        let words = entry.told.as_ref()?.words.as_ref()?;
        words.holds().then_some((place, entry.grown + PAUSE))
    }

    /// Shows what waits for a next word that hasn't come for a while.
    pub fn rest(&mut self, now: Since) {
        let due = self.growing.iter().filter_map(|key| {
            let (place, at) = self.waiting(key)?;
            (at <= now).then(|| (key.clone(), place))
        });
        for (key, place) in due.collect::<Vec<_>>() {
            let Some(told) = (self.rows.get_mut(&place)).and_then(|entry| entry.told.as_mut())
            else {
                continue;
            };
            let length = text::markdown(&told.row).map_or(0, |(source, _)| source.len());
            if let Some(words) = &mut told.words {
                words.rests(&self.names.for_words(&key));
            }
            self.released.insert(key, length);
            if let Some(entry) = self.rows.get_mut(&place) {
                entry.since.get_or_insert(now);
            }
            self.owe(place);
        }
    }

    /// The page as a screen would have it that has taken everything. For the tests.
    pub fn whole(&self) -> Vec<super::Row> {
        let rows = self.rows.values();
        let rows = rows.filter(|entry| !self.given_up.contains(entry.row.key()));
        rows.filter_map(|entry| {
            let key = entry.row.key();
            let around = self.names.for_row(key);
            let fetched = self.whole.get(key).copied();
            let beside = Beside {
                at: entry.at,
                grows: entry.grows,
                doing: &self.doing,
                around: &around,
                card: entry.card.as_deref(),
                peer: entry.peer.as_ref(),
                is_cut: entry.is_cut && fetched.is_none(),
                fetched,
                unanswered: entry.unanswered,
                is_only_read: self.is_only_read || self.retrying.contains(key),
                account_wait: entry.account_wait.as_ref(),
            };
            let released = self.released.get(key).copied().unwrap_or(0);
            let long = Long {
                words: text::whole(
                    &entry.row,
                    entry.grows,
                    released,
                    &self.names.for_words(key),
                ),
                typed: usize::MAX,
            };
            made::row(&entry.row, long, beside)
        })
        .collect()
    }
}

/// Whether more of a row may come.
fn grows(parts: &Parts, key: &str) -> bool {
    parts.get(key).is_some_and(|part| part.open)
}

enum Step {
    Goes(Box<(Vec<Change>, Told)>),
    /// The screen has it already.
    NoNeed,
    /// It has to wait for the next batch.
    NoRoom,
}
