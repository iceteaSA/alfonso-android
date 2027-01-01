//! The recorded answers, as whole pages in a text that a person can read through.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use phone_notices::{LeadsTo, Muted, Who};

use crate::support::*;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn sample(path: &str) -> Value {
    let path = root().join("fixtures").join(path);
    serde_json::from_slice(&fs::read(path).expect("a sample")).expect("JSON")
}

fn who(who: &Who) -> String {
    match who {
        Who::Fonso { id, name } => format!("{name} (the Fonso {id})"),
        Who::Automation { name, about } => format!("{name} (an automation about {about:?})"),
        Who::App => "Alfonso".to_owned(),
        Who::Other { name } => format!("{name} (another sender)"),
    }
}

fn write_row(to: &mut String, row: &Row) {
    let marks = [
        (row.is_unread, "unread"),
        (row.is_urgent, "urgent"),
        (row.is_said, "said"),
    ];
    let marks = marks.iter().filter(|(is_so, _)| *is_so);
    let marks: String = marks.map(|(_, word)| format!(" {word}")).collect();
    let (id, at) = (row.key.id, row.updated_at);
    writeln!(to, "  {id} at {at}{marks}: {}", who(&row.who)).unwrap();
    for (name, text) in [("title", &row.title), ("text", &row.text)] {
        if let Some(text) = text {
            writeln!(to, "    {name}: {text}").unwrap();
        }
    }
    if let Some(resolved) = &row.resolved {
        writeln!(to, "    resolved: {:?}", resolved.words).unwrap();
    }
    for its in row.attachments.iter() {
        let leads = match &its.leads {
            LeadsTo::Web(address) => format!("web {address}"),
            LeadsTo::Artifact { id, .. } => format!("artifact {id}"),
            LeadsTo::File { fonso, path, .. } => format!("file {path} of {fonso:?}"),
            LeadsTo::Nowhere => "nowhere".to_owned(),
        };
        writeln!(to, "    attachment {:?} {:?}: {leads}", its.title, its.mime).unwrap();
    }
}

fn write_page(to: &mut String, phone: &Phone) {
    let page = phone.page();
    for row in page.rows.iter() {
        write_row(to, row);
    }
    for Muted {
        key,
        who: its,
        kind,
        until,
        ..
    } in page.muted.iter()
    {
        let kind = kind.as_ref().map(|kind| &kind.label);
        writeln!(
            to,
            "  mute {} of {}: kind {kind:?}, until {until:?}",
            key.id,
            who(its)
        )
        .unwrap();
    }
    let says = [
        (page.more, "more"),
        (page.loading, "loading"),
        (page.empty, "empty"),
        (!page.unread_from.is_empty(), "couldn't be read"),
    ];
    for (_, word) in says.iter().filter(|(is_so, _)| *is_so) {
        writeln!(to, "  {word}").unwrap();
    }
}

/// The page after this reply to the question for the newest one.
fn from_the_list(reply: &Value) -> Phone {
    match reply.get("error") {
        Some(error) => {
            let mut phone = Phone::new(1);
            phone.notices.open(None);
            phone.goes_on();
            phone.refuses(0, &json!({}), error["code"].as_str().unwrap());
            phone
        }
        None => Phone::with_pages(std::slice::from_ref(reply)),
    }
}

/// Each frame builds on those before it.
fn write_watch(to: &mut String, watch: &Value) {
    let mut phone = Phone::with_pages(&[page(&[], None)]);
    phone.says(0, &watch["reply"]);
    phone.reads(0, &page(&[], None));
    for (at, frame) in watch["changes"].as_array().unwrap().iter().enumerate() {
        phone.says(0, frame);
        writeln!(to, " after change {}", at + 1).unwrap();
        write_page(to, &phone);
    }
}

/// `pages.txt` has what the page makes of each sample. After a change that is meant, `PHONE_NOTICES_PAGES=write` writes the file anew, and
/// the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let mut pages = String::new();
    let app = sample("notice-app-v1/notice-app.json");
    for (at, one) in app["samples"].as_array().unwrap().iter().enumerate() {
        if one["request"]["method"] == "notice.list" {
            let params = &one["request"]["params"];
            writeln!(pages, "== notice-app.json, {at}: notice.list {params}").unwrap();
            write_page(&mut pages, &from_the_list(&one["reply"]));
        }
    }
    writeln!(pages, "== notice-attachments.json").unwrap();
    let attachments = sample("notice-app-v1/notice-attachments.json");
    write_page(&mut pages, &from_the_list(&attachments["reply"]));
    writeln!(pages, "== notice-watch.json").unwrap();
    write_watch(&mut pages, &sample("notice-app-v1/notice-watch.json"));
    let said = sample("say-notice-app-v1/say-notice-app.json");
    writeln!(pages, "== say-notice-app.json, the watch").unwrap();
    write_watch(&mut pages, &said["watch"]);
    writeln!(pages, "== say-notice-app.json, the list").unwrap();
    write_page(&mut pages, &from_the_list(&said["list"]["reply"]));

    writeln!(pages, "== app.json, notices that say their facts, too").unwrap();
    write_page(&mut pages, &with_words(true));
    let path = root().join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_NOTICES_PAGES").is_ok_and(|what| what == "write") {
        // On a build server the folder can only be read, and then this is the way to take it over.
        print!("{pages}");
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// The version that reads all notices up to a moment lists them as the one before it.
#[test]
fn the_newer_recording_shows_the_same_pages() {
    let rows = |folder: &str| -> Vec<Vec<Arc<Row>>> {
        let app = sample(&format!("{folder}/notice-app.json"));
        let samples = app["samples"].as_array().unwrap().iter();
        let lists = samples.filter(|one| one["request"]["method"] == "notice.list");
        lists
            .map(|one| from_the_list(&one["reply"]).page().rows.to_vec())
            .collect()
    };
    assert_eq!(rows("notice-app-v1"), rows("notice-app-v1-read-through"));
}

/// The notices that have their facts beside the English, or the same ones without them.
fn with_words(facts: bool) -> Phone {
    let app = sample("notice-words-v1/app.json");
    let rows = app.as_array().unwrap().iter().rev().map(|one| {
        let mut row = one["row"].clone();
        if !facts {
            row.as_object_mut().unwrap().remove("words");
        }
        row
    });
    Phone::with_pages(&[page(&rows.collect::<Vec<_>>(), None)])
}

/// A notice whose words cannot be read still keeps its original title and body.
#[test]
fn the_recorded_notices_keep_the_english_as_filed() {
    let (with, without) = (with_words(true).page(), with_words(false).page());
    assert_eq!(with.rows.len(), 53);
    assert_eq!(with.rows.len(), without.rows.len());
    assert!(with.rows.iter().any(|row| row.read.is_some()));
    for (with, without) in with.rows.iter().zip(without.rows.iter()) {
        assert_eq!(with.key, without.key);
        assert_eq!(with.title, without.title);
        assert_eq!(with.text, without.text);
        assert!(without.read.is_none());
    }
}

/// What the taps of the person come to is recorded, too. The app reads of these answers only whether they are refusals, and the codes of
/// those have words of their own.
#[test]
fn the_codes_of_the_recorded_refusals_are_those_that_the_page_knows() {
    let app = sample("notice-app-v1/notice-app.json");
    let samples = app["samples"].as_array().unwrap().iter();
    let code = |method: &str| {
        let mut its = samples
            .clone()
            .filter(|one| one["request"]["method"] == method);
        let code = its.find_map(|one| one["reply"]["error"]["code"].as_str());
        code.unwrap_or_else(|| panic!("a refusal of {method}"))
            .to_owned()
    };
    let told = |what: Owed, code: &str| {
        let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
        phone.is_refused(1, 0, what, code);
        phone.page().told
    };
    let muted = Owed::NoticeMuted {
        notice: 1,
        scope: MuteScope::Kind,
        time: MuteTime::Day,
    };
    let gone = Owed::NoticeDismissed { notice: 1 };
    assert_eq!(told(muted, &code("notice.mute")), Some(Told::NotMuted));
    assert_eq!(told(gone, &code("notice.read")), Some(Told::NotThere));
    assert_eq!(code("notice.list"), "notice.cursor_invalid");
}
