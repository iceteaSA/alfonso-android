//! The page of what may be done without asking: when it's read, what it shows, and how a revoke goes.
//!
//! After every step of every world in these tests, whatever the last list of a computer allows has to stand on the page, nothing may
//! look revoked that is still allowed, and no revoke may leave the phone without a yes of the person, or twice.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use phone_core::phone_approval::NotHere;
use phone_core::phone_feature::{
    self, Boxed, Event, Facts, Feature, Now, Order, PageNumber, Parcel, Removable, ServiceRules,
};
use phone_core::phone_permissions::{
    Asking, Change, Choice, Effect, HolderKey, HolderPage, NotRevoked, NotSigned, Note, Offer,
    Page, PlaceState, Question, Row, Sheet, SheetState, SignedState, WhyLeftOut,
};
use phone_core::{
    Answer, Call, CardPrompt, ChangeEnd, ComputerKey, Kind, Millis, NotRun, OnFeature,
    OnPermissions, OpenPage, PageInput, PermissionsFacts, PermissionsForm, PermissionsNote,
    PermissionsShown, Prompt, ReadingId, View,
};
use serde_json::Value;

use crate::agree::{any_time, anything};
use crate::allowed::SERVICES;
use crate::changing::Manner;
use crate::computer::Service;
use crate::person::Person;
use crate::support::{HOUR, MINUTE, Random, SECOND, cases};
use crate::truth::{At, key_of};
use crate::world::{Conduct, World, member_of};

mod endings;
mod reasons;
mod starting;
mod wording;

/// What a list says that has arrived: for each module the ids that may still be allowed, with their holders.
type Listed = BTreeMap<String, BTreeMap<String, HolderKey>>;

/// How often a permission may be revoked on one computer.
#[derive(Clone, Copy, Debug, Default)]
struct Yes {
    /// How often the person has said it.
    said: usize,
    /// How many of them have been used by a call that has run or may have.
    used: usize,
    /// How often it has run.
    ran: usize,
    /// How often it had run when the person last tapped on its row. Nothing of an earlier yes is on its way then.
    ran_before: usize,
}

/// What the phone was told, and what the person has done, kept in the simplest way there is.
#[derive(Default)]
pub struct Permitted {
    told: BTreeMap<At, Listed>,
    /// The lists that are on their way, each as a whole, also when the computer has only said that nothing has changed.
    served: BTreeMap<ReadingId, (At, Value)>,
    /// Those that have reached the phone, until it has done what follows from them.
    arrived: Vec<ReadingId>,
    forgotten: BTreeSet<ReadingId>,
    yeses: BTreeMap<(At, String), Yes>,
    /// How many bytes the calls for the lists have had, and the answers.
    pub bytes: (usize, usize),
    /// What has happened to the lists last, for a test that fails.
    story: Vec<String>,
}

impl Permitted {
    pub fn tells(&mut self, what: String) {
        if self.story.len() == 40 {
            self.story.remove(0);
        }
        self.story.push(what);
    }

    pub fn is_forgotten(&mut self, reading: ReadingId) {
        self.tells(format!("{reading:?} is forgotten"));
        self.forgotten.insert(reading);
    }

    /// The core has closed the link. Nobody can say whether it has still read what had come over it just before.
    pub fn is_closed(&mut self, at: At) {
        let served = &self.served;
        self.arrived
            .retain(|reading| served.get(reading).is_none_or(|(its, _)| *its != at));
    }

    /// The core has done everything that it had to do. What it hasn't given up by then it has read.
    pub fn takes_in_what_has_come(&mut self) {
        for reading in std::mem::take(&mut self.arrived) {
            let Some((at, list)) = self.served.remove(&reading) else {
                continue;
            };
            if self.forgotten.contains(&reading) {
                continue;
            }
            let told = self.told.entry(at).or_default();
            for entry in list["modules"].as_array().expect("a list") {
                let is_read = entry["status"] == "ok";
                let part = if is_read { entry } else { &entry["last_read"] };
                let Some(rows) = part["grants"].as_array() else {
                    continue;
                };
                let name = entry["module"].as_str().expect("a name").to_owned();
                let known = told.entry(name).or_default();
                if part.get("incomplete").is_none() {
                    known.clear();
                }
                for row in rows {
                    let holder = match row["agent_id"].as_str() {
                        Some(fonso) => HolderKey::Fonso(fonso.into()),
                        None => HolderKey::Programs,
                    };
                    known.insert(row["id"].as_str().expect("an id").to_owned(), holder);
                }
            }
        }
    }

    /// Nobody knows what the last core knew, and what was on its way never goes a second time.
    pub fn the_core_is_gone(&mut self) {
        self.told.clear();
        self.served.clear();
        self.arrived.clear();
        self.forgotten.clear();
        for yes in self.yeses.values_mut() {
            yes.used = yes.said;
            yes.ran_before = yes.ran;
        }
    }
}

/// The id of the permission that a row is about. Its subject has the number in it.
fn id_of(subject: &str) -> String {
    let number = subject.strip_prefix("key ").expect("one of ours");
    format!("grant-{}", number.trim_end_matches('.'))
}

fn id_in(call: &Call) -> String {
    let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    let target = params.get("targets").map_or(&params, |targets| &targets[0]);
    target["id"].as_str().expect("an id").to_owned()
}

fn at_of(key: &str) -> At {
    (0..16).find(|at| key_of(*at) == key).expect("a computer")
}

/// All rows of what is shown. `None` for the first level and for a question, which have none.
fn rows(facts: &PermissionsFacts) -> Option<Vec<&Row>> {
    match &facts.shown {
        PermissionsShown::Holders(_) | PermissionsShown::Question => None,
        PermissionsShown::Holder(page) => Some(page.rows.iter().collect()),
        PermissionsShown::Search(page) => {
            Some(page.found.iter().flat_map(|found| &found.rows).collect())
        }
    }
}

fn everything() -> PermissionsForm {
    PermissionsForm::Search("key".to_owned())
}

impl World {
    // What is looked at in every world

    pub fn serves_a_list(&mut self, at: At, reading: ReadingId, body: &[u8]) {
        self.permitted.bytes.1 += body.len();
        let list = self.truth.allowed.list(at);
        let now = self.now();
        let told = format!("{now}: {at} answers {reading:?} with {} bytes", body.len());
        self.permitted.tells(told);
        self.permitted.served.insert(reading, (at, list));
    }

    pub fn a_list_arrives(&mut self, reading: ReadingId) {
        if self.permitted.served.contains_key(&reading) {
            let told = format!("{}: {reading:?} arrives", self.now());
            self.permitted.tells(told);
        }
        self.permitted.arrived.push(reading);
    }

    /// What an unpaired computer has said goes with it.
    pub fn knows_only_the_paired(&mut self) {
        for at in 0..self.computers.len() {
            if !self.is_paired(at) {
                self.permitted.told.remove(&at);
                self.permitted.served.retain(|_, (its, _)| *its != at);
            }
        }
    }

    pub fn a_revoke_leaves(&mut self, at: At, call: &Call) {
        let id = id_in(call);
        let yes = self.permitted.yeses.get(&(at, id.clone()));
        let yes = yes.copied().unwrap_or_default();
        assert!(
            yes.used < yes.said,
            "{id} is revoked at {at} without a yes, or twice: {yes:?}"
        );
    }

    pub fn a_revoke_runs(&mut self, at: At, call: &Call) {
        let yes = self.permitted.yeses.entry((at, id_in(call))).or_default();
        yes.ran += 1;
        assert!(yes.ran <= yes.said, "it runs twice at {at}: {yes:?}");
    }

    pub fn a_revoke_has_ended(&mut self, at: At, call: &Call, end: &ChangeEnd) {
        if !matches!(end, ChangeEnd::DidNotRun(_)) {
            let yes = self.permitted.yeses.entry((at, id_in(call))).or_default();
            yes.used += 1;
        }
    }

    /// Whatever the last list of a computer allows is on the page, and nothing is called revoked that is allowed.
    pub fn check_what_is_allowed(&self) {
        if self.view != View::Permissions {
            return;
        }
        let Some((_, facts)) = &self.screens.permissions else {
            return;
        };
        let told = self
            .permitted
            .told
            .iter()
            .filter(|(at, _)| self.is_paired(**at));
        let told: BTreeSet<(At, &String, &HolderKey)> = told
            .flat_map(|(at, modules)| {
                let all = modules.values().flatten();
                all.map(|(id, holder)| (*at, id, holder))
            })
            .collect();
        if let PermissionsShown::Holders(page) = &facts.shown {
            for (at, id, holder) in &told {
                let its = page.holders.iter().find(|row| row.key == **holder);
                assert!(
                    its.is_some(),
                    "{id} is allowed at {at}, and its holder is missing: {:#?}",
                    self.permitted.story
                );
            }
            assert!(!page.nothing || told.is_empty(), "something is allowed");
            return;
        }
        let Some(rows) = rows(facts) else {
            return;
        };
        let is_shown = |holder: &HolderKey| match &facts.shown {
            PermissionsShown::Holder(page) => page.holder.key == *holder,
            PermissionsShown::Search(page) => page.text == "key",
            PermissionsShown::Holders(_) | PermissionsShown::Question => false,
        };
        let mut shown: BTreeSet<(At, String)> = BTreeSet::new();
        for row in &rows {
            let id = id_of(row.subject.as_str());
            for place in &row.places {
                let at = at_of(place.computer.key.as_str());
                assert!(shown.insert((at, id.clone())), "{id} is there twice");
                match &place.state {
                    PlaceState::Revoked { .. } => {
                        assert!(!self.truth.allowed.is_live(at, &id), "{id} looks revoked");
                    }
                    PlaceState::NotReached => {
                        let yes = self.permitted.yeses.get(&(at, id.clone()));
                        let yes = yes.copied().unwrap_or_default();
                        assert_eq!(yes.ran, yes.ran_before, "{id} was sent all the same");
                    }
                    _ => {}
                }
            }
            if row.revoked && is_shown(&row.holder) {
                // Computers that say something else about the same permission have rows of their own.
                let others = rows.iter().filter(|other| other.subject == row.subject);
                let others = others.flat_map(|other| &other.places);
                let others = others.filter(|its| !matches!(its.state, PlaceState::Revoked { .. }));
                let others: BTreeSet<At> =
                    others.map(|its| at_of(its.computer.key.as_str())).collect();
                // The page believes what a computer has last said about itself, also when that's older than the permission.
                let says_no = |at: &At| {
                    let list = self.permitted.told.get(at);
                    list.is_some_and(|list| !list.values().any(|ids| ids.contains_key(&id)))
                };
                let live = (0..self.computers.len()).filter(|at| {
                    let is_live = self.truth.allowed.is_live(*at, &id);
                    is_live && !others.contains(at) && !says_no(at)
                });
                assert_eq!(
                    live.collect::<Vec<_>>(),
                    [0; 0],
                    "{id} looks revoked everywhere: {row:#?}\n{:#?}\n{:?}",
                    self.permitted.story,
                    self.permitted.told
                );
            }
        }
        for (at, id, _) in told.into_iter().filter(|(_, _, holder)| is_shown(holder)) {
            let is_there = shown.contains(&(at, id.clone()));
            assert!(
                is_there,
                "{id} is allowed at {at}, and isn't on the page: {shown:?}\n{:#?}\n{:?}",
                self.permitted.story, self.permitted.told,
            );
        }
    }

    // What the person does

    pub fn open_permissions(&mut self, form: PermissionsForm) {
        self.open_page(OpenPage::Permissions(form));
    }

    pub fn on_permissions(&mut self, input: OnPermissions) {
        if let Some((number, _)) = &self.screens.permissions {
            self.command(Kind::OnPage(*number, PageInput::Permissions(input)));
        }
    }

    /// The page as it was drawn last.
    pub fn permissions(&self) -> &PermissionsFacts {
        &self
            .screens
            .permissions
            .as_ref()
            .expect("the page is there")
            .1
    }

    fn permission_rows(&self) -> Vec<Row> {
        let rows = rows(self.permissions()).expect("it isn't the first level");
        rows.into_iter().cloned().collect()
    }

    fn subjects(&self) -> BTreeSet<String> {
        let rows = self.permission_rows();
        rows.iter().map(|row| id_of(row.subject.as_str())).collect()
    }

    /// How the only row stands on each of its computers.
    fn how_it_stands(&self) -> Vec<PlaceState> {
        let rows = self.permission_rows();
        assert_eq!(rows.len(), 1, "{rows:#?}");
        rows[0].places.iter().map(|its| its.state.clone()).collect()
    }

    fn page_notes(&self) -> Vec<Note> {
        match &self.permissions().shown {
            PermissionsShown::Holders(page) => page.notes.to_vec(),
            PermissionsShown::Holder(page) => page.notes.to_vec(),
            PermissionsShown::Search(page) => page.notes.to_vec(),
            PermissionsShown::Question => Vec::new(),
        }
    }

    fn question_of_the_revoke(&self) -> Option<Question> {
        match &self.permissions().asking {
            Some(Asking::Ask(question)) => Some((**question).clone()),
            _ => None,
        }
    }

    /// The person taps "Revoke" on the row of this permission.
    fn press(&mut self, id: &str) {
        let rows = self.permission_rows();
        let row = rows.iter().find(|row| id_of(row.subject.as_str()) == id);
        let row = row.expect("the row is there").clone();
        self.press_on(&row);
    }

    fn begins_anew_with(&mut self, id: &str) {
        for ((_, its), yes) in &mut self.permitted.yeses {
            if *its == id {
                yes.ran_before = yes.ran;
            }
        }
    }

    /// Another page leads the person to the question about this row.
    fn open_the_question(&mut self, at: At, module: &str, id: &str) {
        self.begins_anew_with(id);
        self.open_permissions(PermissionsForm::Removal {
            computer: key_of(at).into(),
            module: module.into(),
            id: id.into(),
        });
    }

    fn press_on(&mut self, row: &Row) {
        self.begins_anew_with(&id_of(row.subject.as_str()));
        self.on_permissions(OnPermissions::Press(row.key.clone()));
    }

    /// The person says yes: for this computer, or for all.
    fn say_yes(&mut self, on: Option<At>) {
        let question = self.question_of_the_revoke().expect("something is asked");
        let id = id_of(question.subject.as_str());
        for choice in &question.choices {
            let Choice::Only(name) = choice else {
                continue;
            };
            let at = at_of(name.key.as_str());
            if on.is_none_or(|on| on == at) {
                let yes = self.permitted.yeses.entry((at, id.clone())).or_default();
                yes.said += 1;
            }
        }
        let on = on.map(|at| key_of(at).as_str().into());
        self.on_permissions(OnPermissions::Confirm(question.id, on));
    }

    fn lists_read(&self) -> u32 {
        let readings = self.tally.readings.get(&Service::Permissions);
        readings.copied().unwrap_or_default()
    }

    /// What the record says about permissions.
    fn noted(&self) -> Vec<PermissionsNote> {
        let notes = self.notes.lock().expect("nobody panics with it");
        let noted = notes.iter().filter_map(|note| match note {
            phone_core::Note::Permissions(_, note) => Some(note.clone()),
            _ => None,
        });
        noted.collect()
    }

    fn ran(&self) -> usize {
        self.permitted.yeses.values().map(|yes| yes.ran).sum()
    }
}

/// A phone at rest, with a Fonso on the first of these computers.
fn at_rest_with(computers: usize) -> (World, String) {
    let mut world = World::new(computers, 1);
    let mut fonso = String::new();
    world.change_truth(|truth| fonso = truth.hire(0));
    world.comes_to_rest();
    (world, fonso)
}

/// The same with something allowed on all of them, and the page open.
fn with_one(computers: usize) -> (World, String) {
    let (mut world, fonso) = at_rest_with(computers);
    let on: Vec<At> = (0..computers).collect();
    let id = world.truth.allowed.allow("vault", &on, Some(&fonso));
    world.open_permissions(PermissionsForm::Holder(HolderKey::Fonso(
        fonso.as_str().into(),
    )));
    world.run(SECOND);
    assert_eq!(world.subjects(), BTreeSet::from([id.clone()]));
    (world, id)
}

fn leaves_the_page(world: &mut World) {
    world.show(View::Home);
}

// When it's read

#[test]
fn nothing_is_read_before_the_page_opens_and_nothing_once_it_is_left() {
    let (mut world, _) = at_rest_with(2);
    world.truth.allowed.allow("vault", &[0], None);
    world.run(HOUR);
    assert_eq!(world.lists_read(), 0);

    let opened_at = world.now();
    world.open_permissions(PermissionsForm::Holders);
    world.run(SECOND);
    assert_eq!(world.lists_read(), 2, "one for each computer");
    let now = world.now();
    let PermissionsShown::Holders(page) = &world.permissions().shown else {
        panic!("the list of holders should be open");
    };
    assert!(matches!(page.checked_at, Some(at) if (opened_at..=now).contains(&at)));
    world.run(29 * SECOND + 500);
    assert_eq!(world.lists_read(), 4);
    world.run(10 * MINUTE);
    assert_eq!(world.lists_read(), 44);

    leaves_the_page(&mut world);
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(world.lists_read(), 0);
    assert_eq!(world.core().wake_at(), None);
    assert!(!world.screens.batches.contains_key(&View::Permissions));
}

#[test]
fn it_is_read_at_once_when_the_app_comes_to_the_front_and_with_a_new_session() {
    let (mut world, _) = with_one(1);
    world.run(5 * SECOND);
    world.go_back();
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(world.lists_read(), 0, "nobody looks at it");
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.lists_read(), 1);

    world.run(5 * SECOND);
    world.forget_the_past();
    world.break_session(0, 0);
    world.run(SECOND);
    assert_eq!(world.lists_read(), 1);
}

/// An answer can allow something for good, or refuse it.
#[test]
fn an_answer_to_an_approval_reads_the_list_of_its_computer() {
    let (mut world, _) = with_one(1);
    let mut card = String::new();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.keys().next().expect("somebody").clone();
        card = truth.file_card(0, &fonso, None);
    });
    world.run(SECOND);
    world.open_approval(0, &card);
    world.run(2 * SECOND);
    world.manners.insert(0, Manner::Slow(3 * SECOND));
    world.tap_option("allow");
    world.run(SECOND);
    world.open_permissions(PermissionsForm::Holders);
    world.run(SECOND);
    world.forget_the_past();
    world.run(3 * SECOND);
    assert_eq!(world.lists_read(), 1);
}

#[test]
fn a_computer_that_is_away_is_waited_for_like_for_a_tap_and_then_the_page_says_so() {
    let (mut world, id) = with_one(2);
    world.run(5 * SECOND);
    leaves_the_page(&mut world);
    world.vanish(1, 0);
    world.run(MINUTE);
    world.open_permissions(PermissionsForm::Holders);
    let is_silent = |world: &World| {
        let notes = world.page_notes();
        let mut silent = notes.iter().filter_map(|note| match note {
            Note::Silent { computer, .. } => Some(at_of(computer.key.as_str())),
            _ => None,
        });
        silent.next()
    };
    world.run(29 * SECOND);
    assert_eq!(is_silent(&world), None);
    world.run(SECOND);
    assert_eq!(is_silent(&world), Some(1));
    // Its row is still there, and is the same one.
    world.on_permissions(OnPermissions::Look(everything()));
    world.run(0);
    assert_eq!(world.permission_rows()[0].places.len(), 2);

    world.come_back(1);
    world.run(SECOND);
    assert_eq!(is_silent(&world), None);
    assert_eq!(world.subjects(), BTreeSet::from([id]));
}

/// A computer that is there and answers nothing isn't there for this page either, and a slow one is waited for.
#[test]
fn a_slow_list_comes_and_one_that_never_comes_is_silence() {
    let (mut world, _) = with_one(1);
    leaves_the_page(&mut world);
    world.run(MINUTE);
    world.behave(0, Service::Permissions, Conduct::Slow(25 * SECOND));
    world.open_permissions(PermissionsForm::Holders);
    world.run(50 * SECOND);
    assert_eq!(world.page_notes(), []);
    world.behave(0, Service::Permissions, Conduct::Hangs);
    world.run(3 * MINUTE);
    assert!(matches!(world.page_notes()[..], [Note::Silent { .. }]));
}

#[test]
fn a_computer_that_does_not_show_them_to_this_phone_says_so_with_its_code() {
    let (mut world, _) = with_one(1);
    world.truth.allowed.hides.insert(0);
    world.run(MINUTE);
    assert!(matches!(world.page_notes()[..], [Note::NotAllowed { .. }]));
    world.run(5 * MINUTE);
    let refused = PermissionsNote::NotShown("permissions_operator_required".to_owned());
    assert_eq!(world.noted(), [refused], "once, and not each time");
    // As soon as it does, the page finds out by itself.
    world.truth.allowed.hides.clear();
    world.run(MINUTE);
    assert_eq!(world.page_notes(), []);
}

#[test]
fn an_answer_that_cannot_be_read_costs_nothing_and_is_noted_without_a_word_of_it() {
    let (mut world, id) = with_one(1);
    world.behave(0, Service::Permissions, Conduct::GarbledAnswers);
    world.run(MINUTE);
    assert_eq!(world.subjects(), BTreeSet::from([id]));
    let noted = world.noted();
    assert!(!noted.is_empty());
    for note in noted {
        assert!(matches!(note, PermissionsNote::Unreadable(_)), "{note:?}");
    }
}

/// The tap wants a newer list than the one that is just on its way. That it has to wait longer than half a minute says nothing about
/// either of them.
#[test]
fn a_tap_during_a_slow_reading_throws_nothing_away() {
    let (mut world, id) = with_one(1);
    world.behave(0, Service::Permissions, Conduct::Slow(38 * SECOND));
    // The first try is too slow, and from then on the computer gets twice the time.
    world.run(5 * MINUTE);
    let other = world.truth.allowed.allow("vault", &[0], None);
    world.forget_the_past();
    while world.lists_read() == 0 {
        world.run(SECOND);
    }
    world.on_permissions(OnPermissions::Look(everything()));
    world.run(0);
    world.press(&id);
    world.run(38 * SECOND);
    assert_eq!(world.subjects(), BTreeSet::from([id, other]));
    assert_eq!(world.page_notes(), []);
    assert_eq!(world.permissions().asking, Some(Asking::Reading));
    world.run(40 * SECOND);
    assert!(world.question_of_the_revoke().is_some());
}

// What it shows

#[test]
fn only_the_form_that_is_shown_is_made_and_only_when_something_has_changed() {
    let (mut world, fonso) = at_rest_with(1);
    for _ in 0..3 {
        world.truth.allowed.allow("vault", &[0], Some(&fonso));
    }
    world.command(Kind::Show(View::Permissions));
    world.run(SECOND);
    let PermissionsShown::Holders(page) = &world.permissions().shown else {
        panic!("it begins with who has something");
    };
    let holders = page
        .holders
        .iter()
        .map(|row| (row.name.as_deref(), row.count));
    let name = world.truth.fonsos[&fonso].name.clone();
    assert_eq!(holders.collect::<Vec<_>>(), [(Some(name.as_str()), 3)]);

    world.on_permissions(OnPermissions::Look(PermissionsForm::Search("key 2".into())));
    world.run(0);
    assert_eq!(world.subjects(), BTreeSet::from(["grant-2".to_owned()]));
    world.forget_the_past();
    // The Fonso works, and nothing of that is on this page.
    for _ in 0..5 {
        world.change_truth(|truth| {
            let fonso = truth.fonsos.values_mut().next().expect("somebody");
            fonso.words = Some("I'm on it".to_owned());
        });
        world.run(SECOND);
    }
    assert!(!world.screens.batches.contains_key(&View::Permissions));

    world.change_truth(|truth| {
        let fonso = truth.fonsos.values_mut().next().expect("somebody");
        fonso.name = "Ada".to_owned();
        truth.names_changed += 1;
    });
    world.on_permissions(OnPermissions::Look(PermissionsForm::Holders));
    world.run(5 * SECOND);
    let PermissionsShown::Holders(page) = &world.permissions().shown else {
        panic!("it's another form now");
    };
    assert_eq!(page.holders[0].name.as_deref(), Some("Ada"));
}

/// Nothing comes from a computer at that moment. Only the time has gone on.
#[test]
fn a_permission_that_ends_at_a_moment_is_over_on_the_page_then() {
    let (mut world, id) = with_one(1);
    let ends = world.real() + 40 * SECOND;
    world.truth.allowed.ends_at(&id, ends);
    world.run(31 * SECOND);
    let is_over = |world: &World| world.permission_rows()[0].ends.over;
    let left = ends - world.real();
    world.forget_the_past();
    world.run(left - 1);
    assert!(!is_over(&world));
    world.run(1);
    assert!(is_over(&world));
    assert_eq!(world.lists_read(), 0);
}

#[test]
fn an_input_of_an_earlier_opening_does_nothing() {
    let (mut world, id) = with_one(1);
    let (number, _) = world.screens.permissions.clone().expect("the page");
    let row = world.permission_rows()[0].key.clone();
    leaves_the_page(&mut world);
    world.open_permissions(everything());
    world.run(SECOND);
    world.command(Kind::OnPage(
        number,
        PageInput::Permissions(OnPermissions::Press(row)),
    ));
    world.run(SECOND);
    assert_eq!(world.permissions().asking, None);
    world.press(&id);
    world.run(SECOND);
    assert!(world.question_of_the_revoke().is_some());
}

/// Commands without a reply are kept for the next core, and the record of the app has the pages and the commands in it.
#[test]
fn neither_what_is_typed_nor_what_it_is_about_stands_in_any_debug_text() {
    let secret = "github-token";
    let search = PermissionsForm::Search(secret.to_owned());
    let holder = PermissionsForm::Holder(HolderKey::Project(format!("/work/{secret}").into()));
    let mut world = World::new(1, 1);
    let open = |form| Kind::Open(OpenPage::Permissions(form));
    let input = |input| Kind::OnPage(1, PageInput::Permissions(input));
    for kind in [
        open(search.clone()),
        open(holder.clone()),
        input(OnPermissions::Look(search.clone())),
        input(OnPermissions::Press(secret.into())),
    ] {
        let command = world.screens.new_command(kind);
        assert!(!format!("{command:?}").contains(secret), "{command:?}");
    }
    assert!(!format!("{:?}", OnPermissions::Look(search.clone())).contains(secret));
    world.person.open = Some(OpenPage::Permissions(search));
    world.view = View::Permissions;
    assert!(!format!("{:?}", world.config()).contains(secret));
    let (world, _) = with_one(1);
    assert_eq!(
        format!("{:?}", world.permissions()),
        "PermissionsFacts(Holder)"
    );
}

// Revoking

#[test]
fn a_revoke_goes_from_the_tap_to_the_row_with_one_call() {
    let (mut world, id) = with_one(1);
    world.run(5 * SECOND);
    world.forget_the_past();
    world.press(&id);
    world.run(0);
    assert_eq!(world.permissions().asking, Some(Asking::Reading));
    world.run(SECOND);
    assert_eq!(
        world.lists_read(),
        1,
        "only what was read a moment ago can be revoked"
    );
    assert_eq!(world.tally.changes, 0, "nothing goes before the yes");

    world.say_yes(Some(0));
    world.run(0);
    assert_eq!(
        world.how_it_stands(),
        [PlaceState::Revoking {
            asks_the_person: false
        }]
    );
    world.run(200);
    assert_eq!(
        world.how_it_stands(),
        [PlaceState::Revoked {
            stopping: false,
            why: None
        }]
    );
    world.run(200);
    assert_eq!(world.subjects(), BTreeSet::new(), "a list has it no more");
    assert_eq!((world.tally.changes, world.lists_read()), (1, 2));
    world.run(MINUTE);
    assert_eq!(world.ran(), 1);
}

#[test]
fn on_all_computers_is_a_call_to_each_and_the_row_waits_for_all() {
    let (mut world, id) = with_one(3);
    world.press(&id);
    world.run(SECOND);
    let question = world.question_of_the_revoke().expect("it's asked");
    assert_eq!(question.choices[0], Choice::Everywhere);
    world.manners.insert(2, Manner::Slow(10 * SECOND));
    world.say_yes(None);
    world.run(5 * SECOND);
    assert!(!world.permission_rows()[0].revoked);
    assert!(world.how_it_stands().contains(&PlaceState::Revoking {
        asks_the_person: false
    }));
    world.run(10 * SECOND);
    assert_eq!(world.subjects(), BTreeSet::new());
    assert_eq!((world.ran(), world.tally.changes), (3, 3));
}

#[test]
fn a_yes_for_several_goes_to_those_that_answer_while_one_is_away() {
    let (mut world, id) = with_one(3);
    world.vanish(2, 0);
    world.run(MINUTE);
    world.press(&id);
    world.run(31 * SECOND);
    let question = world.question_of_the_revoke().expect("it's asked");
    assert_eq!(question.silent.len(), 1);
    assert!(
        matches!(&question.choices[0], Choice::These { computers } if computers.len() == 2),
        "{:?}",
        question.choices
    );
    world.say_yes(None);
    world.run(10 * SECOND);
    assert_eq!((world.ran(), world.tally.changes), (2, 2));
}

/// The computer asks who is there, and the person has nearly five minutes for that.
#[test]
fn the_answer_may_take_five_minutes() {
    let (mut world, id) = with_one(1);
    world.press(&id);
    world.run(SECOND);
    world.truth.allowed.next.insert(0, "declined");
    world.manners.insert(0, Manner::Slow(290 * SECOND));
    world.say_yes(Some(0));
    world.run(280 * SECOND);
    assert_eq!(
        world.how_it_stands(),
        [PlaceState::Revoking {
            asks_the_person: false
        }]
    );
    world.run(15 * SECOND);
    assert_eq!(
        world.how_it_stands(),
        [PlaceState::NotRevoked(NotRevoked::NotVerified, None)]
    );
    let code = "operator_confirmation_declined".to_owned();
    assert_eq!(world.noted(), [PermissionsNote::NotRevoked(code)]);
}

/// Without a refusal more is allowed. So the computer always asks who is there, and the row says so while it waits.
#[test]
fn a_refusal_goes_only_when_the_computer_has_asked_the_person() {
    let (mut world, fonso) = at_rest_with(1);
    let id = world.truth.allowed.forbid("vault", &[0], Some(&fonso));
    world.open_permissions(everything());
    world.run(SECOND);
    let row = world.permission_rows().remove(0);
    assert_eq!(
        (row.effect, row.offer),
        (Effect::Refused, Offer::AllowAgain)
    );
    let waits = [PlaceState::Revoking {
        asks_the_person: true,
    }];
    world.press(&id);
    world.run(SECOND);
    let question = world.question_of_the_revoke().expect("it's asked");
    assert_eq!(question.change, Change::AllowAgain);
    world.truth.allowed.next.insert(0, "declined");
    world.manners.insert(0, Manner::Slow(290 * SECOND));
    world.say_yes(Some(0));
    world.run(280 * SECOND);
    assert_eq!(world.how_it_stands(), waits);
    world.run(15 * SECOND);
    let state = PlaceState::NotRevoked(NotRevoked::NotVerified, None);
    assert_eq!(world.how_it_stands(), [state]);
    assert!(world.truth.allowed.is_live(0, &id), "nothing has changed");

    world.manners.clear();
    world.press(&id);
    world.run(SECOND);
    world.say_yes(Some(0));
    world.run(0);
    assert_eq!(world.how_it_stands(), waits);
    world.run(SECOND);
    assert_eq!(world.subjects(), BTreeSet::new());
    assert_eq!(world.ran(), 2);
}

/// It takes two questions to the computer until the person sees what they would sign, and both leave only when somebody looks.
#[test]
fn a_refusal_of_several_computers_is_prepared_by_one_of_them() {
    let (mut world, fonso) = at_rest_with(2);
    let id = world.truth.allowed.forbid("vault", &[0, 1], Some(&fonso));
    world.open_permissions(everything());
    world.run(SECOND);
    world.press(&id);
    world.run(0);
    assert_eq!(world.permissions().asking, Some(Asking::Reading));
    world.run(SECOND);
    let Some(Asking::NothingLeft(left_out)) = &world.permissions().asking else {
        panic!("{:?}", world.permissions().asking);
    };
    assert!(matches!(left_out[0].why, WhyLeftOut::ModuleAway { .. }));
    world.on_permissions(OnPermissions::Again);
    world.run(0);
    assert_eq!(world.permissions().asking, Some(Asking::Reading));
    world.vanish(0, 0);
    world.vanish(1, 0);
    world.run(MINUTE);
    assert!(matches!(
        world.permissions().asking,
        Some(Asking::NoAnswer { .. })
    ));
    assert_eq!(world.tally.changes, 0);
    assert!(world.truth.allowed.is_live(0, &id));
}

#[test]
fn a_revoke_whose_answer_is_lost_is_never_sent_again_and_the_list_says_what_became_of_it() {
    for (manner, is_gone) in [(Manner::LosesTheAnswer, true), (Manner::Vanishes, false)] {
        let (mut world, id) = with_one(1);
        world.press(&id);
        world.run(SECOND);
        world.manners.insert(0, manner);
        world.say_yes(Some(0));
        // The library gives up after the time that the computer may take.
        world.run(299 * SECOND);
        let lists_say = world.subjects().is_empty();
        assert_eq!(
            lists_say, is_gone,
            "{manner:?}: the readings go on meanwhile"
        );
        world.run(5 * SECOND);
        assert_eq!(world.tally.changes, 1, "{manner:?}");
        assert_eq!(world.truth.allowed.is_live(0, &id), !is_gone);
        if !is_gone {
            let row = &world.permission_rows()[0];
            assert_eq!(
                (row.offer, world.how_it_stands()),
                (Offer::Revoke, vec![PlaceState::Allowed])
            );
        }
        world.run(10 * MINUTE);
        assert_eq!(world.tally.changes, 1, "{manner:?}");
    }
}

#[test]
fn without_the_computer_nothing_is_sent_and_the_row_says_that_it_is_still_allowed() {
    let (mut world, id) = with_one(1);
    world.press(&id);
    world.run(SECOND);
    world.vanish(0, 0);
    world.run(0);
    world.say_yes(Some(0));
    world.run(29 * SECOND);
    assert_eq!(
        world.how_it_stands(),
        [PlaceState::Revoking {
            asks_the_person: false
        }]
    );
    world.run(2 * SECOND);
    assert_eq!(world.how_it_stands(), [PlaceState::NotReached]);
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(world.tally.changes, 0);
    assert_eq!(world.how_it_stands(), [PlaceState::Allowed]);
}

/// The person taps, and goes on to something else. The revoke goes on, and nothing is read for a page that nobody looks at.
#[test]
fn a_revoke_that_ends_after_the_page_was_left_is_right_when_it_opens_again() {
    let (mut world, id) = with_one(1);
    world.press(&id);
    world.run(SECOND);
    world.manners.insert(0, Manner::Slow(10 * SECOND));
    world.say_yes(Some(0));
    world.run(SECOND);
    leaves_the_page(&mut world);
    world.run(5 * SECOND);
    world.forget_the_past();
    world.run(10 * MINUTE);
    assert_eq!((world.lists_read(), world.ran()), (0, 1));
    world.open_permissions(everything());
    world.run(0);
    assert_eq!(
        world.how_it_stands(),
        [PlaceState::Revoked {
            stopping: false,
            why: None
        }]
    );
    assert_eq!(
        world.page_notes(),
        [],
        "nobody has to think that it's silent"
    );
    world.run(SECOND);
    assert_eq!(world.subjects(), BTreeSet::new());
    assert_eq!(world.lists_read(), 1);
}

/// It would end something without the question that the page asks.
#[test]
fn no_command_of_the_app_revokes_anything() {
    let (mut world, id) = with_one(1);
    let params = format!(r#"{{"module":"vault","id":"{id}"}}"#);
    let params = serde_json::value::RawValue::from_string(params).expect("it's JSON");
    let tap = phone_core::phone_changes::Tap::Revoke(phone_core::phone_changes::Revoke {
        params: params.into(),
    });
    let command = world.command_at(0, Kind::Tap(tap));
    world.run(MINUTE);
    let malformed = phone_core::End::Refused(phone_core::Refused::Malformed);
    assert_eq!(world.screens.ends[&command], malformed);
    assert!(world.truth.allowed.is_live(0, &id));
}

#[test]
fn no_command_of_the_app_publishes_a_permission() {
    use phone_core::phone_changes::{PublishPermission, Tap};
    let (mut world, _) = with_one(1);
    let params = serde_json::value::RawValue::from_string(
        r#"{"containers_b64url":["YQ"],"subject_names":{"tool":"Note"}}"#.into(),
    )
    .expect("it's JSON");
    let command = world.command_at(
        0,
        Kind::Tap(Tap::PublishPermission(PublishPermission {
            params: params.into(),
        })),
    );
    world.run(MINUTE);
    assert_eq!(
        world.screens.ends[&command],
        phone_core::End::Refused(phone_core::Refused::Malformed)
    );
    assert!(world.truth.allowed.published.is_empty());
}

// The question alone, over a page of a feature that shows the same rules

/// What the page of a feature hears of the rules, as in the facts that it was given last.
type Below = Arc<Mutex<Option<Arc<ServiceRules>>>>;

/// It only shows the rules of one computer.
struct ShowsRules(Below);

impl Feature for ShowsRules {
    const NAME: &'static str = "rules";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = ComputerKey;
    type Input = ();
    type Page = ();

    // The tests make theirs with a place for what it hears.
    fn new(_: phone_feature::Random) -> Self {
        Self(Below::default())
    }

    fn hears(
        &mut self,
        event: Event<ComputerKey, ()>,
        facts: &Arc<Facts>,
        _: Now,
    ) -> Vec<Order<ComputerKey, ()>> {
        *self.0.lock().expect("nobody panics with it") = facts.service_rules.clone();
        match event {
            Event::Opened(page, computer) => vec![Order::ServiceRules(page, Some(computer))],
            _ => Vec::new(),
        }
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}

/// Gives the app that page. To be called before the app is opened.
fn has_a_page_with_rules(world: &mut World) -> Below {
    let below = Below::default();
    let its = below.clone();
    world.features = Arc::new(move || vec![Boxed::new(ShowsRules(its.clone()))]);
    below
}

/// What the page shows now. `None` when it isn't told of any computer's.
fn rules_in(below: &Below) -> Option<Vec<(String, Removable)>> {
    let its = below.lock().expect("nobody panics with it").clone()?;
    let rules = its.rules.iter();
    Some(rules.map(|(id, its)| (id.to_string(), *its)).collect())
}

const FREE: Removable = Removable::Offered {
    asks_the_person: false,
};

impl World {
    /// The person opens the page with the rules of this computer.
    fn open_the_rules(&mut self, at: At) -> PageNumber {
        self.command(Kind::Feature(OnFeature::Open {
            feature: ShowsRules::NAME,
            what: Parcel::new(ComputerKey::from(key_of(at))),
        }))
    }

    fn close_the_rules(&mut self, page: PageNumber) {
        self.command(Kind::Feature(OnFeature::Close(page)));
    }
}

/// A phone at rest with the page of the first computer's rules. There is one, with this id.
fn with_a_rule(computers: usize, refuses: bool) -> (World, Below, String, PageNumber) {
    let mut world = World::new(computers, 1);
    let below = has_a_page_with_rules(&mut world);
    let id = world.truth.allowed.rule(0, refuses);
    world.comes_to_rest();
    assert_eq!(rules_in(&below), None, "nobody has asked");
    let page = world.open_the_rules(0);
    world.run(SECOND);
    let is_free = Removable::Offered {
        asks_the_person: refuses,
    };
    assert_eq!(rules_in(&below), Some(vec![(id.clone(), is_free)]));
    (world, below, id, page)
}

/// No page of a feature is there. It's as after a tap on the row, without the row.
#[test]
fn a_question_alone_is_asked_and_goes_with_the_answer() {
    let (mut world, _) = at_rest_with(2);
    let id = world.truth.allowed.rule(0, false);
    world.open_the_question(0, SERVICES, &id);
    world.run(0);
    assert!(world.permissions().shown == PermissionsShown::Question);
    assert_eq!(world.permissions().asking, Some(Asking::Reading));
    world.run(SECOND);
    assert_eq!(world.lists_read(), 2, "one for each computer, and no more");
    let question = world.question_of_the_revoke().expect("it's asked");
    assert_eq!(id_of(question.subject.as_str()), id);
    world.say_yes(Some(0));
    world.run(0);
    assert_eq!(world.permissions().asking, None, "the sheet closes");
    world.run(SECOND);
    assert_eq!(world.ran(), 1);
    assert!(!world.truth.allowed.is_live(0, &id));

    // Nothing is left to ask about it, and the sheet says that itself.
    leaves_the_page(&mut world);
    world.open_the_question(0, SERVICES, &id);
    world.run(SECOND);
    assert_eq!(world.permissions().asking, Some(Asking::NotHere));
    leaves_the_page(&mut world);
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(world.lists_read(), 0);
    assert_eq!(world.core().wake_at(), None);
}

/// Whoever of the two is left still gets what it needs, and nothing more is read than that.
#[test]
fn each_of_two_pages_goes_on_without_the_other() {
    let (mut world, below, id, page) = with_a_rule(3, false);
    assert_eq!(world.lists_read(), 1, "only the computer that is shown");
    world.forget_the_past();
    world.run(10 * MINUTE);
    assert_eq!(world.lists_read(), 20, "every half minute");

    world.forget_the_past();
    world.open_the_question(0, SERVICES, &id);
    world.run(SECOND);
    assert!(world.question_of_the_revoke().is_some());
    assert_eq!(world.lists_read(), 3, "the page of the permissions has all");
    world.forget_the_past();
    leaves_the_page(&mut world);
    world.run(10 * MINUTE);
    assert_eq!(world.lists_read(), 20);
    assert_eq!(rules_in(&below), Some(vec![(id.clone(), FREE)]));

    // Now the one below goes first.
    world.open_the_question(0, SERVICES, &id);
    world.run(SECOND);
    let question = world.question_of_the_revoke();
    world.close_the_rules(page);
    world.run(0);
    assert_eq!(rules_in(&below), None);
    assert!(question.is_some());
    assert_eq!(world.question_of_the_revoke(), question);
    world.forget_the_past();
    world.run(10 * MINUTE);
    assert_eq!(world.lists_read(), 60);
    leaves_the_page(&mut world);
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(world.lists_read(), 0);
    assert_eq!(world.core().wake_at(), None);
}

#[test]
fn a_question_of_one_page_never_shows_on_another() {
    let (mut world, below, id, _) = with_a_rule(1, false);
    let other = world.truth.allowed.rule(0, false);
    world.open_the_question(0, SERVICES, &id);
    world.run(SECOND);
    assert!(world.question_of_the_revoke().is_some());
    let (sheet, _) = world.screens.permissions.clone().expect("the sheet");
    leaves_the_page(&mut world);
    world.run(SECOND);
    world.open_permissions(everything());
    world.run(SECOND);
    assert_eq!(world.permissions().asking, None);

    // And one that was asked there isn't the one that the sheet asks.
    world.press(&other);
    world.run(SECOND);
    assert!(world.question_of_the_revoke().is_some());
    world.open_the_question(0, SERVICES, &id);
    world.run(0);
    assert_eq!(world.permissions().asking, Some(Asking::Reading));
    world.run(SECOND);
    let question = world.question_of_the_revoke().expect("it's asked");
    assert_eq!(id_of(question.subject.as_str()), id);
    // A late yes of the first sheet is no yes to this one.
    let yes = OnPermissions::Confirm(question.id, None);
    world.command(Kind::OnPage(sheet, PageInput::Permissions(yes)));
    world.run(MINUTE);
    assert_eq!(world.ran(), 0);
    let both = Some(vec![(id, FREE), (other, FREE)]);
    assert_eq!(rules_in(&below), both);
}

/// The sheet closes with the yes. What becomes of it, the page below says.
#[test]
fn the_page_below_says_how_far_a_removal_is() {
    let (mut world, below, id, _) = with_a_rule(2, true);
    let is = |how_far| Some(vec![(id.clone(), how_far)]);
    world.open_the_question(0, SERVICES, &id);
    world.run(SECOND);
    world.manners.insert(0, Manner::Slow(200 * SECOND));
    world.say_yes(Some(0));
    world.run(0);
    assert_eq!(world.permissions().asking, None);
    leaves_the_page(&mut world);
    world.run(10 * SECOND);
    assert_eq!(rules_in(&below), is(Removable::Underway));
    world.run(191 * SECOND);
    assert_eq!((world.ran(), world.tally.changes), (1, 1));
    assert_eq!(rules_in(&below), Some(Vec::new()), "read again at once");

    // The module is away, and the computer does it later.
    let id = world.truth.allowed.rule(0, false);
    let is = |how_far| Some(vec![(id.clone(), how_far)]);
    world.manners.clear();
    world.run(MINUTE);
    world.open_the_question(0, SERVICES, &id);
    world.run(SECOND);
    world.truth.allowed.is_off(0, SERVICES, true);
    world.say_yes(Some(0));
    world.run(0);
    leaves_the_page(&mut world);
    world.run(5 * SECOND);
    assert_eq!(rules_in(&below), is(Removable::Pending));
    world.run(2 * MINUTE);
    assert_eq!(rules_in(&below), is(Removable::Pending));
}

#[test]
fn nothing_is_read_for_a_page_below_while_the_app_is_in_the_back() {
    let (mut world, below, id, _) = with_a_rule(2, false);
    world.run(5 * SECOND);
    world.go_back();
    world.forget_the_past();
    let other = world.truth.allowed.rule(0, true);
    world.run(HOUR);
    assert_eq!(world.lists_read(), 0, "nobody looks at it");
    assert_eq!(rules_in(&below), Some(vec![(id.clone(), FREE)]));
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.lists_read(), 1);
    let refusal = Removable::Offered {
        asks_the_person: true,
    };
    assert_eq!(rules_in(&below), Some(vec![(id, FREE), (other, refusal)]));

    // One that is away wakes nobody again and again, and what it had said last stays.
    world.vanish(0, 0);
    world.run(5 * MINUTE);
    assert_eq!(rules_in(&below).map(|rules| rules.len()), Some(2));
}

// The storage

/// What the file has for each computer, by the length of its list.
fn on_the_storage(world: &mut World) -> BTreeMap<At, Vec<u8>> {
    world.end_core();
    let store = phone_store::open(phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    });
    let kept = store.expect("the files are good").cache.permissions();
    let kept = kept.expect("they can be read").into_iter();
    kept.map(|(key, list)| (at_of(key.as_str()), list))
        .collect()
}

fn opens_again(world: &mut World) {
    world.go_front_unopened();
    world.open();
}

#[test]
fn a_new_start_shows_the_last_list_at_once_and_reads_it_only_when_the_page_opens() {
    let (mut world, id) = with_one(1);
    world.run(MINUTE);
    leaves_the_page(&mut world);
    world.run(MINUTE);
    world.end_core();
    opens_again(&mut world);
    world.run(MINUTE);
    world.forget_the_past();
    let jobs = world.jobs;
    world.run(MINUTE);
    assert_eq!((world.jobs, world.lists_read()), (jobs, 0));

    world.open_permissions(everything());
    world.run(0);
    assert_eq!(world.subjects(), BTreeSet::from([id]));
    assert!(matches!(
        world.page_notes()[..],
        [Note::NotYetRead { since: Some(_), .. }]
    ));
    world.run(SECOND);
    assert_eq!(world.page_notes(), []);
    let (_, answer) = world.permitted.bytes;
    assert!(answer < 120, "{answer} bytes, and nothing has changed");
}

#[test]
fn a_list_that_changes_again_and_again_is_written_once_in_ten_seconds() {
    let (mut world, _) = with_one(1);
    world.run(10 * SECOND);
    let before = world.jobs;
    // Each reading brings another list, because the person taps on a row again and again.
    for _ in 0..20 {
        let id = world.truth.allowed.allow("vault", &[0], None);
        world.on_permissions(OnPermissions::Look(everything()));
        world.run(0);
        let row = world.permission_rows()[0].key.clone();
        world.on_permissions(OnPermissions::Press(row));
        world.run(SECOND);
        assert!(world.subjects().contains(&id));
        world.on_permissions(OnPermissions::Dismiss);
    }
    world.run(10 * SECOND);
    let writes = world.jobs - before;
    assert!((2..=4).contains(&writes), "{writes} writes");
    let newest = world.truth.allowed.all_on(0);
    let kept = on_the_storage(&mut world).remove(&0).expect("it's there");
    let kept = String::from_utf8(kept).expect("it's a text");
    assert!(newest.iter().all(|id| kept.contains(&format!("\"{id}\""))));
}

#[test]
fn what_a_computer_said_goes_with_it_and_with_the_account() {
    let (mut world, id) = with_one(2);
    world.run(MINUTE);
    world.join(member_of([0]));
    world.run(MINUTE);
    assert_eq!(world.permission_rows()[0].places.len(), 1);
    assert_eq!(
        on_the_storage(&mut world).into_keys().collect::<Vec<_>>(),
        [0]
    );
    opens_again(&mut world);
    world.run(MINUTE);
    // It's paired again. It begins with nothing, and says it all anew.
    world.forget_the_past();
    world.join(member_of([0, 1]));
    world.run(SECOND);
    assert_eq!(world.subjects(), BTreeSet::from([id]));
    assert_eq!(world.permission_rows()[0].places.len(), 2);
    world.run(MINUTE);
    world.join(phone_core::Membership::default());
    world.run(MINUTE);
    assert_eq!(on_the_storage(&mut world), BTreeMap::new());
}

// Everything at once

/// The computers of a random world, seen with nothing of what belongs to one phone alone: when it was read, and what has just been
/// said about a revoke.
#[derive(Debug, PartialEq)]
struct Plain {
    page: Page,
    holders: Vec<HolderPage>,
    rows: Vec<Row>,
}

fn plain(world: &mut World) -> Plain {
    world.open_permissions(PermissionsForm::Holders);
    world.run(MINUTE);
    let PermissionsShown::Holders(mut page) = world.permissions().shown.clone() else {
        panic!("it's another form");
    };
    (page.checked_at, page.said) = (None, Vec::new());
    let mut holders = Vec::new();
    for holder in &page.holders {
        let form = PermissionsForm::Holder(holder.key.clone());
        world.on_permissions(OnPermissions::Look(form));
        world.run(0);
        let PermissionsShown::Holder(mut page) = world.permissions().shown.clone() else {
            panic!("it's another form");
        };
        (page.checked_at, page.said) = (None, Vec::new());
        holders.push(page);
    }
    world.on_permissions(OnPermissions::Look(everything()));
    world.run(0);
    Plain {
        page,
        holders,
        rows: world.permission_rows(),
    }
}

fn any_form(world: &mut World) -> PermissionsForm {
    let fonsos: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    match world.random.below(6) {
        0 => PermissionsForm::Holders,
        1 => PermissionsForm::Holder(HolderKey::Programs),
        2 if !fonsos.is_empty() => {
            let fonso = world.random.one_of(&fonsos);
            PermissionsForm::Holder(HolderKey::Fonso(fonso.as_str().into()))
        }
        3 => PermissionsForm::Search("computer 1".to_owned()),
        _ => everything(),
    }
}

/// One thing that the person does on the page, or on the way there.
fn does_something_there(world: &mut World) {
    let is_there = world.view == View::Permissions && world.screens.permissions.is_some();
    if !is_there {
        let form = any_form(world);
        return world.open_permissions(form);
    }
    if world.random.once_in(10) {
        return asks_for_any(world);
    }
    if let Some(question) = world.question_of_the_revoke()
        && !world.random.once_in(4)
    {
        if world.is_slow {
            // The question on the screen may be an older one.
            return;
        }
        let choice = world.random.one_of(&question.choices);
        let on = match choice {
            Choice::Everywhere | Choice::These { .. } => None,
            Choice::Only(name) => Some(at_of(name.key.as_str())),
        };
        return world.say_yes(on);
    }
    let rows = rows(world.permissions()).unwrap_or_default().into_iter();
    let rows = rows.filter(|row| matches!(row.offer, Offer::Revoke | Offer::AllowAgain));
    let rows: Vec<Row> = rows.cloned().collect();
    match world.random.below(12) {
        0..6 if !rows.is_empty() => {
            let row = world.random.one_of(&rows);
            world.press_on(&row);
        }
        6 => world.on_permissions(OnPermissions::Dismiss),
        7 => world.on_permissions(OnPermissions::PutAway(1)),
        8 => leaves_the_page(world),
        _ => {
            let form = any_form(world);
            world.on_permissions(OnPermissions::Look(form));
        }
    }
}

/// Another page leads to the question about something, which may be gone by now.
fn asks_for_any(world: &mut World) {
    let at = world.random.below(world.computers.len());
    let mut all = world.truth.allowed.named_on(at);
    all.push((SERVICES, "grant-0".to_owned()));
    let (module, id) = world.random.one_of(&all);
    world.open_the_question(at, module, &id);
}

fn any_manner(random: &mut Random) -> Manner {
    match random.below(9) {
        0 => Manner::DoesNotRun(NotRun::NoConnection),
        1 => Manner::DoesNotRun(NotRun::NotReady),
        2 => Manner::DoesNotRun(NotRun::NotOffered),
        3 => Manner::Vanishes,
        4 | 5 => Manner::LosesTheAnswer,
        6 => Manner::Refuses("permissions_unavailable"),
        7 => Manner::Slow(random.between(0, 290 * SECOND)),
        _ => Manner::FindsOut,
    }
}

fn any_conduct(random: &mut Random) -> Conduct {
    match random.below(6) {
        0 => Conduct::Slow(random.between(0, 50 * SECOND)),
        1 => Conduct::LongAnswers(random.between(1, 60 * SECOND)),
        2 => Conduct::Hangs,
        3 => Conduct::RefusesReadings(phone_core::Refusal::NotAllowed),
        4 => Conduct::LosesReadings,
        _ => Conduct::GarbledAnswers,
    }
}

fn something(world: &mut World) {
    if world.is_stopped() || world.random.once_in(8) {
        return anything(world);
    }
    let at = world.random.below(world.computers.len());
    match world.random.below(16) {
        0..4 => {
            let fonsos: Vec<String> = world.truth.fonsos.keys().cloned().collect();
            let computers = world.computers.len();
            (world.truth.allowed).change(&mut world.random, computers, &fonsos);
        }
        4 => {
            let conduct = any_conduct(&mut world.random);
            world.behave(at, Service::Permissions, conduct);
        }
        5 => world.is_good_at(at, Service::Permissions),
        6 if world.random.once_in(2) => {
            world.manners.remove(&at);
        }
        6 => {
            let manner = any_manner(&mut world.random);
            world.manners.insert(at, manner);
        }
        15 => {
            // The page of a feature, which can lie below the one of the permissions. The last one closes with a new one.
            let page = world.open_the_rules(at);
            if world.random.once_in(3) {
                world.close_the_rules(page);
            }
        }
        7 => {
            // The app ends in the middle of whatever it has to do.
            let steps = world.random.below(8);
            world.half_settle(steps);
            world.end_core();
            world.go_front_unopened();
            world.open();
            let steps = world.random.below(8);
            world.half_settle(steps);
        }
        8 if world.random.once_in(3) => world.does_something(),
        _ => does_something_there(world),
    }
}

#[test]
fn whatever_happens_what_is_allowed_is_on_the_page_and_no_revoke_goes_twice() {
    let seen = Mutex::new(BTreeMap::<&'static str, usize>::new());
    cases("whatever_happens_what_is_allowed", 120, |case| {
        let mut world = World::new(1 + (case % 3) as usize, case);
        let computers = world.computers.len();
        let below = has_a_page_with_rules(&mut world);
        world.change_truth(|truth| {
            for at in 0..3 {
                truth.hire(at % computers);
            }
        });
        for at in 0..computers {
            world.truth.allowed.rule(at, at == 1);
        }
        for _ in 0..4 {
            let fonsos: Vec<String> = world.truth.fonsos.keys().cloned().collect();
            (world.truth.allowed).change(&mut world.random, computers, &fonsos);
        }
        world.open();
        world.run(5 * SECOND);
        for _ in 0..120 {
            something(&mut world);
            let span = any_time(&mut world.random).min(6 * MINUTE);
            world.run(span);
        }
        world.clock.takes_back_the_stop();
        world.is_well();
        world.truth.allowed.is_well();
        world.join(member_of(0..computers));
        // The longest that a revoke can be on its way, and the longest patience with a list.
        world.run(8 * MINUTE);
        leaves_the_page(&mut world);
        world.open_the_rules(0);
        world.run(MINUTE);
        let rules = world.truth.allowed.named_on(0).into_iter();
        let rules = rules.filter(|(module, _)| *module == SERVICES);
        let rules: Vec<_> = rules.map(|(_, id)| (id, FREE)).collect();
        assert_eq!(rules_in(&below), Some(rules));
        let first = plain(&mut world);
        assert!(world.screens.open.is_empty(), "a command has no reply");

        // What is on the page is what is so.
        let shown: BTreeSet<(At, String)> = (first.rows.iter())
            .flat_map(|row| {
                let id = id_of(row.subject.as_str());
                let places = row.places.iter();
                places.map(move |place| {
                    assert_eq!(place.state, PlaceState::Allowed, "{id}");
                    (at_of(place.computer.key.as_str()), id.clone())
                })
            })
            .collect();
        let live = (0..computers).flat_map(|at| {
            let all = world.truth.allowed.all_on(at).into_iter();
            all.map(move |id| (at, id))
        });
        assert_eq!(shown, live.collect::<BTreeSet<_>>());
        assert_eq!(first.page.nothing, shown.is_empty());

        let mut seen_now = seen.lock().expect("nobody panics with it");
        let yeses = world.permitted.yeses.values();
        let (said, ran) = yeses.fold((0, 0), |(said, ran), yes| (said + yes.said, ran + yes.ran));
        *seen_now.entry("a yes").or_default() += said;
        *seen_now.entry("a revoke that ran").or_default() += ran;
        *seen_now.entry("allowed in the end").or_default() += shown.len();
        *seen_now.entry("lists").or_default() += world.lists_read() as usize;
        drop(seen_now);

        // Another phone, with nothing on its storage, sees the same.
        let mut world = world.with_another_phone();
        world.view = View::Home;
        // Its commands begin with the same numbers as those of the first one.
        world.person = Person::default();
        world.open();
        world.run(MINUTE);
        assert_eq!(plain(&mut world), first);
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:?}");
    if std::env::var_os("PHONE_CORE_CASE").is_none() {
        for what in ["a yes", "a revoke that ran", "allowed in the end", "lists"] {
            let often = seen.get(what).copied().unwrap_or_default();
            assert!(often > 100, "{what}: {often} times, and that proves little");
        }
    }
}

/// The process ends after so many small steps of the loop, the storage and the screen, counted from the yes. What the computer has
/// got by then it has got once, and the next core sends nothing.
#[test]
fn the_app_can_end_at_every_step_of_a_revoke() {
    let mut ran = BTreeSet::new();
    for steps in 0..60 {
        let (mut world, id) = with_one(2);
        world.press(&id);
        world.run(SECOND);
        world.say_yes(None);
        for step in 0..steps {
            match step % 4 {
                0 => {
                    world.core().turn();
                    world.carry_orders();
                }
                1 => {
                    world.core().store();
                }
                2 => {
                    world.fetch();
                }
                _ => world.run_the_world(40),
            }
        }
        world.end_core();
        opens_again(&mut world);
        let before = world.tally.changes;
        world.run(10 * MINUTE);
        assert_eq!(
            world.tally.changes, before,
            "after {steps} steps something goes again"
        );
        let app = world.screens.app.as_ref().expect("the first page");
        assert_eq!(app.untold, [], "the page says how it stands");
        let live: BTreeSet<At> = (0..2)
            .filter(|at| world.truth.allowed.is_live(*at, &id))
            .collect();
        ran.insert(live.len());
        let shown: BTreeSet<At> = (world.permission_rows().iter())
            .flat_map(|row| row.places.clone())
            .map(|place| at_of(place.computer.key.as_str()))
            .collect();
        assert_eq!(shown, live, "after {steps} steps");
    }
    assert!(
        ran.contains(&2) && ran.contains(&0),
        "{ran:?}: both have to happen"
    );
}

// Signing

/// Everything of the first computer that waits is confirmed only by a finger. `None` for a refusal of all computers.
fn with_a_record(waits: Option<At>) -> (World, String) {
    let (mut world, fonso) = at_rest_with(2);
    let real = world.real();
    let allowed = &mut world.truth.allowed;
    let id = match waits {
        Some(_) => allowed.allow("vault", &[0, 1], Some(&fonso)),
        None => allowed.forbid("vault", &[0, 1], Some(&fonso)),
    };
    allowed.has_a_record(&id, waits, real);
    world.truth.guards.real = real;
    world.open_permissions(everything());
    world.run(5 * SECOND);
    (world, id)
}

impl World {
    /// The person presses the button that leads to a sheet.
    fn presses_for_a_sheet(&mut self) {
        let row = self.permission_rows().remove(0);
        let place = row.places.iter().find(|place| place.can_confirm);
        self.on_permissions(match place {
            Some(place) => OnPermissions::PressConfirm(row.key.clone(), place.computer.key.clone()),
            None => OnPermissions::Press(row.key.clone()),
        });
        self.run(SECOND);
    }

    fn sheet(&self) -> Sheet {
        match &self.permissions().asking {
            Some(Asking::Sign(sheet)) => (**sheet).clone(),
            other => panic!("no sheet: {other:?}"),
        }
    }

    fn signs_the_sheet(&mut self) {
        let id = self.sheet().id;
        self.on_permissions(OnPermissions::Sign(id));
        self.run(0);
    }

    /// What was sent with signed records, each text once.
    fn signed_texts(&self) -> BTreeSet<&str> {
        let all = self.truth.allowed.published.iter();
        all.map(|(_, params)| params.as_str()).collect()
    }

    fn how_the_signed_stands(&self) -> Option<SignedState> {
        let states = self.permission_rows().remove(0).places.into_iter();
        let mut signed = states.filter_map(|place| match place.state {
            PlaceState::Signed { state, .. } => Some(state),
            _ => None,
        });
        signed.next()
    }

    /// How many lines the storage has. The core ends for it.
    fn kept_records(&mut self) -> usize {
        self.end_core();
        let opening = phone_store::Opening {
            folder: self.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        };
        let sent = phone_store::open(opening).expect("the files are free").sent;
        crate::entrance::unlock(&sent);
        sent.signed_records().expect("they can be read").len()
    }
}

#[test]
fn what_was_read_is_signed_with_one_finger_and_reaches_one_computer() {
    for waits in [Some(0), None] {
        let (mut world, id) = with_a_record(waits);
        world.presses_for_a_sheet();
        let sheet = world.sheet();
        assert_eq!(sheet.parts.len(), 1);
        assert_eq!(sheet.parts[0].lines.len(), 1);
        assert_eq!(world.permissions().cannot_sign, None);
        assert_eq!(world.screens.prompts, []);
        world.signs_the_sheet();
        assert_eq!(
            world.screens.prompts[0].2,
            Prompt::Card(CardPrompt::Permission)
        );
        assert_eq!(world.sheet().state, SheetState::Signing);
        assert_eq!(world.tally.changes, 0, "nothing before the finger");
        world.manners.insert(0, Manner::Slow(3 * SECOND));
        world.manners.insert(1, Manner::Slow(3 * SECOND));
        world.gives_the_finger();
        world.run(SECOND);
        assert_eq!(world.permissions().asking, None);
        assert_eq!(world.how_the_signed_stands(), Some(SignedState::UnderWay));
        world.run(5 * SECOND);
        assert_eq!(world.truth.allowed.published.len(), 1);
        if waits.is_none() {
            // It's gone from both by now. Only one list says so, and the refusal stays until the other one does, too.
            let row = world.permission_rows().remove(0);
            assert_eq!((row.places.len(), row.revoked), (1, false));
            assert_eq!(world.how_the_signed_stands(), Some(SignedState::Telling));
        }
        world.run(MINUTE);
        match waits {
            Some(at) => {
                assert!(!world.truth.allowed.waits(at, &id));
                let rows = world.permission_rows();
                let places = rows[0].places.iter();
                assert!(
                    places
                        .clone()
                        .all(|place| place.state == PlaceState::Allowed)
                );
                assert!(places.clone().all(|place| place.waiting.is_none()));
            }
            None => assert_eq!(world.subjects(), BTreeSet::new(), "gone from every list"),
        }
        assert_eq!(world.kept_records(), 0);
    }
}

#[test]
fn an_open_lift_warns_about_the_silent_computer_and_retires_its_old_yes() {
    let (mut world, _) = with_a_record(None);
    world.vanish(1, 0);
    world.run(MINUTE);
    world.presses_for_a_sheet();
    let before = world.sheet();
    assert!(
        matches!(&before.not_known[..], [Note::Silent { computer, .. }] if at_of(computer.key.as_str()) == 1)
    );
    assert_eq!(world.permissions().warnings.len(), 1);
    assert_eq!(world.permissions().cannot_sign, None);

    world.come_back(1);
    world.run(SECOND);
    let after = world.sheet();
    assert_ne!(before.id, after.id);
    assert!(world.permissions().warnings.is_empty());

    world.on_permissions(OnPermissions::Sign(before.id));
    world.run(0);
    assert!(world.screens.prompts.is_empty());
    world.signs_the_sheet();
    assert_eq!(world.sheet().state, SheetState::Signing);
}

/// The computer has them and its answer is lost. The same bytes go again, by themselves and after a start.
#[test]
fn after_a_lost_answer_the_same_bytes_go_again() {
    let (mut world, id) = with_a_record(Some(0));
    world.presses_for_a_sheet();
    world.signs_the_sheet();
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.gives_the_finger();
    world.run(2 * MINUTE);
    leaves_the_page(&mut world);
    world.run(SECOND);
    assert!(!world.truth.allowed.published.is_empty());
    assert_eq!(world.kept_records(), 1);
    opens_again(&mut world);
    world.manners.clear();
    world.run(5 * MINUTE);
    assert!(
        world.truth.allowed.published.len() > 1,
        "they have gone once more"
    );
    assert_eq!(world.signed_texts().len(), 1, "and are the same");
    assert_eq!(world.screens.prompts, []);
    assert!(!world.truth.allowed.waits(0, &id));
    assert_eq!(world.kept_records(), 0);
}

/// The process ends after so many small steps, counted from the finger. Either nothing has left and nothing ever does, or the same
/// bytes arrive in the end.
#[test]
fn the_app_can_end_at_every_step_after_the_finger() {
    let mut arrived = BTreeSet::new();
    for steps in 0..40 {
        let (mut world, id) = with_a_record(Some(0));
        world.presses_for_a_sheet();
        world.signs_the_sheet();
        world.gives_the_finger();
        for step in 0..steps {
            match step % 4 {
                0 => {
                    world.core().turn();
                    world.carry_orders();
                }
                1 => {
                    world.core().store();
                }
                2 => {
                    world.fetch();
                }
                _ => world.run_the_world(40),
            }
        }
        world.end_core();
        opens_again(&mut world);
        world.run(5 * MINUTE);
        let texts = world.signed_texts().len();
        assert!(texts <= 1, "after {steps} steps: one finger, one text");
        assert_eq!(
            world.truth.allowed.waits(0, &id),
            texts == 0,
            "after {steps} steps"
        );
        assert_eq!(world.kept_records(), 0, "after {steps} steps");
        arrived.insert(texts);
    }
    assert_eq!(arrived, BTreeSet::from([0, 1]), "both have to happen");
}

#[test]
fn a_phone_that_cannot_sign_says_why_before_the_press() {
    let (mut world, fonso) = at_rest_with(2);
    let real = world.real();
    let id = world.truth.allowed.allow("vault", &[0, 1], Some(&fonso));
    world.truth.allowed.has_a_record(&id, Some(0), real);
    world.truth.guards.real = real;
    // The computer takes its word about the app back, and the phone hears of it in the next session.
    world.entrance.proven.insert(0, false);
    world.break_session(0, 0);
    world.open_permissions(everything());
    world.run(5 * SECOND);
    world.presses_for_a_sheet();
    assert_eq!(world.permissions().cannot_sign, Some(NotHere::NotAccepted));
    world.signs_the_sheet();
    assert_eq!(world.screens.prompts, []);
    world.entrance.proven.remove(&0);
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert_eq!(world.permissions().cannot_sign, None);
    world.signs_the_sheet();
    assert_eq!(world.screens.prompts.len(), 1);
}

#[test]
fn the_prompt_goes_with_the_page_and_a_no_leaves_the_sheet() {
    let (mut world, _) = with_a_record(Some(0));
    world.presses_for_a_sheet();
    world.signs_the_sheet();
    world.answers_a_prompt(Answer::Cancelled);
    world.run(0);
    let why = SheetState::NotSigned(NotSigned::NotVerified);
    assert_eq!(world.sheet().state, why);
    world.signs_the_sheet();
    assert_eq!(world.screens.prompts.len(), 1);
    // Another device was faster, and the next list says so.
    let id = world.subjects().first().expect("one").clone();
    world.truth.allowed.end(0, &id);
    world.run(MINUTE);
    assert_eq!(
        world.screens.prompts,
        [],
        "what stands behind it isn't so any more"
    );
    assert!(matches!(
        world.permissions().asking,
        Some(Asking::NothingLeft(_))
    ));

    let (mut world, _) = with_a_record(Some(0));
    world.presses_for_a_sheet();
    world.signs_the_sheet();
    leaves_the_page(&mut world);
    world.run(SECOND);
    assert_eq!(world.screens.prompts, []);
    world.run(MINUTE);
    assert_eq!(world.tally.changes, 0);
}

#[test]
fn records_that_a_computer_refuses_are_noted_and_the_button_is_back() {
    let (mut world, _) = with_a_record(Some(0));
    world.presses_for_a_sheet();
    world.signs_the_sheet();
    world.truth.allowed.refuses_records = Some("elicitation_invalid_request");
    world.gives_the_finger();
    world.run(5 * SECOND);
    assert_eq!(world.how_the_signed_stands(), Some(SignedState::Refused));
    let code = "elicitation_invalid_request".to_owned();
    assert_eq!(world.noted(), [PermissionsNote::NotPublished(code)]);
    assert!(
        world.permission_rows()[0]
            .places
            .iter()
            .any(|place| place.can_confirm)
    );
    world.run(5 * MINUTE);
    assert_eq!(world.truth.allowed.published.len(), 1);
    assert_eq!(world.kept_records(), 0);
}

// What it costs

#[test]
fn opening_the_page_and_looking_at_it_for_ten_minutes_costs_little() {
    let (mut world, fonso) = at_rest_with(3);
    for number in 0..40 {
        let on: &[At] = if number % 2 == 0 { &[0, 1, 2] } else { &[0] };
        world.truth.allowed.allow("vault", on, Some(&fonso));
    }
    let costs = |world: &World| {
        let (asked, answered) = world.permitted.bytes;
        (world.lists_read(), asked, answered)
    };
    world.open_permissions(PermissionsForm::Holders);
    world.run(10 * SECOND);
    println!("the first time on this phone: {:?}", costs(&world));
    leaves_the_page(&mut world);
    world.run(MINUTE);
    world.end_core();
    opens_again(&mut world);
    world.run(MINUTE);

    world.forget_the_past();
    world.open_permissions(PermissionsForm::Holders);
    world.run(10 * SECOND);
    let opening = costs(&world);
    println!("opened after a start, nothing has changed: {opening:?}");
    assert_eq!(opening.0, 3, "a call for each computer");
    assert!(opening.1 + opening.2 < 1_100, "{opening:?}");
    assert_eq!(world.tally.requests(), 3);

    world.forget_the_past();
    let jobs = world.jobs;
    world.run(10 * MINUTE);
    let looking = costs(&world);
    println!("ten minutes: {looking:?}");
    assert_eq!(looking.0, 60, "every half minute");
    // More than a quarter of each question are the names of what this app understands.
    assert!(looking.1 + looking.2 < 21_500, "{looking:?}");
    assert_eq!(world.jobs, jobs, "nothing is written");
}

/// A stop of the loop's own times. Nothing here waits longer than it has to.
#[test]
fn a_page_that_nobody_can_fill_wakes_nobody() {
    let mut world = World::new(1, 1);
    world.vanish(0, 0);
    world.open();
    world.run(MINUTE);
    world.open_permissions(PermissionsForm::Holders);
    world.run(MINUTE);
    let wake_at: Option<Millis> = world.core().wake_at();
    assert_eq!(
        wake_at, None,
        "the computer is away, and the page has said so"
    );
}
