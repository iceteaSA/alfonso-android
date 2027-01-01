//! One page of a chat: its rows, what the screen has of them, and where it stands.
//!
//! What the chat holds and which of its entries show is decided by the shared rules. The page folds what shows into rows by its
//! level of detail, puts them into batches, and remembers what the person has done with it.

use std::collections::BTreeSet;
use std::sync::Arc;

use alfonso_chat::chat_levels::Kind;
use alfonso_chat::list::follow::{Screen, Sees, Target};
use alfonso_chat::list::screens::{Drawn, Draws, Part, Reading};
use alfonso_chat::list::shared::{Held, View as Entries};
use alfonso_chat::list::shown::Shown;
use alfonso_chat::rows::steps::{ChangeSet, Part as Part_, View, ViewChange};
use alfonso_chat::transcript::Key as ChatKey;

use crate::cards::{Near, Seen};
use crate::events::{
    Address, Aim, ComputerId, Detail, Level, Millis, Now, Number, OfAWork, Opens, PageId, Place,
    Window,
};
use crate::facts::{Edge, Facts, Looking, Shows, Whose};
use crate::known::Known;
use crate::own::{self, Mine};
use crate::rows::{Change, Key, List, Sources};
use crate::thinking::{self, Thinking};
use crate::why::Why;

impl Sheet {
    /// Of a page whose Fonso has no chat that is known. It only has the person's messages.
    pub fn nowhere(page: &PageId, view: Entries, screen: Screen) -> Self {
        Self {
            // No harness has an empty name.
            key: (String::new(), page.to_string()),
            computer: None,
            view,
            screen,
            part: Part::End,
        }
    }

    pub fn is_nowhere(&self) -> bool {
        self.key.0.is_empty()
    }
}

/// How the person left a page.
#[derive(Clone, Debug)]
pub(crate) struct LeftAs {
    pub since: Millis,
    window: Option<Window>,
    pub folds: Vec<(Key, bool)>,
    /// The last row that was there.
    last: Option<Key>,
}

/// What a page has new.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    /// Whose page.
    pub page: PageId,
    /// Goes up with each batch of the page.
    pub revision: u64,
    /// The page begins anew. Whatever the screen has of it goes.
    pub is_new: bool,
    /// The steps from the last batch to this one, to be done in their order.
    pub changes: Vec<Change>,
    /// What the page says beside its rows.
    pub facts: Facts,
    /// Go to this place. It comes with the first rows, and once more when the page goes to another place.
    pub opens: Option<Opens>,
    /// There is more, and the next batch can be made at once.
    pub has_more: bool,
}

/// What a page's rows are made from: what the shared rules draw, and what the chat holds.
#[derive(Clone, Copy)]
pub(crate) struct Draft<'a> {
    pub drawn: &'a Drawn,
    pub held: Option<&'a Held>,
}

impl Draft<'_> {
    fn parts(&self) -> &alfonso_chat::rows::steps::Parts {
        self.drawn.shown().making().parts()
    }

    fn sources<'a>(&'a self, view: &'a View) -> Sources<'a> {
        Sources {
            parts: self.parts(),
            held: self.held,
            view,
        }
    }
}

/// Something that a page draws: a chat, by the name that it has at its computer, in one of its two views.
#[derive(Clone, Debug)]
pub(crate) struct Sheet {
    pub key: ChatKey,
    /// Whose entries the page is drawing, independently of where the chat is going next.
    pub computer: Option<ComputerId>,
    pub view: Entries,
    pub screen: Screen,
    pub part: Part,
}

/// Since when nothing comes from the program that runs a chat.
pub(crate) struct Off {
    since: Millis,
    /// `None` when the computer hasn't said a reason that has a sentence.
    pub why: Option<Why>,
    /// It was said since the page was last opened and since its computer was last away.
    is_new: bool,
}

pub(crate) struct Page {
    pub id: PageId,
    /// The work whose transcript it is, if it's one. Such a page is only read: it has none of the person's messages, nothing of it is kept,
    /// and it ends when it's left.
    pub work: Option<OfAWork>,
    /// The pieces of work that the app can show of its Fonso.
    pub known_works: Arc<BTreeSet<String>>,
    detail: Detail,
    /// Where the chat is now.
    pub at: Option<Address>,
    /// What the page draws. None until what is kept of the chat was read.
    pub sheet: Option<Sheet>,
    /// What it's going to draw as soon as something of that is there: the chat that its Fonso has gone to, or the whole list
    /// after only messages were shown.
    pub coming: Option<Sheet>,
    /// What is kept of it is being read.
    pub loading: Option<Number>,
    /// The chat's watch stands and has brought its opening, so the list says how the chat is now, and not how it was.
    pub is_sure: bool,
    /// Nothing comes from the program that runs the chat, by the chat's own entry or by the refusal of its watch.
    pub off: Option<Off>,
    pub refusal: Option<crate::why::Explanation>,
    refusal_told: Option<crate::why::Explanation>,
    /// The watch goes on. Right before a refusal comes one answer, too, so the first one alone doesn't say it.
    pub stands: bool,
    /// Goes up whenever the list has changed.
    pub revision_of_list: u64,
    /// Since when no page shows it any more, and what the last row was then.
    left: Option<Millis>,
    last_then: Option<Key>,

    view: View,
    language: sentences::Language,
    /// The level has changed while nothing was drawn.
    takes_level: bool,
    pub list: List,
    /// The number of the last change of what is drawn that the rows have.
    number: u64,
    works: bool,

    pub mine: Mine,
    /// Whether the person waits for the first sign of an answer.
    pub thinking: Thinking,
    /// What the cards of the tools know of it.
    pub near: Near,
    /// The row at which it has opened, as long as the screen hasn't said what it shows.
    opened_at: Option<Key>,
    pub aim: Aim,
    pub looking: Looking,
    /// The chat doesn't have the message that is looked for, and it may still come.
    pub awaits: bool,
    /// The entry of the message that was found. The page goes there once its rows are made.
    found: Option<String>,
    /// The row to go to.
    goes: Option<Key>,
    was_left: Option<LeftAs>,
    window: Option<Window>,
    /// The first and the last entry in sight. None until the screen has said it for this part of the chat.
    between: Option<(String, String)>,
    /// The page stands at the chat's end and goes along when more comes.
    at_end: bool,
    /// The page was told where to open.
    has_opened: bool,
    pub facts: Facts,
    facts_told: Option<Facts>,
    revision: u64,
    /// Whether a message can join the turn that is running, as it was said last.
    pub steers: Option<bool>,
}

impl Page {
    pub fn new(
        id: PageId,
        work: Option<OfAWork>,
        level: Level,
        aim: Aim,
        was_left: Option<LeftAs>,
        language: sentences::Language,
    ) -> Self {
        let whose = match &work {
            Some(work) => Whose::Work {
                title: work.title.clone(),
            },
            None => Whose::Fonso,
        };
        let detail = level.view();
        let folds = was_left.as_ref().map(|left| left.folds.clone());
        let mut page = Self {
            id,
            work,
            known_works: Arc::default(),
            view: View::new(detail.clone(), language),
            language,
            takes_level: false,
            detail,
            at: None,
            sheet: None,
            coming: None,
            loading: None,
            is_sure: false,
            off: None,
            refusal: None,
            refusal_told: None,
            stands: false,
            revision_of_list: 0,
            left: None,
            last_then: None,
            list: List::new(),
            number: 0,
            works: false,
            mine: Mine::default(),
            thinking: Thinking::default(),
            near: Near::default(),
            opened_at: None,
            aim,
            looking: Looking::No,
            awaits: false,
            found: None,
            goes: None,
            was_left,
            window: None,
            between: None,
            at_end: false,
            has_opened: false,
            facts: Facts {
                whose,
                level,
                ..Facts::default()
            },
            facts_told: None,
            revision: 0,
            steers: None,
        };
        page.list.is_only_read = page.work.is_some();
        page.fold_all(folds.unwrap_or_default());
        page
    }

    /// What it draws, and what it's going to draw.
    pub fn sheets(&self) -> impl Iterator<Item = &Sheet> {
        self.sheet.iter().chain(&self.coming)
    }

    /// It draws something else from now on, and keeps the rows that both have.
    pub fn draws_from(&mut self, sheet: Sheet) -> Option<Sheet> {
        self.takes_level = true;
        self.sheet.replace(sheet)
    }

    pub fn has(&self, chat: &ChatKey) -> bool {
        self.sheets().any(|sheet| sheet.key == *chat)
    }

    /// Whether it's a transcript whose computer isn't paired.
    pub fn is_out_of_reach(&self) -> bool {
        let is_paired = self.at.as_ref().is_some_and(|at| at.computer.is_some());
        self.work.is_some() && !is_paired
    }

    /// The computer has said that nothing comes from the chat's program, and why, if it knows that.
    pub fn is_off(&mut self, why: Option<Why>, now: Millis) {
        let since = self.off.take().map_or(now, |off| off.since);
        self.off = Some(Off {
            since,
            why,
            is_new: true,
        });
    }

    /// From now on nobody knows how the program is, until its computer says it again. When it does, the time goes on from where it began.
    pub fn may_be_back(&mut self) {
        self.stands = false;
        if let Some(off) = &mut self.off {
            off.is_new = false;
        }
    }

    /// When what is known about the program has lasted for so long.
    pub fn off_until(&self, time: Millis) -> Option<Millis> {
        let off = self.off.as_ref().filter(|off| off.is_new)?;
        Some(off.since + time)
    }

    pub fn is_shown(&self) -> bool {
        self.left.is_none()
    }

    /// What the shared rules have to draw for a sheet of this page.
    pub fn draws(&self, sheet: &Sheet) -> Draws {
        let thinking = self.detail.kind(Kind::Thinking);
        Draws {
            of: Reading::own(&sheet.key),
            view: sheet.view,
            // Whatever isn't drawn in full appears as a whole, and nothing behind it waits for its words.
            thinking: thinking.show && !thinking.collapse,
            part: sheet.part.clone(),
        }
    }

    /// The view of the list that has everything this level shows.
    pub fn entries(&self) -> Entries {
        match self.detail.shows_no_work() {
            true => Entries::Simple,
            false => Entries::Full,
        }
    }

    /* ------------------------------------------------------------ the rows */

    /// Brings the rows up to what is drawn now. `anew` says that it's from something else than before: another part of the chat,
    /// another view or another chat. Rows that both have stay as they are. `works` says whether the Fonso works at this moment.
    pub fn draw(
        &mut self,
        draft: Draft,
        anew: bool,
        works: bool,
        now: Now,
        language: sentences::Language,
    ) {
        let drawn = draft.drawn;
        let parts = drawn.shown().making().parts();
        let changed_language = self.language != language;
        if changed_language {
            // The chat has already remade these parts in the new language. Keep the existing view's fold choices.
            self.language = language;
            self.change(ViewChange::Language(language), draft, now);
        }
        self.list.take_moments(draft.held);
        if !anew && !self.takes_level && self.number == drawn.number() {
            // A text can end without a word more, and no row changes by that.
            self.list.look_after_growing(parts);
            self.list
                .takes_what_is_behind(draft.sources(&self.view), now.display);
            return;
        }
        let (touched, is_all) = drawn.since(self.number);
        let anew = anew || !is_all || std::mem::take(&mut self.takes_level);
        self.number = drawn.number();
        #[cfg(feature = "counts")]
        {
            self.list.work.entries += touched.messages as u64;
        }
        if anew || !changed_language {
            // The rows have to know it before the first step of a turn comes, or that one joins a line that the person has folded.
            self.works = works && drawn.shown().below() != Edge::More;
            self.view.works_from_now(self.works);
        }
        if anew {
            self.change(ViewChange::Level(self.detail.clone()), draft, now);
        } else if !changed_language {
            let changes = self.view.update(parts, &touched);
            self.take(changes, draft, now);
        }
        self.list
            .takes_what_is_behind(draft.sources(&self.view), now.display);
    }

    fn take(&mut self, changes: ChangeSet, draft: Draft, now: Now) {
        #[cfg(feature = "counts")]
        {
            self.list.work.parts += changes.parts as u64;
        }
        self.list
            .take(changes.changes, draft.sources(&self.view), now.display);
    }

    fn change(&mut self, change: ViewChange, draft: Draft, now: Now) {
        let changes = self.view.set(draft.parts(), change);
        self.take(changes, draft, now);
    }

    pub fn first_entry<'a>(&self, drawn: &'a Drawn, row: &str) -> Option<&'a str> {
        self.view.first_entry(drawn.shown().making().parts(), row)
    }

    /// Shows more or less of the Fonso's work.
    pub fn show(&mut self, level: Level, draft: Option<Draft>, now: Now) {
        self.facts.level = level;
        let detail = level.view();
        self.detail = detail.clone();
        match draft {
            Some(draft) => self.change(ViewChange::Level(detail), draft, now),
            // The view has to remember the rows that it has made, or nobody would ever take them away.
            None => self.takes_level = true,
        }
    }

    /// Opens or closes a stretch of work, whose rows are folded into one line while it's closed.
    pub fn fold(&mut self, key: Key, open: bool, draft: Option<Draft>, now: Now) {
        if let Some(draft) = draft {
            self.change(ViewChange::Opened { key, open }, draft, now);
        }
    }

    fn folds(&self) -> Vec<(Key, bool)> {
        let chosen = self.view.chosen().iter();
        chosen.map(|(key, open)| (key.clone(), *open)).collect()
    }

    /// The person has folded the page like this the last time.
    fn fold_all(&mut self, folds: Vec<(Key, bool)>) {
        let nothing = Shown::new();
        for (key, open) in folds {
            let parts = nothing.making().parts();
            self.view.set(parts, ViewChange::Opened { key, open });
        }
    }

    /// Takes what the page says beside its rows. `doing` is what the line at the chat's end says of the Fonso.
    pub fn set_facts(
        &mut self,
        facts: Facts,
        doing: Option<String>,
        draft: Option<Draft>,
        now: Now,
    ) {
        let works = facts.works && facts.below != Edge::More;
        if let Some(draft) = draft
            && self.works != works
        {
            self.works = works;
            self.change(ViewChange::Working(works), draft, now);
        }
        self.list.set_doing(doing.unwrap_or_default());
        self.facts = Facts {
            whose: self.facts.whose.clone(),
            level: self.facts.level,
            fonsos: self.facts.fonsos.clone(),
            admission: self.facts.admission.clone(),
            ..facts
        };
    }

    /// The moment at which [`thinks`](Self::thinks) says something else although nothing happens.
    pub fn stops_thinking_at(&self) -> Option<Millis> {
        // Without a chat nobody asks.
        self.sheet.as_ref()?;
        self.thinking.wake_at()
    }

    /// Whether the creature beside the field thinks. The rows have to be as new as everything that is said here.
    pub fn thinks(
        &mut self,
        held: Option<&Held>,
        is_known: bool,
        works: bool,
        run: Option<&str>,
        now: Millis,
    ) -> bool {
        let Some(id) = self.thinking.awaits(self.mine.messages()) else {
            return false;
        };
        let in_chat = held.and_then(|held| own::stands(held, id.as_str()));
        let row = self.mine.row_named(id);
        let has_begun = held.is_some_and(|held| own::is_answered(held, id.as_str()));
        let own: Vec<_> = self.mine.messages().collect();
        let stands = thinking::Stands {
            own: &own,
            in_chat: in_chat.as_ref(),
            is_answered: self.list.is_answered_below(&row, has_begun),
            has_begun,
            is_known,
            works,
            run,
        };
        self.thinking.look(stands, now)
    }

    /* ----------------------------------------------------------- the person */

    /// The screen has nothing of the page.
    pub fn begin(&mut self) {
        self.list.start_over();
        self.facts_told = None;
        self.has_opened = false;
    }

    /// The person opens the page again. Everything that it had is still there, also what was opened and folded.
    pub fn comes_back(&mut self, aim: Aim, now: Millis, stays: Millis) {
        let is_shown = self.left.is_none();
        let left = self.left_as(now);
        let is_old = now.saturating_sub(left.since) >= stays;
        self.left = None;
        self.aim = aim;
        if is_old || self.aim == Aim::End {
            // After so long everybody expects the newest message.
            self.goes_to(Part::End);
            self.was_left = None;
        } else if !is_shown {
            self.was_left = Some(left);
        }
        self.begin();
        self.near.begins_anew();
    }

    /// The page goes to another part of its chat.
    pub fn goes_to(&mut self, part: Part) {
        self.window = None;
        self.opened_at = None;
        self.near.moves();
        self.at_end = false;
        self.between = match &part {
            Part::End => None,
            Part::Around(entry) => Some((entry.clone(), entry.clone())),
        };
        if let Some(sheet) = &mut self.sheet {
            sheet.part = part;
        }
    }

    /// The page goes to this entry. When the level doesn't show it, the nearest row above it stands for it.
    pub fn goes_to_entry(&mut self, entry: String) {
        self.stops_looking();
        self.goes_to(Part::Around(entry.clone()));
        self.found = Some(entry);
    }

    pub fn stops_looking(&mut self) {
        self.looking = Looking::No;
        self.awaits = false;
        self.aim = Aim::Usual;
        self.found = None;
        self.goes = None;
    }

    /// Finds the row of the entry that the page goes to, once that is among what is drawn.
    pub fn finds_its_row(&mut self, drawn: &Drawn, held: &Held, now: Now) {
        let Some(entry) = self.found.take() else {
            return;
        };
        let parts = drawn.shown().making().parts();
        if let Some(part) = drawn.shown().part_of(&Target::Entry(entry.clone()))
            && let Some(row) = self.view.row_of(parts, part)
        {
            let (row, is_folded) = (row.key.clone(), *row.key != *part);
            let part: Key = part.into();
            if is_folded {
                let draft = Draft {
                    drawn,
                    held: Some(held),
                };
                self.fold(row.clone(), true, Some(draft), now);
            }
            self.goes = Some(if self.list.holds(&part) { part } else { row });
            return;
        }
        let Some(place) = held.entry(&entry).map(|entry| &entry.place) else {
            return;
        };
        let is_above = |part: &&Part_| {
            let entry = part.entry.as_deref().and_then(|entry| held.entry(entry));
            entry.is_some_and(|entry| entry.place <= *place)
        };
        let rows = parts.iter().filter(is_above);
        let rows = rows.filter_map(|part| self.view.row_of(parts, &part.key));
        let nearest = rows.last().map(|row| row.key.clone());
        self.goes = nearest.or_else(|| self.list.first_key());
    }

    /// What a sheet's screen has in sight, for whoever decides what is to be read.
    pub fn in_sight(&self, sheet: &Sheet) -> Sees {
        let is_other = self.sheet.as_ref().is_none_or(|its| its.key != sheet.key);
        Sees {
            view: sheet.view,
            // Another chat has other entries.
            between: self.between.clone().filter(|_| !is_other),
            at_end: self.at_end,
        }
    }

    /// The page goes to its end, or to where the person left it.
    pub fn opens_anew(&mut self) {
        self.has_opened = false;
    }

    pub fn left_as(&self, now: Millis) -> LeftAs {
        LeftAs {
            since: self.left.unwrap_or(now),
            // Who hasn't moved the page since it was opened has left it where it opened.
            window: self
                .window
                .clone()
                .or_else(|| self.was_left.as_ref()?.window.clone()),
            folds: self.folds(),
            last: self.last_then.clone(),
        }
    }

    /// No page shows it any more.
    pub fn leave(&mut self, now: Millis) {
        self.left = Some(now);
        self.last_then = self.list.last_key();
        // What is kept is read again when somebody looks.
        self.loading = None;
    }

    /// The screen has lost the page. It opens again where the person was.
    pub fn lost(&mut self, now: Millis) {
        if self.window.is_some() {
            self.last_then = self.list.last_key();
            self.was_left = Some(self.left_as(now));
        }
        self.begin();
    }

    pub fn sees(&mut self, window: Window, drawn: Option<&Drawn>) {
        if window.by_hand {
            // Now the page belongs to the person.
            self.stops_looking();
        }
        self.list.see(window.first.clone(), window.last.clone());
        if let Some(drawn) = drawn {
            let in_sight = Some((&*window.first, &*window.last));
            let sees = drawn.sees(&self.view, in_sight, window.is_at_end);
            (self.between, self.at_end) = (sees.between, sees.at_end);
        }
        self.window = Some(window);
        self.opened_at = None;
        self.near.moves();
    }

    /* ------------------------------------------------------------ the cards */

    /// What the cards have to hear about this page now.
    pub fn tells_of_cards(&mut self, held: &Held) -> Vec<phone_display::Event> {
        let Some(sheet) = self.sheet.as_ref().filter(|sheet| !sheet.is_nowhere()) else {
            return Vec::new();
        };
        let opens = self.first_row();
        let seen = Seen {
            page: &self.id,
            chat: &sheet.key,
            view: sheet.view,
            computer: self.at.as_ref().and_then(|at| at.computer),
            // A level that has the output of commands in its rows also has what a card shows below its line.
            previews: !self.detail.kind(Kind::Shell).collapse,
            is_at_end: self.window.as_ref().map(|window| window.is_at_end),
            opens: opens.as_ref(),
        };
        self.near.looks_at(held);
        self.near.tells(seen, held, &mut self.list)
    }

    /// The row at the top of the page as long as the screen hasn't said what it shows. `None` for one that opens at its end.
    fn first_row(&self) -> Option<Key> {
        match self.opens_now().map(|opens| opens.at) {
            Some(Place::Row { key, .. }) => Some(key),
            _ => self.opened_at.clone(),
        }
    }

    /// The questions that the rows on the screen name, those that are read first at the beginning.
    pub fn questions_in_sight(&self) -> Vec<&str> {
        let is_at_end = self.window.as_ref().map(|window| window.is_at_end);
        let first_row = self.first_row();
        let in_sight = (self.list).questions_in_sight(is_at_end, first_row.as_ref());
        in_sight.collect()
    }

    /// The undelivered messages on the screen of which the list has only the beginning.
    pub fn cut_in_sight(&self) -> Vec<&str> {
        let is_at_end = self.window.as_ref().map(|window| window.is_at_end);
        let first_row = self.first_row();
        (self.list.cut_in_sight(is_at_end, first_row.as_ref())).collect()
    }

    /// Says who is named in the rows, if that has changed.
    pub fn names_its_fonsos(&mut self, known: &Known) {
        if let Some(fonsos) = self.list.take_news_of_fonsos() {
            self.facts.fonsos = known.named(fonsos);
        }
    }

    /// The names of some Fonsos are others now.
    pub fn is_told_names(&mut self, known: &Known) {
        let ids = self.facts.fonsos.iter().map(|its| its.id.clone());
        self.facts.fonsos = known.named(ids.collect::<Vec<_>>());
    }

    /* ------------------------------------------------------------ the batch */

    /// Shows the words that have waited too long for the next one.
    pub fn rest(&mut self, now: Millis) {
        self.list.rest(now);
    }

    pub fn has_news(&self) -> bool {
        // What was kept is there in a moment. A page without anything before that would only cost a frame, and it would have
        // been the first batch, which has the rows where the page opens.
        // The cards of the first rows come with them, so that none of the rows becomes higher a moment later.
        self.loading.is_none()
            && !self.near.waits()
            && (self.list.has_news()
                || self.opens_now().is_some()
                || self.refusal_told != self.refusal
                || self.facts_told.as_ref() != Some(&self.facts))
    }

    pub fn refusal_names_changed(&mut self) {
        if self.refusal.is_some() {
            self.facts_told = None;
        }
    }

    /// Where the page opens, when that is to be said now.
    fn opens_now(&self) -> Option<Opens> {
        if let Some(key) = &self.goes {
            return Some(Opens {
                at: Place::Row {
                    key: key.clone(),
                    offset: 0,
                },
                has_news_below: false,
            });
        }
        if self.has_opened || self.list.last_key().is_none() {
            return None;
        }
        let left = self.was_left.as_ref();
        let window = left.and_then(|left| left.window.as_ref());
        let place = window.filter(|window| self.aim != Aim::End && !window.is_at_end);
        let place = place.filter(|window| self.list.holds(&window.first));
        let at = place.map(|window| Place::Row {
            key: window.first.clone(),
            offset: window.offset,
        });
        let is_news = left.is_some_and(|left| left.last != self.list.last_key());
        Some(Opens {
            has_news_below: is_news && at.is_some(),
            at: at.unwrap_or(Place::End),
        })
    }

    pub fn batch(&mut self, known: &Known) -> Option<Batch> {
        if !self.has_news() {
            return None;
        }
        let opens = self.opens_now();
        let place = match opens.as_ref().map(|opens| &opens.at) {
            Some(Place::Row { key, .. }) => Some(key),
            _ => None,
        };
        let place = place.cloned();
        let (is_new, changes) = self.list.next_changes(place.as_ref());
        // Who is mentioned in the words is known when they have been made.
        self.names_its_fonsos(known);
        if opens.is_some() {
            self.opened_at = place;
            self.has_opened = true;
            self.goes = None;
            if self.aim == Aim::End {
                self.aim = Aim::Usual;
            }
        }
        self.facts_told = Some(self.facts.clone());
        self.refusal_told.clone_from(&self.refusal);
        self.revision += 1;
        Some(Batch {
            page: self.id.clone(),
            revision: self.revision,
            is_new,
            changes,
            facts: self.facts.clone(),
            opens,
            has_more: self.list.has_news(),
        })
    }

    /// The page made from the top, from the same parts and with the same stretches open. What the small steps have made has to
    /// be equal to it.
    #[cfg(feature = "counts")]
    pub fn rows_from_the_top(
        &self,
        draft: Draft,
        whose: &str,
        zone: crate::Zone,
    ) -> Vec<crate::rows::Row> {
        let parts = draft.parts();
        let mut view = View::new(self.detail.clone(), self.language);
        let mut list = List::like(&self.list);
        // What the person has opened comes first, because it counts for more than what the view remembers.
        let opened = self.folds().into_iter();
        let changes = opened
            .map(|(key, open)| ViewChange::Opened { key, open })
            .chain([
                ViewChange::Remembers(self.view.memory()),
                ViewChange::Working(self.works),
            ]);
        for change in changes {
            let changes = view.set(parts, change);
            list.take(changes.changes, draft.sources(&view), 0);
        }
        if let Some(now) = self.list.account_clock {
            list.account_waits(draft.held, whose, now, zone, self.language);
        }
        list.whole()
    }
}

/// What a page says when its chat brings nothing: see [`Shows`].
pub(crate) fn shows(has_rows: bool, drawn: Option<&Drawn>, why: Option<Shows>) -> Shows {
    let is_held = drawn.is_some_and(|drawn| drawn.shown().above() != Edge::Unknown);
    match why {
        Some(why) => why,
        None if has_rows => Shows::Chat,
        None if is_held => Shows::NoMessages,
        None => Shows::Nothing,
    }
}
