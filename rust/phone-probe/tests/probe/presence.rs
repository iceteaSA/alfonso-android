//! What the phone has told a computer about where the person is.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use phone_net::fakes::{Offer, Reply};
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::world::World;

/// Asks until the computer has taken a word with this state and focus.
fn has_taken(script: &mut Script, state: &str, focus: &Value) {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        let told = script.does("presence", json!({}));
        let its = &told["computers"][0];
        if (&its["state"], &its["focus"], &its["heard"]) == (&json!(state), focus, &json!("taken"))
        {
            assert_eq!(its["computer"], "studio");
            assert!(its["age_ms"].as_i64().is_some_and(|age| age >= 0), "{its}");
            return;
        }
        assert!(Instant::now() < end, "{state}: {told}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_script_sees_what_was_told_and_the_computer_has_heard_the_same() {
    let (world, folder) = Folder::with_world(World::new());
    let heard = Arc::new(Mutex::new(Vec::new()));
    let its = heard.clone();
    (world.computer).offers_also(&[Offer::Changes("cingulate", "presence.report")]);
    world.computer.answers("presence.report", move |asked| {
        let body: Value = serde_json::from_slice(&asked.body).unwrap();
        its.lock().unwrap().push(body["params"]["state"].clone());
        let reply = json!({"result": {"device_id": "phone:1", "expires_at_ms": 1}});
        Reply::Body(reply.to_string().into_bytes())
    });
    let (mut script, _) = Script::opens(&folder);
    assert_eq!(script.does("presence", json!({})), json!({"computers": []}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);
    has_taken(&mut script, "active", &Value::Null);
    script.does("show", json!({"page": "chat", "fonso": "Ada"}));
    has_taken(&mut script, "active", &json!("agent-ada"));
    script.does("lock", json!({}));
    has_taken(&mut script, "locked", &Value::Null);
    script.does("back", json!({}));
    script.does("unlock", json!({}));
    has_taken(&mut script, "background", &Value::Null);
    let heard = heard.lock().unwrap().clone();
    assert_eq!(heard, ["active", "active", "locked", "background"]);
    script.ends();
}
