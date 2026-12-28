//! Whatever happens: when the world is well again, the pages show what is so.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

use phone_core::phone_details::{First, Tab, WorkKind};
use phone_core::phone_rooms::ListedRoom;
use phone_core::{
    AlertsAre, BellOrder, DockCommand, Field, Kind, Membership, OnDetails, PushAddress, Refusal,
    Report, RoomEntry, SessionId, Signal, Sizes, View, WatchEnd,
};

use crate::computer::{EVERY, Service, WATCHED};
use crate::histories::top_of;
use crate::paintings::SIZES;
use crate::screens::Screens;
use crate::support::{HOUR, MINUTE, Random, SECOND, cases};
use crate::talks::the_person_is_in_a_room;
use crate::truth::Truth;
use crate::world::{Conduct, World, member_of};

const ENDS: [WatchEnd; 6] = [
    WatchEnd::Restarted,
    WatchEnd::Moved,
    WatchEnd::NotNow,
    WatchEnd::TooLarge,
    WatchEnd::NotAllowed,
    WatchEnd::NotSent,
];

const REFUSALS: [Refusal; 6] = [
    Refusal::Updating,
    Refusal::Restoring,
    Refusal::TooLarge,
    Refusal::NotAllowed,
    Refusal::NotUnderstood,
    Refusal::NotNow,
];

fn any_conduct(random: &mut Random) -> Conduct {
    match random.below(8) {
        0 => Conduct::Slow(random.between(0, 40 * SECOND)),
        7 => Conduct::LongAnswers(random.between(1, 100 * SECOND)),
        1 => Conduct::Hangs,
        2 => Conduct::RefusesReadings(random.one_of(&REFUSALS)),
        3 => Conduct::LosesReadings,
        4 => Conduct::EndsWatches(random.between(0, 90 * SECOND), random.one_of(&ENDS)),
        5 => Conduct::GarbledNotices,
        _ => Conduct::GarbledAnswers,
    }
}

/// One of these services, or that of a page about one thing.
fn one_of(random: &mut Random, services: &[Service]) -> Service {
    if random.once_in(4) {
        return random.one_of(&[
            Service::Board,
            Service::Details,
            Service::Room,
            Service::Room,
        ]);
    }
    if random.once_in(5) {
        return Service::Pictures;
    }
    random.one_of(services)
}

/// One thing that happens in the world or that the person does.
pub fn anything(world: &mut World) {
    if world.is_stopped() {
        // Only the world goes on, or the app does, and then the person has most often come back.
        if world.random.once_in(3) {
            if !world.random.once_in(4) {
                world.go_front();
            }
            return world.stop(false);
        }
    } else if world.random.once_in(3) {
        return the_person_does_something(world);
    }
    let at = world.random.below(world.computers.len());
    let known_after = world.random.between(0, 2 * SECOND);
    match world.random.below(23) {
        0..9 => {
            // Often several things at once, as when a Fonso ends its turn.
            let changes = 1 + world.random.below(4);
            let real = world.real();
            // The last place is a computer that the phone isn't paired with.
            let everywhere = world.computers.len() + 1;
            for _ in 0..changes {
                world.truth.change(&mut world.random, everywhere, real);
            }
            world.tell_truth();
        }
        9 | 10 => {
            let service = one_of(&mut world.random, &EVERY);
            let conduct = any_conduct(&mut world.random);
            world.behave(at, service, conduct);
        }
        11 if world.random.once_in(2) => world.restarts_as_a_whole(at, known_after),
        11 => world.vanish(at, known_after),
        12 => world.come_back(at),
        13 => world.break_session(at, known_after),
        14 if world.has_network() => world.lose_network(),
        14 | 15 => world.change_network(known_after),
        16 => {
            let service = if world.random.once_in(4) {
                Service::Room
            } else {
                world.random.one_of(&WATCHED)
            };
            let end = world.random.one_of(&ENDS);
            world.end_watch(at, service, end);
        }
        17 => {
            let end = world.random.one_of(&ENDS);
            world.restart(at, end);
        }
        18 => world.computers[at].splits ^= true,
        20.. => world.something_about_alerts(at),
        _ => world.delay = world.random.between(1, 3 * SECOND),
    }
}

/// Whatever belongs to the pictures alone.
fn something_with_pictures(world: &mut World) {
    match world.random.below(6) {
        0 => world.loses_pictures(true),
        1 | 2 => world.loses_pictures(false),
        3 => {
            // Another size of what is on the display, and back again.
            let bigger = Sizes {
                dock: 29,
                list: 22,
                ..SIZES
            };
            world.sizes = world.random.one_of(&[SIZES, bigger]);
            world.signal(Signal::Sizes(world.sizes));
        }
        4 => world.draws_nothing ^= true,
        _ => {
            let link = world.last_numbers_of_links();
            if let Some(link) = link {
                world.say_late(Report::OperationsChanged(link), 0);
            }
        }
    }
}

fn the_person_does_something(world: &mut World) {
    match world.random.below(33) {
        27.. => the_person_is_in_a_room(world),
        24.. => something_with_pictures(world),
        16..22 => the_person_opens_pages(world),
        22 => {
            let is_metered = world.random.once_in(2);
            world.signal(Signal::Metered(is_metered));
        }
        0 | 1 => world.go_front(),
        2 => world.go_back(),
        3 => {
            world.go_back();
            let span = world.random.between(0, 35 * SECOND);
            world.run(span);
            world.stop(true);
        }
        4 | 5 => {
            let view = world.random.one_of(&[View::Home, View::Bell, View::Rooms]);
            world.show(view);
        }
        6 => {
            let on = world.random.once_in(2);
            world.command(Kind::Dock(DockCommand::Touched(on)));
        }
        7 => {
            let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
            if !ids.is_empty() {
                let id = ids[world.random.below(ids.len())].as_str().into();
                world.command(Kind::Dock(DockCommand::Chosen(id)));
            }
        }
        8 => {
            let order = world
                .random
                .one_of(&[BellOrder::OldestFirst, BellOrder::NewestFirst]);
            world.command(Kind::BellOrder(order));
        }
        9 => {
            let mut command = world.screens.new_command(Kind::Draft {
                edition: 0,
                cursor: None,
                answers: None,
                urgent: false,
                field: Field::Fonso("agent_0001".into()),
                text: "a draft".into(),
            });
            command.computer = Some(crate::truth::key_of(0).into());
            world.give(command);
        }
        10 if world.random.once_in(2) => {
            // Android stops the app in the middle of whatever it does next.
            let after = world.random.below(12);
            let span = world.random.between(0, HOUR);
            world.clock.stop_after(after, span, || {});
        }
        10 => world.is_slow ^= true,
        11 => {
            world.fetch();
        }
        12 => {
            // The app is ended and opened again on the same folder.
            world.end_core();
            world.open();
        }
        13 => {
            let count = world.random.below(world.computers.len() + 1);
            world.join(member_of(0..count));
        }
        // The person signs out.
        14 if world.random.once_in(3) => world.join(Membership::default()),
        14 => world.join(member_of((0..world.computers.len()).rev())),
        _ => world.signal(Signal::TimeChanged),
    }
}

/// Goes to the page of a Fonso, and sometimes on to others, each after a rest that is long enough for the page or for
/// more than that.
fn the_person_opens_pages(world: &mut World) {
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    if ids.is_empty() {
        return;
    }
    for _ in 0..1 + world.random.below(4) {
        let id = &ids[world.random.below(ids.len())];
        if world.random.once_in(2) {
            world.show_details(id);
            the_person_looks_into_a_history(world);
        } else {
            world.show_fonso(id);
        }
        let rest = world.random.between(0, 3 * SECOND);
        world.run(rest);
    }
    if world.random.once_in(4) {
        world.show(View::Home);
    }
}

fn the_person_looks_into_a_history(world: &mut World) {
    for _ in 0..world.random.below(5) {
        let rest = world.random.between(0, 2 * SECOND);
        world.run(rest);
        let rows = world
            .screens
            .details
            .iter()
            .flat_map(|page| &page.work.rows);
        let keys: Vec<_> = rows.map(|line| line.row.key.clone()).collect();
        let tab = world
            .random
            .one_of(&[Tab::Work, Tab::Work, Tab::Asks, Tab::Timeline]);
        let what = match world.random.below(8) {
            0 => OnDetails::ReadAnew,
            1 => OnDetails::Choose(Some(WorkKind::Mason)),
            2 => OnDetails::Choose(Some(WorkKind::Sidekick)),
            3 => OnDetails::Choose(None),
            4 if !keys.is_empty() => OnDetails::Card(Some(world.random.one_of(&keys))),
            _ => OnDetails::Older(tab),
        };
        world.on_details(what);
    }
}

pub fn any_time(random: &mut Random) -> i64 {
    match random.below(20) {
        0..7 => 0,
        7..13 => random.between(0, SECOND),
        13..16 => random.between(0, 20 * SECOND),
        16..19 => random.between(0, 3 * MINUTE),
        _ => random.between(0, 3 * HOUR),
    }
}

/// The rows of the home page in an order that depends on nothing but them. The order of the dock is what the person has
/// made of it, and another phone has another one.
fn sorted(screens: &Screens) -> Vec<phone_core::HomeRow> {
    let mut rows = screens.home.rows.clone();
    rows.sort_by(|one, other| one.fonso.cmp(&other.fonso));
    rows
}

/// The rooms in their order, without the computers. Of two that have come equally far, a phone stays with the one that it had.
fn rooms_of(screens: &Screens) -> Vec<ListedRoom> {
    let rows = screens.room_list.rows.iter();
    let rooms = rows.map(|line| match &line.room {
        RoomEntry::Room(room) => ListedRoom {
            computer: "any".into(),
            ..room.clone()
        },
        RoomEntry::Making(making) => panic!("{making:?} was never begun"),
    });
    let mut rooms: Vec<ListedRoom> = rooms.collect();
    // Of two that had their last word at the same moment, any can be the first.
    rooms.sort_by(|one, other| (other.at, &one.room).cmp(&(one.at, &other.room)));
    rooms
}

#[test]
fn whatever_happens_the_pages_show_what_is_so_when_the_world_is_well_again() {
    let seen = AtomicU64::new(0);
    let unread = AtomicU64::new(0);
    let pictures = AtomicU64::new(0);
    cases("whatever_happens", 60, |case| {
        let mut world = World::new(1 + (case % 3) as usize, case);
        world.truth.paints = true;
        world.is_asked = true;
        world.alerting.says = Some(AlertsAre::Address(PushAddress("somewhere".to_owned())));
        world.open();
        for _ in 0..80 {
            anything(&mut world);
            let span = any_time(&mut world.random);
            world.run(span);
        }

        seen.fetch_add(world.core_turns(), Ordering::Relaxed);
        unread.fetch_add(world.unread().len() as u64, Ordering::Relaxed);

        pictures.fetch_add(world.brush.work().len() as u64, Ordering::Relaxed);

        world.clock.takes_back_the_stop();
        world.draws_nothing = false;
        // A file that has vanished too often is drawn again only when the person comes back.
        if !world.is_stopped() {
            world.go_back();
            world.run(0);
        }
        world.is_well();
        if world.membership.computers.is_empty() {
            world.join(member_of(0..1));
        }
        // An approval that ends just now would be another one for each of the two phones below.
        let soon = world.real()..world.real() + HOUR;
        world.change_truth(|truth| {
            truth
                .cards
                .retain(|_, card| card.ends_at.is_none_or(|end| !soon.contains(&end)));
            // An open room stays at its computer although another one may have come further.
            truth.rooms_come_together();
        });
        // From here on nobody asks the loop, so whatever it still does it does by itself.
        world.is_asked = false;
        // The longest patience with an answer that will never come, and a minute.
        world.run(4 * MINUTE);
        world.check_pages();
        world.check_faces();
        // And nothing moves any more, unless the time alone has changed a mood: a Fonso gets sleepy, or an approval ends.
        let moods = |world: &World| {
            let rows = world.screens.home.rows.iter();
            let moods = rows.map(|row| (row.fonso.to_string(), row.mood));
            moods.collect::<Vec<_>>()
        };
        world.brush.work();
        let (before, looks) = (moods(&world), world.asked_for_pictures());
        world.run(HOUR);
        if moods(&world) == before {
            assert_eq!(world.brush.work(), [""; 0], "it draws for nothing");
        }
        assert_eq!(world.asked_for_pictures(), looks, "it asks for nothing");
        world.check_alerts();
        world.go_back();
        world.run(6 * MINUTE);
        world.go_front();
        world.run(2 * MINUTE);
        world.check_old_alerts();
        let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
        let mut histories = BTreeMap::new();
        for id in &ids {
            world.show_fonso(id);
            world.run(30 * SECOND);
            world.check_fonso();
            world.show_details(id);
            world.on_details(OnDetails::Choose(None));
            world.run(30 * SECOND);
            world.check_details();
            histories.insert(id, top_of(world.details()));
        }
        let rooms: BTreeSet<String> = (world.truth.rooms.keys())
            .map(|(_, room)| room.clone())
            .collect();
        // The person's last words have arrived meanwhile, at one of the computers first.
        world.change_truth(Truth::rooms_come_together);
        let mut ends = BTreeMap::new();
        for room in &rooms {
            world.show_room(room);
            world.run(30 * SECOND);
            world.check_room();
            ends.insert(room, world.room().clone());
        }
        world.show(View::Rooms);
        world.run(SECOND);
        world.check_room_list();
        // What the lanes of a page announce isn't waited for any more.
        world.show(View::Home);
        // The words of a post that its room shows go with a write that comes some minutes later.
        world.run(6 * MINUTE);
        // Only a Fonso that will be sleepy a day after its last turn, or an approval that ends.
        let wake_at = world.core().wake_at();
        assert!(
            wake_at.is_none_or(|at| at > world.now() + 30 * MINUTE),
            "it still waits"
        );
        assert!(world.screens.open.is_empty(), "a command has no reply");

        let mut first = std::mem::take(&mut world.screens);
        let mut world = world.with_another_phone();
        world.open();
        if let Some(facts) = &first.bell.facts {
            world.command(Kind::BellOrder(facts.order));
        }
        world.run(MINUTE);
        world.check_pages();
        world.check_faces();
        // Of a picture that can't be drawn here, the first phone may still show the one that the Fonso had before.
        world.without_old_faces(&mut first);
        let mut second = std::mem::take(&mut world.screens);
        world.without_old_faces(&mut second);
        world.screens = second;
        assert_eq!(sorted(&first), sorted(&world.screens));
        assert_eq!(first.bell.rows, world.screens.bell.rows);
        assert_eq!(first.bell.facts, world.screens.bell.facts);
        for room in &rooms {
            world.show_room(room);
            world.run(2 * SECOND);
            world.check_room();
            let (one, other) = (&ends[room], world.room());
            let whole = one.whole().min(other.whole());
            assert_eq!(one.end(whole), other.end(whole), "{room}");
        }
        world.show(View::Rooms);
        world.run(SECOND);
        world.check_room_list();
        assert_eq!(rooms_of(&first), rooms_of(&world.screens));
        assert_eq!(first.room_list.facts, world.screens.room_list.facts);
        for id in &ids {
            world.show_details(id);
            world.run(2 * SECOND);
            let is_read = world.details().facts().work.list.first == First::Read;
            if is_read {
                assert_eq!(histories[id], top_of(world.details()), "{id}");
            }
        }
    });
    let (seen, unread) = (seen.into_inner(), unread.into_inner());
    let pictures = pictures.into_inner();
    println!(
        "{seen} turns, {pictures} pictures, {unread} answers and notices that nobody could read"
    );
}

/// Orders and reports cross. The driver needn't sort out what is over; the loop does.
#[test]
fn a_report_about_something_that_is_over_changes_nothing() {
    let mut world = crate::world::at_rest(3);
    let (watch, reading, link) = world.last_numbers();
    world.break_sessions(0);
    world.run(MINUTE);
    world.forget_the_past();
    let before = world.screens.home.rows.clone();
    world.say_late(Report::Notice(watch, b"{".to_vec()), 0);
    world.say_late(Report::WatchEnded(watch, WatchEnd::NotNow), 0);
    world.say_late(Report::Answered(reading, vec![b"[]".to_vec()]), 0);
    world.say_late(Report::Failed(reading), 0);
    world.run(MINUTE);
    assert_eq!(world.tally.requests(), 0);

    // The link is another one after a while in the back.
    world.go_back();
    world.run(MINUTE);
    world.go_front();
    world.run(MINUTE);
    world.forget_the_past();
    world.say_late(Report::SessionDown(link), 0);
    world.say_late(Report::SessionUp(link, SessionId(0)), 0);
    world.run(MINUTE);
    assert_eq!(world.tally.requests(), 0);
    assert_eq!(world.unread(), []);
    assert_eq!(world.screens.home.rows, before);
}

/// While Android has stopped the app, a session can come, go and be followed by another one. The loop hears of all that at
/// once. What it orders for the first one must not be opened in the second, where nobody would ever close it.
#[test]
fn an_order_names_the_session_that_it_was_meant_for() {
    let mut world = crate::world::at_rest(3);
    let (_, _, link) = world.last_numbers();
    let (first, second) = (SessionId(1_001), SessionId(1_002));
    world.say_late(Report::SessionUp(link, first), 0);
    world.say_late(Report::SessionDown(link), 0);
    world.say_late(Report::SessionUp(link, second), 0);
    world.run(0);
    // Both are none that the driver knows, so it opens nothing, and the test sees what they were meant for.
    assert_eq!(world.too_late, [[first; 6], [second; 6]].concat());
}
