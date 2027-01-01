//! What a Fonso has made, the whole way: the program, the feature, the driver and a computer.

use serde_json::json;

use crate::script::{Folder, Script};
use crate::world::World;

#[test]
fn a_script_reads_what_a_fonso_has_made() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_artifacts();
    let mut script = Script::starts(&folder);
    script.does("open", json!({"folder": folder.path(), "check": "yes"}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);
    let older = json!({"fonso": "Ada", "to": "older"});
    assert_eq!(script.fails("artifacts", older.clone()).0, "not_shown");

    let mut page = script.does("artifacts", json!({"fonso": "Ada"}));
    assert_eq!(
        (&page["is_there"], &page["phase"]),
        (&json!(true), &json!("read"))
    );
    let mut review = page["new_replies"][0].take();
    assert!(review["at_ms"].take().is_i64());
    let is = json!({
        "key": "review:rv_beds", "title": "beds.md", "kind": "markdown", "at_ms": null,
        "opens": "review", "open_notes": 1, "notes": 2,
    });
    assert_eq!(review, is);
    let picture = &page["recent"][0];
    assert_eq!(
        (&picture["type"], &picture["bytes"]),
        (&json!("PNG"), &json!(412_000))
    );
    assert_eq!(
        (&page["count"], &page["has_more"]),
        (&json!(2), &json!(true))
    );

    let page = script.does("artifacts", older.clone());
    assert_eq!(
        (&page["count"], &page["has_more"]),
        (&json!(3), &json!(false))
    );
    assert_eq!(
        script.does("artifacts", older.clone())["count"],
        3,
        "there are no older ones"
    );
    // Another page closes it.
    script.does("show", json!({"page": "home"}));
    assert_eq!(script.fails("artifacts", older).0, "not_shown");
    script.ends();
}
