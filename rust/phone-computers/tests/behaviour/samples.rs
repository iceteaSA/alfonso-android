//! The pages with the samples that the shared rules have: three computers of one person.

use all_computers_samples::*;
use phone_computers::{At, Computer, Link, Offered, Page, Pulls};
use phone_views::Reach;
use sentences::{Language, text};

use crate::phone::{Phone, key, off, on, on_with, said};

mod all_computers_samples {
    use serde_json::value::RawValue;

    pub const BIRCH: &str = include_str!("../../fixtures/ck-computer-v1/invented-birch.json");
    pub const OAK: &str = include_str!("../../fixtures/ck-computer-v1/invented-oak-server.json");
    pub const WILLOW: &str = include_str!("../../fixtures/ck-computer-v1/invented-willow.json");

    /// As the service for paired devices passes it on.
    pub fn passed_on(sample: &str) -> Vec<u8> {
        let sample: &RawValue = serde_json::from_str(sample).expect("it's JSON");
        format!("{{\"computer\": {sample}}}").into_bytes()
    }
}

/// Willow is off, and what it said last was kept.
fn three() -> Phone {
    let kept = [(key("Willow"), passed_on(WILLOW))].into();
    let computers = vec![on("Birch"), on("Oak server"), off("Willow")];
    let mut phone = Phone::after(computers, kept);
    phone.opens(At::List);
    phone.answers("Birch", &passed_on(BIRCH));
    phone.answers("Oak server", &passed_on(OAK));
    phone
}

fn parts(page: &Page, computer: &str) -> String {
    let its = page
        .computers
        .iter()
        .find(|one| one.computer == key(computer));
    let its = its.expect("it's paired");
    let mut out = format!(
        "{} {} | {} | {}\n",
        its.name,
        its.version.as_deref().unwrap_or("-"),
        said(its.below.as_ref().map(|below| &below.words)).unwrap_or_default(),
        text(&its.on),
    );
    if let Some(stands) = &its.stands {
        out += &format!("({})\n", text(stands));
    }
    for group in &its.groups {
        out += &format!("# {}\n", text(&group.heading));
        for row in &group.rows {
            out += &format!(
                "{} {}",
                row.name,
                said(row.version.as_ref()).unwrap_or_default()
            );
            for line in row.newest_on.iter().chain(&row.wrong) {
                out += &format!(" | {}", text(line));
            }
            if let Some(served) = &row.served {
                out += &format!(" | \"{}\"", served.text);
            }
            out += "\n";
        }
    }
    out
}

fn updates(page: &Page) -> String {
    let page = page
        .updates
        .as_ref()
        .expect("some computer has told of itself");
    let mut out = format!("{}\n# {}\n", text(&page.title), text(&page.your_computers));
    for one in &page.computers {
        let away = if one.is_away { " (away)" } else { "" };
        let said: Vec<_> = one.end.iter().chain(&one.below).map(text).collect();
        out += &format!("{}{away}: {}\n", one.computer, said.join(" | "));
    }
    out += &format!("# {}\n", text(&page.whats_new));
    for one in &page.new {
        let arrow = if one.opens { " >" } else { "" };
        out += &format!("{} {}{arrow}\n", one.name, text(&one.versions));
    }
    out
}

#[test]
fn the_list_and_the_row_above_it() {
    let phone = three();
    let page = phone.page();
    assert_eq!(
        phone.list(),
        ["Birch: ! 1 needs attention", "Oak server: 4 updates"]
    );
    let row = page.updates_row.expect("there are updates");
    assert_eq!(text(&row.title), "Updates");
    assert_eq!(text(&row.below), "For Birch, Oak server and Willow");
    assert_eq!(page.pulls, Pulls::Offered);
}

#[test]
fn the_parts_of_each() {
    let page = three().page();
    assert_eq!(
        parts(&page, "Oak server"),
        "CortexKit 0.25.76 | 5 older than on Birch | on Oak server\n\
         # Older than on another computer\n\
         CortexKit 0.25.76 | Birch has 0.25.79\n\
         Agent Coordination 0.1.20 | Birch has 0.1.21\n\
         Agent Foundational Toolkit 0.87.0 | Birch has 0.88.0\n\
         Magic Context 1.0.0-alpha.12 | Birch has 1.0.0\n\
         Service Connections 0.1.5 | Birch has 0.1.6\n\
         # Other parts\n\
         AI Model Routing 0.1.11\n\
         Automations 0.1.7\n\
         Backup and Restore 0.1.8\n\
         Connected Devices 0.1.20\n\
         Credential Vault 0.14.0\n\
         MCP Gateway With Service Connections\n\
         Model Runner 0.4.305\n"
    );
    let birch = parts(&page, "Birch");
    assert!(
        birch.starts_with(
            "CortexKit 0.25.79 | 1 part needs attention | on Birch\n\
             # Needs attention\n\
             Backup and Restore 0.1.8 | It isn’t running. | \"The backup disk can’t be reached.\"\n\
             # Other parts\n\
             Agent Coordination 0.1.21\n"
        ),
        "{birch}"
    );
    let willow = parts(&page, "Willow");
    assert!(
        willow.starts_with("CortexKit 0.25.73 | 9 older than on Birch | on Willow\n(Off, as of "),
        "{willow}"
    );
}

#[test]
fn the_updates_of_all() {
    let mut phone = three();
    phone.opens(At::Updates);
    assert_eq!(
        updates(&phone.page()),
        "Updates\n\
         # Your computers\n\
         Birch: 2 updates\n\
         Oak server: 4 updates\n\
         Willow (away): 9 updates\n\
         # What’s new\n\
         CortexKit 0.25.73 → 0.25.80 >\n\
         Alfonso 0.5.99 → 0.5.101\n\
         Agent Coordination 0.1.18 → 0.1.22 >\n\
         Agent Foundational Toolkit 0.86.0 → 0.88.0 >\n\
         AI Model Routing 0.1.10 → 0.1.11\n\
         Connected Devices 0.1.18 → 0.1.20\n\
         Credential Vault 0.13.0 → 0.14.0\n\
         Magic Context 1.0.0-alpha.9 → 1.0.0 >\n\
         Model Runner 0.4.304 → 0.4.305\n"
    );
}

#[test]
fn one_computer_alone_is_compared_with_nobody() {
    let mut phone = Phone::new(vec![on("Oak server")]);
    phone.opens(At::List);
    phone.answers("Oak server", &passed_on(OAK));
    let page = phone.page();
    let its = parts(&page, "Oak server");
    assert!(
        its.starts_with("CortexKit 0.25.76 |  | on Oak server\n# Other parts\nAgent"),
        "{its}"
    );
    assert!(!format!("{page:?}").to_lowercase().contains("older than"));
}

#[test]
fn what_a_computer_says_that_tells_nothing() {
    let older = on_with("Older", 1, Offered::TooOld);
    let closed = on_with("Closed", 1, Offered::SwitchedOff);
    let starting = on_with("Starting", 1, Offered::NotKnownYet);
    let mut phone = Phone::new(vec![on("Birch"), older, closed, starting]);
    phone.opens(At::Updates);
    assert_eq!(phone.asks(), ["Birch"]);
    phone.answers("Birch", &passed_on(BIRCH));
    let page = phone.page();
    let updates = updates(&page);
    assert!(
        updates.contains(
            "Birch: 2 updates\n\
             Closed: Doesn’t show its parts to this device.\n\
             Older: Its CortexKit is too old to show its parts here.\n\
             Starting: \n"
        ),
        "{updates}"
    );
    for (computer, stands) in [
        (
            "Older",
            "(Its CortexKit is too old to show its parts here.)\n",
        ),
        ("Closed", "(Doesn’t show its parts to this device.)\n"),
        ("Starting", ""),
    ] {
        let its = parts(&page, computer);
        assert_eq!(its, format!("CortexKit - |  | on {computer}\n{stands}"));
    }
    assert_eq!(phone.list(), ["Birch: ! 1 needs attention"]);
}

#[test]
fn a_computer_that_is_looked_for_isnt_called_off() {
    let connecting = Computer {
        reach: Reach::Connecting {
            last_answer: Some(1),
        },
        ..off("Willow")
    };
    let kept = [(key("Willow"), passed_on(WILLOW))].into();
    let mut phone = Phone::after(vec![connecting], kept);
    phone.opens(At::Parts(key("Willow")));
    let willow = parts(&phone.page(), "Willow");
    assert!(
        willow.starts_with("CortexKit 0.25.73 |  | on Willow\n# Other parts"),
        "{willow}"
    );
}

#[test]
fn two_computers_with_one_name_are_told_apart() {
    let with_mark = |computer: &str, mark: &str| {
        let mut its = on(computer);
        its.name = phone_views::ComputerName {
            name: "studio".into(),
            mark: Some(mark.into()),
        }
        .into();
        its.link = Some(Link {
            notes: Offered::TooOld,
            ..its.link.unwrap()
        });
        its
    };
    let mut phone = Phone::new(vec![with_mark("a", "a1b2"), with_mark("b", "c3d4")]);
    phone.opens(At::List);
    phone.answers("a", &passed_on(BIRCH));
    phone.answers("b", &passed_on(OAK));
    let page = phone.page();
    let row = page.updates_row.as_ref().expect("there are updates");
    assert_eq!(text(&row.below), "For studio (a1b2) and studio (c3d4)");
    let its = parts(&page, "b");
    assert!(
        its.contains("5 older than on studio (a1b2) | on studio (c3d4)"),
        "{its}"
    );
}

#[test]
fn another_language() {
    let mut phone = three();
    phone.hears(phone_computers::Event::Speaks(Language::Turkish));
    let page = phone.page();
    let row = page.updates_row.expect("there are updates");
    assert!(text(&row.below).contains("Oak server"));
    assert_ne!(text(&row.title), "Updates");
}
