//! The chat of a Fonso: reading it, writing into it, going somewhere, and opening what it names.

use phone_core::phone_chat::fakes::{Chat, ToAWish};
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::talk::{Talk, file, paired, photo, read, until as until_so};
use crate::world::{PAGE, World};

/// The words of all rows of a page in their order, for a page that has words.
fn words(page: &Value) -> Vec<&str> {
    let rows = page["rows"].as_array().expect("the rows").iter();
    let rows = rows.filter(|row| row["kind"] != "now");
    rows.map(|row| row["words"].as_str().unwrap_or_default())
        .collect()
}

fn state(script: &mut Script) -> Value {
    script.does(
        "state",
        json!({"page": "chat", "fonso": "Ada", "words": 100}),
    )
}

fn waits(script: &mut Script, until: Value) -> Value {
    script.does("wait", json!({ "until": until }))
}

/// How the message of this command has stood so far, up to this.
fn stands(script: &mut Script, write: u64, is: &str) -> String {
    loop {
        let message = script.hears(write, "message");
        if message["is"] == is {
            return message["id"].as_str().expect("an id").to_owned();
        }
    }
}

#[test]
fn a_chat_opens_and_says_with_each_word_only_the_word() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    talk.does(|chat| {
        chat.person("What grows in the garden?");
        chat.words("Sunflowers and beans.");
        chat.rest();
    });
    let mut script = paired(&world, &folder);
    // Pairing shows random words to compare, and "garden" can be one of them.
    let paired = script.transcript.len();
    let chat = json!({"page": "chat", "fonso": "Ada"});
    let code = script.fails("state", chat.clone()).0;
    assert_eq!(code, "not_shown");
    script.does("show", chat);
    waits(&mut script, json!({"chat": "Ada", "complete": true}));
    // Nobody has asked for words.
    let page = script.does("state", json!({"page": "chat", "fonso": "Ada"}));
    assert_eq!(page["rows"][0]["kind"], "person");
    assert_eq!(page["rows"][0]["length"], 25);
    assert_eq!(page["rows"][1]["kind"], "words");
    let all = script.transcript[paired..].join("\n");
    assert!(!all.contains("garden") && !all.contains("Sunflowers"));
    assert_eq!(
        words(&state(&mut script)),
        ["What grows in the garden?", "Sunflowers and beans."]
    );

    script.does(
        "show",
        json!({"page": "chat", "fonso": "Ada", "words": 100}),
    );
    talk.does(|chat| chat.person("And what else?"));
    // A word is on the page as soon as it has an end.
    talk.does(|chat| chat.words("Some "));
    waits(&mut script, json!({"chat": "Ada", "works": true}));
    waits(&mut script, json!({"chat": "Ada", "shows": "Some"}));
    let before = script.transcript.len();
    talk.does(|chat| chat.words("pumpkins, too. "));
    let until = json!({"chat": "Ada", "shows": "pumpkins, too.", "kind": "words"});
    waits(&mut script, until);
    let news = script.transcript[before..].join("\n");
    assert!(news.contains("\"grows\""), "{news}");
    assert!(!news[..news.find("\"ok\"").expect("the end")].contains("Sunflowers"));
    talk.does(Chat::rest);
    waits(&mut script, json!({"chat": "Ada", "works": false}));

    script.does("show", json!({"page": "home"}));
    let code = script
        .fails("state", json!({"page": "chat", "fonso": "Ada"}))
        .0;
    assert_eq!(code, "not_shown");
    script.ends();
}

/// The stop names its reply, so it ends this one, and never the next.
#[test]
fn a_reply_is_stopped_and_what_was_said_stays() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    let mut script = paired(&world, &folder);
    let ada = json!({"fonso": "Ada"});
    let show = json!({"page": "chat", "fonso": "Ada", "words": 100});
    script.does("show", show);
    talk.does(|chat| chat.person("Tell me about beans."));
    talk.does(|chat| chat.words("Beans are "));
    waits(&mut script, json!({"chat": "Ada", "shows": "Beans"}));
    assert_eq!(state(&mut script)["facts"]["stops"], true);
    let end = script.does("stop", ada.clone());
    assert_eq!(end, json!({"was_running": true}));
    talk.does(|chat| assert!(!chat.busy));
    waits(&mut script, json!({"chat": "Ada", "works": false}));
    assert_eq!(state(&mut script)["facts"]["stops"], false);
    assert_eq!(words(&state(&mut script))[0], "Tell me about beans.");
    assert_eq!(script.fails("stop", ada).0, "nothing_to_stop");
    script.ends();
}

#[test]
fn two_messages_at_once_go_with_their_own_files_and_arrive_in_their_places() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    let mut script = paired(&world, &folder);
    let (path, bytes) = photo(&folder, 1, 300_000);
    let plan = file(&folder, "plan.txt", b"Beans to the left");
    let one = json!({"fonso": "Ada", "text": "Here is the garden", "files": [path, plan]});
    let one = script.asks("write", one);
    let other = script.asks(
        "write",
        json!({"fonso": "Ada", "text": "What do you think?"}),
    );
    stands(&mut script, one, "taken");
    stands(&mut script, other, "taken");
    let got = talk.got();
    assert_eq!(got[0].0, "Here is the garden");
    assert_eq!(got[0].1, [bytes, b"Beans to the left".to_vec()]);
    assert_eq!(got[1], ("What do you think?".to_owned(), Vec::new()));
    // The computer has them, and Ada doesn't yet.
    let not_yet = json!({"until": {"chat": "Ada", "works": false}, "timeout_ms": 5_000});
    assert_eq!(script.fails("wait", not_yet).0, "timeout");

    talk.does(Chat::takes_the_next);
    let end = script.end(one).expect("it has arrived");
    talk.takes_and_replies("It looks fine.");
    let end = (end, script.end(other).expect("it has arrived"));
    waits(&mut script, json!({"chat": "Ada", "works": false}));
    let page = state(&mut script);
    assert_eq!(
        words(&page),
        ["Here is the garden", "What do you think?", "It looks fine."]
    );
    assert_eq!(page["rows"][0]["key"], end.0["row"]);
    assert_eq!(page["rows"][1]["key"], end.1["row"]);
    assert_eq!(page["rows"][0]["files"][0]["name"], "photo 1.png");
    let missing = json!({"fonso": "Ada", "text": "x", "files": [plan, "/not/there"]});
    let (code, why) = script.fails("write", missing);
    assert_eq!(
        (code.as_str(), &why["number"]),
        ("cannot_read_file", &json!(1))
    );
    script.ends();
}

#[test]
fn a_refused_message_can_go_again_or_be_taken_back_or_deleted() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    let mut script = paired(&world, &folder);
    let is_refused = |script: &mut Script, text: &str| {
        talk.does(|chat| chat.sends.refuses_next = true);
        let (path, _) = photo(&folder, 1, 1_000);
        let write = json!({"fonso": "Ada", "text": text, "files": [path]});
        let (code, why) = script.fails("write", write);
        assert_eq!((code.as_str(), &why["why"]), ("stopped", &json!("paused")));
        why["message_id"].as_str().expect("its id").to_owned()
    };
    let of = |message: &str| json!({"fonso": "Ada", "message": message});

    let first = is_refused(&mut script, "one");
    let page = state(&mut script);
    let can = json!(["take_back", "send_again", "delete"]);
    assert_eq!(page["rows"][0]["can"], can);
    let again = script.asks("send_again", of(&first));
    stands(&mut script, again, "taken");
    assert_eq!(script.fails("delete", of(&first)).0, "not_offered");
    talk.does(Chat::takes_the_next);
    script.end(again).expect("it has arrived");
    talk.does(Chat::rest);

    let second = is_refused(&mut script, "two");
    script.does("delete", of(&second));
    let third = is_refused(&mut script, "three");
    script.does("take_back", of(&third));
    assert_eq!(script.fails("delete", of(&third)).0, "no_such_message");
    // The words and the photo of the last one are in the field again. The next message goes without them.
    let write = script.asks("write", json!({"fonso": "Ada", "text": "four"}));
    stands(&mut script, write, "taken");
    assert_eq!(talk.got().last(), Some(&("four".to_owned(), Vec::new())));
    talk.does(Chat::takes_the_next);
    script.end(write).expect("it has arrived");
    assert_eq!(words(&state(&mut script)), ["one", "four"]);
    script.ends();
}

#[test]
fn a_refused_message_of_another_device_can_only_be_taken_back() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    talk.does(|chat| {
        let sent = json!({"clientMessageId": "tablet-1", "text": "From the tablet"});
        chat.takes(&sent);
        chat.gives_up();
    });
    let mut script = paired(&world, &folder);
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    let until = json!({"chat": "Ada", "message": "tablet-1", "is": "stopped"});
    let page = waits(&mut script, until);
    assert_eq!(page["page"]["rows"][0]["can"], json!(["take_back"]));
    let of = json!({"fonso": "Ada", "message": "tablet-1"});
    assert_eq!(script.fails("send_again", of.clone()).0, "not_offered");
    script.does("take_back", of);
    let is_told = || talk.does(|chat| chat.sends.waiting.is_empty());
    until_so("the computer hears of it", is_told);
    script.ends();
}

/// Ada works, and messages wait for her that her computer can give back.
#[test]
fn a_message_that_waits_is_taken_back_or_deleted_before_ada_has_it() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    talk.does(|chat| chat.gives_back = true);
    let mut script = paired(&world, &folder);
    let of = |message: &str| json!({"fonso": "Ada", "message": message});
    let waits_there = |script: &mut Script, text: &str| {
        let (path, _) = photo(&folder, 1, 1_000);
        let write = json!({"fonso": "Ada", "text": text, "files": [path]});
        let write = script.asks("write", write);
        let message = stands(script, write, "taken");
        until_so("the page offers it", || {
            let page = script.does("state", json!({"page": "chat", "fonso": "Ada"}));
            page["rows"][0]["can"] == json!(["take_back", "delete"])
        });
        (write, message)
    };

    let (write, first) = waits_there(&mut script, "one");
    script.does("take_back", of(&first));
    let why = script.end(write).expect_err("it never arrives");
    assert!(
        ["stopped", "gone"].iter().any(|code| why["code"] == *code),
        "{why}"
    );
    let (write, second) = waits_there(&mut script, "two");
    script.does("delete", of(&second));
    let why = script.end(write).expect_err("it never arrives");
    assert_eq!(why["code"], "gone");
    talk.does(|chat| assert!(chat.sends.waiting.is_empty()));

    // Once the answer is that it goes on waiting, and once Ada is faster.
    let (write, third) = waits_there(&mut script, "three");
    talk.does(|chat| {
        chat.sends
            .to_wishes
            .push_back(ToAWish::Stays("unavailable"))
    });
    assert_eq!(script.fails("take_back", of(&third)).0, "not_taken_back");
    talk.does(Chat::takes_the_next);
    script.end(write).expect("it has arrived");
    assert_eq!(words(&state(&mut script)), ["three"]);
    script.ends();
}

#[test]
fn a_waiting_message_of_another_device_can_only_be_deleted() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    talk.does(|chat| {
        chat.gives_back = true;
        let sent = json!({"clientMessageId": "tablet-1", "text": "From the tablet"});
        chat.takes(&sent);
        let unavailable = ToAWish::Stays("unavailable");
        chat.sends.to_wishes.push_back(unavailable);
    });
    let mut script = paired(&world, &folder);
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    let page = waits(&mut script, json!({"chat": "Ada", "complete": true}));
    assert_eq!(page["page"]["rows"][0]["can"], json!(["delete"]));
    let of = json!({"fonso": "Ada", "message": "tablet-1"});
    assert_eq!(script.fails("take_back", of.clone()).0, "not_offered");
    assert_eq!(script.fails("delete", of.clone()).0, "still_waits");
    let page = script.does("state", json!({"page": "chat", "fonso": "Ada"}));
    assert_eq!(page["rows"][0]["stays"], "still_waits");
    script.does("delete", of);
    talk.does(|chat| assert!(chat.sends.waiting.is_empty()));
    script.ends();
}

#[test]
fn a_reply_goes_on_after_the_connection_was_lost_in_its_middle() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    let mut script = paired(&world, &folder);
    script.does("show", json!({"page": "chat", "fonso": "Ada", "words": 50}));
    talk.does(|chat| chat.person("Tell me something"));
    talk.does(|chat| chat.words("Once upon a time "));
    waits(&mut script, json!({"chat": "Ada", "shows": "Once upon"}));
    world.computer.breaks();
    // Without the connection the page shows no work. That doesn't mean that Ada has stopped.
    let stopped = json!({"until": {"chat": "Ada", "works": false}, "timeout_ms": 5_000});
    assert_eq!(script.fails("wait", stopped).0, "timeout");
    talk.does(|chat| chat.words("there was a garden."));
    talk.does(Chat::rest);
    waits(&mut script, json!({"chat": "Ada", "shows": "a garden."}));
    waits(&mut script, json!({"chat": "Ada", "works": false}));
    let whole = "Once upon a time there was a garden.";
    assert_eq!(words(&state(&mut script)), ["Tell me something", whole]);
    script.ends();
}

#[test]
fn killed_after_the_tap_a_message_goes_all_the_same_and_once() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    let mut script = paired(&world, &folder);
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    waits(&mut script, json!({"chat": "Ada", "complete": true}));
    // Nobody takes it.
    world.computer.is_mute(true);
    world.computer.breaks();
    let write = script.asks("write", json!({"fonso": "Ada", "text": "Are you there?"}));
    let waiting = stands(&mut script, write, "on_its_way");
    script.gets_killed();
    world.computer.is_mute(false);

    let (mut script, _) = Script::opens(&folder);
    until_so("it comes", || !talk.got().is_empty());
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    let is = |is: &str| json!({"chat": "Ada", "message": waiting, "is": is});
    waits(&mut script, is("taken"));
    // Killed once more, before Ada has it.
    script.gets_killed();
    talk.takes_and_replies("Yes.");

    let (mut script, _) = Script::opens(&folder);
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    waits(&mut script, is("arrived"));
    waits(&mut script, json!({"chat": "Ada", "shows": "Yes."}));
    assert_eq!(words(&state(&mut script)), ["Are you there?", "Yes."]);
    assert_eq!(talk.got().len(), 1);
    script.ends();
}

#[test]
fn a_long_chat_is_read_where_somebody_goes() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    let mut number = 0;
    talk.does(|chat| {
        chat.fill(200, || {
            number += 1;
            format!("w{number}")
        });
    });
    let mut script = paired(&world, &folder);
    script.does("show", json!({"page": "chat", "fonso": "Ada", "words": 9}));
    let page = waits(&mut script, json!({"chat": "Ada", "complete": true}));
    let first = |page: &Value| words(page)[0][1..].parse::<u32>().expect("a number");
    let newest = first(&page["page"]);
    assert!(newest > 1);
    assert_eq!(page["page"]["facts"]["below"], "whole");

    let end = script.does("scroll", json!({"fonso": "Ada", "to": "older"}));
    assert!(end["new_rows"].as_u64() > Some(0), "{end}");
    let older = first(&state(&mut script));
    assert!(older < newest);

    // The computer's names for its messages begin with an m here.
    let end = script.does("go_to", json!({"fonso": "Ada", "message": "m20"}));
    let page = state(&mut script);
    let rows = page["rows"].as_array().expect("the rows");
    let row = rows.iter().find(|row| row["key"] == end["row"]);
    assert_eq!(row.expect("it's there")["words"], "w20");
    let code = script
        .fails("go_to", json!({"fonso": "Ada", "message": "m999"}))
        .0;
    assert_eq!(code, "gone");
    while script.does("scroll", json!({"fonso": "Ada", "to": "older"}))["above"] != "whole" {}
    assert_eq!(first(&state(&mut script)), 1);
    script.does("go_to", json!({"fonso": "Ada", "row": end["row"]}));
    let no = json!({"fonso": "Ada", "row": "nothing"});
    assert_eq!(script.fails("go_to", no).0, "no_such_row");
    let more = script.does("scroll", json!({"fonso": "Ada", "to": "newer"}));
    assert!(more["new_rows"].as_u64() > Some(0), "{more}");

    let end = script.does("scroll", json!({"fonso": "Ada", "to": "end"}));
    assert_eq!(end["below"], "whole");
    assert_eq!(words(&state(&mut script)).last(), Some(&"w200"));
    script.ends();
}

#[test]
fn another_level_shows_the_work_call_by_call() {
    let (world, folder) = Folder::with_world(World::new());
    let talk = Talk::begins(&world);
    talk.does(|chat| {
        chat.person("Look around");
        chat.call("/home/ada/garden.md");
        chat.call("/home/ada/kitchen.md");
        chat.words("I have seen it.");
        chat.rest();
    });
    let mut script = paired(&world, &folder);
    let show = json!({"page": "chat", "fonso": "Ada", "level": "conversation"});
    script.does("show", show);
    waits(&mut script, json!({"chat": "Ada", "complete": true}));
    let mut kinds = |level: &str| -> Vec<String> {
        let page = script.does("level", json!({"fonso": "Ada", "level": level}));
        let rows = page["rows"].as_array().expect("the rows").iter();
        rows.map(|row| row["kind"].as_str().expect("a word").to_owned())
            .collect()
    };
    assert_eq!(kinds("conversation"), ["person", "words"]);
    assert_eq!(kinds("activity"), ["person", "stretch", "words"]);
    assert_eq!(kinds("everything"), ["person", "call", "call", "words"]);
    script.ends();
}

#[test]
fn what_a_row_names_opens_with_its_bytes() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_a_page();
    let talk = Talk::begins(&world);
    talk.does(|chat| {
        let text = format!(
            "[numbers]({PAGE}:1), [picture](art_00000001), [web](https://example.org) and [no](x)"
        );
        chat.words(&text);
        chat.rest();
        let media = json!([{
            "kind": "image", "artifact": "art_00000001", "name": "bed.png", "mime": "image/png",
        }]);
        let say = json!([{"type": "message", "text": "Look", "media": media, "partIndex": 0, "partKey": "0"}]);
        chat.message("assistant", say);
    });
    let mut script = paired(&world, &folder);
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    let page = waits(&mut script, json!({"chat": "Ada", "complete": true}));
    let rows = page["page"]["rows"].as_array().expect("the rows").clone();
    assert!(
        !page.to_string().contains(PAGE),
        "nobody has asked for paths"
    );
    let key = |kind: &str| {
        let row = rows.iter().find(|row| {
            row["kind"] == kind && row["names"].as_array().is_some_and(|its| !its.is_empty())
        });
        row.unwrap_or_else(|| panic!("no {kind}: {rows:#?}"))["key"].clone()
    };
    let (text, picture) = (key("words"), key("pictures"));
    let of = |row: &Value, number: u32| json!({"fonso": "Ada", "row": row, "number": number});

    let file = script.does("document", of(&text, 0));
    assert_eq!(file["kind"], "text");
    assert_eq!(read(&file), b"<p>Numbers</p>");
    // Nobody has to go back to the chat first.
    let artifact = script.does("document", of(&text, 1));
    let same = script.does("document", of(&picture, 0));
    assert_eq!(artifact["kind"], "picture");
    assert_eq!(read(&artifact), read(&same));
    // A link that leads nowhere is only words for a person, so the row doesn't name it.
    for (number, code) in [(2, "on_the_web"), (3, "no_such_name")] {
        assert_eq!(script.fails("document", of(&text, number)).0, code);
    }
    let gone = json!({"fonso": "Ada", "row": "nothing"});
    assert_eq!(script.fails("document", gone).0, "no_such_row");
    talk.does(|chat| chat.words("Goodbye "));
    waits(&mut script, json!({"chat": "Ada", "shows": "Goodbye"}));
    script.ends();
}
