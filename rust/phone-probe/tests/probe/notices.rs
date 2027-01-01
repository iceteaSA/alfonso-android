//! The notices in the bell: read, opened and put away, and the computer hears of it.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use phone_net::fakes::Reply;
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::world::World;

/// The state of each notice of the computer, by its id.
type Notices = Arc<Mutex<Vec<(i64, &'static str)>>>;

/// A computer that has these notices, one on each page.
fn has_notices(world: &World, notices: &Notices) {
    let its = notices.clone();
    world.computer.answers("notice.list", move |asked| {
        let body: Value = serde_json::from_slice(&asked.body).unwrap();
        let from = body["params"]["cursor"].as_str().unwrap_or("0");
        let at: usize = from.parse().unwrap();
        let all = its.lock().unwrap();
        let there: Vec<_> = all.iter().filter(|its| its.1 != "dismissed").collect();
        let rows = there.get(at).map(|(id, state)| {
            json!({
                "id": id, "senderKind": "agent", "senderId": "agent-ada", "senderName": "Ada",
                "title": "The delivery is waiting", "body": "It needs a signature.", "severity": "normal",
                "state": state, "muted": false, "createdAt": 1_797_000_000_000_i64,
                "updatedAt": 1_797_000_000_000_i64 + id,
            })
        });
        let rows: Vec<Value> = rows.into_iter().collect();
        let next = (at + 1 < there.len()).then(|| (at + 1).to_string());
        let page = json!({"result": {"notices": rows, "mutes": [], "nextCursor": next}});
        Reply::Body(page.to_string().into_bytes())
    });
    for (operation, state) in [("notice.read", "read"), ("notice.dismiss", "dismissed")] {
        let its = notices.clone();
        world.computer.answers(operation, move |asked| {
            let body: Value = serde_json::from_slice(&asked.body).unwrap();
            let id = body["params"]["noticeId"].as_i64().unwrap();
            let mut all = its.lock().unwrap();
            let one = all.iter_mut().find(|its| its.0 == id).unwrap();
            one.1 = state;
            let said = json!({"result": {"id": id, "state": state}});
            Reply::Body(said.to_string().into_bytes())
        });
    }
}

#[test]
fn a_notice_is_read_opened_and_put_away() {
    let (world, folder) = Folder::with_world(World::new());
    let notices: Notices = Arc::new(Mutex::new(vec![(2, "unread"), (1, "unread")]));
    has_notices(&world, &notices);
    let stands = |id: i64, state: &str| {
        let until = Instant::now() + Duration::from_secs(60);
        while !notices.lock().unwrap().contains(&(
            id,
            match state {
                "read" => "read",
                _ => "dismissed",
            },
        )) {
            assert!(Instant::now() < until, "the computer hasn't heard of {id}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let mut script = Script::starts(&folder);
    script.does("open", json!({"folder": folder.path()}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);

    let page = script.does("notices", json!({"words": 12}));
    let rows = page["rows"].as_array().unwrap();
    assert_eq!((rows.len(), &page["more"]), (1, &json!(true)));
    let row = &rows[0];
    assert_eq!(
        (&row["computer"], &row["id"]),
        (&json!("studio"), &json!(2))
    );
    assert_eq!(row["title"]["words"], "The delivery");
    assert_eq!(row["unread"], true);

    // The other one stands on the second page.
    let one = json!({"computer": "studio", "id": 1});
    let full = script.does("notices", json!({"open": one}));
    assert_eq!(full["body"], json!({"length": 21}));
    stands(1, "read");
    script.does("notices", json!({"dismiss": one}));
    stands(1, "dismissed");
    let (code, _) = script.fails("notices", json!({"open": one}));
    assert_eq!(code, "gone");
    let elsewhere = json!({"open": {"computer": "attic", "id": 1}});
    assert_eq!(script.fails("notices", elsewhere).0, "no_computer");
    script.ends();
}
