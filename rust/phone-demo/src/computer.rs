//! What a computer of the world says at the moment, and what follows from what the person does.
//!
//! Every reply is a file that somebody has written, whatever happens in whatever order. So what the person does makes *facts*,
//! and the index says which file takes the place of another one while a fact holds.

use std::collections::{BTreeMap, HashMap, VecDeque};

use phone_core::Millis;
use serde_json::Value;

use crate::body::{Body, Filling, List};
use crate::world::{Asked, Effects, World};

/// A call, and what its open watches get now.
pub(crate) type News = Vec<(String, Vec<u8>)>;

/// Why a call gets no body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// The computer doesn't offer this.
    NotOffered,
    /// The service on the computer isn't ready.
    NotReady,
}

/// One computer. All its moments are present moments of the world, in Unix milliseconds.
#[derive(Debug)]
pub(crate) struct State {
    /// Its place among the computers of the world.
    place: usize,
    pub reachable: bool,
    /// The files, by the call.
    answers: HashMap<String, String>,
    opens: HashMap<String, Vec<String>>,
    /// What holds because of the person, each with the parameters of the call that has made it so.
    facts: BTreeMap<String, Value>,
    lists: BTreeMap<String, List>,
    /// How often something has changed here.
    count: u64,
    /// The number of the last new id.
    last_id: u64,
    /// How often each call has come.
    calls: HashMap<String, u64>,
    /// What still follows, by the call that has begun it. Of one row only the first is under way.
    follows: HashMap<String, VecDeque<Following>>,
}

/// What follows one change.
#[derive(Debug)]
struct Following {
    /// The line in `changes`.
    change: usize,
    params: Value,
    /// Its number among all changes of the world. At one moment, the earlier one goes first.
    number: u64,
    /// The moment from which its times count. Only the first of a row has its own; the others get theirs when they become the first.
    began: Millis,
    /// The next part.
    next: usize,
}

/// Something that is due: when, and the number of its change.
pub(crate) type Due = (Millis, u64);

impl State {
    /// The computer before the first step, with what its lists have from the start.
    pub fn new(world: &World, place: usize) -> Self {
        let mut state = Self {
            place,
            reachable: false,
            answers: HashMap::new(),
            opens: HashMap::new(),
            facts: BTreeMap::new(),
            lists: BTreeMap::new(),
            count: 0,
            last_id: 0,
            calls: HashMap::new(),
            follows: HashMap::new(),
        };
        // Each list is there before anything is added, also an empty one.
        state.lists = (world.lists[place].keys())
            .map(|name| (name.clone(), List::default()))
            .collect();
        for (name, files) in &world.lists[place] {
            for file in files {
                state.add(world, name, file, &Value::Null, world.began);
            }
        }
        state
    }

    /// Something happens at the computer. Returns what the open watches hear of it.
    pub fn happens(
        &mut self,
        world: &World,
        effects: &Effects,
        params: &Value,
        now: Millis,
    ) -> News {
        if let Some(reachable) = effects.reachable {
            self.reachable = reachable;
        }
        self.count += 1;
        for fact in &effects.ends {
            self.facts.remove(fact);
        }
        for fact in &effects.makes {
            self.facts.insert(fact.clone(), params.clone());
        }
        for (list, files) in &effects.adds {
            for file in files {
                self.add(world, list, file, params, now);
            }
        }
        self.answers.extend(effects.answers.clone());
        self.opens.extend(effects.opens.clone());
        let mut news = News::new();
        for (call, files) in &effects.notices {
            for file in files {
                news.push((call.clone(), self.sends(world, file, params, now)));
            }
        }
        for call in &effects.tells {
            let bodies = self.opening(world, call, now).unwrap_or_default();
            news.extend(bodies.into_iter().map(|body| (call.clone(), body)));
        }
        news
    }

    /// The computer gets a call. `number` is the one that this change has among all of the world, if it is one.
    pub fn is_called(
        &mut self,
        world: &World,
        asked: Asked,
        now: Millis,
        number: u64,
    ) -> (Result<Vec<u8>, NoAnswer>, News) {
        let count = self.calls.entry(asked.call.clone()).or_default();
        *count += 1;
        let Some(line) = world.change(self.place, &asked, *count) else {
            let file = self.answers.get(&asked.call);
            let body = file.map(|file| self.sends(world, file, &Value::Null, now));
            return (body.ok_or(NoAnswer::NotOffered), News::new());
        };
        let change = &world.changes[line];
        let Some(reply) = &change.reply else {
            return (Err(NoAnswer::NotReady), News::new());
        };
        let Asked { call, params } = asked;
        let news = self.happens(world, &change.effects, &params, now);
        let reply = self.sends(world, reply, &params, now);
        if !change.then.is_empty() {
            let row = self.follows.entry(call).or_default();
            row.push_back(Following {
                change: line,
                params,
                number,
                began: now,
                next: 0,
            });
        }
        (Ok(reply), news)
    }

    /// What a watch of this call begins with now. `None` when the computer doesn't offer it.
    pub fn opening(&self, world: &World, call: &str, now: Millis) -> Option<Vec<Vec<u8>>> {
        let files = self.opens.get(call)?.iter();
        let bodies = files.map(|file| self.sends(world, file, &Value::Null, now));
        Some(bodies.collect())
    }

    /// The next thing that follows from what the person has done.
    pub fn due(&self, world: &World) -> Option<Due> {
        let first = self.follows.values().filter_map(VecDeque::front);
        let due = first.map(|its| {
            let (after, _) = &world.changes[its.change].then[its.next];
            (its.began.saturating_add(*after), its.number)
        });
        due.min()
    }

    /// The part with this number happens, at the moment at which it was due.
    pub fn goes_on(&mut self, world: &World, (now, number): Due) -> News {
        let is_it = |row: &VecDeque<Following>| row.front().is_some_and(|its| its.number == number);
        let row = self.follows.iter_mut().find(|(_, row)| is_it(row));
        let Some((call, row)) = row.map(|(call, row)| (call.clone(), row)) else {
            return News::new();
        };
        let first = &mut row[0];
        let (_, effects) = &world.changes[first.change].then[first.next];
        first.next += 1;
        let params = first.params.clone();
        if first.next == world.changes[first.change].then.len() {
            row.pop_front();
            match row.front_mut() {
                Some(next) => next.began = now,
                None => _ = self.follows.remove(&call),
            }
        }
        self.happens(world, effects, &params, now)
    }

    fn add(&mut self, world: &World, list: &str, file: &str, params: &Value, now: Millis) {
        // That it's JSON and that the list is there was found when the world was loaded.
        let Body::Filled(template) = world.body(file) else {
            return;
        };
        let id = template.wants_an_id().then(|| {
            self.last_id += 1;
            format!("demo-{}", self.last_id)
        });
        let place = self.lists.get(list).map_or(0, |list| list.count) + 1;
        let value = template.fill(&Filling {
            count: self.count,
            now,
            phone: world.phone.as_deref(),
            lists: &self.lists,
            params,
            added: Some((place, id.unwrap_or_default())),
        });
        self.lists.entry(list.to_owned()).or_default().add(&value);
    }

    /// The file, or the one that stands in for it now, filled in.
    fn sends(&self, world: &World, file: &str, params: &Value, now: Millis) -> Vec<u8> {
        let mut stand_ins = world.instead.get(file).into_iter().flatten();
        let holds = stand_ins.find_map(|(fact, file)| Some((file, self.facts.get(fact)?)));
        if let Some((file, more)) = holds {
            let mut all = params.as_object().cloned().unwrap_or_default();
            all.extend(more.as_object().cloned().unwrap_or_default());
            return self.sends(world, file, &Value::Object(all), now);
        }
        match world.body(file) {
            Body::AsItIs(bytes) => bytes.clone(),
            Body::Filled(template) => {
                let filled = template.fill(&Filling {
                    count: self.count,
                    now,
                    phone: world.phone.as_deref(),
                    lists: &self.lists,
                    params,
                    added: None,
                });
                filled.into_bytes()
            }
        }
    }
}
