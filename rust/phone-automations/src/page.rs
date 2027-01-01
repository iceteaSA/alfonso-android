//! From the cards to the page that is looked at: the lines in the order of the shared rules, and what has changed since the last time.

use std::{collections::HashMap, sync::Arc};

use alfonso_chat::clock::Zone;
use automations_page::{
    Asked, FoundSays, KindSays, LeftOut, NeedRow, Others, RunRow, words as shared,
};
use phone_merge::{FonsoId, Millis, changes};
use phone_views::ListChange;
use sentences::{Language, Sentence};

pub(crate) use crate::cards::Cards;
use crate::{
    answer::Template,
    arrange::{Arranged, kind_of, ours},
    automations::{Automations, Now},
    cards::Made,
    held::Held as HeldRow,
    lane::{Lane, Trouble},
    limits,
    rows::{
        AtEnd, AutomationKey, Below, Beside, Card, Empty, Facts, Filter, Head, Heading, KindCard,
        KindHead, Line, LineKey, Links, Makers, Mark, Marks, More, News, Note, PausedLink,
        RemovedOn, Shows, TemplateCard, TemplatePage, TheirWords, View,
    },
    words::{folded, places},
};

/// Who reads a page: when, where and in which language. The day of a reminder and the words around the lists depend on it.
#[derive(Clone, Copy, Debug)]
pub struct Reader {
    /// The moment.
    pub now: Now,
    /// Where the person is. In tests it's a zone that doesn't depend on the computer.
    pub zone: Zone,
    /// The language of the app.
    pub language: Language,
}

/// What the screen has, and what it looks at.
#[derive(Clone, Debug)]
pub(crate) struct Screen {
    view: View,
    /// Something may be new.
    has_changed: bool,
    /// From this moment on, on the steady clock, the same lists give another page: a reminder is over, or a day has begun.
    pub(crate) turns_at: Option<Millis>,
    /// What was taken last. `None` if the screen has nothing it could go on from.
    taken: Option<Taken>,
}

#[derive(Clone, Debug)]
struct Taken {
    view: View,
    language: Language,
    lines: Vec<Line>,
    facts: Facts,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            view: View::All {
                search: String::new(),
                filter: Filter::default(),
            },
            has_changed: true,
            turns_at: None,
            taken: None,
        }
    }
}

impl Screen {
    pub(crate) fn view(&self) -> &View {
        &self.view
    }

    pub(crate) fn look(&mut self, view: View) {
        self.has_changed |= self.view != view;
        self.view = view;
    }

    pub(crate) fn changed(&mut self) {
        self.has_changed = true;
    }

    pub(crate) fn start_over(&mut self) {
        self.taken = None;
        self.has_changed = true;
    }

    /// Looks at the clock.
    pub(crate) fn time_is(&mut self, now: Now) {
        if self.turns_at.is_some_and(|at| at <= now.steady) {
            self.turns_at = None;
            self.has_changed = true;
        }
    }
}

/// Whether it's the same page, perhaps with another search.
fn is_same_page(one: &View, other: &View) -> bool {
    match (one, other) {
        (View::All { .. }, View::All { .. }) | (View::Templates { .. }, View::Templates { .. }) => {
            true
        }
        _ => one == other,
    }
}

/// A page as it's put together.
struct Page {
    lines: Vec<Line>,
    head: Head,
    /// What isn't on it, and why.
    left_out: LeftOut,
    /// When the same lists give another page, by the time of day.
    turns_at: Option<Millis>,
}

impl Page {
    fn new(lines: Vec<Line>, head: Head) -> Self {
        Self {
            lines,
            head,
            left_out: LeftOut::default(),
            turns_at: None,
        }
    }
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn counted(number: u64) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn heading(heading: Heading, words: Sentence) -> Line {
    Line {
        key: LineKey::Heading(heading),
        shows: Shows::Heading(words),
    }
}

/// What a page is narrowed to, as the shared rules have it.
fn asked(search: &str, filter: &Filter) -> Asked {
    Asked {
        typed: search.into(),
        fonsos: (filter.fonsos.iter())
            .map(|id| id.as_str().into())
            .collect(),
        workspaces: filter.workspaces.clone(),
    }
}

/// What somebody has written into a copy that is called like all others of its kind. An older computer has no name for each of them, and nobody
/// could tell their rows apart.
fn own_words(made: &Made, kind: &automations_page::TheirWords) -> Option<TheirWords> {
    let is_called_like_it = folded(made.its.name.as_str()) == folded(kind.as_str());
    (made.card.words.first().cloned()).filter(|_| is_called_like_it)
}

/// What stands below the name of an automation: its short line, or else its purpose, which the screen cuts to one line. Nothing if that
/// already is its name.
fn short_line(made: &Made) -> Option<TheirWords> {
    let its = &made.its;
    let line = its.line.as_ref().or(its.purpose.as_ref())?;
    (*line != its.name).then(|| ours(line))
}

fn marks_in(text: &TheirWords, words: &[&str]) -> Arc<[Mark]> {
    let places = places(text.as_str(), words).into_iter();
    let mark = |place: std::ops::Range<u32>| Mark {
        from: place.start,
        to: place.end,
    };
    places.map(mark).collect()
}

/// The words of a search, folded.
fn search_words(search: &str) -> String {
    let text: String = search.chars().take(limits::SEARCH).collect();
    folded(&text)
}

fn split(search: &str) -> Vec<&str> {
    search
        .split_whitespace()
        .take(limits::SEARCH_WORDS)
        .collect()
}

/// The automations that are for one Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaching {
    /// Their cards, by name.
    pub cards: Vec<Arc<Card>>,
    /// Nobody can tell of so many more whether they are for it, because its workspace isn't known, or because they name somebody whom this
    /// version can't read.
    pub may_reach: u32,
}

impl Automations {
    pub(crate) fn make_news(&mut self, reader: Reader) -> Option<News> {
        self.screen.time_is(reader.now);
        let speaks = |taken: &Taken| taken.language == reader.language;
        if self.screen.taken.as_ref().is_some_and(speaks)
            && !std::mem::take(&mut self.screen.has_changed)
        {
            return None;
        }
        self.screen.has_changed = false;
        let view = self.screen.view.clone();
        let (lines, facts, turns_at) = self.page(&view, reader);
        let ahead = reader.now.steady.saturating_sub(reader.now.real);
        self.screen.turns_at = turns_at.map(|at| at.saturating_add(ahead));
        let is_same = |taken: &&Taken| is_same_page(&taken.view, &view);
        let steps = match self.screen.taken.as_ref().filter(is_same) {
            None => ListChange::Fresh(lines.clone()),
            Some(taken) => {
                let steps = changes(&taken.lines, &lines);
                if steps.is_empty() && taken.facts == facts {
                    return None;
                }
                ListChange::Changes(steps)
            }
        };
        self.screen.taken = Some(Taken {
            view,
            language: reader.language,
            lines,
            facts: facts.clone(),
        });
        let lines = steps;
        Some(News { lines, facts })
    }

    fn page(&mut self, view: &View, reader: Reader) -> (Vec<Line>, Facts, Option<Millis>) {
        let page = match view {
            View::All { search, filter } => {
                let arranged = self.arranged();
                self.first_page(&arranged, &asked(search, filter), reader)
            }
            View::Kind { id, filter } => {
                let arranged = self.arranged();
                self.kind_page(&arranged, id, &asked("", filter), reader)
            }
            View::Paused { filter } => {
                let arranged = self.arranged();
                self.paused_page(&arranged, &asked("", filter), reader)
            }
            View::Templates { search } => {
                let search = search_words(search);
                let head = Head::Templates {
                    title: shared::can_set_up(reader.language),
                };
                Page::new(self.found_templates(&split(&search)), head)
            }
            View::Template(name) => {
                let (lines, head) = self.template_page(name);
                Page::new(lines, head)
            }
            View::Removed => {
                let title = shared::removed_list(reader.language);
                Page::new(self.removed(), Head::Removed { title })
            }
        };
        let empty = (page.lines.is_empty())
            .then(|| self.why_empty(view, &page, reader.language))
            .flatten();
        let facts = Facts {
            head: page.head,
            checked_at: self.checked_at(),
            notes: self
                .notes_about(matches!(view, View::Templates { .. } | View::Template(_)))
                .into(),
            empty,
        };
        (page.lines, facts, page.turns_at)
    }

    /// The last card that was made of an automation.
    fn made_of(&self, arranged: &Arranged, key: &automations_page::Key) -> Option<&Made> {
        self.cards.last(arranged.key(key)?)
    }

    fn line(
        &self,
        arranged: &Arranged,
        key: &automations_page::Key,
        beside: impl FnOnce(&Made) -> Beside,
    ) -> Option<Line> {
        let made = self.made_of(arranged, key)?;
        let beside = beside(made);
        let its = made.card.key.clone();
        Some(Line {
            key: if beside.need.is_some() {
                LineKey::AutomationInNeed(its)
            } else {
                LineKey::Automation(its)
            },
            shows: Shows::Automation(made.card.clone(), Arc::new(beside)),
        })
    }

    fn first_page(&self, arranged: &Arranged, asked: &Asked, reader: Reader) -> Page {
        let language = reader.language;
        let page = match arranged.all.page(asked, reader.now.real, &reader.zone) {
            automations_page::Shown::Page(page) => page,
            automations_page::Shown::Found(found) => {
                let line = |row: automations_page::FoundRow| {
                    let below = row.says.map(|says| match says {
                        FoundSays::Kind(words)
                        | FoundSays::Line(words)
                        | FoundSays::Value(words)
                        | FoundSays::Fonso(words) => ours(&words),
                    });
                    let end = (row.is_paused).then(|| AtEnd::Says(shared::paused(language)));
                    self.line(arranged, &row.key, |_| Beside {
                        need: None,
                        below,
                        end,
                    })
                };
                let lines = found.rows.into_iter().filter_map(line).collect();
                return Page {
                    left_out: found.left_out,
                    ..Page::new(lines, Head::All { links: None })
                };
            }
        };
        let mut lines = Vec::new();
        if !page.needs.is_empty() {
            lines.push(heading(Heading::NeedsYou, shared::needs_you(language)));
        }
        lines.extend(page.needs.into_iter().filter_map(|row| match row {
            NeedRow::One { key, need } => self.line(arranged, &key, |_| Beside {
                need: Some(need.into()),
                ..Beside::default()
            }),
            NeedRow::Several {
                kind,
                title,
                need,
                count,
                of,
            } => Some(Line {
                key: LineKey::KindInNeed {
                    id: kind.clone(),
                    need: need.into(),
                },
                shows: Shows::Kind(Arc::new(KindCard {
                    icon: self.icon_of(&kind),
                    id: kind,
                    title: ours(&title),
                    below: Some(Below::Ours(shared::several(language, need, count, of))),
                    count: None,
                    need: Some(need.into()),
                })),
            }),
        }));
        if !page.running.is_empty() {
            lines.push(heading(Heading::Running, shared::running(language)));
        }
        lines.extend(page.running.into_iter().filter_map(|row| match row {
            RunRow::One { key } => self.line(arranged, &key, |made| Beside {
                below: short_line(made),
                ..Beside::default()
            }),
            RunRow::Kind {
                kind,
                title,
                says,
                count,
            } => Some(Line {
                key: LineKey::Kind(kind.clone()),
                shows: Shows::Kind(Arc::new(KindCard {
                    icon: self.icon_of(&kind),
                    id: kind,
                    title: ours(&title),
                    below: says.map(|says| match says {
                        KindSays::Line(words) => Below::Theirs(ours(&words)),
                        KindSays::Next(when) => {
                            Below::Ours(shared::next(language, when, &reader.zone))
                        }
                    }),
                    count: Some(counted(count)),
                    need: None,
                })),
            }),
        }));
        let links = Links {
            paused: (page.paused > 0).then(|| PausedLink {
                label: shared::paused_list(language),
                count: counted(page.paused),
            }),
            removed: (self.count_removed() > 0).then(|| shared::removed_list(language)),
            can_set_up: shared::can_set_up(language),
        };
        Page {
            lines,
            head: Head::All { links: Some(links) },
            left_out: page.left_out,
            turns_at: page.changes_at,
        }
    }

    /// The picture of a kind: that of its template, and else of the first automation that has one.
    fn icon_of(&self, kind: &Arc<str>) -> Option<Arc<str>> {
        let templates = self
            .lanes
            .iter()
            .filter_map(|lane| lane.templates.list.as_ref()?.get(kind));
        let rows = self.lanes.iter().filter_map(|lane| lane.list.as_ref());
        let mut rows = rows.flat_map(|list| list.rows.values());
        (templates
            .filter_map(|template| template.icon.clone())
            .next())
        .or_else(|| rows.find_map(|row| row.icon.clone().filter(|_| kind_of(row) == Some(kind))))
    }

    fn kind_page(&self, arranged: &Arranged, id: &Arc<str>, asked: &Asked, reader: Reader) -> Page {
        let language = reader.language;
        let Some(page) = (arranged.all).kind_page(id, asked, reader.now.real, &reader.zone) else {
            return Page::new(Vec::new(), Head::Kind(None));
        };
        let mut lines: Vec<Line> = (page.needs.iter())
            .filter_map(|key| {
                self.line(arranged, key, |made| Beside {
                    need: need_of(made),
                    below: own_words(made, &page.title),
                    end: None,
                })
            })
            .collect();
        match page.others {
            Others::ByName(keys) => lines.extend(keys.iter().filter_map(|key| {
                self.line(arranged, key, |made| Beside {
                    end: (made.card.last_run.as_ref()).map(|run| AtEnd::Ran { at: run.at }),
                    below: own_words(made, &page.title),
                    need: None,
                })
            })),
            Others::ByDay {
                today,
                tomorrow,
                later,
            } => {
                for (day, words, all) in [
                    (Heading::Today, shared::today_heading(language), today),
                    (
                        Heading::Tomorrow,
                        shared::tomorrow_heading(language),
                        tomorrow,
                    ),
                    (Heading::Later, shared::later_heading(language), later),
                ] {
                    if !all.is_empty() {
                        lines.push(heading(day, words));
                    }
                    lines.extend(all.iter().filter_map(|due| {
                        self.line(arranged, &due.key, |made| Beside {
                            end: Some(AtEnd::Says(shared::moment(
                                language,
                                due.when,
                                &reader.zone,
                            ))),
                            below: own_words(made, &page.title),
                            need: None,
                        })
                    }));
                }
            }
        }
        if !page.paused.is_empty() {
            lines.push(heading(Heading::Paused, shared::paused_heading(language)));
        }
        let paused = page.paused.iter();
        lines.extend(paused.filter_map(|key| {
            self.line(arranged, key, |made| Beside {
                below: own_words(made, &page.title),
                ..Beside::default()
            })
        }));
        let (does, is_whole) = match &page.about {
            Some(automations_page::About::Purpose(words)) => (Some(ours(words)), true),
            Some(automations_page::About::Line(words)) => (Some(ours(words)), false),
            None => (None, false),
        };
        Page {
            lines,
            head: Head::Kind(Some(Arc::new(KindHead {
                title: ours(&page.title),
                does,
                is_whole,
            }))),
            left_out: page.left_out,
            turns_at: page.changes_at,
        }
    }

    fn paused_page(&self, arranged: &Arranged, asked: &Asked, reader: Reader) -> Page {
        let page = arranged.all.paused_page(asked);
        // Many of one kind would say the same long line one below the other, so its name stands there.
        let mut titles: HashMap<Arc<str>, Option<TheirWords>> = HashMap::new();
        let mut lines = Vec::new();
        for key in &page.paused {
            let Some(kind) = self
                .made_of(arranged, key)
                .map(|made| made.its.kind.as_ref())
            else {
                continue;
            };
            let title = kind.and_then(|kind| {
                let title = || {
                    let page = arranged.all.kind_page(
                        &kind.id,
                        &Asked::default(),
                        reader.now.real,
                        &reader.zone,
                    );
                    page.map(|page| ours(&page.title))
                };
                titles.entry(kind.id.clone()).or_insert_with(title).clone()
            });
            lines.extend(self.line(arranged, key, |made| Beside {
                below: title.or_else(|| short_line(made)),
                ..Beside::default()
            }));
        }
        Page {
            left_out: page.left_out,
            ..Page::new(
                lines,
                Head::Paused {
                    title: shared::paused_list(reader.language),
                },
            )
        }
    }

    /// How many were removed on all computers, as far as they have said it.
    fn count_removed(&self) -> u32 {
        (self.lanes.iter())
            .filter_map(|lane| lane.list.as_ref()?.removed)
            .fold(0, u32::saturating_add)
    }

    /// Each automation that waits for a restore review, with what its computer said about it. No card is made for it, and it's the same
    /// whatever is looked at.
    pub fn held_for_review(&self) -> Vec<(AutomationKey, automation_review::Row)> {
        let of = |lane: &Lane| {
            let computer = lane.computer.key.clone();
            let rows = lane.list.iter().flat_map(|list| list.rows.values());
            let held = rows.filter_map(|row| {
                let key = AutomationKey {
                    computer: computer.clone(),
                    id: row.id.clone(),
                };
                Some((key, row.restore.clone()?))
            });
            held.collect::<Vec<_>>()
        };
        self.lanes.iter().flat_map(of).collect()
    }

    /// The automations that are for this Fonso: for it alone, for every Fonso of its computer, or for its workspace.
    pub fn reaching(&mut self, fonso: &FonsoId) -> Reaching {
        self.arranged();
        let mut all = Vec::new();
        let mut may_reach = 0;
        for lane in &self.lanes {
            for row in lane.list.iter().flat_map(|list| list.rows.values()) {
                let key = AutomationKey {
                    computer: lane.computer.key.clone(),
                    id: row.id.clone(),
                };
                match self.reaches(lane, row, fonso) {
                    Some(true) => all.extend(self.cards.last(&key)),
                    None => may_reach += 1,
                    Some(false) => {}
                }
            }
        }
        // The computers are in the order of pairing already, and the automations of each by their ids.
        all.sort_by_cached_key(|made| folded(made.its.name.as_str()));
        Reaching {
            cards: all.into_iter().map(|made| made.card.clone()).collect(),
            may_reach,
        }
    }

    /// The templates of all computers, each once, with everything that has its name.
    fn templates(&self) -> Vec<(TemplateCard, Arc<Template>)> {
        let mut names: HashMap<&Arc<str>, Vec<(usize, &Arc<Template>)>> = HashMap::new();
        for (index, lane) in self.lanes.iter().enumerate() {
            for (name, template) in lane.templates.list.iter().flatten() {
                names.entry(name).or_default().push((index, template));
            }
        }
        let card = |all: Vec<(usize, &Arc<Template>)>| {
            // The newest version says what it's about, and of the same version the first computer's.
            let newest = (all.iter())
                .max_by_key(|(lane, template)| (template.version, std::cmp::Reverse(*lane)))?
                .1;
            let is_on_one = all.len() == 1 && self.lanes.len() > 1;
            let card = TemplateCard {
                key: newest.name.clone(),
                title: (newest.title.clone()).unwrap_or_else(|| TheirWords(newest.name.clone())),
                icon: newest.icon.clone(),
                does: newest.purpose.clone(),
                makers: newest.makers.clone(),
                made: (all.iter()).fold(0, |sum, (_, one)| sum.saturating_add(one.copies)),
                version: newest.version,
                computer: is_on_one.then(|| self.lanes[all[0].0].name.clone()),
            };
            Some((card, newest.clone()))
        };
        let mut all: Vec<_> = names.into_values().filter_map(card).collect();
        all.sort_by_cached_key(|(card, _)| (folded(card.title.as_str()), card.key.clone()));
        all
    }

    fn found_templates(&self, words: &[&str]) -> Vec<Line> {
        let line = |(card, _): (TemplateCard, Arc<Template>)| {
            let mut search = folded(card.title.as_str());
            let mut add = |text: &str| {
                search.push('\n');
                search.push_str(&folded(text));
            };
            add(&card.key);
            (card.does.iter()).for_each(|does| add(does.as_str()));
            if let Makers::Personas(personas) = &card.makers {
                for persona in personas.iter() {
                    add((persona.title.as_ref()).map_or(&*persona.id, TheirWords::as_str));
                }
            }
            let marks = Marks {
                name: marks_in(&card.title, words),
                does: (card.does.as_ref()).map_or_else(Arc::default, |does| marks_in(does, words)),
            };
            (words.iter())
                .all(|word| search.contains(word))
                .then(|| Line {
                    key: LineKey::Template(card.key.clone()),
                    shows: Shows::Template(Arc::new(card), Arc::new(marks)),
                })
        };
        self.templates().into_iter().filter_map(line).collect()
    }

    fn template_page(&mut self, name: &Arc<str>) -> (Vec<Line>, Head) {
        self.arranged();
        let is_of_it = |row: &HeldRow| {
            let package = row.persona.as_ref().map(|persona| &persona.package);
            row.template.as_ref().or(package) == Some(name) || kind_of(row) == Some(name)
        };
        let mut copies: Vec<(usize, &Arc<HeldRow>, &Made)> = Vec::new();
        for (index, lane) in self.lanes.iter().enumerate() {
            let rows = lane.list.iter().flat_map(|list| list.rows.values());
            copies.extend(rows.filter(|row| is_of_it(row)).filter_map(|row| {
                let key = AutomationKey {
                    computer: lane.computer.key.clone(),
                    id: row.id.clone(),
                };
                Some((index, row, self.cards.last(&key)?))
            }));
        }
        // Nearly always all of them are of the kind with this name. An older computer can still call them by another one.
        let mut kinds: HashMap<&Arc<str>, usize> = HashMap::new();
        for kind in copies.iter().filter_map(|(_, row, _)| kind_of(row)) {
            *kinds.entry(kind).or_default() += 1;
        }
        let kind = (kinds.into_iter())
            .max_by_key(|(kind, count)| (*count, std::cmp::Reverse(*kind)))
            .map(|(kind, _)| kind.clone());
        // No computer says when a copy was made. The last run comes nearest, and before the first run the next moment.
        copies.sort_by_key(|(lane, row, _)| {
            let ran = row.last_run.as_ref().map(|run| run.at);
            let next = row.runs_once_at.filter(|_| ran.is_none());
            (
                std::cmp::Reverse(ran),
                next.is_none(),
                next,
                row.id.clone(),
                *lane,
            )
        });
        let newest = copies.iter().take(limits::NEWEST);
        let line = |(_, _, made): &(usize, &Arc<HeldRow>, &Made)| {
            let ran = made.card.last_run.as_ref();
            let beside = Beside {
                end: ran.map(|run| AtEnd::Ran { at: run.at }),
                ..Beside::default()
            };
            Line {
                key: LineKey::Automation(made.card.key.clone()),
                shows: Shows::Automation(made.card.clone(), Arc::new(beside)),
            }
        };
        let lines = newest.map(line).collect();
        let mut templates = self.templates().into_iter();
        let page = templates
            .find(|(card, _)| card.key == *name)
            .map(|(card, template)| {
                Arc::new(TemplatePage {
                    card: Arc::new(card),
                    asks_for: template.asks_for.clone(),
                    kind: kind.clone(),
                })
            });
        (lines, Head::Template(page))
    }

    fn removed(&mut self) -> Vec<Line> {
        let mut lines = Vec::new();
        for index in 0..self.lanes.len() {
            let lane = &self.lanes[index];
            let count_there = lane.list.as_ref().and_then(|list| list.removed);
            let (total, more) = lane.removed.shown(count_there);
            let rows = lane.removed.rows.clone();
            // What isn't known has a note.
            let is_silent = lane.list.is_none() && rows.is_empty();
            let has_none = total.unwrap_or(0) == 0 && rows.is_empty() && more != More::NotRead;
            if is_silent || has_none {
                continue;
            }
            let on = RemovedOn {
                computer: lane.name.clone(),
                total,
                here: count(rows.len()),
                more,
            };
            let computer = lane.computer.key.clone();
            lines.push(Line {
                key: LineKey::Computer(computer.clone()),
                shows: Shows::Removed(Arc::new(on)),
            });
            for row in &rows {
                let key = AutomationKey {
                    computer: computer.clone(),
                    id: row.id.clone(),
                };
                if let Some(card) = self.card(&key, row) {
                    lines.push(Line {
                        key: LineKey::Automation(key),
                        shows: Shows::Automation(card, Arc::default()),
                    });
                }
            }
        }
        lines
    }

    /// The oldest moment on the steady clock of those that answer and that no watch keeps right.
    fn checked_at(&self) -> Option<phone_merge::Millis> {
        let is_old =
            |lane: &&Lane| lane.trouble.is_none() && !lane.is_watched() && !is_silent(lane);
        let old = self.lanes.iter().filter(is_old);
        old.filter_map(|lane| lane.checked_at.map(|at| at.steady))
            .min()
    }

    /// What isn't known of the computers' lists.
    pub fn notes(&self) -> Vec<Note> {
        self.notes_about(false)
    }

    fn notes_about(&self, is_about_templates: bool) -> Vec<Note> {
        let mut notes = Vec::new();
        for lane in &self.lanes {
            let computer = || lane.name.clone();
            match &lane.trouble {
                Some(Trouble::NotAllowed(why)) => {
                    notes.push(Note::NotAllowed {
                        computer: computer(),
                        why: why.clone(),
                    });
                }
                _ if lane.offers_no_list() => notes.push(Note::NotOffered {
                    computer: computer(),
                }),
                trouble if trouble.is_some() || is_silent(lane) => {
                    let since = lane
                        .checked_at
                        .filter(|_| lane.list.is_some())
                        .map(|at| at.real);
                    notes.push(Note::Silent {
                        computer: computer(),
                        since,
                    });
                }
                _ if lane.list.is_none() => notes.push(Note::NotYetRead {
                    computer: computer(),
                }),
                _ => {}
            }
            let unreadable = lane.list.as_ref().map_or(0, |list| list.unreadable());
            if unreadable > 0 && !is_about_templates {
                notes.push(Note::Unreadable {
                    computer: computer(),
                    count: unreadable,
                });
            }
            if is_about_templates {
                let has_none = lane.templates.is_refused
                    || lane.templates.cant_be_read()
                    || lane.is_here() && !lane.offers().templates && !lane.offers_no_list();
                if has_none && !lane.is_refused() {
                    notes.push(Note::NoTemplates {
                        computer: computer(),
                    });
                }
                if lane.templates.unreadable > 0 {
                    notes.push(Note::TemplatesUnreadable {
                        computer: computer(),
                        count: lane.templates.unreadable,
                    });
                }
            }
        }
        notes
    }

    /// `None` if the page isn't really empty: something lies behind its links, or waits in the review whose card stands there.
    fn why_empty(&self, view: &View, page: &Page, language: Language) -> Option<Empty> {
        let is_about_templates = matches!(view, View::Templates { .. } | View::Template(_));
        let has_something = |lane: &Lane| {
            if is_about_templates {
                (lane.templates.list.as_ref()).is_some_and(|list| !list.is_empty())
            } else {
                (lane.list.as_ref()).is_some_and(|list| !list.rows.is_empty())
            }
        };
        // Whether this computer has told everything.
        let is_read = |lane: &Lane| {
            let is_right = lane.trouble.is_none() && !is_silent(lane);
            let is_whole = if is_about_templates {
                lane.templates.list.is_some() && lane.templates.unreadable == 0
            } else {
                (lane.list.as_ref()).is_some_and(|list| list.unreadable() == 0)
            };
            is_right && is_whole
        };
        let may_come = |lane: &Lane| {
            let is_missing = if is_about_templates {
                lane.templates.list.is_none()
                    && !lane.templates.is_refused
                    && !lane.templates.cant_be_read()
                    && (!lane.is_here() || lane.offers().templates)
            } else {
                lane.list.is_none() && !lane.offers_no_list()
            };
            is_missing && lane.trouble.is_none() && !is_silent(lane)
        };
        let is_searched_for = match view {
            View::Templates { search } => !search.trim().is_empty(),
            _ => page.left_out.search > 0,
        };
        if self.lanes.iter().any(may_come) {
            return Some(Empty::Reading);
        }
        if is_searched_for && self.lanes.iter().any(has_something) {
            return Some(Empty::NoHits);
        }
        if page.left_out.filter > 0 {
            return Some(Empty::Hidden);
        }
        let is_first = matches!(view, View::All { .. });
        if is_first && self.lanes.iter().any(has_something) {
            return None;
        }
        if !self.lanes.iter().all(is_read) {
            return Some(Empty::NotKnown);
        }
        match is_first {
            true if self.count_removed() > 0 => None,
            true => Some(Empty::NothingYet(shared::nothing_yet(language))),
            false => Some(Empty::Nothing),
        }
    }
}

/// What one that stands among those that need the person needs. The page of a kind says only that it does.
fn need_of(made: &Made) -> Option<crate::rows::Need> {
    let its = &made.its;
    let has_failed = its.last_run.is_some_and(|run| run.failed);
    let need = match its.stands {
        automations_page::Stands::Off(need) => Some(need),
        _ => its
            .needs
            .or(has_failed.then_some(automations_page::Need::RunFailed)),
    };
    need.map(Into::into)
}

pub(crate) fn is_silent(lane: &Lane) -> bool {
    lane.reach == crate::automations::Reach::Silent
}
