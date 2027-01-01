//! The program is killed in the middle of something and started again with the same folder.

use phone_net::fakes::{Instead, ServiceSeen};
use serde_json::json;

use crate::script::{Folder, Script};
use crate::world::World;

/// Waits until the service was asked at this route.
fn was_asked(world: &World, route: &str) {
    let is_it = |seen: &ServiceSeen| *seen == ServiceSeen::Asked(route.to_owned());
    while !world.service.log().iter().any(is_it) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn killed_while_it_joins_the_lost_answer_comes_with_the_next_join() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    // The service has taken the phone in, and nobody hears of it.
    world.service.instead("device/enroll", Instead::IsLost);
    script.asks("join", world.sign_in());
    was_asked(&world, "device/enroll");
    script.gets_killed();
    let on_the_list = world.service.enrollments();
    assert_eq!(on_the_list.len(), 1);
    let key = json!(on_the_list[0].0.to_hex());

    let (mut script, phone) = Script::opens(&folder);
    assert_eq!(phone["standing"], "new");
    assert_eq!(phone["public_key"], key);
    // It has no token any more, so it can't find out.
    let (code, why) = script.fails("leave", json!({}));
    assert_eq!((code.as_str(), &why["public_key"]), ("maybe_listed", &key));
    // A refused join changes nothing about it.
    let mut wrong = world.sign_in();
    wrong["account_id"] = "somebody-else".into();
    script.fails("join", wrong);
    assert_eq!(script.fails("leave", json!({})).0, "maybe_listed");

    assert_eq!(script.does("join", world.sign_in())["public_key"], key);
    assert_eq!(world.service.enrollments().len(), 1, "it's the same phone");
    script.does("leave", json!({}));
    script.ends();
}

#[test]
fn killed_while_it_waits_for_approval_it_goes_on_waiting() {
    let (world, folder) = Folder::with_world(World::new());
    world.service.wants_approval(true);
    let (mut script, _) = Script::opens(&folder);
    let id = script.asks("join", world.sign_in());
    let code = script.hears(id, "code");
    script.gets_killed();

    let (mut script, phone) = Script::opens(&folder);
    assert_eq!(phone["standing"], "waiting");
    let id = script.asks("join", world.sign_in());
    assert_eq!(script.hears(id, "code"), code, "it's the same request");
    world.service.approves();
    script.end(id).expect("it was approved");
    assert_eq!(world.service.enrollments().len(), 1);
    script.ends();
}

#[test]
fn killed_while_it_pairs_the_old_code_is_over_and_a_new_one_works() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    let id = world.begins_to_pair(&mut script);
    script.hears(id, "words");
    script.gets_killed();
    world.computer.hangs_up();

    let (mut script, phone) = Script::opens(&folder);
    assert_eq!(phone["standing"], "no_computer");
    world.pairs(&mut script);
    script.gets_killed();

    let (mut script, phone) = Script::opens(&folder);
    assert_eq!(phone["standing"], "ready");
    assert_eq!(phone["computers"], json!(["studio"]));
    let until = json!({"fonso": "Ada", "is": "working"});
    script.does("wait", json!({"until": until}));
    script.ends();
}
