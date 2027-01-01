//! Opening, losses of every kind, coming back, and what the page says when something doesn't answer.

use alfonso_chat::chat_levels::Level;
use phone_chat::{Aim, Change, Edge, Event, Life, Says, Shows, StepAct, Why, Window, refused};
use serde_json::{Value, json};

use crate::phone::{PAGE, Phone, STUDIO, WORKSHOP, address, settled};
use crate::world::World;
use phone_chat::fakes::{Chat, Computer};

/// A chat with so many messages, numbered from w1 on.
pub fn with(count: usize) -> World {
    let mut chat = Chat::new("ses", "one");
    let mut nth = 0;
    chat.fill(count, || {
        nth += 1;
        format!("w{nth}")
    });
    World::new(Computer::with(chat))
}

/// The operations that were asked for since the last look.
pub fn asked(world: &mut World) -> Vec<String> {
    std::mem::take(&mut world.asked)
        .into_iter()
        .map(|(operation, _)| operation)
        .collect()
}

fn count(world: &World, operation: &str) -> usize {
    let asked = world.asked.iter();
    asked.filter(|(asked, _)| asked == operation).count()
}

const WATCH: &str = "session.chat_watch";
const READ: &str = "session.chat_read";

#[test]
fn a_chat_opens_with_one_watch_and_a_reply_flows_in() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(1_000);
    assert_eq!(world.phone.screen.facts.shows, Shows::Chat);
    let before = [
        "person: w1",
        "said: w2",
        "person: w3",
        "said: w4",
        "person: w5",
        "said: w6",
    ];
    assert_eq!(world.phone.text(), before);
    assert_eq!(
        asked(&mut world),
        [WATCH],
        "the watch's first answer has all"
    );

    let last = |world: &World| world.phone.text()[6..].to_vec();
    world.write(|chat| chat.person("w7"));
    world.run(200);
    world.write(|chat| chat.words("w8 "));
    world.write(|chat| chat.words("w9 "));
    world.run(1_000);
    assert_eq!(last(&world), ["person: w7", "said: w8 w9 …", "now "]);
    world.write(|chat| chat.call("a.rs"));
    world.run(1_000);
    let running = ["person: w7", "said: w8 w9", "call: a.rs runs", "now "];
    assert_eq!(last(&world), running);
    world.write(Chat::store_step);
    world.run(1_000);
    assert_eq!(last(&world)[1], "said: w8 w9");
    world.write(Chat::end_call);
    world.write(|chat| chat.words("w10"));
    world.run(1_000);
    world.write(Chat::rest);
    world.run(1_000);
    assert_eq!(
        last(&world),
        ["person: w7", "said: w8 w9", "call: a.rs ", "said: w10"]
    );
    assert_eq!(asked(&mut world), [""; 0]);
}

#[test]
fn a_reply_that_is_stored_under_another_name_keeps_its_rows() {
    let mut world = with(2);
    world.studio().chat().renames = true;
    world.open(Aim::Usual);
    world.run(1_000);
    world.write(|chat| chat.person("w3"));
    world.write(|chat| chat.words("w4 w5 "));
    world.write(|chat| chat.call("a.rs"));
    world.run(1_000);
    let keys = |world: &World| {
        let rows = world.phone.screen.rows.iter();
        let rows = rows.filter(|row| !matches!(row.says, Says::Now { .. }));
        rows.map(|row| row.key.clone()).collect::<Vec<_>>()
    };
    let before = keys(&world);
    let batches = world.phone.screen.batches.len();
    world.write(Chat::rest);
    world.run(1_000);
    assert_eq!(keys(&world), before);
    let batches = world.phone.screen.batches[batches..].iter();
    let puts = batches
        .flat_map(|batch| &batch.changes)
        .filter(|change| matches!(change, Change::Put { .. }));
    assert_eq!(puts.count(), 0, "no row is made a second time");
}

#[test]
fn a_notice_that_gets_lost_is_missed_and_its_words_come() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(1_000);
    world.loses_notices = 1;
    world.write(|chat| chat.person("w7"));
    world.run(1_000);
    assert_eq!(world.loses_notices, 0);
    assert_eq!(world.phone.text().len(), 6, "nobody can know it yet");
    // The next notice, here only the sign that the watch stands, goes on from one that never came.
    world.run(21_000);
    assert_eq!(world.phone.text()[6..], ["person: w7", "now "]);
    assert_eq!(count(&world, WATCH), 2);
}

#[test]
fn after_a_break_the_page_is_what_the_computer_has() {
    type Breaks = fn(&mut World);
    let breaks: [(&str, Breaks); 4] = [
        ("the connection", |world| {
            world.disconnect(STUDIO);
            change_everything(world);
            world.run(5_000);
            world.connect(STUDIO);
        }),
        ("the service", |world| {
            world.studio().restart(false);
            world.send_notices(STUDIO);
            change_everything(world);
        }),
        ("the harness", |world| {
            change_everything(world);
            world.studio().restart(true);
            world.send_notices(STUDIO);
        }),
        ("a service that hangs", |world| {
            world.hang(STUDIO, true);
            change_everything(world);
            world.run(100_000);
            world.hang(STUDIO, false);
        }),
    ];
    for (what, breaks) in breaks {
        let mut world = with(40);
        world.open(Aim::Usual);
        world.write(|chat| chat.person("w41"));
        world.write(|chat| chat.words("w42 "));
        world.run(1_000);
        breaks(&mut world);
        world.phone.deleted.extend([42, 43]);
        world.run(120_000);
        let mut new = with(0);
        std::mem::swap(&mut new.studio().chats, &mut world.studio().chats);
        new.open(Aim::Usual);
        new.run(1_000);
        // The new one begins further down, and the old one has what it had read before.
        let (old, new_one) = (world.phone.text(), new.phone.text());
        assert_eq!(old[old.len() - new_one.len()..], new_one, "after {what}");
        assert_eq!(new.phone.screen.facts.above, Edge::More);
    }
}

fn change_everything(world: &mut World) {
    world.write(|chat| chat.words("w43 "));
    world.write(Chat::store_step);
    world.write(|chat| chat.rewrite(0, "w44"));
    world.write(|chat| chat.person("w45"));
    world.write(|chat| chat.words("w46 "));
}

#[test]
fn whoever_comes_back_sees_the_same_rows_in_the_first_frame() {
    let mut world = with(80);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w81"));
    world.write(|chat| chat.words("w82 "));
    world.write(|chat| chat.call("a.rs"));
    world.run(1_000);
    for is_at_end in [true, false] {
        let last = world.phone.screen.rows.len() - 1;
        world.sees(last - 4, last - usize::from(!is_at_end), is_at_end);
        world.run(1_000);
        let before = settled(&world.phone.screen.rows);
        world.give(Event::Left);
        world.run(5_000);
        asked(&mut world);
        world.open(Aim::Usual);
        world.phone.fetch();
        assert_eq!(settled(&world.phone.screen.rows), before);
        world.run(1_000);
        assert_eq!(settled(&world.phone.screen.rows), before);
        assert_eq!(
            asked(&mut world),
            [""; 0],
            "the watch has stood all the time"
        );
    }
    // What came meanwhile is there at once, too, and no word of it is played.
    world.give(Event::Left);
    world.write(|chat| chat.words("w83 w84 w85 "));
    world.run(5_000);
    world.open(Aim::Usual);
    world.phone.fetch();
    let text = world.phone.text();
    assert!(text.contains(&"said: w83 w84 w85 …".to_owned()), "{text:?}");
}

#[test]
fn a_chat_that_was_kept_with_less_of_the_work_shows_at_once_with_more() {
    let mut world = with(6);
    world.write(|chat| chat.call("a.rs"));
    world.write(Chat::rest);
    let key = world.studio().chat().key.clone();
    let open = |world: &mut World, level: Level| {
        world.give(Event::Open {
            page: PAGE.into(),
            at: Some(address(STUDIO, &key)),
            level,
            aim: Aim::Usual,
        });
    };
    open(&mut world, Level::Conversation);
    world.run(35_000);
    let simple = world.phone.text();
    let kept = std::mem::take(&mut world.phone.kept);
    assert_eq!(kept.len(), 1);
    world.disconnect(STUDIO);
    let now = world.phone.now;
    world.phone = Phone::new();
    world.phone.now = now;
    world.phone.kept = kept;
    open(&mut world, Level::Everything);
    world.phone.fetch();
    assert_eq!(world.phone.text(), simple);
    world.connect(STUDIO);
    world.run(5_000);
    let text = world.phone.text();
    assert!(text.contains(&"call: a.rs ".to_owned()), "{text:?}");
    assert_eq!(world.phone.screen.facts.shows, Shows::Chat);
}

#[test]
fn a_page_that_was_left_while_it_waited_for_the_work_still_gets_it() {
    let mut world = with(6);
    world.write(|chat| chat.call("a.rs"));
    world.write(Chat::rest);
    let key = world.studio().chat().key.clone();
    let open = |world: &mut World, level: Level| {
        world.give(Event::Open {
            page: PAGE.into(),
            at: Some(address(STUDIO, &key)),
            level,
            aim: Aim::Usual,
        });
    };
    open(&mut world, Level::Conversation);
    world.run(1_000);
    open(&mut world, Level::Everything);
    world.give(Event::Left);
    open(&mut world, Level::Everything);
    world.run(1_000);
    let text = world.phone.text();
    assert!(text.contains(&"call: a.rs ".to_owned()), "{text:?}");
}

#[test]
fn no_more_than_two_chats_are_held_and_watched() {
    let mut world = with(6);
    let mut keys = vec![world.studio().chat().key.clone()];
    for name in ["two", "three"] {
        let mut chat = Chat::new("ses", name);
        chat.names = name;
        chat.fill(4, || name.into());
        keys.push(chat.key.clone());
        world.studio().chats.insert(chat.key.clone(), chat);
    }
    for (key, page) in keys.iter().zip([PAGE, "bo", "cy"]) {
        world.give(Event::Open {
            page: page.into(),
            at: Some(address(STUDIO, key)),
            level: Level::Everything,
            aim: Aim::Usual,
        });
        world.run(1_000);
        // The screen's last word on the first page comes late.
        world.give(Event::Sees {
            page: PAGE.into(),
            window: Window {
                first: "w1".into(),
                offset: 0,
                last: "w2".into(),
                is_at_end: true,
                by_hand: false,
            },
        });
        assert!(world.phone.chats.held() <= 2);
    }
    assert_eq!(world.chats_watched(), 2);
}

#[test]
fn in_the_back_nothing_is_watched_and_in_front_it_goes_on() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(1_000);
    world.give(Event::Back);
    assert_eq!(world.chats_watched(), 0);
    asked(&mut world);
    world.write(|chat| chat.person("w7"));
    world.run(600_000);
    assert_eq!(asked(&mut world), [""; 0]);
    let before = world.phone.text();
    world.give(Event::Front);
    world.phone.fetch();
    assert_eq!(world.phone.text(), before);
    world.run(1_000);
    assert_eq!(world.phone.text()[6..], ["person: w7", "now "]);
    let (operation, params) = &world.asked[0];
    assert_eq!(operation, WATCH);
    assert!(params["after"].is_u64(), "it goes on from what it holds");
}

#[test]
fn a_page_that_only_covers_the_chat_leaves_its_watch_and_its_place() {
    let mut world = with(80);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w81"));
    world.write(|chat| chat.call("a.rs"));
    world.write(Chat::rest);
    world.run(1_000);
    world.sees(3, 8, false);
    world.run(1_000);
    let rows = world.phone.screen.rows.clone();
    let call = rows.iter().rev().find_map(|row| match &row.says {
        Says::Call(call) => call.call.clone(),
        _ => None,
    });
    asked(&mut world);
    let call = call.expect("a call");
    world.give(Event::Step(StepAct::Open { call }));
    world.run(60_000);
    assert!(world.phone.chats.is_step_open());
    world.write(|chat| chat.person("w82"));
    world.give(Event::Step(StepAct::Closed));
    world.run(1_000);
    assert_eq!(world.phone.screen.opened.len(), 1, "the page never moved");
    assert_eq!(world.phone.screen.rows[..rows.len()], rows);
    assert_eq!(count(&world, WATCH), 0);
}

#[test]
fn older_entries_come_by_themselves_and_an_edge_says_whether_there_are_more() {
    let mut world = with(100);
    world.open(Aim::Usual);
    world.run(1_000);
    assert_eq!(world.phone.text().len(), 30);
    let facts = |world: &World| {
        let facts = &world.phone.screen.facts;
        (facts.above, facts.below)
    };
    assert_eq!(facts(&world), (Edge::More, Edge::Whole));
    for _ in 0..4 {
        world.sees(0, 8, false);
        world.run(1_000);
    }
    assert_eq!(facts(&world), (Edge::Whole, Edge::Whole));
    assert_eq!(world.phone.text().len(), 100);
}

#[test]
fn a_page_of_one_line_reads_on_until_it_is_full() {
    let mut chat = Chat::new("ses", "one");
    chat.fill(20, || "some words".into());
    for nth in 0..300 {
        chat.call(&format!("{nth}.rs"));
        chat.store_step();
        chat.end_call();
    }
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.give(Event::Open {
        page: PAGE.into(),
        at: Some(address(STUDIO, &key)),
        level: Level::Activity,
        aim: Aim::Usual,
    });
    world.run(1_000);
    assert_eq!(world.phone.text().len(), 1, "thirty calls are one line");
    for _ in 0..8 {
        let last = world.phone.screen.rows.len() - 1;
        world.sees(0, last, true);
        world.run(1_000);
    }
    assert!(world.phone.text().len() > 15, "{:?}", world.phone.text());
}

#[test]
fn a_service_that_says_nothing_shows_after_ten_seconds() {
    let mut world = with(6);
    world.hang(STUDIO, true);
    world.open(Aim::Usual);
    world.run(9_000);
    let facts = |world: &World| world.phone.screen.facts.clone();
    assert!(!facts(&world).not_answering);
    world.run(2_000);
    assert!(facts(&world).not_answering);
    assert_eq!(facts(&world).shows, Shows::Nothing);
    // The computer has said that the watch stands, and nothing for ten seconds since.
    assert!(world.phone.signs.contains(&Life::Waits(STUDIO)));
    world.hang(STUDIO, false);
    world.run(2_000);
    assert!(!facts(&world).not_answering);
    assert_eq!(world.phone.text().len(), 6);
}

#[test]
fn a_computer_that_is_too_old_says_so_and_the_chat_comes_once_it_is_updated() {
    let mut world = with(6);
    world.studio().is_old = true;
    world.open(Aim::Usual);
    world.run(5_000);
    let shows = |world: &World| world.phone.screen.facts.shows.clone();
    assert_eq!(shows(&world), Shows::Trouble(Why::TooOld));
    world.studio().is_old = false;
    world.run(60_000);
    assert_eq!(shows(&world), Shows::Chat);
    assert_eq!(world.phone.text().len(), 6);
}

#[test]
fn a_chat_that_no_app_may_read_is_closed_and_its_copy_goes() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(35_000);
    assert_eq!(world.phone.kept.len(), 1);
    let closes = |world: &mut World, why| {
        world.studio().chat().is_closed = Some(why);
        world.studio().restart(false);
        world.send_notices(STUDIO);
        world.run(5_000);
    };
    // The Fonso can come back from the archive, and its chat with it.
    let archived = refused("session_moved", "no", Some(json!({"archive": "a"})));
    closes(&mut world, archived);
    let shows = |world: &World| world.phone.screen.facts.shows.clone();
    assert_eq!(shows(&world), Shows::Closed(Why::Archived));
    world.give(Event::Left);
    assert_eq!(world.phone.kept.len(), 1);

    world.studio().chat().is_closed = None;
    world.open(Aim::Usual);
    world.run(5_000);
    closes(&mut world, refused("chat_not_readable", "no", None));
    assert_eq!(shows(&world), Shows::Closed(Why::Private));
    asked(&mut world);
    world.run(600_000);
    assert_eq!(
        asked(&mut world),
        [""; 0],
        "nothing changes by asking again"
    );
    world.give(Event::Left);
    assert_eq!(world.phone.kept.len(), 0);
}

#[test]
fn a_chat_that_goes_on_in_another_session_keeps_its_rows_until_the_new_one_is_there() {
    for (computer, session) in [(STUDIO, "two"), (WORKSHOP, "one"), (WORKSHOP, "two")] {
        let mut world = with(20);
        world.add(WORKSHOP, Computer::default());
        world.open(Aim::Usual);
        world.run(1_000);
        let before = world.phone.text();
        let key = world.studio().chat().key.clone();
        let chat = world.studio().chats.remove(&key).unwrap();
        let mut chat = chat.moved_to(&key.0, session);
        chat.person("w21");
        let new = chat.key.clone();
        world
            .link(computer)
            .computer
            .chats
            .insert(new.clone(), chat);
        world.link(computer).delay = 3_000;
        world.give(Event::Moved {
            page: PAGE.into(),
            at: Some(address(computer, &new)),
        });
        world.run(2_000);
        assert_eq!(world.phone.text(), before, "{computer:?} {session}");
        let batches = world.phone.screen.batches.len();
        world.run(8_000);
        let after = world.phone.text();
        assert_eq!(after[..20], before);
        assert_eq!(after[20..], ["person: w21", "now "]);
        let changes = world.phone.screen.batches[batches..].iter();
        let changes = changes.flat_map(|batch| &batch.changes).count();
        assert_eq!(changes, 2, "the rows that both have stay");
        assert_eq!(world.chats_watched(), 1);
    }
}

#[test]
fn a_page_that_was_left_before_its_new_chat_had_come_goes_there_when_it_is_opened_again() {
    let mut world = with(20);
    world.open(Aim::Usual);
    world.run(1_000);
    let key = world.studio().chat().key.clone();
    let chat = world.studio().chats.remove(&key).unwrap();
    let mut chat = chat.moved_to(&key.0, "two");
    chat.person("w21");
    let new = chat.key.clone();
    world.studio().chats.insert(new.clone(), chat);
    world.give(Event::Moved {
        page: PAGE.into(),
        at: Some(address(STUDIO, &new)),
    });
    world.give(Event::Left);
    world.run(1_000);
    world.open_at(STUDIO, &new, Aim::Usual);
    world.run(1_000);
    assert_eq!(world.phone.text()[20..], ["person: w21", "now "]);
}

#[test]
fn what_is_undone_goes_and_nothing_else_moves() {
    let mut world = with(20);
    world.open(Aim::Usual);
    world.run(1_000);
    let batches = world.phone.screen.batches.len();
    world.phone.deleted.extend([19, 20]);
    world.write(|chat| chat.undo(2));
    world.run(5_000);
    assert_eq!(world.phone.text().len(), 18);
    let changes = world.phone.screen.batches[batches..].iter();
    let changes = changes.flat_map(|batch| &batch.changes);
    assert!(
        changes
            .clone()
            .all(|it| matches!(it, Change::Remove { .. }))
    );
    assert_eq!(changes.count(), 2);
}

#[test]
fn a_read_that_never_ends_is_a_failure_and_is_asked_again() {
    let mut world = with(100);
    world.open(Aim::Usual);
    world.run(1_000);
    let calls = |world: &World| count(world, READ);
    let before = calls(&world);
    world.hang(STUDIO, true);
    world.sees(0, 5, false);
    world.run(1_000);
    assert_eq!(calls(&world), before + 1);
    // The app has given it up, and has said so to the rules, or nothing more would ever be asked above the page.
    world.run(25_000);
    world.hang(STUDIO, false);
    world.run(70_000);
    assert!(calls(&world) > before + 1);
    assert!(world.phone.text().len() > 30);
}

#[test]
fn at_rest_only_the_signs_of_the_watch_come() {
    let mut world = with(40);
    world.open(Aim::Usual);
    world.run(60_000);
    asked(&mut world);
    let batches = world.phone.screen.batches.len();
    world.run(3_600_000);
    assert_eq!(asked(&mut world), [""; 0]);
    assert_eq!(world.phone.screen.batches.len(), batches);
}

/// The watch stands and asks nothing, so only this finds out that the way to the computer is gone under a half-written reply.
#[test]
fn a_reply_that_stands_still_has_its_link_looked_at() {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.run(1_000);
    world.phone.signs.clear();
    let looks = |world: &World| {
        let signs = world.phone.signs.iter();
        signs.filter(|sign| **sign == Life::Waits(STUDIO)).count()
    };
    world.run(120_000);
    assert_eq!(looks(&world), 0, "at rest there's nothing to wait for");

    world.write(|chat| chat.person("w3"));
    world.run(1_000);
    assert!(world.phone.screen.facts.works);
    world.phone.signs.clear();
    world.run(8_000);
    assert_eq!(looks(&world), 0);
    // A Fonso that thinks is as silent as a network that is gone. The watch itself speaks every 20 seconds.
    world.run(52_000);
    assert!((3..=5).contains(&looks(&world)), "{}", looks(&world));
    assert!(
        world.phone.screen.facts.is_current,
        "looking changes nothing"
    );

    world.disconnect(STUDIO);
    world.phone.signs.clear();
    world.run(60_000);
    assert_eq!(looks(&world), 0, "without a session there's no link");
}

/// On the home page it's the same rule: only when the computer has been silent for a while, nobody of it looks busy.
#[test]
fn a_fonso_looks_busy_through_a_short_drop_and_not_when_its_computer_is_silent() {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w3"));
    world.run(1_000);
    let stands = |world: &World| {
        let facts = &world.phone.screen.facts;
        (facts.works, facts.is_current)
    };
    let says = |world: &mut World, answers| {
        let computer = STUDIO;
        world.give(Event::Answers { computer, answers });
        world.phone.fetch();
    };
    assert_eq!(stands(&world), (true, true));
    world.disconnect(STUDIO);
    world.phone.fetch();
    assert_eq!(stands(&world), (true, false), "nobody knows better");
    // Meanwhile the Fonso has come to its end, and that counts as soon as the computer says it.
    world.write(Chat::rest);
    world.run(3_000);
    assert_eq!(stands(&world), (true, false));
    world.connect(STUDIO);
    world.run(1_000);
    assert_eq!(stands(&world), (false, true));
    world.write(|chat| chat.person("w4"));
    world.run(1_000);
    world.disconnect(STUDIO);
    world.run(10_000);
    assert_eq!(stands(&world), (true, false));
    says(&mut world, false);
    assert_eq!(stands(&world), (false, false), "the page says it's silent");
    assert_eq!(world.phone.text().last().unwrap(), "person: w4");
    world.connect(STUDIO);
    world.run(1_000);
    assert_eq!(stands(&world), (true, true));
    // The computer is there, but the service with the chats says nothing.
    world.disconnect(STUDIO);
    world.hang(STUDIO, true);
    world.connect(STUDIO);
    world.run(9_000);
    assert_eq!(stands(&world), (true, false));
    world.run(3_000);
    assert!(world.phone.screen.facts.not_answering);
    assert_eq!(stands(&world), (false, false));
}

/// The screen has a button for it, and the stop has to name the reply that the person sees.
#[test]
fn the_page_names_the_reply_that_a_stop_would_end() {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.run(1_000);
    let stops = |world: &World| {
        let stops = world.phone.screen.facts.stops.clone();
        stops.map(|its| (its.harness, its.session, its.run))
    };
    assert_eq!(stops(&world), None, "the Fonso rests");

    world.write(|chat| chat.person("w3"));
    world.run(1_000);
    let first = stops(&world).expect("it works");
    world.write(Chat::rest);
    world.run(1_000);
    assert_eq!(stops(&world), None);
    world.write(|chat| chat.person("w4"));
    world.run(1_000);
    let next = stops(&world).expect("it works again");
    assert_eq!((&first.0, &first.1), (&next.0, &next.1));
    assert_ne!(first.2, next.2, "another reply has another name");

    // Whoever is silent doesn't look busy, and nobody knows whether there's still something to stop.
    world.disconnect(STUDIO);
    world.give(Event::Answers {
        computer: STUDIO,
        answers: false,
    });
    world.phone.fetch();
    assert_eq!(stops(&world), None);
}

/// Such a chat would stand until the person has signed in or an account is free, although they may want something else by now.
#[test]
fn a_reply_that_is_paused_for_the_person_or_an_account_can_be_stopped() {
    for (reason, can_be_stopped) in [
        ("auth_required", true),
        ("spend_limit", true),
        ("account_limit", true),
        ("concurrency_full", true),
        ("tool_held", true),
        ("a_later_one", false),
    ] {
        let mut world = with(2);
        world.write(|chat| {
            let run = json!({"runId": "r9", "state": "paused", "reason": reason});
            chat.says.insert("lastRun".into(), run);
        });
        world.open(Aim::Usual);
        world.run(1_000);
        let stops = world.phone.screen.facts.stops.as_ref();
        let run = stops.map(|its| &*its.run);
        assert_eq!(run, can_be_stopped.then_some("r9"), "{reason}");
    }
}

fn recorded_refusal(raw: &str) -> phone_chat::Failure {
    let reply: Value = serde_json::from_str(raw).unwrap();
    refused(
        reply["code"].as_str().unwrap(),
        reply["message"].as_str().unwrap(),
        reply.get("detail").cloned(),
    )
}

#[test]
fn the_chat_reader_preserves_the_spending_placement_cause_at_the_end_of_a_turn() {
    use alfonso_chat::list::now::Now;
    use alfonso_chat::list::shared::{Answer, Held, Taken};

    let facts: Value = serde_json::from_str(include_str!(
        "../../fixtures/chat-list-spending-placement-v1/resumed.json"
    ))
    .unwrap();
    let opening: Answer = serde_json::from_value(json!({
        "log": "chat", "asOf": 1,
        "entries": [{"id": "chat", "kind": "chat", "place": "~~", "rev": 1, "content": facts}],
    }))
    .unwrap();
    let mut held = Held::new();
    assert_eq!(held.opened(&opening), Taken::Done);

    let mut now = Now::new();
    assert!(now.take(&held, &[], None));
    let error = now.last_run.as_ref().unwrap().error.as_ref().unwrap();
    assert_eq!(
        error.provider_code.as_deref(),
        Some("account_selection_final")
    );
    assert_eq!(error.cause.as_deref(), Some("spending_placement_changed"));
}

#[test]
fn a_chat_that_comes_back_from_the_backup_says_what_it_waits_for_and_is_there_by_itself() {
    let mut world = with(6);
    let why = recorded_refusal(include_str!(
        "../../fixtures/chat-list-restoring-v1/read-needs-folder.json"
    ));
    world.studio().chat().is_closed = Some(why);
    world.open(Aim::Usual);
    world.run(5_000);
    let sentence = "This chat comes back once its folder is chosen on this computer. It was \
                    /home/mara/meadow.";
    let shows = |world: &World| world.phone.screen.facts.shows.clone();
    let restoring = Shows::Trouble(Why::Restoring(sentence.into()));
    assert_eq!(shows(&world), restoring);
    world.studio().chat().is_closed = None;
    world.run(60_000);
    assert_eq!(shows(&world), Shows::Chat);
    assert_eq!(world.phone.text().len(), 6);
}

#[test]
fn a_chat_names_its_computer_that_is_being_brought_back_and_is_there_by_itself() {
    let restoring = || {
        let detail = json!({"host_reason": "restoring", "host_refusal": "target_unavailable"});
        refused(
            "fed_target_unavailable",
            "Written for the log.",
            Some(detail),
        )
    };
    let shows = |world: &World| world.phone.screen.facts.shows.clone();
    let says = |sentence: &str| Shows::Trouble(Why::Restoring(sentence.into()));
    let bare = || refused("fed_target_unavailable", "Written for the log.", None);
    let hears = |refusal| {
        let mut world = with(6);
        world.studio().chat().is_closed = Some(refusal);
        world.open(Aim::Usual);
        world.run(600_000);
        (shows(&world), asked(&mut world), world)
    };
    let (unexplained, without_the_word, _) = hears(bare());
    assert_eq!(unexplained, Shows::Trouble(Why::Failed));
    let (unnamed, with_the_word, mut world) = hears(restoring());
    assert_eq!(
        unnamed,
        says("This chat is being brought back from the backup.")
    );
    assert_eq!(with_the_word, without_the_word, "it costs no call");

    for name in ["studio", "Workshop"] {
        world.give(Event::ComputerName {
            computer: STUDIO,
            name: Some(name.into()),
        });
        world.run(1_000);
        let sentence =
            format!("Bringing {name} back. You can go on writing when it\u{2019}s done.");
        assert_eq!(shows(&world), says(&sentence));
    }

    world.give(Event::ComputerName {
        computer: STUDIO,
        name: None,
    });
    world.run(1_000);
    assert_eq!(shows(&world), unnamed);

    world.studio().chat().is_closed = None;
    world.run(60_000);
    assert_eq!(shows(&world), Shows::Chat);
    assert_eq!(world.phone.text().len(), 6);
}

#[test]
fn a_chat_that_is_in_no_backup_is_asked_for_again_only_when_it_is_opened() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(35_000);
    let missing = recorded_refusal(include_str!(
        "../../fixtures/chat-list-restoring-v1/read-not-backed-up.json"
    ));
    world.studio().chat().is_closed = Some(missing);
    world.studio().restart(false);
    world.send_notices(STUDIO);
    world.run(5_000);
    let shows = |world: &World| world.phone.screen.facts.shows.clone();
    assert_eq!(shows(&world), Shows::Closed(Why::NotBackedUp));
    asked(&mut world);
    world.run(600_000);
    assert_eq!(asked(&mut world), [""; 0]);
    world.give(Event::Left);
    assert_eq!(world.phone.kept.len(), 1, "this copy may be the last one");
    world.studio().chat().is_closed = None;
    world.open(Aim::Usual);
    world.run(5_000);
    assert_eq!(shows(&world), Shows::Chat);
}

/// A kept copy looks like a finished page, and the Fonso may be in the middle of something.
/// Nothing is tried again by the phone, so the person has to know what to do. What was read stays, and it's all there again once the
/// two are paired anew.
#[test]
fn a_chat_says_that_its_computer_does_not_know_this_phone_any_more() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(5_000);
    let shows = |world: &World| world.phone.screen.facts.shows.clone();
    assert_eq!(shows(&world), Shows::Chat);
    let text = world.phone.text();
    let refuses = |refuses| Event::RefusesPhone {
        computer: STUDIO,
        refuses,
    };
    world.disconnect(STUDIO);
    world.give(refuses(true));
    world.phone.fetch();
    assert_eq!(shows(&world), Shows::Closed(Why::RefusesPhone));
    assert_eq!(world.phone.text(), text);

    // Another computer that does so says nothing about this chat.
    world.give(refuses(false));
    world.connect(STUDIO);
    world.give(Event::RefusesPhone {
        computer: WORKSHOP,
        refuses: true,
    });
    world.run(5_000);
    assert_eq!(shows(&world), Shows::Chat);
}

#[test]
fn a_kept_copy_is_not_current_until_its_computer_has_said_everything() {
    let mut world = with(40);
    world.open(Aim::Usual);
    world.run(1_000);
    assert!(world.phone.screen.facts.is_current);
    world.give(Event::Back);
    world.write(|chat| chat.person("w9"));
    let kept = std::mem::take(&mut world.phone.kept);
    let now = world.phone.now;
    world.disconnect(STUDIO);
    world.phone = crate::phone::Phone::new();
    (world.phone.now, world.phone.kept) = (now, kept);
    world.open(Aim::Usual);
    world.run(1_000);
    let facts = world.phone.screen.facts.clone();
    assert!(!world.phone.screen.rows.is_empty() && !facts.works);
    assert!(!facts.is_current, "nobody has asked the computer yet");
    world.connect(STUDIO);
    world.run(1_000);
    let facts = &world.phone.screen.facts;
    assert!(facts.is_current && facts.works);
    assert_eq!(
        world.phone.text().iter().rev().nth(1).unwrap(),
        "person: w9"
    );
}

/// The phone has kept ten messages. While the app was away, five more came and then a turn with thirty calls. The service that has the
/// chats was started anew meanwhile, so it can't say what has changed since, and gives the thirty newest entries and nothing else. The
/// page is open at its end now, and one line stands for all thirty calls.
fn back_after_thirty_calls() -> World {
    let mut world = with(10);
    world.open(Aim::Usual);
    world.run(1_000);
    world.give(Event::Back);
    let kept = std::mem::take(&mut world.phone.kept);
    let now = world.phone.now;
    world.disconnect(STUDIO);
    world.write(|chat| {
        for nth in 11..=15 {
            chat.person(&format!("w{nth}"));
        }
        chat.words("w16 ");
        for nth in 0..30 {
            chat.call(&format!("{nth}.rs"));
        }
        chat.rest();
    });
    // Otherwise it would still know all changes since then, and tell them.
    world.studio().restart(false);
    world.phone = Phone::new();
    (world.phone.now, world.phone.kept) = (now, kept);
    world.open(Aim::Usual);
    let (page, level) = (PAGE.into(), Level::Activity);
    world.give(Event::Shows { page, level });
    world.connect(STUDIO);
    world.run(2_000);
    let rows = world.phone.text();
    assert!(rows.contains(&"person: w9".to_owned()), "{rows:?}");
    assert!(!rows.contains(&"person: w11".to_owned()), "{rows:?}");
    assert_eq!(world.phone.screen.facts.above, Edge::Whole);
    world
}

fn has_the_five(world: &World) -> bool {
    let rows = world.phone.text();
    (11..=15).all(|nth| rows.contains(&format!("person: w{nth}")))
}

/// What was kept stands above the newest entries as it was. What is missing in between comes when the reader is near.
#[test]
fn a_gap_above_the_newest_entries_closes_when_the_reader_comes_near() {
    let mut world = back_after_thirty_calls();
    let last = world.phone.screen.rows.len() - 1;
    world.sees(1, last, false);
    world.run(2_000);
    assert!(has_the_five(&world), "{:?}", world.phone.text());
}

/// Thirty calls fold into one line, so the gap is on the screen of somebody who has only opened the chat, although the newest
/// thirty entries would mostly fill it. So a page at the chat's end has to say what is in sight, too.
#[test]
fn a_gap_that_is_in_sight_at_the_end_of_the_chat_closes_by_itself() {
    let mut world = back_after_thirty_calls();
    let last = world.phone.screen.rows.len() - 1;
    // The first row of the page isn't in sight: the screen is full.
    world.sees(1, last, true);
    world.run(60_000);
    assert!(has_the_five(&world), "{:?}", world.phone.text());
}
