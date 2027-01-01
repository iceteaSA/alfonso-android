//! The creature beside the field thinks from the moment when something was sent until the first sign of an answer.

use chat_outbox::MessageId;
use phone_chat::fakes::{Chat, Computer};
use phone_chat::{Aim, Event};

use crate::phone::STUDIO;
use crate::world::World;

/// A Fonso that has answered and rests, with its chat open.
fn at_rest() -> World {
    let mut chat = Chat::new("ses", "one");
    chat.person("w1");
    chat.words("w2");
    chat.rest();
    chat.gives_back = true;
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.open(Aim::Usual);
    world.run(1_000);
    assert!(!thinks(&world), "nothing was sent");
    world
}

fn thinks(world: &World) -> bool {
    world.phone.screen.facts.thinks
}

/// The person sends something, and the Fonso takes it.
fn asks(world: &mut World) {
    world.send("one", "w3");
    world.phone.fetch();
    assert!(thinks(world), "from the tap on");
    world.run(500);
    assert!(thinks(world), "it waits for its turn, but not for long");
    world.write(Chat::takes_the_next);
    world.run(500);
    assert!(
        thinks(world),
        "the Fonso works, and nothing of that is there to see"
    );
}

#[test]
fn it_ends_with_the_first_row_of_an_answer_whatever_that_is() {
    let words = |chat: &mut Chat| drop(chat.words("w4 "));
    let call = |chat: &mut Chat| drop(chat.call("a.rs"));
    for answer in [words, call] {
        let mut world = at_rest();
        asks(&mut world);
        world.run(20_000);
        assert!(thinks(&world), "a long thought is one, too");
        world.write(answer);
        world.run(1_000);
        assert!(!thinks(&world));
        world.write(|chat| chat.rest());
        world.run(1_000);
        assert!(!thinks(&world), "it doesn't come again");
    }
}

/// What others write to the Fonso stands below the person's message, too.
#[test]
fn what_only_reaches_the_fonso_is_no_answer() {
    let mut world = at_rest();
    asks(&mut world);
    world.write(|chat| chat.arrives("ag_bo", "w4"));
    world.run(1_000);
    assert_eq!(
        world.phone.text().len(),
        5,
        "it has a row: {:?}",
        world.phone.text()
    );
    assert!(thinks(&world));
}

#[test]
fn it_ends_when_nothing_comes() {
    let mut world = at_rest();
    asks(&mut world);
    world.write(Chat::rest);
    world.run(1_000);
    assert!(!thinks(&world), "the run has ended without a word");

    let mut world = at_rest();
    asks(&mut world);
    world.run(110_000);
    assert!(thinks(&world));
    world.run(15_000);
    assert!(
        !thinks(&world),
        "two minutes are over, and nothing has happened"
    );
}

#[test]
fn it_rests_while_the_message_waits_for_long() {
    let mut world = at_rest();
    world.send("one", "w3");
    world.run(2_000);
    assert!(thinks(&world));
    world.run(3_000);
    assert!(!thinks(&world), "it stands in a line");
    world.write(Chat::takes_the_next);
    world.run(1_000);
    assert!(thinks(&world), "the Fonso has it now, and works on it");
    world.write(|chat| chat.words("w4 "));
    world.run(1_000);
    assert!(!thinks(&world));
}

#[test]
fn a_quota_refusal_or_unknown_outcome_ends_the_thinking_cloud() {
    for unknown in [false, true] {
        let mut world = at_rest();
        world.send("one", "w3");
        world.run(500);
        assert!(thinks(&world));
        world.write(|chat| {
            assert!(if unknown {
                chat.loses_sight()
            } else {
                chat.gives_up_because(serde_json::json!({
                    "reason":"error", "runnerCode":"account_limit_exhausted", "retryAfterMs":120000
                }))
            });
        });
        world.run(500);
        assert!(!thinks(&world), "unknown: {unknown}");
    }
}

#[test]
fn it_ends_when_the_message_does_not_come_there() {
    let mut refused = at_rest();
    refused.write(|chat| chat.sends.refuses_next = true);
    refused.send("one", "w3");
    refused.run(1_000);
    assert!(!thinks(&refused), "it was refused");

    let mut given_up = at_rest();
    given_up.send("one", "w3");
    given_up.run(500);
    assert!(thinks(&given_up));
    given_up.write(Chat::gives_up);
    given_up.run(500);
    assert!(!thinks(&given_up), "it stopped at its computer");

    let mut taken_back = at_rest();
    taken_back.phone.deleted.insert(3);
    taken_back.send("one", "w3");
    taken_back.run(500);
    assert!(thinks(&taken_back));
    taken_back.outbox(chat_outbox::Event::Delete(MessageId::new("one")));
    taken_back.run(1_000);
    assert!(!thinks(&taken_back), "the person has taken it back");
}

/// Beside a computer that nobody hears nobody looks busy.
#[test]
fn a_computer_that_falls_silent_lets_it_rest() {
    let mut world = at_rest();
    asks(&mut world);
    world.disconnect(STUDIO);
    world.give(Event::Answers {
        computer: STUDIO,
        answers: false,
    });
    world.run(1_000);
    assert!(!thinks(&world));
    world.connect(STUDIO);
    world.run(2_000);
    assert!(thinks(&world), "it still works on it");
    world.disconnect(STUDIO);
    world.run(200_000);
    world.connect(STUDIO);
    world.run(2_000);
    assert!(!thinks(&world), "the time goes on meanwhile");
}

/// A message that goes into a turn that is running has no answer of its own that could begin.
#[test]
fn what_is_sent_while_the_fonso_works_begins_nothing() {
    let mut world = at_rest();
    world.write(|chat| chat.person("w3"));
    world.write(|chat| chat.words("w4 "));
    world.run(1_000);
    world.send("one", "w5");
    world.run(500);
    assert!(!thinks(&world));
    world.write(Chat::takes_the_next);
    world.run(1_000);
    assert!(!thinks(&world));
}
