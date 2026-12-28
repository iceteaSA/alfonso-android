//! From "Save" to "Saved", with every "no" in between.

use crate::support::*;

/// A page with one change for each step that there is.
fn with_everything() -> Phone {
    let mut answers = Answers::default();
    answers.plugins["plugins"]
        .as_array_mut()
        .unwrap()
        .push(plugin("maps", None));
    answers.abilities["abilities"]
        .as_array_mut()
        .unwrap()
        .push(ability("notes", true));
    let mut phone = Phone::opens(answers, Tab::Abilities);
    phone.event(Event::Shows(Tab::Plugins));
    phone.event(Event::Shows(Tab::Skills));
    phone.answer_all();
    for tap in [
        check("code", false),
        turn("tidy", false),
        turn("extra", true),
        turn("more", true),
        switch("drive", true),
        switch("notion", false),
        enable("mail", false),
        enable("calendar", true),
    ] {
        phone.tap(tap);
    }
    phone.answer_all();
    phone.tap(pick("calendar", "home"));
    assert_eq!(
        (phone.bar.changes, phone.bar.can_save),
        (8, true),
        "{:?}",
        phone.bar
    );
    phone
}

/// The computer has done all of it.
fn is_saved(phone: &mut Phone) {
    let now = &mut phone.answers.configuration;
    now["revision"] = 4.into();
    now["capabilities"][1]["checked"] = false.into();
    now["flows"][0]["checked"] = false.into();
    for place in 0..2 {
        now["other"]["flows"][place]["checked"] = true.into();
    }
    phone.answers.plugins = json!({"plugins": [plugin("drive", Some("plx_9")), plugin("notion", None), plugin("maps", None)]});
    phone.answers.abilities["abilities"][0]["state"] = "granted".into();
    phone.answers.abilities["abilities"][1]["state"] = "none".into();
    phone.answers.choices = choices(Some(&["work", "home"]));
}

#[test]
fn the_parts_go_one_after_the_other_in_their_order() {
    let mut phone = with_everything();
    phone.save();
    assert!(phone.bar.is_saving && !phone.bar.can_leave && !phone.frame.as_ref().unwrap().is_open);
    let mut went = Vec::new();
    let mut revision = 1;
    while !phone.steps.is_empty() {
        let (id, what) = phone.step();
        went.push(what.operation);
        if what.operation == "agent.configure" {
            let sent = params(&what);
            assert_eq!(
                sent["expectedRevision"], revision,
                "each names what the one before has left"
            );
            let changes = sent["changes"].as_array().unwrap().len();
            assert_eq!(
                changes,
                if revision == 1 { 2 } else { 1 },
                "a flow to add goes alone"
            );
            revision += 1;
        }
        let body = yes(&what, revision);
        // Nothing can be changed meanwhile.
        let before = phone.makeup.to_keep();
        phone.tap(check("web", true));
        assert_eq!(phone.makeup.to_keep(), before);
        if phone.steps.is_empty() && went.len() == 7 {
            is_saved(&mut phone);
        }
        phone.event(Event::Ended(id, End::Answered(&body)));
    }
    assert_eq!(
        went,
        [
            "agent.configure",
            "agent.configure",
            "agent.configure",
            "plugin_access.grant",
            "permissions.revoke",
            "ability_access.grant",
            "ability_access.revoke"
        ]
    );
    assert_eq!(
        phone.bar.said,
        [],
        "it isn't said before the computer has shown it"
    );
    phone.answer_all();
    assert_eq!(
        (&phone.bar.said[..], phone.bar.changes),
        (&[Said::Saved][..], 0)
    );
    assert!(!phone.bar.is_saving);
    assert_eq!(phone.plugin("drive").checked, Some(true));
    assert_eq!(phone.plugin("notion").checked, Some(false));
}

#[test]
fn a_no_ends_the_save_only_when_a_skill_was_in_it() {
    let mut phone = with_everything();
    phone.save();
    phone.ends(refused("item_locked"));
    assert_eq!(
        phone.steps[0].1.operation, "agent.configure",
        "the flow goes under the same revision"
    );
    assert_eq!(params(&phone.steps[0].1)["expectedRevision"], 1);

    let mut phone = with_everything();
    phone.tap(choose("notes", SkillWish::To(Use::Off), "s1"));
    phone.save();
    assert_eq!(params(&phone.steps[0].1)["skillInventoryRevision"], "s1");
    phone.ends(refused("item_locked"));
    assert_eq!(phone.steps, []);
    phone.answer_all();
    let refusal = Said::Refused {
        code: "item_locked".into(),
        reason: None,
        reasons: None,
    };
    assert_eq!(
        (&phone.bar.said[..], phone.bar.changes),
        (&[refusal][..], 9)
    );
}

#[test]
fn a_change_by_somebody_else_leaves_the_flows_and_lets_the_others_go() {
    let mut phone = with_everything();
    phone.save();
    phone.ends(refused("configuration_changed"));
    assert_eq!(phone.steps[0].1.operation, "plugin_access.grant");
    for _ in 0..4 {
        phone.ends(refused("store_failure"));
    }
    phone.answer_all();
    assert_eq!(phone.bar.said[0], Said::Changed);
    assert_eq!(phone.bar.changes, 8);
}

#[test]
fn a_list_of_skills_that_is_not_true_any_more_takes_the_choices_with_it() {
    for code in ["skill_inventory_stale", "skill_source_unavailable"] {
        let mut phone = Phone::open(Tab::Skills);
        phone.tap(choose("notes", SkillWish::To(Use::Off), "s1"));
        phone.tap(check("code", false));
        phone.save();
        phone.ends(refused(code));
        phone.answer_all();
        assert_eq!(phone.bar.changes, 1);
        assert!(phone.bar.said.contains(&Said::SkillsChanged), "{code}");
        assert!(
            phone
                .bar
                .said
                .iter()
                .any(|said| matches!(said, Said::Refused { .. }))
        );
    }
}

/// Its change is saved, and only the setup isn't done. "Nothing was saved" would be wrong.
#[test]
fn a_flow_whose_setup_nobody_has_confirmed_is_never_called_unsaved() {
    let detail =
        br#"{"causes":[{"code":"automation_change_open","group":"wait","started":"yes"}]}"#;
    for (code, detail) in [
        ("flow_change_unconfirmed", None),
        ("flow_change_unconfirmed", Some(&detail[..])),
        // Whatever another code is called, its cause says that something was changed.
        ("a_code_of_tomorrow", Some(&detail[..])),
    ] {
        let mut phone = Phone::open(Tab::Flows);
        phone.tap(turn("extra", true));
        phone.save();
        phone.ends(End::Refused { code, detail });
        // The page is read anew, and what isn't there by then stays marked.
        assert!(!phone.reads.is_empty(), "{code}");
        phone.answer_all();
        assert_eq!(phone.bar.said, [Said::NotKnown], "{code}");
        assert!(phone.flow("extra").not_saved.is_none(), "{code}");
    }
}

#[test]
fn a_flow_that_is_being_set_up_is_asked_again_before_anything_else() {
    let mut phone = Phone::open(Tab::Flows);
    phone.tap(turn("extra", true));
    phone.save();
    let (id, first) = phone.step();
    let pending = End::Refused {
        code: "flow_change_unconfirmed",
        detail: Some(br#"{"retryable":true}"#),
    };
    // Its row says already that it's on.
    phone.answers.configuration["other"]["flows"][0]["checked"] = true.into();
    phone.event(Event::Ended(id, pending));
    phone.answer_all();
    assert_eq!(
        (&phone.bar.said[..], phone.bar.changes),
        (&[Said::BeingSetUp][..], 1)
    );
    assert!(phone.flow("extra").is_being_set_up && !phone.flow("extra").can_change);
    // It was sent, so an end of the app doesn't bring it back.
    assert_eq!(phone.makeup.to_keep(), None);
    phone.tap(check("code", false));
    phone.save();
    let (id, second) = phone.step();
    assert_eq!(first, second, "the very same request");
    phone.event(Event::Ended(id, End::Answered(&yes(&second, 2))));
    let (id, third) = phone.step();
    assert_eq!(params(&third)["expectedRevision"], 2);
    assert_ne!(params(&third)["requestKey"], params(&second)["requestKey"]);
    phone.answers.configuration["revision"] = 3.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.event(Event::Ended(id, End::Answered(&yes(&third, 3))));
    phone.answer_all();
    assert_eq!(phone.bar.said, [Said::Saved]);

    // Something else holds the draft, and the flow is asked all the same.
    let mut phone = Phone::open(Tab::Flows);
    phone.tap(turn("extra", true));
    phone.save();
    phone.ends(pending);
    phone.answer_all();
    phone.answers.configuration["capabilities"][1]["state"] = "catalog_unavailable".into();
    phone.tap(Tap::Way {
        tag: "code".into(),
        way: Way::Pinned,
    });
    phone.event(Event::SessionUp);
    phone.answer_all();
    assert!(phone.bar.hold.is_some() && phone.bar.can_save);
    phone.save();
    phone.is_done(2);
    assert_eq!(phone.steps, []);
}

/// The answer is lost, and the row says that the flow is on. That can be true before it's set up, so it isn't said to be saved.
#[test]
fn a_flow_in_doubt_is_only_saved_when_the_computer_says_so_to_its_request() {
    let mut phone = Phone::open(Tab::Flows);
    phone.tap(turn("extra", true));
    phone.save();
    let (id, first) = phone.step();
    phone.event(Event::Ended(id, End::NotKnown));
    phone.answers.configuration["other"]["flows"][0]["checked"] = true.into();
    // Another device has raised the revision meanwhile.
    phone.answers.configuration["revision"] = 2.into();
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (1, &[Said::BeingSetUp][..])
    );
    phone.save();
    let (id, second) = phone.step();
    assert_eq!(first, second);
    phone.event(Event::Ended(id, End::Answered(&yes(&second, 2))));
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (0, &[Said::Saved][..])
    );
}

#[test]
fn a_flow_that_was_refused_says_so_on_its_row() {
    let mut phone = Phone::open(Tab::Flows);
    phone.tap(turn("extra", true));
    phone.save();
    phone.ends(End::Refused {
        code: "flow_change_refused",
        detail: Some(br#"{"code":"version_revoked"}"#),
    });
    phone.answer_all();
    let note = phone.flow("extra").not_saved.expect("a note");
    assert_eq!(
        (note.code.as_deref(), note.reason.as_deref()),
        (Some("flow_change_refused"), Some("version_revoked"))
    );
    assert_eq!((phone.bar.changes, &phone.bar.said[..]), (1, &[][..]));
}

/// Nobody knows what became of it. The page reads, and what isn't there stays marked. The same changes go under the same key.
#[test]
fn a_doubt_ends_the_save_and_the_next_reading_decides() {
    let mut phone = with_everything();
    phone.save();
    let (id, first) = phone.step();
    phone.event(Event::Ended(id, End::NotKnown));
    assert_eq!(phone.steps, []);
    phone.answer_all();
    assert_eq!(
        (&phone.bar.said[..], phone.bar.changes),
        (&[Said::NotKnown][..], 8)
    );
    phone.save();
    assert_eq!(
        params(&phone.steps[0].1),
        params(&first),
        "revision and changes are the same"
    );
    phone.ends(End::NotKnown);
    // This time it was done.
    phone.answers.configuration["revision"] = 2.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.answers.configuration["flows"][0]["checked"] = false.into();
    phone.answer_all();
    assert_eq!((&phone.bar.said[..], phone.bar.changes), (&[][..], 6));

    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    phone.save();
    phone.ends(End::NotKnown);
    phone.answers.configuration["revision"] = 2.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.answer_all();
    assert_eq!(phone.bar.said, [Said::Saved], "it has turned out well");

    // The change is gone from the draft because the list of the skills is another one, and not because it was saved.
    let mut phone = Phone::open(Tab::Skills);
    phone.tap(choose("notes", SkillWish::To(Use::Off), "s1"));
    phone.save();
    phone.ends(End::NotKnown);
    phone.answers.configuration["skillInventory"]["revision"] = "s2".into();
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (0, &[Said::SkillsChanged][..])
    );
}

#[test]
fn a_service_that_is_not_there_costs_only_its_own_parts() {
    let mut phone = with_everything();
    phone.save();
    phone.ends(End::NotSent);
    assert_eq!(
        phone.steps[0].1.operation, "plugin_access.grant",
        "the flows would wait for the same service"
    );
    phone.ends(End::NotSent);
    phone.ends(End::NotSent);
    phone.ends(End::NotSent);
    assert_eq!(phone.steps, []);
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (8, &[Said::NotSaved][..])
    );
    let nothing = |turning_on| NotSaved {
        code: None,
        reason: None,
        token: None,
        turning_on,
        reasons: None,
    };
    assert_eq!(
        phone.plugin("notion").note,
        Some(PluginNote::NotSaved(nothing(false)))
    );
    assert_eq!(
        phone.ability("calendar").note,
        Some(AbilityNote::NotSaved(nothing(true)))
    );
}

/// The app is away or the page is closed. Nothing is turned on while nobody is looking.
#[test]
fn nothing_goes_on_without_the_person() {
    for leaves in [Event::InFront(false), Event::Closes] {
        let mut phone = with_everything();
        phone.save();
        let kept = phone.makeup.to_keep().expect("the rest");
        phone.event(leaves);
        phone.is_done(2);
        assert_eq!(phone.steps, []);
        phone.answers.configuration["revision"] = 2.into();
        phone.answers.configuration["capabilities"][1]["checked"] = false.into();
        phone.answers.configuration["flows"][0]["checked"] = false.into();
        phone.answer_all();
        phone.event(Event::InFront(true));
        phone.event(Event::Opens(Tab::Tools));
        phone.answer_all();
        assert_eq!(phone.steps, []);
        assert_eq!(
            (phone.bar.changes, &phone.bar.said[..]),
            (6, &[][..]),
            "the rest is marked"
        );

        // The app has ended instead.
        let answers = phone.answers.clone();
        let mut phone = Phone::with(answers, Some(&kept));
        phone.event(Event::Opens(Tab::Tools));
        phone.answer_all();
        assert_eq!((phone.bar.changes, phone.steps.len()), (6, 0));
        assert!(phone.bar.can_save, "{:?}", phone.bar);
    }
}

#[test]
fn a_plugin_that_was_not_turned_off_is_marked_again() {
    let saves = |end: End<'_>| {
        let mut phone = Phone::open(Tab::Plugins);
        phone.tap(switch("notion", false));
        phone.save();
        let row = phone.plugin("notion");
        assert_eq!(
            (row.checked, row.note, phone.bar.changes),
            (Some(false), Some(PluginNote::TurningOff), 1)
        );
        assert_eq!(phone.makeup.to_keep(), None, "it's out");
        phone.ends(end);
        phone
    };
    let mut phone = saves(End::Answered(
        br#"{"outcome":"refused","code":"operator_confirmation_declined"}"#,
    ));
    phone.answer_all();
    let Some(PluginNote::NotSaved(note)) = phone.plugin("notion").note else {
        panic!("a note");
    };
    assert_eq!(note.code.as_deref(), Some("operator_confirmation_declined"));
    assert_eq!((phone.bar.changes, phone.bar.can_save), (1, true));

    // "Revoked", or a lost answer, and the list still has it.
    for end in [
        End::Answered(br#"{"outcome":"revoked"}"#),
        End::NotKnown,
        End::Answered(b"[1"),
    ] {
        let mut phone = saves(end);
        assert_eq!(phone.bar.changes, 0);
        phone.answer_all();
        assert_eq!(phone.plugin("notion").note, Some(PluginNote::StillOn));
        assert_eq!((phone.bar.changes, &phone.bar.said[..]), (1, &[][..]));
    }

    // The computer has it on its list. It isn't marked, can't be switched, and isn't said to be off.
    let mut phone = saves(End::Answered(
        br#"{"outcome":"pending","message":"Waits for work to end."}"#,
    ));
    phone.answer_all();
    let row = phone.plugin("notion");
    let message = Some("Waits for work to end.".into());
    assert_eq!(
        (row.checked, row.can_change, row.note),
        (Some(true), false, Some(PluginNote::NotOffYet { message }))
    );
    assert_eq!((phone.bar.changes, &phone.bar.said[..]), (0, &[][..]));
    phone.event(Event::Again);
    phone.answers.plugins["plugins"][1] = plugin("notion", None);
    phone.answer_all();
    assert_eq!(
        (phone.plugin("notion").checked, phone.plugin("notion").note),
        (Some(false), None)
    );

    // The person has thrown it away meanwhile.
    let mut phone = saves(End::NotKnown);
    let list = phone.takes_read("plugin_access.list");
    phone.answer_all();
    phone.event(Event::Heard(list.id, Came::NoAnswer));
    phone.event(Event::Discard);
    phone.event(Event::Again);
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, phone.plugin("notion").note),
        (0, Some(PluginNote::StillOn))
    );
}

/// Another device has turned it on again, under another permission. That is a new decision, and nothing here was saved.
#[test]
fn a_plugin_that_somebody_else_has_turned_on_again_is_not_said_to_be_saved() {
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("notion", false));
    phone.save();
    phone.ends(End::NotKnown);
    phone.answers.plugins["plugins"][1]["permission_id"] = "plx_8".into();
    phone.answer_all();
    assert_eq!((phone.bar.changes, &phone.bar.said[..]), (0, &[][..]));
    assert_eq!(phone.plugin("notion").note, Some(PluginNote::StillOn));
}

/// "Home" was to be added to "Work", and is gone when the answer is lost. What is left of the choice is what was there before.
#[test]
fn a_choice_that_is_not_possible_any_more_is_not_said_to_be_saved() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.event(Event::OpensAbility {
        id: "mail".into(),
        is_open: true,
    });
    phone.tap(pick("mail", "home"));
    phone.save();
    phone.ends(End::NotKnown);
    phone.answers.choices["sections"][0]["options"]
        .as_array_mut()
        .unwrap()
        .remove(2);
    phone.answer_all();
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (0, &[Said::FellOut(vec!["MAIL".into()])][..])
    );
}

/// The workers are read while a step is out. That isn't the reading at the end.
#[test]
fn an_answer_about_something_else_does_not_end_the_save() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    phone.event(Event::Shows(Tab::Workers));
    phone.save();
    phone.answer_all();
    assert!(phone.bar.is_saving);
    phone.is_done(2);
    assert_eq!(phone.reads.len(), 2);
}

#[test]
fn a_plugin_that_was_just_turned_on_can_be_turned_off_only_under_its_own_permission() {
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("drive", true));
    phone.save();
    phone.is_done(1);
    let list = phone.takes_read("plugin_access.list");
    phone.answer_all();
    phone.event(Event::Heard(list.id, Came::NoAnswer));
    let row = phone.plugin("drive");
    assert_eq!((row.checked, row.can_change), (Some(true), false));
    phone.answers.plugins["plugins"][0] = plugin("drive", Some("plx_5"));
    phone.event(Event::Again);
    phone.answer_all();
    assert!(phone.plugin("drive").can_change);
}

fn with_two_abilities() -> Phone {
    let mut phone = Phone::open(Tab::Abilities);
    phone.answers.choices = choices(None);
    for id in ["calendar", "contacts"] {
        phone.tap(enable(id, true));
        phone.answer_all();
        phone.tap(pick(id, "home"));
    }
    phone.save();
    phone
}

#[test]
fn a_refused_request_for_several_abilities_is_said_once() {
    let mut phone = with_two_abilities();
    phone.ends(refused("operator_confirmation_declined"));
    phone.answer_all();
    assert_eq!(
        (&phone.bar.said[..], phone.bar.changes),
        (&[Said::NotVerified][..], 2)
    );
    assert_eq!(phone.ability("calendar").note, None);

    let mut phone = with_two_abilities();
    let too_long = br#"{"field":"/items","max":1,"reason":"invalid_value"}"#;
    phone.ends(End::Refused {
        code: "invalid_request",
        detail: Some(too_long),
    });
    phone.answer_all();
    assert_eq!(phone.bar.said, [Said::AtMost { most: 1 }]);

    // Only the first one's reason is known.
    let mut phone = with_two_abilities();
    let both = br#"{"ability":"calendar","abilities":["calendar","contacts"]}"#;
    phone.ends(End::Refused {
        code: "ability_setup_declined",
        detail: Some(both),
    });
    phone.answer_all();
    assert_eq!(phone.bar.said, [Said::NotSaved]);
    assert!(phone.ability("calendar").note.is_some() && phone.ability("contacts").note.is_none());
}

#[test]
fn abilities_whose_choices_have_changed_are_chosen_again() {
    let mut phone = with_two_abilities();
    let both = br#"{"ability":"calendar","abilities":["calendar","contacts"]}"#;
    phone.ends(End::Refused {
        code: "ability_changed",
        detail: Some(both),
    });
    assert!(!phone.bar.can_save);
    phone.answer_all();
    for id in ["calendar", "contacts"] {
        assert_eq!(phone.picked(id), [], "nothing is guessed");
        assert!(phone.ability(id).is_open && phone.ability(id).note.is_some());
    }
    assert!(matches!(phone.bar.hold, Some(Hold::Choose { .. })));
    phone.tap(pick("calendar", "work"));
    phone.tap(pick("contacts", "work"));
    assert!(phone.bar.can_save);
}

#[test]
fn a_computer_that_takes_one_ability_at_a_time_gets_one_at_a_time() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.answers.abilities["grant_items"] = Value::Null;
    phone.event(Event::SessionUp);
    phone.answer_all();
    phone.answers.choices = choices(None);
    for id in ["calendar", "contacts"] {
        phone.tap(enable(id, true));
        phone.answer_all();
        phone.tap(pick(id, "home"));
    }
    phone.save();
    for id in ["calendar", "contacts"] {
        let sent = params(&phone.steps[0].1);
        assert_eq!(
            (&sent["ability"], &sent["items"]),
            (&json!(id), &Value::Null)
        );
        phone.is_done(1);
    }
}

#[test]
fn a_fonso_that_moves_can_be_changed_again_and_one_that_has_moved_cannot() {
    let mut phone = with_everything();
    phone.save();
    phone.ends(refused("agent_moving"));
    assert_eq!(phone.steps, []);
    let place = |phone: &Phone| phone.frame.as_ref().unwrap().place;
    assert_eq!(place(&phone), Place::Moving);
    phone.answer_all();
    assert_eq!(
        (place(&phone), phone.bar.changes, phone.bar.can_save),
        (Place::Here, 8, true)
    );

    // By the app's own list it's still moving, whatever its old computer goes on answering.
    phone.event(Event::Runs(Place::Moving));
    phone.event(Event::SessionUp);
    phone.answer_all();
    assert_eq!(
        (place(&phone), &phone.bar.hold),
        (Place::Moving, &Some(Hold::Moved(Place::Moving)))
    );
    phone.tap(check("web", true));
    assert_eq!(phone.bar.changes, 8);
    phone.event(Event::Runs(Place::Here));
    phone.answer_all();
    assert!(phone.bar.can_save);

    phone.save();
    phone.ends(refused("agent_held_elsewhere"));
    phone.answer_all();
    assert_eq!(
        (place(&phone), phone.bar.changes, phone.makeup.to_keep()),
        (Place::Elsewhere, 0, None)
    );
    phone.event(Event::Runs(Place::Here));
    phone.answer_all();
    phone.tap(check("code", false));
    assert_eq!(
        (place(&phone), phone.bar.changes),
        (Place::Elsewhere, 0),
        "the other computer has a page of its own"
    );
}

#[test]
fn what_is_read_during_a_save_waits_for_its_end() {
    let mut phone = with_everything();
    phone.event(Event::Shows(Tab::Abilities));
    phone.event(Event::SessionUp);
    phone.save();
    let step = phone.step();
    // It was asked before the save, and it's older than what the save has done.
    while let Some(read) = phone.reads.pop() {
        phone.event(Event::Heard(read.id, Came::Answer(b"{}")));
    }
    assert_eq!(
        (phone.bar.changes, phone.frame.as_ref().unwrap().silent),
        (8, None)
    );
    phone.event(Event::Ended(step.0, End::NotKnown));
    let mut asked: Vec<&str> = phone.reads.iter().map(|read| read.operation).collect();
    asked.sort();
    asked.dedup();
    assert_eq!(asked, ["ability_access.list", "agent.configuration"]);
}
