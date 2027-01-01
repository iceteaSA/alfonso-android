//! The phone's lost-computer screens, worded by the same `remove-computer` library as the app.

use phone_flat::Memory;
use remove_computer::{
    Decision, Entry, KeyList, Managed, Operation, Preview, Removal, Roster, Say,
};
use serde_json::json;

use crate::generated::write::{in_removecomputer_key_page, in_removecomputer_page};
use crate::pieces::To;

const NAME: &str = "Anna’s laptop";

fn keys(checklist: bool) -> KeyList {
    let mut items = vec![
        json!({"domain": "credential", "kind": "api_key", "name": "OpenAI"}),
        json!({"domain": "credential", "kind": "account", "name": "Google"}),
        json!({"domain": "secret", "kind": "local_program", "name": "sudo", "computer": "Studio"}),
        json!({"domain": "secret", "kind": "agent_api_key", "name": "build-key"}),
    ];
    if checklist {
        items.extend([
            json!({"domain": "credential", "kind": "api_key", "name": "Stripe"}),
            json!({"domain": "secret", "kind": "site_login", "name": "shop.example.com"}),
            json!({"domain": "secret", "kind": "ssh", "name": "deploy-key"}),
        ]);
    }
    KeyList::new(NAME, &json!({"items": items})).expect("the fixture has a list of key names")
}

/// Writes the shared page for a question, a confirmed removal, or the checklist it leaves.
/// No service is contacted, and the checklist has names only.
pub fn page(which: &str, language: &str) -> Vec<u8> {
    let language = phone_causes::app_language(language);
    let mut keys = keys(which == "keys");
    let mut to = To::new_in(Memory::with_room(0));
    if which == "keys" {
        keys.press(0);
        keys.press(1);
        let out = in_removecomputer_key_page(&mut to, &keys.page(language));
        to.finish(out, None);
    } else {
        let now = 0;
        let id = "1".repeat(64);
        let mut removal: Managed<u64, u64> = Removal::new(&id, now).unwrap().managed().unwrap();
        let Some(Operation::Prepare(number)) = removal.next_step(now) else {
            panic!("a new removal prepares the question first");
        };
        let entries = vec![Entry {
            roster: Roster::Devices,
            id,
        }];
        removal.prepared(
            number,
            Ok(Preview {
                prepared: 1,
                whole: true,
                last_approver: which == "last-approver",
                entries: entries.clone(),
            }),
            now,
        );
        let say = Say {
            language,
            name: NAME,
            why: remove_computer::Why::Gone,
            fonsos: &["Cedar", "Mae"],
            loses: true,
            keys: Some(&keys),
        };
        if which == "removed" {
            assert!(removal.press(removal.page(&say).1, now));
            let Some(Operation::Confirm(number, 1)) = removal.next_step(now) else {
                panic!("the reviewed question can be confirmed");
            };
            removal.decided(
                number,
                Decision::Confirmed {
                    whole: true,
                    finished: true,
                    entries,
                },
                now,
            );
        }
        let out = in_removecomputer_page(&mut to, &removal.page(&say).0);
        to.finish(out, None);
    }
    to.finished_data().to_vec()
}
