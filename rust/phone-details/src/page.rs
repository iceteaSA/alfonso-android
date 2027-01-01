//! From what is held to the finished pages.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    sync::Arc,
};

use phone_board::OwnWords;
use phone_merge::{Millis, QuestionId};

use crate::{
    asking::Tab,
    details::{Copy, Details},
    joined::{Joined, Key, Slot},
    reply::Counts,
    rows::{
        AsksPage, Card, ClosedAsk, Doing, First, How, KindChoice, Older, TimelinePage, WaitRetry,
        WaitingForLaunch, WholeRequest, WorkKey, WorkKind, WorkPage, WorkRow, WorkTime,
    },
    tree::{self, Placed},
    work::{Listed, Work},
};

impl Details {
    /// The list of the work, as it is now. Nothing in it changes by itself but the times that count up.
    pub fn work(&self) -> WorkPage {
        self.work_in(None, 0)
    }

    /// Draws the work with the app's current names and language.
    pub fn work_in(&self, view: Option<&phone_causes::View<'_>>, real: Millis) -> WorkPage {
        let now = &self.top.now;
        let days = self.days();
        let others = self.others().into_iter().map(|placed| WorkRow {
            day: days.get(placed.brought_by).copied().flatten(),
            ..row(
                &placed.work,
                self.doing(&placed.work),
                placed.below,
                placed.of,
                view,
            )
        });
        let unreadable: HashSet<(u64, usize)> =
            (self.work.unreadable().chain(now.unreadable.iter().copied())).collect();
        let whole = (self.top.asked > 0).then(|| self.top.covers(self.chosen.as_ref()));
        let total = |counts: &Counts| counts.values().copied().fold(0u32, u32::saturating_add);
        let count = |counts: Option<&Counts>, rows: &[Arc<Work>]| match counts {
            Some(counts) => Some(match &self.chosen {
                Some(kind) => counts.get(kind).copied().unwrap_or(0),
                None => total(counts),
            }),
            None => (whole == Some(true)).then(|| crate::count(rows.len())),
        };
        let runs = match &now.running_counts {
            Some(counts) => Some(total(counts)),
            None => count(None, &now.running).filter(|_| self.chosen.is_none()),
        };
        let waiting = now.waiting.as_deref().unwrap_or_default();
        let waiting_counts = now.waiting.as_ref().and(now.waiting_counts.as_ref());
        WorkPage {
            first: self.first(Tab::Work, &self.work),
            kinds: self.kinds(waiting_counts),
            chosen: self.chosen.clone(),
            runs,
            active: runs.map(|n| n.saturating_add(waiting_counts.map_or(0, total))),
            running: listed(&now.running, Listed::Running),
            running_count: count(now.running_counts.as_ref(), &now.running),
            waiting: placed(waiting)
                .into_iter()
                .map(|placed| {
                    let mut row = row(&placed.work, Doing::Waiting, placed.below, placed.of, view);
                    if let Some(wait) = &placed.work.launch_wait {
                        row.time = wait.since.map_or(WorkTime::Unknown, WorkTime::InState);
                        row.launch_wait = Some(WaitingForLaunch {
                            reasons: wait
                                .causes
                                .as_ref()
                                .zip(view)
                                .map_or_else(Vec::new, |(causes, view)| {
                                    causes.launch_wait_sentences(view)
                                }),
                            next_try: wait.next_try_at.zip(view).and_then(|(at, view)| {
                                let words = phone_causes::next_try(view.language, Some(at), real)?;
                                Some(WaitRetry { at, words })
                            }),
                        });
                    }
                    row
                })
                .collect(),
            waiting_count: count(waiting_counts, waiting),
            paused: listed(&now.paused, Listed::Paused),
            paused_count: count(now.paused_counts.as_ref(), &now.paused),
            others: others.collect(),
            older: self.older_of(Tab::Work, &self.work),
            unreadable: crate::count(unreadable.len()),
        }
    }

    /// The list of closed questions, as it is now. The open ones are on the home page's list for all Fonsos.
    pub fn asks(&self) -> AsksPage {
        self.asks_excluding_open(&BTreeSet::new())
    }

    /// The pending list is read separately from the history. Don't show its questions twice, but keep the history's cursor.
    pub fn asks_excluding_open(&self, open: &BTreeSet<QuestionId>) -> AsksPage {
        AsksPage {
            first: self.first(Tab::Asks, &self.asks),
            closed: self
                .asks
                .rows()
                .filter(|row| !open.contains(&row.id))
                .cloned()
                .collect(),
            older: self.older_of(Tab::Asks, &self.asks),
            unreadable: crate::count(self.asks.unreadable().count()),
        }
    }

    /// The list of what has happened on the board, as it is now.
    pub fn timeline(&self) -> TimelinePage {
        TimelinePage {
            first: self.first(Tab::Timeline, &self.timeline),
            events: self.timeline.rows().cloned().collect(),
            older: self.older_of(Tab::Timeline, &self.timeline),
            unreadable: crate::count(self.timeline.unreadable().count()),
        }
    }

    /// Everything about one work, or `None` if it isn't here any more.
    pub fn card(&self, key: &WorkKey) -> Option<Card> {
        self.card_in(key, None)
    }

    /// Draws the card with the app's current names and language.
    pub fn card_in(&self, key: &WorkKey, view: Option<&phone_causes::View<'_>>) -> Option<Card> {
        let (work, doing) = match self.top.get(key) {
            Some((listed, work)) => (work, work.doing(*listed)),
            None => {
                let work = &self.copies.get(key)?.work;
                (work, self.doing(work))
            }
        };
        let of = work.parent.as_ref().and_then(|(_, title)| title.clone());
        let mut row = row(work, doing, 0, of, view);
        if let Some((Listed::Waiting, work)) = self.top.get(key) {
            row.time = work
                .launch_wait
                .as_ref()
                .and_then(|wait| wait.since)
                .map_or(WorkTime::Unknown, WorkTime::InState);
        }
        Some(Card {
            request: match self.requests.get(key) {
                Some(Some(words)) if Some(words) != work.title.as_ref() => {
                    WholeRequest::Words(words.clone())
                }
                Some(_) => WholeRequest::Nothing,
                None if self.is_one_on_its_way(key) => WholeRequest::Reading,
                None => WholeRequest::NotRead,
            },
            effort: work.worker.effort.clone(),
            transcript: row.transcript.clone(),
            sessions: work.sessions.clone(),
            execution: work.controls_execution(),
            campaign_step: work
                .parent
                .as_ref()
                .is_some_and(|(key, _)| key.kind == WorkKind::Campaign),
            row,
        })
    }

    /// Everything that has a [card](Self::card) now, in no order.
    pub fn works(&self) -> impl Iterator<Item = &WorkKey> {
        self.top.keys().chain(self.copies.keys())
    }

    /// One closed question, with its whole text and answer, or `None` if it isn't here any more.
    pub fn closed_ask(&self, id: &QuestionId) -> Option<Arc<ClosedAsk>> {
        self.asks.rows().find(|ask| ask.id == *id).cloned()
    }

    /// The dated work, in the order the computer gave it.
    fn listed_others(&self) -> impl Iterator<Item = &Copy> {
        self.work.slots.iter().filter_map(|slot| self.other(slot))
    }

    fn other(&self, slot: &Slot<WorkKey, ()>) -> Option<&Copy> {
        match &slot.key {
            Key::Row(key) if !self.top.has(key) => self.copies.get(key),
            _ => None,
        }
    }

    /// The same as trees. A work that stands on top isn't drawn here once more, also when it has started one of these.
    pub(crate) fn others(&self) -> Vec<Placed> {
        let listed: Vec<Arc<Work>> = (self.listed_others())
            .map(|copy| copy.work.clone())
            .collect();
        tree::trees(&listed, |key| {
            let copy = self.copies.get(key).filter(|_| !self.top.has(key))?;
            Some(copy.work.clone())
        })
    }

    /// The day of each of [`listed_others`](Self::listed_others). It never rises on the way down.
    fn days(&self) -> Vec<Option<Millis>> {
        let mut last = Millis::MAX;
        let mut days: Vec<Option<Millis>> = (self.work.slots.iter())
            .map(|slot| {
                last = last.min(slot.at?);
                Some(last)
            })
            .collect();
        // Work without a beginning has its place in the order all the same, before the next one that has one.
        let mut below = None;
        for day in days.iter_mut().rev() {
            *day = day.or(below);
            below = *day;
        }
        let slots = self.work.slots.iter().zip(days);
        (slots.filter(|(slot, _)| self.other(slot).is_some()))
            .map(|(_, day)| day)
            .collect()
    }

    /// How a work stands when it isn't in a current list above the days.
    fn doing(&self, work: &Work) -> Doing {
        let copy = self.copies.get(&work.key);
        if copy.is_some_and(|copy| copy.is_lost) {
            return Doing::Unknown;
        }
        let is_from_the_same_answer = copy.is_some_and(|copy| copy.asked == self.top.asked);
        let would_be_there = self.top.covers(Some(&work.key.kind));
        work.doing(if is_from_the_same_answer && !would_be_there {
            Listed::CannotSay
        } else {
            Listed::No
        })
    }

    fn first<K, T>(&self, tab: Tab, list: &Joined<K, T>) -> First {
        if list.is_known {
            First::Read
        } else if self.is_newest_on_its_way(tab) {
            First::Reading
        } else {
            First::NotRead
        }
    }

    fn older_of<K, T>(&self, tab: Tab, list: &Joined<K, T>) -> Older {
        if self.is_older_on_its_way(tab) || (list.anew && self.is_newest_on_its_way(tab)) {
            Older::Reading
        } else if list.anew {
            Older::Unknown
        } else if list.cursor.is_some() {
            Older::More
        } else {
            Older::Nothing
        }
    }

    fn kinds(&self, waiting: Option<&Counts>) -> Vec<KindChoice> {
        let now = &self.top.now;
        let mut kinds: BTreeSet<&WorkKind> = match &now.counts {
            Some(counts) => counts.keys().collect(),
            None => {
                let on_top = now
                    .running
                    .iter()
                    .chain(&now.paused)
                    .chain(now.waiting.iter().flatten());
                let listed = self.listed_others().map(|copy| &copy.work);
                listed.chain(on_top).map(|work| &work.key.kind).collect()
            }
        };
        kinds.extend(now.waiting.iter().flatten().map(|work| &work.key.kind));
        kinds.extend(waiting.into_iter().flat_map(|counts| counts.keys()));
        // Whoever has chosen one has to find the way back.
        kinds.extend(&self.chosen);
        if kinds.len() < 2 && self.chosen.is_none() {
            return Vec::new();
        }
        let running = now.running_counts.as_ref();
        (kinds.into_iter())
            .map(|kind| KindChoice {
                active: running.map(|counts| {
                    counts.get(kind).copied().unwrap_or(0).saturating_add(
                        waiting
                            .and_then(|counts| counts.get(kind).copied())
                            .unwrap_or(0),
                    )
                }),
                kind: kind.clone(),
            })
            .collect()
    }
}

/// A parent in another section does not acquire the state of its child just by being drawn above it.
fn placed(works: &[Arc<Work>]) -> Vec<Placed> {
    let by_key: HashMap<&WorkKey, &Arc<Work>> =
        works.iter().map(|work| (&work.key, work)).collect();
    let find = |key: &WorkKey| by_key.get(key).copied().cloned();
    tree::trees(works, find)
}

fn listed(works: &[Arc<Work>], listed: Listed) -> Vec<WorkRow> {
    (placed(works).into_iter())
        .map(|placed| {
            row(
                &placed.work,
                placed.work.doing(listed),
                placed.below,
                placed.of,
                None,
            )
        })
        .collect()
}

fn row(
    work: &Work,
    doing: Doing,
    below: u8,
    of: Option<OwnWords>,
    view: Option<&phone_causes::View<'_>>,
) -> WorkRow {
    let failed = doing == Doing::Ended(How::Failed);
    let trouble = || {
        work.causes
            .as_ref()?
            .show_failed_work(view?, work.failure.as_ref().map(OwnWords::as_str))
    };
    WorkRow {
        key: work.key.clone(),
        title: work.title.clone(),
        time: work.time(&doing),
        failure: match doing {
            Doing::Ended(How::Failed) => work.failure.clone(),
            _ => None,
        },
        trouble: if failed { trouble() } else { None },
        doing,
        model: work.worker.model.clone(),
        score: work.score,
        below,
        of,
        transcript: work.worker.transcript.clone(),
        can_open: work.can_open(),
        day: None,
        launch_wait: None,
    }
}
