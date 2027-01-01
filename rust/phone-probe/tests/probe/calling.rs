//! A call up to the provider's answer: through the app's own driver to a computer that notes what a call would cost.

use std::sync::{Arc, Mutex};

use phone_net::fakes::{Offer, Reply};
use serde_json::{Value, json};

use crate::script::Folder;
use crate::talk::{Talk, paired, until};
use crate::world::World;

/// The calls that the computer was asked for, and those that have ended, by their ids.
#[derive(Default)]
struct Calls {
    begun: Vec<String>,
    ended: Vec<String>,
    refuses: bool,
}

fn takes_calls(world: &World) -> Arc<Mutex<Calls>> {
    let computer = &world.computer;
    computer.offers_also(&[
        Offer::Changes("prefrontal", "head_reader.grant"),
        Offer::Changes("prefrontal", "head_reader.end"),
        Offer::Changes("striatum", "route.select"),
        Offer::Reads("colliculus", "realtime.token"),
        Offer::Watches("colliculus", "realtime.watch"),
        Offer::Changes("colliculus", "realtime.call_ended"),
    ]);
    let calls = Arc::new(Mutex::new(Calls::default()));
    let answers = |operation: &str, answer: fn(&mut Calls, &Value) -> Value| {
        let calls = calls.clone();
        computer.answers(operation, move |asked| {
            let body: Value = serde_json::from_slice(&asked.body).expect("it's JSON");
            let mut calls = calls.lock().expect("no test panics here");
            let answer = answer(&mut calls, &body["params"]);
            Reply::Body(json!({ "result": answer }).to_string().into_bytes())
        });
    };
    answers("head_reader.grant", |_, params| {
        json!({ "lease": {
            "agent_id": params["agent_id"], "call_id": params["call_id"], "purpose": "voice_front",
            "lease_id": 1, "ended_at": null, "granted_at": 1, "expires_at": 120_001,
        }})
    });
    answers("head_reader.end", |_, _| json!({ "ended": true }));
    answers("route.select", |calls, _| {
        // A choice of voice without the name of a model is none, so the Fonso can't take a call at the moment.
        let model = if calls.refuses {
            Value::Null
        } else {
            json!("m1")
        };
        json!({ "decision_id": "d1", "expires_at_ms": 1, "engine": {
            "model": model, "module": "colliculus", "provider": "openai", "local": false, "caller_local": false,
        }})
    });
    answers("realtime.token", |calls, params| {
        let id = params["call_id"].as_str().expect("an id");
        calls.begun.push(id.to_owned());
        json!({
            "protocol": "openai_live", "model": "m1", "provider": "openai", "vendor_session_id": "s1",
            "answer_sdp": "v=0\r\nm=audio 9 X 111\r\na=sendrecv\r\n", "expires_at_ms": 1,
        })
    });
    answers("realtime.call_ended", |calls, params| {
        let id = params["call_id"].as_str().expect("an id");
        calls.ended.push(id.to_owned());
        json!({ "call_id": id, "status": "ended" })
    });
    calls
}

#[test]
fn a_call_goes_up_to_the_providers_answer_and_ends_and_only_when_it_may_cost_something() {
    let (world, folder) = Folder::with_world(World::new());
    let _talk = Talk::begins(&world);
    let calls = takes_calls(&world);
    let mut script = paired(&world, &folder);
    let calls_ada = |may: bool| json!({ "fonso": "Ada", "costs_money": may });
    assert_eq!(
        script.fails("call", json!({ "fonso": "Ada" })).0,
        "costs_money"
    );
    assert_eq!(script.fails("call", calls_ada(false)).0, "costs_money");
    assert_eq!(calls.lock().expect("no test panics here").begun.len(), 0);

    let answered = json!({ "answered_by": "openai" });
    assert_eq!(script.does("call", calls_ada(true)), answered);
    until("the computer hears of the end", || {
        let calls = calls.lock().expect("no test panics here");
        calls.begun.len() == 1 && calls.begun == calls.ended
    });
    // Another one is another call.
    assert_eq!(script.does("call", calls_ada(true)), answered);
    until("the second one has its end, too", || {
        let calls = calls.lock().expect("no test panics here");
        calls.ended.len() == 2 && calls.begun == calls.ended && calls.begun[0] != calls.begun[1]
    });

    calls.lock().expect("no test panics here").refuses = true;
    assert_eq!(script.fails("call", calls_ada(true)).0, "not_now");
    assert_eq!(calls.lock().expect("no test panics here").begun.len(), 2);
    script.ends();
}
