//! Three computers that share their secrets, each with a vault of its own. A secret is kept on one of them or shared again, from the
//! phone and at the computers, and the others hear of that later, if at all. Each vault asks the person first. Answers get lost,
//! computers fall silent, the page goes over from one to another, and the app ends at any step.
//!
//! The test keeps the truth in each vault, and what each has told the phone last. After each step:
//!
//! - Every value that nobody has deleted or replaced on purpose is still in some vault that can use it.
//! - What went out went to the computer that the person had named, with the row that this very computer had told last.
//! - No secret was kept or deleted on a computer while the phone knew that another one keeps it.
//! - Nothing is called done before its vault has done it.

use std::collections::{BTreeMap, BTreeSet};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::support::*;

const KEEPS: &str = "manage.secret_set_this_computer_only";
const NAMES: [&str; 3] = ["github", "map-api", "weather"];

/// The versions of a value that the computers share. Empty: only this computer has it.
type Items = Vec<(u64, i64)>;

/// A secret in one vault.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Saved {
    life: u64,
    value: u64,
    items: Items,
    is_only: bool,
    is_broken: bool,
    has_conflict: bool,
}

#[derive(Clone, Debug)]
enum What {
    /// These versions are deleted everywhere.
    Gone(Items),
    /// There's a new value.
    New(u64, Items),
}

/// Something that a computer hasn't heard of yet.
struct News {
    on: usize,
    name: &'static str,
    what: What,
}

#[derive(Default)]
struct World {
    vaults: [BTreeMap<&'static str, Saved>; 3],
    news: Vec<News>,
    /// Permissions, each on one computer.
    grants: BTreeMap<String, (usize, &'static str)>,
    /// The values that nobody has let go on purpose.
    alive: BTreeSet<u64>,
    requests: BTreeMap<String, (usize, &'static str, Saved)>,
    silent: [bool; 3],
    /// This one can't share anything at the moment.
    sync_off: [bool; 3],
    /// How each secret has stood in each vault since the last change of the phone went there.
    has_been: BTreeSet<(usize, &'static str, bool)>,
    number: u64,
}

fn items(all: &Items) -> Value {
    let one =
        |(item, version): &(u64, i64)| json!({"item_id": incarnation(*item), "version": version});
    all.iter().map(one).collect()
}

fn name_of(name: &str) -> &'static str {
    NAMES
        .into_iter()
        .find(|one| *one == name)
        .expect("one of them")
}

fn index_of(computer: &ComputerKey) -> usize {
    (0..3)
        .find(|index| key(*index) == *computer)
        .expect("one of the three")
}

impl World {
    fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    fn row(&self, own: usize, name: &str, saved: &Saved) -> Value {
        let mut row = with(
            secret(name),
            json!({"incarnation": incarnation(saved.life), "fleet_grants": self.grants_on(own, name)}),
        );
        if saved.is_broken {
            row["state"] = json!("corrupt");
        }
        if saved.is_only {
            row["this_computer_only"] = json!(true);
        } else if !saved.items.is_empty() {
            row["sync"] = json!({"items": items(&saved.items)});
        }
        if saved.has_conflict {
            row["sync_conflict"] = json!({"candidates": items(&saved.items)});
        }
        row
    }

    fn grants_on(&self, on: usize, name: &str) -> Vec<Value> {
        let its = self
            .grants
            .iter()
            .filter(|(_, (its, of))| (*its, *of) == (on, name));
        its.map(|(id, _)| with(grant('a', "live"), json!({"grant_id": id})))
            .collect()
    }

    fn list(&self, own: usize) -> Vec<u8> {
        let secrets = self.vaults[own].iter();
        let secrets: Vec<Value> = secrets
            .map(|(name, saved)| self.row(own, name, saved))
            .collect();
        let others = (0..3).filter(|on| *on != own).map(|on| {
            let its = NAMES.iter().map(|name| (name, self.grants_on(on, name)));
            let its = its.filter(|(_, grants)| !grants.is_empty());
            let its = its.map(|(name, grants)| json!({"name": name, "fleet_grants": grants}));
            json!({"computer": vault(on), "secrets": its.collect::<Vec<_>>()})
        });
        answer(json!({
            "mode": "fleet", "catch_up": {"complete": true}, "secrets": secrets,
            "other_computers": others.collect::<Vec<_>>(),
        }))
    }

    fn tells(&mut self, from: usize, name: &'static str, what: &What) {
        let others = (0..3).filter(|on| *on != from);
        self.news.extend(others.map(|on| News {
            on,
            name,
            what: what.clone(),
        }));
    }

    /// What another computer has done arrives here.
    fn hears(&mut self, news: News) {
        let mut life = self.next();
        let rows = &mut self.vaults[news.on];
        let row = rows.get(news.name);
        // What is kept on this computer only, or never left it, is no other one's business.
        let is_own = row.is_some_and(|row| row.is_only || row.items.is_empty());
        if is_own {
            return;
        }
        match news.what {
            What::Gone(items) => {
                if row.is_some_and(|row| row.items == items) {
                    rows.remove(news.name);
                }
            }
            // An older value never takes the place of a newer one.
            What::New(value, _) if row.is_some_and(|row| row.value > value) => {}
            What::New(value, items) => {
                if let Some(row) = row.filter(|row| row.value == value) {
                    life = row.life;
                }
                let saved = Saved {
                    life,
                    value,
                    items,
                    is_only: false,
                    is_broken: false,
                    has_conflict: false,
                };
                rows.insert(news.name, saved);
            }
        }
    }

    fn keep(&mut self, own: usize, name: &'static str) {
        let row = self.vaults[own].get_mut(name).expect("it's there");
        let items = std::mem::take(&mut row.items);
        (row.is_only, row.has_conflict) = (true, false);
        if !items.is_empty() {
            self.tells(own, name, &What::Gone(items));
        }
    }

    fn share(&mut self, own: usize, name: &'static str) {
        let item = self.next();
        let row = self.vaults[own].get_mut(name).expect("it's there");
        (row.is_only, row.items) = (false, vec![(item, 1)]);
        let (value, what) = (row.value, What::New(row.value, row.items.clone()));
        self.tells(own, name, &what);
        // The others may have another value under this name. Real vaults let the person choose then. Here the newest one wins, and
        // the older ones are let go.
        let shared = self.vaults.iter().filter_map(|rows| rows.get(name));
        let shared = shared.filter(|row| !row.is_only).map(|row| row.value);
        let coming = self.news.iter().filter_map(|news| match news.what {
            What::New(value, _) if news.name == name => Some(value),
            _ => None,
        });
        let all: BTreeSet<u64> = shared.chain(coming).chain([value]).collect();
        let newest = all.last().copied();
        for value in all.into_iter().filter(|value| Some(*value) != newest) {
            self.alive.remove(&value);
        }
    }

    fn remove(&mut self, own: usize, name: &'static str) {
        if let Some(row) = self.vaults[own].remove(name) {
            self.alive.remove(&row.value);
            if !row.items.is_empty() {
                self.tells(own, name, &What::Gone(row.items));
            }
        }
        let vaults = &self.vaults;
        self.grants
            .retain(|_, (on, name)| vaults[*on].contains_key(name));
    }

    /// What a vault makes of a call.
    fn takes(&mut self, own: usize, call: &Call, random: &mut Random) -> Vec<u8> {
        let asked = params(call);
        match call.operation {
            "secret.home" => shared_home(),
            "secret.list" => self.list(own),
            "secret.revoke_grant" => {
                let was_there = self
                    .grants
                    .remove(asked["grant_id"].as_str().unwrap())
                    .is_some();
                answer(json!({"outcome": if was_there { "revoked" } else { "not_found" }}))
            }
            "secret.delete" if asked["name"].is_string() => {
                let name = name_of(asked["name"].as_str().unwrap());
                let Some(saved) = self.vaults[own].get(name).cloned() else {
                    return refusal("not_found");
                };
                if saved.has_conflict {
                    return refusal("sync_conflict_unresolved");
                }
                let request = format!("{:026}", self.next());
                let ends = NOW * 2;
                let mut statement = json!({
                    "member_id": vault(own), "request_expires_at_ms": ends, "request_id": request,
                    "secret": {"incarnation": incarnation(saved.life), "kind": "agent_api_key", "name": name},
                    "v": "ck-secret-delete-statement/v1",
                });
                if !saved.items.is_empty() {
                    let more = json!({
                        "v": "ck-secret-delete-statement/v2", "items": items(&saved.items), "all_computers": true,
                    });
                    statement = with(statement, more);
                }
                self.requests.insert(request.clone(), (own, name, saved));
                answer(json!({
                    "status": "approval_required", "request_id": request, "expires_at_ms": ends,
                    "statement_b64url": URL_SAFE_NO_PAD.encode(statement.to_string()),
                }))
            }
            "secret.delete" => {
                let request = asked["request"].as_str().unwrap();
                let (_, name, saved) = self.requests[request].clone();
                let row = self.vaults[own].get(name);
                if row.is_none_or(|row| (row.life, &row.items) != (saved.life, &saved.items)) {
                    return refusal("not_found");
                }
                self.remove(own, name);
                answer(json!({"results": [{"request_id": request, "outcome": "granted"}]}))
            }
            KEEPS => self.keeps(own, &asked, random),
            other => panic!("{other}"),
        }
    }

    /// In the order in which the contract has the checks.
    fn keeps(&mut self, own: usize, asked: &Value, random: &mut Random) -> Vec<u8> {
        let names: BTreeSet<&str> = asked
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let is_kept = asked["this_computer_only"]
            .as_bool()
            .expect("a yes or a no");
        let has_items = names.contains("items");
        let mut wanted = BTreeSet::from(["name", "incarnation", "this_computer_only"]);
        if has_items {
            assert!(is_kept, "versions are only named to keep it");
            wanted.insert("items");
        }
        assert_eq!(names, wanted);
        if !is_kept && self.sync_off[own] {
            return refusal("sync_not_ready");
        }
        let name = name_of(asked["name"].as_str().unwrap());
        let Some(row) = self.vaults[own].get(name) else {
            return refusal("not_found");
        };
        if asked["incarnation"] != incarnation(row.life) {
            return refusal("row_changed");
        }
        if row.is_broken {
            return refusal("this_computer_only_not_applicable");
        }
        if row.is_only == is_kept {
            // Nobody is asked, and nothing changes.
            return answer(json!({"this_computer_only": is_kept}));
        }
        if is_kept {
            match (row.items.is_empty(), has_items) {
                (false, false) => return refusal("statement_outdated"),
                (true, true) => return refusal("invalid_params"),
                _ => {}
            }
            if has_items && items(&row.items) != asked["items"] {
                return refusal("not_found");
            }
        }
        // The person is asked.
        match random.below(8) {
            0 => return refusal("approval_declined"),
            1 => return refusal("approval_unavailable"),
            _ => {}
        }
        match is_kept {
            true => self.keep(own, name),
            false => self.share(own, name),
        }
        answer(json!({"this_computer_only": is_kept}))
    }

    /// What happens at the computers themselves.
    fn step(&mut self, random: &mut Random) {
        let (own, name) = (random.below(3), NAMES[random.below(3)]);
        match random.below(16) {
            0 | 1 => {
                // Somebody saves it, or puts another value in its place.
                let is_there = self.vaults[own].get(name);
                if is_there.is_some_and(|row| row.is_only) || !random.once_in(2) {
                    return;
                }
                if let Some(row) = is_there {
                    self.alive.remove(&row.value.clone());
                }
                // Another computer's old value is replaced with it.
                for rows in &self.vaults {
                    if let Some(row) = rows.get(name).filter(|row| !row.is_only) {
                        self.alive.remove(&row.value);
                    }
                }
                let (life, value, item) = (self.next(), self.next(), self.next());
                let items = if random.once_in(5) {
                    vec![]
                } else {
                    vec![(item, 1)]
                };
                if !items.is_empty() {
                    self.tells(own, name, &What::New(value, items.clone()));
                }
                let saved = Saved {
                    life,
                    value,
                    items,
                    is_only: false,
                    is_broken: false,
                    has_conflict: false,
                };
                self.vaults[own].insert(name, saved);
                self.alive.insert(value);
            }
            2 if random.once_in(3) => self.remove(own, name),
            3 if random.once_in(3) => {
                // The file is damaged, on this computer alone.
                let is_moving = self.news.iter().any(|news| news.name == name);
                if let Some(row) = self.vaults[own].get_mut(name) {
                    row.is_broken = true;
                    if row.is_only || is_moving {
                        // The others are about to delete theirs, or haven't got it yet.
                        self.alive.remove(&row.value);
                    }
                }
                self.lets_go_what_is_lost();
            }
            4 if random.once_in(4) => {
                // Two values under one name, until one is chosen.
                let item = self.next();
                if let Some(row) = self.vaults[own].get_mut(name)
                    && !row.items.is_empty()
                {
                    row.has_conflict = !row.has_conflict;
                    match row.has_conflict {
                        true => row.items.push((item, 1)),
                        false => row.items.truncate(1),
                    }
                }
            }
            5 if random.once_in(3) => {
                if self.vaults[own]
                    .get(name)
                    .is_some_and(|row| !row.is_broken && !row.has_conflict)
                {
                    match self.vaults[own][name].is_only {
                        true => self.share(own, name),
                        false => self.keep(own, name),
                    }
                }
            }
            6 => self.silent[own] = !self.silent[own] && random.once_in(2),
            7 => self.sync_off[own] = random.once_in(4),
            8 => {
                let id = incarnation(self.next());
                if self.vaults[own].contains_key(name) && self.grants.len() < 4 {
                    self.grants.insert(id, (own, name));
                }
            }
            _ => {}
        }
        // The news travels, each at its own pace.
        if !self.news.is_empty() && random.once_in(6) {
            let news = self.news.remove(random.below(self.news.len()));
            self.hears(news);
            let vaults = &self.vaults;
            self.grants
                .retain(|_, (on, name)| vaults[*on].contains_key(name));
        }
        self.looks_back();
    }

    fn looks_back(&mut self) {
        for (own, rows) in self.vaults.iter().enumerate() {
            for (name, row) in rows {
                self.has_been.insert((own, name, row.is_only));
            }
        }
    }

    fn is_somewhere(&self, value: u64) -> bool {
        let mut all = self.vaults.iter().flat_map(BTreeMap::values);
        all.any(|row| row.value == value && !row.is_broken)
    }

    /// Damage isn't the phone's work.
    fn lets_go_what_is_lost(&mut self) {
        let lost: Vec<u64> = (self.alive.iter().copied())
            .filter(|value| !self.is_somewhere(*value))
            .collect();
        for value in lost {
            self.alive.remove(&value);
        }
    }

    fn holds(&self) {
        for value in &self.alive {
            assert!(
                self.is_somewhere(*value),
                "the last {value} is deleted: {:?}",
                self.vaults
            );
        }
    }
}

struct Flight {
    call: Call,
    answer: Option<Vec<u8>>,
}

/// A secret that the phone has been told is kept on one computer, by its own change.
#[derive(Debug)]
struct KeptThere {
    name: &'static str,
    on: usize,
    items: Value,
}

/// What the person has asked for, until it goes out.
#[derive(Debug)]
struct Wanted {
    name: String,
    on: usize,
    is_kept: bool,
    /// The versions on the card that was tapped, or those of the picked computer.
    items: Vec<Option<Value>>,
}

#[derive(Default)]
struct Phone {
    /// The rows of each computer's newest list. After a newer question has come to nothing, an older one can still be answered, and
    /// then the phone may go by either.
    told: Told,
    /// The newest question for a list that was answered, and the newest one that has ended in any way.
    answered: [Option<CallId>; 3],
    over: [Option<CallId>; 3],
    wanted: Vec<Wanted>,
    kept: Vec<KeptThere>,
    sending: BTreeMap<CallId, Value>,
    to_sign: Option<(SheetId, String)>,
    memory: Option<Vec<u8>>,
    signed: BTreeSet<String>,
}

/// The newest rows of each computer.
type Told = [Vec<Vec<Value>>; 3];

fn rows_in<'a>(told: &'a Told, on: usize, name: &str) -> Vec<&'a Value> {
    let rows = told[on].iter().flatten();
    rows.filter(|row| row["name"] == name).collect()
}

impl Phone {
    /// What it has said of this secret last.
    fn rows(&self, on: usize, name: &str) -> Vec<&Value> {
        rows_in(&self.told, on, name)
    }

    /// A later tap for the same secret and computer takes the place of one that still waits for that computer's list: the card has
    /// another value by then, or it wouldn't offer it.
    fn wants(&mut self, wanted: Wanted) {
        (self.wanted).retain(|one| (&one.name, one.on) != (&wanted.name, wanted.on));
        self.wanted.push(wanted);
    }

    /// The versions that the card shows.
    fn items_on(&self, card: &Card) -> Vec<Option<Value>> {
        let rows = self.rows(index_of(&card.key.vault), &card.key.name);
        rows.into_iter().map(Self::items_of).collect()
    }

    fn items_of(row: &Value) -> Option<Value> {
        let all = row.get("sync")?["items"].as_array()?;
        let mut all = all.clone();
        all.sort_by_key(|one| one["item_id"].as_str().unwrap().to_owned());
        Some(all.into())
    }

    /// No other computer keeps these versions, as far as the phone knows.
    fn is_kept_elsewhere(&self, on: usize, name: &str, items: Option<&Value>) -> bool {
        (self.kept.iter()).any(|one| one.on != on && one.name == name && Some(&one.items) == items)
    }

    /// How a question for a list has ended.
    fn hears_a_list(&mut self, on: usize, id: CallId, body: Option<&[u8]>) {
        let is_newest = self.over[on] < Some(id);
        self.over[on] = self.over[on].max(Some(id));
        let Some(body) = body.filter(|_| self.answered[on] < Some(id)) else {
            return;
        };
        self.answered[on] = Some(id);
        let body: Value = serde_json::from_slice(body).unwrap();
        let rows = body["result"]["secrets"].as_array().unwrap().clone();
        if is_newest {
            self.told[on].clear();
        }
        self.kept.retain(|one| {
            let row = rows.iter().find(|row| row["name"] == one.name);
            one.on != on || row.is_some_and(|row| row.get("this_computer_only").is_some())
        });
        self.told[on].push(rows);
    }
}

#[test]
fn whatever_happens_the_last_copy_stays_and_the_named_computer_has_it() {
    let mut count: BTreeMap<&str, u32> = BTreeMap::new();
    cases(600, |random| {
        let mut world = World::default();
        for name in NAMES {
            let (life, value, item) = (world.next(), world.next(), world.next());
            let items = vec![(item, 1)];
            let saved = Saved {
                life,
                value,
                items: items.clone(),
                is_only: false,
                is_broken: false,
                has_conflict: false,
            };
            world.vaults[0].insert(name, saved);
            world.alive.insert(value);
            for on in 1..3 {
                world.hears(News {
                    on,
                    name,
                    what: What::New(value, items.clone()),
                });
            }
        }
        // Some may be too old for it. With only one that can do it, there's no sheet.
        let can: [bool; 3] = std::array::from_fn(|_| !random.once_in(3));
        let paired: Vec<Computer> = (0..3)
            .map(|index| Computer {
                keeps_alone: Some(can[index]),
                deletes_elsewhere: false,
                offers_revoke: true,
                edits_keys: None,
                ..computer(index)
            })
            .collect();
        let mut phone = Phone::default();
        let mut flights: Vec<Flight> = Vec::new();
        let mut here = [true; 3];
        let mut all = Secrets::new();
        all.set_computers(paired.clone(), NOW);
        for index in 0..3 {
            all.session(&key(index), true, NOW);
        }
        all.open(NOW);
        for _ in 0..220 {
            world.step(random);
            let page = all.page(NOW);
            let cards = page.list.map(|list| list.cards).unwrap_or_default();
            let said_before = page.said.last().map_or(0, |said| said.id);
            let card = (!cards.is_empty()).then(|| cards[random.below(cards.len())].clone());
            let does = match all.sheet() {
                Some(Sheet::Keep(_)) if !random.once_in(5) => 7 + random.below(2),
                Some(Sheet::Delete(_)) if random.once_in(2) => 9,
                _ => random.below(16),
            };
            match (does, card) {
                (0, _) => all.open(NOW),
                (1, _) => {
                    let one = random.below(3);
                    here[one] = !here[one] || random.once_in(2);
                    all.session(&key(one), false, NOW);
                    if here[one] {
                        all.session(&key(one), true, NOW);
                    }
                }
                (2..=6, Some(card)) => {
                    let on_card = |on: usize, is_kept| Wanted {
                        name: card.key.name.to_string(),
                        on,
                        is_kept,
                        items: phone.items_on(&card),
                    };
                    match (&card.keeping.offers, card.keeping.works.is_ok()) {
                        (KeepOffer::Choose, works) => {
                            assert_eq!(all.press_keep(&card.key).is_some(), works);
                        }
                        (KeepOffer::KeepOn(at), works) => {
                            if works {
                                phone.wants(on_card(index_of(&at.key), true));
                            }
                            all.keep_on(&card.key, &at.key);
                        }
                        (KeepOffer::Share, works) if random.once_in(2) => {
                            if works {
                                phone.wants(on_card(index_of(&card.key.vault), false));
                            }
                            all.share(&card.key);
                        }
                        // What isn't offered does nothing, whoever taps on it.
                        _ => {
                            assert_eq!(all.press_keep(&card.key), None);
                            if card.keeping.offers != KeepOffer::Share {
                                all.share(&card.key);
                            }
                        }
                    }
                }
                (7, _) => {
                    if let Some(Sheet::Keep(question)) = all.sheet() {
                        all.pick(question.id, &key(random.below(3)));
                    }
                }
                (8, _) => {
                    if let Some(Sheet::Keep(question)) = all.sheet() {
                        let named = random.below(3);
                        let picked = question.computers.iter().find(|one| one.is_picked);
                        let is_it = picked.is_some_and(|one| one.computer.key == key(named));
                        if question.can_keep && is_it {
                            phone.wants(Wanted {
                                name: question.name.to_string(),
                                on: named,
                                is_kept: true,
                                items: (phone.rows(named, &question.name).into_iter())
                                    .map(Phone::items_of)
                                    .collect(),
                            });
                        }
                        all.keep_picked(question.id, &key(named));
                    }
                }
                (9 | 10, _) => match all.sheet() {
                    Some(Sheet::Delete(question)) => all.confirm(question.id),
                    Some(Sheet::Revoke(question)) => all.confirm(question.id),
                    _ => {}
                },
                (11, Some(card)) => {
                    let is_offered = card.delete == Delete::Offered;
                    assert_eq!(all.press_delete(&card.key).is_some(), is_offered);
                }
                (12, Some(card)) => {
                    if let Some(row) = card.here.first() {
                        assert_eq!(all.press_revoke(&row.key, NOW).is_some(), row.can_revoke);
                    }
                }
                (13, _) if random.once_in(8) => {
                    // The app ends. What is on its way is still done.
                    for flight in flights.drain(..) {
                        let own = index_of(&flight.call.computer);
                        if flight.answer.is_none() && !world.silent[own] && random.once_in(2) {
                            world.takes(own, &flight.call, random);
                        }
                    }
                    phone = Phone {
                        memory: phone.memory,
                        ..Phone::default()
                    };
                    all = Secrets::new();
                    all.set_computers(paired.clone(), NOW);
                    all.restore(phone.memory.as_deref());
                    for (index, is_here) in here.iter().enumerate() {
                        all.session(&key(index), *is_here, NOW);
                    }
                    all.open(NOW);
                    *count.entry("a new start").or_default() += 1;
                }
                (14, _) if random.once_in(6) => all.close(),
                _ => {}
            }
            if random.once_in(2)
                && let Some((sheet, request)) = phone.to_sign.take()
            {
                let signed = json!({"request": request, "signature": world.next()}).to_string();
                all.signed(sheet, Ok(signed));
            }
            // What a tap has sent goes by the lists from before the next one comes.
            let at_the_tap: Vec<Order> = all.orders();
            let told_then = phone.told.clone();
            // The vaults work, and the network carries.
            for flight in &mut flights {
                let own = index_of(&flight.call.computer);
                if flight.answer.is_none() && !world.silent[own] && random.once_in(2) {
                    flight.answer = Some(world.takes(own, &flight.call, random));
                    world.looks_back();
                }
            }
            if !flights.is_empty() && random.once_in(2) {
                let flight = flights.swap_remove(random.below(flights.len()));
                let own = index_of(&flight.call.computer);
                let end = match &flight.answer {
                    Some(answer) if !random.once_in(5) => End::Answer(answer),
                    Some(_) => End::NotKnown,
                    None if random.once_in(2) => {
                        if random.once_in(2) {
                            world.takes(own, &flight.call, random);
                            world.looks_back();
                        }
                        End::NotKnown
                    }
                    None => End::NotSent,
                };
                if flight.call.operation == "secret.list" {
                    let body = match end {
                        End::Answer(body) => Some(body),
                        _ => None,
                    };
                    phone.hears_a_list(own, flight.call.id, body);
                }
                if let (End::Answer(body), KEEPS) = (end, flight.call.operation) {
                    let body: Value = serde_json::from_slice(body).unwrap();
                    let sent = &phone.sending[&flight.call.id];
                    if body["result"]["this_computer_only"] == true && sent.get("items").is_some() {
                        phone.kept.push(KeptThere {
                            name: name_of(sent["name"].as_str().unwrap()),
                            on: own,
                            items: sent["items"].clone(),
                        });
                    }
                }
                assert_eq!(all.ended(flight.call.id, end, clocks(NOW)), None);
            }

            let later = all.orders();
            let told_now = phone.told.clone();
            let orders = at_the_tap.into_iter().map(|order| (order, &told_then));
            let orders = orders.chain(later.into_iter().map(|order| (order, &told_now)));
            for (order, told) in orders {
                match order {
                    Order::Ask(call) => flights.push(Flight { call, answer: None }),
                    Order::Change(call) => {
                        let own = index_of(&call.computer);
                        let sent = params(&call);
                        match call.operation {
                            KEEPS => {
                                let name = sent["name"].as_str().unwrap();
                                let is_kept = sent["this_computer_only"] == true;
                                let is_it = |one: &Wanted| {
                                    (&*one.name, one.on, one.is_kept) == (name, own, is_kept)
                                };
                                let its = phone.wanted.iter().position(is_it);
                                let its = its.unwrap_or_else(|| {
                                    panic!("nobody has named this computer: {call:?}")
                                });
                                let wanted = phone.wanted.remove(its);
                                // The row is this computer's own, as it has told it last.
                                let rows = rows_in(told, own, name);
                                let is_its = |row: &&Value| {
                                    // With "share" no versions are named, and with "keep" exactly those of the row.
                                    let items = Phone::items_of(row).filter(|_| is_kept);
                                    row["incarnation"] == sent["incarnation"]
                                        && row.get("this_computer_only").is_none() == is_kept
                                        && items.as_ref() == sent.get("items")
                                };
                                let row = rows.into_iter().find(is_its);
                                let row =
                                    row.unwrap_or_else(|| panic!("it hasn't said this: {sent}"));
                                if is_kept {
                                    assert!(wanted.items.contains(&sent.get("items").cloned()));
                                    assert!(
                                        row.get("sync_conflict").is_none(),
                                        "one is chosen first"
                                    );
                                    assert_eq!(
                                        row["state"], "active",
                                        "the others have the good ones"
                                    );
                                    let is_elsewhere =
                                        phone.is_kept_elsewhere(own, name, sent.get("items"));
                                    assert!(!is_elsewhere, "it would be on two computers");
                                }
                                let name = name_of(name);
                                world.has_been.remove(&(own, name, is_kept));
                                let now = world.vaults[own].get(name).map(|row| row.is_only);
                                if now == Some(is_kept) {
                                    world.has_been.insert((own, name, is_kept));
                                }
                                phone.sending.insert(call.id, sent);
                                let what = if is_kept { "a keep" } else { "a share" };
                                *count.entry(what).or_default() += 1;
                                if all.page(NOW).kept
                                    != (Kept::At {
                                        computer: at(own),
                                        everywhere: true,
                                    })
                                {
                                    *count
                                        .entry("at another computer than the page's")
                                        .or_default() += 1;
                                }
                            }
                            "secret.delete" if sent["name"].is_null() => {
                                let request = sent["request"].as_str().unwrap();
                                assert!(
                                    phone.signed.insert(call.params.as_str().to_owned()),
                                    "a second time"
                                );
                                let (at, name, saved) = &world.requests[request];
                                assert_eq!(*at, own);
                                let its = items(&saved.items);
                                let is_elsewhere = phone.is_kept_elsewhere(own, name, Some(&its));
                                assert!(!is_elsewhere, "the one that is kept would be spared");
                                *count.entry("a delete").or_default() += 1;
                            }
                            "secret.revoke_grant" => *count.entry("a revoke").or_default() += 1,
                            _ => {}
                        }
                        flights.push(Flight { call, answer: None });
                    }
                    Order::Sign(sheet, statement) => {
                        phone.to_sign = Some((sheet, statement.request_id().to_owned()));
                    }
                    Order::Remember(bytes) => phone.memory = Some(bytes),
                    Order::Wipe => {}
                    other => panic!("{other:?}"),
                }
            }

            world.holds();
            if let Some(Sheet::Keep(question)) = all.sheet() {
                let mut computers = question.computers.iter();
                if computers.any(|one| matches!(one.state, ChoiceState::NotTheSame(_))) {
                    *count.entry("not the same on the sheet").or_default() += 1;
                }
            }
            let page = all.page(NOW);
            for said in page.said.iter().filter(|said| said.id > said_before) {
                let is_kept = match &said.what {
                    Ended::KeptOnOne(end) => (true, end),
                    Ended::SharedAgain(end) => (false, end),
                    _ => continue,
                };
                let on = (0..3)
                    .find(|index| *said.computer == *at(*index).name)
                    .unwrap();
                match is_kept {
                    (is_kept, KeepEnd::Done) => {
                        let has_been = (on, name_of(&said.name), is_kept);
                        assert!(
                            world.has_been.contains(&has_been),
                            "it isn't done: {said:?}"
                        );
                        *count.entry("done").or_default() += 1;
                    }
                    (_, KeepEnd::NotTheSame(_)) => *count.entry("not the same").or_default() += 1,
                    _ => *count.entry("not done").or_default() += 1,
                }
                // Whatever comes out later has to be asked for anew.
                if *is_kept.1 != KeepEnd::Done {
                    let is_it = |one: &Wanted| (&*one.name, one.on) == (&*said.name, on);
                    phone.wanted.retain(|one| !is_it(one));
                }
            }
            let Some(list) = page.list else {
                continue;
            };
            let Kept::At {
                computer: lives, ..
            } = &page.kept
            else {
                panic!("a list of nobody");
            };
            for card in &list.cards {
                let own = index_of(&card.key.vault);
                let is_only = card.only_on.is_some();
                let is_its = |row: &&Value| {
                    row["incarnation"] == *card.key.incarnation
                        && row.get("this_computer_only").is_some() == is_only
                };
                let mut rows = phone.rows(own, &card.key.name).into_iter();
                assert!(
                    rows.any(|row| is_its(&row)),
                    "it hasn't said this: {card:?}"
                );
                assert!(card.only_on.is_none() || card.only_on == Some(at(own)));
                assert!(
                    is_only || lives.key == card.key.vault,
                    "that's the business of the page's vault"
                );
                if card.is_silent {
                    let is_idle = card.keeping.works.is_err() && card.delete != Delete::Offered;
                    assert!(is_idle && card.here.iter().all(|row| !row.can_revoke));
                }
                if card
                    .keeping
                    .change
                    .as_ref()
                    .is_some_and(|its| its.how_far == HowFar::NotHeardHere)
                {
                    assert_ne!(card.delete, Delete::Offered);
                    *count.entry("not heard there").or_default() += 1;
                }
                if lives.key != card.key.vault {
                    *count.entry("a card of another computer").or_default() += 1;
                }
            }
        }
    });
    let enough = [
        ("a keep", 800),
        ("a share", 300),
        ("a delete", 80),
        ("a revoke", 50),
        ("at another computer than the page's", 150),
        ("done", 400),
        ("not done", 300),
        ("not the same", 5),
        ("not the same on the sheet", 20),
        ("not heard there", 700),
        ("a card of another computer", 1_000),
        ("a new start", 300),
    ];
    for (what, least) in enough {
        let found = count.get(what).copied().unwrap_or_default();
        assert!(
            found >= least,
            "{what}: {found}. The cases have to happen: {count:?}"
        );
    }
}
