//! Where the time goes when a kept chat opens. It says nothing about a phone, and no test holds it to a limit:
//!
//! ```text
//! cargo test --release -p phone-chat measure -- --ignored --nocapture
//! ```

use std::time::{Duration, Instant};

use phone_chat::{Aim, Event, Order};

use crate::phone::{PAGE, STUDIO, address, everything};
use crate::world::World;
use phone_chat::fakes::{Chat, Computer};

/// The middle one of many runs.
fn time<T>(mut what: impl FnMut() -> T) -> Duration {
    let mut times: Vec<Duration> = (0..31)
        .map(|_| {
            let began = Instant::now();
            std::hint::black_box(what());
            began.elapsed()
        })
        .collect();
    times.sort();
    times[times.len() / 2]
}

/// A chat of which a thousand messages fit into what is kept, which is half a megabyte: every fourth message is the
/// person's, and every third of the others has a call.
fn chat(count: usize) -> Chat {
    let mut chat = Chat::new("ses", "one");
    let words = "The parser keeps the place where a block began. ";
    for nth in 0..count {
        if nth % 4 == 0 {
            chat.person("Please say why the third case fails.");
            continue;
        }
        chat.words(&words.repeat(1 + nth % 4));
        if nth % 3 == 0 {
            chat.call("src/block.rs");
            chat.end_live_call();
        }
        chat.store_step();
    }
    chat.rest();
    chat
}

#[test]
#[ignore = "it measures"]
fn measure_how_long_a_kept_chat_takes_to_open() {
    for count in [100, 1_000] {
        let mut world = World::new(Computer::with(chat(count)));
        world.phone.is_unchecked = true;
        world.open(Aim::Usual);
        world.run(1_000);
        while world.phone.chats.entries() < count.min(900) {
            world.sees(0, 10, false);
            world.run(1_000);
        }
        world.give(Event::Back);
        let key = world.studio().chat().key.clone();
        let bytes = world.phone.kept[&key].1.clone();
        let now = world.phone.now;
        let mut read = Vec::new();
        let mut first = Vec::new();
        for _ in 0..31 {
            let mut chats =
                phone_chat::Chats::new(phone_chat::Zone::Utc, sentences::Language::English);
            let open = Event::Open {
                page: PAGE.into(),
                at: Some(address(STUDIO, &key)),
                level: everything(),
                aim: Aim::Usual,
            };
            let out = chats.handle(open, now);
            let Some(Order::Load { number, recipe }) = out.orders.into_iter().next() else {
                panic!("nothing to load");
            };
            let began = Instant::now();
            let ready = recipe.read(&bytes).map(Box::new);
            read.push(began.elapsed());
            let began = Instant::now();
            chats.handle(Event::Loaded { number, ready }, now);
            let batch = chats.batch().unwrap();
            first.push((began.elapsed(), batch.changes.len(), chats.work()));
        }
        read.sort();
        first.sort_by_key(|(time, ..)| *time);
        let (batch, rows, work) = first[first.len() / 2];
        eprintln!(
            "{count} messages, {} KB: reading {:?}, the first batch of {rows} rows {batch:?} ({} rows named)",
            bytes.len() / 1024,
            read[read.len() / 2],
            work.named,
        );
    }
}

/// How long the loop is busy with one more word of a reply, however long the chat is.
#[test]
#[ignore = "it measures"]
fn measure_how_long_a_word_takes() {
    for count in [10, 1_000, 3_000] {
        let mut chat = chat(count);
        chat.person("Go on.");
        chat.words("word ");
        let mut world = World::new(Computer::with(chat));
        world.phone.is_unchecked = true;
        world.open(Aim::Usual);
        world.run(1_000);
        for _ in 0..count / 60 + 1 {
            world.sees(0, 10, false);
            world.run(1_000);
        }
        let last = world.phone.screen.rows.len() - 1;
        world.sees(last - 3, last, true);
        world.run(5_000);
        let key = world.studio().chat().key.clone();
        let mut took = Vec::new();
        for _ in 0..101 {
            world.studio().change(&key, |chat| chat.words("word "));
            let notices = std::mem::take(&mut world.studio().notices);
            for (number, sent) in notices {
                let phone_chat::fakes::Sent::Notice(notice) = sent else {
                    panic!("the watch is over");
                };
                let body = crate::desk::bytes(&notice);
                let number = phone_chat::Number(number);
                world.phone.wait(40);
                let now = world.phone.now;
                let began = Instant::now();
                world
                    .phone
                    .chats
                    .handle(Event::Notice { number, body }, now);
                std::hint::black_box(world.phone.chats.batch());
                took.push(began.elapsed());
            }
        }
        took.sort();
        let entries = world.phone.chats.entries();
        eprintln!(
            "{count} messages, {entries} entries held: a word {:?}",
            took[took.len() / 2]
        );
    }
}

/// How long the loop is busy with the whole answer to a step that has printed four megabytes, and with one window of it.
#[test]
#[ignore = "it measures"]
fn measure_how_long_a_large_output_takes() {
    use crate::desk::{Desk, bytes, page_with, whole};
    use phone_chat::TextId;

    let line = format!("{}\n", "0123456789".repeat(4));
    for (what, text) in [
        ("one line", "x".repeat(4 << 20)),
        ("100,000 lines", line.repeat(100_000)),
    ] {
        let page = page_with(&[("bash", "one", serde_json::json!({"command": "make"}), true)]);
        let answer = bytes(&whole(&page, &[&text]));
        let mut took: Vec<Duration> = (0..11)
            .map(|_| {
                let mut desk = Desk::open("ses", "s", &page);
                desk.tap(0);
                let (number, _) = desk.take("session.transcript_page");
                let result = Ok(answer.clone());
                let began = Instant::now();
                desk.chats
                    .handle(Event::Answer { number, result }, desk.now);
                began.elapsed()
            })
            .collect();
        took.sort();
        let mut desk = Desk::open("ses", "s", &page);
        desk.tap(0);
        let (number, _) = desk.take("session.transcript_page");
        desk.answer(number, Ok(&whole(&page, &[&text])));
        let window = time(|| desk.chats.step_lines(TextId::Output, 50_000));
        eprintln!("{what}: the answer {:?}, a window {window:?}", took[5]);
    }
}
