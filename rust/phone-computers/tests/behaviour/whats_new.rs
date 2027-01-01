//! The row of a part that is opened: who is asked what its new versions bring, and what stands there.

use phone_computers::{At, Came, Event, Link, NewPart, Offered, Opened};
use phone_words::plain;
use sentences::text;

use crate::phone::{MINUTE, Phone, answer, key, notes, off, on, on_with, part, row};

/// `old` has the oldest version of `aft`, `new` a newer one, and `done` the newest.
fn phone() -> Phone {
    let mut phone = Phone::new(vec![on("new"), on("old"), on("done")]);
    phone.opens(At::Updates);
    phone.answers("new", &has("2.0.0", Some("3.0.0")));
    phone.answers("old", &has("1.0.0", Some("3.0.0")));
    phone.answers("done", &has("3.0.0", None));
    phone
}

fn has(version: &str, to: Option<&str>) -> Vec<u8> {
    let row = to.map(|to| row("aft", version, to));
    answer(&[part("aft", version)], row.as_slice())
}

fn unfolds(phone: &mut Phone, part: &str, is_open: bool) {
    phone.hears(Event::Unfolds { part, is_open });
}

fn the_row(phone: &Phone) -> NewPart {
    let page = phone
        .page()
        .updates
        .expect("some computer has told of itself");
    let row = page.new.into_iter().find(|row| row.part == "aft");
    row.expect("it has an update")
}

fn words(opened: &Opened) -> Vec<String> {
    let notes = opened.notes.iter();
    let notes = notes.map(|one| {
        let words = plain(one.words.blocks.iter().map(|block| &block.block));
        format!("{}: {words}", one.version)
    });
    notes.collect()
}

const THREE: &str = "- Faster\n- Better";

#[test]
fn the_computer_with_the_oldest_version_is_asked_once() {
    let mut phone = phone();
    assert!(the_row(&phone).opens);
    assert!(phone.asks_what_is_new().is_empty(), "nobody has opened it");
    unfolds(&mut phone, "aft", true);
    assert_eq!(phone.asks_what_is_new(), [("old", "aft")]);
    assert!(
        the_row(&phone)
            .opened
            .is_some_and(|opened| opened.is_awaited)
    );
    phone.answers(
        "old",
        &notes("aft", "3.0.0", &[("2.0.0", "Two"), ("3.0.0", THREE)]),
    );
    let opened = the_row(&phone).opened.expect("it's open");
    assert!(!opened.is_awaited);
    assert_eq!(words(&opened), ["3.0.0: • Faster\n• Better", "2.0.0: Two"]);
    let others = opened.others.as_ref().map(text);
    assert_eq!(
        others.as_deref(),
        Some("done has 3.0.0, new 2.0.0, old 1.0.0.")
    );
    // They stay while the page is open, also below another page.
    unfolds(&mut phone, "aft", false);
    assert_eq!(the_row(&phone).opened, None);
    phone.hears(Event::Leaves(At::Updates));
    phone.hears(Event::Comes(At::Updates));
    unfolds(&mut phone, "aft", true);
    assert!(phone.asks_what_is_new().is_empty());
    assert_eq!(the_row(&phone).opened, Some(opened));
    // And go with it.
    phone.hears(Event::Comes(At::List));
    phone.hears(Event::Comes(At::Updates));
    assert_eq!(the_row(&phone).opened, None);
}

#[test]
fn whoever_refuses_is_followed_by_the_next_one_until_nobody_is_left() {
    let mut phone = phone();
    unfolds(&mut phone, "aft", true);
    phone.ends("old", Came::Refused("something"));
    assert_eq!(phone.asks_what_is_new(), [("new", "aft")]);
    phone.ends("new", Came::Answer(b"nonsense"));
    assert!(phone.out.is_empty());
    let row = the_row(&phone);
    assert!(!row.opens && row.opened.is_none());
    // After a pull it can be tried once more, and it isn't open by itself then.
    phone.hears(Event::Pulled);
    let row = the_row(&phone);
    assert!(row.opens && row.opened.is_none());
}

#[test]
fn one_that_doesnt_offer_it_or_is_off_isnt_asked() {
    let mut phone = phone();
    let mut old = on("old");
    old.link = Some(Link {
        session: 1,
        read: Offered::Yes,
        notes: Offered::SwitchedOff,
    });
    phone.hears(Event::Computers(vec![on("new"), old, on("done")]));
    unfolds(&mut phone, "aft", true);
    assert_eq!(phone.asks_what_is_new(), [("new", "aft")]);
    phone.hears(Event::Computers(vec![off("new"), off("old"), on("done")]));
    phone.ends("new", Came::Nothing);
    assert!(!the_row(&phone).opens);
}

#[test]
fn a_computer_without_this_update_is_followed_by_the_next_one() {
    let mut phone = phone();
    unfolds(&mut phone, "aft", true);
    phone.ends("old", Came::Refused("no_update"));
    assert_eq!(phone.asks_what_is_new(), [("new", "aft")]);
    assert!(phone.asks().is_empty(), "the next minute is soon enough");
}

/// The notes of a version stand only beside that version, whatever comes when.
#[test]
fn notes_of_another_version_never_stand_there() {
    let mut phone = phone();
    unfolds(&mut phone, "aft", true);
    phone.answers("old", &notes("aft", "4.0.0", &[("4.0.0", "Four")]));
    let opened = the_row(&phone).opened.expect("it's open");
    assert!(opened.notes.is_empty() && opened.is_awaited);
    assert_eq!(phone.asks_what_is_new(), [("new", "aft")]);
    // It has found another update meanwhile. When it says so, what it has written about that counts.
    assert!(phone.asks().is_empty());
    phone.waits(MINUTE);
    phone.answers("old", &has("1.0.0", Some("4.0.0")));
    let opened = the_row(&phone).opened.expect("it's open");
    assert_eq!(words(&opened), ["4.0.0: Four"]);
}

#[test]
fn a_newer_version_has_its_own_notes() {
    let mut phone = phone();
    unfolds(&mut phone, "aft", true);
    phone.answers("old", &notes("aft", "3.0.0", &[("3.0.0", THREE)]));
    phone.waits(MINUTE);
    phone.answers("new", &has("2.0.0", Some("4.0.0")));
    let opened = the_row(&phone).opened.expect("it stays open");
    assert!(opened.is_awaited && opened.notes.is_empty());
    assert_eq!(phone.asks_what_is_new(), [("new", "aft")]);
}

#[test]
fn the_notes_of_another_part_arent_taken() {
    let mut phone = phone();
    unfolds(&mut phone, "aft", true);
    phone.answers("old", &notes("other", "3.0.0", &[("3.0.0", "Wrong")]));
    assert!(
        the_row(&phone)
            .opened
            .is_some_and(|opened| opened.notes.is_empty())
    );
    assert_eq!(phone.asks_what_is_new(), [("new", "aft")]);
}

#[test]
fn one_question_at_a_time_also_here() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::Updates);
    let body = answer(
        &[],
        &[row("aft", "1.0.0", "3.0.0"), row("x", "1.0.0", "3.0.0")],
    );
    phone.answers("a", &body);
    unfolds(&mut phone, "aft", true);
    unfolds(&mut phone, "x", true);
    assert_eq!(phone.out.len(), 1);
    phone.waits(MINUTE);
    assert_eq!(phone.out.len(), 1);
    phone.answers("a", &notes("aft", "3.0.0", &[("3.0.0", THREE)]));
    assert_eq!(
        phone.asks_what_is_new(),
        [("a", "x")],
        "somebody waits for that"
    );
    phone.answers("a", &notes("x", "3.0.0", &[]));
    assert_eq!(phone.asks(), ["a"]);
    // Without notes the row says nothing more.
    let page = phone.page().updates.expect("it has told of itself");
    let open: Vec<_> = page.new.iter().filter(|row| row.opened.is_some()).collect();
    assert_eq!(open.len(), 1, "one at a time");
    assert_eq!(open[0].opened, Some(Opened::default()));
}

#[test]
fn a_part_that_comes_with_another_one_says_so_and_doesnt_open() {
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::Updates);
    let mut with = row("aft", "1.0.0", "3.0.0");
    with["changelog_in"] = "core".into();
    phone.answers("a", &answer(&[], &[with]));
    let row = the_row(&phone);
    assert_eq!(
        row.comes_with.as_ref().map(text).as_deref(),
        Some("Released with CortexKit.")
    );
    assert!(!row.opens);
    unfolds(&mut phone, "aft", true);
    assert!(phone.out.is_empty());
}

#[test]
fn the_notes_of_the_recorded_report() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "../../fixtures/ck-changelogs/ck-changelogs.json"
    ))
    .unwrap();
    let rows = report["updates"].as_array().unwrap();
    let mut phone = Phone::new(vec![on("a")]);
    phone.opens(At::Updates);
    phone.answers("a", &answer(&[], rows));
    unfolds(&mut phone, "core", true);
    let mut its = rows.iter().find(|row| row["id"] == "core").unwrap().clone();
    its["part"] = its["id"].clone();
    phone.answers(
        "a",
        serde_json::json!({ "notes": its }).to_string().as_bytes(),
    );
    let page = phone.page().updates.unwrap();
    let opened = page.new.iter().find_map(|row| row.opened.as_ref()).unwrap();
    let all = words(opened).join("\n");
    assert!(
        all.starts_with("2.0.0: What's new\n\n• Read release notes for each version"),
        "{all}"
    );
    assert!(
        all.contains("See the update guide.") && all.contains("1.5.0: Changed"),
        "{all}"
    );
    let links = opened.notes.iter().flat_map(|one| one.words.targets());
    assert_eq!(links.count(), 0);
}

#[test]
fn an_old_session_says_nothing_about_this_one() {
    let mut phone = phone();
    unfolds(&mut phone, "aft", true);
    let computers = vec![on("new"), on_with("old", 2, Offered::Yes), on("done")];
    phone.hears(Event::Computers(computers));
    // The end of the first question comes behind the news of the next connection.
    assert_eq!(phone.out.len(), 1);
    phone.ends("old", Came::Nothing);
    assert_eq!(phone.asks_what_is_new(), [("old", "aft")]);
    assert_eq!(key("old").as_str(), "old");
}
