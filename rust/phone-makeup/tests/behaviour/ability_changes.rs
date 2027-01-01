use std::collections::BTreeMap;

use crate::support::*;

const CALENDAR: &str = "@cortexkit/ability-calendar";
const REMINDERS: &str = "@cortexkit/ability-reminders";
const WORK: &str = "s77c223629b2459a5a2808aca";
const OTHER: &str = "sb043ebca3238b859f51038f4";

fn lists() -> Vec<Value> {
    serde_json::from_str(include_str!(
        "../../fixtures/ability-changes-v1/settings-list.json"
    ))
    .unwrap()
}

fn saves() -> Vec<Value> {
    serde_json::from_str(include_str!(
        "../../fixtures/ability-changes-v1/settings-save.json"
    ))
    .unwrap()
}

fn change(id: &str, on: bool) -> Tap {
    Tap::AbilityChanges { id: id.into(), on }
}

fn pick_in(id: &str, section: &str, value: &str) -> Tap {
    Tap::Pick {
        ability: id.into(),
        section: section.into(),
        id: value.into(),
    }
}

#[test]
fn every_recorded_list_shows_only_the_choices_the_computer_offers() {
    let expected = [
        ("unsupported", None, false),
        ("supported without a grant", Some(false), false),
        ("reading only", Some(false), true),
        ("changes on", Some(true), true),
    ];
    let samples = lists();
    assert_eq!(samples.len(), expected.len());
    for (sample, (name, changes, on)) in samples.into_iter().zip(expected) {
        assert_eq!(sample["case"], name);
        let mut phone = Phone::closed(Answers::default());
        phone.event(Event::Opens(Tab::Abilities));
        let read = phone.takes_read("ability_access.list");
        assert_eq!(read.operation, sample["request"]["method"]);
        assert_eq!(
            serde_json::from_str::<Value>(&read.params).unwrap(),
            json!({"agent_id": "agent_1"})
        );
        phone.event(Event::Heard(
            read.id,
            Came::Answer(sample["reply"].to_string().as_bytes()),
        ));
        phone.answer_all();
        let row = phone.ability(CALENDAR);
        assert_eq!(
            (row.checked, row.saved_changes),
            (Some(on), changes == Some(true)),
            "{name}"
        );
        assert_eq!(row.changes, if on { changes } else { None }, "{name}");
        if !on {
            phone.tap(enable(CALENDAR, true));
            phone.answer_all();
            assert_eq!(phone.ability(CALENDAR).changes, changes, "{name}");
        }
    }
}

/// A choice that matches the reach of a recorded request. The recordings contain the grants but not the choices replies.
fn recorded_choices(item: &Value, before: Option<&str>) -> Value {
    let (key, label, noun) = if item["ability"] == CALENDAR {
        ("calendar", "Calendars", "calendar")
    } else {
        ("list", "Lists", "list")
    };
    let first = item["picks"][key][0].as_str().unwrap();
    let mut choices = json!({"reach_digest": item["reach_digest"], "sections": [{
        "key": key, "label": label, "item_noun": noun, "min": 1, "max": 64,
        "options": [{"id": first, "label": "First"}],
    }]});
    if let Some(before) = before {
        if before != first {
            choices["sections"][0]["options"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id": before, "label": "Previous"}));
        }
        choices["picks"] = json!({(key): [before]});
    }
    choices
}

fn answer_choices(phone: &mut Phone, choices: &BTreeMap<&str, Value>) {
    while phone
        .reads
        .iter()
        .any(|read| read.operation == "ability_access.choices")
    {
        let read = phone.takes_read("ability_access.choices");
        let params: Value = serde_json::from_str(&read.params).unwrap();
        phone.answer(&read, &choices[params["ability"].as_str().unwrap()]);
    }
}

#[test]
fn every_recorded_grant_sends_the_chosen_value_and_shows_what_was_saved() {
    let expected = [
        ("only turns changes on", Some(true), true),
        ("only turns changes off", Some(false), false),
        ("a mixed batch", Some(true), true),
        ("an older client saves while changes are on", None, true),
        (
            "the access is saved but changes stay off",
            Some(false),
            true,
        ),
    ];
    let samples = saves();
    assert_eq!(samples.len(), expected.len());
    for (sample, (name, saved, needs_check)) in samples.into_iter().zip(expected) {
        assert_eq!(sample["case"], name);
        let is_old = saved.is_none();
        let draft = &sample["request"]["params"];
        let items = draft["items"]
            .as_array()
            .map_or_else(|| std::slice::from_ref(draft), Vec::as_slice);
        let calendar = &items[0];
        let mut choices = BTreeMap::from([(CALENDAR, recorded_choices(calendar, Some(WORK)))]);
        if let Some(item) = items.get(1) {
            choices.insert(REMINDERS, recorded_choices(item, None));
        }
        let mut list = lists()[2]["reply"]["result"].clone();
        if is_old {
            for row in list["abilities"].as_array_mut().unwrap() {
                row.as_object_mut().unwrap().remove("changes");
            }
        } else if calendar["changes"] == false {
            list["abilities"][0]["changes"] = true.into();
        }
        let mut phone = Phone::closed(Answers::default());
        phone.event(Event::Opens(Tab::Abilities));
        let read = phone.takes_read("ability_access.list");
        phone.answer(&read, &list);
        answer_choices(&mut phone, &choices);
        phone.answer_all();
        if is_old {
            phone.tap(pick_in(CALENDAR, "calendar", WORK));
            phone.tap(pick_in(CALENDAR, "calendar", OTHER));
        } else {
            let on = calendar["changes"].as_bool().unwrap();
            phone.tap(change(CALENDAR, on));
            assert_ne!(phone.ability(CALENDAR).saved_changes, on);
        }
        if let Some(item) = items.get(1) {
            phone.tap(enable(REMINDERS, true));
            answer_choices(&mut phone, &choices);
            phone.tap(pick_in(
                REMINDERS,
                "list",
                item["picks"]["list"][0].as_str().unwrap(),
            ));
        }
        assert_eq!(phone.bar.needs_check, needs_check, "{name}");
        phone.save();
        let (step, request) = phone.step();
        assert_eq!(request.operation, sample["request"]["method"]);
        let mut recorded = draft.clone();
        recorded["agent_id"] = "agent_1".into();
        assert_eq!(params(&request), recorded, "{name}");
        phone.event(Event::Ended(
            step,
            End::Answered(sample["reply"].to_string().as_bytes()),
        ));
        let row = phone.ability(CALENDAR);
        if let Some(saved) = saved {
            assert_eq!(row.changes, Some(saved), "{name}");
            assert_eq!(row.saved_changes, saved, "{name}");
            assert!(!row.is_changed, "{name}");
            if calendar["changes"] == true && !saved {
                assert_eq!(row.note, Some(AbilityNote::ChangesStillOff));
            }
            list["abilities"][0]["changes"] = saved.into();
            if let Some(item) = items.get(1) {
                assert_eq!(phone.ability(REMINDERS).changes, Some(false));
                list["abilities"][2]["state"] = "granted".into();
                choices.get_mut(REMINDERS).unwrap()["picks"] = item["picks"].clone();
            }
        } else {
            assert!(
                matches!(row.note, Some(AbilityNote::NotSaved(note)) if note.code.as_deref() == Some("ability_changes_required"))
            );
            list = lists()[3]["reply"]["result"].clone();
        }
        let read = phone.takes_read("ability_access.list");
        phone.answer(&read, &list);
        answer_choices(&mut phone, &choices);
        phone.answer_all();
        assert_eq!(
            phone.ability(CALENDAR).changes,
            Some(saved.unwrap_or(true)),
            "{name}"
        );
        assert!(!phone.bar.can_save && phone.steps.is_empty(), "{name}");
        if is_old {
            phone.tap(change(CALENDAR, false));
            phone.save();
            assert_eq!(params(&phone.step().1)["changes"], false);
        } else if calendar["changes"] == true && saved == Some(false) {
            assert_eq!(
                phone.ability(CALENDAR).note,
                Some(AbilityNote::ChangesStillOff)
            );
            phone.tap(change(CALENDAR, true));
            assert_eq!(phone.ability(CALENDAR).note, None);
        }
    }
}

fn calendar_with_changes(on: bool) -> Answers {
    let mut answers = Answers {
        abilities: lists()[2]["reply"]["result"].clone(),
        ..Answers::default()
    };
    answers.abilities["abilities"][0]["changes"] = on.into();
    answers
}

#[test]
fn the_draft_keeps_the_changes_choice_and_checks_a_wider_pick() {
    let mut phone = Phone::opens(calendar_with_changes(true), Tab::Abilities);
    phone.tap(pick_in(CALENDAR, "calendar", "home"));
    assert!(phone.bar.can_save && phone.bar.needs_check);
    phone.tap(pick_in(CALENDAR, "calendar", "home"));
    assert!(!phone.bar.can_save);
    phone.tap(change(CALENDAR, false));
    assert!(phone.bar.can_save && !phone.bar.needs_check);
    let bytes = phone.makeup.to_keep().expect("there is a draft");
    let mut restored = Phone::with(calendar_with_changes(true), Some(&bytes));
    restored.event(Event::Opens(Tab::Abilities));
    restored.answer_all();
    let row = restored.ability(CALENDAR);
    assert!(row.saved_changes);
    assert_eq!(row.changes, Some(false));
    assert!(restored.bar.can_save && !restored.bar.needs_check);
    restored.tap(change(CALENDAR, true));
    assert!(!restored.bar.can_save && restored.bar.changes == 0);
}

#[test]
fn an_unconfirmed_grant_needs_both_the_picks_and_the_changes_from_a_new_list() {
    for (end, note) in [
        (End::NotKnown, AbilityNote::NotKnown),
        (
            End::Answered(br#"{"outcome":"save_unconfirmed"}"#),
            AbilityNote::SaveUnconfirmed,
        ),
    ] {
        for (changes, home) in [(false, true), (true, false), (true, true)] {
            let mut phone = Phone::opens(calendar_with_changes(false), Tab::Abilities);
            phone.tap(pick_in(CALENDAR, "calendar", "home"));
            phone.tap(change(CALENDAR, true));
            phone.save();
            phone.ends(end);
            assert_eq!(phone.ability(CALENDAR).note, Some(note.clone()));
            phone.answers = calendar_with_changes(changes);
            if home {
                phone.answers.choices = choices(Some(&["work", "home"]));
            }
            phone.answer_all();
            assert_eq!(phone.ability(CALENDAR).saved_changes, changes);
            assert_eq!(phone.bar.changes, if changes && home { 0 } else { 1 });
            assert!(
                phone.steps.is_empty(),
                "the phone must not retry a grant on its own"
            );
        }
    }
}
