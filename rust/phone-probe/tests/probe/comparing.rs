//! Pairing without a code to scan: by comparing one on another computer, and by the offer of a paired one.

use fed_core::identity::PublicKey;
use phone_net::fakes::{FakeComputer, Offered};
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::world::World;

/// A phone that is paired with studio, in an account that has home-pc, too.
fn paired(world: &World, folder: &Folder) -> (Script, FakeComputer, PublicKey) {
    let home = world.has_another("home-pc");
    let (mut script, _) = Script::opens(folder);
    let joined = script.does("join", world.sign_in());
    let phone = joined["public_key"].as_str().expect("a key");
    let phone = PublicKey::from_hex(phone).expect("it's one");
    world.pairs(&mut script);
    (script, home, phone)
}

/// Somebody begins on studio, and the phone wants the same.
fn begins(
    world: &World,
    script: &mut Script,
    home: &FakeComputer,
    phone: PublicKey,
) -> (u64, String) {
    home.adds(phone, &world.computer, "studio");
    let id = script.asks(
        "compare",
        json!({"computer": "home-pc", "addresses": [home.address()]}),
    );
    let code = script.hears(id, "code");
    (id, code.as_str().expect("a text").to_owned())
}

fn names(page: &Value) -> Vec<&str> {
    let rows = page["account_computers"]["rows"].as_array();
    let rows = rows.expect("the account has sent its list").iter();
    rows.map(|row| row["name"].as_str().expect("a text"))
        .collect()
}

#[test]
fn a_code_is_compared_and_the_computer_is_paired() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, home, phone) = paired(&world, &folder);
    let app = script.does("state", json!({"page": "app"}));
    assert_eq!(names(&app), ["home-pc"]);

    // The codes differ.
    let (id, _) = begins(&world, &mut script, &home, phone);
    let mut confirm = json!({"compare": id, "code": "000 000 0", "same": true});
    let (why, _) = script.fails("compare_confirm", confirm.clone());
    assert_eq!(why, "other_code");
    confirm["same"] = false.into();
    script.does("compare_confirm", confirm);
    let why = script.end(id).expect_err("the person has said no");
    assert_eq!(
        (&why["code"], &why["again"]),
        (&json!("didnt_match"), &json!("back"))
    );

    let (id, code) = begins(&world, &mut script, &home, phone);
    let shown = home.shown_code().expect("it shows one");
    assert_eq!(code, shown);
    script.does(
        "compare_confirm",
        json!({"compare": id, "code": shown, "same": true}),
    );
    assert!(home.confirms(&code));
    let paired = script.end(id).expect("it's paired");
    assert_eq!(paired["computer"], "home-pc");
    let app = script.does("state", json!({"page": "app"}));
    assert_eq!(names(&app), Vec::<&str>::new());
    script.ends();
}

#[test]
fn a_lost_answer_is_asked_for_after_a_start() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, home, phone) = paired(&world, &folder);
    home.loses_the_answer(true);
    let (id, code) = begins(&world, &mut script, &home, phone);
    script.does(
        "compare_confirm",
        json!({"compare": id, "code": code, "same": true}),
    );
    assert!(home.confirms(&code));
    let why = script.end(id).expect_err("nobody has heard the answer");
    assert_eq!(
        (&why["code"], &why["again"]),
        (&json!("no_answer"), &json!("check_again"))
    );
    script.gets_killed();

    let (mut script, _) = Script::opens(&folder);
    let paired = script.does("look_again", json!({"computer": "home-pc"}));
    assert_eq!(paired["computer"], "home-pc");
    script.ends();
}

#[test]
fn an_offer_is_declined_and_then_taken() {
    let (world, folder) = Folder::with_world(World::new());
    let (mut script, home, phone) = paired(&world, &folder);
    let offered = [Offered::new(&home, "home-pc")];
    world.computer.offers_to_pair(phone, &offered);
    let others = json!({"accept": true, "computers": ["attic"]});
    assert_eq!(script.fails("offer", others).0, "other_computers");
    script.does("offer", json!({"accept": false}));
    world.computer.offers_to_pair(phone, &offered);
    let over = script.does("offer", json!({"accept": true, "computers": ["home-pc"]}));
    assert_eq!(
        over["computers"],
        json!([{"name": "home-pc", "state": "paired"}])
    );
    assert_eq!(over["from"], "studio");
    script.ends();
}
