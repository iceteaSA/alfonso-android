//! What a save makes of the answers of the three services: every recorded one, in each of their forms, and what is known after a
//! lost one.

use std::path::Path;

use phone_causes::fakes::without_causes;

use crate::support::*;

fn fixture(name: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let bytes = std::fs::read(root.join(name)).unwrap_or_else(|_| panic!("{name}"));
    serde_json::from_slice(&bytes).expect("it's JSON")
}

/// Everything at the bottom of the page, without what only a newer computer says beside it.
fn says_the_same(phone: &Phone) -> Bar {
    let mut bar = phone.bar.clone();
    for said in &mut bar.said {
        if let Said::Refused { reasons, .. } = said {
            *reasons = None;
        }
    }
    bar
}

/// Ends the step that is out with a recorded reply. The connection makes an end of its own of a service's error, and everything else
/// is an answer.
fn hears(phone: &mut Phone, reply: &Value) {
    match (reply["code"].as_str(), reply.get("result")) {
        (Some(code), None) => {
            let detail = reply.get("detail").map(|detail| detail.to_string());
            let detail = detail.as_ref().map(|detail| detail.as_bytes());
            phone.ends(End::Refused { code, detail });
        }
        _ => phone.ends(End::Answered(reply.to_string().as_bytes())),
    }
}

fn place(phone: &Phone) -> Place {
    phone.frame.as_ref().expect("a frame").place
}

// The configuration

#[test]
fn configuration_names_the_persona_only_when_the_computer_does() {
    let answers = fixture("agent-configuration-v1/samples.json");
    let mut configuration = answers["persona_defaults"]["reply"]["result"].clone();
    let read = |configuration| {
        Phone::opens(
            Answers {
                configuration,
                ..Answers::default()
            },
            Tab::Tools,
        )
    };
    let phone = read(configuration.clone());
    let persona = phone.makeup.persona_info().expect("recorded persona title");
    assert_eq!(persona.title.as_deref(), Some("SWE head"));
    assert_eq!(persona.source, None);

    configuration["persona"] = json!({"id": "not-a-display-name"});
    assert_eq!(read(configuration).makeup.persona_info(), None);
}

#[test]
fn recorded_persona_change_uses_matching_titles_without_another_read() {
    use phone_wire::PersonaIdentity;
    let setup: Value = serde_json::from_str(include_str!(
        "../../../phone-details/fixtures/agent-persona-v1/details-pending-catalog.json"
    ))
    .unwrap();
    let result = &setup["reply"]["result"];
    let active = PersonaIdentity::read(&result["persona"]);
    let pending = PersonaIdentity::read(&result["persona_pending"]);
    let read = |configuration| {
        Phone::opens(
            Answers {
                configuration,
                ..Answers::default()
            },
            Tab::Tools,
        )
        .makeup
    };
    let capture = fixture("agent-persona-v1/configuration-persona-in-effect.json");
    let mut config = capture["reply"]["result"].clone();
    let makeup = read(config.clone());
    let unnamed = Some(PersonaChange::Unnamed {
        current: "SWE head".into(),
    });
    assert_eq!(makeup.persona_change(None, None), unnamed);
    assert_eq!(
        makeup.persona_change(active.as_ref(), pending.as_ref()),
        Some(PersonaChange::Named {
            current: "SWE head".into(),
            next: "Notes".into()
        })
    );
    let mut stale = pending.unwrap();
    stale.version = Some("0.9.9".into());
    assert_eq!(makeup.persona_change(None, Some(&stale)), unnamed);

    config["persona_in_effect"]
        .as_object_mut()
        .unwrap()
        .remove("title");
    let makeup = read(config.clone());
    assert_eq!(makeup.persona_change(None, None), None);
    assert_eq!(makeup.persona_change(active.as_ref(), None), unnamed);
    config["persona"] = json!({"id": "@cortexkit/persona-swe-head", "version": "1.1.0"});
    assert_eq!(
        read(config.clone()).persona_change(active.as_ref(), None),
        Some(PersonaChange::Version {
            current: "SWE head".into()
        })
    );
    config["persona"]["version"] = json!("1.0.0");
    assert_eq!(
        read(config.clone()).persona_change(active.as_ref(), None),
        None
    );
    config.as_object_mut().unwrap().remove("persona_in_effect");
    assert_eq!(
        read(config).persona_change(active.as_ref(), Some(&stale)),
        None
    );
}

/// A page whose save goes in two steps: a tool, and then a flow that has to go alone.
fn with_a_tool_and_a_flow() -> Phone {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    phone.tap(turn("extra", true));
    phone.save();
    phone
}

#[test]
fn every_recorded_save_of_a_configuration_ends_as_the_computer_has_said() {
    let mut count = 0;
    for file in [
        "agent-configuration-v1/samples.json",
        "agent-configuration-v1/skill-ticks.json",
        "agent-configuration-skills-v1/skill-changes.json",
        "agent-configuration-skills-v1/skill-saves.json",
    ] {
        for (name, sample) in fixture(file).as_object().expect("the samples by name") {
            if sample["request"]["method"] != "agent.configure" {
                continue;
            }
            count += 1;
            let reply = &sample["reply"];
            let mut phone = with_a_tool_and_a_flow();
            hears(&mut phone, reply);
            let mut before = with_a_tool_and_a_flow();
            hears(&mut before, &without_causes(reply));
            assert_eq!(says_the_same(&phone), says_the_same(&before), "{name}");
            if let Some(revision) = reply["result"]["revision"].as_i64() {
                let next = params(&phone.steps[0].1);
                assert_eq!(next["expectedRevision"], revision, "{name}");
                assert_eq!(phone.bar.changes, 1, "{name}");
                continue;
            }
            assert_eq!(phone.bar.changes, 2, "{name}");
            let code = reply["code"].as_str().expect("a code");
            let said = |code: &str| Said::Refused {
                code: code.into(),
                reason: reply["detail"]["reason"]
                    .as_str()
                    .or(reply["detail"]["code"].as_str())
                    .map(Into::into),
                reasons: phone_causes::Reasons::in_refusal(reply),
            };
            match code {
                "agent_moving" => assert_eq!(place(&phone), Place::Moving, "{name}"),
                "configuration_changed" => assert_eq!(phone.bar.said, [Said::Changed], "{name}"),
                "flow_change_unconfirmed" if reply["detail"]["retryable"] == true => {
                    assert_eq!(phone.bar.said, [Said::BeingSetUp], "{name}");
                }
                code => assert!(
                    phone.bar.said.contains(&said(code)),
                    "{name}: {:?}",
                    phone.bar
                ),
            }
        }
    }
    assert_eq!(count, 56);
}

// The plugins

#[test]
fn every_recorded_answer_about_a_plugin_is_read() {
    let saves = |reply: &Value| {
        let mut phone = Phone::open(Tab::Plugins);
        phone.tap(switch("drive", true));
        phone.save();
        let (_, what) = &phone.steps[0];
        assert_eq!(
            (what.service, what.operation, &*what.lane),
            ("plexus", "plugin_access.grant", "permissions")
        );
        assert_eq!(
            params(what),
            json!({"agent_id": "agent_1", "package": "@example/drive"})
        );
        hears(&mut phone, reply);
        phone
    };
    let phone = saves(&fixture("plugin-access-v1/switch.json")["grant"]);
    assert_eq!(
        (phone.bar.changes, phone.plugin("drive").checked),
        (0, Some(true))
    );
    let mut codes = Vec::new();
    for file in [
        "admission",
        "confirmation-refusals",
        "install-refusals",
        "revoke-commit-failure",
    ] {
        let samples = fixture(&format!("plugin-access-v1/switch-{file}.json"));
        for (name, reply) in samples.as_object().expect("the samples by name") {
            let Some(expected) = reply["error"]["code"].as_str() else {
                continue;
            };
            let phone = saves(reply);
            let Some(PluginNote::NotSaved(note)) = phone.plugin("drive").note else {
                panic!("{name}: {:?}", phone.plugin("drive"));
            };
            assert_eq!(
                (note.code.as_deref(), phone.bar.changes),
                (Some(expected), 1),
                "{name}"
            );
            codes.push(expected.to_owned());
        }
    }
    codes.sort();
    codes.dedup();
    let expected = [
        "fleet_unavailable",
        "invalid_request",
        "operator_authority_required",
        "operator_confirmation_declined",
        "operator_confirmation_unavailable",
        "plugin_access_service_required",
        "plugin_install_changed",
        "plugin_not_installed",
        "store_failure",
        "unknown_agent",
    ];
    assert_eq!(codes, expected);
}

// The abilities

/// A page on which the person has chosen exactly what a recorded request says, and has saved it.
fn as_recorded(request: &Value) -> Phone {
    let sent = &request["params"];
    let items = match sent["items"].as_array() {
        Some(items) => items.clone(),
        None => vec![sent.clone()],
    };
    let id = |item: &Value| item["ability"].as_str().expect("an id").to_owned();
    let rows: Vec<Value> = items.iter().map(|item| ability(&id(item), false)).collect();
    let mut phone = Phone::closed(Answers {
        abilities: json!({"abilities": rows, "grant_items": {"max": 9}}),
        ..Answers::default()
    });
    phone.makeup = Makeup::new(
        Fonso {
            id: sent["agent_id"].as_str().expect("an id").into(),
            ..fonso()
        },
        None,
    );
    phone.event(Event::Opens(Tab::Abilities));
    phone.answer_all();
    for item in &items {
        phone.tap(enable(&id(item), true));
        let picks = item["picks"].as_object().expect("the picks");
        let section = |(key, picks): (&String, &Value)| {
            let ids = picks.as_array().expect("a list").iter();
            let options: Vec<Value> = ids.map(|id| json!({"id": id, "label": "One"})).collect();
            json!({"key": key, "label": key, "item_noun": key, "min": 1, "max": 9, "options": options})
        };
        phone.answers.choices = json!({"reach_digest": item["reach_digest"],
            "sections": picks.iter().map(section).collect::<Vec<_>>()});
        phone.answer_all();
        for (key, picks) in picks {
            for pick in picks.as_array().expect("a list") {
                phone.tap(Tap::Pick {
                    ability: id(item).into(),
                    section: key.as_str().into(),
                    id: pick.as_str().expect("an id").into(),
                });
            }
        }
    }
    phone.save();
    let (_, what) = &phone.steps[0];
    assert_eq!(what.operation, "ability_access.grant");
    assert_eq!(params(what), *sent);
    phone
}

/// The code on the row of an ability.
fn code_at(phone: &Phone, id: &str) -> Option<String> {
    match phone.ability(id).note {
        Some(AbilityNote::NotSaved(note)) => note.code.map(|code| code.to_string()),
        None => None,
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_recorded_request_for_several_abilities_is_sent_as_it_was_and_every_answer_is_read() {
    for (name, said, rows) in [
        ("accepted", None, &[][..]),
        (
            "invalid-item",
            Some(Said::NotSaved),
            &["@cortexkit/ability-reminders"],
        ),
        ("declined", Some(Said::NotVerified), &[]),
        (
            "changed",
            Some(Said::NotSaved),
            &["@cortexkit/ability-calendar"],
        ),
        (
            "several-changed",
            Some(Said::NotSaved),
            &[
                "@cortexkit/ability-calendar",
                "@cortexkit/ability-reminders",
            ],
        ),
        ("titles-too-long", None, &[]),
        (
            "titles-too-long-legacy",
            Some(Said::AtMost { most: 3 }),
            &[],
        ),
    ] {
        let legacy = name == "titles-too-long-legacy";
        let request_name = if legacy { "titles-too-long" } else { name };
        let request = fixture(&format!(
            "ability-access-grant-items-v1/{request_name}.request.json"
        ));
        let reply = if legacy {
            fixture("ability-access-grant-items-v1-d7868ecf/titles-too-long.reply.json")
        } else {
            fixture(&format!("ability-access-grant-items-v1/{name}.reply.json"))
        };
        let mut phone = as_recorded(&request);
        let count = phone.bar.changes;
        hears(&mut phone, &reply);
        let left = if said.is_some() { count } else { 0 };
        assert_eq!(phone.bar.changes, left, "{name}");
        assert_eq!(phone.bar.said, Vec::from_iter(said), "{name}");
        for item in request["params"]["items"].as_array().expect("several") {
            let id = item["ability"].as_str().expect("an id");
            let expected = rows.contains(&id).then(|| "ability_changed".to_owned());
            assert_eq!(code_at(&phone, id), expected, "{name}: {id}");
            if name == "titles-too-long" {
                assert_eq!(phone.ability(id).checked, Some(true), "{name}: {id}");
            }
        }
    }
}

#[test]
fn every_recorded_answer_about_one_ability_is_read() {
    let read = |name: &str| fixture(&format!("ability-access-v1/management/{name}.json"));
    let single = read("grant.request");
    let its = "@cortexkit/ability-calendar";
    let ends = |name: &str| {
        let mut phone = as_recorded(&single);
        hears(&mut phone, &read(&format!("{name}.reply")));
        phone
    };
    let phone = ends("grant");
    assert_eq!(
        (phone.bar.changes, phone.ability(its).checked),
        (0, Some(true))
    );
    for (name, expected) in [
        ("ability_changed", "ability_changed"),
        ("ability_grants_unavailable", "ability_grants_unavailable"),
        ("ability_not_installed", "ability_not_installed"),
        ("ability_nothing_to_pick", "ability_nothing_to_pick"),
        ("ability_setup_declined", "ability_setup_declined"),
        (
            "ability_store_unavailable.setup_needed",
            "ability_store_unavailable",
        ),
        (
            "ability_store_unavailable.source_missing",
            "ability_store_unavailable",
        ),
        ("ability_unknown", "ability_unknown"),
        ("cancelled", "operator_confirmation_unavailable"),
        ("deadline_too_short", "operator_confirmation_unavailable"),
        ("invalid_value", "invalid_request"),
        ("missing_field", "invalid_request"),
        ("no_channel", "operator_confirmation_unavailable"),
        ("no_picks", "invalid_request"),
        ("not_confirmed", "operator_confirmation_unavailable"),
        ("not_offered", "invalid_request"),
        ("not_permitted", "operator_confirmation_unavailable"),
        ("operator_authority_required", "operator_authority_required"),
        (
            "operator_confirmation_declined",
            "operator_confirmation_declined",
        ),
        ("presence_unavailable", "operator_confirmation_unavailable"),
        ("request_cancelled", "cancelled"),
        ("route_closed", "operator_confirmation_unavailable"),
        ("summary_invalid", "operator_confirmation_unavailable"),
        ("timeout", "operator_confirmation_unavailable"),
        ("too_many_picks", "invalid_request"),
        ("unknown_field", "invalid_request"),
        ("unknown_method", "unknown_method"),
        ("unsupported", "operator_confirmation_unavailable"),
        ("wrong_type", "invalid_request"),
    ] {
        let phone = ends(name);
        assert_eq!(code_at(&phone, its).as_deref(), Some(expected), "{name}");
        assert_eq!(phone.bar.changes, 1, "{name}");
    }
    for (name, expected) in [
        ("grant.all", None),
        ("grant.people", None),
        ("grant.old-reader", None),
        ("grant.earlier-offer", Some("invalid_request")),
        ("exclusive_conflict", Some("invalid_request")),
    ] {
        let mut phone = as_recorded(&read(&format!("messages/{name}.request")));
        hears(&mut phone, &read(&format!("messages/{name}.reply")));
        let code = code_at(&phone, "@cortexkit/ability-messages");
        assert_eq!(code.as_deref(), expected, "{name}");
        assert_eq!(phone.bar.changes, usize::from(expected.is_some()), "{name}");
    }
}

/// "Mail" is on, and the person has turned it off and saved that.
fn with_mail_off() -> Phone {
    let mut phone = Phone::open(Tab::Abilities);
    phone.tap(enable("mail", false));
    phone.save();
    let (_, what) = &phone.steps[0];
    assert_eq!(what.operation, "ability_access.revoke");
    assert_eq!(
        params(what),
        json!({"agent_id": "agent_1", "ability": "mail"})
    );
    phone
}

#[test]
fn turning_an_ability_off_is_read() {
    let read = |name: &str| fixture(&format!("ability-access-v1/management/{name}.reply.json"));
    // It's also off when the service can't confirm that everything has ended. The list says that something may still end.
    let unconfirmed =
        json!({"outcome": "save_unconfirmed", "message": "A draft may still be finished."});
    for reply in [read("revoke"), unconfirmed] {
        let mut phone = with_mail_off();
        hears(&mut phone, &reply);
        assert_eq!(
            (phone.bar.changes, phone.ability("mail").checked),
            (0, Some(false)),
            "{reply}"
        );
    }
    let mut phone = with_mail_off();
    hears(&mut phone, &read("ability_grants_unavailable"));
    assert_eq!(
        code_at(&phone, "mail").as_deref(),
        Some("ability_grants_unavailable")
    );
    assert_eq!(phone.bar.changes, 1);
}

// The forms of an answer

/// The detail says which ability, how many and why. A service puts it beside the code or into the body.
#[test]
fn the_detail_of_a_refusal_is_read_whichever_way_it_comes() {
    let beside = End::Refused {
        code: "store_failure",
        detail: Some(br#"{"reason":"r"}"#),
    };
    let outcome = End::Answered(br#"{"outcome":"store_failure","detail":{"reason":"r"}}"#);
    let error = End::Answered(br#"{"error":{"code":"store_failure","detail":{"reason":"r"}}}"#);
    for end in [beside, outcome, error] {
        let mut phone = Phone::open(Tab::Plugins);
        phone.tap(switch("drive", true));
        phone.save();
        phone.ends(end);
        let Some(PluginNote::NotSaved(note)) = phone.plugin("drive").note else {
            panic!("{end:?}");
        };
        assert_eq!(
            (note.code.as_deref(), note.reason.as_deref()),
            (Some("store_failure"), Some("r"))
        );
    }
    // A move is a move in every form.
    for end in [
        refused("agent_moving"),
        End::Answered(br#"{"outcome":"agent_moving"}"#),
    ] {
        let mut phone = with_mail_off();
        phone.ends(end);
        assert_eq!(place(&phone), Place::Moving);
    }
}

/// A newer computer may say more about each ability that it has saved. If the page took that for an unreadable answer, a good save
/// would look like a failed one.
#[test]
fn a_saved_ability_may_say_more_than_this_app_knows() {
    let ends = |items: Value| {
        let mut phone = Phone::open(Tab::Abilities);
        phone.answers.choices = choices(None);
        for id in ["calendar", "contacts"] {
            phone.tap(enable(id, true));
            phone.answer_all();
            phone.tap(pick(id, "home"));
        }
        phone.save();
        hears(
            &mut phone,
            &json!({"result": {"items": items, "saved_at": 5}}),
        );
        (phone.bar.changes, phone.bar.said)
    };
    let contacts = json!({"ability": "contacts", "state": "granted"});
    let more =
        json!({"ability": "calendar", "state": "granted", "note": "New", "since": {"ms": 5}});
    assert_eq!(ends(json!([more, contacts])), (0, vec![]));
    // "Granted" with a refusal beside it, or fewer abilities than were sent, is no answer that this app knows. So nobody knows what
    // was saved until the page has read it.
    let no =
        json!({"ability": "calendar", "state": "granted", "refusal": {"code": "ability_changed"}});
    assert_eq!(ends(json!([no, contacts])), (2, vec![Said::NotKnown]));
    assert_eq!(ends(json!([contacts])), (2, vec![Said::NotKnown]));
}

#[test]
fn an_answer_that_cannot_be_read_says_nothing() {
    for body in [
        &b"{\"result\""[..],
        b"[]",
        br#"{"result":{}}"#,
        br#"{"result":{"revision":"2","state":"on"}}"#,
    ] {
        for (tab, tap) in [
            (Tab::Tools, check("code", false)),
            (Tab::Plugins, switch("drive", true)),
            (Tab::Abilities, enable("mail", false)),
        ] {
            let mut phone = Phone::open(tab);
            phone.tap(tap);
            phone.save();
            phone.ends(End::Answered(body));
            assert_eq!(
                (phone.bar.changes, &phone.bar.said[..]),
                (1, &[Said::NotKnown][..])
            );
        }
    }
}

/// Which calls wait for each other, and which can take five minutes, because the computer asks the person first.
#[test]
fn each_call_names_its_lane_and_whether_the_person_is_asked() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.event(Event::Shows(Tab::Plugins));
    phone.answer_all();
    for tap in [
        check("code", false),
        switch("drive", true),
        switch("notion", false),
        enable("mail", false),
        enable("calendar", true),
    ] {
        phone.tap(tap);
    }
    phone.answer_all();
    phone.tap(pick("calendar", "home"));
    phone.save();
    let mut went = Vec::new();
    while let Some((_, what)) = phone.steps.first().cloned() {
        went.push((
            what.service,
            what.operation,
            what.lane.clone(),
            what.asks_the_person,
        ));
        phone.is_done(2);
    }
    let one = |service, operation, lane: &str, asks| (service, operation, lane.to_owned(), asks);
    assert_eq!(
        went,
        [
            one(
                "prefrontal",
                "agent.configure",
                "configuration agent_1",
                false
            ),
            one("plexus", "plugin_access.grant", "permissions", true),
            one("cingulate", "permissions.revoke", "permissions", true),
            one(
                "cerebellum",
                "ability_access.grant",
                "abilities agent_1",
                true
            ),
            one(
                "cerebellum",
                "ability_access.revoke",
                "abilities agent_1",
                false
            ),
        ]
    );
}

// After a lost answer

/// "Mail" is on with "Work", and "Home" was added. That it's on proves nothing: only the choice says what was saved.
#[test]
fn an_ability_in_doubt_counts_as_saved_only_with_the_choice_that_was_sent() {
    let saves = |saved: Option<&[&str]>, digest: &str| {
        let mut phone = Phone::open(Tab::Abilities);
        phone.event(Event::OpensAbility {
            id: "mail".into(),
            is_open: true,
        });
        phone.tap(pick("mail", "home"));
        phone.save();
        assert_eq!(
            params(&phone.steps[0].1)["picks"],
            json!({"calendar": ["work", "home"]})
        );
        phone.ends(End::NotKnown);
        phone.answers.choices = choices(saved);
        phone.answers.choices["reach_digest"] = digest.into();
        let list = phone.takes_read("ability_access.list");
        let body = phone.answers.abilities.clone();
        phone.answer(&list, &body);
        assert_eq!(phone.bar.changes, 1, "the list says only that it's on");
        phone.answer_all();
        assert_eq!(phone.steps, []);
        phone
    };
    let phone = saves(Some(&["home", "work"]), "sha256:1");
    assert_eq!((phone.bar.changes, &phone.bar.said[..]), (0, &[][..]));
    assert_eq!(phone.ability("mail").note, None);
    // The same was saved, and since then the computer offers something else.
    assert_eq!(
        saves(Some(&["home", "work"]), "sha256:2").bar.changes,
        0,
        "it's what was sent"
    );
    let phone = saves(Some(&["work"]), "sha256:1");
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (1, &[Said::NotKnown][..])
    );
    assert_eq!(phone.ability("mail").note, Some(AbilityNote::NotKnown));
    // Nobody can say what is chosen.
    assert_eq!(saves(None, "sha256:1").bar.changes, 1);
}

#[test]
fn what_was_switched_in_doubt_stands_in_its_list() {
    let mut phone = with_mail_off();
    phone.ends(End::NotKnown);
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (1, &[Said::NotKnown][..])
    );
    // It isn't sent again by itself: another device can have turned it on again.
    phone.event(Event::Again);
    phone.answer_all();
    assert_eq!(phone.steps, []);
    phone.answers.abilities["abilities"][1] = ability("mail", false);
    phone.event(Event::Again);
    phone.answer_all();
    assert_eq!((phone.bar.changes, &phone.bar.said[..]), (0, &[][..]));
    assert_eq!(phone.ability("mail").note, None);

    for (permission, changes, said) in [
        (Some("plx_7"), 0, vec![Said::Saved]),
        (None, 1, vec![Said::NotKnown]),
    ] {
        let mut phone = Phone::open(Tab::Plugins);
        phone.tap(switch("drive", true));
        phone.save();
        phone.ends(End::NotKnown);
        phone.answers.plugins["plugins"][0] = plugin("drive", permission);
        phone.answer_all();
        assert_eq!((phone.bar.changes, phone.bar.said), (changes, said));
    }
    // It isn't in the list any more, which says nothing about a permission.
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("drive", true));
    phone.save();
    phone.ends(End::NotKnown);
    phone.answers.plugins["plugins"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, phone.bar.said),
        (0, vec![Said::FellOut(vec!["drive".into()])])
    );
}

/// The first send of a flow is lost, and its repeat ends without a word about the first. If the request were forgotten then, the row
/// alone would count, and that says "on" before the flow is set up.
#[test]
fn a_repeat_that_says_nothing_about_the_first_send_leaves_the_doubt() {
    for end in [
        refused("store_busy"),
        End::NotSent,
        refused("agent_moving"),
        End::NotKnown,
    ] {
        let mut phone = Phone::open(Tab::Flows);
        phone.tap(turn("extra", true));
        phone.save();
        let (id, first) = phone.step();
        phone.event(Event::Ended(id, End::NotKnown));
        phone.answer_all();
        phone.save();
        let (id, second) = phone.step();
        assert_eq!(first, second);
        phone.event(Event::Ended(id, end));
        phone.answers.configuration["other"]["flows"][0]["checked"] = true.into();
        phone.answer_all();
        assert_eq!(phone.bar.changes, 1, "{end:?}");
        assert!(phone.bar.said.contains(&Said::BeingSetUp), "{end:?}");
        // Now it's held, and that doesn't end with such a repeat either.
        phone.save();
        let (id, third) = phone.step();
        assert_eq!(first, third, "{end:?}");
        phone.event(Event::Ended(id, end));
        phone.answer_all();
        assert!(phone.flow("extra").is_being_set_up, "{end:?}");
        phone.save();
        assert_eq!(phone.steps[0].1, first, "{end:?}");
        phone.is_done(2);
        phone.answers.configuration["revision"] = 2.into();
        phone.answer_all();
        assert_eq!(phone.bar.said, [Said::Saved], "{end:?}");
    }
}

/// The first send of "extra" is lost. The next save sends it under a new revision, and it's done. Then nobody has to ask about the
/// first one any more, although the row says that the flow is on.
#[test]
fn an_answer_to_a_newer_request_settles_the_older_one() {
    let mut phone = Phone::open(Tab::Flows);
    phone.tap(turn("extra", true));
    phone.save();
    let (id, first) = phone.step();
    phone.event(Event::Ended(id, End::NotKnown));
    phone.answer_all();
    phone.tap(turn("tidy", false));
    phone.save();
    phone.is_done(2);
    let (id, second) = phone.step();
    assert_ne!(params(&first)["requestKey"], params(&second)["requestKey"]);
    phone.event(Event::Ended(id, End::Answered(&yes(&second, 3))));
    phone.answers.configuration["revision"] = 3.into();
    phone.answers.configuration["flows"][0]["checked"] = false.into();
    phone.answers.configuration["other"]["flows"][0]["checked"] = true.into();
    phone.answer_all();
    assert_eq!(phone.bar.said, [Said::Saved]);
    assert_eq!((phone.bar.changes, phone.bar.can_save), (0, false));
}

/// The save has two requests: one for a tool, and then one for a flow. The answer to the first is lost, so the second never goes. The
/// row of the flow says that it's on all the same, because a request from before an end of the app is still setting it up.
#[test]
fn a_flow_that_never_went_is_not_said_to_be_saved_because_of_its_row() {
    let mut phone = with_a_tool_and_a_flow();
    phone.ends(End::NotKnown);
    phone.answers.configuration["revision"] = 2.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.answers.configuration["other"]["flows"][0]["checked"] = true.into();
    phone.answer_all();
    assert_eq!(phone.steps, []);
    assert_eq!((phone.bar.changes, &phone.bar.said[..]), (0, &[][..]));
}

/// The person has changed their mind after the first flow, and both requests have arrived late. Each needs its own answer.
#[test]
fn two_flows_that_are_being_set_up_are_both_asked_again() {
    let mut phone = Phone::open(Tab::Flows);
    let mut sent = Vec::new();
    for package in ["extra", "more"] {
        phone.tap(turn(package, true));
        phone.save();
        let (id, what) = phone.step();
        phone.event(Event::Ended(id, End::NotKnown));
        phone.answer_all();
        phone.tap(turn(package, false));
        sent.push(what);
    }
    for package in ["extra", "more"] {
        phone.tap(turn(package, true));
    }
    for place in 0..2 {
        phone.answers.configuration["other"]["flows"][place]["checked"] = true.into();
    }
    phone.event(Event::SessionUp);
    phone.answer_all();
    assert_eq!(phone.bar.changes, 2);
    assert!(phone.flow("extra").is_being_set_up && phone.flow("more").is_being_set_up);
    phone.save();
    for (place, what) in sent.iter().enumerate() {
        assert_eq!(phone.steps[0].1, *what);
        phone.is_done(2 + place as i64);
    }
    phone.answers.configuration["revision"] = 3.into();
    phone.answer_all();
    assert_eq!(phone.bar.said, [Said::Saved]);
}

/// A computer looks at the key before anything else. So a "no" about the request itself proves that the first one wasn't done either.
#[test]
fn a_repeat_that_is_refused_for_what_it_wants_ends_the_doubt() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    phone.save();
    let (id, first) = phone.step();
    phone.event(Event::Ended(id, End::NotKnown));
    phone.answer_all();
    phone.save();
    assert_eq!(phone.steps[0].1, first);
    phone.ends(refused("item_locked"));
    phone.answer_all();
    assert!(!phone.bar.said.contains(&Said::NotKnown));
    phone.save();
    let (_, third) = phone.step();
    assert_ne!(params(&third)["requestKey"], params(&first)["requestKey"]);
}

// Reasons that a program can read

/// What the page shows after such a reply, as text.
fn after(operation: &str, reply: &Value) -> String {
    let mut phone = Phone::closed(Answers {
        abilities: json!({"abilities": [ability("calendar", operation == "ability_access.revoke")]}),
        choices: choices(None),
        ..Answers::default()
    });
    phone.event(Event::Opens(Tab::Abilities));
    let comes = |phone: &mut Phone, operation: &str| {
        let read = phone.takes_read(operation);
        let body = reply.to_string();
        let detail = reply.get("detail").map(|detail| detail.to_string());
        let came = match (reply["code"].as_str(), reply.get("result")) {
            (Some(code), None) => Came::Refused {
                code,
                detail: detail.as_ref().map(|detail| detail.as_bytes()),
            },
            _ => Came::Answer(body.as_bytes()),
        };
        phone.event(Event::Heard(read.id, came));
    };
    match operation {
        "ability_access.list" => comes(&mut phone, operation),
        "ability_access.choices" => {
            phone.answer_all();
            phone.tap(enable("calendar", true));
            comes(&mut phone, operation);
        }
        _ => {
            phone.answer_all();
            let on = operation == "ability_access.grant";
            phone.tap(enable("calendar", on));
            phone.answer_all();
            if on {
                phone.tap(pick("calendar", "home"));
            }
            phone.save();
            hears(&mut phone, reply);
        }
    }
    let frame = phone.frame.as_ref().map(|frame| frame.place);
    let mut rows = phone.rows(Tab::Abilities);
    for line in &mut rows {
        if let Row::Ability(row) = &mut line.row
            && let Some(AbilityNote::NotSaved(why)) = &mut row.note
        {
            why.reasons = None;
        }
    }
    let refused = phone.frame.as_ref().and_then(|it| it.refused.clone());
    format!(
        "{frame:?} {refused:?} {:?} {rows:#?}",
        says_the_same(&phone)
    )
}

#[test]
fn reasons_beside_an_answer_about_abilities_change_nothing_on_the_page() {
    let folder = "causes-cerebellum-v1-pretag";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut counts = std::collections::BTreeMap::<String, u32>::new();
    for file in std::fs::read_dir(root.join(folder)).expect("the samples") {
        let name = file.expect("a file").file_name();
        let name = name.to_str().expect("a name");
        let reply = fixture(&format!("{folder}/{name}"));
        let before = without_causes(&reply);
        assert_ne!(reply, before, "{name} has reasons");
        let mut parts = name.splitn(3, '.');
        let operation = format!("{}.{}", parts.next().unwrap(), parts.next().unwrap());
        assert_eq!(
            after(&operation, &reply),
            after(&operation, &before),
            "{name}"
        );
        *counts.entry(operation).or_default() += 1;
    }
    let counts: Vec<(&str, u32)> = counts
        .iter()
        .map(|(name, count)| (&**name, *count))
        .collect();
    assert_eq!(
        counts,
        [
            ("ability_access.choices", 17),
            ("ability_access.grant", 25),
            ("ability_access.list", 3),
            ("ability_access.revoke", 2),
        ]
    );
}
