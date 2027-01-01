use phone_net::fakes::{Offer, Reply};
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::world::World;

#[test]
fn a_catalog_word_enables_a_snapshot_that_appears_in_probe_traffic() {
    let (world, folder) = Folder::with_world(World::new());
    world.computer.offers_also(&[
        Offer::Watches("astrocyte", "usage.steps.subscribe"),
        Offer::Reads("astrocyte", "usage.steps.context"),
        Offer::Reads("astrocyte", "usage.steps.read"),
        Offer::Reads("astrocyte", "usage.cache.steps"),
    ]);
    world
        .computer
        .provides("astrocyte", &["usage-steps-summary/v1"]);
    const SNAPSHOT: &[u8] =
        b" {\n\"result\":{\"steps\":[],\"earlier_steps\":false,\"through\":\"quiet\"}\n} ";
    world
        .computer
        .answers("usage.steps.context", |_| Reply::Body(SNAPSHOT.to_vec()));

    let mut script = Script::starts(&folder);
    script.does("open", json!({"folder": folder.path(), "check": "yes"}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);
    script.does("traffic", json!({}));
    let page = script.does("context", json!({"fonso": "Ada"}));
    assert_eq!(page["steps_stand"], "current");
    assert_eq!(page["steps"], 0);

    let traffic = script.does("traffic", json!({}));
    let tracker: Vec<&Value> = traffic["entries"]
        .as_array()
        .expect("traffic entries")
        .iter()
        .filter(|entry| entry["service"] == "astrocyte")
        .collect();
    let operations: Vec<_> = tracker
        .iter()
        .map(|entry| entry["operation"].as_str().unwrap())
        .collect();
    assert_eq!(operations, ["usage.steps.subscribe", "usage.steps.context"]);
    assert_eq!(
        tracker[1]["params"],
        json!({"harness": "opencode", "session": "ses-1"})
    );
    assert_eq!(tracker[1]["bytes"], SNAPSHOT.len());
    assert_eq!(tracker[1]["end"], "answer");
    script.ends();
}
