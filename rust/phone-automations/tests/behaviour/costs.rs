//! What a finished run and a letter in the search cost. A count says the same on every computer; a time doesn't.

use std::{hint::black_box, time::Instant};

use crate::support::*;

const MANY: usize = 300;

/// 300 automations as a person with 32 Fonsos has them: reminders, watches, what comes with a persona, and some alone.
fn many() -> Vec<Value> {
    let one = |index: usize| {
        let id = format!("flow-{index:03}_0123456789abcdef");
        let fonso = format!("agent_{:016x}", index % 32);
        let purpose = "It looks from time to time whether something has changed that the Fonso has to know, and says so.";
        let row = match index % 10 {
            0 => tidy(&id, &fonso),
            1..=4 => reminder(
                &id,
                &format!("2027-0{}-{:02}T07:30:00Z", 1 + index % 9, 1 + index % 28),
                &format!(
                    "Call number {index} about the lighthouse, and ask for the tide table of next week"
                ),
            ),
            5..=8 => with(
                flow(&id),
                json!({
                    "template": "pr-watch",
                    "params": {"repo": format!("harbor/tides-{index}"), "note": "Say who has to look at it next"},
                }),
            ),
            _ => with(flow(&id), json!({"title": format!("Alone {index}")})),
        };
        let last_run = json!({"at_ms": NOW - index as i64, "outcome": "succeeded"});
        with(
            row,
            json!({"owner": fonso, "purpose": purpose, "last_run": last_run}),
        )
    };
    (0..MANY).map(one).collect()
}

fn templates() -> Value {
    let one = |name: &str, title: &str| json!({"name": name, "title": title, "purpose": "What a copy of it does.", "icon": "bell", "version": 1, "copies": 9});
    json!({"templates": [one("remind-at", "Reminders"), one("pr-watch", "Pull requests"), one("board-tidy", "Tidy")]})
}

fn read(rows: &[Value]) -> Phone {
    let mut phone = Phone::new(1);
    phone.answers(0, "flow.templates", "{}", &templates());
    let name = |index: usize| {
        fonso(
            &format!("agent_{index:016x}"),
            &format!("Fonso {index}"),
            0,
            InWorkspace::None,
        )
    };
    phone.all.set_fonsos((0..32).map(name).collect());
    phone.is_told(0, &snapshot("d0", rows));
    phone
}

/// The bytes of the texts in a value, and 8 for everything else that goes to the screen with it. What Kotlin gets
/// is about as long.
fn size(line: &Line) -> usize {
    let Shows::Automation(card, _) = &line.shows else {
        panic!("a card");
    };
    let part = |part: &NamePart| match part {
        NamePart::Text(text) => text.as_str().len(),
        NamePart::At { .. } => 8,
    };
    let texts = card.key.computer.as_str().len()
        + card.key.id.len()
        + card.name.parts.iter().map(part).sum::<usize>()
        + card.icon.as_ref().map_or(0, |icon| icon.len())
        + card.does.as_ref().map_or(0, |does| does.as_str().len())
        + card
            .words
            .iter()
            .map(|words| words.as_str().len())
            .sum::<usize>()
        + match &card.reaches {
            Reaches::Fonso(id) => id.as_str().len(),
            _ => 0,
        };
    // The state, the version, the last run with its moment, the update, the hold, what is offered and the tap.
    texts + 8 * 8
}

/// Runs of one automation after the other. 1,100 of them end in an hour.
#[test]
fn a_finished_run_makes_one_card_and_sends_one_line() {
    let mut rows = many();
    let mut phone = read(&rows);
    phone.looks(kind("pr-watch"));
    let mut screen = Screen::default();
    assert_eq!(screen.draws(phone.takes_page().unwrap()), 120);
    let arranged = phone.all.work().arranged;
    let made = phone.all.work().cards;
    assert_eq!(made, MANY as u64);
    let mut sent = 0;
    for run in 0..20 {
        let index = 5 + run * 10;
        rows[index]["last_run"]["at_ms"] = (NOW + run as i64).into();
        let digest = |number: usize| format!("d{number}");
        phone.is_told(
            0,
            &changes(&digest(run), &digest(run + 1), &rows[index..=index], &[]),
        );
        let news = phone.takes_page().unwrap();
        let ListChange::Changes(steps) = &news.lines else {
            panic!("only what has changed");
        };
        let [Change::Replace(line)] = &steps[..] else {
            panic!("{steps:?}");
        };
        sent += size(line);
        screen.draws(news);
        assert_eq!(phone.all.work().cards, made + run as u64 + 1);
        assert_eq!(
            phone.all.work().arranged,
            arranged,
            "a run that ended well moves nothing"
        );
    }
    println!("{} bytes go out for one finished run", sent / 20);
    assert!(sent / 20 < 700, "{sent}");
    // On the first page nothing of it is shown, so nothing is sent.
    phone.looks(home());
    phone.takes_page();
    rows[1]["last_run"]["at_ms"] = NOW.into();
    phone.is_told(0, &changes("d20", "d21", &rows[1..2], &[]));
    assert_eq!(phone.takes_page(), None);
    assert_eq!(phone.takes_page(), None);
}

/// An older computer sends the whole list for each run.
#[test]
fn a_whole_list_makes_only_the_cards_that_are_new() {
    let mut rows = many();
    let mut phone = read(&rows);
    phone.takes_page();
    let made = phone.all.work();
    phone.is_told(0, &snapshot("d1", &rows));
    assert_eq!(phone.takes_page(), None);
    assert_eq!(phone.all.work(), made);
    // One that stands alone, because a copy is called by its template.
    rows[9]["title"] = "Another title".into();
    phone.is_told(0, &snapshot("d2", &rows));
    phone.takes_page();
    assert_eq!(phone.all.work().cards, made.cards + 1);
    assert_eq!(phone.all.work().arranged, made.arranged + 1);
}

/// The texts are folded for the first letter. With each further one only what was typed is.
#[test]
fn a_letter_in_the_search_folds_no_text_again() {
    for more in 1..=7 {
        let rows: Vec<Value> = (0..more)
            .flat_map(|round| {
                many().into_iter().map(move |mut row| {
                    let id = format!("{}-{round}", row["flow_id"].as_str().expect("an id"));
                    row["flow_id"] = id.into();
                    row
                })
            })
            .collect();
        let mut phone = read(&rows);
        phone.takes_page();
        phone.looks(search("n", Filter::default()));
        phone.takes_page();
        for typed in ["nu", "num", "numb", "number 21"] {
            let before = phone.all.work();
            phone.looks(search(typed, Filter::default()));
            phone.takes_page();
            let after = phone.all.work();
            assert_eq!(after.folded, before.folded + 1, "{} rows", rows.len());
            assert_eq!(
                (after.cards, after.arranged),
                (before.cards, before.arranged)
            );
        }
    }
}

/// Not a test: it prints times for whoever wants to know them.
/// `cargo test --release -p phone-automations -- --ignored --nocapture times`
#[test]
#[ignore = "it measures and proves nothing"]
fn times() {
    let mut rows = many();
    let first = snapshot("d0", &rows);
    println!("{MANY} rows, {} bytes", first.len());
    let best = |what: &str, run: &mut dyn FnMut() -> std::time::Duration| {
        let mut times: Vec<_> = (0..50).map(|_| run()).collect();
        times.sort();
        println!("{what}: {:?}, half of the time {:?}", times[0], times[25]);
    };
    best("from the bytes to the first page", &mut || {
        let mut phone = Phone::new(1);
        phone.answers(0, "flow.templates", "{}", &templates());
        phone.takes_page();
        let watch = phone.watch(0);
        let start = Instant::now();
        assert_eq!(phone.all.told(watch, &first, phone.now), None);
        black_box(phone.takes_page());
        start.elapsed()
    });
    let mut phone = read(&rows);
    phone.takes_page();
    for (words, text) in [
        ("a letter that finds all", "t"),
        ("words that find a few", "number 21"),
    ] {
        best(words, &mut || {
            phone.all.look(home());
            phone.takes_page();
            let start = Instant::now();
            phone.all.look(search(text, Filter::default()));
            black_box(phone.takes_page());
            start.elapsed()
        });
    }
    phone.all.look(kind("remind-at"));
    phone.takes_page();
    let mut number = 0;
    best("one finished run", &mut || {
        rows[1]["last_run"]["at_ms"] = (NOW + number).into();
        let frame = changes(
            &format!("d{number}"),
            &format!("d{}", number + 1),
            &rows[1..2],
            &[],
        );
        number += 1;
        let watch = phone.watch(0);
        let start = Instant::now();
        assert_eq!(phone.all.told(watch, &frame, phone.now), None);
        black_box(phone.takes_page());
        start.elapsed()
    });
}
