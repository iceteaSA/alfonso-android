//! Permissions that end with another one: how they stand on the page, and what a yes to the question says and sends.

use phone_core::phone_permissions::RowKey;
use phone_core::{AlsoEndingWords, AlsoEnds, Signal};

use super::*;
use crate::truth::name_of;

const WITH_THE_BOT: &str = "These end with the bot’s access to the repository.";

impl World {
    /// The words above what ends with another one, each with the id of that one.
    fn headings(&self) -> Vec<(String, String)> {
        let rows = self.permission_rows();
        let id = |key: &RowKey| {
            let mut rows = rows.iter();
            let row = rows.find(|row| row.key == *key).expect("it's on the page");
            id_of(row.subject.as_str())
        };
        let all = self.permissions().headings.iter();
        all.map(|its| (id(&its.parent), sentences::text(&its.heading)))
            .collect()
    }

    /// The ids of the rows from top to bottom, each with the one that it stands below.
    fn below(&self) -> Vec<(String, Option<String>)> {
        let rows = self.permission_rows();
        let id = |key: &RowKey| {
            let row = rows.iter().find(|row| row.key == *key);
            id_of(row.expect("it's on the page").subject.as_str())
        };
        rows.iter()
            .map(|row| (id_of(row.subject.as_str()), row.parent.as_ref().map(id)))
            .collect()
    }

    fn also_ends(&self) -> Option<&AlsoEnds> {
        self.permissions().also_ends.as_ref()
    }

    /// What ends with each choice of the question, in the words of the page, and where if that has to be said.
    fn ends_with_each(&self) -> Vec<Vec<(String, Option<String>)>> {
        let ends = self.also_ends().expect("something ends as well");
        assert_eq!(sentences::text(&ends.heading), "This also ends:");
        let question = self.question_of_the_revoke().expect("it's asked");
        assert_eq!(ends.question, question.id);
        assert_eq!(ends.choices.len(), question.choices.len());
        let each = ends.choices.iter().map(|choice| {
            let one = choice.ends.iter().map(|one| {
                let AlsoEndingWords::AsWritten { text } = &one.words else {
                    panic!("the computer has written it");
                };
                (text.clone(), one.places.as_ref().map(sentences::text))
            });
            one.collect()
        });
        each.collect()
    }
}

fn says(id: &str) -> String {
    format!("use {id} for the weather")
}

/// A phone with these computers. On all of them a bot of one Fonso may use a repository, and the page of that Fonso is open.
fn with_a_repository(computers: usize) -> (World, String, String) {
    let (mut world, fonso) = at_rest_with(computers);
    let on: Vec<At> = (0..computers).collect();
    let id = world.truth.allowed.repository(&on, &fonso);
    world.open_permissions(PermissionsForm::Holder(HolderKey::Fonso(
        fonso.as_str().into(),
    )));
    world.run(SECOND);
    (world, id, fonso)
}

#[test]
fn what_ends_with_another_one_has_one_heading_below_that_one() {
    let (mut world, bot, fonso) = with_a_repository(1);
    assert_eq!(world.headings(), []);
    let first = world.truth.allowed.extra(&bot, &[0]);
    let second = world.truth.allowed.extra(&bot, &[0]);
    let key = world.truth.allowed.allow("vault", &[0], Some(&fonso));
    let more = world.truth.allowed.extra(&key, &[0]);
    world.run(MINUTE);
    let below = [
        (bot.clone(), None),
        (first.clone(), Some(bot.clone())),
        (second, Some(bot.clone())),
        (key.clone(), None),
        (more, Some(key.clone())),
    ];
    let mut shown = world.below();
    assert_eq!(shown.len(), below.len());
    // The order of the groups is that of the rules. Each keeps together.
    if shown[0].0 == key {
        shown.rotate_left(2);
    }
    assert_eq!(shown, below);
    // Nobody has said that the other one is for GitHub, so its words don't speak of a bot.
    let plain = "These permissions end with the one above.";
    let mut headings = world.headings();
    headings.sort();
    let mut expected = [
        (bot.clone(), WITH_THE_BOT.to_owned()),
        (key, plain.to_owned()),
    ];
    expected.sort();
    assert_eq!(headings, expected);

    // A search shows only what it has found. Without the one above nothing stands below it, and no heading is left over.
    world.on_permissions(OnPermissions::Look(PermissionsForm::Search(says(&first))));
    world.run(0);
    assert_eq!(world.below(), [(first, None)]);
    assert_eq!(world.headings(), []);
    world.on_permissions(OnPermissions::Look(everything()));
    world.run(0);
    assert_eq!(world.headings().len(), 2);
}

#[test]
fn the_words_about_what_ends_are_in_the_language_of_the_moment() {
    let (mut world, bot, _) = with_a_repository(1);
    world.truth.allowed.extra(&bot, &[0]);
    world.run(MINUTE);
    world.press(&bot);
    world.run(SECOND);
    let words = |world: &World| {
        let ends = world.also_ends().expect("something ends as well");
        (
            world.headings()[0].1.clone(),
            sentences::text(&ends.heading),
        )
    };
    let english = words(&world);
    world.forget_the_past();
    world.signal(Signal::AppLanguage { code: "de".into() });
    world.run(0);
    let german = words(&world);
    assert_ne!(german.0, english.0);
    assert_ne!(german.1, english.1);
    assert_eq!(world.lists_read(), 0);
}

#[test]
fn each_choice_names_only_what_ends_with_it_and_a_yes_is_the_one_call_as_ever() {
    let (mut world, bot, _) = with_a_repository(2);
    let everywhere = world.truth.allowed.extra(&bot, &[0, 1]);
    let there = world.truth.allowed.extra(&bot, &[1]);
    world.run(MINUTE);
    world.press(&bot);
    world.run(SECOND);
    let question = world.question_of_the_revoke().expect("it's asked");
    assert_eq!(question.choices.len(), 3);
    assert_eq!(question.choices[0], Choice::Everywhere);
    let both = [(says(&everywhere), None), (says(&there), Some(name_of(1)))];
    let first = [(says(&everywhere), None)];
    let second = [(says(&everywhere), None), (says(&there), None)];
    assert_eq!(
        world.ends_with_each(),
        [both.to_vec(), first.to_vec(), second.to_vec()]
    );

    world.say_yes(Some(1));
    world.run(5 * SECOND);
    assert_eq!((world.ran(), world.tally.changes), (1, 1));
    assert_eq!(world.also_ends(), None, "nothing is asked any more");
    assert_eq!(
        world.subjects(),
        BTreeSet::from([bot, everywhere]),
        "the other computer has them still"
    );
}

#[test]
fn a_yes_to_a_question_that_has_grown_meanwhile_ends_nothing() {
    let (mut world, bot, _) = with_a_repository(1);
    let first = world.truth.allowed.extra(&bot, &[0]);
    world.run(MINUTE);
    world.press(&bot);
    world.run(SECOND);
    let before = world.question_of_the_revoke().expect("it's asked");
    assert_eq!(world.ends_with_each(), [[(says(&first), None)]]);

    let second = world.truth.allowed.extra(&bot, &[0]);
    world.run(MINUTE);
    let after = world.question_of_the_revoke().expect("it's still asked");
    assert_ne!(after.id, before.id);
    let both = [(says(&first), None), (says(&second), None)];
    assert_eq!(world.ends_with_each(), [both]);
    world.on_permissions(OnPermissions::Confirm(
        before.id,
        Some(key_of(0).as_str().into()),
    ));
    world.run(5 * SECOND);
    assert_eq!((world.ran(), world.tally.changes), (0, 0));
    assert_eq!(
        world.question_of_the_revoke().map(|its| its.id),
        Some(after.id)
    );
}

/// Another page names the permission, and then the question is all that there is.
#[test]
fn a_question_that_another_page_has_led_to_says_it_too() {
    let (mut world, bot, _) = with_a_repository(1);
    let extra = world.truth.allowed.extra(&bot, &[0]);
    world.run(MINUTE);
    leaves_the_page(&mut world);
    world.open_the_question(0, SERVICES, &bot);
    world.run(SECOND);
    assert!(world.permissions().shown == PermissionsShown::Question);
    assert!(world.permissions().headings.is_empty());
    assert_eq!(world.ends_with_each(), [[(says(&extra), None)]]);
    let shown = format!("{:?} {:?}", world.permissions(), world.also_ends());
    assert!(!shown.contains("weather"), "{shown}");
}

#[test]
fn what_ends_alone_says_nothing_more() {
    let (mut world, bot, _) = with_a_repository(1);
    let extra = world.truth.allowed.extra(&bot, &[0]);
    world.run(MINUTE);
    world.press(&extra);
    world.run(SECOND);
    assert!(world.question_of_the_revoke().is_some());
    assert_eq!(world.also_ends(), None);
    world.say_yes(Some(0));
    world.run(5 * SECOND);
    assert_eq!(world.subjects(), BTreeSet::from([bot]));
    assert_eq!(world.ran(), 1);
}
