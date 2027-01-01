//! The person takes back a message that waits, from the tap to the end of its row.

use chat_outbox::{Answer, Command, MessageId, Offers, TakingBack};
use phone_chat::fakes::{Chat, Computer, ToAWish};
use phone_chat::{Aim, Event, Person, Says};

use crate::phone::{PAGE, STUDIO};
use crate::world::World;

/// A chat that gives messages back, and one of this phone that waits in it.
fn waits_there() -> World {
    let mut chat = Chat::new("ses", "one");
    chat.gives_back = true;
    chat.person("w1");
    chat.words("w2");
    chat.rest();
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.open(Aim::Usual);
    world.run(1_000);
    world.send("one", "w3");
    world.run(1_000);
    assert_eq!(rows(&world), ["own: w3 (taken)"]);
    let offers = offers(&world);
    assert!(offers.edit && offers.delete);
    world
}

/// The rows below what the Fonso has, without the one that says that it works.
fn rows(world: &World) -> Vec<String> {
    let rows = world.phone.text().into_iter().skip(2);
    rows.filter(|row| row != "now ").collect()
}

fn offers(world: &World) -> Offers {
    match &world.phone.screen.rows[2].says {
        Says::Own(own) => {
            let has = |command| own.standing.buttons.iter().any(|(it, _)| *it == command);
            Offers {
                try_now: has(Command::TryNow),
                send_again: has(Command::SendAgain),
                edit: has(Command::Edit),
                delete: has(Command::Delete),
                agree: has(Command::Agree),
            }
        }
        other => panic!("{other:?}"),
    }
}

fn wants(world: &mut World, what: TakingBack) {
    let id = MessageId::new("one");
    world.outbox(match what {
        TakingBack::Edit => chat_outbox::Event::Edit(id),
        TakingBack::Delete => chat_outbox::Event::Delete(id),
    });
    world.phone.fetch();
}

fn replies(world: &mut World) -> Vec<(Command, Answer)> {
    let replies = std::mem::take(&mut world.phone.sender.replies).into_iter();
    let replies = replies.map(|(_, command, answer)| (command, answer));
    replies
        .filter(|(command, _)| *command != Command::Send)
        .collect()
}

fn done() -> Answer {
    Answer::Done(MessageId::new("one"))
}

/// Ends the app, and begins again with what was kept.
fn a_new_app(world: &mut World) {
    let kept = std::mem::take(&mut world.phone.kept);
    let disk = std::mem::take(&mut world.phone.sender.disk);
    let field = std::mem::take(&mut world.phone.sender.field);
    let now = world.phone.now;
    world.disconnect(STUDIO);
    world.phone = crate::phone::Phone::new();
    world.phone.now = now;
    world.phone.kept = kept;
    world.phone.sender = crate::sender::Sender::new(disk, now.steady, now.real);
    world.phone.sender.field = field;
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.tell_own();
}

#[test]
fn an_edited_message_keeps_its_row_until_the_page_puts_its_words_into_the_field() {
    let mut world = waits_there();
    wants(&mut world, TakingBack::Edit);
    assert_eq!(rows(&world), ["own: w3 (being taken back)"]);
    assert_eq!(offers(&world), Offers::default());
    let since = world.phone.screen.batches.len();
    world.run(1_000);
    // By now the entry is withdrawn, and the shared rules have let go of the message.
    assert_eq!(rows(&world), ["own: w3 (not sent)"]);
    assert_eq!(replies(&mut world), [(Command::Edit, done())]);
    assert!(world.studio().chat().sends.waiting.is_empty());
    // For the screen it's one row all the time.
    let batches = world.phone.screen.batches[since..].iter();
    let changes = batches.flat_map(|batch| &batch.changes);
    let gone = changes.filter(|change| matches!(change, phone_chat::Change::Remove { .. }));
    assert_eq!(gone.count(), 0);

    world.phone.deleted.insert(3);
    wants(&mut world, TakingBack::Edit);
    assert_eq!(rows(&world), [] as [String; 0]);
    assert_eq!(world.phone.sender.field, ["w3"]);
}

#[test]
fn the_list_can_say_it_when_the_answer_doesnt() {
    let mut world = waits_there();
    let to_wishes = &mut world.studio().chat().sends.to_wishes;
    to_wishes.push_back(ToAWish::GoneUnsaid);
    wants(&mut world, TakingBack::Edit);
    world.run(1_000);
    assert_eq!(rows(&world), ["own: w3 (not sent)"]);
    assert_eq!(replies(&mut world), [(Command::Edit, done())]);
}

/// The words are only on this phone then, so the row must not go with the entry.
#[test]
fn one_that_nobody_knew_of_was_taken_back_after_all_and_its_row_stays() {
    let mut world = waits_there();
    // The phone hasn't heard of it yet when the person taps.
    world.write(Chat::loses_sight);
    wants(&mut world, TakingBack::Edit);
    world.run(1_000);
    assert_eq!(rows(&world), ["own: w3 (not sent)"]);
    assert!(offers(&world).edit);
    // The harness begins a new list, which has never had the message.
    world.studio().restart(true);
    world.send_notices(STUDIO);
    world.run(5_000);
    assert_eq!(rows(&world), ["own: w3 (not sent)"]);
    world.phone.deleted.insert(3);
    wants(&mut world, TakingBack::Edit);
    assert_eq!(world.phone.sender.field, ["w3"]);
}

#[test]
fn one_that_was_taken_back_stands_there_after_a_new_start_too() {
    let mut world = waits_there();
    // Long enough for a copy of the chat, in which the message waits.
    world.run(35_000);
    assert_eq!(world.phone.kept.len(), 1);
    wants(&mut world, TakingBack::Edit);
    // The app is gone before the answer comes.
    a_new_app(&mut world);
    world.connect(STUDIO);
    world.run(5_000);
    let message = world.phone.sender.messages(PAGE).remove(0).message;
    assert_eq!(message.taking_back, None);
    // Nobody had the page open.
    a_new_app(&mut world);
    world.open(Aim::Usual);
    world.phone.fetch();
    assert_eq!(rows(&world), ["own: w3 (not sent)"]);
    world.connect(STUDIO);
    world.run(5_000);
    assert_eq!(rows(&world), ["own: w3 (not sent)"]);
    world.phone.deleted.insert(3);
    wants(&mut world, TakingBack::Edit);
    world.run(5_000);
    assert_eq!(rows(&world), [] as [String; 0]);
    assert_eq!(world.phone.sender.field, ["w3"]);
}

#[test]
fn a_deleted_message_goes_when_it_is_surely_gone_and_doesnt_come_back() {
    let mut world = waits_there();
    world.phone.deleted.insert(3);
    // The watch is slower than the answer: its notice gets lost, and only a later one tells of it.
    world.loses_notices = 1;
    wants(&mut world, TakingBack::Delete);
    assert_eq!(rows(&world), ["own: w3 (being taken back)"]);
    world.run(1_000);
    assert_eq!(rows(&world), [] as [String; 0]);
    assert_eq!(replies(&mut world), [(Command::Delete, done())]);
    world.run(60_000);
    assert_eq!(rows(&world), [] as [String; 0]);
}

#[test]
fn what_the_fonso_has_by_then_is_in_the_chat_and_not_in_the_field() {
    let mut world = waits_there();
    let key = world.studio().chat().key.clone();
    // Nobody has told the phone yet.
    world
        .link(STUDIO)
        .computer
        .change(&key, Chat::takes_the_next);
    wants(&mut world, TakingBack::Edit);
    world.run(1_000);
    assert_eq!(rows(&world), ["person: w3"]);
    assert_eq!(replies(&mut world), [(Command::Edit, Answer::HasArrived)]);
    assert!(world.phone.sender.field.is_empty());
}

#[test]
fn after_unsupported_it_is_offered_when_the_watch_says_it_once_more() {
    let mut world = waits_there();
    let to_wishes = &mut world.studio().chat().sends.to_wishes;
    to_wishes.push_back(ToAWish::Stays("unsupported"));
    wants(&mut world, TakingBack::Edit);
    world.run(1_000);
    assert_eq!(rows(&world), ["own: w3 (taken)"]);
    assert_eq!(offers(&world), Offers::default());
    // Another entry of the chat's own state isn't about that.
    world.write(|chat| chat.words("w4 "));
    world.write(Chat::rest);
    world.run(2_000);
    let own = |world: &World| world.phone.sender.messages(PAGE).remove(0).message.offers;
    assert_eq!(own(&world), Offers::default());
    world.write(|chat| chat.gives_back = false);
    world.run(1_000);
    world.write(|chat| chat.gives_back = true);
    world.run(1_000);
    assert!(own(&world).edit);
}

/// The message of another device that waits below everything.
fn of_the_tablet(world: &World) -> Option<Person> {
    let mut rows = world.phone.screen.rows.iter();
    rows.find_map(|row| match &row.says {
        Says::Person(person) if person.text == "w3" => Some(person.clone()),
        _ => None,
    })
}

fn deletes(world: &mut World) {
    let key = world.phone.screen.rows.last().expect("a row").key.clone();
    world.give(Event::TakesBack {
        page: PAGE.into(),
        key,
    });
    world.phone.fetch();
}

/// The same chat, with a message that a tablet has sent.
fn a_tablet_has_sent() -> World {
    let mut world = waits_there();
    world.write(|chat| {
        chat.sends.waiting.clear();
        let send = serde_json::json!({"clientMessageId": "tablet", "text": "w3"});
        chat.takes(&send);
    });
    world.phone.deleted.insert(3);
    world.run(1_000);
    world.phone.deleted.clear();
    assert!(of_the_tablet(&world).expect("it's there").offers_delete);
    world
}

#[test]
fn a_waiting_message_of_another_device_stays_until_it_is_gone() {
    let mut world = a_tablet_has_sent();
    let to_wishes = &mut world.studio().chat().sends.to_wishes;
    to_wishes.push_back(ToAWish::Stays("unknown"));
    deletes(&mut world);
    let person = of_the_tablet(&world).expect("it's still there");
    assert!(person.is_taken_back && !person.offers_delete);
    world.run(4_000);
    assert!(of_the_tablet(&world).expect("nobody knows").is_taken_back);
    world.phone.deleted.insert(3);
    world.run(2_000);
    assert_eq!(of_the_tablet(&world), None);
    let calls = world.asked.iter();
    let calls = calls.filter(|(asked, _)| asked == "session.chat_take_back");
    assert_eq!(calls.count(), 2);
    assert!(world.studio().chat().sends.waiting.is_empty());
}

#[test]
fn a_message_of_another_device_that_stays_says_why() {
    use phone_chat::Stays;
    for (why, stays) in [
        ("unavailable", Stays::StillWaits),
        ("unsupported", Stays::CannotBe),
    ] {
        let mut world = a_tablet_has_sent();
        let to_wishes = &mut world.studio().chat().sends.to_wishes;
        to_wishes.push_back(ToAWish::Stays(why));
        deletes(&mut world);
        world.run(1_000);
        let person = of_the_tablet(&world).expect("it stays");
        assert_eq!((person.stays, person.is_taken_back), (Some(stays), false));
        assert_eq!(person.offers_delete, stays == Stays::StillWaits);
        // It says that no longer when the Fonso has it.
        world.write(Chat::takes_the_next);
        world.run(1_000);
        let person = of_the_tablet(&world).expect("it has arrived");
        assert_eq!(person.stays, None);
    }
}

#[test]
fn without_its_computer_nothing_is_offered_and_a_wish_waits() {
    let mut world = a_tablet_has_sent();
    deletes(&mut world);
    world.disconnect(STUDIO);
    world.run(1_000);
    let person = of_the_tablet(&world).expect("nobody knows");
    assert!(person.is_taken_back && !person.offers_delete);
    world.phone.deleted.insert(3);
    world.connect(STUDIO);
    world.run(3_000);
    assert_eq!(of_the_tablet(&world), None);
}

#[test]
fn it_is_not_offered_in_a_chat_that_doesnt_give_back() {
    let mut world = a_tablet_has_sent();
    world.write(|chat| chat.gives_back = false);
    world.run(1_000);
    assert!(!of_the_tablet(&world).expect("it's there").offers_delete);
    // Whoever taps all the same changes nothing.
    deletes(&mut world);
    world.run(1_000);
    let person = of_the_tablet(&world).expect("it's there");
    assert_eq!((person.is_taken_back, person.stays), (false, None));
}
