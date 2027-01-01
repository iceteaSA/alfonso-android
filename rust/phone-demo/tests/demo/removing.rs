//! A computer that somebody has lost is removed from the account of the test world, from its line to the last key of its list.

use std::collections::BTreeSet;

use phone_core::phone_devices::account_removal::{
    DisplayedActions, EffectiveAction, Page as Sheet,
};
use phone_core::phone_devices::{Key, PromptFor};
use phone_core::remove_computer::{Card, Refusal};
use phone_core::{End, Kind, OnAccount, OnLeaving, OnRemoval, Prompt, Refused, RemovalFacts};
use phone_demo::{Player, RemovalQuestion, RemovalScript, RemovalVerdict, Way, World};

use crate::SECOND;
use crate::alfonso::NOW;
use crate::app::App;

/// The phone has its key for approvals. The computers can be chosen without one, too, but then the removal makes a key first.
fn ready(removals: Vec<RemovalScript>) -> App {
    let player = Player::test_world_with_removals(Way::Story, removals);
    let mut app = App::open(player, 0);
    app.run_until(5 * SECOND);
    let before = removal(&app);
    assert_eq!(before.offers.len(), 4);
    assert_eq!(
        RemovalFacts {
            offers: Vec::new(),
            ..before.clone()
        },
        RemovalFacts::default()
    );
    app.command(None, Kind::Account(OnAccount::SetUp));
    app.run_until(app.now() + 2 * SECOND);
    let account = app.account.as_ref().expect("the page is there");
    assert_eq!(account.approvals.key, Key::Ready);
    app
}

fn removal(app: &App) -> &RemovalFacts {
    &app.app.as_ref().expect("the facts are there").removal
}

fn sheet(app: &App) -> &Sheet {
    removal(app).page.as_ref().expect("the sheet is open")
}

fn does(app: &mut App, what: OnRemoval) {
    let id = app.command(None, Kind::Removing(what));
    app.run_until(app.now() + 3 * SECOND);
    assert_eq!(app.ends.get(&id), Some(&End::Done), "{what:?}");
}

/// A button of the open sheet.
fn presses(app: &mut App, button: fn(DisplayedActions) -> OnRemoval) {
    let shown = sheet(app).actions;
    does(app, button(shown));
}

/// The number of the line of a computer: a paired one, or one that is only in the account.
fn line(app: &App, name: &str) -> Option<u64> {
    let facts = app.app.as_ref().expect("the facts are there");
    let paired = facts.computers.iter().map(|its| (&its.name, &its.key));
    let others = facts.account_computers.iter().flat_map(|all| &all.rows);
    let mut all = paired.chain(others.map(|its| (&its.name, &its.key)));
    let (_, key) = all.find(|(its, _)| its.name.as_ref() == name)?;
    let mut offers = facts.removal.offers.iter();
    Some(offers.find(|offer| offer.computer == *key)?.open)
}

fn opens(app: &mut App, name: &str) {
    let number = line(app, name).expect("it can be removed");
    does(app, OnRemoval::Open(number));
}

fn removes(app: &mut App, name: &str) {
    opens(app, name);
    presses(app, OnRemoval::Remove);
}

fn is_removed(app: &App) -> bool {
    let cards = &sheet(app).rendered.page.cards;
    cards.iter().any(|card| matches!(card, Card::Keys { .. }))
}

/// The Fonsos of the home page, each with whether its computer is known.
fn at_home(app: &App) -> BTreeSet<(String, bool)> {
    let rows = app.home_by_name().into_iter();
    rows.map(|(name, row)| (name, row.on.is_some())).collect()
}

/// The same phone after "Remove from this phone", which doesn't touch the account.
fn without_the_attic() -> App {
    let mut app = ready(Vec::new());
    let facts = app.app.as_ref().expect("the facts are there");
    let mut computers = facts.computers.iter();
    let attic = computers.find(|its| its.name.name.as_ref() == "Attic");
    let attic = attic.expect("it's paired").key.clone();
    for step in [OnLeaving::Ask, OnLeaving::Yes] {
        app.command(Some(attic.clone()), Kind::Unpair(step));
        app.run_until(app.now() + 3 * SECOND);
    }
    assert_eq!(app.app.as_ref().expect("a page").computers.len(), 2);
    app
}

#[test]
fn a_lost_computer_of_the_world_is_removed_with_its_keys_and_its_app() {
    let mut app = ready(Vec::new());
    assert_eq!(removal(&app).offers.len(), 4);
    removes(&mut app, "Attic");
    assert!(is_removed(&app));
    assert_eq!(
        app.prompts,
        [PromptFor::SetUp, PromptFor::RemoveComputer].map(Prompt::Account)
    );
    let facts = app.app.as_ref().expect("the facts are there");
    assert_eq!(facts.computers.len(), 2);
    assert_eq!(at_home(&app), at_home(&without_the_attic()));
    assert_eq!(line(&app, "Attic"), None);

    // The app on it has an entry of its own.
    let others = &sheet(&app).rendered.others;
    assert_eq!(others.len(), 1, "{others:?}");
    let row = OnRemoval::OtherConnection(sheet(&app).actions, others[0].handle);
    let keys = OnRemoval::OpenTheList(sheet(&app).actions);
    does(&mut app, row);
    assert!(!is_removed(&app));
    presses(&mut app, OnRemoval::Remove);
    assert!(is_removed(&app));
    assert_eq!(
        app.prompts.last(),
        Some(&Prompt::Account(PromptFor::RemoveEntry))
    );
    assert_eq!(sheet(&app).rendered.others, []);
    let old = app.command(None, Kind::Removing(keys));
    app.run_until(app.now() + SECOND);
    assert_eq!(app.ends.get(&old), Some(&End::Refused(Refused::Changed)));
    presses(&mut app, OnRemoval::Done);
    assert_eq!(removal(&app).page, None);

    // Its keys, ticked off one after the other.
    let [reminder] = &removal(&app).reminders[..] else {
        panic!("one list");
    };
    let reminder = OnRemoval::List(reminder.open);
    does(&mut app, reminder);
    let count = removal(&app).list.as_ref().expect("it's open").rows.len();
    assert_eq!(count, 4);
    for at in 0..count {
        let list = removal(&app).list.as_ref().expect("it stays open");
        let number = list.rows[at];
        does(&mut app, OnRemoval::List(number));
    }
    assert_eq!(removal(&app).reminders, []);
}

#[test]
fn the_old_laptop_shows_what_happens_when_an_answer_gets_lost() {
    let mut app = ready(Vec::new());
    removes(&mut app, "Old laptop");
    assert_eq!(sheet(&app).primary, EffectiveAction::TryAgain);
    assert!(!is_removed(&app));
    let prompts = app.prompts.len();
    presses(&mut app, OnRemoval::TryAgain);
    assert!(is_removed(&app));
    assert_eq!(app.prompts.len(), prompts, "nobody is asked twice");
    assert_eq!(app.app.as_ref().expect("a page").computers.len(), 3);
}

#[test]
fn a_script_leads_to_every_other_page() {
    let asks = |question| RemovalScript {
        question,
        ..RemovalScript::default()
    };
    let warns = RemovalQuestion::Asks {
        last_approver: true,
    };
    let mut app = ready(vec![
        asks(RemovalQuestion::NoAnswer),
        asks(warns),
        asks(RemovalQuestion::Refused(Refusal::NotAllowed)),
        RemovalScript {
            verdict: RemovalVerdict::Refused(Refusal::Changed),
            ..RemovalScript::default()
        },
        // It asks once more by itself after that.
        RemovalScript::default(),
        asks(RemovalQuestion::Withdrawn),
    ]);
    let closes = |app: &mut App| {
        let sheet = sheet(app).actions.sheet;
        does(app, OnRemoval::Dismiss(sheet));
    };
    opens(&mut app, "Attic");
    assert_eq!(sheet(&app).primary, EffectiveAction::TryAgain);
    presses(&mut app, OnRemoval::TryAgain);
    assert_eq!(sheet(&app).primary, EffectiveAction::Remove);
    let with_a_warning = sheet(&app).rendered.page.clone();
    closes(&mut app);
    opens(&mut app, "Attic");
    assert_eq!(sheet(&app).primary, EffectiveAction::None);
    closes(&mut app);
    removes(&mut app, "Attic");
    assert_eq!(sheet(&app).primary, EffectiveAction::Remove);
    assert_ne!(sheet(&app).rendered.page, with_a_warning);
    closes(&mut app);
    opens(&mut app, "Attic");
    assert_eq!(removal(&app).page, None);
    assert_eq!(removal(&app).offers, []);
    assert_eq!(app.app.as_ref().expect("a page").computers.len(), 3);
}

/// Nobody can remove anything there, and nobody is asked for a finger.
#[test]
fn the_demo_that_people_see_has_none_of_it() {
    let mut app = App::demo(Player::new(World::demo(NOW)));
    app.run_until(5 * SECOND);
    let id = app.command(None, Kind::Removing(OnRemoval::SeesTheLine));
    app.run_until(app.now() + SECOND);
    assert!(matches!(app.ends.get(&id), Some(End::Refused(_))));
    assert_eq!(removal(&app), &RemovalFacts::default());
    assert!(!app.taken.iter().any(|order| order.contains("Removing")));
}
