//! Off the account, from wherever the phone is.

use phone_net::fakes::Instead;
use serde_json::json;

use crate::script::{Folder, Script};
use crate::world::World;

/// Leaves by itself, and is off the account's list then.
fn leaves(world: &World, script: &mut Script) {
    script.does("leave", json!({}));
    let phones = world.service.enrollments();
    let gone = phones.last().expect("it has joined").0;
    assert!(world.service.has_left(gone));
    let page = script.does("state", json!({"page": "app"}));
    assert_eq!(page["stage"], "signed_out");
    script.does("leave", json!({}));
}

#[test]
fn somebody_else_takes_the_phone_off_while_the_service_doesnt_answer() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    world.service.is_away(true);
    let id = script.asks("leave", json!({}));
    // Removed first: between the two, a quick phone could already ask for its own removal.
    world.service.removes_the_phone();
    world.service.is_away(false);
    script.end(id).expect("it's off the list");
    script.ends();
}

#[test]
fn a_new_phone_is_on_no_list() {
    let folder = Folder::new();
    let (mut script, _) = Script::opens(&folder);
    script.does("leave", json!({}));
    script.ends();
}

#[test]
fn after_a_join_without_a_connection_it_tries_again_until_it_knows() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    world.service.is_away(true);
    let (code, _) = script.fails("join", world.sign_in());
    assert_eq!(code, "no_connection");
    let (code, _) = script.fails("leave", json!({"timeout_ms": 1_500}));
    assert_eq!(code, "not_confirmed");
    let id = script.asks("leave", json!({}));
    world.service.is_away(false);
    // It has to join first.
    script.end(id).expect("it's off the list");
    assert_eq!(world.service.enrollments().len(), 1);
    script.ends();
}

#[test]
fn a_request_that_waits_is_withdrawn_also_in_the_next_run() {
    let (world, folder) = Folder::with_world(World::new());
    world.service.wants_approval(true);
    let (mut script, _) = Script::opens(&folder);
    for is_next_run in [false, true] {
        let join = script.asks("join", world.sign_in());
        script.hears(join, "code");
        if is_next_run {
            script.gets_killed();
            (script, _) = Script::opens(&folder);
        }
        script.does("leave", json!({}));
        if !is_next_run {
            assert_eq!(
                script.end(join).expect_err("it has ended")["code"],
                "leaving"
            );
        }
        let all = world.service.enrollments();
        assert!(all.iter().all(|(_, state)| state == "cancelled"), "{all:?}");
    }
    script.ends();
}

#[test]
fn after_a_failed_pairing_and_in_the_middle_of_one() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    script.fails("pair", json!({"code": "no code"}));
    let pair = world.begins_to_pair(&mut script);
    script.hears(pair, "words");
    leaves(&world, &mut script);
    assert_eq!(
        script.end(pair).expect_err("it has ended")["code"],
        "leaving"
    );
    script.ends();
}

#[test]
fn without_a_connection_nothing_is_lost_and_the_next_run_can_leave() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    world.pairs(&mut script);
    script.does("network", json!({"there": false}));
    world.service.is_away(true);
    let (code, _) = script.fails("leave", json!({"timeout_ms": 1_500}));
    assert_eq!(code, "not_confirmed");
    script.ends();

    world.service.is_away(false);
    let (mut script, phone) = Script::opens(&folder);
    assert_eq!(
        phone["computers"],
        json!(["studio"]),
        "everything is as before"
    );
    leaves(&world, &mut script);
    script.ends();
}

#[test]
fn in_the_back_too() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    script.does("back", json!({}));
    leaves(&world, &mut script);
    script.does("front", json!({}));
    script.ends();
}

const REVIEW: &str = "device/removals/self/challenge";
const REMOVE: &str = "device/removals/self";

#[test]
fn the_probe_does_not_press_a_warned_review() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    world.service.instead(
        REVIEW,
        Instead::WithHeaders(vec![("ck-last-approver".into(), "true".into())]),
    );
    let (code, _) = script.fails("leave", json!({}));
    assert_eq!(code, "last_approver");
    assert_eq!(world.service.own_removal_requests(), (1, vec![]));
    script.ends();
}

#[test]
fn after_a_spent_review_the_probe_leaves_the_next_review_unpressed() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    world
        .service
        .instead(REMOVE, Instead::refuses(409, "challenge_expired"));
    let (code, why) = script.fails("leave", json!({}));
    assert_eq!(code, "not_confirmed");
    assert_eq!(why["reason"], "review_changed");
    assert_eq!(world.service.own_removal_requests().1.len(), 1);
    assert!(!world.service.has_left(world.service.enrollments()[0].0));
    script.ends();
}

#[test]
fn after_a_lost_answer_the_probe_does_not_press_again() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    world.service.instead(REMOVE, Instead::NeverArrives);
    world.service.instead(REMOVE, Instead::NeverArrives);
    let (code, _) = script.fails("leave", json!({"timeout_ms": 30_000}));
    assert_eq!(code, "not_confirmed");
    let (challenges, bodies) = world.service.own_removal_requests();
    assert_eq!(challenges, 2);
    assert_eq!(bodies.len(), 2);
    assert_eq!(bodies[0], bodies[1], "only the SDK repeated the request");
    assert!(!world.service.has_left(world.service.enrollments()[0].0));
    script.ends();
}
