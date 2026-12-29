//! Three computers whose permissions and refusals come, change, end and are removed from elsewhere, with refusals that keep
//! permissions from counting, a module that changes its name, answers that get lost and lists that aren't complete. After each
//! step, whatever was there according to the last word of a computer is on the page, nothing is called removed that isn't, and
//! only that list says what counts.

use std::collections::{BTreeMap, BTreeSet};

use crate::support::*;

/// The second module has the rules that the page of a connection shows, too.
const MODULES: [&str; 2] = ["vault", "plexus"];

/// A module that the person has installed. It holds some of the permissions and refusals.
const INSTALLED: &str = "key-guard";

fn refuses(row: &Value) -> bool {
    row["effect"] == "deny"
}

/// The truth on one computer.
#[derive(Default)]
struct World {
    modules: [Guard; 2],
    is_silent: bool,
}

#[derive(Default)]
struct Guard {
    /// What is allowed, with the row and whether a revoke is kept.
    live: BTreeMap<String, (Value, bool)>,
    is_off: bool,
    /// It can't read this one of its own rows.
    unread: Option<String>,
    is_unnamed: bool,
    /// What Approvals has read last, and whether that was all.
    memory: Option<(BTreeSet<String>, bool)>,
}

impl World {
    /// What Approvals answers now.
    fn answer(&mut self, params: &str) -> Vec<u8> {
        let mut modules = Vec::new();
        for (guard, name) in self.modules.iter_mut().zip(MODULES) {
            if guard.is_unnamed {
                continue;
            }
            let row = |id: &String| {
                let (row, pending) = &guard.live[id];
                let more = if *pending {
                    json!({"revoke_pending": {"requested_at_ms": 1}})
                } else {
                    json!({})
                };
                with(row.clone(), more)
            };
            let mut entry = json!({"module": name});
            if guard.is_off {
                entry["status"] = "unreachable".into();
                if let Some((ids, is_whole)) = &guard.memory {
                    let rows: Vec<Value> = ids
                        .iter()
                        .filter(|id| guard.live.contains_key(*id))
                        .map(row)
                        .collect();
                    entry["last_read"] = json!({"read_at_ms": 1, "grants": rows});
                    if !is_whole {
                        entry["last_read"]["incomplete"] = true.into();
                    }
                }
            } else {
                let ids: BTreeSet<String> = guard
                    .live
                    .keys()
                    .filter(|id| Some(*id) != guard.unread.as_ref())
                    .cloned()
                    .collect();
                entry["status"] = "ok".into();
                entry["grants"] = ids.iter().map(row).collect();
                let is_whole = guard.unread.is_none();
                if !is_whole {
                    entry["incomplete"] = true.into();
                }
                guard.memory = Some((ids, is_whole));
            }
            modules.push(entry);
        }
        // Like the real one, the version is made of nothing but what the list says.
        let version = json!(modules).to_string();
        let version = format!(
            "{:x}",
            version.bytes().fold(7_u64, |sum, byte| sum
                .wrapping_mul(31)
                .wrapping_add(byte.into()))
        );
        let params: Value = serde_json::from_str(params).expect("JSON");
        if params
            .get("since_version")
            .is_some_and(|since| *since == *version)
        {
            return unchanged(&version);
        }
        answer(&version, &modules)
    }

    /// What becomes of a removal. `Null` if no answer ever comes.
    fn revoke(&mut self, sending: &Call, change: Change, random: &mut Random) -> Value {
        let params = &sending.params;
        let params: Value = serde_json::from_str(params).expect("JSON");
        let target = params.get("targets").map_or(&params, |targets| &targets[0]);
        let id = target["id"].as_str().expect("an id");
        let name = target["module"].as_str().expect("a module");
        let guard = &mut self.modules[MODULES
            .iter()
            .position(|one| *one == name)
            .expect("a module")];
        let outcome = match guard.live.get_mut(id) {
            None => json!({"outcome": "already_gone"}),
            Some((row, _))
                if target.get("grant_id").is_some()
                    && target["grant_id"] != row["fleet"]["grant_id"] =>
            {
                json!({"outcome": "refused", "code": "row_changed"})
            }
            // The person is asked who they are. They don't want to, or it takes them too long.
            Some((row, _)) if refuses(row) && random.once_in(4) => {
                json!({"outcome": "refused", "code": "operator_confirmation_declined"})
            }
            // Their phone is gone while the computer waits for it.
            Some((row, _)) if refuses(row) && random.once_in(4) => return Value::Null,
            Some((_, pending)) if guard.is_off => {
                *pending = true;
                json!({"outcome": "pending"})
            }
            Some(_) if random.once_in(8) => {
                json!({"outcome": "refused", "code": "operator_confirmation_declined"})
            }
            Some(_) if random.once_in(8) => json!({"outcome": "module_unreachable"}),
            Some((row, _)) => {
                let expected = if refuses(row) {
                    Change::AllowAgain
                } else {
                    Change::Revoke
                };
                assert_eq!(change, expected, "the person has agreed to something else");
                guard.live.remove(id);
                json!({"outcome": random.one_of(&["revoked", "stopping"])})
            }
        };
        match params.get("targets") {
            None => outcome,
            Some(_) => json!({"results": [with(outcome, json!({"id": id, "module": name}))]}),
        }
    }
}

/// What the phone was told, kept in the simplest way there is: for each module what may still be there.
#[derive(Default)]
struct Told {
    /// Each row as it came last, and whether the newest list has it.
    rows: BTreeMap<&'static str, BTreeMap<String, (Value, bool)>>,
    /// The modules of which the newest list has everything.
    whole: BTreeSet<&'static str>,
    newest: Option<AskId>,
}

impl Told {
    fn hear(&mut self, ask: AskId, body: &[u8]) {
        if self.newest.is_some_and(|newest| ask < newest) {
            return;
        }
        self.newest = Some(ask);
        let body: Value = serde_json::from_slice(body).expect("JSON");
        let Some(modules) = body["modules"].as_array() else {
            // Nothing has changed.
            return;
        };
        for (_, is_new) in self.rows.values_mut().flat_map(BTreeMap::values_mut) {
            *is_new = false;
        }
        self.whole.clear();
        for entry in modules {
            let name = MODULES
                .iter()
                .find(|name| entry["module"] == **name)
                .expect("a module");
            let part = if entry["status"] == "ok" {
                entry
            } else {
                &entry["last_read"]
            };
            let Some(rows) = part["grants"].as_array() else {
                continue;
            };
            let known = self.rows.entry(name).or_default();
            if part.get("incomplete").is_none() {
                known.clear();
                self.whole.insert(name);
            }
            for row in rows {
                let id = row["id"].as_str().expect("an id").to_owned();
                known.insert(id, (row.clone(), true));
            }
        }
    }

    /// Whether the newest list has this permission and says that something stops it, with the words of what does.
    fn stop(&self, module: &str, id: &str) -> Option<Option<&Value>> {
        let rows = &self.rows[module];
        let (row, is_new) = &rows[id];
        let by = row.get("stopped_by").filter(|_| *is_new)?.as_str();
        let other = rows.get(by.expect("an id")).filter(|(row, _)| refuses(row));
        Some(other.map(|(row, _)| &row["scope_label"]))
    }
}

struct Reading {
    computer: usize,
    ask: Ask,
    /// What the computer has answered. It can take a while until the phone has it.
    answer: Option<Vec<u8>>,
}

struct Sending {
    computer: usize,
    call: Call,
    change: Change,
    answer: Option<Value>,
}

#[test]
fn whatever_happens_nothing_that_is_allowed_is_lost_and_nothing_looks_revoked_that_is_not() {
    let mut revoked = 0;
    let mut joined = 0;
    let mut allowed_again = 0;
    let mut led_to_a_refusal = 0;
    let mut nameless = 0;
    let mut prepared = 0;
    let mut not_here = 0;
    let mut on_some = 0;
    let mut on_all = 0;
    cases(1_000, |random| {
        let mut worlds: [World; 3] = Default::default();
        let mut told: [Told; 3] = Default::default();
        let mut all = paired(3);
        let mut readings: Vec<Reading> = Vec::new();
        let mut sendings: Vec<Sending> = Vec::new();
        let mut number = 0;
        let mut named: Option<(usize, String)> = None;
        for _ in 0..150 {
            let on = random.below(3);
            let guard = random.below(2);
            match random.below(31) {
                0..=2 => {
                    number += 1;
                    let id = format!("grant-{number}");
                    let name = json!({"module": MODULES[guard]});
                    let is_refusal = random.once_in(3);
                    let on_all = random.once_in(if is_refusal { 4 } else { 2 });
                    let mut more = if is_refusal {
                        json!({"effect": "deny"})
                    } else {
                        json!({})
                    };
                    if guard == 1 {
                        more["scope"] = "target_rule".into();
                    }
                    let is_installed = random.once_in(4);
                    if is_installed {
                        more["holder"] =
                            json!({"kind": "installed_module", "module_id": INSTALLED});
                    }
                    for (index, world) in worlds.iter_mut().enumerate() {
                        if on_all || index == on {
                            let row = if on_all {
                                shared(&id, &["applied"; 3])
                            } else {
                                row(&id)
                            };
                            let mut row = with(with(row, name.clone()), more.clone());
                            if on_all && is_refusal {
                                row["fleet"] =
                                    shared_refusal(&id, &["applied"; 3])["fleet"].clone();
                            }
                            if is_installed {
                                row = without(row, "agent_id");
                            }
                            let live = &mut world.modules[guard].live;
                            live.insert(id.clone(), (row, false));
                        }
                    }
                }
                // It ends, or somebody else has revoked it.
                3 | 4 => {
                    let live = &mut worlds[on].modules[guard].live;
                    if let Some(id) = live.keys().next().cloned() {
                        live.remove(&id);
                    }
                }
                5 => {
                    let guard = &mut worlds[on].modules[guard];
                    if let Some((_, (row, _))) = guard.live.iter_mut().next_back() {
                        row["scope_label"] = format!("another text {}", random.below(3)).into();
                    }
                }
                6 | 7 => {
                    let guard = &mut worlds[on].modules[guard];
                    guard.is_off = !guard.is_off;
                    if guard.is_off && random.once_in(3) {
                        guard.memory = None;
                    }
                    if !guard.is_off {
                        // What was kept is done now, or the module refuses it and the row stays.
                        let is_done = !random.once_in(3);
                        guard
                            .live
                            .retain(|_, (_, pending)| !(std::mem::take(pending) && is_done));
                    }
                }
                8 => {
                    let guard = &mut worlds[on].modules[guard];
                    guard.unread = match &guard.unread {
                        None => guard.live.keys().next().cloned(),
                        Some(_) => None,
                    };
                }
                9 => {
                    let guard = &mut worlds[on].modules[guard];
                    guard.is_unnamed = !guard.is_unnamed;
                }
                10 => worlds[on].is_silent = !worlds[on].is_silent,
                11..=13 => {
                    let ask = all.ask(&key(on)).expect("paired");
                    readings.push(Reading {
                        computer: on,
                        ask,
                        answer: None,
                    });
                }
                14 | 15 => {
                    let mut rows = all_rows(&all);
                    if random.once_in(2) {
                        rows.retain(|row| row.offer == Offer::AllowAgain);
                    }
                    if !rows.is_empty() {
                        for ask in all.press(&random.one_of(&rows).key) {
                            let computer = (0..3)
                                .find(|index| key(*index) == ask.computer)
                                .expect("paired");
                            readings.push(Reading {
                                computer,
                                ask,
                                answer: None,
                            });
                        }
                    }
                }
                16 | 17 | 24..=27 => {
                    if let Some(Asking::Ask(asked)) = all.asking() {
                        let asked = asked.clone();
                        let choice = random.one_of(&asked.choices);
                        allowed_again += u32::from(asked.change == Change::AllowAgain);
                        for call in all.confirm(asked.id, choice) {
                            let computer = (0..3)
                                .find(|index| key(*index) == call.computer)
                                .expect("paired");
                            sendings.push(Sending {
                                computer,
                                call,
                                change: asked.change,
                                answer: None,
                            });
                        }
                    }
                }
                // A refusal begins or ends to cover a permission. Sometimes nobody knows the refusal.
                18..=20 => {
                    let live = &mut worlds[on].modules[guard].live;
                    let (no, yes): (Vec<_>, Vec<_>) =
                        live.iter().partition(|(_, (row, _))| refuses(row));
                    let ids = |all: Vec<(&String, _)>| -> Vec<String> {
                        all.into_iter().map(|(id, _)| id.clone()).collect()
                    };
                    let mut no = ids(no);
                    let yes = ids(yes);
                    no.push("nobody".to_owned());
                    if !yes.is_empty() {
                        let (row, _) = live.get_mut(random.one_of(&yes)).expect("it's there");
                        if random.once_in(4) {
                            *row = without(row.clone(), "stopped_by");
                        } else {
                            row["stopped_by"] = random.one_of(&no).as_str().into();
                        }
                    }
                }
                21 | 22 => {
                    let name = random.one_of(&["Key Guard", "Credential Vault"]);
                    let everywhere = random.once_in(2);
                    for world in &mut worlds {
                        for (row, _) in world.modules.iter_mut().flat_map(|it| it.live.values_mut())
                        {
                            if row["holder"]["module_id"] == INSTALLED
                                && (everywhere || random.once_in(3))
                            {
                                row["holder"]["label"] = (*name).into();
                            }
                        }
                    }
                }
                // "Remove…" on the page of a connection, whose own list may be an old one.
                23 => {
                    let id = format!("grant-{}", 1 + random.below(number + 1));
                    for ask in all.press_id(&key(on), MODULES[1], &id) {
                        let computer = (0..3)
                            .find(|index| key(*index) == ask.computer)
                            .expect("paired");
                        readings.push(Reading {
                            computer,
                            ask,
                            answer: None,
                        });
                    }
                    named = Some((on, id));
                }
                _ => {}
            }
            if let Some(prepare) = all.to_prepare() {
                prepared += 1;
                let refusal = json!({"outcome": "refused", "code": "row_changed", "targets": []});
                let refusal = refusal.to_string();
                let came = match random.once_in(2) {
                    true => Came::Answer(refusal.as_bytes()),
                    false => Came::NoAnswer,
                };
                let _ = all.prepared(prepare.id, came);
            }
            // The computers work and the network carries, each at its own pace.
            for reading in &mut readings {
                let world = &mut worlds[reading.computer];
                if reading.answer.is_none() && !world.is_silent && random.once_in(2) {
                    reading.answer = Some(world.answer(&reading.ask.params));
                }
            }
            for sending in &mut sendings {
                let world = &mut worlds[sending.computer];
                if sending.answer.is_none() && !world.is_silent && random.once_in(3) {
                    sending.answer = Some(world.revoke(&sending.call, sending.change, random));
                }
            }
            if !readings.is_empty() && random.once_in(2) {
                let reading = readings.swap_remove(random.below(readings.len()));
                match &reading.answer {
                    Some(answer) if !random.once_in(6) => {
                        told[reading.computer].hear(reading.ask.id, answer);
                        let taken = all.heard(reading.ask.id, Came::Answer(answer), NOW);
                        // "Unchanged" can be about a list that an older answer has replaced meanwhile. Then it says nothing.
                        let is_whole = String::from_utf8_lossy(answer).contains("modules");
                        assert!(taken.unexpected.is_none() || !is_whole);
                    }
                    _ => {
                        let newest = &mut told[reading.computer].newest;
                        *newest = (*newest).max(Some(reading.ask.id));
                        let _ = all.heard(reading.ask.id, Came::NoAnswer, NOW);
                    }
                }
            }
            if !sendings.is_empty() && random.once_in(2) {
                let sending = sendings.swap_remove(random.below(sendings.len()));
                let ended = match &sending.answer {
                    None => all.ended(sending.call.id, End::NotSent),
                    Some(Value::Null) => all.ended(sending.call.id, End::NotKnown),
                    Some(_) if random.once_in(4) => all.ended(sending.call.id, End::NotKnown),
                    Some(answer) => {
                        all.ended(sending.call.id, End::Answer(answer.to_string().as_bytes()))
                    }
                };
                if let Some(ask) = ended.ask {
                    readings.push(Reading {
                        computer: sending.computer,
                        ask,
                        answer: None,
                    });
                }
            }
            if random.once_in(40) {
                // The app is started again, and what is on its way is lost.
                let kept: Vec<_> = (0..3).map(|index| all.to_keep(&key(index))).collect();
                all = paired(3);
                for (index, kept) in kept.iter().enumerate() {
                    if let Some(kept) = kept {
                        assert!(all.restore(&key(index), kept));
                    }
                    told[index].newest = None;
                }
                readings.clear();
                sendings.clear();
                named = None;
            }

            let rows = all_rows(&all);
            let mut shown: [BTreeMap<&'static str, BTreeSet<String>>; 3] = Default::default();
            let mut rules: [BTreeMap<String, Removable>; 3] = Default::default();
            let mut revoked_rows: BTreeMap<(usize, String), &Row> = BTreeMap::new();
            for row in &rows {
                joined += u32::from(row.places.len() > 1);
                let id = row
                    .subject
                    .as_str()
                    .strip_prefix("key ")
                    .expect("the name of a key");
                let module = MODULES
                    .into_iter()
                    .find(|name| *name == &*row.module.id)
                    .expect("a module");
                let guard = MODULES
                    .iter()
                    .position(|name| *name == module)
                    .expect("a module");
                for place in &row.places {
                    let index = (0..3)
                        .find(|index| key(*index) == place.computer.key)
                        .expect("paired");
                    let is_new = shown[index]
                        .entry(module)
                        .or_default()
                        .insert(id.to_owned());
                    assert!(is_new, "{id} is there twice");
                    let (told_row, is_newest) = &told[index].rows[module][id];
                    let is_refusal = refuses(told_row);
                    let effect = if is_refusal {
                        Effect::Refused
                    } else {
                        Effect::Allowed
                    };
                    assert_eq!(row.effect, effect, "{id}");
                    // What counts is what the newest list says, and nothing else.
                    let stop = told[index].stop(module, id);
                    match (&place.stopped_by, stop) {
                        (None, None) | (Some(StoppedBy::Another), Some(None)) => {}
                        (Some(StoppedBy::Refusal(other)), Some(Some(words))) => {
                            assert_eq!(*words, *other.words.as_str());
                            assert!(rows.iter().any(|row| row.key == other.row));
                            led_to_a_refusal += 1;
                        }
                        other => panic!("{id}: {other:?}"),
                    }
                    assert!(row.counts || place.stopped_by.is_some());
                    let removable = match &place.state {
                        PlaceState::Revoking { asks_the_person } => {
                            assert_eq!(*asks_the_person, is_refusal);
                            Removable::Underway
                        }
                        PlaceState::Revoked { .. } => Removable::Removed,
                        PlaceState::Pending { .. } => Removable::Pending,
                        _ if !is_newest => Removable::NotOffered,
                        _ => Removable::Offered {
                            asks_the_person: is_refusal,
                        },
                    };
                    if matches!(removable, Removable::Offered { .. }) {
                        let offer = if is_refusal {
                            Offer::AllowAgain
                        } else {
                            Offer::Revoke
                        };
                        assert_eq!(row.offer, offer, "{id}");
                    }
                    if module == MODULES[1] {
                        rules[index].insert(id.to_owned(), removable);
                    }
                    if matches!(place.state, PlaceState::Revoked { .. }) {
                        revoked += 1;
                        let live = &worlds[index].modules[guard].live;
                        assert!(!live.contains_key(id), "{id} looks revoked and is allowed");
                    }
                }
                if row.revoked {
                    revoked_rows.insert((guard, id.to_owned()), row);
                }
            }
            for ((guard, id), row) in revoked_rows {
                for (index, world) in worlds.iter().enumerate() {
                    if !world.modules[guard].live.contains_key(&id) {
                        continue;
                    }
                    let module = MODULES[guard];
                    // It has a row of its own there, because it reads differently. Or that computer has said that it doesn't have
                    // it, before it got it. Its own word counts more than that of the others.
                    let has_own = shown[index]
                        .get(module)
                        .is_some_and(|ids| ids.contains(&id));
                    let says_no = told[index].whole.contains(module) && !has_own;
                    assert!(
                        has_own || says_no,
                        "{id} looks revoked everywhere: {row:#?}"
                    );
                }
            }
            for (index, told) in told.iter().enumerate() {
                for (module, ids) in &told.rows {
                    let shown = shown[index].get(module).cloned().unwrap_or_default();
                    let ids: BTreeSet<String> = ids.keys().cloned().collect();
                    assert_eq!(shown, ids, "{module} on {}", NAMES[index]);
                }
            }
            for (index, rules) in rules.into_iter().enumerate() {
                let handed_over = all.service_rules(&key(index)).into_iter();
                let handed_over: BTreeMap<String, Removable> =
                    handed_over.map(|(id, its)| (id.to_string(), its)).collect();
                assert_eq!(
                    handed_over, rules,
                    "for the connections of {}",
                    NAMES[index]
                );
            }
            // The installed module has a name only while all its rows give it the same one.
            let every_row = told.iter().flat_map(|told| told.rows.values());
            let every_row = every_row.flat_map(BTreeMap::values).map(|(row, _)| row);
            let its_names: BTreeSet<&str> = every_row
                .filter(|row| row["holder"]["module_id"] == INSTALLED)
                .filter_map(|row| row["holder"]["label"].as_str())
                .collect();
            let holders = all.page().holders;
            let installed = holders
                .iter()
                .find(|one| one.key == HolderKey::Installed(INSTALLED.into()));
            if let Some(installed) = installed {
                let only = (its_names.len() == 1).then(|| its_names.first()).flatten();
                assert_eq!(installed.name.as_deref(), only.copied());
                nameless += u32::from(its_names.len() > 1);
            }
            if all.asking() == Some(&Asking::NotHere) {
                let (index, id) = named.as_ref().expect("something was named");
                let rows = &told[*index].rows[MODULES[1]];
                assert!(!rows.contains_key(id), "{id} is there");
                not_here += 1;
            }
            // Several are called all only when none keeps it.
            if let Some(Asking::Ask(asked)) = all.asking() {
                let only = asked.choices.iter().filter_map(|choice| match choice {
                    Choice::Only(computer) => Some(computer.clone()),
                    _ => None,
                });
                let computers: Vec<_> = only.collect();
                let keeps_it = !asked.silent.is_empty() || !asked.elsewhere.is_empty();
                let several = match (computers.len() > 1, keeps_it) {
                    (false, _) => None,
                    (true, true) => Some(Choice::These { computers }),
                    (true, false) => Some(Choice::Everywhere),
                };
                assert_eq!(asked.on_several(), several.as_ref());
                on_some += u32::from(matches!(several, Some(Choice::These { .. })));
                on_all += u32::from(several == Some(Choice::Everywhere));
            }
            if all.page().nothing {
                assert!(rows.is_empty() && told.iter().all(|told| told.newest.is_some()));
            }
        }
    });
    assert!(
        revoked > 500 && joined > 5_000,
        "{revoked} revoked, {joined} joined: the cases have to happen"
    );
    let seen = [
        allowed_again,
        led_to_a_refusal,
        nameless,
        not_here,
        prepared,
    ];
    assert!(
        seen.iter().all(|times| *times > 200),
        "{seen:?}: allowed again, led to a refusal, without a name, not here, prepared"
    );
    // Rarer, because several computers have to have the same row and to answer at the same time.
    assert!(
        on_some > 50 && on_all > 5,
        "{on_some} on some computers, {on_all} on all"
    );
}
