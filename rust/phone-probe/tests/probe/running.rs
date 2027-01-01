//! The commands with "/" of a chat: the list, a preview, and a run that happens once.

use std::sync::{Arc, Mutex};

use phone_net::fakes::{Asked, CHATS, Offer, Reply};
use serde_json::{Value, json};

use crate::script::Folder;
use crate::talk::{Talk, paired};
use crate::world::{OFFERS, World};

const COMMANDS: [Offer; 3] = [
    Offer::Reads("occipital", "commands.list"),
    Offer::Reads("occipital", "commands.preview"),
    Offer::Changes("occipital", "commands.run"),
];

fn params(asked: &Asked) -> Value {
    let body: Value = serde_json::from_slice(&asked.body).expect("it's JSON");
    body["params"].clone()
}

fn body(of: Value) -> Reply {
    Reply::Body(json!({ "result": of }).to_string().into_bytes())
}

/// The computer has two commands for Ada's chat. Returns the runs that have reached it.
fn has_commands(world: &World) -> Arc<Mutex<Vec<Value>>> {
    let computer = &world.computer;
    computer.offers(&[&OFFERS[..], &CHATS[..], &COMMANDS[..]].concat());
    computer.answers("session.details", |asked| {
        let params = params(asked);
        assert_eq!(params["commandSubject"], true);
        body(json!({"subject": {"runner": "opencode", "harness": params["harness"], "session": params["session"]}}))
    });
    let one = |id: &str, title: &str, effect: &str| {
        json!({"module": "garden", "command": {
            "id": id, "title": title, "summary": "Opens the tap.", "subject": "session",
            "args": [{"key": "beds", "kind": "number", "label": "Beds", "default": 3}],
            "effects": [effect], "run": {}}})
    };
    let list = json!({"commands": [one("water", "Water the garden", "destroys"), one("look", "Look at it", "read")]});
    computer.answers("commands.list", move |_| body(list.clone()));
    computer.answers("commands.preview", |asked| {
        let beds = params(asked)["args"]["beds"].as_i64().unwrap_or(3);
        body(json!({"version": format!("v{beds}"), "available": true, "facts": [{"label": "Beds", "value": beds}]}))
    });
    let runs = Arc::new(Mutex::new(Vec::new()));
    let its = runs.clone();
    computer.answers("commands.run", move |asked| {
        its.lock()
            .expect("no test has panicked")
            .push(params(asked));
        body(json!({"outcome": "applied", "facts": [{"label": "Watered", "value": 5}]}))
    });
    runs
}

#[test]
fn a_script_lists_previews_and_runs_a_command() {
    let (world, folder) = Folder::with_world(World::new());
    let _talk = Talk::begins(&world);
    let runs = has_commands(&world);
    let mut script = paired(&world, &folder);
    let all = script.does("commands", json!({"fonso": "Ada"}));
    assert_eq!(all["commands"].as_array().expect("a list").len(), 2);
    let found = script.does("commands", json!({"fonso": "Ada", "find": "water"}));
    assert_eq!(found["commands"][0]["command"], "water");

    let five = json!({"fonso": "Ada", "command": "water", "values": {"beds": 5}});
    let preview = script.does("preview", five.clone());
    assert_eq!(preview["facts"][0]["text"], "5");
    assert_eq!(preview["run"], json!({"held": true, "checked": true}));
    assert!(runs.lock().expect("no test has panicked").is_empty());

    let id = script.asks("run", five);
    assert_eq!(script.hears(id, "preview")["values"][0]["value"], "5");
    let end = script.end(id).expect("it runs");
    assert_eq!(
        (&end["how"], &end["facts"][0]["text"]),
        (&json!("applied"), &json!("5"))
    );
    let ran = runs.lock().expect("no test has panicked").clone();
    assert_eq!(ran.len(), 1);
    assert_eq!(
        (&ran[0]["preview_version"], &ran[0]["args"]),
        (&json!("v5"), &json!({"beds": 5}))
    );

    let look = json!({"fonso": "Ada", "command": "look"});
    assert_eq!(script.does("preview", look.clone())["run"], Value::Null);
    assert_eq!(script.fails("run", look).0, "only_a_preview");
    let nothing = json!({"fonso": "Ada", "command": "burn"});
    assert_eq!(script.fails("preview", nothing).0, "no_such_command");
    let odd = json!({"fonso": "Ada", "command": "water", "values": {"trees": 5}});
    assert_eq!(script.fails("run", odd).0, "no_such_value");
    script.ends();
}
