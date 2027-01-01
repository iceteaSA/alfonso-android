//! Making a room, and changing who is in it.

use std::sync::{Arc, Mutex};

use phone_net::fakes::{BEHIND, CHATS, Offer, Reply};
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::world::{OFFERS, World};

const ROOMS: [Offer; 5] = [
    Offer::Changes("prefrontal", "rooms.create"),
    Offer::Changes("prefrontal", "rooms.invite"),
    Offer::Changes("prefrontal", "rooms.remove"),
    Offer::Changes("prefrontal", "rooms.leave"),
    Offer::Changes("prefrontal", "rooms.adjourn"),
];

/// The computer takes every change of a room, and notes it.
fn takes_rooms(world: &World) -> Arc<Mutex<Vec<(&'static str, Value)>>> {
    let all = [&OFFERS[..], &CHATS[..], &BEHIND[..], &ROOMS[..]].concat();
    world.computer.offers(&all);
    let taken = Arc::new(Mutex::new(Vec::new()));
    for offer in ROOMS {
        let Offer::Changes(_, operation) = offer else {
            continue;
        };
        let taken = taken.clone();
        world.computer.answers(operation, move |asked| {
            let mut body: Value = serde_json::from_slice(&asked.body).unwrap();
            let mut params = body["params"].take();
            let id = params.as_object_mut().unwrap().remove("sendId");
            assert!(id.is_some_and(|id| id.is_string()), "a repeat needs its id");
            let is_new = params.get("roomId").is_none();
            let mut taken = taken.lock().unwrap();
            taken.push((operation, params));
            if is_new && taken.len() == 1 {
                let detail = json!({"retry_after_ms": 1_000});
                return Reply::Refused("invalid_state", detail);
            }
            let state = if is_new { "sending" } else { "committed" };
            let receipt = json!({"roomId": "rm_7", "eventId": "ev_1", "state": state});
            Reply::Body(json!({ "result": receipt }).to_string().into_bytes())
        });
    }
    taken
}

#[test]
fn a_room_is_made_changed_and_ended() {
    let (world, folder) = Folder::with_world(World::new());
    let taken = takes_rooms(&world);
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    world.pairs(&mut script);

    let new = json!({"title": "Release planning", "fonsos": ["Ada"], "open": true});
    // The hub isn't there yet. The refusal comes at once, and nothing goes a second time.
    let (code, _) = script.fails("make_room", new.clone());
    assert_eq!(code, "invalid_state");
    assert_eq!(taken.lock().unwrap().len(), 1);
    let made = script.does("make_room", new);
    assert_eq!(made, json!({"room": "rm_7", "finished": false}));

    let room = json!({"room": "rm_7", "computer": "studio"});
    let ada = json!({"room": "rm_7", "fonso": "agent-ada"});
    let done = json!({"room": "rm_7", "finished": true});
    assert_eq!(script.does("invite", ada.clone()), done);
    assert_eq!(script.does("remove", ada), done);
    assert_eq!(script.does("leave_room", room.clone()), done);
    assert_eq!(script.does("end_room", room), done);
    let (code, _) = script.fails("end_room", json!({"room": "rm_7", "computer": "attic"}));
    assert_eq!(code, "which_computer");
    let (code, _) = script.fails("repair_room", json!({"room": "rm_7"}));
    assert_eq!(code, "unknown_op");

    let ada = json!({"agent_id": "agent-ada"});
    let new = json!({"title": "Release planning", "join_policy": "open", "invitees": [ada]});
    let expected = [
        ("rooms.create", new.clone()),
        ("rooms.create", new),
        ("rooms.invite", json!({"roomId": "rm_7", "invitee": ada})),
        ("rooms.remove", json!({"roomId": "rm_7", "member": ada})),
        ("rooms.leave", json!({"roomId": "rm_7"})),
        ("rooms.adjourn", json!({"roomId": "rm_7"})),
    ];
    assert_eq!(taken.lock().unwrap()[..], expected);
    script.ends();
}
