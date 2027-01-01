//! The dock joined to everything: a thumb that moves it, the page above that follows, and its filter.

use std::collections::BTreeSet;

use phone_core::{BoardState, DockCommand, DockFilter, End, FilterValue, Kind, Signal, View};

use crate::agree::{any_time, anything};
use crate::boards::{asked, dock, set_board, shown};
use crate::computer::Service;
use crate::support::{HOUR, MINUTE, SECOND, cases};
use crate::truth::key_of;
use crate::world::{Conduct, Tally, World, at_rest, member_of};

fn chosen(world: &World) -> Option<String> {
    let facts = world.screens.home.facts.as_ref().expect("the home page");
    facts.chosen.as_ref().map(ToString::to_string)
}

fn above(world: &World) -> &str {
    world.screens.fonso.as_ref().expect("a page").fonso.as_str()
}

/// Everything is known, also the board of each, and then nobody touches anything for a while.
fn known(fonsos: usize) -> (World, Vec<String>) {
    let mut world = at_rest(fonsos);
    world.signal(Signal::Metered(true));
    let dock = dock(&world);
    for (place, id) in dock.iter().enumerate() {
        set_board(&mut world, id, 1 + place as u64 % 6);
        world.show_fonso(id);
        world.run(2 * SECOND);
    }
    world.run(5 * MINUTE);
    world.forget_the_past();
    (world, dock)
}

/// Which board each of them has here.
fn board_of(place: usize) -> Option<u64> {
    Some(1 + place as u64 % 6)
}

#[test]
fn a_thumb_that_goes_over_forty_fonsos_and_back_asks_nobody_until_it_rests() {
    let (mut world, dock) = known(40);
    let was_chosen = chosen(&world);
    // The page can be older than the truth, and nobody knows that before the thumb rests.
    set_board(&mut world, &dock[7], 5);
    world.run(MINUTE);
    world.forget_the_past();
    let jobs = world.jobs;
    let way = (0..40).chain((0..40).rev());
    for place in way {
        world.passes(&dock[place]);
        world.run(50);
        assert_eq!(above(&world), dock[place]);
        assert_eq!(shown(&world), board_of(place), "{place}");
    }
    world.run(249);
    assert_eq!(world.tally, Tally::default(), "somebody was asked");
    assert_eq!(world.jobs, jobs, "something was written");
    assert_eq!(chosen(&world), was_chosen, "nobody rests yet");
    // Each of them was one page, and none came twice. The one at the turn is in the middle all the while.
    for (place, id) in dock.iter().enumerate() {
        let pages = world.screens.batches[&View::Fonso(id.as_str().into())];
        assert_eq!(pages, if place == 39 { 1 } else { 2 }, "{place}");
    }
    world.run(10);
    assert_eq!(chosen(&world).as_ref(), Some(&dock[0]));
    world.run(MINUTE);
    assert_eq!(asked(&mut world), (1, 0));
    assert!(world.jobs > jobs, "the choice is kept");
    world.check_fonso();

    world.passes(&dock[7]);
    world.run(299);
    assert_eq!((asked(&mut world), shown(&world)), ((0, 0), board_of(7)));
    world.run(5 * SECOND);
    assert_eq!((asked(&mut world), shown(&world)), ((1, 1), Some(5)));
    world.check_fonso();
}

/// All that wait at the same moment are one turn of the loop.
#[test]
fn twenty_in_one_moment_are_one_page() {
    let (mut world, dock) = known(20);
    let turns = world.core_turns();
    for id in &dock {
        world.passes(id);
    }
    world.settle();
    assert_eq!(above(&world), dock[19]);
    let pages = world.screens.batches.keys().cloned().collect::<Vec<_>>();
    assert_eq!(pages, [View::Fonso(dock[19].as_str().into())]);
    assert!(world.core_turns() <= turns + 2);
    assert!(world.screens.open.is_empty(), "each command has its reply");

    // Back to the same one: the screen has let go of the page meanwhile, so it comes whole.
    world.forget_the_past();
    for place in [18, 19] {
        world.passes(&dock[place]);
    }
    world.screens.fonso = None;
    world.settle();
    assert_eq!((above(&world), shown(&world)), (&*dock[19], board_of(19)));
}

#[test]
fn an_app_that_is_slow_finds_only_the_newest_page() {
    let (mut world, dock) = known(20);
    world.is_slow = true;
    for id in &dock {
        world.passes(id);
        world.run(50);
        let batches = world.core().look().batches;
        assert_eq!(batches, [View::Fonso(id.as_str().into())]);
    }
    world.is_slow = false;
    world.run(SECOND);
    let drawn: Vec<&View> = world.screens.batches.keys().collect();
    assert_eq!(drawn, [&View::Fonso(dock[19].as_str().into())]);
    world.run(MINUTE);
    world.check_pages();
}

#[test]
fn a_board_that_comes_late_belongs_to_its_own_page() {
    let (mut world, dock) = known(5);
    world.behave(0, Service::Board, Conduct::Slow(2 * SECOND));
    set_board(&mut world, &dock[1], 6);
    world.run(MINUTE);
    world.passes(&dock[1]);
    world.run(400);
    assert_eq!(shown(&world), board_of(1));
    world.passes(&dock[2]);
    world.run(100);
    world.forget_the_past();
    // The answer for the one before comes while this one stands there.
    world.run(6 * SECOND);
    assert_eq!((above(&world), shown(&world)), (&*dock[2], board_of(2)));
    assert_eq!(
        world
            .screens
            .batches
            .get(&View::Fonso(dock[1].as_str().into())),
        None
    );
    world.passes(&dock[1]);
    world.settle();
    assert_eq!(
        shown(&world),
        Some(6),
        "it's there when the thumb comes back"
    );
}

#[test]
fn one_that_is_gone_while_it_stands_in_the_middle_leaves_an_empty_page() {
    let (mut world, dock) = known(5);
    world.passes(&dock[3]);
    world.run(100);
    world.change_truth(|truth| {
        truth.fonsos.remove(&dock[3]);
        truth.names_changed += 1;
    });
    world.run(5 * SECOND);
    let page = world.screens.fonso.as_ref().expect("a page");
    assert_eq!(page.board().state, BoardState::NotReadYet);
    assert_eq!(page.lanes.facts.as_ref().unwrap().row, None);
    assert_ne!(chosen(&world).as_ref(), Some(&dock[3]));
    let next = chosen(&world).expect("somebody else stands there");
    world.passes(&next);
    world.run(MINUTE);
    world.check_pages();
}

/// By a tap on an alert, for example.
#[test]
fn a_page_that_is_opened_is_wanted_at_once_and_its_fonso_is_the_chosen_one() {
    let (mut world, dock) = known(5);
    world.passes(&dock[1]);
    world.run(100);
    world.show_fonso(&dock[3]);
    world.run(50);
    assert_eq!(asked(&mut world).0, 1);
    assert_eq!(chosen(&world).as_ref(), Some(&dock[3]));
    // The same one, while its time runs.
    world.passes(&dock[2]);
    world.run(100);
    world.show_fonso(&dock[2]);
    world.run(50);
    assert_eq!(asked(&mut world).0, 1);
    assert_eq!(chosen(&world).as_ref(), Some(&dock[2]));
}

/// The thumb has left the dock, so it has come to rest.
#[test]
fn whoever_does_something_else_has_stopped_where_the_dock_stands() {
    let (mut world, dock) = known(5);
    world.passes(&dock[1]);
    world.run(50);
    world.show(View::Bell);
    world.run(50);
    assert_eq!(chosen(&world).as_ref(), Some(&dock[1]));

    // The app leaves, and Android ends it.
    world.show_fonso(&dock[1]);
    world.run(MINUTE);
    world.passes(&dock[3]);
    world.run(50);
    world.go_back();
    world.run(SECOND);
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.settle();
    assert_eq!(chosen(&world).as_ref(), Some(&dock[3]));

    // Another one was picked before it has rested. That one is it, also a moment later.
    world.passes(&dock[2]);
    world.run(50);
    world.command(Kind::Dock(DockCommand::Chosen(dock[4].as_str().into())));
    world.run(SECOND);
    assert_eq!(chosen(&world).as_ref(), Some(&dock[4]));
}

/// The thumb goes away from an open page and comes back to it: nothing is closed and opened again.
#[test]
fn the_page_that_the_thumb_comes_back_to_was_watched_all_the_while() {
    let (mut world, dock) = known(5);
    world.show_fonso(&dock[2]);
    world.run(MINUTE);
    world.forget_the_past();
    for _ in 0..200 {
        world.passes(&dock[3]);
        world.run(100);
        world.passes(&dock[2]);
        world.run(100);
    }
    world.run(MINUTE);
    assert_eq!(asked(&mut world), (0, 0));
    world.check_fonso();
}

/// Fifty people with their boards are in memory before anybody is connected.
#[test]
fn after_a_start_the_page_of_each_of_fifty_is_there_at_once() {
    let (mut world, dock) = known(50);
    world.go_back();
    world.run(SECOND);
    world.end_core();
    world.go_front_unopened();
    world.lose_network();
    world.open();
    world.settle();
    for (place, id) in dock.iter().enumerate() {
        world.passes(id);
        world.run(50);
        assert_eq!(
            (above(&world), shown(&world)),
            (id.as_str(), board_of(place))
        );
    }
}

// The filter

fn filter(world: &mut World, value: FilterValue, is_chosen: bool) {
    let id = world.command(Kind::Dock(DockCommand::Filter { value, is_chosen }));
    world.settle();
    assert_eq!(world.screens.ends.get(&id), Some(&End::Done));
}

fn label(label: &str) -> FilterValue {
    FilterValue::Label(label.into())
}

fn is_filtered(world: &World) -> DockFilter {
    world
        .screens
        .home
        .facts
        .as_ref()
        .expect("the home page")
        .filter
}

#[test]
fn the_filter_is_kept_and_hides_no_question() {
    let mut world = at_rest(6);
    let all = dock(&world);
    world.change_truth(|truth| {
        for (place, id) in all.iter().enumerate() {
            let fonso = truth.fonsos.get_mut(id).unwrap();
            fonso.labels = vec![if place < 2 { "Work" } else { "Home" }];
        }
        truth.names_changed += 1;
        truth.ask(&all[5]);
    });
    world.run(MINUTE);
    world.check_pages();
    world.show(View::Filter);
    filter(&mut world, label("Work"), true);
    let there = |world: &World| dock(world).into_iter().collect::<BTreeSet<_>>();
    let work: BTreeSet<String> = all[..2].iter().cloned().collect();
    assert_eq!(there(&world), work);
    assert_eq!(is_filtered(&world), DockFilter::On);
    world.check_bell();
    let rows = &world.screens.filter.rows;
    let rows: Vec<_> = rows
        .iter()
        .map(|row| (row.value.as_words().1, row.is_chosen, row.fonsos))
        .collect();
    assert_eq!(
        rows,
        [
            ("opencode2", false, 6),
            ("Home", false, 4),
            ("Work", true, 2)
        ]
    );
    assert_eq!(world.screens.filter.facts.unwrap().fits, 2);

    // Android ends the app a moment later, and the next one begins without a network.
    world.end_core();
    world.lose_network();
    world.open();
    world.settle();
    assert_eq!(there(&world), work);
    // An alert leads to one that the filter hides.
    world.show_fonso(&all[5]);
    world.settle();
    assert_eq!(chosen(&world).as_ref(), Some(&all[5]));
    assert_eq!(there(&world).len(), 3);
    world.passes(&all[0]);
    world.run(SECOND);
    assert_eq!(there(&world), work);
    world.command(Kind::Dock(DockCommand::ClearFilter));
    world.change_network(0);
    world.run(5 * MINUTE);
    world.check_pages();
}

/// One thing that the person does with the dock.
fn the_person_moves_the_dock(world: &mut World) {
    let ids = dock(world);
    match world.random.below(8) {
        0 => _ = world.command(Kind::Dock(DockCommand::ClearFilter)),
        1..4 => {
            // A tap can toggle only a row the app has shown, even if the list has changed since it drew the row.
            let rows: Vec<_> = world
                .screens
                .filter
                .rows
                .iter()
                .filter(|row| {
                    matches!(
                        row.value,
                        FilterValue::Computer(_)
                            | FilterValue::Workspace(_)
                            | FilterValue::Label(_)
                    )
                })
                .collect();
            if world.view == View::Filter && !rows.is_empty() {
                let row = &rows[world.random.below(rows.len())];
                let value = row.value.clone();
                let is_chosen = !row.is_chosen;
                world.command(Kind::Dock(DockCommand::Filter { value, is_chosen }));
            }
        }
        4 => world.show(View::Filter),
        _ if ids.is_empty() => {}
        _ => {
            for _ in 0..1 + world.random.below(30) {
                let id = world.random.one_of(&ids);
                world.passes(&id);
                let span = world.random.between(0, 400);
                world.run(span);
                // Nobody else's page comes after it.
                if !world.is_slow && !world.is_stopped() {
                    assert_eq!(above(world), id);
                }
            }
        }
    }
}

/// Labels and workspaces for those that have none yet, by their numbers.
fn sorts(world: &mut World) {
    for (id, fonso) in &mut world.truth.fonsos {
        let number: usize = id.trim_start_matches("agent_").parse().unwrap();
        if fonso.workspace.is_none() {
            fonso.workspace = Some(["ws_1", "ws_2"][number % 2]);
            fonso.labels =
                [vec![], vec!["Work"], vec!["Home"], vec!["Work", "Home"]][number % 4].clone();
            world.truth.names_changed += 1;
        }
    }
}

#[test]
fn whatever_happens_no_question_is_hidden_and_the_chosen_fonso_is_there() {
    cases("whatever_happens_no_question_is_hidden", 60, |case| {
        let mut world = World::new(1 + (case % 3) as usize, 1_000 + case);
        world.open();
        for _ in 0..80 {
            sorts(&mut world);
            if world.is_stopped() || world.random.once_in(2) {
                anything(&mut world);
            } else {
                the_person_moves_the_dock(&mut world);
            }
            let span = any_time(&mut world.random);
            world.run(span);
            if let Some(facts) = &world.screens.home.facts {
                let ids = dock(&world);
                let is_there = |chosen: &String| ids.contains(chosen);
                assert!(chosen(&world).is_none_or(|chosen| is_there(&chosen)));
                assert!(facts.filter != DockFilter::FitsNobody || ids.is_empty());
            }
        }
        world.clock.takes_back_the_stop();
        if !world.is_stopped() {
            world.go_back();
            world.run(0);
        }
        world.is_well();
        if world.membership.computers.is_empty() {
            world.join(member_of(0..1));
        }
        sorts(&mut world);
        world.tell_truth();
        world.run(4 * MINUTE);
        world.show(View::Filter);
        world.run(SECOND);
        world.check_bell();

        // The dock has exactly those that fit, and beside them only one that is chosen in spite of it.
        let page = world.screens.filter.clone();
        let chosen_values: Vec<&FilterValue> = page
            .rows
            .iter()
            .filter(|row| row.is_chosen)
            .map(|row| &row.value)
            .collect();
        let several = world.membership.computers.len() > 1;
        let has = |id: &str, value: &FilterValue| {
            let fonso = &world.truth.fonsos[id];
            match value {
                FilterValue::Label(label) => fonso.labels.contains(&&**label),
                FilterValue::Workspace(workspace) => fonso.workspace == Some(&**workspace),
                FilterValue::Computer(key) => several && key.as_str() == key_of(fonso.at),
                _ => panic!("nobody has chosen {value:?}"),
            }
        };
        let fits = |id: &str| {
            chosen_values.iter().all(|value| {
                let kind = value.as_words().0;
                chosen_values
                    .iter()
                    .any(|other| other.as_words().0 == kind && has(id, other))
            })
        };
        // The workspace of one that lives where the phone can't look is known only from before.
        let is_sure = |id: &&String| world.is_paired(world.truth.fonsos[*id].at);
        let there = dock(&world);
        let chosen_one = chosen(&world);
        for id in world.truth.fonsos.keys().filter(is_sure) {
            let is_there = there.contains(id);
            assert_eq!(
                is_there,
                fits(id) || (is_there && chosen_one.as_ref() == Some(id)),
                "{id} {chosen_values:?}"
            );
        }
        assert!(there.is_empty() || chosen_one.is_some_and(|its| there.contains(&its)));
        for row in page.rows.iter().filter(|row| row.is_chosen) {
            assert!(row.fonsos > 0, "nobody has {row:?} any more");
        }
        world.command(Kind::Dock(DockCommand::ClearFilter));
        world.run(HOUR);
        world.check_pages();
        assert_eq!(is_filtered(&world), DockFilter::Off);
        // And the page follows the dock as before.
        for id in dock(&world) {
            world.passes(&id);
            world.run(30 * SECOND);
            world.check_fonso();
        }
        assert!(world.screens.open.is_empty(), "a command has no reply");
    });
}
