//! What Connected Devices answers a phone, as its own tests have recorded it.

use std::collections::BTreeMap;

use phone_computers::{At, Came, Event, Opened, Page, What};
use phone_words::plain;
use sentences::text;
use serde_json::Value;

use crate::phone::{MINUTE, Phone, on};

/// The cases by their names.
fn recorded() -> BTreeMap<String, Value> {
    let all = include_str!("../../fixtures/computer-read-v1-pretag/cases.json");
    let all: Value = serde_json::from_str(all).expect("it's JSON");
    let cases = all["cases"].as_array().expect("there are cases").iter();
    cases
        .map(|one| (one["name"].as_str().unwrap().to_owned(), one.clone()))
        .collect()
}

fn reply(case: &str) -> Vec<u8> {
    let reply = recorded()[case]["reply"].clone();
    assert!(reply.is_object(), "{case} has no reply");
    reply.to_string().into_bytes()
}

fn code(case: &str) -> String {
    let code = recorded()[case]["error"]["code"].clone();
    code.as_str().expect("it's refused").to_owned()
}

/// The page with the updates is in front, and the only computer has answered this.
fn after(body: &[u8]) -> Phone {
    let mut phone = Phone::new(vec![on("oak")]);
    phone.opens(At::Updates);
    phone.answers("oak", body);
    assert!(phone.notes.is_empty(), "{:?}", phone.notes);
    phone
}

/// What the page with the updates says of the only computer.
fn said(page: &Page) -> String {
    let its = &page
        .updates
        .as_ref()
        .expect("it has told of itself")
        .computers[0];
    let said: Vec<_> = its.end.iter().chain(&its.below).map(text).collect();
    said.join(" | ")
}

fn new(page: &Page) -> Vec<String> {
    let new = page.updates.iter().flat_map(|page| &page.new);
    new.map(|one| {
        let comes_with = one
            .comes_with
            .iter()
            .map(|words| format!(", {}", text(words)));
        let arrow = if one.opens { " >" } else { "" };
        let comes_with: String = comes_with.collect();
        format!("{} {}{comes_with}{arrow}", one.name, text(&one.versions))
    })
    .collect()
}

/// The names of the parts below each heading.
fn groups(page: &Page) -> Vec<(String, Vec<&str>)> {
    let groups = page.computers[0].groups.iter();
    groups
        .map(|group| {
            let rows = group.rows.iter().map(|row| row.part.as_str());
            (text(&group.heading), rows.collect())
        })
        .collect()
}

#[test]
fn each_state_of_a_computer() {
    let all = [
        "CortexKit 0.25.80 → 0.25.81 >",
        "Example 1.0.0 → 2.0.0, Released with CortexKit.",
        "Widget 2.0.0 >",
    ];
    for (case, end, its_new) in [
        ("read_healthy", "Up to date", &[][..]),
        ("degraded_stopped_and_update_waiting", "3 updates", &all),
        (
            "asks_there",
            "It asks “Verify it’s you” on its own screen. Start the update there.",
            &all,
        ),
        (
            "unfinished",
            "An earlier update or Setup has to be finished there first.",
            &all,
        ),
        ("update_running", "Downloading, 62%", &all),
        (
            "not_checked_yet",
            "It hasn’t finished checking for updates yet.",
            &[],
        ),
    ] {
        let page = after(&reply(case)).page();
        assert_eq!(said(&page), end, "{case}");
        assert_eq!(new(&page), its_new, "{case}");
        let its = &page.computers[0];
        assert_eq!(its.version.as_deref(), Some("0.25.80"), "{case}");
        assert!(!its.groups.is_empty() && !its.is_awaited, "{case}");
    }
}

#[test]
fn what_is_wrong_there_stands_on_top() {
    let phone = after(&reply("degraded_stopped_and_update_waiting"));
    let page = phone.page();
    assert_eq!(phone.list(), ["oak: ! 1 needs attention"]);
    let groups = groups(&page);
    assert_eq!(groups[0], ("Needs attention".to_owned(), vec!["example"]));
    // Somebody has switched it off, so nothing is wrong with it.
    assert_eq!(groups[1], ("Other parts".to_owned(), vec!["sample"]));
}

#[test]
fn a_service_that_is_too_old_isnt_the_same_as_one_that_is_away() {
    let mut phone = Phone::new(vec![on("oak")]);
    phone.opens(At::Updates);
    phone.ends("oak", Came::Refused(&code("service_too_old")));
    let its = phone.page().computers.remove(0);
    let stands = its.stands.as_ref().map(text);
    assert_eq!(
        stands.as_deref(),
        Some("Its CortexKit is too old to show its parts here.")
    );

    let mut phone = after(&reply("read_healthy"));
    let before = phone.page();
    phone.waits(MINUTE);
    phone.ends("oak", Came::Refused(&code("service_away")));
    assert_eq!(phone.page(), before, "the last answer stays");
    phone.waits(MINUTE);
    assert_eq!(phone.asks(), ["oak"]);
}

/// The row of the part `example`, which has notes of its own here. In the recording they stand in the row of CortexKit, and then nobody is
/// asked for them.
fn with_the_row_open(computers: &[&str]) -> Phone {
    let mut body: Value =
        serde_json::from_slice(&reply("degraded_stopped_and_update_waiting")).unwrap();
    let rows = &mut body["computer"]["updates"]["report"]["updates"];
    rows[0].as_object_mut().unwrap().remove("changelog_in");
    let mut phone = Phone::new(computers.iter().map(|name| on(name)).collect());
    phone.opens(At::Updates);
    for name in computers {
        phone.answers(name, body.to_string().as_bytes());
    }
    phone.hears(Event::Unfolds {
        part: "example",
        is_open: true,
    });
    phone
}

fn opened(phone: &Phone) -> Option<Opened> {
    let page = phone.page().updates?;
    page.new.into_iter().find_map(|row| row.opened)
}

#[test]
fn notes_whole_and_cut() {
    for (case, versions, is_cut) in [
        ("notes", &["2.0.0", "1.1.0"][..], false),
        ("notes_cut", &["2.0.0"], true),
    ] {
        let mut phone = with_the_row_open(&["oak"]);
        let asked = What::Notes("example".to_owned());
        assert_eq!(phone.out[0].2, asked);
        assert_eq!(recorded()[case]["request"]["params"]["part"], "example");
        phone.answers("oak", &reply(case));
        let opened = opened(&phone).expect("it's open");
        let its: Vec<_> = opened
            .notes
            .iter()
            .map(|one| one.version.as_str())
            .collect();
        assert_eq!(its, versions, "{case}");
        assert_eq!(opened.older.is_some(), is_cut, "{case}");
        let blocks = opened.notes[0].words.blocks.iter();
        assert_eq!(
            plain(blocks.map(|block| &block.block)),
            "The latest release adds an overview."
        );
    }
}

#[test]
fn without_an_update_the_next_computer_is_asked() {
    let mut phone = with_the_row_open(&["birch", "oak"]);
    let first = phone.asks_what_is_new()[0].0.to_owned();
    phone.ends(&first, Came::Refused(&code("notes_no_update")));
    let next = if first == "oak" { "birch" } else { "oak" };
    assert_eq!(phone.asks_what_is_new(), [(next, "example")]);
    assert!(phone.asks().is_empty());
    phone.ends(next, Came::Refused(&code("notes_no_update")));
    assert!(phone.out.is_empty() && opened(&phone).is_none());
}

/// The phone doesn't watch, but each notice is what a question at that moment would bring.
#[test]
fn one_state_after_the_other() {
    let recorded = recorded();
    let notices = recorded["watch"]["notices"].as_array().unwrap();
    assert_eq!(notices.len(), 3);
    let mut phone = Phone::new(vec![on("oak")]);
    phone.opens(At::Updates);
    for (at, notice) in notices.iter().enumerate() {
        phone.answers("oak", notice.to_string().as_bytes());
        // The same as for a phone that hears this first.
        assert_eq!(
            phone.page(),
            after(notice.to_string().as_bytes()).page(),
            "notice {at}"
        );
        phone.waits(MINUTE);
    }
}
