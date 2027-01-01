//! The person picks another place while the form is open.

use phone_hiring::{
    Action, Chosen, Creature, Event, Field, HireRequest, Hiring, InWorkspace, Model, NotYet,
    Opening, PlaceKind, Runner, Saved, Stage, Standing, Where,
};
use serde_json::json;

use crate::support::{
    HIRING, Phone, asker, at, bytes, chosen, model, opening, params, project, runners, studio,
    without_a_head, workspace,
};

/// The form opened from the menu, where nobody has said anything of a place.
fn anywhere() -> Opening {
    Opening {
        id: [3; 32],
        at: Where::Nowhere,
        creature: Creature {
            kind: "creature.wild".into(),
            version: 5,
            seed: [1; 32],
        },
        proposal: None,
    }
}

/// A full form for the project under Juniper, with choices that aren't the first ones.
fn full() -> Phone {
    let mut phone = Phone::ready(opening(project()));
    phone.types(Field::Purpose, "The signs along the harbour.");
    phone.does(Event::Persona("@example/diver".into()));
    phone.does(Event::Runner("broca".into()));
    phone.gets_everything();
    phone.does(Event::Model {
        provider: "anthropic".into(),
        model: "small".into(),
    });
    phone.actions.clear();
    phone
}

fn picks(phone: &mut Phone, to: Where) -> Vec<Action> {
    phone.actions.clear();
    phone.does(Event::Place(to));
    std::mem::take(&mut phone.actions)
}

fn hires(phone: &mut Phone) -> HireRequest {
    phone.presses().expect("it goes")
}

fn attic() -> phone_merge::ComputerKey {
    "key-of-attic".into()
}

/// The lists of a computer that has less.
fn has_little(phone: &mut Phone, computer: &str) {
    let computer: phone_merge::ComputerKey = format!("key-of-{computer}").into();
    let personas = json!({ "choices": [
        { "id": "helper", "title": "Helper", "selectable": true, "default": true, "source": { "kind": "builtin" } },
    ] });
    phone.does(Event::Personas {
        computer: computer.clone(),
        body: Some(bytes(&personas)),
    });
    phone.does(Event::Models {
        computer,
        harness: phone.runner(),
        models: Some(vec![model("large")]),
        why: None,
    });
}

#[test]
fn nobody_can_be_hired_before_a_place_is_picked() {
    let mut phone = Phone::opens(anywhere());
    // Without a computer there's nobody to ask.
    assert!(matches!(&phone.actions[..], [Action::Draw(_)]));
    phone.draws();
    phone.types(Field::Name, "Kestrel");
    let page = phone.hiring.page();
    assert_eq!(page.can, Err(NotYet::PlaceMissing));
    assert_eq!(
        (&page.place, &page.computer, &page.workspace),
        (&None, &None, &None)
    );
    assert_eq!((page.runners.len(), page.models.len()), (0, 0));
    assert_eq!(phone.presses(), None);

    // A workspace alone is no place either.
    let harbour = project().workspace;
    assert_eq!(picks(&mut phone, Where::Workspace(harbour.clone())), []);
    assert_eq!(phone.hiring.page().workspace, Some(harbour));
    assert_eq!(phone.hiring.page().can, Err(NotYet::PlaceMissing));

    let asks = picks(&mut phone, at(project(), "studio"));
    assert_eq!(
        asks,
        [
            Action::ReadPersonas { computer: studio() },
            Action::ReadModels {
                computer: studio(),
                harness: "opencode2".into()
            },
            Action::ReadMadeOf {
                computer: studio(),
                persona: "swe-head".into()
            },
        ]
    );
    phone.gets_everything();
    assert_eq!(phone.hiring.page().can, Err(NotYet::PurposeMissing));
    phone.types(Field::Purpose, "The signs.");
    let sent = params(&hires(&mut phone));
    assert_eq!(sent["name"], "Kestrel");
    assert_eq!(
        sent["placement"],
        json!({ "project_id": "project-reef", "hire": true })
    );
}

#[test]
fn another_place_at_the_same_computer_reads_nothing_and_keeps_every_choice() {
    let mut phone = full();
    let before = phone.hiring.page().clone();
    assert_eq!(picks(&mut phone, at(without_a_head(), "studio")), []);
    let page = phone.hiring.page();
    assert_eq!(page.purpose.text, before.purpose.text);
    assert_eq!(
        (&page.persona, &page.model),
        (&before.persona, &before.model)
    );
    assert_eq!(
        (&page.models, &page.runners),
        (&before.models, &before.runners)
    );
    // Nobody leads this project, so there's nobody to be named after, and nobody to be told what it's for.
    assert_eq!(page.name.text.as_str(), "");
    assert!(
        page.name.number > before.name.number,
        "the screen has to write it"
    );
    assert!(!page.needs_purpose);
    assert_eq!(page.reports_to, None);
}

#[test]
fn only_a_name_of_the_forms_own_is_made_anew() {
    let mut other = project();
    let PlaceKind::Project { id, head } = &mut other.kind else {
        panic!("a project");
    };
    *id = "project-lagoon".into();
    *head = Some(asker("agent_00000007", "Dunlin"));

    let name = |phone: &Phone| phone.hiring.page().name.text.as_str().to_owned();
    let mut phone = Phone::ready(opening(project()));
    assert_eq!(name(&phone), "Juniper-2");
    picks(&mut phone, at(other.clone(), "studio"));
    assert_eq!(name(&phone), "Dunlin-2");
    // Also after Android has brought the form back.
    let saved = Saved::new(phone.hiring.save().bytes().to_vec());
    let mut later = Phone::with(Hiring::restore(&saved).expect("it opens"));
    picks(&mut later, at(project(), "studio"));
    assert_eq!(name(&later), "Juniper-2");

    later.types(Field::Name, "Kestrel");
    picks(&mut later, at(other.clone(), "studio"));
    assert_eq!(name(&later), "Kestrel");
    // An empty field is no name that somebody wants.
    later.types(Field::Name, " ");
    picks(&mut later, at(project(), "studio"));
    assert_eq!(name(&later), "Juniper-2");
}

#[test]
fn choices_stay_where_the_new_computer_has_them_too() {
    let mut phone = full();
    picks(&mut phone, at(project(), "attic"));
    let page = phone.hiring.page();
    assert_eq!(
        page.persona.title, None,
        "nobody has said what the attic has"
    );
    assert_eq!(
        (&page.model, page.models.len(), page.personas.len()),
        (&None, 0, 0)
    );
    assert_eq!(page.can, Err(NotYet::ModelMissing));
    assert_eq!(&*phone.runner(), "broca");
    phone.gets_everything();
    let sent = params(&hires(&mut phone));
    assert_eq!(sent["persona"], "@example/diver");
    assert_eq!(sent["harness"], "broca");
    assert_eq!(sent["model"]["model"], "small");
}

#[test]
fn a_computer_without_them_chooses_its_first_and_the_old_place_has_the_old_ones_and_the_old_key() {
    let mut phone = full();
    let first = hires(&mut phone);
    let no = br#"{"state":"refused","code":"store_error"}"#;
    let refused = || Stage::Rests(phone_hiring::Heard::read(no));
    phone.stands("key-1", Standing::MayHaveHired, refused());
    phone.does(Event::Back);

    let mut elsewhere = chosen(project(), "attic");
    elsewhere.runners = vec![Runner {
        harness: "claude-code".into(),
        name: "Claude Code".into(),
    }];
    picks(&mut phone, Where::Here(Box::new(elsewhere)));
    assert_eq!(&*phone.runner(), "claude-code");
    has_little(&mut phone, "attic");
    let there = params(&hires(&mut phone));
    assert_eq!(
        (&there["persona"], &there["model"]["model"]),
        (&json!("helper"), &json!("large"))
    );
    assert_eq!(phone.last().as_deref(), Some("key-2"));
    phone.stands("key-2", Standing::Free, refused());
    phone.does(Event::Back);

    picks(&mut phone, at(project(), "studio"));
    phone.gets_everything();
    let again = hires(&mut phone);
    assert_eq!(phone.last().as_deref(), Some("key-1"));
    assert_eq!(
        (again.computer, again.params),
        (first.computer, first.params)
    );
    // The attic's hire still has a line on the storage, and that goes now.
    assert_eq!(again.instead_of.as_deref(), Some("key-2"));
}

#[test]
fn an_answer_of_the_computer_before_changes_nothing() {
    let mut phone = full();
    picks(&mut phone, at(project(), "attic"));
    let before = phone.hiring.page().clone();
    phone.does(Event::Personas {
        computer: studio(),
        body: Some(crate::support::personas()),
    });
    phone.does(Event::Models {
        computer: studio(),
        harness: "broca".into(),
        models: Some(vec![model("of-studio")]),
        why: None,
    });
    phone.does(Event::MadeOf {
        computer: studio(),
        persona: "swe-head".into(),
        made_of: Some(phone_hiring::MadeOf {
            capabilities: 1,
            flows: 1,
            skills: None,
        }),
    });
    assert_eq!(phone.hiring.page(), &before);
}

/// The sheet with the places is closed, and the finger is on "Hire" before the page has changed.
#[test]
fn a_press_on_the_page_with_the_old_place_hires_nobody() {
    let mut phone = full();
    let old = phone.hiring.page().number;
    picks(&mut phone, at(without_a_head(), "studio"));
    phone.types(Field::Name, "Kestrel");
    phone.does(Event::Hire { page: old });
    assert_eq!(phone.actions, []);
    assert!(phone.presses().is_some());
}

#[test]
fn a_place_stands_still_while_a_hire_is_under_way_and_in_a_proposal() {
    let mut phone = full();
    hires(&mut phone);
    let before = phone.hiring.page().clone();
    assert_eq!(picks(&mut phone, at(workspace(), "attic")), []);
    phone.stands("key-1", Standing::Free, HIRING);
    assert_eq!(picks(&mut phone, Where::Nowhere), []);
    assert_eq!(phone.hiring.page().place, before.place);

    let record = crate::support::sample(crate::support::APP, "ask-list-open-proposals");
    let record = &record["reply"]["result"][0];
    let mut phone = Phone::ready(crate::support::change_first(record));
    let before = phone.hiring.page().clone();
    assert_eq!(picks(&mut phone, at(workspace(), "attic")), []);
    assert_eq!(phone.hiring.page(), &before);
}

#[test]
fn the_same_place_once_more_changes_nothing() {
    let mut phone = full();
    phone.types(Field::Name, "Kestrel");
    let before = phone.hiring.page().clone();
    // It can come with newer pictures and other taken names.
    let mut again = chosen(project(), "studio");
    again.taken_names = Vec::new();
    assert_eq!(picks(&mut phone, Where::Here(Box::new(again))), []);
    let page = phone.hiring.page();
    assert_eq!((page.number, &page.name), (before.number, &before.name));
    assert_eq!(
        (&page.persona, &page.model),
        (&before.persona, &before.model)
    );
}

/// Two computers can have a project that nobody leads. The words of the two hires are the same, and still they're two.
#[test]
fn the_same_words_at_another_computer_are_another_hire() {
    let here = |computer: &str| at(without_a_head(), computer);
    let mut phone = Phone::ready(opening(without_a_head()));
    phone.types(Field::Name, "Kestrel");
    let first = hires(&mut phone);
    let gone = br#"{"state":"refused","code":"folder_missing"}"#;
    let refused = || Stage::Rests(phone_hiring::Heard::read(gone));
    phone.stands("key-1", Standing::Settled, refused());
    phone.does(Event::Back);
    let earlier = Saved::new(phone.hiring.save().bytes().to_vec());

    picks(&mut phone, here("attic"));
    phone.gets_everything();
    let second = hires(&mut phone);
    assert_eq!((second.computer.clone(), &*second.key), (attic(), "key-2"));
    assert_eq!(
        crate::support::words(&second),
        crate::support::words(&first)
    );

    // The app has crashed after that press, and the person goes the same way once more. The refusal of the studio counts only there, so
    // the attic hears of the same hire.
    let mut later = Phone::with(Hiring::restore(&earlier).expect("it opens"));
    later.keys.clone_from(&phone.keys);
    later.does(Event::HiresAreKnown);
    picks(&mut later, here("attic"));
    later.gets_everything();
    assert_eq!(hires(&mut later).key, "key-2");

    // The hire at the attic isn't the one of a form that is back at the studio.
    phone.stands(
        "key-2",
        Standing::MayHaveHired,
        Stage::Rests(phone_hiring::Heard::NoAnswer),
    );
    let mut third = Phone::with(Hiring::restore(&earlier).expect("it opens"));
    third.keys.clone_from(&phone.keys);
    third.sent.clone_from(&phone.sent);
    third.stands("key-2", Standing::MayHaveHired, HIRING);
    third.does(Event::HiresAreKnown);
    assert_eq!(third.hiring.page().hire, None);
    third.gets_everything();
    assert_eq!(hires(&mut third).key, "key-3");
}

#[test]
fn whom_a_head_reports_to_comes_back_with_its_workspace() {
    let mut phone = Phone::ready(opening(workspace()));
    phone.types(Field::Name, "Kestrel");
    let now = |phone: &Phone| {
        let reports_to = phone.hiring.page().reports_to.clone();
        reports_to.expect("a choice").now
    };
    phone.does(Event::ReportsTo(Some("agent_00000005".into())));
    picks(&mut phone, at(project(), "studio"));
    phone.types(Field::Purpose, "The signs.");
    assert_eq!(
        params(&hires(&mut phone))["placement"]["reports_to"],
        json!(null)
    );
    let lost = Stage::NotStored { full: false };
    phone.stands("key-1", Standing::Free, lost);
    phone.does(Event::Back);
    // Somebody who doesn't lead this one can't be chosen there.
    let mut other = workspace();
    other.kind = PlaceKind::Workspace {
        id: "workspace-bay".into(),
        heads: vec![asker("agent_00000003", "Tally")],
    };
    picks(&mut phone, at(other, "studio"));
    assert_eq!(now(&phone), None);
    picks(&mut phone, at(workspace(), "studio"));
    assert_eq!(now(&phone), Some("agent_00000005".into()));
}

#[test]
fn a_form_comes_back_with_its_place_and_also_without_one() {
    let everything = [
        Where::Nowhere,
        Where::Workspace(InWorkspace::Nowhere),
        Where::Workspace(project().workspace),
        at(project(), "attic"),
        at(without_a_head(), "studio"),
        at(workspace(), "studio"),
    ];
    for there in everything {
        let mut phone = full();
        picks(&mut phone, there.clone());
        let saved = Saved::new(phone.hiring.save().bytes().to_vec());
        let mut later = Phone::with(Hiring::restore(&saved).expect("it opens"));
        later.does(Event::HiresAreKnown);
        let (mut one, mut other) = (phone.hiring.page().clone(), later.hiring.page().clone());
        assert_eq!(one.can == Err(NotYet::PlaceMissing), one.place.is_none());
        for page in [&mut one, &mut other] {
            (page.number, page.name.number, page.purpose.number) = (0, 0, 0);
            (page.models, page.personas, page.preview) = (Vec::new(), Vec::new(), None);
            // Its lists aren't there again.
            (page.persona.title, page.persona.from) = (None, None);
            page.model = None;
            (page.has_picture, page.can) = (true, Ok(()));
        }
        assert_eq!(one, other, "{there:?}");
        // What was chosen at the first computer is still wished for.
        picks(&mut phone, at(project(), "shed"));
        picks(&mut later, at(project(), "shed"));
        phone.gets_everything();
        later.gets_everything();
        assert_eq!(params(&hires(&mut phone)), params(&hires(&mut later)));
        assert_eq!(
            params(&hires_again(&mut phone))["persona"],
            "@example/diver"
        );
    }
}

fn hires_again(phone: &mut Phone) -> HireRequest {
    let lost = Stage::NotStored { full: false };
    phone.stands("key-1", Standing::Free, lost);
    phone.does(Event::Back);
    hires(phone)
}

#[test]
fn the_model_that_somebody_chose_by_hand_stays_and_one_they_chose_anew_counts() {
    let mut phone = Phone::ready(opening(project()));
    phone.does(Event::Model {
        provider: "anthropic".into(),
        model: "old-one".into(),
    });
    picks(&mut phone, at(project(), "attic"));
    let models = || -> Vec<Model> { vec![model("old-one"), model("small"), model("large")] };
    let has = |phone: &mut Phone, computer| {
        phone.does(Event::Models {
            computer,
            harness: runners()[0].harness.clone(),
            models: Some(models()),
            why: None,
        });
        phone.hiring.page().model.clone()
    };
    assert_eq!(has(&mut phone, attic()).as_deref(), Some("OLD-ONE"));
    phone.does(Event::Model {
        provider: "anthropic".into(),
        model: "large".into(),
    });
    picks(&mut phone, at(project(), "studio"));
    assert_eq!(has(&mut phone, studio()).as_deref(), Some("LARGE"));
}

#[test]
fn who_begins_at_a_head_keeps_it_only_there() {
    let here = Chosen {
        reports_to: Some("agent_00000003".into()),
        ..chosen(workspace(), "studio")
    };
    let mut phone = Phone::opens(anywhere());
    // The place that they came from is known a moment later.
    picks(&mut phone, Where::Here(Box::new(here)));
    let reports_to = phone.hiring.page().reports_to.clone().expect("a choice");
    assert_eq!(reports_to.now, Some("agent_00000003".into()));
    picks(&mut phone, at(project(), "studio"));
    assert_eq!(phone.hiring.page().reports_to, None);
}
