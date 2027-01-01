//! What is made of one row: its name, how it stands, its schedule and everything else on the card and the sheet.

use crate::support::*;

fn shown(row: Value) -> Card {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d", &[row]));
    let cards = phone.cards();
    assert_eq!(cards.len(), 1);
    Card::clone(&cards[0])
}

fn sheet(row: Value) -> Sheet {
    let id = row["flow_id"].as_str().unwrap().to_owned();
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d", &[row]));
    assert!(phone.all.open(&key(0, &id)));
    phone.sheet()
}

fn failed() -> Value {
    json!({"last_run": {"at_ms": NOW, "outcome": "failed"}})
}

#[test]
fn how_it_stands_is_the_first_that_fits() {
    let off = |row: Value| {
        with(
            row,
            json!({"persona": {"package": "p", "id": "alfonso", "off": true}}),
        )
    };
    let waits = |more: Value| with(with(flow("a"), json!({"state": "pending_approval"})), more);
    let by_owner = json!({"disabled": {"by": "owner", "reason": "Paused by agent"}});
    let moved = json!({"disabled": {"by": "owner", "reason": "moved_pending_approval"}});
    // Recorded ones stand in `flows-phone-v1-moved`. They have the state of one that was never approved.
    let by_move = |reason: Value| {
        with(
            paused("a"),
            json!({"disabled": {"by": "move", "reason": reason}}),
        )
    };
    let sentence = "Its tool isn\u{2019}t on this computer yet. Install it, then turn this on.";
    let after_move = |says: &str| Standing::AfterMove {
        says: TheirWords(says.into()),
    };
    let juniper = || Some(FonsoId::from("juniper"));
    for (row, standing) in [
        (
            off(with(paused("a"), failed())),
            Standing::TurnedOff { fonso: juniper() },
        ),
        (with(paused("a"), failed()), Standing::Paused { by: None }),
        (
            with(paused("a"), by_owner),
            Standing::Paused { by: juniper() },
        ),
        (
            with(with(paused("a"), moved), failed()),
            Standing::WaitsAfterMove,
        ),
        (
            by_move(json!("moved_pending_approval")),
            Standing::WaitsAfterMove,
        ),
        (by_move(json!(sentence)), after_move(sentence)),
        (
            by_move(json!(format!("a\u{202e}b\n{}", "x".repeat(3_000)))),
            after_move(&format!("a b {}…", "x".repeat(1_996))),
        ),
        (by_move(Value::Null), Standing::Paused { by: None }),
        (
            waits(json!({"disabled": {"by": "move", "reason": "moved_pending_approval"}})),
            Standing::WaitsAfterMove,
        ),
        (
            waits(json!({"disabled": {"by": "move", "reason": sentence}})),
            after_move(sentence),
        ),
        (
            waits(json!({"waiting_on": "keys", "disabled": {"by": "move", "reason": sentence}})),
            Standing::WaitsForKey,
        ),
        (waits(failed()), Standing::WaitsForApproval),
        (waits(json!({"waiting_on": "keys"})), Standing::WaitsForKey),
        (
            waits(json!({"waiting_on": "keys", "install_decline_reason": "keys_ended"})),
            Standing::NotInstalled(Decline::KeysRefused),
        ),
        (
            waits(json!({"install_decline_reason": "tomorrow"})),
            Standing::NotInstalled(Decline::Other),
        ),
        (with(flow("a"), failed()), Standing::LastRunFailed),
        (
            with(
                with(flow("a"), failed()),
                json!({"state": "needs_reconcile"}),
            ),
            Standing::LastRunFailed,
        ),
        (
            reminder("a", "2027-05-01T00:30:00Z", "x"),
            Standing::Waiting,
        ),
        (
            with(
                reminder("a", "2027-05-01T00:30:00Z", "x"),
                json!({"last_run": {"at_ms": NOW, "outcome": "succeeded"}}),
            ),
            Standing::Running,
        ),
        (flow("a"), Standing::Running),
        (
            with(flow("a"), json!({"state": "needs_reconcile"})),
            Standing::NeedsReconciling,
        ),
        (
            with(flow("a"), json!({"state": "asleep"})),
            Standing::Other {
                word: Some(text("asleep")),
            },
        ),
        (
            with(flow("a"), json!({"state": "A sentence."})),
            Standing::Other { word: None },
        ),
    ] {
        assert_eq!(shown(row.clone()).standing, standing, "{row}");
    }
}

#[test]
fn a_name_is_made_of_its_parts_or_of_what_comes_next() {
    let named = |name: Value| name_of(&shown(with(flow("a"), json!({"name": name}))).name);
    let year_ahead = NOW + 366 * 24 * 60 * MINUTE;
    assert_eq!(
        named(json!({"text": "in UTC", "parts": [
            {"text": "Remind Juniper at "}, {"time_ms": year_ahead}, {"text": " again"}]})),
        format!("Remind Juniper at <{year_ahead}> again")
    );
    for parts in [
        json!([]),
        json!("text"),
        json!([{"text": "Remind"}, {}]),
        json!([{"text": "Remind"}, {"time_ms": "soon"}]),
        json!([{"text": "Remind"}, {"time_ms": -5}]),
        json!([{"text": "Remind"}, {"time_ms": 1e300}]),
        json!([{"time_ms": i64::MAX}]),
        json!([{"text": "Remind", "time_ms": 5}]),
        json!([{"text": "  "}]),
        json!([7]),
        json!(vec![json!({"text": "x"}); 1_000]),
    ] {
        assert_eq!(
            named(json!({"text": "in UTC", "parts": parts})),
            "in UTC",
            "{parts}"
        );
    }
    assert_eq!(named(json!({"text": " ", "parts": []})), "Title of a");
    assert_eq!(named(Value::Null), "Title of a");
    let long = named(json!({"text": "x", "parts": [{"text": "ä".repeat(300)}, {"time_ms": 5}]}));
    assert_eq!(long, format!("{}…<5>", "ä".repeat(200)));

    let no_title = with(flow("a_0123"), json!({"title": "a_0123"}));
    assert_eq!(name_of(&shown(no_title.clone()).name), "a_0123");
    // What is only asked for has nothing but its id and what it does.
    let asked = with(
        no_title,
        json!({"projected": true, "state": "pending_approval"}),
    );
    let card = shown(asked);
    assert_eq!(
        (name_of(&card.name).as_str(), card.does),
        ("It watches the harbor.", None)
    );
}

#[test]
fn letters_that_turn_a_text_around_are_spaces() {
    let row = json!({"title": "Harbor\u{202e}robraH\nnow", "purpose": "\u{2066}"});
    let card = shown(with(flow("a"), row));
    assert_eq!(name_of(&card.name), "Harbor robraH now");
    assert_eq!(card.does, None);
}

#[test]
fn whom_it_reaches() {
    let harbor = json!({"kind": "workspace", "id": "w", "name": "Harbor"});
    let nameless = json!({"kind": "workspace", "id": "w", "name": null});
    for (audience, reaches) in [
        (Value::Null, Reaches::Fonso("juniper".into())),
        (json!({"kind": "global"}), Reaches::EveryFonso),
        (
            json!({"kind": "agent", "id": "zoe"}),
            Reaches::Fonso("zoe".into()),
        ),
        (json!({"kind": "agent"}), Reaches::Unknown),
        (json!({"kind": "planet", "id": "x"}), Reaches::Unknown),
        (json!("global"), Reaches::Unknown),
        (
            nameless,
            Reaches::Workspace {
                id: Some(text("w")),
                name: None,
            },
        ),
    ] {
        let card = shown(with(flow("a"), json!({"audience": audience})));
        assert_eq!(card.reaches, reaches, "{audience}");
    }
    let card = shown(with(flow("a"), json!({"audience": harbor})));
    let Reaches::Workspace {
        name: Some(name), ..
    } = card.reaches
    else {
        panic!("{:?}", card.reaches);
    };
    assert_eq!(name.as_str(), "Harbor");
    assert_eq!(
        shown(with(flow("a"), json!({"owner": null}))).reaches,
        Reaches::Nobody
    );
    assert_eq!(
        shown(with(flow("a"), json!({"owner": 7}))).reaches,
        Reaches::Unknown
    );
}

#[test]
fn a_schedule_is_told_only_when_all_of_it_is_understood() {
    let daily = |on_weekdays, zone: &str| FiresOn::Daily {
        on_weekdays,
        hour: 9,
        minute: 30,
        zone: text(zone),
    };
    let event = json!({"module": "plexus", "name": "pull_request_review"});
    for (when, on) in [
        (
            json!({"repeats": false, "schedule": {"at": "2026-05-01T00:30:00Z"}}),
            FiresOn::Once {
                at: 1_777_595_400_000,
            },
        ),
        (
            json!({"repeats": true, "schedule": {"cron": "30 9 * * 1-5", "tz": "Moon/Tranquility"}}),
            daily(true, "Moon/Tranquility"),
        ),
        (
            json!({"repeats": true, "schedule": {"cron": "30 9 * * *"}}),
            daily(false, "UTC"),
        ),
        (
            json!({"repeats": true, "schedule": {"interval": "6h"}}),
            FiresOn::Every { seconds: 21_600 },
        ),
        (
            json!({"repeats": true, "events": [event]}),
            FiresOn::Event {
                module: text("plexus"),
                name: text("pull_request_review"),
            },
        ),
        // Only half of these would be true.
        (
            json!({"repeats": true, "events": [event], "schedule": {"interval": "6h"}}),
            FiresOn::AsItSays,
        ),
        (
            json!({"repeats": true, "events": [event, event]}),
            FiresOn::AsItSays,
        ),
        (
            json!({"repeats": true, "schedule": {"cron": "0 9 * * 1", "tz": "Europe/Madrid"}}),
            FiresOn::Weekly {
                day: Weekday::Monday,
                hour: 9,
                minute: 0,
                zone: text("Europe/Madrid"),
            },
        ),
        (
            json!({"repeats": true, "schedule": {"cron": "*/15 * * * *", "tz": "Europe/Madrid"}}),
            FiresOn::Every { seconds: 900 },
        ),
        (
            json!({"repeats": true, "schedule": {"cron": "0 9 * * 1,3"}}),
            FiresOn::AsItSays,
        ),
        (
            json!({"repeats": false, "schedule": {"at": "soon"}}),
            FiresOn::AsItSays,
        ),
        (json!({"repeats": true, "schedule": 7}), FiresOn::AsItSays),
        (json!("later"), FiresOn::AsItSays),
        (Value::Null, FiresOn::AsItSays),
    ] {
        let fires = sheet(with(flow("a"), json!({"when": when}))).fires;
        assert_eq!(fires.on, on, "{when}");
        assert_eq!(fires.line.unwrap().as_str(), "every 5 minutes");
    }
}

#[test]
fn where_it_came_from_and_who_puts_it_back() {
    let alfonso = |title: Option<&str>| (text("alfonso"), title.map(str::to_owned));
    let persona = |of: &PersonaName| {
        (
            of.id.clone(),
            of.title.as_ref().map(|title| title.as_str().to_owned()),
        )
    };
    let one = sheet(tidy("a", "juniper"));
    let CameFrom::Persona(from) = &one.came_from else {
        panic!("{:?}", one.came_from);
    };
    assert_eq!(persona(from), alfonso(Some("Alfonso")));
    assert!(matches!(&one.kept_by, Some(KeptBy::Persona(by)) if persona(by) == persona(from)));

    // A Fonso's own copy, although its version has a persona.
    let binding = json!({"persona": {"package": "remind-at", "id": "alfonso", "off": false}});
    let own = with(
        reminder("a", "2027-05-01T00:30:00Z", "Call the printer"),
        binding.clone(),
    );
    let one = sheet(own);
    let CameFrom::Template {
        name,
        title: None,
        by,
    } = &one.came_from
    else {
        panic!("{:?}", one.came_from);
    };
    assert_eq!(
        (&**name, by.clone()),
        ("remind-at", Some(Maker::Fonso("juniper".into())))
    );
    assert_eq!(one.kept_by, None);

    let one = sheet(with(flow("a"), binding));
    assert!(matches!(one.came_from, CameFrom::Persona(_)));
    let kept = json!({"managed_by": {"kind": "module", "module": "magic-context"}});
    let one = sheet(with(flow("a"), kept));
    assert_eq!(one.kept_by, Some(KeptBy::Module(text("magic-context"))));
    assert!(
        matches!(one.came_from, CameFrom::Installed { ref by, .. } if by.as_str() == "juniper")
    );
    let one = sheet(with(
        flow("a"),
        json!({"managed_by": "somebody", "owner": null}),
    ));
    assert_eq!(
        (one.kept_by, one.came_from),
        (Some(KeptBy::Other), CameFrom::NotKnown)
    );
}

#[test]
fn a_newer_version_has_a_line_of_its_own() {
    let update = |update: Value| shown(with(flow("a"), json!({"update_pending": update}))).update;
    let version = 4;
    for (told, line) in [
        (
            json!({"version": 4, "card_id": "card:x"}),
            Some(Update::WaitsForApproval { version }),
        ),
        (
            json!({"version": 4, "card_id": "card:x", "waiting_on": "keys"}),
            Some(Update::WaitsForKey { version }),
        ),
        (
            json!({"version": 4, "card_id": null, "code": "secret_vault_choice_required"}),
            Some(Update::NeedsKey { version }),
        ),
        (
            json!({"version": 4, "card_id": null, "code": "x"}),
            Some(Update::NotAsked { version }),
        ),
        (json!({"version": 4, "card_id": null}), None),
        (json!({"version": "four", "card_id": "card:x"}), None),
        (json!([]), None),
    ] {
        assert_eq!(update(told.clone()), line, "{told}");
    }
    let declined = json!({"install_decline_reason": "keys_deadline_elapsed"});
    let card = shown(with(flow("a"), declined));
    assert_eq!(
        card.update,
        Some(Update::NotInstalled(Decline::KeysTooLate))
    );
    assert_eq!((card.standing, card.version), (Standing::Running, Some(1)));
}

/// Japanese has no spaces, and an id has letters.
#[test]
fn the_card_has_what_somebody_has_written() {
    let params = json!({
        "at": "2027-05-01T00:30:00Z", "until": "2027-05-01 00:30:00 UTC", "agent": "agent_0123456789abcdef",
        "tone": "short", "limit": 3, "text": "Call the printer", "deep": [{"more": "印刷所に電話する"}],
    });
    let words = |card: &Card| -> Vec<String> {
        card.words
            .iter()
            .map(|one| one.as_str().to_owned())
            .collect()
    };
    let card = shown(with(flow("a"), json!({"params": params})));
    assert_eq!(words(&card), ["Call the printer", "印刷所に電話する"]);
    let long = "long words ".repeat(1_000);
    let card = shown(with(
        flow("a"),
        json!({"params": {"a": long, "b": "and more"}}),
    ));
    let [only] = &card.words[..] else {
        panic!("{:?}", card.words);
    };
    assert!(only.as_str().chars().count() <= 201 && only.as_str().ends_with('…'));
    assert!(words(&shown(with(flow("a"), json!({"params": "all"})))).is_empty());
}

#[test]
fn a_hold_and_the_ends() {
    let row = json!({
        "install_hold": {"reason": "catalog_status_stale", "since_ms": 5}, "ends": "first_match", "expires_at_ms": 9,
    });
    let one = sheet(with(flow("a"), row));
    assert_eq!(
        one.card.hold,
        Some(Hold {
            waits_for_computer: true,
            since: Some(5)
        })
    );
    assert_eq!((one.ends_with_first_match, one.ends_at), (true, Some(9)));
    let card = shown(with(
        flow("a"),
        json!({"install_hold": {"reason": "full_moon"}}),
    ));
    assert_eq!(
        card.hold,
        Some(Hold {
            waits_for_computer: false,
            since: None
        })
    );
}
