//! Moving a Fonso to another computer, the whole way: the program, the feature, the store, the driver and a computer.

use std::time::Duration;

use serde_json::json;

use crate::script::{Folder, Script};
use crate::world::{HOME_PC, World};

#[test]
fn a_script_moves_a_fonso_and_stops_it() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_moves();
    let mut script = Script::starts(&folder);
    script.does("open", json!({"folder": folder.path(), "check": "yes"}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);

    // The computer was paired by its code, which names no id. Its first hello does, and until that is kept, nobody knows which row is its own.
    let list = json!({"fonso": "Ada", "do": "list"});
    let mut tries = 0;
    let page = loop {
        let id = script.asks("move", list.clone());
        match script.end(id) {
            Ok(page) => break page,
            Err(why) => assert_eq!(why["code"], "failed"),
        }
        tries += 1;
        assert!(tries < 50, "{}", script.transcript());
        std::thread::sleep(Duration::from_millis(100));
    };
    let computers = page["computers"].as_array().expect("a list");
    assert_eq!(computers.len(), 1, "its own computer isn't among them");
    let its = &computers[0];
    assert_eq!(
        (&its["name"], &its["out_of_reach"], &page["picked"]),
        (&json!("home-pc"), &json!("not_paired"), &json!(HOME_PC))
    );

    let start = |to: &str| json!({"fonso": "Ada", "do": "start", "to": to});
    assert_eq!(script.fails("move", start("attic")).0, "no_such_computer");
    let (code, why) = script.fails("move", start("home-pc"));
    assert_eq!(
        (&*code, &why["page"]["start"]["is"]),
        ("declined", &json!("refused"))
    );
    let page = script.does("move", start("home-pc"));
    assert_eq!(
        (&page["move"]["is"], &page["move"]["to"]),
        (&json!("moves"), &json!("home-pc"))
    );
    assert_eq!(script.fails("move", list).0, "moves_already");

    let page = script.does("move", json!({"fonso": "Ada", "do": "stop"}));
    assert_eq!(
        (&page["move"]["is"], &page["move"]["why"]),
        (&json!("stopped"), &json!("by_person"))
    );
    script.ends();
    assert_eq!(world.count("agent.move"), 2);
    assert_eq!(world.count("agent.move_abort"), 1);
}
