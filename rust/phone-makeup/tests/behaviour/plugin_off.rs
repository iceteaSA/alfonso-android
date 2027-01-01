use crate::support::*;

fn recorded() -> Value {
    serde_json::from_str(include_str!(
        "../../fixtures/permissions-last-read-v1/revoke-shared-all-computers.json"
    ))
    .unwrap()
}

fn shared() -> Answers {
    let mut answers = Answers::default();
    answers.plugins["plugins"][1] = plugin("notion", Some("mail-shared"));
    answers.plugins["plugins"][1]["shared"] = true.into();
    answers
}

fn lookup(phone: &mut Phone) -> Read {
    assert!(phone.steps.is_empty(), "no revoke before the list");
    let read = phone.takes_read("permissions.list_all");
    assert_eq!(
        (read.service, read.params.as_str(), read.time),
        ("cingulate", "{}", 20_000)
    );
    read
}

#[test]
fn a_local_plugin_still_goes_directly_to_the_local_revoke() {
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("notion", false));
    phone.save();
    let (_, call) = phone.step();
    assert!(phone.reads.is_empty());
    assert_eq!(
        (call.service, call.operation),
        ("cingulate", "permissions.revoke")
    );
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        json!({"module":"plexus", "id":"plx_1"})
    );
}

#[test]
fn a_shared_plugin_is_looked_up_then_revoked_on_all_computers() {
    let fixture = recorded();
    for pending in [true, false] {
        let mut phone = Phone::opens(shared(), Tab::Plugins);
        phone.tap(switch("notion", false));
        phone.save();
        let read = lookup(&mut phone);
        phone.answer(&read, &fixture["read"]["reply"]);
        let (id, call) = phone.step();
        assert_eq!(
            (call.service, call.operation),
            ("cingulate", "permissions.revoke")
        );
        assert_eq!(
            serde_json::from_str::<Value>(&call.params).unwrap(),
            fixture["revoke"]["request"]
        );
        let reply = fixture["revoke"]["reply"].to_string();
        let end = if pending {
            End::Answered(reply.as_bytes())
        } else {
            End::NotKnown
        };
        phone.event(Event::Ended(id, end));
        if pending {
            phone.answer_all();
            let row = phone.plugin("notion");
            assert_eq!(row.checked, Some(true));
            assert_eq!(row.note, Some(PluginNote::NotOffYet { message: None }));
            phone.event(Event::Again);
        }
        phone.answers.plugins["plugins"][1] = plugin("notion", None);
        phone.answer_all();
        assert_eq!(phone.plugin("notion").checked, Some(false));
        assert_eq!(phone.bar.changes, 0);
        assert!(
            phone.steps.is_empty(),
            "the list settles the first send, not a second revoke"
        );
    }
}

#[test]
fn a_shared_plugin_with_a_fleet_row_is_revoked_without_a_lookup() {
    let recorded: Value = serde_json::from_str(include_str!(
        "../../fixtures/shared-permissions-writing-v1/access-list.json"
    ))
    .unwrap();
    let answers = Answers {
        plugins: recorded["reply"]["result"].clone(),
        ..Answers::default()
    };
    let mut phone = Phone::opens(answers, Tab::Plugins);
    let package = "plugin-notes";
    assert_eq!(phone.plugin(package).name.as_ref(), "Notes");
    phone.tap(switch(package, false));
    phone.save();
    assert!(phone.reads.is_empty());
    let (_, call) = phone.step();
    assert_eq!(
        (call.service, call.operation),
        ("cingulate", "permissions.revoke")
    );
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        json!({
            "scope": "all_computers",
            "targets": [{
                "module": "plexus", "id": "plx_13b3dc60d49db635439ed49a",
                "grant_id": "00000000000000000000000000000001",
                "row_key": "agent:agent_0000000000000001|package:@example/plugin-notes|*"
            }]
        })
    );
}

#[test]
fn a_broken_fleet_identity_is_looked_up_instead_of_revoked_here() {
    let mut answers = shared();
    answers.plugins["plugins"][1]["shared"] = false.into();
    answers.plugins["plugins"][1]["fleet"] = json!({"grant_id": "", "row_key": "a-row"});
    let mut phone = Phone::opens(answers, Tab::Plugins);
    phone.tap(switch("notion", false));
    phone.save();
    lookup(&mut phone);
}

#[test]
fn a_plugin_stays_on_when_the_shared_target_cannot_be_revoked() {
    let reply = &recorded()["read"]["reply"];
    for (field, expected) in [
        ("revoke_all", PluginNote::CannotRevokeAll),
        ("grant_id", PluginNote::UnclearRevokeTarget),
    ] {
        let mut phone = Phone::opens(shared(), Tab::Plugins);
        phone.tap(switch("notion", false));
        phone.save();
        let read = lookup(&mut phone);
        let mut body = reply.clone();
        body["modules"][0]["grants"][3]["fleet"][field] = false.into();
        phone.answer(&read, &body);
        phone.answer_all();
        assert!(phone.steps.is_empty());
        let row = phone.plugin("notion");
        assert_eq!(
            (row.checked, row.is_changed, row.note),
            (Some(true), false, Some(expected))
        );
        assert_eq!(phone.bar.changes, 0);
    }
}

#[test]
fn a_missing_shared_list_leaves_the_wish_unsaved_and_the_other_steps_in_order() {
    let mut phone = Phone::opens(shared(), Tab::Abilities);
    phone.tap(enable("mail", false));
    phone.event(Event::Shows(Tab::Plugins));
    phone.answer_all();
    phone.tap(switch("notion", false));
    phone.event(Event::Shows(Tab::Tools));
    phone.tap(check("code", false));
    phone.save();
    assert!(phone.reads.is_empty(), "configuration goes first");
    phone.is_done(2);
    let read = lookup(&mut phone);
    assert!(phone.bar.is_saving);
    phone.event(Event::Heard(read.id, Came::NoAnswer));
    let (id, call) = phone.step();
    assert_eq!(call.operation, "ability_access.revoke");
    phone.event(Event::Ended(id, End::Answered(br#"{"state":"none"}"#)));
    phone.answers.configuration["revision"] = 2.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.answers.abilities["abilities"][1] = ability("mail", false);
    phone.answer_all();
    let row = phone.plugin("notion");
    assert_eq!((row.checked, row.is_changed), (Some(false), true));
    assert!(matches!(row.note, Some(PluginNote::NotSaved(note)) if note.code.is_none()));
    assert!(phone.bar.can_save);
    phone.save();
    lookup(&mut phone);
}

#[test]
fn a_restored_shared_off_wish_uses_only_the_new_lists_identifiers() {
    let fixture = recorded();
    let mut before = Phone::opens(shared(), Tab::Plugins);
    before.tap(switch("notion", false));
    before.save();
    lookup(&mut before);
    let kept = before.makeup.to_keep().expect("the wish hasn't been sent");

    let mut after = Phone::with(shared(), Some(&kept));
    after.event(Event::Opens(Tab::Plugins));
    after.answer_all();
    after.save();
    let read = lookup(&mut after);
    let mut body = fixture["read"]["reply"].clone();
    let grant_id = "33333333333333333333333333333333";
    let row_key = "computer|connection:other|*";
    let fleet = &mut body["modules"][0]["grants"][3]["fleet"];
    fleet["grant_id"] = grant_id.into();
    fleet["row_key"] = row_key.into();
    after.answer(&read, &body);
    let (_, call) = after.step();
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        json!({
            "scope": "all_computers",
            "targets": [{"module": "plexus", "id": "mail-shared", "grant_id": grant_id, "row_key": row_key}]
        })
    );
}
