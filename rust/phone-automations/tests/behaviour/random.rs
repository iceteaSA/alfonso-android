//! Three computers whose automations come, run, fail, are paused by somebody else and vanish, with watches that end, answers
//! that are late or lost, and a person who taps, searches and leaves. After each step the page says nothing that its computer
//! hasn't said, nothing is there twice, and nothing is missing without a word. Once everything rests, the page is exactly what
//! the computers have.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::support::*;

/// How an automation stood at some time. `None` while there was none.
type Stands = Option<(String, i64)>;

fn stands(row: &Value) -> Stands {
    let state = row["state"].as_str().expect("a state").to_owned();
    Some((state, row["last_run"]["at_ms"].as_i64().unwrap_or(0)))
}

/// Which forms of the watch and of the list a computer knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Age {
    /// Changes in the watch, the removed ones alone, and what is allowed.
    New,
    /// The same, but its list is too long for a frame.
    Long,
    Old,
    NoWatch,
}

/// One computer, as it really is.
struct World {
    age: Age,
    flows: BTreeMap<String, Value>,
    removed: Vec<Value>,
    /// Rows that it sends in a form that nobody can read, and those that were so once.
    broken: BTreeSet<String>,
    once_broken: BTreeSet<String>,
    watches: Vec<Watching>,
    is_there: bool,
    session: u64,
    /// All watches of its other apps.
    is_full: bool,
    /// How each automation has stood, with the step in which it changed.
    history: BTreeMap<String, Vec<(u64, Stands)>>,
}

/// The rows, and how many were removed.
type Told = (BTreeMap<String, Value>, usize);

struct Watching {
    id: WatchId,
    has_changes: bool,
    /// What it has sent last.
    last: Option<Told>,
    /// Frames on their way, in their order, each with the step in which it was made if it's a whole list, and with the time.
    sent: VecDeque<(Vec<u8>, Option<u64>, Millis)>,
    /// It has ended, after everything that is on its way.
    end: Option<&'static str>,
}

fn digest(told: &Told) -> String {
    let text = format!("{told:?}");
    let sum = text.bytes().fold(7_u64, |sum, b| {
        sum.wrapping_mul(1_099_511_628_211).wrapping_add(b.into())
    });
    format!("{sum:x}")
}

impl World {
    fn new(age: Age) -> Self {
        Self {
            age,
            flows: BTreeMap::new(),
            removed: Vec::new(),
            broken: BTreeSet::new(),
            once_broken: BTreeSet::new(),
            watches: Vec::new(),
            is_there: true,
            session: 1,
            is_full: false,
            history: BTreeMap::new(),
        }
    }

    fn offers(&self) -> Offers {
        let is_new = matches!(self.age, Age::New | Age::Long);
        Offers {
            overview_watch: self.age != Age::NoWatch,
            disable: is_new,
            enable: is_new,
            ..everything()
        }
    }

    fn put(&mut self, id: &str, row: Option<Value>, step: u64) {
        let now = row.as_ref().and_then(stands);
        self.history
            .entry(id.to_owned())
            .or_default()
            .push((step, now));
        match row {
            Some(mut row) => {
                if matches!(self.age, Age::New | Age::Long) {
                    row["allowed_actions"] = if row["state"] == "enabled" {
                        json!(["pause", "uninstall"])
                    } else {
                        json!(["resume", "uninstall"])
                    };
                }
                if self.age == Age::Long {
                    // A hint doesn't say what the list was. If it changes and changes back while it's being read, nobody can
                    // tell. A number that never comes twice keeps this out of the test (`src/lib.rs`, "What nobody can tell").
                    row["expires_at_ms"] = json!(NOW + step as i64);
                }
                self.flows.insert(id.to_owned(), row);
            }
            None => _ = self.flows.remove(id),
        }
    }

    fn rows(&self) -> BTreeMap<String, Value> {
        let row = |(id, row): (&String, &Value)| {
            let row = if self.broken.contains(id) {
                without(row.clone(), "state")
            } else {
                row.clone()
            };
            (id.clone(), row)
        };
        self.flows.iter().map(row).collect()
    }

    fn body(&self) -> Value {
        let rows: Vec<Value> = self.rows().into_values().collect();
        with(list(&rows), json!({"removed_count": self.removed.len()}))
    }

    /// Automations puts together what has happened in its watches, some time after it has happened.
    fn tells(&mut self, step: u64, now_at: Millis, random: &mut Random) {
        let (now, body) = ((self.rows(), self.removed.len()), self.body());
        for watch in &mut self.watches {
            if watch.end.is_some() || watch.last.as_ref() == Some(&now) {
                continue;
            }
            let before = watch.last.replace(now.clone());
            let frame = match before {
                _ if self.age == Age::Long => json!({"frame": "hint", "digest": digest(&now)}),
                Some(before) if watch.has_changes && !random.once_in(5) => {
                    let new = (now.0.iter()).filter(|(id, row)| before.0.get(*id) != Some(row));
                    let new: Vec<Value> = new.map(|(_, row)| row.clone()).collect();
                    let gone: Vec<&String> = (before.0.keys())
                        .filter(|id| !now.0.contains_key(*id))
                        .collect();
                    let frame = json!({
                        "frame": "changes", "base": digest(&before), "digest": digest(&now), "gone": gone,
                        "flows": new,
                    });
                    with(body.clone(), frame)
                }
                _ => json!({"frame": "snapshot", "digest": digest(&now), "body": body}),
            };
            let is_list = frame["frame"] == "snapshot";
            watch
                .sent
                .push_back((bytes(&frame), is_list.then_some(step), now_at));
        }
    }

    fn opens(&mut self, id: WatchId, params: &str) {
        let has_changes = params.contains("changes");
        let end = if has_changes && self.age == Age::Old {
            Some("invalid_params")
        } else if self.is_full {
            Some("watch_limit_reached")
        } else {
            None
        };
        self.watches.push(Watching {
            id,
            has_changes,
            last: None,
            sent: VecDeque::new(),
            end,
        });
    }

    fn answers(&self, ask: &Ask) -> Result<Value, &'static str> {
        let params: Value = serde_json::from_str(&ask.params).expect("JSON");
        match ask.operation {
            "flow.templates" => {
                Ok(json!({"templates": [{"name": "remind-at", "title": "Reminders", "copies": 1}]}))
            }
            "flow.details" => {
                let id = params["flow_id"].as_str().expect("an id");
                let row = self
                    .flows
                    .get(id)
                    .or_else(|| self.removed.iter().find(|row| row["flow_id"] == id));
                row.map(|row| with(row.clone(), json!({"runs": [], "installs": []})))
                    .ok_or("not_found")
            }
            "flow.overview" => {
                if params.get("only_removed").is_some()
                    && matches!(self.age, Age::Old | Age::NoWatch)
                {
                    return Err("invalid_params");
                }
                if params.as_object().expect("parameters").is_empty() {
                    return Ok(self.body());
                }
                let from: usize = params["removed_cursor"]
                    .as_str()
                    .map_or(0, |at| at.parse().expect("a place"));
                // Pages of two, so that there are some.
                let mut rows: Vec<Value> = self
                    .removed
                    .iter()
                    .rev()
                    .skip(from)
                    .take(2)
                    .cloned()
                    .collect();
                let next = (from + 2 < self.removed.len()).then(|| (from + 2).to_string());
                if params.get("include_removed").is_some() {
                    rows.extend(self.flows.values().cloned());
                }
                let more =
                    json!({"removed_count": self.removed.len(), "removed_next_cursor": next});
                Ok(with(list(&rows), more))
            }
            other => panic!("{other}"),
        }
    }

    fn does(&mut self, call: &Call, step: u64) -> Result<Value, &'static str> {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let id = params["flow_id"].as_str().expect("an id").to_owned();
        let Some(row) = self.flows.get(&id).cloned() else {
            let is_removed = self.removed.iter().any(|row| row["flow_id"] == *id);
            return match call.operation {
                "flow.uninstall" if is_removed => {
                    Ok(json!({"flow_id": id, "removed": true, "changed": false}))
                }
                "flow.enable" if is_removed => Err("flow_removed"),
                _ => Err("not_found"),
            };
        };
        if call.operation == "flow.uninstall" {
            self.uninstall(&id, step);
            return Ok(json!({"flow_id": id, "removed": true, "changed": true}));
        }
        let state = if call.operation == "flow.disable" {
            "disabled"
        } else {
            "enabled"
        };
        let changed = row["state"] != state;
        let row = without(
            with(row, json!({"state": state, "disabled": {"by": "operator"}})),
            "restore",
        );
        self.put(&id, Some(row), step);
        Ok(json!({"flow_id": id, "state": state, "changed": changed}))
    }

    fn uninstall(&mut self, id: &str, step: u64) {
        if let Some(row) = self.flows.get(id).cloned() {
            self.removed.push(with(row, json!({"state": "removed"})));
            self.put(id, None, step);
        }
    }
}

struct Calling {
    computer: usize,
    session: u64,
    call: Call,
    /// What the computer has said, and in which step it was done.
    answer: Option<(Result<Value, &'static str>, u64)>,
}

struct Asking {
    computer: usize,
    ask: Ask,
    /// What the computer has said, and in which step.
    answer: Option<(Result<Value, &'static str>, u64)>,
}

struct Life<'a> {
    random: &'a mut Random,
    worlds: Vec<World>,
    phone: Phone,
    asks: Vec<Asking>,
    calls: Vec<Calling>,
    view: View,
    screen: Screen,
    step: u64,
    number: usize,
    is_shown: bool,
    /// For each automation that the phone was told of: the last change of it whose answer the phone has.
    proven: BTreeMap<(usize, String), u64>,
    /// For each computer the step in which the oldest of all lists was made that the phone has got.
    oldest_list: [Option<u64>; 3],
}

fn index_of(key: &ComputerKey) -> usize {
    (0..3)
        .find(|index| computer(*index) == *key)
        .expect("paired")
}

impl Life<'_> {
    /// The phone does what it's asked for.
    fn goes_on(&mut self) {
        for order in self.phone.all.orders(self.phone.now) {
            assert!(
                self.is_shown || matches!(order, Order::CloseWatch(_)),
                "{order:?} in the back"
            );
            match order {
                Order::Ask(ask) => {
                    let computer = index_of(&ask.computer);
                    let is_list =
                        |ask: &Ask| ask.operation == "flow.overview" && ask.params == "{}";
                    let open = self
                        .asks
                        .iter()
                        .filter(|one| one.computer == computer && is_list(&one.ask));
                    assert!(
                        !is_list(&ask) || open.count() == 0,
                        "two readings of a list at once"
                    );
                    self.asks.push(Asking {
                        computer,
                        ask,
                        answer: None,
                    });
                }
                Order::OpenWatch {
                    id,
                    computer,
                    params,
                    ..
                } => {
                    let world = &mut self.worlds[index_of(&computer)];
                    assert!(world.is_there);
                    world.opens(id, &params);
                    let open = world.watches.iter().filter(|one| one.end.is_none());
                    assert!(open.count() <= 1, "two watches of one computer");
                }
                Order::CloseWatch(id) => {
                    for world in &mut self.worlds {
                        world.watches.retain(|one| one.id != id);
                    }
                }
            }
        }
    }

    fn sends(&mut self, call: Option<Call>) {
        if let Some(call) = call {
            let computer = index_of(&call.computer);
            let session = self.worlds[computer].session;
            self.calls.push(Calling {
                computer,
                session,
                call,
                answer: None,
            });
        }
    }

    /// Something happens on a computer that no phone has asked for.
    fn world_turns(&mut self) {
        self.step += 1;
        let step = self.step;
        let world = &mut self.worlds[self.random.below(3)];
        let ids: Vec<String> = world.flows.keys().cloned().collect();
        let any = (!ids.is_empty()).then(|| self.random.one_of(&ids).clone());
        match (self.random.below(12), any) {
            (0..=2, _) | (_, None) => {
                self.number += 1;
                let id = format!("f{}", self.number);
                let row = match self.random.below(4) {
                    // Soon enough that some of them come due while the person looks on.
                    0 => with(
                        reminder(&id, "2027-05-01T07:30:00Z", "Call the printer"),
                        json!({"next_run_at_ms": self.phone.now.real + self.random.below(5 * 60_000) as i64}),
                    ),
                    1 => with(tidy(&id, "juniper"), json!({"managed_by": null})),
                    2 => with(flow(&id), json!({"audience": {"kind": "global"}})),
                    _ => flow(&id),
                };
                let row = if matches!(world.age, Age::Old | Age::NoWatch) {
                    without(without(row, "allowed_actions"), "next_run_at_ms")
                } else if self.random.once_in(2) {
                    let kind = *self.random.one_of(&["remind", "watch", "tidy"]);
                    with(
                        row,
                        json!({"kind": {"id": kind, "title": format!("All {kind}")}, "summary": "In short."}),
                    )
                } else {
                    row
                };
                world.put(&id, Some(row), step);
            }
            (3..=5, Some(id)) => {
                let outcome = *self.random.one_of(&["succeeded", "failed"]);
                let run = json!({"last_run": {"at_ms": NOW + step as i64, "outcome": outcome}});
                let row = with(world.flows[&id].clone(), run);
                world.put(&id, Some(row), step);
            }
            (6..=8, Some(id)) => {
                let row = world.flows[&id].clone();
                // The computer was brought back, and what is off waits until somebody has looked at it.
                let restore = json!({"run": "copy", "review_id": "first", "would_resume": true});
                let (state, restore) = if row["state"] == "enabled" {
                    (
                        "disabled",
                        if self.random.once_in(3) {
                            restore
                        } else {
                            Value::Null
                        },
                    )
                } else {
                    ("enabled", Value::Null)
                };
                let by = *self
                    .random
                    .one_of(&["operator", "owner", "auto", "restore"]);
                let row = with(row, json!({"state": state, "disabled": {"by": by}}));
                let row = if restore.is_null() {
                    without(row, "restore")
                } else {
                    with(row, json!({"restore": restore}))
                };
                world.put(&id, Some(row), step);
            }
            (9, Some(id)) => world.uninstall(&id, step),
            (10, Some(id)) => {
                if world.broken.remove(&id) || self.random.once_in(3) {
                    if world.once_broken.insert(id.clone()) {
                        world.broken.insert(id.clone());
                    }
                    let row = world.flows[&id].clone();
                    world.put(&id, Some(row), step);
                }
            }
            (_, Some(id)) => {
                world.is_full = self.random.once_in(4);
                // An update waits for a yes, or it doesn't any more.
                let row = world.flows[&id].clone();
                let update = if row["update_pending"].is_null() {
                    json!({"version": 2, "card_id": "c1"})
                } else {
                    Value::Null
                };
                world.put(
                    &id,
                    Some(with(row, json!({"update_pending": update}))),
                    step,
                );
            }
        }
    }

    fn sessions_change(&mut self) {
        let index = self.random.below(3);
        let world = &mut self.worlds[index];
        world.watches.clear();
        world.is_there = !world.is_there;
        self.asks.retain(|ask| ask.computer != index);
        if world.is_there {
            world.session += 1;
            self.arrives(index);
        } else {
            let reach = *self.random.one_of(&[Reach::Connecting, Reach::Silent]);
            self.phone
                .all
                .set_reach(&computer(index), reach, self.phone.now);
        }
    }

    fn arrives(&mut self, index: usize) {
        let world = &self.worlds[index];
        let reach = Reach::Here {
            session: world.session,
            offers: world.offers(),
        };
        self.phone
            .all
            .set_reach(&computer(index), reach, self.phone.now);
    }

    fn person_acts(&mut self) {
        let cards = self.phone.cards();
        let any = (!cards.is_empty()).then(|| self.random.one_of(&cards).clone());
        if !self.is_shown && self.random.once_in(2) {
            self.is_shown = true;
            self.phone.all.set_shown(true, self.phone.now);
            return;
        }
        match (self.random.below(12), any) {
            (0..=5, Some(card)) if self.is_shown => {
                let mut actions = vec![Action::Pause, Action::Resume, Action::Uninstall];
                if !self.random.once_in(4) && card.offer != Offer::default() {
                    actions.retain(|action| card.offer.has(*action));
                }
                let action = *self.random.one_of(&actions);
                let was_offered = card.offer.has(action);
                assert!(self.phone.all.open(&card.key));
                let mut call = self.phone.all.press(&card.key, action);
                if action == Action::Uninstall {
                    let asked = self.phone.sheet().asking;
                    assert_eq!(asked.is_some(), was_offered);
                    call = asked.and_then(|asked| self.phone.all.confirm(asked.id));
                }
                assert_eq!(call.is_some(), was_offered, "{card:?}");
                self.sends(call);
            }
            (6, _) => {
                self.is_shown = !self.is_shown;
                self.phone.all.set_shown(self.is_shown, self.phone.now);
            }
            (7, _) => {
                self.is_shown = false;
                self.phone.all.close(self.phone.now);
                self.screen = Screen::default();
            }
            (8, _) => {
                self.phone.all.close_sheet();
                let cards = (0..3).filter(|_| self.random.once_in(2)).map(computer);
                let cards = cards.collect();
                self.phone.all.set_review_cards(cards);
            }
            (_, any) => {
                let kinds: Vec<_> = (self.phone.page(home()).0.iter())
                    .filter_map(|line| match &line.shows {
                        Shows::Kind(card) => Some(card.id.clone()),
                        _ => None,
                    })
                    .collect();
                let words = any.map_or(String::new(), |card| name_of(&card.name));
                let filter = self.some_filter();
                let view = match self.random.below(7) {
                    0 => search(&words, Filter::default()),
                    1 => search("", filter),
                    2 if !kinds.is_empty() => View::Kind {
                        id: self.random.one_of(&kinds).clone(),
                        filter,
                    },
                    3 => View::Removed,
                    4 => View::Templates {
                        search: String::new(),
                    },
                    5 => View::Paused { filter },
                    _ => home(),
                };
                self.view = view.clone();
                self.phone.all.look(view);
                self.phone.all.more_removed(&computer(self.random.below(3)));
            }
        }
    }

    fn some_filter(&mut self) -> Filter {
        let fonsos = ["juniper", "zoe", "river"].into_iter();
        Filter {
            fonsos: fonsos
                .filter(|_| self.random.once_in(3))
                .map(Into::into)
                .collect(),
            workspaces: if self.random.once_in(4) {
                vec!["w-harbor".into()]
            } else {
                Vec::new()
            },
        }
    }

    /// Each automation is in a row, in a number, or hidden by the filter or by a review whose card stands there. [`Phone::cards`] goes
    /// through every row that leads further, and compares each number with what is behind it.
    fn nothing_is_missing(&mut self) {
        let filter = self.some_filter();
        let mut found: BTreeSet<AutomationKey> = BTreeSet::new();
        let of = |view: View| {
            let (lines, _) = self.phone.page(view);
            let on_page = lines.iter().filter_map(|line| match &line.shows {
                Shows::Automation(card, _) => Some(card.key.clone()),
                _ => None,
            });
            (on_page.collect::<Vec<_>>(), lines)
        };
        let (rows, lines) = of(search("", filter.clone()));
        found.extend(rows);
        for line in &lines {
            if let Shows::Kind(card) = &line.shows {
                let id = card.id.clone();
                found.extend(
                    of(View::Kind {
                        id,
                        filter: filter.clone(),
                    })
                    .0,
                );
            }
        }
        found.extend(
            of(View::Paused {
                filter: filter.clone(),
            })
            .0,
        );
        let fits = |card: &Card| {
            let (fonsos, workspaces) = (&filter.fonsos, &filter.workspaces);
            let is_junipers = card.fonso.as_ref() == Some(&FonsoId::from("juniper"));
            card.reaches == Reaches::EveryFonso
                || (fonsos.is_empty() || card.fonso.as_ref().is_some_and(|id| fonsos.contains(id)))
                    // Of the two that are known only Juniper is in this workspace.
                    && (workspaces.is_empty() || is_junipers)
        };
        for card in self.phone.cards() {
            assert_eq!(
                found.contains(&card.key),
                fits(&card),
                "{filter:?} {card:?}"
            );
        }
    }

    /// What waits in a review of which the page has the card.
    fn in_review(&self) -> BTreeSet<AutomationKey> {
        let held = self.phone.all.held_for_review().into_iter();
        held.map(|(key, _)| key).collect()
    }

    /// The computers work and the network carries, each at its own pace.
    fn network_carries(&mut self, is_calm: bool) {
        for index in 0..3 {
            let is_quick = is_calm || self.random.once_in(2);
            let world = &mut self.worlds[index];
            if world.is_there && is_quick {
                world.tells(self.step, self.phone.now.steady, self.random);
            }
            if world.is_there && (is_calm || self.random.once_in(2)) {
                self.frame_arrives(index);
            }
        }
        for ask in &mut self.asks {
            let world = &self.worlds[ask.computer];
            if ask.answer.is_none() && world.is_there && (is_calm || self.random.once_in(2)) {
                ask.answer = Some((world.answers(&ask.ask), self.step));
            }
        }
        if !self.asks.is_empty() && (is_calm || self.random.once_in(2)) {
            let ask = self.asks.swap_remove(self.random.below(self.asks.len()));
            let came = match &ask.answer {
                Some((Ok(answer), step)) if is_calm || !self.random.once_in(8) => {
                    if ask.ask.params == "{}" && ask.ask.operation == "flow.overview" {
                        self.has_list(ask.computer, *step);
                    }
                    Some(bytes(answer))
                }
                Some((Err(code), _)) => {
                    self.phone
                        .all
                        .heard(ask.ask.id, Came::Refused(code, None), self.phone.now);
                    return;
                }
                None if is_calm => {
                    self.asks.push(ask);
                    return;
                }
                _ => None,
            };
            let came = came
                .as_ref()
                .map_or(Came::NoAnswer, |body| Came::Answer(body));
            assert_eq!(self.phone.all.heard(ask.ask.id, came, self.phone.now), None);
        }
        self.calls_go(is_calm);
    }

    fn has_list(&mut self, index: usize, step: u64) {
        let oldest = &mut self.oldest_list[index];
        *oldest = Some(oldest.map_or(step, |oldest| oldest.min(step)));
    }

    fn frame_arrives(&mut self, index: usize) {
        let world = &mut self.worlds[index];
        let Some(watch) = world.watches.first_mut() else {
            return;
        };
        let id = watch.id;
        if let Some((frame, made, _)) = watch.sent.pop_front() {
            if let Some(step) = made {
                self.has_list(index, step);
            }
            assert_eq!(self.phone.all.told(id, &frame, self.phone.now), None);
        } else if let Some(code) = watch.end {
            world.watches.remove(0);
            self.phone
                .all
                .watch_ended(id, WatchEnd::Refused(code), self.phone.now);
        }
    }

    fn calls_go(&mut self, is_calm: bool) {
        for calling in &mut self.calls {
            let world = &mut self.worlds[calling.computer];
            let is_same = world.is_there && world.session == calling.session;
            if calling.answer.is_none() && is_same && (is_calm || self.random.once_in(3)) {
                self.step += 1;
                calling.answer = Some((world.does(&calling.call, self.step), self.step));
            }
        }
        if self.calls.is_empty() || !is_calm && self.random.once_in(2) {
            return;
        }
        let place = self.random.below(self.calls.len());
        let calling = &self.calls[place];
        let world = &self.worlds[calling.computer];
        let is_lost = !world.is_there || world.session != calling.session;
        if calling.answer.is_none() && !is_lost {
            return;
        }
        let calling = self.calls.swap_remove(place);
        let id = calling.call.id;
        let now = self.phone.now;
        let is_doubtful = is_lost || !is_calm && self.random.once_in(4);
        let unexpected = match &calling.answer {
            None => self.phone.all.ended(id, End::NotSent, now),
            Some(_) if is_doubtful => self.phone.all.ended(id, End::NotKnown, now),
            Some((Err(code), _)) => self.phone.all.ended(id, End::Refused(code, None), now),
            Some((Ok(answer), step)) => {
                let params: Value = serde_json::from_str(&calling.call.params).expect("JSON");
                let flow = params["flow_id"].as_str().expect("an id").to_owned();
                let proven = self.proven.entry((calling.computer, flow)).or_default();
                *proven = (*proven).max(*step);
                self.phone.all.ended(id, End::Answer(&bytes(answer)), now)
            }
        };
        assert_eq!(unexpected, None);
    }

    /// No frame is on its way for longer than eight seconds. A session in which that happens has ended long ago.
    fn time_passes(&mut self, span: Millis) {
        let end = self.phone.now.steady + span;
        for index in 0..3 {
            let is_late = |world: &World| {
                let first = world.watches.first().and_then(|one| one.sent.front());
                first.is_some_and(|(.., at)| end - at > 8 * SECOND)
            };
            while is_late(&self.worlds[index]) {
                self.frame_arrives(index);
            }
        }
        self.phone.now.steady += span;
        self.phone.now.real += span;
    }

    /// How an automation has stood since this step, each time only once.
    fn since(&self, index: usize, id: &str, from: u64) -> Vec<Stands> {
        let history = self.worlds[index]
            .history
            .get(id)
            .cloned()
            .unwrap_or_default();
        let last_before = history
            .iter()
            .rposition(|(step, _)| *step <= from)
            .unwrap_or(0);
        history[last_before..]
            .iter()
            .map(|(_, stands)| stands.clone())
            .collect()
    }

    fn says_only_what_was_said(&self) {
        let cards = self.phone.cards();
        let mut seen = BTreeSet::new();
        for card in &cards {
            assert!(
                seen.insert(card.key.clone()),
                "{:?} is there twice",
                card.key
            );
            let (index, id) = (index_of(&card.key.computer), card.key.id.to_string());
            // An answer that has arrived counts, and nothing older may take it back.
            let from = self.proven.get(&(index, id.clone())).copied().unwrap_or(0);
            let been = self.since(index, &id, from);
            let state = match &card.standing {
                Standing::Paused { .. } => "disabled",
                Standing::Removed => {
                    assert!(been.contains(&None), "{id} looks removed: {been:?}");
                    continue;
                }
                Standing::Running | Standing::Waiting | Standing::LastRunFailed => "enabled",
                other => panic!("{other:?}"),
            };
            let was_so = |one: &Stands| one.as_ref().is_some_and(|(its, _)| its == state);
            assert!(
                been.iter().any(was_so),
                "{id} is {state} on the page and was {been:?}"
            );
            if let Some(Tapped::UnderWay(_)) = card.tapped {
                assert_eq!(card.offer, Offer::default());
            }
        }
        let held = self.in_review();
        // What has been there since before every list that the phone has got is on the page, whatever the network does.
        let (_, facts) = self.phone.page(home());
        for (index, world) in self.worlds.iter().enumerate() {
            for id in world
                .flows
                .keys()
                .filter(|id| !world.once_broken.contains(*id))
            {
                let begin = world.history[id][0].0;
                let is_told = self.oldest_list[index].is_some_and(|oldest| begin <= oldest);
                assert!(
                    !is_told || seen.contains(&key(index, id)) || held.contains(&key(index, id)),
                    "{id} is missing"
                );
            }
            let is_named = |note: &Note| match note {
                Note::NotYetRead { computer: name } | Note::Silent { computer: name, .. } => {
                    name.key == computer(index)
                }
                _ => false,
            };
            if !world.is_there {
                let has_word = facts.checked_at.is_some() || facts.notes.iter().any(is_named);
                assert!(has_word, "{} is away without a word", NAMES[index]);
            }
            if self.oldest_list[index].is_none() {
                assert!(
                    facts.notes.iter().any(is_named),
                    "nobody has read {}",
                    NAMES[index]
                );
            }
        }
    }

    /// What the screen has after its steps is what a new screen would get.
    fn screen_is_right(&mut self) {
        if let Some(news) = self.phone.takes_page() {
            self.screen.draws(news);
        }
        let (lines, facts) = self.phone.page(self.view.clone());
        assert_eq!(self.screen.lines, lines);
        assert_eq!(self.screen.facts, Some(facts));
    }

    /// Nothing happens any more, every computer is there, and everything arrives.
    fn everything_rests(&mut self) {
        for index in 0..3 {
            self.worlds[index].is_full = false;
            if !self.worlds[index].is_there {
                self.worlds[index].is_there = true;
                self.worlds[index].session += 1;
                self.arrives(index);
            }
        }
        self.is_shown = true;
        self.phone.all.set_shown(true, self.phone.now);
        let end = self.phone.now.steady + 5 * MINUTE;
        loop {
            self.goes_on();
            for _ in 0..20 {
                self.network_carries(true);
                self.goes_on();
            }
            let next = self.phone.all.wake_at().filter(|at| *at <= end);
            let Some(at) = next else { break };
            self.time_passes(at - self.phone.now.steady);
        }
        assert!(self.calls.is_empty());
    }

    fn page_is_the_truth(&mut self) {
        // Without the cards of the reviews, every single one has to be somewhere on the pages.
        self.phone.all.set_review_cards(Vec::new());
        let mut shown: BTreeMap<AutomationKey, Stands> = BTreeMap::new();
        for card in self.phone.cards() {
            let state = match &card.standing {
                Standing::Paused { .. } => "disabled",
                Standing::Running | Standing::Waiting | Standing::LastRunFailed => "enabled",
                other => panic!("{other:?}"),
            };
            assert!(
                !matches!(card.tapped, Some(Tapped::UnderWay(_))),
                "{card:?}"
            );
            let ran = card.last_run.as_ref().map_or(0, |run| run.at);
            shown.insert(card.key.clone(), Some((state.to_owned(), ran)));
        }
        let mut real = BTreeMap::new();
        let mut unreadable = 0;
        let mut removed = 0;
        for (index, world) in self.worlds.iter().enumerate() {
            unreadable += world
                .broken
                .iter()
                .filter(|id| world.flows.contains_key(*id))
                .count();
            removed += world.removed.len();
            let readable = world
                .flows
                .iter()
                .filter(|(id, _)| !world.broken.contains(*id));
            real.extend(readable.map(|(id, row)| (key(index, id), stands(row))));
        }
        assert_eq!(shown, real);
        let (_, facts) = self.phone.page(home());
        let Head::All { links: Some(links) } = &facts.head else {
            panic!("the first page: {:?}", facts.head);
        };
        assert_eq!(links.removed.is_some(), removed > 0);
        let counted = facts.notes.iter().map(|note| match note {
            Note::Unreadable { count, .. } => *count as usize,
            other => panic!("{other:?}"),
        });
        assert_eq!(counted.sum::<usize>(), unreadable);

        // The removed ones, two at a time.
        self.phone.all.look(home());
        self.view = View::Removed;
        self.phone.all.look(View::Removed);
        for _ in 0..200 {
            self.goes_on();
            self.network_carries(true);
            (0..3).for_each(|index| self.phone.all.more_removed(&computer(index)));
        }
        let mut shown = BTreeSet::new();
        for line in self.phone.page(View::Removed).0 {
            match line.shows {
                Shows::Removed(on) => assert_eq!((on.more, on.total), (More::No, Some(on.here))),
                _ => assert!(shown.insert(card_of(&line).key.clone())),
            }
        }
        let of = |(index, world): (usize, &World)| {
            let ids = world
                .removed
                .iter()
                .map(|row| row["flow_id"].as_str().expect("an id"));
            ids.map(|id| key(index, id)).collect::<Vec<_>>()
        };
        let real: BTreeSet<_> = self.worlds.iter().enumerate().flat_map(of).collect();
        assert_eq!(shown, real);
    }
}

#[test]
fn whatever_happens_the_page_says_only_what_the_computers_have_said() {
    let mut taps = 0;
    let mut undone = 0;
    let mut removed = 0;
    cases(150, |random| {
        let ages = [Age::New, Age::New, Age::Long, Age::Old, Age::NoWatch];
        let worlds: Vec<World> = (0..3).map(|_| World::new(*random.one_of(&ages))).collect();
        let offers: Vec<Offers> = worlds.iter().map(World::offers).collect();
        let mut phone = Phone::with_offers(&offers);
        phone.all.set_shown(false, phone.now);
        (0..3).for_each(|index| {
            phone
                .all
                .set_reach(&computer(index), Reach::Connecting, phone.now)
        });
        let _ = phone.all.orders(phone.now);
        let mut life = Life {
            random,
            worlds,
            phone,
            asks: Vec::new(),
            calls: Vec::new(),
            view: home(),
            screen: Screen::default(),
            step: 0,
            number: 0,
            is_shown: true,
            proven: BTreeMap::new(),
            oldest_list: [None; 3],
        };
        (0..12).for_each(|_| life.world_turns());
        for index in 0..3 {
            life.worlds[index].session += 1;
            life.arrives(index);
        }
        life.phone.all.set_shown(true, life.phone.now);
        life.goes_on();
        for _ in 0..120 {
            match life.random.below(20) {
                0..=5 => life.world_turns(),
                6..=10 => {
                    let before = life.calls.len();
                    life.person_acts();
                    taps += life.calls.len() - before;
                }
                11 => life.sessions_change(),
                _ => {}
            }
            life.goes_on();
            life.network_carries(false);
            life.goes_on();
            life.says_only_what_was_said();
            life.nothing_is_missing();
            let span = *life.random.one_of(&[0, 100, 900, 4_000, 12_000]);
            life.time_passes(span);
            life.goes_on();
            if life.random.once_in(3) {
                life.screen_is_right();
            }
        }
        life.everything_rests();
        life.says_only_what_was_said();
        life.screen_is_right();
        life.page_is_the_truth();
        undone += life.proven.len();
        removed += life
            .worlds
            .iter()
            .map(|world| world.removed.len())
            .sum::<usize>();
    });
    assert!(
        taps > 800 && undone > 300 && removed > 500,
        "{taps} taps, {undone} answered, {removed} removed: the cases have to happen"
    );
}
