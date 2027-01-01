//! The form: its fields, its choices, and what a press sends.

use phone_hiring::{
    Action, Event, Field, From, Heard, MadeOf, Mark, NotYet, Reason, Said, Stage, Standing, Where,
};
use serde_json::json;

use crate::support::{
    APP, HIRING, PERSONA, Phone, bytes, change_first, chosen, model, opening, params, personas,
    project, sample, studio, workspace,
};

fn refused(code: &str) -> Stage {
    Stage::Rests(Heard::read(&bytes(
        &json!({ "state": "refused", "code": code }),
    )))
}

/// A form in which everything is there.
fn full() -> Phone {
    let mut phone = Phone::ready(opening(project()));
    phone.types(Field::Purpose, "The signs along the harbour.");
    phone
}

#[test]
fn dictated_purpose_blocks_hire_and_stale_edits_until_the_words_are_there() {
    let mut phone = full();
    let edition = phone.hiring.page().purpose.number;
    let old_page = phone.hiring.page().number;
    phone.hiring.waits_for_purpose(true);
    assert_eq!(phone.hiring.page().can, Err(NotYet::Checking));
    assert!(phone.presses().is_none());

    phone.hiring.spoken_purpose("one".into(), "new", Some(10));
    phone.hiring.waits_for_purpose(false);
    phone.does(Event::Typed {
        field: Field::Purpose,
        number: edition,
        text: "A stale edit".into(),
    });
    phone.does(Event::Hire { page: old_page });
    assert!(phone.actions.is_empty());
    assert_eq!(
        phone.hiring.page().purpose.text.as_str(),
        "The signs new along the harbour."
    );
    let sent = phone
        .presses()
        .expect("only the completed purpose can be sent");
    assert!(sent.params.contains("The signs new along the harbour."));
}

#[test]
fn earlier_snapshots_replay_each_recording_once_and_never_undo_a_deletion() {
    let mut phone = full();
    let before = phone.hiring.save();
    phone.hiring.waits_for_purpose(true);
    let during = phone.hiring.save();
    phone
        .hiring
        .spoken_purpose("one".into(), "Look twice.", None);
    let after_one = phone.hiring.save();
    phone
        .hiring
        .spoken_purpose("two".into(), "Write clearly.", None);
    let after_both = phone.hiring.save();
    phone.types(
        Field::Purpose,
        "The signs along the harbour. Write clearly.",
    );
    let after_edit = phone.hiring.save();

    for (saved, wanted) in [
        (before, true),
        (during, true),
        (after_one, true),
        (after_both, true),
        (after_edit, false),
    ] {
        let (mut restored, _) = phone_hiring::Hiring::restore(&saved).expect("the same form");
        assert_eq!(restored.id(), phone.hiring.id());
        for _ in 0..2 {
            restored.spoken_purpose("one".into(), "Look twice.", None);
            restored.spoken_purpose("two".into(), "Write clearly.", None);
        }
        let purpose = restored.page().purpose.text.as_str();
        assert_eq!(purpose.matches("Look twice.").count(), usize::from(wanted));
        assert_eq!(purpose.matches("Write clearly.").count(), 1);
    }
}

#[test]
fn a_long_transcript_stays_whole_and_can_be_shortened_until_the_hire_fits() {
    let mut phone = full();
    let at_the_limit = "🌊".repeat(500);
    phone.types(Field::Purpose, &at_the_limit);
    assert_eq!(phone.hiring.page().can, Ok(()));
    assert!(!phone.hiring.purpose_is_too_long());

    // At 250 words per minute, ten minutes of quick speech can reach this length.
    let words = "water ".repeat(2500);
    let expected = format!("{at_the_limit} {}", words.trim());
    phone.hiring.spoken_purpose("long".into(), &words, None);
    assert_eq!(phone.hiring.page().purpose.text.as_str(), expected);
    assert_eq!(phone.hiring.page().can, Err(NotYet::PurposeTooLong));
    assert!(phone.presses().is_none());

    let saved = phone.hiring.save();
    let (restored, _) =
        phone_hiring::Hiring::restore(&saved).expect("the complete long text is kept");
    assert_eq!(restored.page().purpose.text.as_str(), expected);
    assert!(restored.purpose_is_too_long());

    let still_too_long = "🌊".repeat(501);
    phone.types(Field::Purpose, &still_too_long);
    assert_eq!(phone.hiring.page().purpose.text.as_str(), still_too_long);
    assert_eq!(phone.hiring.page().can, Err(NotYet::PurposeTooLong));
    phone.types(Field::Purpose, &"🌊".repeat(502));
    assert_eq!(phone.hiring.page().purpose.text.as_str(), still_too_long);
    phone.types(Field::Purpose, &at_the_limit);
    assert_eq!(phone.hiring.page().can, Ok(()));
}

#[test]
fn it_needs_a_name_a_purpose_a_model_and_a_picture() {
    let mut phone = Phone::opens(opening(project()));
    assert_eq!(phone.hiring.page().name.text.as_str(), "Juniper-2");
    assert_eq!(phone.hiring.page().can, Err(NotYet::PurposeMissing));
    phone.types(Field::Purpose, " \n");
    assert_eq!(phone.hiring.page().can, Err(NotYet::PurposeMissing));
    phone.types(Field::Purpose, "The signs.");
    assert_eq!(phone.hiring.page().can, Err(NotYet::ModelMissing));
    let models = Some(vec![model("small")]);
    phone.does(Event::Models {
        computer: studio(),
        harness: "opencode2".into(),
        models,
        why: None,
    });
    assert_eq!(phone.hiring.page().can, Err(NotYet::PictureMissing));
    phone.does(Event::Picture {
        fingerprint: "another".into(),
        is_there: true,
    });
    assert_eq!(phone.hiring.page().can, Err(NotYet::PictureMissing));
    phone.draws();
    assert_eq!(phone.hiring.page().can, Ok(()));
    for (name, can) in [
        ("", Err(NotYet::NameMissing)),
        ("  ", Err(NotYet::NameMissing)),
        ("abcdefghijklmnopqrstuvwxy", Err(NotYet::NameTooLong)),
        ("  abcdefghijklmnopqrstuvwx ", Ok(())),
    ] {
        phone.types(Field::Name, name);
        assert_eq!(phone.hiring.page().can, can, "{name}");
    }
}

#[test]
fn a_workspace_head_has_no_name_yet_and_needs_no_purpose() {
    let mut phone = Phone::ready(opening(workspace()));
    assert_eq!(phone.hiring.page().name.text.as_str(), "");
    assert!(!phone.hiring.page().needs_purpose);
    phone.types(Field::Name, "Kestrel");
    let sent = params(&phone.presses().expect("it goes"));
    assert_eq!(
        sent["placement"],
        json!({ "role": "workspace_head", "workspace_id": "workspace-ocean" })
    );
    assert_eq!(sent["purpose"], json!(null));
    assert_eq!(sent["tag"], "Kestrel");
}

#[test]
fn a_workspace_head_can_report_to_one_that_is_there() {
    let mut here = chosen(workspace(), "studio");
    here.reports_to = Some("agent_00000003".into());
    let mut start = opening(workspace());
    start.at = Where::Here(Box::new(here));
    let mut phone = Phone::ready(start);
    phone.types(Field::Name, "Kestrel");
    let reports_to = |phone: &Phone| {
        phone
            .hiring
            .page()
            .reports_to
            .clone()
            .expect("a choice")
            .now
    };
    assert_eq!(reports_to(&phone), Some("agent_00000003".into()));
    phone.does(Event::ReportsTo(Some("agent_somebody".into())));
    assert_eq!(reports_to(&phone), Some("agent_00000003".into()));
    phone.does(Event::ReportsTo(Some("agent_00000005".into())));
    let sent = params(&phone.presses().expect("it goes"));
    assert_eq!(sent["placement"]["reports_to"], "agent_00000005");
}

#[test]
fn the_next_free_number_fits_into_the_name() {
    let mut here = chosen(project(), "studio");
    here.taken_names = vec!["JUNIPER-2".into(), "juniper-3".into(), "x".into()];
    let mut start = opening(project());
    start.at = Where::Here(Box::new(here));
    assert_eq!(
        Phone::opens(start).hiring.page().name.text.as_str(),
        "Juniper-4"
    );
    let mut place = project();
    if let phone_hiring::PlaceKind::Project {
        head: Some(head), ..
    } = &mut place.kind
    {
        head.name = Some("Abcdefghijklmnopqrstuvwx".into());
    }
    let phone = Phone::opens(opening(place));
    assert_eq!(
        phone.hiring.page().name.text.as_str(),
        "Abcdefghijklmnopqrstuv-2"
    );
}

#[test]
fn typing_stops_at_the_limit_and_a_name_has_one_line() {
    let mut phone = full();
    // Counted in scalars, as the service does.
    let long = "é".repeat(500);
    phone.types(Field::Purpose, &long);
    let before = phone.hiring.page().purpose.clone();
    phone.types(Field::Purpose, &(long.clone() + "x"));
    let after = phone.hiring.page().purpose.clone();
    assert_eq!(after.text, before.text);
    assert!(
        after.number > before.number,
        "the screen has to write it back"
    );
    phone.types(Field::Purpose, &(long + "  "));
    assert_eq!(phone.hiring.page().can, Ok(()));

    phone.types(Field::Name, "Kes\ntrel");
    assert_eq!(phone.hiring.page().name.text.as_str(), "Juniper-2");
}

#[test]
fn typing_is_no_news_for_the_screen() {
    let mut phone = full();
    let number = phone.hiring.page().number;
    phone.types(Field::Purpose, "The signs along the harbour, all of them.");
    assert_eq!(phone.hiring.page().number, number);
}

#[test]
fn the_default_persona_is_chosen_and_another_one_can_be() {
    let mut phone = Phone::opens(opening(project()));
    let persona = |phone: &Phone| {
        phone
            .hiring
            .page()
            .persona
            .title
            .as_deref()
            .map(str::to_owned)
    };
    assert_eq!(persona(&phone), None);
    phone.does(Event::Personas {
        computer: studio(),
        body: None,
    });
    assert_eq!(persona(&phone), None, "the one that every computer has");
    phone.does(Event::Personas {
        computer: studio(),
        body: Some(personas()),
    });
    assert_eq!(persona(&phone).as_deref(), Some("SWE head"));
    let rows = &phone.hiring.page().personas;
    let titles: Vec<_> = rows
        .iter()
        .map(|row| (&*row.persona.title, row.is_chosen))
        .collect();
    // The built-in ones stand first.
    assert_eq!(
        titles,
        [("Mason", false), ("Diver", false), ("SWE head", true)]
    );
    assert_eq!(rows[0].persona.from, Some(From::BuiltIn));
    assert_eq!(
        rows[1].persona.from,
        Some(From::Publisher {
            name: "@example".into()
        })
    );

    phone.actions.clear();
    phone.does(Event::Persona("mason".into()));
    assert_eq!(
        persona(&phone).as_deref(),
        Some("SWE head"),
        "it isn't for Fonsos"
    );
    phone.does(Event::Persona("@example/diver".into()));
    assert_eq!(
        phone.actions,
        [Action::ReadMadeOf {
            computer: studio(),
            persona: "@example/diver".into()
        }]
    );
    let made_of = Some(MadeOf {
        capabilities: 24,
        flows: 3,
        skills: Some(2),
    });
    // What comes about the one before says nothing about this one.
    phone.does(Event::MadeOf {
        computer: studio(),
        persona: "@cortexkit/persona-swe-head".into(),
        made_of,
    });
    assert_eq!(phone.hiring.page().made_of, None);
    assert_eq!(phone.hiring.page().preview, None);
    phone.does(Event::MadeOf {
        computer: studio(),
        persona: "@example/diver".into(),
        made_of,
    });
    assert_eq!(phone.hiring.page().made_of, made_of);
    let preview = phone
        .hiring
        .page()
        .preview
        .as_ref()
        .expect("a preview link");
    assert_eq!(&*preview.selector, "@example/diver");
}

#[test]
fn another_runner_brings_its_own_first_model() {
    let mut phone = full();
    assert_eq!(
        phone.hiring.page().model.as_deref(),
        Some("CLAUDE-OPUS-4-7")
    );
    phone.does(Event::Runner("broca".into()));
    assert_eq!(
        phone.actions,
        [Action::ReadModels {
            computer: studio(),
            harness: "broca".into()
        }]
    );
    assert_eq!(phone.hiring.page().can, Err(NotYet::ModelMissing));
    let models = |name: &str| Some(vec![model(name)]);
    // An answer for the runner before.
    phone.does(Event::Models {
        computer: studio(),
        harness: "opencode2".into(),
        models: models("late"),
        why: None,
    });
    assert_eq!(phone.hiring.page().model, None);
    phone.does(Event::Models {
        computer: studio(),
        harness: "broca".into(),
        models: models("tiny"),
        why: None,
    });
    let sent = params(&phone.presses().expect("it goes"));
    assert_eq!(
        (&sent["harness"], &sent["model"]["model"]),
        (&json!("broca"), &json!("tiny"))
    );
}

/// The model was chosen by itself a moment before the finger came down, on a page that hadn't shown it.
#[test]
fn a_press_on_an_older_page_sends_nothing_that_wasnt_on_it() {
    let mut phone = full();
    phone.does(Event::Runner("broca".into()));
    let seen = phone.hiring.page().number;
    phone.does(Event::Models {
        computer: studio(),
        harness: "broca".into(),
        models: Some(vec![model("tiny")]),
        why: None,
    });
    phone.actions.clear();
    phone.does(Event::Hire { page: seen });
    assert_eq!(phone.actions, []);
    assert!(phone.presses().is_some());
}

#[test]
fn a_second_press_finds_the_first_hire_on_its_way() {
    let mut phone = full();
    let page = phone.hiring.page().number;
    let request = phone.presses().expect("it goes");
    assert_eq!((&*request.key, request.instead_of.clone()), ("key-1", None));
    assert_eq!(params(&request)["request_key"], "key-1");
    for page in [page, phone.hiring.page().number] {
        phone.actions.clear();
        phone.does(Event::Hire { page });
        phone.does(Event::Another([9; 32]));
        phone.types(Field::Name, "Kestrel");
        assert_eq!(phone.actions, []);
    }
    let page = phone.hiring.page();
    assert_eq!(page.name.text.as_str(), "Juniper-2");
    let hire = page.hire.as_ref().expect("its page");
    assert_eq!(
        hire.steps,
        Some([Mark::Runs, Mark::Waits, Mark::Waits, Mark::Waits])
    );
    assert_eq!(hire.said, Some(Said::ClosingIsFine));
    assert_eq!(hire.runner.name.as_deref(), Some("OpenCode"));
    assert_eq!(
        hire.head.as_ref().and_then(|it| it.name.as_deref()),
        Some("Juniper")
    );
}

#[test]
fn the_next_press_takes_the_key_that_the_rule_wants() {
    use Standing::{Exists, Free, MayHaveHired, Settled};
    // How the first hire stands, whether something is changed, and the key of the next press.
    for (standing, is_changed, key) in [
        (Settled, false, "key-2"),
        (Settled, true, "key-2"),
        (Free, false, "key-1"),
        (Free, true, "key-2"),
        (MayHaveHired, false, "key-1"),
        (MayHaveHired, true, "key-2"),
        (Exists("agent_1".into()), false, "key-1"),
        (Exists("agent_1".into()), true, "key-2"),
    ] {
        let mut phone = full();
        let first = phone.presses().expect("it goes");
        phone.stands("key-1", standing.clone(), refused("folder_not_approved"));
        phone.actions.clear();
        phone.does(Event::Back);
        assert_eq!(phone.actions, [Action::Seen("key-1".into())]);
        if is_changed {
            phone.types(Field::Purpose, "Only the big ones.");
        }
        let next = phone.presses().expect("it goes");
        assert_eq!(next.key, key, "{standing:?} {is_changed}");
        if key == "key-1" {
            assert_eq!(next.params, first.params);
            assert_eq!((next.standing, next.instead_of), (standing, None));
        } else {
            // The old bytes never go out again by themselves.
            assert_eq!(
                (next.standing, next.instead_of.as_deref()),
                (Free, Some("key-1"))
            );
        }
    }
}

/// The storage is full. Then the line of the hire before is still there, and the next press has to say so again.
#[test]
fn a_hire_that_was_never_written_down_still_takes_the_place_of_the_one_before() {
    let full_storage = Stage::NotStored { full: true };
    let mut phone = full();
    phone.presses();
    phone.stands("key-1", Standing::Settled, refused("folder_missing"));
    phone.does(Event::Back);
    phone.presses();
    phone.stands("key-2", Standing::Free, full_storage.clone());
    phone.does(Event::Back);
    let next = phone.presses().expect("it goes");
    assert_eq!(
        (&*next.key, next.instead_of.as_deref()),
        ("key-2", Some("key-1"))
    );
    phone.stands("key-2", Standing::Free, full_storage);
    phone.does(Event::Back).types(Field::Name, "Kestrel");
    let next = phone.presses().expect("it goes");
    assert_eq!(
        (&*next.key, next.instead_of.as_deref()),
        ("key-3", Some("key-1"))
    );
    phone.stands("key-3", Standing::Free, HIRING);
    phone.stands("key-3", Standing::Settled, refused("folder_missing"));
    phone.does(Event::Back);
    assert_eq!(
        phone.presses().expect("it goes").instead_of.as_deref(),
        Some("key-3")
    );
}

#[test]
fn a_change_that_is_taken_back_is_no_change() {
    let mut phone = full();
    phone.presses();
    phone.stands(
        "key-1",
        Standing::MayHaveHired,
        Stage::Rests(Heard::refused("internal_error", None)),
    );
    phone.does(Event::Back);
    phone.types(Field::Name, "Kestrel");
    phone.types(Field::Name, " Juniper-2 ");
    assert_eq!(phone.presses().expect("it goes").key, "key-1");
}

/// The words of the first hire are there again, and its answer was lost. Only its own key is safe for them.
#[test]
fn after_another_hire_in_between_the_old_words_have_their_old_key() {
    let doubt = || Stage::Rests(Heard::refused("internal_error", None));
    let mut phone = full();
    phone.presses();
    phone.stands("key-1", Standing::MayHaveHired, doubt());
    phone.does(Event::Back).types(Field::Name, "Kestrel");
    phone.presses();
    phone.stands("key-2", Standing::Free, HIRING);
    phone.stands("key-2", Standing::Settled, refused("folder_missing"));
    phone.does(Event::Back).types(Field::Name, "Juniper-2");
    let next = phone.presses().expect("it goes");
    assert_eq!(
        (&*next.key, next.standing),
        ("key-1", Standing::MayHaveHired)
    );
    assert_eq!(next.instead_of.as_deref(), Some("key-2"));
}

#[test]
fn a_hire_never_takes_the_place_of_itself() {
    let mut phone = full();
    phone.presses();
    phone.stands(
        "key-1",
        Standing::Free,
        Stage::Rests(Heard::refused("caller_not_admitted", None)),
    );
    phone.does(Event::Back).types(Field::Name, "Kestrel");
    assert_eq!(
        phone.presses().expect("it goes").instead_of.as_deref(),
        Some("key-1")
    );
    phone.stands("key-2", Standing::Free, Stage::NotStored { full: true });
    phone.does(Event::Back).types(Field::Name, "Juniper-2");
    let next = phone.presses().expect("it goes");
    assert_eq!((&*next.key, next.instead_of), ("key-1", None));
}

#[test]
fn a_hire_that_cant_go_on_by_itself_can_be_tried_again() {
    let mut phone = full();
    phone.presses();
    phone.stands(
        "key-1",
        Standing::MayHaveHired,
        Stage::Rests(Heard::NoAnswer),
    );
    let page = phone.hiring.page().hire.clone().expect("its page");
    assert_eq!(
        (page.said, page.exists, page.offers.back),
        (Some(Said::Lost), None, false)
    );
    phone.actions.clear();
    // "Back" isn't offered, so it does nothing.
    phone
        .does(Event::Back)
        .does(Event::TryAgain)
        .does(Event::TryAgain);
    assert_eq!(phone.actions, [Action::TryAgain("key-1".into())]);
    phone.stands("another-key", Standing::Settled, refused("x"));
    assert_eq!(
        phone.hiring.page().hire.as_ref().expect("its page").said,
        Some(Said::ClosingIsFine)
    );
}

#[test]
fn after_a_refused_model_the_list_is_read_again() {
    let mut phone = full();
    phone.presses();
    phone.stands("key-1", Standing::Settled, refused("model_not_offered"));
    let page = phone.hiring.page().hire.clone().expect("its page");
    assert_eq!(
        page.said,
        Some(Said::Reason(Reason::code("model_not_offered")))
    );
    phone.actions.clear();
    phone.does(Event::Back);
    assert!(phone.actions.contains(&Action::ReadModels {
        computer: studio(),
        harness: "opencode2".into()
    }));
    assert_eq!(
        phone.hiring.page().purpose.text.as_str(),
        "The signs along the harbour."
    );
}

#[test]
fn a_proposal_fills_the_form_and_its_changes_belong_to_its_persona() {
    let mut record = sample(PERSONA, "phone-pending-compose")["reply"]["result"][0].clone();
    record["hireDecision"]["tag"] = json!("issue-triage");
    record["hireDecision"]["configuration"][0]["title"] = json!("Code reading");
    let mut phone = Phone::ready(change_first(&record));
    let page = phone.hiring.page();
    assert_eq!(
        (page.name.text.as_str(), page.known_as.as_deref()),
        ("persona-hire", Some("issue-triage"))
    );
    assert_eq!(page.persona.title.as_deref(), Some("Issue Triage"));
    assert_eq!(
        (page.changes.len(), &*page.changes[0].title),
        (1, "Code reading")
    );
    assert_eq!(page.folders, ["/work/hire-persona/project".into()]);

    // Another persona has no use for them.
    phone.does(Event::Persona("@example/diver".into()));
    assert!(phone.hiring.page().changes.is_empty());
    let sent = params(&phone.presses().expect("it goes"));
    assert_eq!(
        (sent.get("configuration"), &sent["persona"]),
        (None, &json!("@example/diver"))
    );
    phone.stands(
        "key-1",
        Standing::Settled,
        refused("persona_not_head_persona"),
    );
    phone.does(Event::Back).does(Event::ProposedPersona);
    let sent = params(&phone.presses().expect("it goes"));
    assert_eq!(sent["persona"], record["hireDecision"]["persona"]);
    // A title is only for the eye.
    assert_eq!(
        sent["configuration"],
        json!([{ "checked": false, "id": "code.read/v1", "kind": "capability" }])
    );
    assert_eq!(
        (&sent["proposal"], &sent["tag"]),
        (&json!("ask-persona-sample"), &json!("issue-triage"))
    );
    assert_eq!(sent["start_folder"], "/work/hire-persona/project");
    assert_eq!(sent.get("persona_digest"), None);
}

#[test]
fn a_package_goes_with_the_digest_that_the_proposal_has_named() {
    let mut record = sample(APP, "ask-list-open-proposals")["reply"]["result"][0].clone();
    record["hireDecision"]["persona"] = json!({ "package": "local:persona-desk-notes" });
    record["hireDecision"]["persona_digest"] = json!("34248a26");
    let mut phone = Phone::ready(change_first(&record));
    let sent = params(&phone.presses().expect("it goes"));
    assert_eq!(sent["persona_digest"], "34248a26");
}

#[test]
fn the_persons_words_stand_in_no_debug() {
    let mut phone = full();
    phone.types(Field::Purpose, "Secret plans.");
    let request = phone.presses().expect("it goes");
    phone.stands("key-1", Standing::Free, HIRING);
    let texts = [
        format!("{:?}", phone.hiring),
        format!("{:?}", phone.hiring.page()),
        format!("{:?}", phone.actions),
        format!("{request:?}"),
        format!("{:?}", phone.hiring.save()),
        format!(
            "{:?}",
            Event::Typed {
                field: Field::Purpose,
                number: 1,
                text: "Secret plans.".into()
            }
        ),
    ];
    assert!(
        texts.iter().all(|text| !text.contains("Secret")),
        "{texts:?}"
    );
}

/// The screen only knows what stands on the page, so the limits of the two fields stand there, and they are those that count.
#[test]
fn a_field_says_how_long_it_may_get() {
    let mut phone = Phone::ready(opening(project()));
    let page = phone.hiring.page();
    let (purpose, name) = (page.purpose.most, page.name.most);
    let written = |phone: &Phone| phone.hiring.page().purpose.text.as_str().chars().count();
    phone.types(Field::Purpose, &"ä".repeat(purpose));
    assert_eq!(written(&phone), purpose);
    phone.types(Field::Purpose, &"ö".repeat(purpose + 1));
    assert_eq!(written(&phone), purpose);
    phone.types(Field::Name, &"é".repeat(name));
    assert_eq!(phone.hiring.page().can, Ok(()));
    phone.types(Field::Name, &"é".repeat(name + 1));
    assert_eq!(phone.hiring.page().can, Err(NotYet::NameTooLong));
}

/// Whether it's time to say that the person has seen the end.
#[test]
fn the_page_of_a_hire_says_when_nothing_more_happens() {
    let mut phone = Phone::ready(opening(project()));
    phone.types(Field::Purpose, "The signs.");
    let key = phone.presses().expect("a hire").key;
    let rests = |phone: &Phone| phone.hiring.page().hire.as_ref().map(|page| page.rests);
    assert_eq!(rests(&phone), Some(false));
    phone.stands(&key, Standing::MayHaveHired, HIRING);
    assert_eq!(rests(&phone), Some(false));
    phone.stands(&key, Standing::MayHaveHired, Stage::Rests(Heard::NoAnswer));
    assert_eq!(rests(&phone), Some(true));
}

/// A reason from the computer counts only while there are no models and the program has a name for people.
#[test]
fn an_empty_list_carries_its_reason_only_for_a_named_program_without_models() {
    use phone_hiring::{ModelsWhy, Runner};

    let mut phone = Phone::opens(opening(project()));
    assert_eq!(phone.hiring.page().models_empty, None);
    for (why, expected) in [
        (Some(ModelsWhy::Pending), Some(ModelsWhy::Pending)),
        (Some(ModelsWhy::NoLoginFits), Some(ModelsWhy::NoLoginFits)),
        (Some(ModelsWhy::SwitchedOff), Some(ModelsWhy::SwitchedOff)),
        (None, None),
    ] {
        phone.does(Event::Models {
            computer: studio(),
            harness: "opencode2".into(),
            models: Some(Vec::new()),
            why: why.clone(),
        });
        assert_eq!(phone.hiring.page().models_empty, expected, "{why:?}");
        assert!(phone.hiring.page().models.is_empty());
    }

    // An answer with models never has a reason, whatever `why` came with it.
    phone.does(Event::Models {
        computer: studio(),
        harness: "opencode2".into(),
        models: Some(vec![model("small")]),
        why: Some(ModelsWhy::Pending),
    });
    assert_eq!(phone.hiring.page().models_empty, None);
    assert_eq!(phone.hiring.page().models.len(), 1);

    // A program whose runner row has no name shows no reason either.
    let mut here = chosen(project(), "studio");
    here.runners = vec![Runner {
        harness: "mystery".into(),
        name: "  ".into(),
    }];
    let mut unnamed = opening(project());
    unnamed.at = Where::Here(Box::new(here));
    let mut unnamed_phone = Phone::opens(unnamed);
    unnamed_phone.does(Event::Models {
        computer: studio(),
        harness: "mystery".into(),
        models: Some(Vec::new()),
        why: Some(ModelsWhy::Pending),
    });
    assert_eq!(unnamed_phone.hiring.page().models_empty, None);

    // Choosing another runner forgets the old reason at once, and an old answer doesn't bring it back.
    phone.does(Event::Runner("broca".into()));
    assert_eq!(phone.hiring.page().models_empty, None);
    phone.does(Event::Models {
        computer: studio(),
        harness: "opencode2".into(),
        models: Some(Vec::new()),
        why: Some(ModelsWhy::NoLoginFits),
    });
    assert_eq!(phone.hiring.page().models_empty, None);
}

/// When the models come after `list_pending`, what the person wrote and chose stands as it was.
#[test]
fn models_that_come_after_pending_keep_the_persons_choices() {
    use phone_hiring::ModelsWhy;

    let mut phone = Phone::opens(opening(project()));
    phone.does(Event::Models {
        computer: studio(),
        harness: "opencode2".into(),
        models: Some(Vec::new()),
        why: Some(ModelsWhy::Pending),
    });
    assert_eq!(phone.hiring.page().models_empty, Some(ModelsWhy::Pending));
    phone.types(Field::Purpose, "Count the harbour seals.");
    phone.types(Field::Name, "Nereid");

    phone.does(Event::Personas {
        computer: studio(),
        body: Some(personas()),
    });
    let other_persona = phone
        .hiring
        .page()
        .personas
        .iter()
        .find(|row| row.persona.can_be_chosen && !row.is_chosen)
        .map(|row| row.persona.id.clone());
    if let Some(id) = other_persona {
        phone.does(Event::Persona(id));
    }
    let chosen_persona = phone
        .hiring
        .page()
        .personas
        .iter()
        .find(|row| row.is_chosen)
        .map(|row| row.persona.id.clone());

    phone.does(Event::Models {
        computer: studio(),
        harness: "opencode2".into(),
        models: Some(vec![model("small")]),
        why: Some(ModelsWhy::Pending),
    });
    let page = phone.hiring.page();
    assert_eq!(page.models_empty, None);
    assert_eq!(page.purpose.text.as_str(), "Count the harbour seals.");
    assert_eq!(page.name.text.as_str(), "Nereid");
    assert_eq!(
        page.personas
            .iter()
            .find(|row| row.is_chosen)
            .map(|row| &row.persona.id),
        chosen_persona.as_ref()
    );
    let chosen_model = page.model.clone();
    assert!(chosen_model.is_some());

    // A later refresh of the list doesn't replace the model or the text either.
    phone.does(Event::Models {
        computer: studio(),
        harness: "opencode2".into(),
        models: Some(vec![model("other-one"), model("small")]),
        why: None,
    });
    let page = phone.hiring.page();
    assert_eq!(page.model, chosen_model);
    assert_eq!(page.purpose.text.as_str(), "Count the harbour seals.");
    assert_eq!(page.name.text.as_str(), "Nereid");
}
