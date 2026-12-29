//! The part of an answer at which the person has stopped the Fonso, by the recorded answers for two devices.

use phone_chat::{AllOf, Change, Event, Order, Row, Says};
use serde_json::{Value, json};

use crate::desk::Desk;
use crate::phone::{line, settled, text};

const CUT: &str = "The second part is";
/// The last word comes when the next one begins, so it can be missing while the Fonso writes.
const BEGINS: &str = "The second part";
const SAYS: &str = "Stopped. The model didn’t get this part of the reply.";

fn recorded(member: &str) -> Value {
    let all = include_str!("../../fixtures/chat-list-stopped-v2/stopped.json");
    serde_json::from_str::<Value>(all).unwrap()[member][0].take()
}

/// The same for words that the Fonso says to its person. They come in a call and not as the model's own text, and that's how a Fonso mostly
/// talks.
fn spoken(member: &str) -> Value {
    let all = include_str!("../../fixtures/chat-list-stopped-v2/say.json");
    serde_json::from_str::<Value>(all).unwrap()[member][0].take()
}

/// A device that opens the chat with this answer, and the number of its watch.
fn opened(answer: &Value) -> (Desk, phone_chat::Number) {
    let mut desk = Desk::before_the_opening("broca", "one");
    let (number, _) = desk.take("session.chat_watch");
    desk.notice(number, &json!({ "result": answer }));
    desk.wait(5_000);
    (desk, number)
}

fn hears(desk: &mut Desk, number: phone_chat::Number, member: &str) {
    hears_this(desk, number, &recorded(member));
}

fn hears_this(desk: &mut Desk, number: phone_chat::Number, answer: &Value) {
    desk.notice(number, answer);
    desk.wait(5_000);
    let (from_the_top, current) = desk.chats.rows_from_the_top().expect("a page");
    assert!(current);
    assert_eq!(settled(&desk.chats.rows()), settled(&from_the_top));
}

fn cut(rows: &[Row]) -> Option<&Row> {
    begins(rows, BEGINS)
}

fn begins<'a>(rows: &'a [Row], words: &str) -> Option<&'a Row> {
    rows.iter().find(|row| text(row).contains(words))
}

/// The row with the stopped words, and the line below it.
///
/// **Only that line.** The recorded run says that it was stopped, too, and that would be the same once more.
fn check_the_stop(desk: &Desk, words: &str) {
    let rows = desk.chats.rows();
    let stopped: Vec<usize> = (0..rows.len()).filter(|at| rows[*at].is_stopped).collect();
    let [at] = stopped[..] else {
        panic!("{:#?}", rows.iter().map(line).collect::<Vec<_>>());
    };
    assert!(matches!(rows[at].says, Says::Words(_)), "{:?}", rows[at]);
    assert_eq!(text(&rows[at]), words);
    let lines = rows.iter().filter_map(|row| match &row.says {
        Says::Note(note) => Some(note.text.as_str()),
        _ => None,
    });
    assert_eq!(lines.collect::<Vec<_>>(), [SAYS]);
    let below = &rows[at + 1].says;
    assert!(matches!(below, Says::Note(note) if note.text == SAYS));
    // It can be copied, and nothing leads from it to a message that no computer has.
    let whole = desk.chats.whole(&rows[at].key, &AllOf::Reply);
    let whole = whole.and_then(|copy| copy.read()).expect("its words");
    assert_eq!(whole.plain().trim_end(), words);
    assert_eq!(desk.chats.message_of(&rows[at].key), None);
}

fn check_that_it_went(desk: &Desk, began: &str, next: &str) {
    let rows = desk.chats.rows();
    assert_eq!(begins(&rows, began).map(line), None);
    assert!(rows.iter().all(|row| !row.is_stopped));
    let lines: Vec<String> = rows.iter().map(line).collect();
    assert!(lines.iter().all(|line| !line.contains(SAYS)), "{lines:?}");
    assert!(lines.iter().any(|line| line.contains(next)));
}

#[test]
fn stopped_words_say_so_on_both_devices_and_go_with_the_next_message() {
    let (mut first, its) = opened(&recorded("opened"));
    hears(&mut first, its, "written");
    let rows = first.chats.rows();
    let before = cut(&rows)
        .expect("the words that are being written")
        .clone();
    assert!(!before.is_stopped);
    hears(&mut first, its, "stopped");
    check_the_stop(&first, CUT);
    // It's the row that the person has read until now, with the same words in the same blocks.
    let rows = first.chats.rows();
    let after = cut(&rows).unwrap();
    assert_eq!(after.key, before.key);
    assert!(text(after).starts_with(&text(&before)));

    let (mut second, number) = opened(&recorded("secondDeviceOpened"));
    check_the_stop(&second, CUT);
    hears(&mut first, its, "goesOn");
    check_that_it_went(&first, BEGINS, "Do it another way.");
    hears(&mut second, number, "goesOnOnTheSecondDevice");
    check_that_it_went(&second, BEGINS, "Do it another way.");
}

#[test]
fn spoken_words_stay_at_a_stop_as_well() {
    let (mut desk, its) = opened(&spoken("opened"));
    hears_this(&mut desk, its, &spoken("written"));
    let rows = desk.chats.rows();
    let row = begins(&rows, "One, two").expect("the words that are being said");
    hears_this(&mut desk, its, &spoken("stopped"));
    check_the_stop(&desk, "One, two, three, fo");
    assert_eq!(begins(&desk.chats.rows(), "One, two").unwrap().key, row.key);
    hears_this(&mut desk, its, &spoken("goesOn"));
    check_that_it_went(&desk, "One, two", "Thank you.");
}

/// A thought is drawn as the same thing before and after the stop, so a screen that has its words gets only what stands beside them.
#[test]
fn the_stop_of_a_thought_doesnt_bring_its_words_once_more() {
    let mut desk = Desk::before_the_opening("broca", "one");
    let (number, _) = desk.take("session.chat_watch");
    let thought = |member: &str| {
        let mut answer = recorded(member);
        for entry in answer["entries"].as_array_mut().unwrap() {
            if entry["id"] == "m5-cut#k0" {
                entry["kind"] = "thinking".into();
                entry["content"]["text"] = format!("{CUT} ").into();
            }
        }
        answer
    };
    desk.notice(number, &json!({ "result": recorded("opened") }));
    desk.wait(5_000);
    desk.notice(number, &thought("written"));
    desk.wait(5_000);
    let rows = desk.chats.rows();
    let its = cut(&rows).unwrap();
    assert!(matches!(its.says, Says::Thinking { .. }) && !its.is_stopped);
    let mut screen = rows.clone();
    let before = desk.chats.work().letters;

    let now = desk.now;
    let body = crate::desk::bytes(&thought("stopped"));
    desk.chats.handle(Event::Notice { number, body }, now);
    let mut beside = 0;
    while let Some(batch) = desk.chats.batch() {
        let its_own = |change: &&Change| matches!(change, Change::Beside { row } if row.is_stopped);
        beside += batch.changes.iter().filter(its_own).count();
        phone_chat::apply(&mut screen, &batch.changes).unwrap();
    }
    assert_eq!(beside, 1);
    assert!(cut(&screen).unwrap().is_stopped);
    assert_eq!(settled(&screen), settled(&desk.chats.rows()));
    // The first part is an answer now and comes once more, and so does the new line. The thought doesn't.
    let letters = desk.chats.work().letters - before;
    assert!(
        letters <= ("The first part.".len() + SAYS.len()) as u64,
        "{letters}"
    );
}

#[test]
fn stopped_words_are_never_written_into_the_store() {
    let (mut desk, number) = opened(&recorded("opened"));
    hears(&mut desk, number, "written");
    hears(&mut desk, number, "stopped");
    check_the_stop(&desk, CUT);
    let out = desk.chats.handle(Event::Left, desk.now);
    let kept = out.orders.iter().find_map(|order| match order {
        Order::Keep(kept) => kept.bytes.clone(),
        _ => None,
    });
    let kept = String::from_utf8(kept.expect("a copy of the chat")).unwrap();
    assert!(kept.contains("The first part."), "the rest is kept");
    assert!(!kept.contains(CUT), "{kept}");
}
