//! Going to a message in the chat itself: a hit of the search, an alert, a link. The page shows the stretch around it.

use phone_chat::{Aim, Edge, Event, Goal, Looking, Place, StepAct};
use serde_json::json;

use crate::phone::{PAGE, STUDIO, line};
use crate::reading::with;
use crate::world::World;

fn look_for(world: &mut World, message: &str) {
    world.give(Event::LookFor {
        page: PAGE.into(),
        goal: Goal::Message {
            message: message.into(),
        },
        sent: None,
    });
}

/// Where the page was told to go last, as the row's words.
fn place(world: &World) -> Option<String> {
    let opens = world.phone.screen.opened.last()?;
    let Place::Row { key, .. } = &opens.at else {
        return None;
    };
    let rows = &world.phone.screen.rows;
    let at = rows.iter().position(|row| row.key == *key)?;
    Some(world.phone.text()[at].clone())
}

fn edges(world: &World) -> (Edge, Edge) {
    let facts = &world.phone.screen.facts;
    (facts.above, facts.below)
}

/// The numbers of the words on the page.
fn numbers(world: &World) -> Vec<usize> {
    let text = world.phone.text();
    let numbers = text
        .iter()
        .filter_map(|line| line.rsplit_once('w')?.1.parse().ok());
    numbers.collect()
}

#[test]
fn a_message_far_back_shows_with_what_stands_around_it() {
    let mut world = with(500);
    world.open(Aim::Usual);
    world.run(1_000);
    let before = world.phone.text();
    look_for(&mut world, "m100");
    world.phone.fetch();
    assert_eq!(
        world.phone.text(),
        before,
        "the page stays until it's there"
    );
    assert_eq!(world.phone.screen.facts.looking, Looking::Looks);
    world.run(1_000);
    assert_eq!(world.phone.screen.facts.looking, Looking::No);
    assert_eq!(place(&world).as_deref(), Some("said: w100"));
    assert_eq!(edges(&world), (Edge::More, Edge::More));
    let on_page = numbers(&world);
    // One stretch without a hole, and no row that speaks of one.
    let whole: Vec<usize> = (on_page[0]..on_page[0] + on_page.len()).collect();
    assert_eq!(on_page, whole);
    assert_eq!(on_page.len(), world.phone.text().len());
    assert!(on_page.contains(&86) && on_page.contains(&114));
}

#[test]
fn from_there_it_reads_on_to_both_sides_until_it_has_grown_together_with_the_end() {
    let mut world = with(300);
    world.open(Aim::Usual);
    world.run(1_000);
    look_for(&mut world, "m150");
    world.run(1_000);
    world.sees(0, 8, false);
    world.run(1_000);
    let on_page = numbers(&world);
    assert!(on_page[0] < 130, "{on_page:?}");
    let mut rounds = 0;
    while edges(&world).1 == Edge::More {
        rounds += 1;
        assert!(rounds < 20, "it never gets to the end");
        let last = world.phone.screen.rows.len() - 1;
        world.sees(last - 8, last, false);
        world.run(1_000);
        let on_page = numbers(&world);
        let whole: Vec<usize> = (on_page[0]..on_page[0] + on_page.len()).collect();
        assert_eq!(on_page, whole);
    }
    assert_eq!(numbers(&world).last(), Some(&300));
    assert_eq!(
        world.phone.screen.opened.len(),
        2,
        "only the hit has moved it"
    );
    // It's the chat's end now, and new words come there.
    world.write(|chat| chat.person("w301"));
    world.run(1_000);
    assert_eq!(numbers(&world).last(), Some(&301));
}

#[test]
fn new_words_and_the_working_line_stand_only_at_the_end() {
    let mut world = with(300);
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.open(Aim::Usual);
    world.run(1_000);
    look_for(&mut world, "m100");
    world.run(1_000);
    let before = world.phone.text();
    world.write(|chat| chat.person("w301"));
    world.write(|chat| chat.words("w302 "));
    world.run(2_000);
    assert_eq!(world.phone.text(), before);
    world.give(Event::ToEnd(PAGE.into()));
    world.phone.fetch();
    let text = world.phone.text();
    assert_eq!(
        text[text.len() - 3..],
        ["person: w301", "said: w302 …", "now "]
    );
    let opened = world.phone.screen.opened.last().expect("a place");
    assert_eq!(opened.at, Place::End);
    assert_eq!(edges(&world), (Edge::More, Edge::Whole));

    // Whoever writes wants to see what they have written.
    look_for(&mut world, "m100");
    world.run(1_000);
    world.send("one", "w303");
    world.phone.fetch();
    let text = world.phone.text();
    assert!(
        text.iter().any(|line| line.starts_with("own: w303")),
        "{text:?}"
    );
}

#[test]
fn a_message_that_is_there_already_is_gone_to_at_once_and_nothing_begins_anew() {
    let mut world = with(200);
    world.open(Aim::Usual);
    world.run(1_000);
    let rows = world.phone.screen.rows.clone();
    look_for(&mut world, "m190");
    world.phone.fetch();
    assert_eq!(place(&world).as_deref(), Some("said: w190"));
    assert_eq!(world.phone.screen.rows, rows);
    assert_eq!(edges(&world).1, Edge::Whole);
}

#[test]
fn a_message_that_is_gone_or_cant_be_read_says_so_and_the_page_stays() {
    let mut world = with(200);
    world.open(Aim::Usual);
    world.run(1_000);
    let before = world.phone.text();
    look_for(&mut world, "m999");
    world.run(1_000);
    assert_eq!(world.phone.screen.facts.looking, Looking::Gone);
    world.hang(STUDIO, true);
    look_for(&mut world, "m20");
    world.run(30_000);
    assert_eq!(world.phone.screen.facts.looking, Looking::Failed);
    assert_eq!(world.phone.text(), before);
    assert_eq!(world.phone.screen.opened.len(), 1);
    world.hang(STUDIO, false);
    look_for(&mut world, "m20");
    world.run(5_000);
    assert_eq!(place(&world).as_deref(), Some("said: w20"));
}

#[test]
fn a_page_of_a_step_and_a_way_back_dont_move_a_page_that_stands_far_back() {
    let mut world = with(300);
    world.open(Aim::Usual);
    world.run(1_000);
    look_for(&mut world, "m100");
    world.run(1_000);
    world.sees(5, 12, false);
    let key = world.phone.screen.rows[5].key.clone();
    world.run(1_000);
    let rows = world.phone.screen.rows.clone();
    world.give(Event::Step(StepAct::Open { call: "no".into() }));
    world.run(1_000);
    assert_eq!(world.phone.screen.rows, rows);
    // Also whoever leaves the chat and comes back stands there again.
    world.give(Event::Left);
    world.run(30_000);
    world.open(Aim::Usual);
    world.phone.fetch();
    assert_eq!(world.phone.screen.rows, rows);
    let opened = world.phone.screen.opened.last().expect("a place");
    assert_eq!(opened.at, Place::Row { key, offset: 7 });
    // And after the app was in the back.
    world.give(Event::Back);
    world.run(60_000);
    world.give(Event::Front);
    world.run(2_000);
    assert_eq!(world.phone.screen.rows, rows);
}

#[test]
fn an_alert_that_is_faster_than_its_message_waits_for_it_at_the_end() {
    for comes in [true, false] {
        let mut world = with(200);
        world.open(Aim::Usual);
        world.run(1_000);
        let last = world.studio().chat().messages.last().unwrap()["createdAtMs"].as_i64();
        world.give(Event::LookFor {
            page: PAGE.into(),
            goal: Goal::Message {
                message: "m202".into(),
            },
            sent: last.map(|last| last + 90_000),
        });
        world.run(3_000);
        assert_eq!(world.phone.screen.facts.looking, Looking::Looks);
        assert_eq!(
            world.phone.screen.opened.last().expect("a place").at,
            Place::End
        );
        // One that is older than the alert says nothing about it.
        world.write(|chat| chat.person("w201"));
        world.run(3_000);
        assert_eq!(world.phone.screen.facts.looking, Looking::Looks);
        world.write(|chat| {
            if !comes {
                chat.names = "n";
            }
            chat.person("w202")
        });
        world.run(3_000);
        if comes {
            assert_eq!(world.phone.screen.facts.looking, Looking::No);
            assert_eq!(place(&world).as_deref(), Some("person: w202"));
        } else {
            assert_eq!(world.phone.screen.facts.looking, Looking::Gone);
        }
    }
}

/// An alert knows a message of a Fonso only by the call that has sent it.
#[test]
fn an_alert_leads_to_what_a_fonso_has_sent_by_the_key_of_its_call() {
    let sends = |world: &mut World, words: &str, key: &str| {
        let part = json!([{
            "type": "message", "text": words, "callKey": key, "partIndex": 0, "partKey": "0",
        }]);
        world.write(|chat| chat.message("assistant", part))
    };
    let look_for = |world: &mut World, key: &str, sent| {
        world.give(Event::LookFor {
            page: PAGE.into(),
            goal: Goal::Call { key: key.into() },
            sent,
        });
        world.run(3_000);
        world.phone.screen.facts.looking
    };
    let mut world = with(20);
    sends(&mut world, "w21", "call-21");
    for nth in 22..200 {
        world.write(|chat| chat.person(&format!("w{nth}")));
    }
    world.open(Aim::Usual);
    world.run(1_000);
    // Far back in the chat.
    assert_eq!(look_for(&mut world, "call-21", None), Looking::No);
    assert_eq!(place(&world).as_deref(), Some("said: w21"));
    // The alert was faster.
    let last = world.studio().chat().messages.last().unwrap()["createdAtMs"].as_i64();
    let sent = last.map(|last| last + 90_000);
    assert_eq!(look_for(&mut world, "call-200", sent), Looking::Looks);
    sends(&mut world, "w200", "call-200");
    world.run(3_000);
    assert_eq!(world.phone.screen.facts.looking, Looking::No);
    assert_eq!(place(&world).as_deref(), Some("said: w200"));
    // The chat doesn't have it. The page stays, and says so.
    assert_eq!(look_for(&mut world, "call-7", None), Looking::Gone);
}

#[test]
fn a_place_that_the_level_hides_is_stood_for_by_the_row_above_and_a_fold_opens() {
    use alfonso_chat::chat_levels::Level;
    use phone_chat::Says;
    use phone_chat::fakes::{Chat, Computer};

    let mut chat = Chat::new("ses", "one");
    chat.person("w1");
    chat.words("w2");
    chat.store_step();
    let mut calls = Vec::new();
    for nth in 0..4 {
        chat.call(&format!("{nth}.rs"));
        calls.extend(chat.store_step());
        chat.end_call();
    }
    chat.words("w3");
    chat.rest();
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(1_000);
    let show = |world: &mut World, level: Level| {
        world.give(Event::Shows {
            page: PAGE.into(),
            level,
        });
        world.run(2_000);
    };
    show(&mut world, Level::Conversation);
    look_for(&mut world, &calls[2]);
    world.run(1_000);
    assert_eq!(place(&world).as_deref(), Some("said: w2"));
    show(&mut world, Level::Activity);
    look_for(&mut world, &calls[2]);
    world.run(1_000);
    assert_eq!(place(&world).as_deref(), Some("call: 2.rs "));
    let lines = world.phone.screen.rows.iter();
    let mut lines = lines.filter_map(|row| match &row.says {
        Says::Stretch(stretch) => Some(stretch.open),
        _ => None,
    });
    assert_eq!(lines.next(), Some(true));
}

/// A chat that is quiet when it's opened shows its last steps in one line. The Fonso goes on in them without a word. The line stays, and
/// what is new stands below it until words come.
#[test]
fn steps_that_were_folded_stay_folded_when_the_fonso_goes_on() {
    use phone_chat::Says;
    use phone_chat::fakes::{Chat, Computer};

    let mut chat = Chat::new("ses", "one");
    chat.person("w1");
    let call = |chat: &mut Chat, nth: u32| {
        chat.call(&format!("{nth}.rs"));
        chat.store_step();
        chat.end_call();
    };
    for nth in 0..4 {
        call(&mut chat, nth);
    }
    chat.rest();
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(2_000);
    world.give(Event::Shows {
        page: PAGE.into(),
        level: alfonso_chat::chat_levels::Level::Activity,
    });
    world.run(1_000);
    let rows = |world: &World| {
        let (mut shut, mut calls) = (Vec::new(), Vec::new());
        for row in &world.phone.screen.rows {
            match &row.says {
                Says::Stretch(stretch) => shut.push((row.key.clone(), !stretch.open)),
                _ if line(row).starts_with("call: ") => calls.push(line(row)),
                _ => {}
            }
        }
        (shut, calls)
    };
    let (line_shut, none) = rows(&world);
    assert!(matches!(line_shut[..], [(_, true)]) && none.is_empty());

    for nth in 4..6 {
        world.write(|chat| {
            chat.goes_on();
            chat.call(&format!("{nth}.rs"));
        });
        world.run(1_000);
        world.write(|chat| {
            chat.store_step();
            chat.end_call();
        });
        world.run(1_000);
        let (shut, calls) = rows(&world);
        assert_eq!(shut, line_shut, "the line stays as it is");
        assert_eq!(calls.len(), nth - 3, "{calls:?}");
        world.write(|chat| chat.rest());
        world.run(5_000);
        assert_eq!(
            rows(&world),
            (shut, calls),
            "nothing folds after a turn without a word"
        );
    }

    world.write(|chat| {
        chat.goes_on();
        chat.words("Done.");
        chat.rest();
    });
    world.run(3_000);
    assert_eq!(
        rows(&world),
        (line_shut, Vec::new()),
        "now the line has all of it"
    );
}
