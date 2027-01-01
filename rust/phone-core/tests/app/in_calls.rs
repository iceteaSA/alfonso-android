//! A file that the page of a call names: from the button on that page to the text of the file, and back.

use phone_chat::fakes::{Makers, with_a_page_that_names_its_file};
use phone_chat::phone_display::{Opens, Shows, Spot};
use phone_chat::{Call, Says, StepPage};
use phone_core::phone_documents::{State, Trouble};
use phone_core::{End, OpenDocument, Refused, TextStands, View};
use serde_json::json;

use crate::chats::talking;
use crate::support::{MINUTE, SECOND};
use crate::truth::box_of;
use crate::world::World;

const PATH: &str = "docs/מפות/ramp.rs";
const WHOLE: &str = "/work/harbor/docs/מפות/ramp.rs";

/// A Fonso that has read a file on this computer, with its chat open, and the name of the call.
fn has_read(on: usize, case: u64) -> (World, String, String) {
    let (mut world, ids) = talking(2, 1, case);
    let ada = ids[0].clone();
    for computer in world.talks.computers.values_mut() {
        computer.makers = Makers::of_code_tools();
        with_a_page_that_names_its_file(&mut computer.makers);
    }
    world.in_the_chat(&ada, |chat| {
        chat.has_cards = true;
        chat.person("w3");
        chat.call(PATH);
        chat.store_step();
        chat.end_call();
        chat.words("w4 ");
        chat.rest();
        let parts = chat.messages.iter().flat_map(|its| its["parts"].as_array());
        let mut keys = parts.flatten().filter_map(|part| part["callKey"].as_str());
        let key = keys.next_back().expect("a call").to_owned();
        chat.records.insert(
            key,
            json!({
                "outcome": "success", "path": PATH, "readKind": "text", "shownStart": 1, "shownEnd": 40, "totalLines": 40,
                "root": "/work/harbor", "root_computer": box_of(on),
            }),
        );
    });
    offers_files(&mut world, 0);
    offers_files(&mut world, 1);
    world.opens_the_chat(&ada);
    world.run(5 * SECOND);
    let page = world.screens.chat.as_ref().expect("a chat");
    let call = page.rows.iter().find_map(|row| match &row.says {
        Says::Call(call) => Call::clone(call).call,
        _ => None,
    });
    let call = call.expect("a call");
    world.opens_a_step(&call);
    world.run(5 * SECOND);
    (world, ada, call)
}

fn offers_files(world: &mut World, at: usize) {
    let session = world.living_session(at).expect("it answers");
    world.report(phone_core::Report::Offers(
        session,
        phone_core::Announced {
            offers: phone_feature::Offers::new([("prefrontal", "operator.file_read")], true),
            ..Default::default()
        },
    ));
}

/// What the button beside the file opens.
fn button(world: &World) -> Option<Opens> {
    let step = &world.screens.step.as_ref().expect("a step").step;
    let StepPage::Card(card) = &step.page else {
        panic!("{:?}", step.page);
    };
    let mut rows = card.parts.iter().filter_map(|part| match &part.shows {
        Shows::Rows { rows, .. } => Some(rows),
        _ => None,
    });
    let rows = rows.next().expect("the row of the file");
    assert_eq!(
        (&*rows[0].label, &*rows[0].detail),
        ("ramp.rs", "docs/מפות")
    );
    rows[0].opens.clone()
}

fn at(opens: Opens, line: u64, found: Option<&str>) -> Opens {
    let Opens::File { file, .. } = opens else {
        panic!("{opens:?}");
    };
    let found = found.map(str::to_owned);
    Opens::File {
        file,
        spot: Some(Spot { line, found }),
    }
}

fn opens(world: &mut World, opens: Opens) -> End {
    let page = world.screens.step.as_ref().expect("a step").number;
    let end = world.opens_over_the_chat(OpenDocument::InCall {
        page,
        opens: opens.into(),
    });
    world.run(5 * SECOND);
    world.screens.ends[&end].clone()
}

/// The line at which the open text begins, and whether the page says that the file has changed.
fn begins(world: &World) -> (Option<u64>, bool, u64) {
    let text = world.document().news.text.as_ref().expect("a text");
    let TextStands::Lines {
        count,
        line,
        has_changed,
        ..
    } = text.is
    else {
        panic!("{:?}", text.is);
    };
    (line, has_changed, count)
}

fn lines(of: impl Iterator<Item = u64>) -> Vec<u8> {
    let lines = of.map(|number| format!("line {number}\n"));
    lines.collect::<String>().into_bytes()
}

#[test]
fn a_found_line_opens_the_file_where_it_stands_now_and_back_is_the_same_call() {
    let (mut world, _, call) = has_read(0, 71);
    let button = button(&world).expect("the file can be opened");
    world.library.has(0, WHOLE, lines(1..=300));

    assert_eq!(opens(&mut world, button.clone()), End::Done);
    // The computer gets the path letter for letter, or it wouldn't have found the file.
    assert_eq!(begins(&world), (None, false, 300));
    assert_eq!(world.document().news.folder.as_deref(), Some("docs/מפות"));
    assert_eq!(world.document().news.page.name.as_deref(), Some("ramp.rs"));

    for (line, found, expected) in [
        (120, Some("line 120"), (Some(120), false, 300)),
        // It stands elsewhere by now.
        (120, Some("line 150"), (Some(150), false, 300)),
        (120, Some("line 90"), (Some(90), false, 300)),
        // It's nowhere near.
        (50, Some("line 251"), (Some(50), true, 300)),
        (120, Some("another line"), (Some(120), true, 300)),
        // Nobody knows what it was, so nobody says that it has changed.
        (120, None, (Some(120), false, 300)),
        // The file is shorter.
        (900, None, (Some(300), false, 300)),
        (900, Some("line 900"), (Some(300), true, 300)),
    ] {
        world.comes_back_to(View::Step);
        world.run(SECOND);
        assert_eq!(
            opens(&mut world, at(button.clone(), line, found)),
            End::Done
        );
        assert_eq!(begins(&world), expected, "{line} {found:?}");
        assert!(world.document().lines.contains_key(&expected.0.unwrap()));
    }

    world.comes_back_to(View::Step);
    world.run(SECOND);
    let step = world
        .screens
        .step
        .as_ref()
        .expect("the call is there again");
    assert_eq!(&*step.step.call, call);
}

#[test]
fn a_file_of_a_call_is_shown_as_its_text_whatever_it_is() {
    let (mut world, ..) = has_read(0, 72);
    let button = button(&world).expect("the file can be opened");
    world
        .library
        .has(0, WHOLE, b"# Ramp\n\n<html></html>\n".to_vec());
    assert_eq!(opens(&mut world, button), End::Done);
    assert_eq!(begins(&world), (None, false, 3));
    assert_eq!(world.document().news.page.web, None);
}

#[test]
fn a_file_that_cant_be_read_says_why() {
    let (mut world, ..) = has_read(0, 73);
    let button = button(&world).expect("the file can be opened");
    assert_eq!(opens(&mut world, button), End::Done);
    let trouble = Trouble::Gone;
    assert_eq!(world.document().news.page.state, State::failed(trouble));
}

#[test]
fn a_file_of_another_computer_has_no_button() {
    let (world, ..) = has_read(1, 74);
    assert_eq!(button(&world), None);
}

/// The same path is another file on the other computer. A tap that was made just before the page knew it must not open that one.
#[test]
fn after_a_move_of_the_chat_the_file_isnt_opened() {
    let (mut world, ada, _) = has_read(0, 75);
    let before = button(&world).expect("the file can be opened");
    world.library.has(0, WHOLE, lines(1..=3));
    world.library.has(1, WHOLE, lines(1..=3));
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&ada).expect("it stays");
        (fonso.at, fonso.epoch) = (1, fonso.epoch + 1);
    });
    world.run(MINUTE);
    assert_eq!(button(&world), None);
    assert_eq!(opens(&mut world, before), End::Refused(Refused::Gone));
}

#[test]
fn while_the_computer_is_silent_there_is_no_button() {
    let (mut world, ..) = has_read(0, 76);
    assert!(button(&world).is_some());
    world.vanish(0, 0);
    world.run(3 * MINUTE);
    assert_eq!(button(&world), None);
}
