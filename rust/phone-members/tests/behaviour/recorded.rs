//! The recorded answers, as pages in a text that a person can read through.

use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;

use phone_causes::fakes::without_causes;
use phone_members::*;
use phone_rooms::{InList, OpenRoom, Room, RoomMember};
use serde_json::{Value, json};

use crate::support::*;

/// The Fonso of the recorded rooms.
const SCOUT: &str = "<scout-agent-id>";

/// Everything that is recorded, in the order of the names.
fn recorded() -> Vec<(String, Value)> {
    let folder = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures"));
    let sums = std::fs::read_to_string(folder.join("SHA256SUMS")).expect("the checksums");
    let names = sums.lines().filter_map(|line| line.split_once("  "));
    let read = |name: &str| {
        let bytes = std::fs::read(folder.join(name)).expect("a file");
        serde_json::from_slice(&bytes).expect("JSON")
    };
    names
        .map(|(_, name)| (name.to_owned(), read(name)))
        .collect()
}

/// `pages.txt` has the page that each recorded file leads to. After a change that is meant, `PHONE_MEMBERS_PAGES=write` writes the file
/// anew, and the difference is read like any other code.
#[test]
fn everything_recorded_leads_to_its_page() {
    let mut pages =
        String::from("A reading shows its room. Every other file is the end of a tap.\n");
    let mut kinds = [0; 3];
    for (name, file) in recorded() {
        let reply = file.get("reply").unwrap_or(&file);
        let answer = reply.get("result").unwrap_or(reply);
        let text = if answer.get("snapshot").is_some() {
            kinds[0] += 1;
            written(&Phone::in_a_room(read(answer)))
        } else if file["request"]["method"] == "rooms.create" {
            kinds[1] += 1;
            assert_eq!(made(&file), made(&without_causes(&file)), "{name}");
            made(&file)
        } else {
            kinds[2] += 1;
            assert_eq!(changed(&file), changed(&without_causes(&file)), "{name}");
            changed(&file)
        };
        write!(pages, "\n== {name}\n{text}").expect("a text");
    }
    // Readings, new rooms, and changes of one.
    assert_eq!(kinds, [16, 15, 31]);

    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/behaviour/pages.txt");
    if std::env::var("PHONE_MEMBERS_PAGES").is_ok_and(|what| what == "write") {
        std::fs::write(path, &pages).expect("it can be written");
        println!("{pages}");
    }
    let expected = std::fs::read_to_string(path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "another page:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// The room as the core hands it over after this reading.
fn read(answer: &Value) -> OpenRoom {
    let snapshot = &answer["snapshot"];
    let id = snapshot["room"]["roomId"].as_str().expect("a room");
    let head = snapshot["headSeq"].as_u64().expect("a head");
    let list = InList { head, unread: None };
    let mut room = Room::open(1, id.into(), STUDIO.into(), None, list);
    let ask = room.next_read().expect("a question");
    let body = json!({ "result": answer }).to_string();
    assert_eq!(room.answer(ask.ticket, body.as_bytes()), Ok(true));
    room.as_a_whole()
}

fn written(phone: &Phone) -> String {
    let page = phone.room();
    let mut text = format!(
        "{:?}: {:?}, {:?}\n",
        page.title.as_deref().unwrap_or_default(),
        page.kind,
        page.state
    );
    let mut line = |line: String| {
        text.push_str(&line);
        text.push('\n');
    };
    for its in &page.inviting {
        let waits = its.waits_for;
        line(format!(
            "  inviting {}, waits for {waits:?}",
            name(&its.whom)
        ));
    }
    for its in &page.refused {
        let whom = its.whom.as_ref().map(name).unwrap_or_default();
        let id = its.send_id.as_deref().unwrap_or("none");
        line(format!(
            "  refused {:?} {whom}: {:?}, dismiss {id}",
            its.deed, its.why
        ));
    }
    for row in page.members.iter().flatten() {
        let mut words = Vec::new();
        words.extend(row.is_you.then_some("you"));
        words.extend(row.is_chair.then_some("chair"));
        words.extend((row.rsvp != Rsvp::Accepted).then_some("not accepted"));
        words.extend((!row.is_present).then_some("away"));
        words.extend((row.remove == Act::Offered).then_some("remove"));
        let name = row.name.as_deref().unwrap_or("?");
        line(format!("  {name} [{}]", words.join(", ")));
    }
    let mut buttons = Vec::new();
    buttons.extend(page.may_invite.then_some("invite"));
    buttons.extend((page.leave == Act::Offered).then_some("leave"));
    buttons.extend((page.end == Act::Offered).then_some("adjourn"));
    buttons.extend((page.repair.act == Act::Offered).then_some("repair"));
    if buttons.is_empty() {
        buttons.push("none");
    }
    line(format!("  buttons: {}", buttons.join(", ")));
    text
}

fn name(whom: &Named) -> String {
    whom.name.as_deref().unwrap_or("somebody").to_owned()
}

/// Gives the recorded end to a tap.
fn end(file: &Value, with: impl FnOnce(End<'_>)) {
    if let Some(error) = file.get("error") {
        let detail = error.get("detail").map(Value::to_string);
        return with(End::Refused {
            code: error["code"].as_str().expect("a code"),
            detail: detail.as_ref().map(String::as_bytes),
        });
    }
    let body = json!({ "result": file["reply"] }).to_string();
    with(End::Answer(body.as_bytes()));
}

fn made(file: &Value) -> String {
    let mut phone = Phone::new();
    let _ = phone.hears(Event::Open(Open::NewRoom(Draft::default())));
    let _ = phone.does(Did::Title("A room".into()));
    let _ = phone.does(Did::Choose("moss".into()));
    let (id, ..) = phone.taps(Did::Create);
    end(file, |end| {
        let _ = phone.hears(Event::Ended(id, end));
    });
    match phone.members.page() {
        Some(Page::Made(made)) => {
            let is_there = made.is_there;
            format!("  made {}, there: {is_there}\n", made.room.as_str())
        }
        Some(Page::NewRoom(page)) => {
            let can = page.can_create;
            format!("  {:?}, can create: {can}\n", page.ended)
        }
        other => panic!("{other:?}"),
    }
}

/// A damaged room with Scout in it, or without for an invitation, in which everything can be tapped.
fn changed(file: &Value) -> String {
    let method = file["request"]["method"].as_str().expect("a method");
    let scout = RoomMember {
        fonso: Some(SCOUT.into()),
        ..member("Scout")
    };
    let mut room = open_room(&["Moss"]);
    room.fault = Some(phone_rooms::Fault::Gapped);
    if method != "rooms.invite" {
        let members = room.members.iter().flat_map(|members| members.iter());
        room.members = Some(members.cloned().chain([scout]).collect());
    }
    let mut phone = Phone::new();
    let its = Fonso {
        id: SCOUT.into(),
        ..fonso("Scout", STUDIO)
    };
    phone.around.fonsos = Arc::new([fonso("Moss", STUDIO), its]);
    phone.has(room);
    let _ = phone.hears(Event::Open(Open::Room(ROOM.into())));
    let did = match method {
        "rooms.invite" => Did::Invite(SCOUT.into()),
        "rooms.remove" => Did::Remove(SCOUT.into()),
        "rooms.leave" => Did::Leave,
        "rooms.adjourn" => Did::End,
        "rooms.repair" => Did::Repair,
        other => panic!("nobody taps {other}"),
    };
    let id = match phone.does(did).pop() {
        Some(Order::Tap { id, .. } | Order::Repair { id, .. }) => id,
        other => panic!("{other:?}"),
    };
    end(file, |end| {
        let _ = phone.hears(Event::Ended(id, end));
    });
    let page = phone.room();
    match method {
        "rooms.repair" => format!("  repair: {:?}\n", page.repair),
        _ => match page.note {
            Some(note) => {
                let whom = note.whom.as_ref().map(name).unwrap_or_default();
                format!("  {:?} {whom}: {:?}\n", note.deed, note.how)
            }
            None => "  no word yet, the hub hasn't said yes\n".to_owned(),
        },
    }
}
