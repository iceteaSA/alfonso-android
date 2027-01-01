//! The kind of the new Fonso's creature: what the person has seen is what is hired.

use std::sync::Arc;

use phone_hiring::{
    Action, Creature, Event, Field, HireRequest, Hiring, InWorkspace, NewProject, NewWorkspace,
    NotYet, Offered, Place, PlaceKind, ProjectAnswer, Saved, Standing,
};
use serde_json::Value;

use crate::support::*;

const WILD: &str = "creature.wild";
const ROBOTS: &str = "creature.small-robots";

fn offered(kind: &str, version: u32) -> Offered {
    Offered {
        kind: kind.into(),
        version,
        versions: (1..=version).collect(),
    }
}

/// A library in which a form begins with the first of these.
fn offers(kinds: &[Offered]) -> Event {
    Event::Offers {
        usual: (kinds[0].kind.clone(), kinds[0].version),
        kinds: kinds.into(),
    }
}

fn library() -> Event {
    offers(&[
        offered(WILD, 6),
        offered("creature.sprouts", 4),
        offered(ROBOTS, 3),
    ])
}

/// A form with everything that a hire needs, in this library.
fn full(library: Event) -> Phone {
    let mut phone = Phone::ready(opening(project()));
    phone.does(library);
    phone.types(Field::Purpose, "The signs.");
    phone.actions.clear();
    phone
}

/// What was to be drawn since it was looked at last.
fn drawn(phone: &mut Phone) -> Vec<Creature> {
    let actions = std::mem::take(&mut phone.actions).into_iter();
    let draws = |action| match action {
        Action::Draw(creature) => Some(creature),
        _ => None,
    };
    actions.filter_map(draws).collect()
}

fn avatar(request: &HireRequest) -> Value {
    params(request)["avatar"].clone()
}

/// This creature as a computer hears of it.
fn said(creature: &Creature) -> Value {
    let genome: String = (creature.genome().iter())
        .map(|byte| format!("{byte:02x}"))
        .collect();
    serde_json::json!({"type": &*creature.kind, "version": creature.version, "genome": genome})
}

fn chosen(phone: &Phone) -> Creature {
    let mut looks = phone.hiring.looks().into_iter();
    let chosen = looks.find(|its| its.is_chosen).expect("one is chosen");
    assert!(looks.all(|its| !its.is_chosen));
    chosen.creature
}

/// The same form after Android has ended the app, in a version with this library.
fn again(phone: &Phone, library: Event) -> Phone {
    let saved = Saved::new(phone.hiring.save().bytes().to_vec());
    let mut later = Phone::with(Hiring::restore(&saved).expect("it opens"));
    later.keys.clone_from(&phone.keys);
    later.does(library);
    later
}

/// A project that is made with the same press.
fn new_project() -> Place {
    Place {
        kind: PlaceKind::New {
            project: NewProject::LikeTheFonso,
            workspace: NewWorkspace::Named("Harbour".into()),
        },
        name: "".into(),
        workspace: InWorkspace::Unknown,
        folders: Vec::new(),
        has_own_folder: true,
    }
}

#[test]
fn a_picked_kind_is_drawn_from_the_same_genome_and_hired_as_it_was_seen() {
    let mut phone = full(library());
    let before = chosen(&phone);
    assert_eq!((&*before.kind, before.version), (WILD, 5));
    phone.does(Event::Kind(ROBOTS.into()));
    let robots = Creature {
        kind: ROBOTS.into(),
        version: 3,
        seed: before.seed,
    };
    assert_eq!(drawn(&mut phone), std::slice::from_ref(&robots));
    assert_eq!(phone.hiring.page().creature, robots.fingerprint());
    // Nobody hires a creature that nobody has seen. The picture of the one before doesn't count.
    assert_eq!(phone.hiring.page().can, Err(NotYet::PictureMissing));
    phone.does(Event::Picture {
        fingerprint: before.fingerprint(),
        is_there: true,
    });
    assert_eq!(phone.hiring.page().can, Err(NotYet::PictureMissing));
    phone.draws();
    let request = phone.presses().expect("it goes");
    assert_eq!(avatar(&request), said(&robots));
}

/// "Hire" can be under the finger while the pick is still on its way to the page.
#[test]
fn a_press_on_a_page_with_the_creature_before_hires_nobody() {
    for change in [Event::Kind(ROBOTS.into()), Event::Another([9; 32])] {
        let mut phone = full(library());
        let page = phone.hiring.page().number;
        phone.does(change);
        phone.draws();
        phone.actions.clear();
        phone.does(Event::Hire { page });
        assert_eq!(phone.actions, []);
        assert!(phone.presses().is_some());
    }
}

#[test]
fn all_kinds_stand_in_the_order_of_the_library_and_come_from_one_genome() {
    let phone = full(library());
    let looks = phone.hiring.looks();
    let all: Vec<_> = (looks.iter())
        .map(|its| (&*its.creature.kind, its.creature.version, its.is_chosen))
        .collect();
    // The chosen one stands there as it would be hired. This form has come with an older version.
    assert_eq!(
        all,
        [
            (WILD, 5, true),
            ("creature.sprouts", 4, false),
            (ROBOTS, 3, false)
        ]
    );
    assert!(looks.iter().all(|its| its.creature.seed == [1; 32]));
}

#[test]
fn another_look_keeps_the_kind_and_takes_its_version_of_today() {
    let mut phone = full(library());
    phone.does(Event::Another([9; 32]));
    let wild = Creature {
        kind: WILD.into(),
        version: 6,
        seed: [9; 32],
    };
    assert_eq!(drawn(&mut phone), [wild]);
    phone.does(Event::Kind(ROBOTS.into()));
    phone.does(Event::Another([8; 32]));
    let robots = Creature {
        kind: ROBOTS.into(),
        version: 3,
        seed: [8; 32],
    };
    assert_eq!(chosen(&phone), robots);
    assert_eq!(drawn(&mut phone).last(), Some(&robots));
}

#[test]
fn only_a_kind_of_the_library_can_be_picked_and_the_chosen_one_changes_nothing() {
    let mut phone = full(library());
    let before = phone.hiring.page().clone();
    for kind in [WILD, "creature.glass", ""] {
        phone.does(Event::Kind(kind.into()));
        assert_eq!(phone.actions, [], "{kind}");
        assert_eq!(*phone.hiring.page(), before, "{kind}");
    }
}

#[test]
fn the_kind_survives_the_end_of_the_app() {
    let mut phone = full(library());
    phone.does(Event::Kind(ROBOTS.into()));
    phone.does(Event::Another([8; 32]));
    phone.draws();
    let seen = chosen(&phone);
    let mut later = again(&phone, library());
    assert_eq!(later.hiring.page().creature, seen.fingerprint());
    later.does(Event::HiresAreKnown);
    later.gets_everything();
    assert_eq!(chosen(&later), seen);
    let request = later.presses().expect("it goes");
    assert_eq!(avatar(&request), said(&seen));
}

/// The form that an app without the choice has kept names the kind that it always had, and the version of that day.
#[test]
fn a_form_from_before_the_choice_keeps_the_creature_that_was_seen() {
    let phone = Phone::ready(opening(project()));
    let kept: Value = serde_json::from_slice(phone.hiring.save().bytes()).expect("it's JSON");
    assert_eq!(kept["creature"][0], WILD);
    assert_eq!(kept["creature"][1], 5);
    let mut later = again(&phone, library());
    later.does(Event::HiresAreKnown);
    later.gets_everything();
    later.types(Field::Purpose, "The signs.");
    let seen = Creature {
        kind: WILD.into(),
        version: 5,
        seed: [1; 32],
    };
    assert_eq!(chosen(&later), seen);
    assert_eq!(avatar(&later.presses().expect("it goes")), said(&seen));
}

#[test]
fn a_kind_that_an_update_has_taken_away_becomes_the_usual_one() {
    let mut phone = full(library());
    phone.does(Event::Kind(ROBOTS.into()));
    phone.draws();
    let mut later = again(&phone, offers(&[offered(WILD, 7)]));
    later.does(Event::HiresAreKnown);
    let wild = Creature {
        kind: WILD.into(),
        version: 7,
        seed: [1; 32],
    };
    assert_eq!(drawn(&mut later).last(), Some(&wild));
    assert_eq!(chosen(&later), wild);
    later.gets_everything();
    assert_eq!(avatar(&later.presses().expect("it goes")), said(&wild));

    // It's still offered, but this library can't draw so old a version any more.
    let newer = Offered {
        versions: vec![5, 6],
        ..offered(ROBOTS, 6)
    };
    let mut later = again(&phone, offers(&[offered(WILD, 7), newer]));
    later.does(Event::HiresAreKnown);
    let now = chosen(&later);
    assert_eq!((&*now.kind, now.version, now.seed), (ROBOTS, 6, [1; 32]));

    // A library without anything to offer can't help, and nothing goes round in circles.
    let none = Event::Offers {
        kinds: Arc::new([]),
        usual: (WILD.into(), 1),
    };
    let mut later = again(&phone, none);
    later.does(Event::HiresAreKnown);
    later.does(Event::Another([2; 32]));
    assert_eq!(later.hiring.looks(), []);
}

/// The form recognizes a hire that is on its way by the words, and the creature is among them. With another one, it would hire a second Fonso.
#[test]
fn a_hire_that_was_sent_is_found_again_although_its_kind_has_gone() {
    let mut phone = full(library());
    phone.does(Event::Kind(ROBOTS.into()));
    phone.draws();
    phone.presses().expect("it goes");
    let mut later = again(&phone, offers(&[offered(WILD, 7)]));
    later.stands("key-1", Standing::MayHaveHired, HIRING);
    later.does(Event::HiresAreKnown);
    assert!(later.hiring.page().hire.is_some());
    assert_eq!(later.last().as_deref(), Some("key-1"));
    assert!(drawn(&mut later).iter().all(|its| *its.kind == *ROBOTS));
}

#[test]
fn nothing_changes_while_the_hire_or_its_project_is_on_the_way() {
    let mut phone = full(library());
    phone.presses().expect("it goes");
    let before = (chosen(&phone), phone.hiring.page().clone());
    phone.actions.clear();
    assert!(!phone.hiring.can_change_its_look());
    for change in [Event::Kind(ROBOTS.into()), Event::Another([9; 32])] {
        phone.does(change);
        assert_eq!(phone.actions, []);
        assert_eq!((chosen(&phone), phone.hiring.page().clone()), before);
    }
}

/// The press that makes a project goes on with the hire by itself, but not with a creature that the person has never seen.
#[test]
fn a_project_that_was_made_hires_nobody_with_a_kind_that_has_gone() {
    for (kinds, goes_on) in [(library(), true), (offers(&[offered(WILD, 7)]), false)] {
        let mut phone = Phone::ready(opening(new_project()));
        phone.does(library());
        phone.types(Field::Name, "Kestrel");
        phone.does(Event::Kind(ROBOTS.into()));
        phone.draws();
        let register = |phone: &mut Phone, event| {
            phone.actions.clear();
            phone.does(event);
            let request = phone.actions.iter().find_map(|action| match action {
                Action::Register(request) => Some(request.clone()),
                _ => None,
            });
            request.expect("the project is asked for")
        };
        let page = phone.hiring.page().number;
        register(&mut phone, Event::Hire { page });

        let mut later = again(&phone, kinds);
        later.does(Event::HiresAreKnown);
        later.gets_everything();
        let request = register(&mut later, Event::TryAgain);
        later.actions.clear();
        later.does(Event::Registered {
            computer: request.computer,
            key: request.key,
            answer: ProjectAnswer::Made {
                project: "project-kestrel".into(),
                workspace: "workspace-harbour".into(),
                name: None,
            },
            continues: true,
        });
        let hires = |action: &Action| matches!(action, Action::Hire(_));
        assert_eq!(later.actions.iter().any(hires), goes_on);
        if !goes_on {
            later.draws();
            let request = later.presses().expect("the next press hires");
            assert_eq!(avatar(&request)["type"], WILD);
        }
    }
}
