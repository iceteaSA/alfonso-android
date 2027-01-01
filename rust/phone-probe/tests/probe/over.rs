//! What lies over a chat: one step of the work, and the search.

use phone_core::phone_chat::fakes::Chat;
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::talk::{Talk, paired};
use crate::world::World;

/// The chat with every call as a row of its own, and the names of the calls.
fn calls(script: &mut Script) -> Vec<Value> {
    let show = json!({"page": "chat", "fonso": "Ada", "level": "everything"});
    script.does("show", show);
    let until = json!({"until": {"chat": "Ada", "complete": true}});
    let page = script.does("wait", until);
    let rows = page["page"]["rows"].as_array().expect("the rows").iter();
    let calls = rows.filter(|row| row["kind"] == "call");
    calls.map(|row| row["call"].clone()).collect()
}

fn state(script: &mut Script, page: &str) -> Value {
    script.does("state", json!({"page": page, "fonso": "Ada", "words": 100}))
}

fn is_not_shown(script: &mut Script, page: &str) {
    let state = json!({"page": page, "fonso": "Ada"});
    assert_eq!(script.fails("state", state).0, "not_shown");
}

#[test]
fn a_command_is_followed_to_its_end_and_the_chat_stands_where_it_stood() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    talk.does(|chat| {
        chat.person("Water the garden");
        chat.call("/home/ada/garden.md");
        chat.store_step();
        chat.end_call();
        chat.run("sprinkle --all", "foreground");
        chat.prints("bed 1 is wet\nbed 2 is wet\nand now the third one, which takes longer\n");
    });
    let mut script = paired(&world, &folder);
    // Pairing shows random words to compare, and "garden" can be one of them.
    let paired = script.transcript.len();
    let calls = calls(&mut script);
    let [read, runs] = &calls[..] else {
        panic!("{calls:?}")
    };
    let of = |call: &Value| json!({"fonso": "Ada", "call": call});
    let page = script.does("step", of(runs));
    assert_eq!(
        (&page["tool"], &page["is"]),
        (&json!("bash"), &json!("runs"))
    );
    assert_eq!(
        (&page["has_before"], &page["has_next"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(page["complete"], false);
    let not_yet = json!({"until": {"step": "Ada", "complete": true}, "timeout_ms": 1_000});
    assert_eq!(script.fails("wait", not_yet).0, "timeout");
    // Nobody has asked for words.
    let all = script.transcript[paired..].join("\n");
    assert!(!all.contains("sprinkle") && !all.contains("garden") && !all.contains("is wet"));
    let page = state(&mut script, "step");
    assert_eq!(page["in"]["command"]["words"], "sprinkle --all");
    let words = page["out"]["words"].as_str().expect("the output");
    assert!(words.starts_with("bed 1 is wet\nbed 2"), "{words}");
    assert_eq!(page["out"]["is"], "running");

    // The chat goes on under it, and a look at the chat doesn't close it.
    talk.does(|chat| {
        chat.prints("done\n");
        chat.store_step();
        chat.end_call();
        chat.words("All is wet.");
        chat.rest();
    });
    let until = json!({"until": {"step": "Ada", "complete": true}});
    let page = script.does("wait", until)["page"].clone();
    assert_eq!(
        (&page["is"], &page["whole"]),
        (&json!("over"), &json!("here"))
    );
    assert_eq!(
        (&page["out"]["is"], &page["out"]["lines"]),
        (&json!("stored"), &json!(4))
    );
    script.does("wait", json!({"until": {"chat": "Ada", "works": false}}));
    let words = state(&mut script, "step")["out"]["words"].clone();
    assert!(
        words.as_str().is_some_and(|words| words.ends_with("done")),
        "{words}"
    );

    let page = script.does(
        "step",
        json!({"fonso": "Ada", "to": "before", "words": 100}),
    );
    assert_eq!(&page["call"], read);
    assert_eq!(page["in"]["path"], "~/garden.md");
    let no = json!({"fonso": "Ada", "to": "before"});
    assert_eq!(script.fails("step", no).0, "no_such_step");
    let page = script.does("step", json!({"fonso": "Ada", "to": "next"}));
    assert_eq!(&page["call"], runs);

    let before = script.transcript.len();
    let page = script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    assert_eq!(page["rows"].as_array().map(Vec::len), Some(4));
    let news = script.transcript[before..].join("\n");
    assert!(
        !news.contains("\"new\":true"),
        "it was open all the time: {news}"
    );
    is_not_shown(&mut script, "step");
    assert_eq!(script.fails("step", of(&json!("m99#cnothing"))).0, "gone");
    script.ends();
}

#[test]
fn of_a_long_output_the_page_says_how_long_it_is() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    talk.does(|chat| {
        chat.run("count", "foreground");
        let lines: String = (1..=30_000).map(|nth| format!("line {nth}\n")).collect();
        chat.prints(&lines);
        chat.store_step();
        chat.end_call();
        chat.rest();
    });
    let mut script = paired(&world, &folder);
    let calls = calls(&mut script);
    script.does(
        "step",
        json!({"fonso": "Ada", "call": calls[0], "words": 13}),
    );
    let until = json!({"until": {"step": "Ada", "complete": true}});
    let page = script.does("wait", until)["page"].clone();
    let bytes: usize = (1..=30_000).map(|nth| format!("line {nth}\n").len()).sum();
    assert_eq!(page["out"]["lines"], 30_000);
    assert_eq!(page["out"]["bytes"], bytes);
    assert_eq!(page["out"]["words"], "line 1\nline 2");
    // Another command in the chat closes it, without being told to.
    script.does("scroll", json!({"fonso": "Ada", "to": "end"}));
    is_not_shown(&mut script, "step");
    script.ends();
}

#[test]
fn hits_are_found_opened_in_the_chat_and_come_back() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    let mut number = 0;
    talk.does(|chat| {
        chat.fill(120, || {
            number += 1;
            if number % 20 == 0 {
                format!("w{number} pumpkin")
            } else {
                format!("w{number}")
            }
        });
        Chat::rest(chat);
    });
    let mut script = paired(&world, &folder);
    let page = script.does("search", json!({"fonso": "Ada", "text": "pumpkin"}));
    // The newest come first, and this computer gives three at a time.
    let hits = |page: &Value| page["hits"].as_array().expect("the hits").len();
    assert_eq!((hits(&page), &page["more"]), (3, &json!(true)));
    // Nobody has asked for words, and only the script has said this one.
    let mut said = script.transcript.iter();
    assert!(!said.any(|line| line.starts_with('<') && line.contains("pumpkin")));
    let page = script.does("search", json!({"fonso": "Ada", "to": "more", "words": 4}));
    assert_eq!((hits(&page), &page["more"]), (6, &json!(false)));
    assert_eq!(page["hits"][5]["words"], "w20 ");
    assert_eq!(page["hits"][5]["length"], 11);
    script.does(
        "wait",
        json!({"until": {"search": "Ada", "complete": true}}),
    );

    let end = script.does("search", json!({"fonso": "Ada", "hit": 5}));
    let page = state(&mut script, "chat");
    let rows = page["rows"].as_array().expect("the rows");
    let row = rows.iter().find(|row| row["key"] == end["row"]);
    assert_eq!(row.expect("it's there")["words"], "w20 pumpkin");
    // The hits are under the chat, as they were.
    let no = json!({"fonso": "Ada", "to": "more"});
    assert_eq!(script.fails("search", no).0, "not_shown");
    let show = json!({"page": "search", "fonso": "Ada"});
    assert_eq!(hits(&script.does("show", show.clone())), 6);
    let no = json!({"fonso": "Ada", "hit": 6});
    assert_eq!(script.fails("search", no).0, "no_such_hit");
    script.does("search", json!({"fonso": "Ada", "hit": 0}));
    // Whoever goes on to the newest messages has done with them.
    script.does("scroll", json!({"fonso": "Ada", "to": "end"}));
    script.does("search", json!({"fonso": "Ada", "text": "no such word"}));
    assert_eq!(hits(&state(&mut script, "search")), 0);
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    is_not_shown(&mut script, "search");
    assert_eq!(script.fails("show", show).0, "not_shown");
    let blank = json!({"fonso": "Ada", "text": " "});
    assert_eq!(script.fails("search", blank).0, "bad_request");
    script.ends();
}
