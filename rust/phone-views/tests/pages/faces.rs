//! The faces in the rows, and what whoever makes the pictures hears.

use phone_views::{Change, Content, Face, FaceIn, Input, ListChange, Mood, NewFace, Part, ViewId};
use serde_json::json as value;

use crate::support::{
    Phone, ask, busy, card, card_key, cards, fleet, name, names, settle, studio, with,
};

fn face(file: &str) -> Face {
    Face {
        file: Some(file.into()),
        color: Some([90, 120, 200]),
    }
}

fn shows(phone: &mut Phone, fonso: &str, rows: FaceIn, face: Face) {
    let new = NewFace {
        fonso: fonso.into(),
        rows,
        face,
    };
    phone.handle(Input::Faces(vec![new]));
}

/// The table comes from the makers of the library, see `fixtures/README.md`.
#[test]
fn the_dark_color_is_the_one_of_the_library() {
    let table = include_str!("../../fixtures/dark-colours/pairs.json");
    let table: serde_json::Value = serde_json::from_str(table).expect("JSON");
    let rows = table["pairs"].as_array().expect("a list");
    let color = |row: &serde_json::Value, name: &str| -> Option<[u8; 3]> {
        let color = row.get(name)?.clone();
        Some(serde_json::from_value(color).expect("three numbers"))
    };
    let mut compared = 0;
    for row in rows {
        // The classic kind has no color for the page.
        let Some(dark) = color(row, "background_dark_rgb") else {
            continue;
        };
        let face = Face {
            file: None,
            color: color(row, "identity_rgb"),
        };
        assert_eq!(face.dark_color(), Some(dark), "{:?}", face.color);
        compared += 1;
    }
    assert_eq!(compared, 1178);
    let gray = Face {
        file: None,
        color: Some([90; 3]),
    };
    assert_eq!(gray.dark_color(), Some([31; 3]));
    assert_eq!(Face::default().dark_color(), None);
}

#[test]
fn a_new_face_is_one_changed_row_and_the_same_one_is_nothing() {
    let mut phone = studio(&["ada", "bo", "cy"]);
    phone.draws();
    shows(&mut phone, "bo", FaceIn::Home, face("one"));
    let batch = phone.views.take(ViewId::Home).expect("a batch");
    let Content::Home(ListChange::Changes(steps), _) = batch.content else {
        panic!("only what has changed");
    };
    let [Change::Replace(row)] = &steps[..] else {
        panic!("one row, and not {steps:?}");
    };
    assert_eq!((row.fonso.as_str(), &row.face), ("bo", &face("one")));
    assert_eq!(phone.views.take(ViewId::NeedsYou), None);
    shows(&mut phone, "bo", FaceIn::Home, face("one"));
    assert_eq!(phone.output.changed, []);
    // It has no picture any more.
    shows(&mut phone, "bo", FaceIn::Home, Face::default());
    assert_eq!(phone.output.changed, [ViewId::Home]);
}

#[test]
fn a_new_face_never_refuses_a_tap_and_everything_else_does() {
    let mut phone = studio(&["ada", "bo"]);
    phone.reads("studio", Part::Approvals, &cards(&[card("c1", "ada")]));
    phone.draws();
    let (ada, card) = ("ada".into(), card_key("studio", "c1"));
    let (home, bell) = (phone.home.revision, phone.bell.revision);
    let are_current = |phone: &Phone| {
        (
            phone.views.is_current(&ada, home),
            phone.views.is_current_need(&card, bell),
        )
    };
    assert_eq!(are_current(&phone), (true, true));
    shows(&mut phone, "ada", FaceIn::Home, face("one"));
    shows(&mut phone, "ada", FaceIn::Bell, face("two"));
    assert_eq!(are_current(&phone), (true, true), "before it's drawn");
    assert_eq!(phone.draws(), 2);
    assert_eq!(are_current(&phone), (true, true), "after it's drawn");

    // A new face and another name at the same time.
    let renamed = with(name("ada"), value!({"displayName": "Adele"}));
    phone.reads("studio", Part::Names, &names(9, &[renamed, name("bo")]));
    shows(&mut phone, "ada", FaceIn::Home, face("three"));
    assert_eq!(are_current(&phone), (false, false), "before it's drawn");
    phone.draws();
    assert_eq!(phone.fonso("ada").name.as_deref(), Some("Adele"));
    assert_eq!(are_current(&phone), (false, false), "after it's drawn");
}

#[test]
fn whoever_makes_the_pictures_hears_of_each_change_once() {
    let mut phone = Phone::with(&["studio"]);
    settle(&mut phone, "studio", 1, &["ada", "bo", "cy"]);
    let first = phone.views.portraits();
    assert_eq!(first.dock.len(), 3);
    assert_eq!((&first.page, first.bell.len()), (&None, 0));
    let revision = |phone: &Phone| phone.views.portraits_revision();
    let mut last = revision(&phone);
    let mut is_news = |phone: &Phone| {
        let before = std::mem::replace(&mut last, revision(phone));
        before < last
    };
    phone.waits(1);
    assert!(!is_news(&phone));

    phone.reads("studio", Part::Fleet, &fleet(&[busy("bo")]));
    assert!(is_news(&phone));
    let mut dock = phone.views.portraits().dock.iter();
    let bo = dock.find(|its| its.fonso.as_str() == "bo");
    assert_eq!(bo.expect("bo is there").mood, Mood::Working);
    // Words are no matter of a face.
    let talks = with(busy("bo"), value!({"board": {"statusText": "I work"}}));
    phone.reads("studio", Part::Fleet, &fleet(&[talks]));
    assert!(!is_news(&phone));

    phone.handle(Input::Shown(Some("cy".into())));
    assert!(is_news(&phone));
    let page = phone.views.portraits().page.as_ref();
    assert_eq!(page.expect("it's cy's").fonso.as_str(), "cy");
    phone.handle(Input::Shown(None));
    assert!(is_news(&phone));
    assert_eq!(phone.views.portraits().page, None);

    // Two questions of one Fonso are one face.
    let asks = value!([ask("q1", "ada", 5), ask("q2", "ada", 6), ask("q3", "bo", 7)]);
    phone.reads("studio", Part::Questions, &asks);
    assert!(is_news(&phone));
    let waiting = phone.views.portraits().bell.iter();
    let waiting: Vec<_> = waiting.map(|its| its.fonso.as_str()).collect();
    assert_eq!(waiting, ["ada", "bo"]);
    assert_eq!(phone.needs(), ["q1", "q2", "q3"]);
}

#[test]
fn another_list_of_names_is_named_and_an_unchanged_one_isnt() {
    let mut phone = Phone::with(&["studio"]);
    let list = names(1, &[name("ada")]);
    phone.reads("studio", Part::Names, &list);
    assert_eq!(phone.output.new_names, Some("studio".into()));
    phone.reads("studio", Part::Names, &list);
    assert_eq!(phone.output.new_names, None);
}

#[test]
fn the_page_of_a_fonso_has_the_faces_of_the_home_page_and_of_the_bell() {
    let mut phone = studio(&["ada", "bo"]);
    phone.reads("studio", Part::Approvals, &cards(&[card("c1", "ada")]));
    phone.handle(Input::Shown(Some("ada".into())));
    shows(&mut phone, "ada", FaceIn::Home, face("one"));
    shows(&mut phone, "ada", FaceIn::Bell, face("two"));
    let batch = phone.views.take(ViewId::Fonso("ada".into()));
    let Some(Content::Fonso(news)) = batch.map(|batch| batch.content) else {
        panic!("the page has news");
    };
    let row = news.facts.row.expect("ada is known");
    assert_eq!(row.face, face("one"));
    let ListChange::Fresh(needs) = news.needs else {
        panic!("the whole list");
    };
    let asker = needs[0].fonso.as_ref().expect("ada asks");
    assert_eq!(asker.face, face("two"));
}
