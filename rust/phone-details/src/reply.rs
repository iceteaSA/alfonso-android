//! An answer to `agent.details` or `work.row`, read once.

use std::{
    collections::{BTreeMap, HashMap, HashSet, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
    sync::Arc,
};

use alfonso_chat::transcript::FonsoPaused;
use phone_merge::{Millis, QuestionId};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::{
    events::{self, Read},
    joined::{Key, Sent, Slot},
    json::{Member, Members, Unexpected},
    rows::{ClosedAsk, Event, WorkKey, WorkKind},
    work::{Told, Work},
};

pub(crate) struct Reply {
    /// The rows themselves are in [`works`](Self::works).
    pub work: Sent<WorkKey, ()>,
    pub asks: Sent<QuestionId, Arc<ClosedAsk>>,
    pub timeline: Sent<Arc<str>, Arc<Event>>,
    /// All work of the page, and the work that has started some of it.
    pub works: Vec<Arc<Work>>,
    /// The lists of current work, with their numbers. Later pages of the work can omit them.
    pub now: Option<Now>,
    pub turn_paused: Option<FonsoPaused>,
    /// What the answer says about whole requests.
    pub requests: Vec<(WorkKey, Told)>,
}

/// What runs, waits to start or is paused at one moment, and the numbers of the same moment.
#[derive(Clone, Debug, Default)]
pub(crate) struct Now {
    pub running: Vec<Arc<Work>>,
    pub paused: Vec<Arc<Work>>,
    pub waiting: Option<Vec<Arc<Work>>>,
    /// There may be more than the lists name.
    pub is_cut: bool,
    pub counts: Option<Counts>,
    pub running_counts: Option<Counts>,
    pub paused_counts: Option<Counts>,
    pub waiting_counts: Option<Counts>,
    /// As in [`Key::Unreadable`].
    pub unreadable: Vec<(u64, usize)>,
}

pub(crate) type Counts = BTreeMap<WorkKind, u32>;

/// Reads an answer to `agent.details`. `newest_work` says that the question didn't ask for older work.
pub(crate) fn details(answer: &[u8], newest_work: bool) -> Result<Reply, Unexpected> {
    let from = Members::of_answer(answer)?;
    let mut requests = Vec::new();
    let mut works = Vec::new();

    let mut work = Vec::new();
    for (key, at, one) in read_works(&list(&from, "work")?, &mut requests) {
        work.push(Slot {
            key,
            at,
            row: one.as_ref().map(|_| ()),
        });
        works.extend(one);
    }
    let now =
        (newest_work || from.list("running").is_some()).then(|| now(&from, &works, &mut requests));
    let parents = from.list("parents").unwrap_or_default();
    works.extend(read_works(&parents, &mut requests).filter_map(|(_, _, one)| one));

    let timeline = (from.object("timeline"))
        .ok_or_else(|| Unexpected::new("the object `timeline` is missing or not an object"))?;
    Ok(Reply {
        work: Sent {
            slots: work,
            cursor: cursor(&from, "workCursor")?,
        },
        asks: Sent {
            slots: slots(&list(&from, "closedAsks")?, |one| {
                let ask = events::closed_ask(one)?;
                Some((ask.id.clone(), ask.closed_at, Some(Arc::new(ask))))
            }),
            cursor: cursor(&from, "asksCursor")?,
        },
        timeline: Sent {
            slots: slots(&list(&timeline, "events")?, |one| {
                match events::event(one) {
                    Read::Event(event) => {
                        Some((event.id.clone(), Some(event.at), Some(Arc::new(event))))
                    }
                    Read::New { id, at } => Some((id.into(), at, None)),
                    Read::Unreadable => None,
                }
            }),
            cursor: cursor(&timeline, "nextCursor")?,
        },
        works,
        now,
        turn_paused: from
            .read::<Value>("turn_paused")
            .as_ref()
            .and_then(FonsoPaused::read),
        requests,
    })
}

/// Reads an answer to `work.row`.
pub(crate) fn one_work(answer: &[u8]) -> Result<(Work, Told), Unexpected> {
    let from = Members::of_answer(answer)?;
    let work = Work::read(&from).ok_or_else(|| Unexpected::new("no `kind` or no `id`"))?;
    Ok((work, Work::request(&from)))
}

/// A list without which the page can't be shown. An empty one would say that there is nothing.
fn list<'a>(from: &Members<'a>, name: &str) -> Result<Vec<&'a RawValue>, Unexpected> {
    (from.list(name))
        .ok_or_else(|| Unexpected::new(format!("the list `{name}` is missing or not a list")))
}

/// Without a readable cursor, nobody could say whether this is the end of the history.
fn cursor(from: &Members<'_>, name: &str) -> Result<Option<Arc<str>>, Unexpected> {
    match from.get(name) {
        Member::Absent => Ok(None),
        _ => match from.text(name) {
            Some(cursor) => Ok(Some(cursor.into())),
            None => Err(Unexpected::new(format!("`{name}` is there and not a text"))),
        },
    }
}

fn now(from: &Members<'_>, works: &[Arc<Work>], requests: &mut Vec<(WorkKey, Told)>) -> Now {
    let mut now = Now {
        counts: counts(from, "workCounts"),
        running_counts: counts(from, "runningCounts"),
        paused_counts: counts(from, "pausedCounts"),
        waiting_counts: counts(from, "waitingCounts"),
        is_cut: from.is_true("runningTruncated") || from.is_true("pausedTruncated"),
        ..Now::default()
    };
    let mut read = |name: &str, itself: &str| match from.list(name) {
        Some(sent) => (read_works(&sent, requests))
            .filter_map(|(key, _, one)| {
                if let Key::Unreadable(bytes, number) = key {
                    now.unreadable.push((bytes, number));
                }
                one
            })
            .collect(),
        // A computer that is older than these lists. What the work says of itself comes from the same answer here.
        None => {
            now.is_cut = true;
            let mut listed = works.to_vec();
            listed.retain(|work| work.says_itself(itself));
            listed
        }
    };
    let paused: Vec<Arc<Work>> = read("paused", "paused");
    let mut running: Vec<Arc<Work>> = read("running", "running");
    let is_paused: HashSet<&WorkKey> = paused.iter().map(|work| &work.key).collect();
    running.retain(|work| !is_paused.contains(&work.key));
    now.waiting = from.list("waiting").map(|sent| {
        read_works(&sent, requests)
            .filter_map(|(key, _, work)| {
                if let Key::Unreadable(bytes, number) = key {
                    now.unreadable.push((bytes, number));
                }
                work.filter(|work| work.launch_wait.is_some())
            })
            .collect()
    });
    if let Some(waiting) = &now.waiting {
        now.waiting_counts.get_or_insert_with(|| {
            let mut counts = Counts::new();
            for work in waiting {
                *counts.entry(work.key.kind.clone()).or_default() += 1;
            }
            counts
        });
    }
    now.running = running;
    now.paused = paused;
    now
}

fn counts(from: &Members<'_>, name: &str) -> Option<Counts> {
    let counts = from.object(name)?;
    let read = |kind: &str| Some((WorkKind::of(kind), counts.read(kind)?));
    let mut all: Counts = counts.names().filter_map(read).collect();
    all.retain(|_, count| *count > 0);
    Some(all)
}

type ReadWork = (Key<WorkKey>, Option<Millis>, Option<Arc<Work>>);

fn read_works(
    sent: &[&RawValue],
    requests: &mut Vec<(WorkKey, Told)>,
) -> impl Iterator<Item = ReadWork> + use<> {
    let slots = slots(sent, |one| {
        let work = Work::read(one)?;
        Some((
            work.key.clone(),
            work.worker.began,
            Some((Arc::new(work), Work::request(one))),
        ))
    });
    let read = slots.into_iter().map(|slot| {
        let one = slot.row.map(|(work, request)| {
            requests.push((work.key.clone(), request));
            work
        });
        (slot.key, slot.at, one)
    });
    read.collect::<Vec<_>>().into_iter()
}

/// Reads a list one by one. What can't be read keeps its place and is counted there. So does a second row with the same key:
/// a list on the screen knows its rows by their keys.
fn slots<K: Clone + Eq + Hash, T>(
    sent: &[&RawValue],
    read: impl Fn(&Members<'_>) -> Option<(K, Option<Millis>, Option<T>)>,
) -> Vec<Slot<K, T>> {
    let mut seen = HashSet::new();
    let mut unreadable: HashMap<u64, usize> = HashMap::new();
    let one = |raw: &&RawValue| match Members::of(raw).and_then(|one| read(&one)) {
        Some((key, at, row)) if seen.insert(key.clone()) => Slot {
            key: Key::Row(key),
            at,
            row,
        },
        _ => {
            let mut bytes = DefaultHasher::new();
            raw.get().hash(&mut bytes);
            let bytes = bytes.finish();
            let number = unreadable.entry(bytes).or_default();
            *number += 1;
            Slot {
                key: Key::Unreadable(bytes, *number),
                at: None,
                row: None,
            }
        }
    };
    sent.iter().map(one).collect()
}
