//! The whole first day, and what can go wrong on it.

use serde_json::json;

use crate::script::{Folder, Script};
use crate::world::World;

#[test]
fn an_alternate_service_requires_both_trust_files() {
    let world = World::new();
    let folder = Folder::new();
    let (mut script, _) = Script::opens(&folder);
    assert_eq!(
        script.fails("join", world.sign_in()).0,
        "account_key_trust_required"
    );
    assert!(world.service.account_key_requests().is_empty());
    script.ends();
}

#[test]
fn an_unproven_key_is_not_a_lost_connection() {
    let (world, folder) = Folder::with_world(World::new());
    world
        .service
        .presents_certificate(phone_net::fakes::Certificate::Missing);
    let (mut script, _) = Script::opens(&folder);
    assert_eq!(
        script.fails("join", world.sign_in()).0,
        "account_key_unproven"
    );
    script.ends();
}

#[test]
fn from_an_empty_folder_to_the_home_page_and_off_the_account() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_a_question();
    let (mut script, phone) = Script::opens(&folder);
    assert_eq!(phone["standing"], "new");
    assert_eq!(phone["public_key"], json!(null));

    let sign_in = world.sign_in();
    let joined = script.does("join", sign_in.clone());
    let key = joined["public_key"].as_str().expect("a key").to_owned();
    assert_eq!(world.service.enrollments()[0].0.to_hex(), key);

    let paired = world.pairs(&mut script);
    assert_eq!(paired["computer"], "studio");
    // No Android holds its keys.
    assert_eq!(paired["proof_accepted"], false);

    let until = json!({"computer": "studio", "stands": "answering"});
    script.does("wait", json!({"page": "home", "until": until}));
    let until = json!({"fonso": "Ada", "is": "working"});
    let page = script.does("wait", json!({"page": "home", "until": until}));
    assert_eq!(page["page"]["fonsos"][0]["says"], "Says hello");
    script.does("wait", json!({"page": "bell", "until": {"questions": 1}}));
    let bell = script.does("state", json!({"page": "bell"}));
    assert_eq!(bell["rows"][0]["id"], "ask_1");
    let ada = script.does("show", json!({"page": "fonso", "fonso": "Ada"}));
    assert_eq!(ada["needs"][0]["words"], "Where shall I put the example?");

    script.does("leave", json!({}));
    let page = script.does("state", json!({"page": "app"}));
    // The first page says afterwards what was lost with it, and that it wasn't somebody else who has done it.
    assert_eq!(page["signed_out"], "by_the_person");
    for line in &script.transcript {
        println!("{line}");
    }
    script.ends();

    let (script, phone) = Script::opens(&folder);
    assert_eq!(phone["standing"], "new");
    assert_eq!(phone["public_key"], json!(null));
    script.ends();

    // The app's record is there, and no secret is in it.
    let log = std::fs::read_to_string(folder.log()).expect("the log was written");
    assert!(log.contains(" net: ") && log.contains(" core: "), "{log}");
    for secret in ["account_token", "signin_context", "account_id"] {
        let secret = sign_in[secret].as_str().expect("a text");
        assert!(!log.contains(secret), "{secret} is in {log}");
    }
    for secret in [
        key.as_str(),
        "ckpair:",
        "Ada",
        "studio",
        "Says hello",
        "127.0.0.1",
    ] {
        assert!(!log.contains(secret), "{secret} is in {log}");
    }
}

#[test]
fn a_wrong_code_is_refused_and_a_right_one_works_afterwards() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    let (code, _) = script.fails("pair", json!({"code": "ckpair:1/x"}));
    assert_eq!(code, "not_joined");
    script.does("join", world.sign_in());
    let (code, why) = script.fails("pair", json!({"code": "ckpair:1/x"}));
    assert_eq!(code, "not_a_pairing_code");
    assert!(!why.to_string().contains("ckpair"));

    // Somebody types other words on the computer.
    let id = world.begins_to_pair(&mut script);
    script.hears(id, "words");
    world.computer.declines();
    assert_eq!(
        script.end(id).expect_err("it was declined")["code"],
        "declined"
    );

    // The computer accepted something, and the person says that it wasn't theirs.
    let id = world.begins_to_pair(&mut script);
    script.hears(id, "words");
    let confirm = script.asks("pair_confirm", json!({"pair": id, "accepted": false}));
    world.computer.grants();
    script.end(confirm).expect("it was asked");
    assert_eq!(
        script.end(id).expect_err("nothing is saved")["code"],
        "not_confirmed"
    );

    world.pairs(&mut script);
    script.ends();
}

#[test]
fn a_computer_that_is_gone_is_told_and_found_again() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    world.computer.is_off();
    let id = world.begins_to_pair(&mut script);
    let why = script.end(id).expect_err("nobody is there");
    assert_eq!(why["code"], "computer_offline");

    world.computer.is_on();
    world.pairs(&mut script);
    let stands = |stands: &str| json!({"until": {"computer": "studio", "stands": stands}});
    script.does("wait", stands("answering"));
    let until = json!({"fonso": "Ada", "is": "working"});
    script.does("wait", json!({"until": until}));
    world.computer.is_off();
    script.does("wait", stands("not_answering"));

    // A condition that never comes ends with the page as it is.
    let mut never = stands("answering");
    never["timeout_ms"] = 300.into();
    let (code, why) = script.fails("wait", never);
    assert_eq!(code, "timeout");
    assert_eq!(why["page"]["fonsos"][0]["computer_stands"], "not_answering");
    script.ends();
}

/// The code has no address that this phone can reach, and the script names none either.
#[test]
fn a_computer_in_another_network_is_paired_and_found_over_the_account() {
    let (world, folder) = Folder::with_world(World::new());
    world.service.relays_to(&world.computer);
    let (mut script, _) = Script::opens(&folder);
    script.does("join", world.sign_in());
    let code = world.computer.shows_code();
    let id = script.asks("pair", json!({"code": code}));
    let paired = world.finishes_to_pair(&mut script, id);
    assert_eq!(paired["computer"], "studio");
    let until = json!({"computer": "studio", "stands": "answering"});
    script.does("wait", json!({"until": until}));
    script.ends();
}

/// Somebody was faster than the script. Then the phone is in the account, and `leave` takes it off again, because the script wants that.
#[test]
fn a_phone_that_was_approved_before_it_could_withdraw_leaves_the_account() {
    let (world, folder) = Folder::with_world(World::new());
    world.service.wants_approval(true);
    let (mut script, _) = Script::opens(&folder);
    let join = script.asks("join", world.sign_in());
    script.hears(join, "code");
    world.service.approves();
    script.does("leave", json!({}));
    let phone = script.does("state", json!({"page": "app"}));
    assert_eq!(phone["joining"]["step"], "sign_in");
    script.ends();
}

#[test]
fn another_device_approves_or_declines_the_phone() {
    let (world, folder) = Folder::with_world(World::new());
    world.service.wants_approval(true);
    let (mut script, _) = Script::opens(&folder);
    let id = script.asks("join", world.sign_in());
    let code = script.hears(id, "code");
    assert_eq!(
        code.as_str().map(|its| its.replace('-', "").len()),
        Some(12)
    );
    let page = script.does("wait", json!({"until": {"standing": "waiting"}}));
    assert!(!page.to_string().contains(code.as_str().expect("a text")));
    world.service.declines();
    assert_eq!(
        script.end(id).expect_err("it was declined")["code"],
        "declined"
    );
    // Nothing of it is on the account's list.
    script.does("leave", json!({}));

    let id = script.asks("join", world.sign_in());
    script.hears(id, "code");
    world.service.approves();
    script.end(id).expect("it was approved");
    let (code, _) = script.fails("join", world.sign_in());
    assert_eq!(code, "already_joined");
    script.ends();
}

#[test]
fn a_token_for_another_account_takes_the_phone_nowhere() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, _) = Script::opens(&folder);
    let mut sign_in = world.sign_in();
    sign_in["account_id"] = "somebody-else".into();
    let (code, _) = script.fails("join", sign_in);
    assert_eq!(code, "refused");
    let mut sign_in = world.sign_in();
    sign_in["account_token"] = "no token at all".into();
    let (code, why) = script.fails("join", sign_in);
    assert_eq!(code, "bad_token", "{why}");
    assert_eq!(world.service.enrollments().len(), 0);
    script.does("leave", json!({}));
    script.ends();
}

#[test]
fn a_line_that_makes_no_sense_ends_nothing() {
    let (world, folder) = Folder::with_world(World::new());
    let mut script = Script::starts(&folder);
    for op in ["state", "leave", "front"] {
        assert_eq!(script.fails(op, json!({"page": "home"})).0, "not_open");
    }
    drop(script);
    let (mut script, _) = Script::opens(&folder);
    assert_eq!(script.fails("dance", json!({})).0, "unknown_op");
    assert_eq!(
        script.fails("show", json!({"page": "attic"})).0,
        "bad_request"
    );
    assert_eq!(
        script.fails("open", json!({"folder": "x"})).0,
        "already_open"
    );
    let page = json!({"page": "fonso", "fonso": "Ada"});
    assert_eq!(script.fails("state", page).0, "not_shown");
    let confirm = json!({"pair": 99, "accepted": true});
    assert_eq!(script.fails("pair_confirm", confirm).0, "no_such_pairing");
    let mut sign_in = world.sign_in();
    sign_in["control_url"] = "http://rdv.example.test".into();
    assert_eq!(script.fails("join", sign_in).0, "bad_request");
    script.does("join", world.sign_in());
    script.ends();
}
