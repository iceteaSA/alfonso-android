//! The search and the filter, which are done on the phone with each letter.

use crate::support::*;

fn phone() -> Phone {
    let mut phone = Phone::new(2);
    let to = |audience: Value| json!({"audience": audience});
    let titled =
        |id: &str, title: &str, more: Value| with(with(flow(id), json!({"title": title})), more);
    let every = to(json!({"kind": "global"}));
    let harbor = to(json!({"kind": "workspace", "id": "w-harbor", "name": "Harbor"}));
    let failed = json!({"last_run": {"at_ms": 5, "outcome": "failed"}});
    let to_zoe = json!({"audience": {"kind": "agent", "id": "zoe"}});
    phone.is_told(
        0,
        &snapshot(
            "d1",
            &[
                titled("a", "Backup", every.clone()),
                titled("b", "Notes", harbor.clone()),
                titled(
                    "c",
                    "Zebra",
                    to(json!({"kind": "workspace", "id": "w-other", "name": "Attic"})),
                ),
                titled("d", "Tides", failed.clone()),
                with(
                    reminder(
                        "e",
                        "2027-05-01T00:30:00Z",
                        "Call the printer about Ångström",
                    ),
                    with(to_zoe, json!({"name": {"parts": [{"text": "Reminder e"}]}})),
                ),
                with(with(paused("f"), json!({"title": "Quiet"})), failed),
            ],
        ),
    );
    phone.is_told(1, &snapshot("d1", &[titled("a", "Backup of mbp", every)]));
    let known =
        json!({"name": "remind-at", "title": "Reminders", "purpose": "It reminds a Fonso once."});
    phone.answers(0, "flow.templates", "{}", &json!({"templates": [known]}));
    phone
}

fn finds(phone: &Phone, words: &str) -> Vec<String> {
    names(&phone.page(search(words, Filter::default())).0)
}

#[test]
fn each_word_has_to_stand_somewhere() {
    let phone = phone();
    for (words, found) in [
        ("backup", vec!["Backup", "Backup of mbp"]),
        ("BACKUP mbp", vec!["Backup of mbp"]),
        ("backup zebra", vec![]),
        ("angstrom PRINT", vec!["Reminder e"]),
        ("reminders", vec!["Reminder e"]),
        ("zoe", vec!["Reminder e"]),
        ("backup harbor", vec!["Backup", "Backup of mbp"]),
        ("quiet", vec!["Quiet"]),
        ("%", vec![]),
    ] {
        assert_eq!(finds(&phone, words), found, "{words}");
    }
    let nothing = phone.page(search("nothing like it", Filter::default())).1;
    assert_eq!(nothing.empty, Some(Empty::NoHits));
    assert_eq!(nothing.head, Head::All { links: None });
    // A text without words narrows nothing.
    let page = |words: &str| told(&phone.page(search(words, Filter::default())).0);
    assert_eq!(page("  "), page(""));
}

#[test]
fn a_found_row_says_what_was_found() {
    let phone = phone();
    let told = |words: &str| told(&phone.page(search(words, Filter::default())).0);
    assert_eq!(told("reminder"), ["Reminder e | Reminders"]);
    assert_eq!(
        told("printer"),
        ["Reminder e | Call the printer about Ångström"]
    );
    assert_eq!(told("quiet"), ["Quiet | It watches the harbor. > Paused"]);
    assert_eq!(told("zoe"), ["Reminder e | Zoë"]);
}

#[test]
fn the_filter_lets_through_what_belongs_to_somebody_and_what_is_for_all() {
    let phone = phone();
    let only = |fonsos: &[&str], workspaces: &[&str]| Filter {
        fonsos: fonsos.iter().map(|id| FonsoId::from(*id)).collect(),
        workspaces: workspaces.iter().map(|id| text(id)).collect(),
    };
    let all = |filter: &Filter| {
        let paused = View::Paused {
            filter: filter.clone(),
        };
        let mut all = names(&phone.page(search("", filter.clone())).0);
        all.extend(names(&phone.page(paused).0));
        all.sort();
        all.dedup();
        all
    };
    let juniper = [
        "Backup",
        "Backup of mbp",
        "Notes",
        "Quiet",
        "Tides",
        "Zebra",
    ];
    assert_eq!(all(&only(&["juniper"], &[])), juniper);
    let zoe = ["Backup", "Backup of mbp", "Reminder e"];
    assert_eq!(all(&only(&["zoe"], &[])), zoe);
    assert_eq!(
        all(&only(&["zoe", "juniper"], &[])).len(),
        juniper.len() + 1
    );
    let attic = ["Backup", "Backup of mbp", "Zebra"];
    assert_eq!(all(&only(&[], &["w-other"])), attic);

    // A page that only the filter has emptied says so.
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[flow("a"), paused("b")]));
    let (lines, facts) = phone.page(search("", only(&["zoe"], &[])));
    assert_eq!((lines.len(), facts.empty), (0, Some(Empty::Hidden)));
}

/// For the page of one Fonso, which goes by whom an automation wakes and not by whose it is.
#[test]
fn what_reaches_a_fonso_goes_by_what_the_card_says() {
    let mut phone = phone();
    let reaching = |phone: &mut Phone, id: &str| {
        let all = phone.all.reaching(&id.into());
        let names = all.cards.iter().map(|card| name_of(&card.name));
        (names.collect::<Vec<_>>(), all.may_reach)
    };
    let of = |names: &[&str], more: u32| {
        let names = names.iter().map(|name| (*name).to_owned());
        (names.collect::<Vec<_>>(), more)
    };
    assert_eq!(
        reaching(&mut phone, "juniper"),
        of(&["Backup", "Notes", "Quiet", "Tides"], 0)
    );
    assert_eq!(
        reaching(&mut phone, "zoe"),
        of(&["Backup", "Reminder e"], 0)
    );
    // Nobody knows where this one is, or in which workspace.
    assert_eq!(
        reaching(&mut phone, "river"),
        of(&["Backup", "Backup of mbp"], 2)
    );
    let mut river = fonso("river", "River", 1, InWorkspace::NotKnown);
    phone.all.set_fonsos(vec![river.clone()]);
    assert_eq!(reaching(&mut phone, "river"), of(&["Backup of mbp"], 2));
    river.workspace = InWorkspace::One("w-other".into());
    phone.all.set_fonsos(vec![river]);
    assert_eq!(
        reaching(&mut phone, "river"),
        of(&["Backup of mbp", "Zebra"], 0)
    );
}

#[test]
fn what_is_behind_the_longest_search_isnt_looked_at() {
    let phone = phone();
    let longest = LONGEST_SEARCH as usize;
    let filled = format!("{:<longest$}", "backup");
    let found = ["Backup", "Backup of mbp"];
    assert_eq!(finds(&phone, &format!("{filled}zebra")), found);
    // The last character still counts.
    assert!(finds(&phone, &format!("{}z", &filled[1..])).is_empty());
}
