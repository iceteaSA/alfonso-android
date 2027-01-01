//! Random worlds, with the promises of [`World`] looked at after every event.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Mutex,
};

use crate::{support::*, world::*};

/// Something that the person does on the page.
fn anything_on_the_page(world: &mut World) {
    let on = world.random.once_in(2);
    let tag = world.random.one_of(&TOOLS);
    let tap = match world.random.below(19) {
        0 | 1 => check(tag, on),
        2 => Tap::Way {
            tag: tag.into(),
            way: world.random.one_of(&Way::ALL),
        },
        3 => Tap::ServedBy {
            tag: "code".into(),
            service: if on { "one".into() } else { "two".into() },
        },
        4 => Tap::Single {
            tag: "code".into(),
            name: world.random.one_of(&["code_a", "code_b", "grep"]).into(),
            on,
        },
        5 => turn(world.random.one_of(&FLOWS), on),
        6 => turn(world.random.one_of(&EXTRAS), !world.random.once_in(4)),
        7 | 8 => {
            let id = world.random.one_of(&SKILLS);
            let rows = world.makeup.peek(Tab::Skills).lines;
            let row = rows.into_iter().find_map(|line| match line.row {
                Row::Skill(row) if line.key == Key::Skill(id.into()) => Some(row),
                _ => None,
            });
            let Some(row) = row else {
                return;
            };
            let wish = match world.random.below(4) {
                0 => SkillWish::Default,
                _ => SkillWish::To(world.random.one_of(&Use::ALL)),
            };
            choose(id, wish, &row.list)
        }
        9 | 10 => switch(world.random.one_of(&PLUGINS), on),
        11..14 => {
            let on = !world.random.once_in(4);
            enable(world.random.one_of(&ABILITIES), on)
        }
        17 | 18 => Tap::AbilityChanges {
            id: world.random.one_of(&ABILITIES).into(),
            on,
        },
        _ => pick(world.random.one_of(&ABILITIES), world.random.one_of(&PICKS)),
    };
    world.tell(Event::Tap(tap));
}

/// The person turns on every ability and chooses what each may read. Single taps hardly ever bring two finished choices into one
/// save, and only then one request is about several.
fn turns_on_several_abilities(world: &mut World) {
    for id in ABILITIES {
        world.tell(Event::Tap(enable(id, true)));
        for _ in 0..world.random.below(6) {
            world.goes_on();
        }
        if let Some(Hold::Choose { ability, .. }) = world.bar.hold.clone() {
            let what = world.random.one_of(&PICKS);
            world.tell(Event::Tap(pick(&ability.to_lowercase(), what)));
        }
    }
    // A calendar can disappear after all the picks are shown but before the save reaches the computer.
    if world.bar.can_save && world.computer.has_home && world.random.once_in(4) {
        world.computer.has_home = false;
    }
    world.presses_save();
}

/// The person turns on every plugin, while they are updated and the phone's key is new to the service. What stands between the sheet and
/// the last plugin hardly ever happens in single steps.
fn turns_on_plugins(world: &mut World) {
    // Their list is only read when somebody looks at it.
    world.tell(Event::Shows(Tab::Plugins));
    for _ in 0..4 {
        world.goes_on();
    }
    for name in PLUGINS {
        world.tell(Event::Tap(switch(name, true)));
    }
    world.presses_save();
    for _ in 0..world.random.below(20) {
        match world.random.below(12) {
            0 => {
                let name = world.random.one_of(&PLUGINS);
                world.computer.update_plugin(name);
            }
            1 => world.computer.knows_the_key = !world.computer.knows_the_key,
            2..6 => world.answers_the_sheet(),
            _ => {
                world.goes_on();
            }
        }
    }
}

fn anything(world: &mut World) {
    if world.sheet.is_some() && world.random.once_in(2) {
        return world.answers_the_sheet();
    }
    match world.random.below(62) {
        0..22 => anything_on_the_page(world),
        22..29 => world.presses_save(),
        29 | 30 => {
            let tab = world.random.one_of(&Tab::ALL);
            world.tell(Event::Shows(tab));
        }
        31 | 32 => world.tell(Event::Again),
        33..36 => world.meddles(),
        36 => world.session(false),
        37 | 38 => world.session(true),
        39 => {
            let service = world
                .random
                .one_of(&["prefrontal", "plexus", "cerebellum", "cingulate"]);
            if !world.computer.down.insert(service) {
                world.computer.down.clear();
            }
        }
        40 => world.computer.down.clear(),
        41 => {
            world.leaves();
            if world.random.once_in(2) {
                for _ in 0..world.random.below(12) {
                    world.goes_on();
                }
            }
            match world.random.once_in(2) {
                true => world.ends(),
                false => world.tell(Event::InFront(true)),
            }
        }
        // It's ended while it's in front, and has only what an earlier pause has kept.
        42 => world.ends(),
        43 if !world.bar.is_saving && world.random.once_in(3) => world.tell(Event::Discard),
        44 => {
            world.computer.is_moving = !world.computer.is_moving;
            if world.random.once_in(2) {
                let place = if world.computer.is_moving {
                    Place::Moving
                } else {
                    Place::Here
                };
                world.tell(Event::Runs(place));
            }
        }
        45 | 46 => turns_on_several_abilities(world),
        47 => turns_on_plugins(world),
        _ => {
            for _ in 0..1 + world.random.below(6) {
                world.goes_on();
            }
        }
    }
}

/// Everything that is under way ends, and the page looks at all of its tabs.
fn everything_ends(world: &mut World) {
    let drain = |world: &mut World| {
        for _ in 0..10_000 {
            if !world.goes_on() {
                // The person comes back to a sheet that they had left open.
                if world.sheet.is_none() {
                    return;
                }
                world.answers_the_sheet();
            }
        }
        panic!("it never ends{}", world.story());
    };
    drain(world);
    for tab in Tab::ALL {
        world.tell(Event::Shows(tab));
        world.tell(Event::SessionUp);
        world.tell(Event::Again);
        drain(world);
    }
}

/// Page and computer agree, except for what is marked. And each row that is marked has a difference.
fn they_agree(world: &mut World) {
    let truth = world.computer.truth();
    let (page, marked) = world.page();
    assert!(page.len() > 12, "{page:?}{}", world.story());
    let mut rows: BTreeMap<String, bool> = BTreeMap::new();
    for (name, value) in &page {
        // What was saved for an ability can be gone, and then its name can't stand on the page.
        let is_gone = name.starts_with("ability") && truth[name].contains("home");
        let is_same = truth[name] == *value;
        if !marked.contains(name) {
            let story = world.story();
            let its = &truth[name];
            assert!(
                is_same || is_gone,
                "{name} is {value} and not marked, {its}{story}"
            );
            if value == "false"
                && let Some(plugin) = name.strip_prefix("plugin ")
            {
                assert!(
                    !world.computer.elsewhere.contains(plugin),
                    "{name} is off on the page but still on at another computer{story}"
                );
            }
            continue;
        }
        // A tool or an ability can have several things on one row.
        let (first, _) = name.split_once(' ').expect("two words");
        let row = match name.strip_prefix("ability_changes ") {
            Some(id) => format!("ability {id}"),
            None if TOOLS.contains(&first) => first.into(),
            None => name.clone(),
        };
        // Going back to the default is a change, also when the default is what was chosen before.
        let is_a_way_back =
            (name.strip_prefix("skill ")).is_some_and(|id| world.computer.skills[id].is_some());
        *rows.entry(row).or_default() |= !is_same || is_gone || is_a_way_back;
    }
    for line in world.makeup.peek(Tab::Flows).lines {
        // It stays marked until the computer has said so to this very request.
        if let (Key::Flow(package), Row::Flow(row)) = (line.key, line.row)
            && row.is_being_set_up
        {
            rows.remove(&format!("flow {package}"));
        }
    }
    if world.computer.is_catalog_away {
        // What was changed besides the check box waits, and doesn't stand on the page until then.
        rows.remove("code");
    }
    for (row, differs) in rows {
        assert!(
            differs,
            "{row} is marked, and nothing differs{}",
            world.story()
        );
    }
}

/// The person settles what holds the save, and saves until nothing is left.
fn the_person_finishes(world: &mut World) {
    for _ in 0..12 {
        everything_ends(world);
        they_agree(world);
        if world.bar.changes == 0 {
            return;
        }
        match world.bar.hold.clone() {
            Some(Hold::Clash(clash)) => world.tell(Event::Tap(check(&clash.tags[1], false))),
            Some(Hold::Choose { ability, .. }) => {
                world.tell(Event::Tap(pick(&ability.to_lowercase(), "work")));
            }
            Some(Hold::TooManyAbilities(_)) => {
                let rows = world.makeup.peek(Tab::Abilities).lines.into_iter();
                let mut its = rows.filter_map(|line| match line.row {
                    Row::Ability(row) if row.is_changed && row.checked == Some(true) => {
                        Some(row.id)
                    }
                    _ => None,
                });
                let id = its.next_back().expect("one of them");
                world.tell(Event::Tap(enable(&id, false)));
            }
            Some(Hold::WaitsForTools { .. }) => world.computer.is_catalog_away = false,
            Some(other) if !world.bar.can_save => panic!("{other:?}{}", world.story()),
            _ => {}
        }
        world.presses_save();
    }
    panic!("it's never saved{}", world.story());
}

fn run(case: u64) -> World {
    let mut world = World::new(case);
    for _ in 0..30 + world.random.below(150) {
        anything(&mut world);
    }
    if world.random.once_in(8) {
        // The Fonso has moved away for good, and the computer says so to whatever comes.
        world.computer.is_elsewhere = true;
        for _ in 0..20 {
            anything_on_the_page(&mut world);
            world.presses_save();
            world.goes_on();
        }
        world.tell(Event::InFront(true));
        world.session(true);
        world.computer.down.clear();
        world.is_kind = true;
        world.tell(Event::Runs(Place::Elsewhere));
        everything_ends(&mut world);
        assert_eq!(
            (world.bar.changes, world.makeup.to_keep()),
            (0, None),
            "{}",
            world.story()
        );
        world.seen.insert("moved".into());
        return world;
    }
    world.is_kind = true;
    world.computer.is_moving = false;
    world.computer.knows_the_key = true;
    world.computer.down.clear();
    world.session(true);
    world.tell(Event::InFront(true));
    world.tell(Event::Opens(Tab::Tools));
    world.tell(Event::Runs(Place::Here));
    the_person_finishes(&mut world);
    world
}

#[test]
fn whatever_happens_the_promises_hold() {
    struct Repeat(u64);
    impl Drop for Repeat {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_MAKEUP_CASE={} cargo test -p phone-makeup promises",
                    self.0
                );
            }
        }
    }
    let number = |name| {
        std::env::var(name)
            .ok()
            .map(|it| it.parse::<u64>().expect("a number"))
    };
    if let Some(case) = number("PHONE_MAKEUP_CASE") {
        run(case);
        return;
    }
    let count = number("PHONE_MAKEUP_CASES").unwrap_or(3_000);
    const THREADS: u64 = 4;
    let seen = Mutex::new(BTreeSet::new());
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let seen = &seen;
            scope.spawn(move || {
                let mut own = BTreeSet::new();
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(case);
                    own.extend(run(case).seen);
                }
                seen.lock().expect("no other thread panicked").extend(own);
            });
        }
    });
    // A world in which something never happens proves nothing about it.
    let seen = seen.into_inner().expect("no thread panicked");
    for what in [
        "agent.configure",
        "plugin_access.grant",
        "fleet.record_publish",
        "a sheet",
        "a sheet for what has changed",
        "a sheet that was closed",
        "a check that was taken back",
        "a permission that came by itself",
        "signer_unknown",
        "grant_changed",
        "permissions.revoke",
        "a revoke for all computers",
        "ability_access.grant",
        "ability_access.revoke",
        "end Answered",
        "end Refused",
        "end NotSent",
        "end NotKnown",
        "Saved",
        "Changed",
        "SkillsChanged",
        "FellOut",
        "NotSaved",
        "NotKnown",
        "BeingSetUp",
        "NotVerified",
        "configuration_changed",
        "skill_inventory_stale",
        "ability_changed",
        "invalid_request",
        "store_busy",
        "agent_moving",
        "operator_confirmation_declined",
        "flow_change_refused",
        "flow_change_unconfirmed",
        "a draft after a start",
        "moved",
    ] {
        assert!(seen.contains(what), "never seen: {what} in {seen:?}");
    }
}

#[test]
fn a_second_device_can_turn_on_changes_between_reading_and_saving() {
    let mut world = World::new(0);
    world.is_kind = true;
    everything_ends(&mut world);
    world.tell(Event::Tap(enable("calendar", true)));
    everything_ends(&mut world);
    world.tell(Event::Tap(pick("calendar", "home")));
    assert!(world.bar.can_save, "{}", world.story());

    world.computer.turns_on_calendar_changes();
    world.presses_save();
    everything_ends(&mut world);
    assert!(
        world.seen.contains("ability_changes_required"),
        "{}",
        world.story()
    );
    assert!(world.computer.ability_changes.contains("calendar"));
    let (page, marked) = world.page();
    assert_eq!(page["ability calendar"], "work");
    assert_eq!(page["ability_changes calendar"], "true");
    assert!(marked.is_empty());
}
