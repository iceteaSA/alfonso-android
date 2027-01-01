//! The versions and updates of all computers, in the toy world.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{AllComputers, OnAllComputers};
use phone_computers::{At, NOTES, Page, Pulls, READ};
use phone_feature::world::{Dice, Said, Toy, computer, run};
use phone_feature::{
    Call, Computer, ComputerKey, Event, Facts, Failure, Feature, Key, Now, Offers, Order, Place,
    Random,
};
use phone_wire::services::{CALLOSUM, Extras};
use sentences::text;
use serde_json::{Value, json};

const PARTS: [&str; 2] = ["aft", "broca"];

/// The version of each part on a computer, and the newest one that it knows.
#[derive(Clone, Copy)]
struct Has {
    parts: [u32; 2],
    newest: u32,
}

fn version(number: u32) -> String {
    format!("{number}.0.0")
}

fn body(has: Has) -> Vec<u8> {
    let all = || PARTS.iter().zip(has.parts);
    let part = |(id, number)| {
        json!({"module_id": id, "name": id, "version": version(number), "state": "running",
            "enabled": true, "live": true, "health": "ok"})
    };
    let updates = all().filter(|(_, number)| *number < has.newest);
    let updates = updates.map(|(id, number)| {
        json!({"id": id, "name": id, "from": version(number), "to": version(has.newest)})
    });
    let report = json!({
        "schema": "ck.upgrade.check/v1", "index": {"state": "ok"},
        "updates": updates.collect::<Vec<_>>(),
    });
    json!({"computer": {
        "schema": "ck.computer/v1", "read_at_ms": 1,
        // So that each computer is known by it.
        "cortexkit": {"version": version(100 * has.parts[0] + has.parts[1])},
        "parts": all().map(part).collect::<Vec<_>>(), "updates": {"report": report},
    }})
    .to_string()
    .into_bytes()
}

struct Computers {
    has: BTreeMap<ComputerKey, Has>,
    /// The page that is in front, as far as this core has heard of it.
    at: RefCell<Option<At>>,
    wrong: Option<String>,
    /// How often a page was compared at the end of a life, and how often a row was open there with its notes.
    seen: Rc<Cell<(u32, u32)>>,
}

impl Computers {
    fn new(seen: &Rc<Cell<(u32, u32)>>) -> Self {
        let of = |number: u32| {
            let parts = [number, 1];
            (
                computer(number, "studio", None).key,
                Has { parts, newest: 4 },
            )
        };
        Self {
            has: [of(1), of(2), of(3)].into(),
            at: RefCell::default(),
            wrong: None,
            seen: seen.clone(),
        }
    }
}

impl Toy for Computers {
    type Feature = AllComputers;

    fn begins(&self, random: Random) -> AllComputers {
        self.at.take();
        AllComputers::new(random)
    }

    fn opens(&mut self, _: &Facts, _: &mut Dice) -> Option<()> {
        self.at.take();
        Some(())
    }

    fn does(&mut self, _: &Page, dice: &mut Dice) -> Option<OnAllComputers> {
        let computer = self.has.keys().nth(dice.below(3))?.clone();
        Some(match dice.below(8) {
            0 => OnAllComputers::Refresh,
            1 => match self.at.take() {
                Some(at) => OnAllComputers::Leaves(at),
                None => OnAllComputers::Refresh,
            },
            2..=4 => OnAllComputers::Unfold {
                part: PARTS[dice.below(2)].to_owned(),
                is_open: !dice.once_in(4),
            },
            _ => {
                let at = match dice.below(5) {
                    0 => At::List,
                    1 => At::Computer(computer),
                    2 => At::Parts(computer),
                    _ => At::Updates,
                };
                self.at.replace(Some(at.clone()));
                OnAllComputers::Comes(at)
            }
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        if self.at.borrow().is_none() {
            // It can have been asked a moment before the page was left. What a closed page may do, the world looks at itself.
            return Said::Refused("nobody_looks");
        }
        let has = self.has[computer];
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        match call.operation {
            READ if params == json!({}) => Said::Body(body(has)),
            NOTES => {
                let part = params["part"].as_str().unwrap_or_default();
                let at = PARTS.iter().position(|one| *one == part);
                let Some(at) = at.filter(|at| has.parts[*at] < has.newest) else {
                    return Said::Refused("no_update");
                };
                let to = version(has.newest);
                let entry = json!({"version": to, "notes": format!("{part} {to}")});
                let notes = json!({"part": part, "from": version(has.parts[at]), "to": to,
                    "changelog": {"entries": [entry]}});
                Said::Body(json!({ "notes": notes }).to_string().into_bytes())
            }
            other => {
                self.wrong = Some(format!("{other} with {params}"));
                Said::Refused("not_known")
            }
        }
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        self.wrong = Some(format!("{} is watched", call.operation));
        None
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        self.wrong = Some(format!("{} changes something", call.operation));
        Said::Refused("not_known")
    }

    fn moves(&mut self, dice: &mut Dice) {
        let at = dice.below(3);
        let has = self.has.values_mut().nth(at).expect("there are three");
        let part = dice.below(2);
        if has.parts[part] < has.newest {
            has.parts[part] += 1;
        } else {
            has.newest += 1;
        }
    }

    fn holds(&self, page: Option<&Page>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(page) = page else { return Ok(()) };
        for its in &page.computers {
            if facts.computer_with_key(&its.computer).is_none() {
                return Err(format!("{:?} isn't paired", its.computer));
            }
        }
        Ok(())
    }

    fn is_right(&self, (): &(), page: &Page, facts: &Facts) -> Result<(), String> {
        // Without one of the pages in front nothing is asked, so it shows what was true at some time.
        if self.at.borrow().is_none() || !facts.in_front {
            return Ok(());
        }
        if page.pulls == Pulls::UnderWay {
            return Err("it's still reading".to_owned());
        }
        for computer in facts.computers.iter() {
            let its = page
                .computers
                .iter()
                .find(|one| one.computer == computer.key);
            let has = self.has[&computer.key];
            let right = version(100 * has.parts[0] + has.parts[1]);
            let shown = its.and_then(|its| its.version.clone());
            if shown.as_ref() != Some(&right) {
                return Err(format!(
                    "{:?} has {right}, and the page says {shown:?}",
                    computer.key
                ));
            }
        }
        let (pages, rows) = self.seen.get();
        let new = page.updates.iter().flat_map(|one| &one.new);
        let mut open = 0;
        for row in new {
            let Some(opened) = &row.opened else { continue };
            let to = text(&row.versions)
                .rsplit(' ')
                .next()
                .unwrap_or_default()
                .to_owned();
            if opened.is_awaited || opened.notes.len() != 1 || opened.notes[0].version != to {
                return Err(format!("{} is open with {opened:?}", row.part));
            }
            open += 1;
        }
        self.seen.set((pages + 1, rows + open));
        Ok(())
    }
}

#[test]
fn it_keeps_every_promise() {
    let seen = Rc::default();
    run(|_| Computers::new(&seen), 0..1_000);
    let (pages, rows) = seen.get();
    assert!(
        pages > 200 && rows > 10,
        "{pages} pages and {rows} open rows were compared"
    );
}

fn facts(computers: Vec<Computer>) -> Arc<Facts> {
    Arc::new(Facts {
        computers: computers.into(),
        in_front: true,
        ..Facts::default()
    })
}

const NOW: Now = Now {
    steady: 1_000_000,
    real: 1_800_000_000_000,
};

/// The orders when the page opens and comes to the front.
fn opened(facts: &Arc<Facts>) -> Vec<Order<(), Page>> {
    let mut feature = AllComputers::new(Random::system());
    let mut orders = feature.hears(Event::Facts, facts, NOW);
    orders.extend(feature.hears(Event::Opened(7, ()), facts, NOW));
    let comes = Event::Input(7, OnAllComputers::Comes(At::Updates));
    orders.extend(feature.hears(comes, facts, NOW));
    orders
}

fn line(computer: Computer) -> Option<String> {
    let another = Computer {
        ..self::computer(2, "birch", Some(6))
    };
    let orders = opened(&facts(vec![computer, another]));
    let page = orders.into_iter().rev().find_map(|order| match order {
        Order::Shows(7, page) => Some(page),
        _ => None,
    });
    let page = page
        .expect("it shows itself")
        .updates
        .expect("birch offers it");
    let its = page
        .computers
        .iter()
        .find(|one| one.computer == self::computer(1, "", None).key);
    its.and_then(|its| its.below.as_ref()).map(text)
}

/// The word stands in the catalog also when the operation doesn't, because the person has switched that off there.
#[test]
fn too_old_and_switched_off_are_told_apart() {
    let with = |known: &[(&'static str, &'static str)], is_settled, computer_read| Computer {
        offers: Offers::new(known.iter().copied(), is_settled),
        extras: Extras {
            computer_read,
            ..Extras::default()
        },
        ..computer(1, "oak", Some(5))
    };
    let another = (CALLOSUM, "callosum.presence_watch");
    let (too_old, refused) = (
        Some("Its CortexKit is too old to show its parts here.".to_owned()),
        Some("Doesn’t show its parts to this device.".to_owned()),
    );
    assert_eq!(line(with(&[another], true, false)), too_old);
    assert_eq!(line(with(&[another], true, true)), refused);
    // No Connected Devices at all: the person has switched off everything.
    assert_eq!(
        line(with(&[("prefrontal", "room.list")], true, false)),
        refused
    );
    // In the first seconds nobody can say it.
    assert_eq!(line(with(&[another], false, false)), None);
    assert_eq!(line(with(&[(CALLOSUM, READ)], true, true)), None);
}

#[test]
fn nothing_is_asked_or_shown_when_no_computer_offers_it() {
    let offers = Offers::new([(CALLOSUM, "callosum.presence_watch")], true);
    let oak = Computer {
        offers,
        ..computer(1, "oak", Some(5))
    };
    for order in opened(&facts(vec![oak, computer(2, "birch", None)])) {
        match order {
            Order::Find(key) => assert_eq!(key.place, Place::Passing),
            Order::Shows(_, page) => assert_eq!(page, Page::default()),
            other => panic!("{other:?}"),
        }
    }
}

/// What was kept belongs to its computer, so that it goes with its pairing.
#[test]
fn an_answer_is_kept_about_its_computer() {
    let oak = computer(1, "oak", Some(5));
    let facts = facts(vec![oak.clone()]);
    let mut feature = AllComputers::new(Random::system());
    feature.hears(Event::Opened(7, ()), &facts, NOW);
    let comes = Event::Input(7, OnAllComputers::Comes(At::List));
    let orders = feature.hears(comes, &facts, NOW);
    let number = orders.iter().find_map(|order| match order {
        Order::Ask {
            number, session: 5, ..
        } => Some(*number),
        _ => None,
    });
    let number = number.expect("it's asked");
    let answer = body(Has {
        parts: [1, 1],
        newest: 2,
    });
    let orders = feature.hears(Event::Answered(number, Ok(answer.clone())), &facts, NOW);
    let kept = orders.iter().find_map(|order| match order {
        Order::Keep { key, about, value } => Some((key.clone(), *about, value.clone())),
        _ => None,
    });
    let key = Key::passing(format!("computer-{}", oak.key.as_str()));
    assert_eq!(kept, Some((key, Some(oak.id), Some(answer))));
}

/// Each recorded answer of Connected Devices comes through the core as it is, and the question is the one that it was recorded for.
#[test]
fn the_recorded_answers() {
    let all = include_str!("../../../phone-computers/fixtures/computer-read-v1-pretag/cases.json");
    let all: Value = serde_json::from_str(all).expect("it's JSON");
    let facts = facts(vec![computer(1, "oak", Some(5))]);
    let mut lines = BTreeMap::new();
    for case in all["cases"].as_array().expect("there are cases") {
        let name = case["name"].as_str().expect("it has a name");
        if case["request"]["method"] != READ {
            continue;
        }
        let mut feature = AllComputers::new(Random::system());
        feature.hears(Event::Opened(7, ()), &facts, NOW);
        let comes = Event::Input(7, OnAllComputers::Comes(At::Updates));
        let asked = feature.hears(comes, &facts, NOW);
        let asked = asked.iter().find_map(|order| match order {
            Order::Ask { number, call, .. } => Some((*number, call)),
            _ => None,
        });
        let (number, call) = asked.expect("it's asked");
        assert_eq!((call.service, call.operation), (CALLOSUM, READ));
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        assert_eq!(params, case["request"]["params"], "{name}");
        let answer = match case["error"]["code"].as_str() {
            None => Ok(case["reply"].to_string().into_bytes()),
            Some(code) => Err(Failure::Refused {
                code: code.to_owned(),
                detail: None,
                message: case["error"]["message"].as_str().map(str::to_owned),
            }),
        };
        let is_kept = answer.is_ok();
        let orders = feature.hears(Event::Answered(number, answer), &facts, NOW);
        let keeps = |order: &Order<(), Page>| matches!(order, Order::Keep { .. });
        assert_eq!(orders.iter().any(keeps), is_kept, "{name}");
        let page = orders.into_iter().find_map(|order| match order {
            Order::Shows(7, page) => page.updates,
            _ => None,
        });
        let its = page.expect("the page has changed").computers.remove(0);
        let said = its.end.iter().chain(&its.below).map(text);
        lines.insert(name, said.collect::<String>());
    }
    assert_eq!(lines.len(), 9);
    assert_eq!(lines["read_healthy"], "Up to date");
    assert_eq!(lines["degraded_stopped_and_update_waiting"], "3 updates");
    assert_eq!(
        lines["service_too_old"],
        "Its CortexKit is too old to show its parts here."
    );
    assert_ne!(lines["service_away"], lines["service_too_old"]);
}
