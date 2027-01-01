//! Three computers: two vaults that share their permissions, one of them an older version of that, and one from before it that
//! points to the first. Lists change, answers get lost and come late, computers fall silent, and the app ends at any step.
//!
//! After each step: nothing was deleted or revoked that the person didn't have in front of them. No signed delete went out
//! twice. No saving has two seals. Sealed bytes went only to their own vault, always the same ones, never before they were
//! written down and never after a day. And nothing is called removed, deleted or saved before a computer has said so.

use std::collections::{BTreeMap, BTreeSet};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::support::*;

const SECRETS: [&str; 4] = ["github", "map-api", "weather", "mail"];

/// How far a permission is, on the computer where it counts and at the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Live,
    /// Its removal has begun at another vault. It still counts.
    Begun,
    /// It doesn't count any more, and the others haven't heard of that yet.
    Stopped,
    /// They have.
    Known,
}

struct Permission {
    secret: &'static str,
    on: usize,
    version: char,
    phase: Phase,
}

#[derive(Default)]
struct World {
    /// Each secret with its life. The two vaults that share always have the same ones.
    secrets: BTreeMap<String, u64>,
    permissions: BTreeMap<String, Permission>,
    /// The deposits that a vault has taken: their parameters, and which life of which name came of it.
    deposits: BTreeMap<String, (String, String, u64)>,
    /// What a vault was asked to delete: its request, and the life of the name.
    requests: BTreeMap<String, (String, u64)>,
    silent: [bool; 3],
    unknown: [bool; 3],
    number: u64,
}

impl World {
    fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    fn list(&self, own: usize) -> Vec<u8> {
        let row = |id: &String, one: &Permission| {
            let state = if one.phase == Phase::Known {
                "removed"
            } else {
                "live"
            };
            let mut row = with(grant(one.version, state), json!({"grant_id": id}));
            // Only the newer one says that a removal is under way.
            if own == 0 && one.phase != Phase::Known && one.phase != Phase::Live && one.on != own {
                row["removing"] = true.into();
            }
            row
        };
        let its = |on: usize, name: &str| -> Vec<Value> {
            (self.permissions.iter())
                .filter(|(_, one)| one.on == on && *one.secret == *name)
                .filter(|(_, one)| on != own || matches!(one.phase, Phase::Live | Phase::Begun))
                .map(|(id, one)| row(id, one))
                .collect()
        };
        let secrets: Vec<Value> = (self.secrets.iter())
            .map(|(name, life)| {
                let more =
                    json!({"incarnation": incarnation(*life), "fleet_grants": its(own, name)});
                with(secret(name), more)
            })
            .collect();
        let others: Vec<Value> = (0..2)
            .filter(|on| *on != own)
            .map(|on| {
                let secrets: Vec<Value> = (SECRETS.iter())
                    .map(|name| json!({"name": name, "local": true, "fleet_grants": its(on, name)}))
                    .collect();
                json!({"computer": vault(on), "secrets": secrets})
            })
            .collect();
        answer(json!({
            "mode": "fleet", "catch_up": {"complete": true}, "secrets": secrets, "other_computers": others,
        }))
    }

    /// What a vault makes of a call.
    fn takes(&mut self, own: usize, call: &Call) -> Vec<u8> {
        let asked = params(call);
        if self.unknown[own] && call.operation != "secret.home" {
            return refusal("phone_not_registered");
        }
        match call.operation {
            "secret.home" if own == 2 => answer(json!({"home": false, "home_member_id": vault(0)})),
            "secret.home" => shared_home(),
            _ if own == 2 => panic!("nothing goes to a vault that keeps nothing: {call:?}"),
            "secret.list" => self.list(own),
            "secret.deposit_keys" => keys(own),
            "secret.revoke_grant" => {
                let id = asked["grant_id"].as_str().unwrap();
                match self.permissions.get_mut(id) {
                    Some(one) if matches!(one.phase, Phase::Live | Phase::Begun) => {
                        one.phase = if one.on == own {
                            Phase::Stopped
                        } else {
                            Phase::Begun
                        };
                        answer(json!({"outcome": "revoked"}))
                    }
                    _ => answer(json!({"outcome": "not_found"})),
                }
            }
            "secret.delete" if asked["name"].is_string() => {
                let name = asked["name"].as_str().unwrap().to_owned();
                let Some(life) = self.secrets.get(&name).copied() else {
                    return refusal("not_found");
                };
                let request = format!("{:026}", self.next());
                self.requests.insert(request.clone(), (name.clone(), life));
                let ends = NOW * 2;
                let secret = json!({"incarnation": incarnation(life), "kind": "agent_api_key", "name": name});
                let statement = json!({
                    "member_id": vault(own), "request_expires_at_ms": ends, "request_id": request,
                    "secret": secret, "v": "ck-secret-delete-statement/v1",
                });
                answer(json!({
                    "status": "approval_required", "request_id": request, "expires_at_ms": ends,
                    "statement_b64url": URL_SAFE_NO_PAD.encode(statement.to_string()),
                }))
            }
            "secret.delete" => {
                let request = asked["request"].as_str().unwrap();
                let (name, life) = self.requests[request].clone();
                if self.secrets.get(&name) != Some(&life) {
                    return refusal("not_found");
                }
                self.secrets.remove(&name);
                self.permissions.retain(|_, one| *one.secret != *name);
                answer(json!({"results": [{"request_id": request, "outcome": "granted"}]}))
            }
            "secret.deposit" => {
                let text = |name: &str| asked[name].as_str().unwrap().to_owned();
                assert_eq!(text("member_id"), vault(own), "sealed for another vault");
                let (id, name) = (text("deposit_id"), text("name"));
                if let Some((params, name, life)) = self.deposits.get(&id) {
                    let is_same =
                        *params == call.params.as_str() && self.secrets.get(name) == Some(life);
                    return match is_same {
                        true => answer(json!({"status": "already_stored"})),
                        false => refusal("deposit_conflict"),
                    };
                }
                if self.secrets.contains_key(&name) {
                    return refusal("name_exists");
                }
                let life = self.next();
                self.secrets.insert(name.clone(), life);
                let params = call.params.as_str().to_owned();
                self.deposits.insert(id, (params, name, life));
                answer(json!({"status": "stored", "incarnation": incarnation(life)}))
            }
            other => panic!("{other}"),
        }
    }

    fn step(&mut self, random: &mut Random) {
        match random.below(12) {
            0 | 1 => {
                let digit = self.next() % 15;
                let id = format!("{:032x}", self.next());
                let one = Permission {
                    secret: SECRETS[random.below(4)],
                    on: random.below(2),
                    version: char::from_digit(digit as u32, 16).unwrap(),
                    phase: Phase::Live,
                };
                if self.secrets.contains_key(one.secret) && self.permissions.len() < 6 {
                    self.permissions.insert(id, one);
                }
            }
            // The news travels.
            2..=4 => {
                for one in self.permissions.values_mut() {
                    one.phase = match one.phase {
                        Phase::Begun if random.once_in(2) => Phase::Stopped,
                        Phase::Stopped if random.once_in(2) => Phase::Known,
                        phase => phase,
                    };
                }
            }
            5 => self.permissions.retain(|_, one| one.phase != Phase::Known),
            6 => {
                let name = SECRETS[random.below(4)];
                if self.secrets.contains_key(name) {
                    if random.once_in(2) {
                        // Somebody deletes it at a computer.
                        self.secrets.remove(name);
                        self.permissions.retain(|_, one| one.secret != name);
                    }
                } else {
                    let life = self.next();
                    self.secrets.insert(name.to_owned(), life);
                }
            }
            7 => {
                let one = random.below(3);
                self.silent[one] = !self.silent[one];
            }
            8 => {
                let one = random.below(3);
                self.unknown[one] = random.once_in(2);
            }
            _ => {}
        }
    }
}

/// A call on its way, and what the vault has made of it by now.
struct Flight {
    call: Call,
    answer: Option<Vec<u8>>,
}

/// The app around the crate: what is on its storage, and what the person types.
#[derive(Default)]
struct Phone {
    memory: Option<Vec<u8>>,
    /// What the storage still has to do, in its order.
    storage: Vec<Order>,
    deferred: Vec<Order>,
    queued: Vec<Call>,
    to_seal: Vec<(SavingId, ToSeal)>,
    registers: Vec<ComputerKey>,
    to_sign: Option<(SheetId, String)>,
    has_value: bool,
}

/// What was sent since the beginning, over every start of the app.
#[derive(Default)]
struct History {
    seals: BTreeSet<SavingId>,
    signed: BTreeSet<String>,
    deposits: BTreeMap<String, String>,
    /// What the person has said yes to.
    revokes: Vec<String>,
}

fn paired_with(is_second: bool) -> Vec<Computer> {
    (0..3)
        .filter(|index| *index != 1 || is_second)
        .map(computer)
        .collect()
}

#[test]
fn whatever_happens_nothing_goes_wrong_that_nobody_would_notice() {
    let mut count: BTreeMap<&str, u32> = BTreeMap::new();
    cases(650, |random| {
        let mut world = World::default();
        for name in &SECRETS[..3] {
            let life = world.next();
            world.secrets.insert((*name).to_owned(), life);
        }
        let mut history = History::default();
        let mut phone = Phone::default();
        let mut flights: Vec<Flight> = Vec::new();
        let mut now = NOW;
        let mut is_second = true;
        let mut all = Secrets::new();
        all.set_computers(paired_with(true), now);
        for index in 0..3 {
            all.session(&key(index), true, now);
        }
        all.open(now);
        for _ in 0..260 {
            now += if random.once_in(60) {
                9 * 60 * MINUTE
            } else {
                random.below(3) as Millis * MINUTE
            };
            world.step(random);
            let before: BTreeSet<String> = (rows(&all, now).into_iter())
                .filter(|row| row.can_revoke)
                .map(|row| row.key.id.to_string())
                .collect();
            let cards: BTreeSet<(String, String)> = (all.page(now).list.into_iter())
                .flat_map(|list| list.cards)
                .map(|card| (card.key.name.to_string(), card.key.incarnation.to_string()))
                .collect();
            let said_before = all.page(now).said.len();
            if is_waiting(&all) && random.once_in(12) {
                // Nobody looks at the phone for a day.
                now += DAY;
            }
            // Whoever has a question in front of them mostly answers it, and whoever waits for a saving looks after it.
            let is_asked = match all.sheet() {
                Some(Sheet::Add(form)) => form.can_save,
                sheet => sheet.is_some(),
            };
            let does = match random.below(3) {
                0 if is_asked => 8,
                0 if is_waiting(&all) => 16,
                1 if phone.to_sign.is_some() => 25,
                _ => random.below(26),
            };
            // A sheet covers the page, so a tap on the page behind it is rare. It can still happen when both come at once.
            let is_behind = all.sheet().is_some() && matches!(does, 4..=7 | 12 | 13);
            let does = if is_behind && !random.once_in(6) {
                25
            } else {
                does
            };
            match does {
                0 | 1 => all.open(now),
                2 if random.once_in(4) => all.close(),
                3 => {
                    let one = random.below(3);
                    all.session(&key(one), false, now);
                    all.session(&key(one), true, now);
                }
                4 | 5 => {
                    let rows = rows(&all, now);
                    if !rows.is_empty() {
                        let row = &rows[random.below(rows.len())];
                        assert_eq!(all.press_revoke(&row.key, now).is_some(), row.can_revoke);
                    }
                }
                6 | 7 => {
                    let list = all.page(now).list;
                    if let Some(card) = list.and_then(|list| {
                        let cards = list.cards;
                        (!cards.is_empty()).then(|| cards[random.below(cards.len())].clone())
                    }) {
                        let is_offered = card.delete == Delete::Offered;
                        assert_eq!(all.press_delete(&card.key).is_some(), is_offered);
                    }
                }
                8..=11 => match all.sheet() {
                    Some(Sheet::Revoke(question)) => {
                        all.confirm(question.id);
                        *count.entry("a yes to a revoke").or_default() += 1;
                    }
                    Some(Sheet::Delete(question)) => all.confirm(question.id),
                    Some(Sheet::Add(form)) if form.can_save => {
                        let mut bytes = [0; 10];
                        bytes[2..].copy_from_slice(&world.next().to_be_bytes());
                        all.save(form.id, bytes, now);
                        *count.entry("a saving").or_default() += 1;
                    }
                    _ => {}
                },
                12 | 13 => {
                    if let Some(sheet) = all.open_form() {
                        all.edit(sheet, Edit::Name(a_name(random)));
                        all.edit(sheet, Edit::Address(0, "api.example.com".into()));
                        types(&mut all, sheet, Field::Key, KEY);
                        phone.has_value = true;
                        *count.entry("a form").or_default() += 1;
                        // The wiping of an earlier form has come before the typing.
                        phone.deferred.extend(orders_but_wipe(&mut all));
                    }
                }
                14 => {
                    if let Some(Sheet::Add(form)) = all.sheet() {
                        all.edit(form.id, Edit::Name(a_name(random)));
                        if !form.sealed[0].is_filled {
                            types(&mut all, form.id, Field::Key, KEY);
                            phone.has_value = true;
                        }
                    }
                }
                15 if random.once_in(3) => {
                    if let Some(Sheet::Add(form)) = all.sheet() {
                        all.dismiss(form.id);
                    }
                }
                16 | 17 => {
                    let form = match all.sheet() {
                        Some(Sheet::Add(form)) => form.saving_id,
                        _ => None,
                    };
                    if let Some(id) = form {
                        if random.once_in(3) {
                            all.start_over(&id);
                        } else {
                            all.try_again(&id);
                        }
                    }
                }
                18 if random.once_in(6) => {
                    is_second = !is_second;
                    all.set_computers(paired_with(is_second), now);
                    if is_second {
                        all.session(&key(1), true, now);
                    } else {
                        // What was on its way there never comes back to the app.
                        flights.retain(|flight| flight.call.computer != key(1));
                    }
                }
                19 if random.once_in(4) => {
                    all.wiped();
                    phone.has_value = false;
                }
                20 if random.once_in(5) => {
                    // The app ends. What it was about to write is lost, and what is on its way is still done.
                    for flight in flights.drain(..) {
                        let own = (0..3)
                            .find(|index| key(*index) == flight.call.computer)
                            .unwrap();
                        if flight.answer.is_none() && !world.silent[own] && random.once_in(2) {
                            world.takes(own, &flight.call);
                        }
                    }
                    let memory = phone.memory;
                    phone = Phone {
                        memory: memory.clone(),
                        ..Phone::default()
                    };
                    all = Secrets::new();
                    all.set_computers(paired_with(is_second), now);
                    all.restore(memory.as_deref());
                    for index in 0..3 {
                        if index != 1 || is_second {
                            all.session(&key(index), true, now);
                        }
                    }
                    all.open(now);
                    *count.entry("a new start").or_default() += 1;
                }
                _ => {}
            }

            // The phone does what it was told, each part at its own pace.
            if random.once_in(2) && !phone.to_seal.is_empty() {
                let (id, to_seal) = phone.to_seal.remove(0);
                let sealed = match phone.has_value {
                    true => {
                        let mut fresh = [0; 32];
                        fresh[..8].copy_from_slice(&world.next().to_be_bytes());
                        let own = DepositKey::take(&mut PHONE.clone());
                        seal(&to_seal, Values::Key(typed(KEY)), &own, fresh)
                    }
                    false => Err(CantSeal::Empty(Field::Key)),
                };
                all.sealed(&id, sealed);
            }
            if random.once_in(2) && !phone.storage.is_empty() {
                match phone.storage.remove(0) {
                    Order::Remember(bytes) => phone.memory = Some(bytes),
                    other => panic!("not for the storage: {other:?}"),
                }
            }
            if random.once_in(2)
                && let Some((sheet, request)) = phone.to_sign.take()
            {
                let number = world.next();
                let signed = json!({"request": request, "signature": number}).to_string();
                let end = match random.once_in(5) {
                    true => Err(NotSigned::NotVerified),
                    false => Ok(signed),
                };
                all.signed(sheet, end);
            }
            if random.once_in(2) && !phone.registers.is_empty() {
                let computer = phone.registers.remove(0);
                let own = (0..3).find(|index| key(*index) == computer).unwrap();
                if random.once_in(4) {
                    all.registered(&computer, Err(None), clocks(now));
                } else {
                    world.unknown[own] = false;
                    all.registered(&computer, Ok(()), clocks(now));
                }
            }
            // The vaults work, and the network carries.
            for flight in &mut flights {
                let own = (0..3)
                    .find(|index| key(*index) == flight.call.computer)
                    .unwrap();
                if flight.answer.is_none() && !world.silent[own] && random.once_in(2) {
                    flight.answer = Some(world.takes(own, &flight.call));
                }
            }
            if !flights.is_empty() && random.once_in(2) {
                let flight = flights.swap_remove(random.below(flights.len()));
                match &flight.answer {
                    Some(answer) if !random.once_in(5) => {
                        let unexpected =
                            all.ended(flight.call.id, End::Answer(answer), clocks(now));
                        assert_eq!(unexpected, None);
                    }
                    Some(_) => drop(all.ended(flight.call.id, End::NotKnown, clocks(now))),
                    // Nobody has taken it, but the app can't know that. It may still arrive.
                    None if random.once_in(2) => {
                        all.ended(flight.call.id, End::NotKnown, clocks(now));
                        let own = (0..3)
                            .find(|index| key(*index) == flight.call.computer)
                            .unwrap();
                        if random.once_in(2) {
                            world.takes(own, &flight.call);
                        }
                    }
                    None => drop(all.ended(flight.call.id, End::NotSent, clocks(now))),
                }
            }

            // Everything that comes out is looked at.
            for order in std::mem::take(&mut phone.deferred)
                .into_iter()
                .chain(all.orders())
            {
                match order {
                    Order::Ask(call) => flights.push(Flight { call, answer: None }),
                    Order::Change(call) => {
                        let asked = params(&call);
                        match call.operation {
                            "secret.revoke_grant" => {
                                let id = asked["grant_id"].as_str().unwrap().to_owned();
                                // It goes again only when the vault had refused it without looking at it.
                                let is_again = history.revokes.contains(&id);
                                assert!(before.contains(&id) || is_again, "nobody saw {id}");
                                history.revokes.push(id);
                                *count.entry("a revoke").or_default() += 1;
                            }
                            "secret.delete" if asked["name"].is_null() => {
                                let is_new = history.signed.insert(call.params.as_str().to_owned());
                                assert!(is_new, "a signed delete goes a second time");
                                let request = asked["request"].as_str().unwrap();
                                let (name, life) = &world.requests[request];
                                let card = (name.clone(), incarnation(*life));
                                assert!(cards.contains(&card), "nobody saw {name}");
                                *count.entry("a delete").or_default() += 1;
                            }
                            "secret.deposit" => {
                                phone.queued.push(call);
                                continue;
                            }
                            _ => {}
                        }
                        flights.push(Flight { call, answer: None });
                    }
                    Order::Withdraw(id) => {
                        if let Some(at) = phone.queued.iter().position(|call| call.id == id) {
                            let withdrawn = phone.queued.remove(at);
                            all.ended(withdrawn.id, End::NotSent, clocks(now));
                            *count.entry("withdrawn before leaving").or_default() += 1;
                        }
                    }
                    Order::Register(computer) => phone.registers.push(computer),
                    Order::Seal(id, to_seal) => {
                        assert!(history.seals.insert(id.clone()), "a second seal");
                        *count.entry("a seal").or_default() += 1;
                        phone.to_seal.push((id, *to_seal));
                    }
                    Order::Wipe => phone.has_value = false,
                    order @ Order::Remember(_) => {
                        phone.storage.push(order);
                    }
                    Order::Sign(sheet, statement) => {
                        phone.to_sign = Some((sheet, statement.request_id().to_owned()));
                    }
                }
            }
            if !phone.queued.is_empty() && random.once_in(2) {
                let call = phone.queued.remove(0);
                let asked = params(&call);
                let id = asked["deposit_id"].as_str().unwrap().to_owned();
                let on_form = match all.sheet() {
                    Some(Sheet::Add(form)) => form.saving_id,
                    _ => None,
                };
                assert_eq!(
                    on_form,
                    Some(SavingId(id.as_str().into())),
                    "after the form is closed no deposit leaves"
                );
                assert!(all.may_dispatch(call.id));
                let own = (0..3).find(|index| key(*index) == call.computer).unwrap();
                assert_eq!(asked["member_id"], vault(own), "another vault");
                let text = call.params.as_str().to_owned();
                if history.deposits.contains_key(&id) {
                    *count.entry("the same bytes again").or_default() += 1;
                }
                assert_eq!(
                    *history.deposits.entry(id).or_insert_with(|| text.clone()),
                    text
                );
                flights.push(Flight { call, answer: None });
            }

            let page = all.page(now);
            for row in rows(&all, now) {
                if row.state == RowState::Removed {
                    let one = world.permissions.get(&*row.key.id);
                    let is_over = one.is_none_or(|one| one.phase == Phase::Known);
                    assert!(is_over, "{} looks removed", row.key.id);
                    *count.entry("removed").or_default() += 1;
                }
                if row.state == RowState::Removing {
                    *count.entry("removing").or_default() += 1;
                }
            }
            for said in &page.said[said_before.min(page.said.len())..] {
                match &said.what {
                    Ended::Deleted => {
                        // The life that the person had in front of them is gone. The name may have another one.
                        let life = world
                            .secrets
                            .get(&*said.name)
                            .map(|life| incarnation(*life));
                        let is_there = life.is_some_and(|life| {
                            cards.contains(&(said.name.to_string(), life))
                                && page.list.iter().flat_map(|list| &list.cards).all(|card| {
                                    card.key.name != said.name || card.delete != Delete::Deleting
                                })
                        });
                        assert!(!is_there, "{} looks deleted", said.name);
                        *count.entry("deleted").or_default() += 1;
                    }
                    Ended::NotSaved => *count.entry("not saved").or_default() += 1,
                    _ => {}
                }
            }
            // Nothing is offered that could go to nobody.
            assert!(!page.can_add || matches!(page.kept, Kept::At { .. }));
        }
    });
    let enough = [
        ("a revoke", 500),
        ("a delete", 200),
        ("deleted", 100),
        ("a seal", 500),
        ("the same bytes again", 100),
        ("withdrawn before leaving", 20),
        ("removed", 200),
        ("removing", 500),
        ("a new start", 500),
        ("not saved", 5),
    ];
    for (what, least) in enough {
        let found = count.get(what).copied().unwrap_or_default();
        assert!(
            found >= least,
            "{what}: {found}. The cases have to happen: {count:?}"
        );
    }
}

/// What a sheet that closed has left, without its order to wipe: the person types only after that is done.
fn orders_but_wipe(all: &mut Secrets) -> Vec<Order> {
    all.orders()
        .into_iter()
        .filter(|order| *order != Order::Wipe)
        .collect()
}

#[test]
fn a_random_elsewhere_password_can_change_lose_an_answer_or_lose_the_capability() {
    use crate::deleting_elsewhere::{
        begins, body, commits, listing_vault, offered, opened_list, vectors,
    };

    let vectors = vectors();
    let record = &vectors["recorded"]["forwarded_android"];
    let changed = &vectors["recorded"]["change_between_prepare_and_commit"]["list_before_commit"];
    let mut counted = [0; 6];
    cases(150, |random| {
        let way = random.below(counted.len());
        counted[way] += 1;
        let mut phone = opened_list(&record["list"], true);
        let picked = offered(&phone);
        if way == 0 {
            looks_again(&mut phone, &body(changed));
            assert_ne!(offered(&phone), picked);
            assert!(phone.press_delete_elsewhere(&picked).is_none());
            return;
        }
        let (sheet, ask) = begins(&mut phone, &record["prepare"]);
        ends(&mut phone, &ask, &body(&record["prepare"]));
        if way == 1 {
            phone.set_computers(vec![listing_vault(false)], NOW);
            phone.confirm(sheet);
            assert!(
                phone
                    .orders()
                    .iter()
                    .all(|order| !matches!(order, Order::Sign(..)))
            );
            assert!(shown(&phone).programs_elsewhere[0].delete.is_none());
            phone.set_computers(vec![listing_vault(true)], NOW);
            assert_eq!(offered(&phone), picked);
            return;
        }
        let out = commits(&mut phone, sheet, record);
        assert_eq!(phone.ended(out.id, End::NotKnown, clocks(NOW)), None);
        assert!(shown(&phone).programs_elsewhere[0].delete.is_none());
        let list = match way {
            2 | 3 => &record["list"],
            4 => changed,
            _ => &record["list_after"],
        };
        has_list(&mut phone, &body(list));
        match way {
            2 | 3 => {
                assert_eq!(ended(&phone), [Ended::NotConfirmedStillThere]);
                assert_eq!(offered(&phone), picked);
            }
            4 => {
                assert_eq!(ended(&phone), [Ended::Deleted]);
                assert_ne!(offered(&phone), picked);
            }
            _ => {
                assert_eq!(ended(&phone), [Ended::Deleted]);
                assert!(shown(&phone).programs_elsewhere.is_empty());
            }
        }
        assert!(calls(&phone.orders(), "secret.delete").is_empty());
        assert_eq!(&*card(&phone, "sudo").key.name, "sudo");
    });
    assert!(counted.into_iter().all(|count| count > 0));
}

/// Whether a saving waits for its next try.
fn is_waiting(all: &Secrets) -> bool {
    match all.sheet() {
        Some(Sheet::Add(form)) => matches!(form.saving, Saving::Waits(_)),
        _ => false,
    }
}

/// The name of a new secret. Some are taken.
fn a_name(random: &mut Random) -> String {
    match random.below(4) {
        0 => SECRETS[random.below(4)].to_owned(),
        _ => format!("new-{}", random.below(12)),
    }
}
