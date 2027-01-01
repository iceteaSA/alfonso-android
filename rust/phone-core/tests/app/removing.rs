//! Removing a lost computer from the account, in the work loop: what is asked of whom, what the person sees, and what stays on the phone.

use std::collections::BTreeSet;
use std::sync::Mutex;

use phone_core::phone_devices::PromptFor;
use phone_core::phone_devices::account_removal::{
    DeviceRecordOffer, Dismissal, DisplayedActions, DriverRequest, EffectiveAction, Page,
};
use phone_core::remove_computer::{Card, Refusal};
use phone_core::{
    AccountEnd, Answer, End, Field, Kind, Leaves, LeavingStep, OnAccount, OnLeaving, OnRemoval,
    Prompt, Refused, RemovingOrder, Report,
};
use serde_json::{Value, json};

use crate::agree::anything;
use crate::entrance::with_store;
use crate::removals::{Challenge, VaultSays, Verdict, row};
use crate::support::{MINUTE, SECOND, cases};
use crate::truth::{At, key_of};
use crate::world::{World, member_of};

const SIGNED: Answer = Answer::Signed(Vec::new());

/// The phone belongs to an account with these computers, is paired with all of them, and can sign for it.
fn ready(computers: usize, seed: u64) -> World {
    let mut world = without_key(computers, seed);
    world.sets_up_its_key();
    world
}

fn without_key(computers: usize, seed: u64) -> World {
    let mut world = World::new(computers, seed);
    world.change_truth(|truth| {
        for at in 0..computers {
            truth.hire(at);
        }
    });
    world.can_remove_computers();
    world.open();
    world.run(10 * SECOND);
    world
}

/// The recorded answers of a vault, by their names.
fn recorded(name: &str) -> Value {
    const CHECKS: &str =
        include_str!("../../../phone-devices/tests/behaviour/account_removal/check_replies.jsonl");
    const NAMES: &str =
        include_str!("../../../phone-devices/tests/behaviour/account_removal/names_replies.jsonl");
    let lines = CHECKS.lines().chain(NAMES.lines());
    let mut lines = lines.map(|line| serde_json::from_str::<Value>(line).expect("it's JSON"));
    let its = lines.find(|line| line["case"] == name);
    its.expect("it was recorded")["reply"].take()
}

fn vault(home: Value, names: &str) -> VaultSays {
    VaultSays {
        home: Some(home),
        check: recorded("taken"),
        names: recorded(names),
    }
}

fn everywhere() -> Value {
    json!({"home": true, "home_member_id": null, "mode": "fleet"})
}

impl World {
    fn sets_up_its_key(&mut self) {
        self.command(Kind::Account(OnAccount::SetUp));
        self.settle();
        self.answers_android(SIGNED);
        self.run(10 * SECOND);
    }

    fn answers_android(&mut self, answer: Answer) {
        let (number, ..) = self.screens.prompts.remove(0);
        self.command(Kind::Answer(number, answer));
        self.settle();
    }

    /// The number of the line of this computer.
    fn line_of(&self, at: At) -> Option<u64> {
        let offers = self.removal().offers.iter();
        let mut its = offers.filter(|offer| offer.computer.as_str() == key_of(at));
        its.next().map(|offer| offer.open)
    }

    fn on_removal(&mut self, what: OnRemoval) -> Option<End> {
        let id = self.command(Kind::Removing(what));
        self.settle();
        self.screens.ends.get(&id).cloned()
    }

    fn removal_page(&self) -> &Page {
        self.removal().page.as_ref().expect("the sheet is open")
    }

    fn shown(&self) -> DisplayedActions {
        self.removal_page().actions
    }

    /// Somebody has lost this computer, and the person opens the sheet about it.
    fn asks_about(&mut self, at: At) {
        self.removals.lost.insert(at);
        let line = self.line_of(at).expect("it can be removed");
        assert_eq!(self.on_removal(OnRemoval::Open(line)), Some(End::Done));
        self.run(SECOND);
        assert_eq!(self.removal_page().primary, EffectiveAction::Remove);
    }

    /// The person presses the button that removes, and Android asks for them.
    fn presses_remove(&mut self) {
        let shown = self.shown();
        assert_eq!(self.on_removal(OnRemoval::Remove(shown)), Some(End::Done));
        self.run(SECOND);
        assert_eq!(self.screens.prompts.len(), 1, "the prompt is there");
    }

    fn removes(&mut self, at: At) {
        self.asks_about(at);
        self.presses_remove();
        self.answers_android(SIGNED);
        self.run(5 * SECOND);
    }

    fn is_removed(&self) -> bool {
        let cards = &self.removal_page().rendered.page.cards;
        cards.iter().any(|card| matches!(card, Card::Keys { .. }))
    }

    fn words_for(&mut self, at: At, text: &str) {
        let draft = Kind::Draft {
            field: Field::Room(format!("rm_{at}").as_str().into()),
            text: text.to_owned(),
            edition: 0,
            cursor: None,
            answers: None,
            urgent: false,
        };
        self.command_at(at, draft);
        self.settle();
    }

    fn unpairs_here(&mut self, at: At, step: OnLeaving) -> Option<End> {
        let id = self.command_at(at, Kind::Unpair(step));
        self.settle();
        self.screens.ends.get(&id).cloned()
    }

    fn is_leaving_what(&self) -> Option<Leaves> {
        let app = self.screens.app.as_ref()?;
        app.leaving.as_ref().map(|its| its.what.clone())
    }

    /// The names of what the driver was told to do, in their order.
    fn removal_steps(&self) -> Vec<&'static str> {
        let orders = self.removals.orders.iter();
        orders.map(name_of_order).collect()
    }

    fn is_told_the_list(&self) -> usize {
        let steps = self.removal_steps();
        steps.iter().filter(|step| **step == "tell").count()
    }

    fn copies_checks(&self) -> usize {
        self.removals
            .asked
            .iter()
            .filter(|(_, method, _)| *method == "secret.copies_check")
            .count()
    }
}

fn name_of_order(order: &RemovingOrder) -> &'static str {
    match order {
        RemovingOrder::Start { .. } => "start",
        RemovingOrder::End => "end",
        RemovingOrder::TellRegistry => "tell",
        RemovingOrder::ReadOffer(_) => "offer?",
        RemovingOrder::Sign(..) => "sign",
        RemovingOrder::Do(request) => match request {
            DriverRequest::Prepare { .. } => "prepare",
            DriverRequest::Confirm { .. } => "confirm",
            DriverRequest::Retry { .. } => "retry",
            DriverRequest::Gate { .. } => "gate",
            DriverRequest::Abandon(_) => "abandon",
            DriverRequest::ClosePrompt(_) => "close",
            DriverRequest::Discard(_) => "discard",
        },
    }
}

// The whole way

#[test]
fn a_removal_on_a_new_phone_sets_up_approvals_and_signs_without_a_second_press() {
    let mut world = without_key(2, 1);
    world.asks_about(0);
    assert!(!world.removal_steps().contains(&"prepare"));
    world.presses_remove();
    assert_eq!(
        world.screens.prompts[0].2,
        Prompt::Account(PromptFor::SetUp)
    );

    // The setup prompt can cover the app. No second Android prompt opens until the app returns.
    world.go_back();
    world.answers_android(SIGNED);
    world.run(SECOND);
    assert!(world.screens.prompts.is_empty());
    assert_eq!(world.removal_page().primary, EffectiveAction::Disabled);
    world.go_front();
    world.run(SECOND);
    assert_eq!(
        world.screens.prompts[0].2,
        Prompt::Account(PromptFor::RemoveComputer)
    );
    world.answers_android(SIGNED);
    world.run(5 * SECOND);

    assert!(world.is_removed());
    assert!(!world.is_paired(0));
    let account = world.screens.account.as_ref().unwrap();
    assert_eq!(account.approvals.key, phone_core::phone_devices::Key::Ready);
}

#[test]
fn a_removal_on_a_new_phone_waits_for_a_press_on_a_new_warning() {
    let mut world = without_key(2, 1);
    world.removals.last_approver = true;
    world.asks_about(0);
    let before = world.removal_page().rendered.page.lines.clone();
    world.presses_remove();
    world.answers_android(SIGNED);
    world.run(SECOND);

    let page = world.removal_page();
    assert_eq!(page.primary, EffectiveAction::Remove);
    assert_eq!(page.rendered.page.lines.len(), before.len() + 1);
    assert!(world.screens.prompts.is_empty());
    assert_eq!(world.removals.signed, 0);
}

#[test]
fn a_removal_on_a_new_phone_can_stop_at_the_setup_prompt() {
    let mut world = without_key(2, 1);
    world.asks_about(0);
    world.presses_remove();
    world.answers_android(Answer::Cancelled);
    world.run(SECOND);

    assert_eq!(world.removal_page().primary, EffectiveAction::Remove);
    assert!(!world.removal_steps().contains(&"prepare"));
    assert_eq!(world.removals.signed, 0);
    let account = world.screens.account.as_ref().unwrap();
    assert_eq!(
        account.approvals.key,
        phone_core::phone_devices::Key::ToSetUp
    );
}

#[test]
fn a_removal_goes_through_both_scopes_and_takes_exactly_its_pairing() {
    for is_whole in [true, false] {
        let mut world = ready(2, 1);
        world.removals.is_whole = is_whole;
        assert_eq!(world.removal_steps(), ["start", "offer?", "start"]);
        assert_eq!(world.removal().offers.len(), 2);
        world.removals.orders.clear();
        world.asks_about(0);
        world.presses_remove();
        assert_eq!(world.removal_page().dismissal, Dismissal::Busy);
        let (_, _, what, message) = &world.screens.prompts[0];
        let expected = match is_whole {
            true => PromptFor::RemoveComputer,
            false => PromptFor::RemoveEntry,
        };
        assert_eq!(*what, Prompt::Account(expected));
        assert_eq!(message, b"what the service wants signed");
        world.answers_android(SIGNED);
        world.run(5 * SECOND);
        let steps = ["prepare", "confirm", "gate", "sign", "gate", "tell"];
        assert_eq!(world.removal_steps(), steps);
        assert_eq!(
            (world.removals.signed, world.removals.removed.len()),
            (1, 1)
        );
        assert!(world.is_removed());
        assert!(!world.is_paired(0));
        assert!(world.is_paired(1));
        assert_eq!(world.departures.begun, [], "the lost one hears nothing");
        let done = world.shown();
        assert_eq!(world.on_removal(OnRemoval::Done(done)), Some(End::Done));
        assert_eq!(world.removal().page, None);
        assert_eq!(world.line_of(0), None);
        world.run(MINUTE);
        world.check_pages();
    }
}

#[test]
fn a_computer_that_was_never_paired_is_removed_from_its_row_in_the_account() {
    let mut world = World::new(2, 1);
    world.membership = member_of([1]);
    world.can_remove_computers();
    world.open();
    world.run(10 * SECOND);
    world.sets_up_its_key();
    let [unpaired, paired] = [0, 1].map(|at| {
        let offers = world.removal().offers.iter();
        let mut its = offers.filter(|offer| offer.computer.as_str() == key_of(at));
        its.next().expect("it has a line").clone()
    });
    assert_ne!(unpaired.text, paired.text);
    world.removes(0);
    assert!(world.is_removed());
    assert!(world.is_paired(1));
}

#[test]
fn nothing_is_asked_and_nothing_appears_where_it_is_left_out() {
    let mut world = World::new(1, 1);
    world.can_remove_computers();
    world.removals.is_on = false;
    world.open();
    world.run(10 * SECOND);
    world.sets_up_its_key();
    // The toy service says so if anybody asks it.
    assert_eq!(world.on_removal(OnRemoval::SeesTheLine), Some(End::Done));
    assert_eq!(world.removal(), &phone_core::RemovalFacts::default());
    let end = world.on_removal(OnRemoval::Open(1));
    assert_eq!(end, Some(End::Refused(Refused::Changed)));
}

#[test]
fn the_service_is_asked_once_for_each_sign_in_and_when_a_page_is_opened() {
    let mut world = ready(1, 1);
    assert_eq!(world.removals.offers_read, 1);
    world.run(60 * MINUTE);
    assert_eq!(world.removals.offers_read, 1, "no clock asks");
    world.on_removal(OnRemoval::SeesTheLine);
    world.run(SECOND);
    assert_eq!(world.removals.offers_read, 2);
    // No answer is no word against it, and another list than the last one doesn't ask either.
    world.removals.offer = DeviceRecordOffer::Unavailable;
    world.on_removal(OnRemoval::SeesTheLine);
    world.account_changes(|its| {
        its.apps
            .push(row(&"c".repeat(64), "an app", "app-1", false))
    });
    world.run(SECOND);
    assert!(world.line_of(0).is_some());
    assert_eq!(
        world.removal().offers.len(),
        1,
        "an app has no page of its own"
    );
    world.removals.offer = DeviceRecordOffer::Withdrawn;
    world.on_removal(OnRemoval::SeesTheLine);
    world.run(SECOND);
    assert_eq!(world.removal().offers, []);
}

// What can go wrong at each step

#[test]
fn a_question_without_an_answer_can_be_asked_again() {
    let mut world = ready(1, 1);
    world.removals.challenges.push_back(Challenge::NoAnswer);
    let line = world.line_of(0).expect("it can be removed");
    world.on_removal(OnRemoval::Open(line));
    world.run(SECOND);
    assert_eq!(world.removal_page().primary, EffectiveAction::TryAgain);
    let again = OnRemoval::TryAgain(world.shown());
    assert_eq!(world.on_removal(again), Some(End::Done));
    world.run(SECOND);
    assert_eq!(world.removal_page().primary, EffectiveAction::Remove);
    // The tap was one on another page than this.
    assert_eq!(
        world.on_removal(again),
        Some(End::Refused(Refused::Changed))
    );
}

#[test]
fn a_refusal_at_any_step_leaves_the_computer_where_it_is() {
    for why in [Refusal::Gone, Refusal::NotAllowed, Refusal::TooMany] {
        let mut world = ready(1, 1);
        world.removals.challenges.push_back(Challenge::Refused(why));
        let line = world.line_of(0).expect("it can be removed");
        world.on_removal(OnRemoval::Open(line));
        world.run(SECOND);
        assert_eq!(world.removal_page().primary, EffectiveAction::None);
        assert!(!world.is_removed());
        world.on_removal(OnRemoval::Dismiss(world.shown().sheet));
        assert_eq!(world.removal().page, None);
        assert!(world.is_paired(0));
    }
    // The person closes the prompt, or Android can't sign. Both times it's asked anew.
    for answer in [Answer::Cancelled, Answer::Failed] {
        let mut world = ready(1, 1);
        world.asks_about(0);
        world.presses_remove();
        world.answers_android(answer);
        world.run(SECOND);
        assert_eq!(world.removals.signed, 0);
        assert_eq!(world.removal_page().primary, EffectiveAction::Remove);
        assert!(world.is_paired(0));
    }
    // What would be removed is something else by now, and the person reads it once more.
    let mut world = ready(1, 1);
    let changed = Verdict::Refuses(Refusal::Changed);
    world.removals.verdicts.push_back(changed);
    world.removes(0);
    assert_eq!((world.removals.signed, world.is_removed()), (1, false));
    assert_eq!(world.removal_page().primary, EffectiveAction::Remove);
    assert!(world.is_paired(0));
}

#[test]
fn a_feature_that_goes_between_two_steps_takes_the_sheet_with_it() {
    let mut world = ready(1, 1);
    world.removals.challenges.push_back(Challenge::IsWithdrawn);
    let line = world.line_of(0).expect("it can be removed");
    world.on_removal(OnRemoval::Open(line));
    world.run(SECOND);
    assert_eq!(
        (world.removal().page.is_some(), world.line_of(0)),
        (false, None)
    );

    // The question stands there, and the prompt does. Then another reading says that it's over.
    for prompt in [false, true] {
        let mut world = ready(1, 1);
        world.asks_about(0);
        if prompt {
            world.presses_remove();
        }
        world.removals.offer = DeviceRecordOffer::Withdrawn;
        world.on_removal(OnRemoval::SeesTheLine);
        world.run(SECOND);
        assert_eq!(world.removal().page, None);
        assert_eq!(world.screens.prompts, []);
        assert_eq!((world.removals.signed, world.line_of(0)), (0, None));
        assert!(!world.removals.has_a_decision());
        assert!(world.is_paired(0));
    }

    // Behind the signature nobody knows any more what has happened, and the page doesn't say otherwise.
    let mut world = ready(1, 1);
    world.removals.verdicts.push_back(Verdict::IsWithdrawn);
    world.removes(0);
    assert!(!world.is_removed());
    assert!(world.is_paired(0));
}

#[test]
fn a_lost_answer_is_asked_for_again_without_another_signature() {
    let mut world = ready(2, 1);
    let verdicts = [Verdict::CountsUnheard, Verdict::GetsLost, Verdict::Counts];
    world.removals.verdicts.extend(verdicts);
    world.removes(0);
    for _ in 0..2 {
        assert!(!world.is_removed());
        assert!(world.is_paired(0), "nobody knows it yet");
        let again = OnRemoval::TryAgain(world.shown());
        assert_eq!(world.removal_page().primary, EffectiveAction::TryAgain);
        assert_eq!(world.on_removal(again), Some(End::Done));
        assert_eq!(
            world.on_removal(again),
            Some(End::Refused(Refused::Changed))
        );
        world.run(SECOND);
    }
    assert!(world.is_removed());
    assert_eq!(
        (world.removals.signed, world.removals.removed.len()),
        (1, 1)
    );
    assert_eq!(world.screens.prompts, []);
    world.run(SECOND);
    assert!(!world.is_paired(0));
}

// What the phone keeps for the computer

#[test]
fn words_that_join_are_read_before_they_go() {
    let mut world = ready(2, 1);
    world.words_for(0, "some words");
    world.asks_about(0);
    let has_card = |world: &World| {
        let cards = world.removal_page().rendered.page.cards.iter();
        cards.clone().any(|card| matches!(card, Card::Lost(_)))
    };
    assert!(has_card(&world));
    assert_eq!(world.removal().lost.drafts.len(), 1);
    let before = world.shown();
    world.words_for(1, "words for the other one");
    world.run(SECOND);
    assert_eq!(world.shown(), before, "they stay");
    world.words_for(0, "other words");
    world.run(SECOND);
    let old = world.on_removal(OnRemoval::Remove(before));
    assert_eq!(old, Some(End::Refused(Refused::Changed)));
    world.presses_remove();
    // While Android asks, more is written. The signature is for something else by then.
    world.words_for(0, "still other words");
    world.answers_android(SIGNED);
    world.run(SECOND);
    assert_eq!((world.removals.signed, world.is_paired(0)), (0, true));
    world.presses_remove();
    world.answers_android(SIGNED);
    world.run(5 * SECOND);
    assert!(world.is_removed());
    assert!(!world.is_paired(0));
    world.end_core();
    let mut kept = Vec::new();
    with_sent(&world, |sent| {
        kept = sent.written_words().expect("they can be read")
    });
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].computer.as_str(), key_of(1));
}

fn with_sent(world: &World, look: impl FnOnce(&phone_store::Sent)) {
    let opening = phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    };
    look(&phone_store::open(opening).expect("the files are free").sent);
}

#[test]
fn what_is_new_during_the_request_keeps_the_computer_on_the_phone() {
    // New words, and a new pairing with the same computer.
    for is_paired_anew in [false, true] {
        let mut world = ready(2, 1);
        world.words_for(0, "some words");
        world.asks_about(0);
        world.presses_remove();
        world.delay = 20 * SECOND;
        world.answers_android(SIGNED);
        world.run(21 * SECOND);
        assert_eq!(world.removals.signed, 1, "the signature is on its way");
        if is_paired_anew {
            let before = world.pairing_number(0);
            world.join(member_of([1]));
            world.join(member_of([1, 0]));
            assert_ne!(world.pairing_number(0), before);
        } else {
            world.words_for(0, "new words");
        }
        world.run(5 * MINUTE);
        assert!(world.is_removed(), "the account has let it go");
        assert!(world.is_paired(0), "nobody has read about this");
    }
}

#[test]
fn a_storage_that_reads_nothing_gives_no_consent_and_removes_nothing() {
    let mut world = ready(1, 1);
    world.asks_about(0);
    world.core().storage_fails(Some(phone_core::Error::Full));
    let shown = world.shown();
    world.on_removal(OnRemoval::Remove(shown));
    world.run(SECOND);
    assert_eq!(world.screens.prompts, []);
    assert_eq!(world.removal_page().primary, EffectiveAction::Disabled);
    assert_eq!(world.removal_page().dismissal, Dismissal::Allowed);
    world.core().storage_fails(None);
    // The next thing that is written shows that it reads again.
    world.words_for(0, "some words");
    world.run(SECOND);
    world.presses_remove();
    world.answers_android(SIGNED);
    world.core().storage_fails(Some(phone_core::Error::Full));
    world.run(5 * SECOND);
    assert!(world.is_removed());
    assert_eq!(
        world.removal_page().dismissal,
        Dismissal::Allowed,
        "nobody waits for it"
    );
    assert!(world.is_paired(0));
}

// Signing out, other sheets, and the end of the app

#[test]
fn only_one_sheet_about_removing_a_computer_opens() {
    let mut world = ready(2, 1);
    world.unpairs_here(1, OnLeaving::Ask);
    assert!(world.is_leaving_what().is_some());
    let line = world.line_of(0).expect("it can be removed");
    let not_now = Some(End::Refused(Refused::NotNow));
    assert_eq!(world.on_removal(OnRemoval::Open(line)), not_now);
    world.unpairs_here(1, OnLeaving::Keep);
    world.asks_about(0);
    assert_eq!(world.on_removal(OnRemoval::Open(line)), not_now);
    assert_eq!(world.unpairs_here(1, OnLeaving::Ask), not_now);
    assert_eq!(world.is_leaving_what(), None);
    world.on_removal(OnRemoval::Dismiss(world.shown().sheet));
    assert_eq!(world.unpairs_here(1, OnLeaving::Ask), Some(End::Done));
}

#[test]
fn signing_out_goes_before_a_removal_and_closes_its_prompt() {
    for prompt in [false, true] {
        let mut world = ready(1, 1);
        world.asks_about(0);
        if prompt {
            world.presses_remove();
        }
        world.command(Kind::Leave(OnLeaving::Ask));
        world.run(SECOND);
        assert_eq!(world.is_leaving_what(), Some(Leaves::Phone));
        assert_eq!(
            (world.removal().page.is_some(), world.removals.signed),
            (false, 0)
        );
        assert_eq!(world.screens.prompts, []);
        assert!(!world.removals.has_a_decision());
        world.command(Kind::Leave(OnLeaving::Keep));
        world.run(SECOND);
        assert!(world.is_paired(0));
        world.asks_about(0);
    }
    // One that is on its way can't be taken back. The phone leaves all the same, and nothing of it is left.
    let mut world = ready(1, 1);
    world.asks_about(0);
    world.presses_remove();
    world.delay = 20 * SECOND;
    world.answers_android(SIGNED);
    world.run(21 * SECOND);
    assert_eq!(world.removals.signed, 1);
    world.command(Kind::Leave(OnLeaving::Ask));
    world.settle();
    assert_eq!(world.removal_page().dismissal, Dismissal::Busy);
    let step = &world.screens.app.as_ref().expect("a page").leaving;
    assert!(matches!(
        step.as_ref().map(|its| &its.step),
        Some(LeavingStep::Checking | LeavingStep::Reviewed { .. })
    ));
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert_eq!(world.removal(), &phone_core::RemovalFacts::default());
}

#[test]
fn the_next_account_has_nothing_of_the_last_one() {
    let mut world = ready(2, 1);
    world.has_a_vault_for_copies(1, vault(everywhere(), "names"));
    world.break_sessions(0);
    world.run(10 * SECOND);
    world.removes(0);
    let (shown, list) = (world.shown(), world.removal().reminders[0].open);
    let line = world.line_of(1).expect("it can be removed");
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    world.joins();
    world.pairs(1);
    world.sets_up_its_key();
    assert_ne!(world.line_of(1).expect("it can be removed"), line);
    let facts = world.removal();
    assert_eq!((&facts.page, &facts.reminders[..]), (&None, &[][..]));
    for old in [
        OnRemoval::Open(line),
        OnRemoval::Done(shown),
        OnRemoval::OpenTheList(shown),
        OnRemoval::List(list),
    ] {
        let end = world.on_removal(old);
        assert_eq!(end, Some(End::Refused(Refused::Changed)), "{old:?}");
    }
    world.asks_about(1);
    world.end_core();
    assert_eq!(lists_of(&world), None);
}

/// How far a removal goes before something happens to the app.
fn goes_to(world: &mut World, step: usize) {
    let line = world.line_of(0).expect("it can be removed");
    world.removals.lost.insert(0);
    world.on_removal(OnRemoval::Open(line));
    if step == 0 {
        return;
    }
    world.run(SECOND);
    if step == 1 {
        return;
    }
    let shown = world.shown();
    world.on_removal(OnRemoval::Remove(shown));
    if step == 2 {
        return;
    }
    world.run(SECOND);
    if step == 3 {
        return;
    }
    world.answers_android(SIGNED);
    if step == 4 {
        return;
    }
    let delay = world.delay;
    world.run(delay);
    if step == 5 {
        return;
    }
    world.run(5 * SECOND);
}

#[test]
fn the_app_can_leave_the_front_or_end_at_every_step() {
    for step in 0..=6 {
        for dies in [false, true] {
            let mut world = ready(2, 1);
            goes_to(&mut world, step);
            let has_signed = world.removals.signed == 1;
            assert_eq!(has_signed, step >= 5, "{step}");
            if dies {
                world.dies();
            } else {
                world.go_back();
                world.run(5 * MINUTE);
                world.go_front();
            }
            world.run(MINUTE);
            // Whatever was asked is asked anew, and what the person has signed stays signed once.
            assert_eq!(
                world.removals.signed,
                usize::from(step >= 5),
                "{step} {dies}"
            );
            if dies {
                assert_eq!(world.removal().page, None);
                assert_eq!(world.is_paired(0), step < 6, "{step}");
            } else if step >= 5 {
                assert!(world.is_removed());
                assert!(!world.is_paired(0));
            } else if step == 3 {
                // Android's own page has taken the app out of the front, and that isn't leaving.
                assert_eq!(world.screens.prompts.len(), 1);
                world.answers_android(Answer::Cancelled);
                world.run(SECOND);
            } else {
                assert_eq!(world.removal().page, None, "{step}");
                assert!(world.is_paired(0));
            }
            assert_eq!(world.screens.prompts, []);
            assert!(!world.removals.has_a_decision());
            world.removals.lost.clear();
            if step < 5 {
                world.on_removal(OnRemoval::Dismiss(match &world.removal().page {
                    Some(page) => page.actions.sheet,
                    None => continue,
                }));
            }
        }
    }
}

#[test]
fn no_tap_is_kept_for_later() {
    let mut world = ready(1, 1);
    world.asks_about(0);
    let shown = world.shown();
    for (kind, again) in [
        (OnRemoval::Remove(shown), true),
        (OnRemoval::Open(world.line_of(0).unwrap()), true),
    ] {
        let mut command = world.screens.new_command(Kind::Removing(kind));
        command.again = again;
        let id = command.id;
        world.give(command);
        world.settle();
        assert_eq!(world.screens.ends.get(&id), Some(&End::NotSent));
    }
    assert_eq!(world.screens.prompts, []);
    // The next core has another sheet, and none of its numbers.
    world.end_core();
    world.open();
    world.run(10 * SECOND);
    world.asks_about(0);
    assert_ne!(world.shown().sheet.id, shown.sheet.id);
    let end = world.on_removal(OnRemoval::Remove(shown));
    assert_eq!(end, Some(End::Refused(Refused::Changed)));
}

// Other connections

#[test]
fn another_connection_gets_a_question_of_its_own() {
    let mut world = ready(2, 1);
    let app = row(&"c".repeat(64), "computer 0", "app-1", false);
    world.account_changes(|its| its.apps.push(app));
    world.run(SECOND);
    world.removes(0);
    let others = &world.removal_page().rendered.others;
    assert_eq!(others.len(), 1, "{others:?}");
    let handle = others[0].handle;
    let (first, tells) = (world.shown(), world.is_told_the_list());
    world.removals.is_whole = false;
    world.on_removal(OnRemoval::OtherConnection(first, handle));
    world.run(SECOND);
    assert_ne!(world.shown().sheet, first.sheet);
    assert_eq!(world.removal_page().primary, EffectiveAction::Remove);
    world.presses_remove();
    let (_, _, what, _) = &world.screens.prompts[0];
    assert_eq!(*what, Prompt::Account(PromptFor::RemoveEntry));
    world.answers_android(SIGNED);
    world.run(5 * SECOND);
    assert!(world.is_removed());
    assert_eq!(world.removals.removed.len(), 2);
    assert_eq!(world.removal_page().rendered.others, []);
    assert!(world.is_paired(1));
    assert_eq!(world.is_told_the_list(), tells + 1, "once for each");
}

#[test]
fn a_computer_that_is_another_one_by_now_ends_the_question_and_can_be_asked_about_again() {
    let mut world = ready(1, 1);
    world.asks_about(0);
    world.account_changes(|its| _ = its.listed.insert(0, 2));
    world.run(SECOND);
    assert_eq!(world.removal().page, None);
    assert_eq!(world.is_told_the_list(), 1);
    // The closed sheet has thrown away its reading of the account's list. The driver was asked to tell the same list again, so the line is
    // back.
    world.asks_about(0);
    let line = world.line_of(0);
    world.on_removal(OnRemoval::Dismiss(world.shown().sheet));
    assert_eq!(
        world.is_told_the_list(),
        1,
        "the person has closed it themselves"
    );
    assert_eq!(world.line_of(0), line);
}

#[test]
fn a_new_connection_shows_nothing_of_the_last_list() {
    let mut world = ready(1, 1);
    let connected = Report::Devices(phone_core::phone_devices::Event::Connected);
    world.report(connected);
    world.settle();
    assert_eq!(world.removal().offers, []);
    world.removals_connect();
    world.run(SECOND);
    assert!(world.line_of(0).is_some());
}

// The keys that the computer had

#[test]
fn the_vault_that_stays_names_the_keys_and_the_list_stays_until_it_is_done() {
    let mut world = ready(3, 1);
    for at in 0..3 {
        world.has_a_vault_for_copies(at, vault(everywhere(), "names"));
    }
    world.break_sessions(0);
    world.run(10 * SECOND);
    world.asks_about(1);
    world.run(SECOND);
    let calls = |world: &World| {
        let asked = world.removals.asked.iter();
        asked.map(|(at, call, _)| (*at, *call)).collect::<Vec<_>>()
    };
    let asks = [
        (0, "secret.home"),
        (2, "secret.home"),
        (0, "secret.copies_check"),
    ];
    assert_eq!(calls(&world), asks);
    let fingerprint = phone_store::public_key(&key_of(1).as_str().into())
        .expect("it's a key")
        .fingerprint();
    assert_eq!(
        world.removals.asked[2].2,
        json!({ "fingerprint": fingerprint })
    );
    world.presses_remove();
    world.answers_android(SIGNED);
    world.run(5 * SECOND);
    assert_eq!(calls(&world)[3..], [(0, "secret.copies")]);
    let check = recorded("taken")["check_id"].clone();
    assert_eq!(world.removals.asked[3].2, json!({ "check_id": check }));
    assert!(world.removal_page().open_checklist);
    assert_eq!(world.removal().reminders.len(), 1);

    let opens = OnRemoval::OpenTheList(world.shown());
    assert_eq!(world.on_removal(opens), Some(End::Done));
    assert_eq!(world.removal().page, None);
    let list = world.removal().list.clone().expect("the list is open");
    assert_eq!(list.words.rows.len(), 4);
    assert_eq!(list.rows.len(), 4);
    world.on_removal(OnRemoval::List(list.rows[1]));
    let list = world.removal().list.clone().expect("it stays open");
    assert!(list.words.rows[1].changed);

    // The list with its tick is encrypted on the storage, and the next core has both.
    world.end_core();
    world.open();
    world.run(10 * SECOND);
    assert_eq!(world.removal().list, None);
    let reminder = world.removal().reminders[0].open;
    world.on_removal(OnRemoval::List(reminder));
    for at in [0, 2, 3] {
        let list = world.removal().list.clone().expect("the list is open");
        assert!(list.words.rows[1].changed);
        world.on_removal(OnRemoval::List(list.rows[at]));
    }
    assert_eq!(world.removal().reminders, []);
    let list = world
        .removal()
        .list
        .clone()
        .expect("a tick can be taken back");
    let close = OnRemoval::List(list.close.expect("the person can go"));
    assert_eq!(world.on_removal(close), Some(End::Done));
    assert_eq!(world.removal().list, None);
    let old = world.on_removal(close);
    assert_eq!(old, Some(End::Refused(Refused::Changed)));
    world.end_core();
    assert_eq!(lists_of(&world), None, "a list that is done is gone");
}

/// What stands on the storage about keys.
fn lists_of(world: &World) -> Option<String> {
    let mut lists = None;
    with_store(world.folder.path(), |store| {
        let account = store.own_account().expect("it can be read");
        let read = account.map(|its| store.read_checklists(&its).expect("they can be read"));
        lists = read
            .flatten()
            .map(|its| String::from_utf8(its).expect("it's JSON"));
    });
    lists
}

#[test]
fn only_a_whole_removal_with_a_vault_that_can_tell_leaves_a_list() {
    let says = |check: &str, names: &str| VaultSays {
        home: Some(everywhere()),
        check: recorded(check),
        names: recorded(names),
    };
    for (vault, is_whole, has_list) in [
        (says("taken", "names"), true, true),
        (says("taken", "more"), true, true),
        (says("taken", "names"), false, false),
        (says("taken", "empty"), true, false),
        (says("taken", "check_unknown"), true, false),
        (says("not_paired", "names"), true, false),
        (says("no_list", "names"), true, false),
        (says("unknown", "names"), true, false),
    ] {
        let mut world = ready(2, 1);
        world.has_a_vault_for_copies(1, vault);
        world.removals.is_whole = is_whole;
        world.break_sessions(0);
        world.run(10 * SECOND);
        world.removes(0);
        assert!(world.is_removed(), "the removal never waits for a vault");
        let names = (world.removals.asked.iter()).filter(|its| its.1 == "secret.copies");
        assert!(names.count() <= 1, "it's asked once");
        assert_eq!(world.removal().reminders.len(), usize::from(has_list));
        assert_eq!(world.removal_page().open_checklist, has_list);
        world.end_core();
        assert_eq!(lists_of(&world).is_some(), has_list);
    }
}

#[test]
fn no_vault_is_asked_for_a_list_when_it_isnt_clear_which_one_has_it() {
    let itself = || json!({"home": true, "home_member_id": null});
    let vault_of = |at: At| {
        let key = phone_store::public_key(&key_of(at).as_str().into()).expect("it's a key");
        format!("fed-computer:{}", key.fingerprint())
    };
    let other = |at: At| json!({"home": false, "home_member_id": vault_of(at)});
    // What the two that stay say, and which of them is asked. The first one is lost.
    for (one, two, asked) in [
        (itself(), other(1), Some(1)),
        (other(2), itself(), Some(2)),
        (other(2), other(2), None),
        (itself(), itself(), None),
        (other(0), other(0), None),
        (everywhere(), itself(), None),
    ] {
        let mut world = ready(3, 1);
        world.has_a_vault_for_copies(0, vault(everywhere(), "names"));
        world.has_a_vault_for_copies(1, vault(one.clone(), "names"));
        world.has_a_vault_for_copies(2, vault(two.clone(), "names"));
        world.break_sessions(0);
        world.run(10 * SECOND);
        world.removes(0);
        let mut checks = (world.removals.asked.iter()).filter(|its| its.1 == "secret.copies_check");
        assert_eq!(checks.next().map(|its| its.0), asked, "{one} {two}");
        assert_eq!(
            world.removal().reminders.len(),
            usize::from(asked.is_some())
        );
    }
}

#[test]
fn another_session_with_the_vault_is_another_conversation() {
    let mut world = ready(2, 1);
    world.has_a_vault_for_copies(1, vault(everywhere(), "names"));
    world.break_sessions(0);
    world.run(10 * SECOND);
    world.asks_about(0);
    world.run(SECOND);
    let asked = world.removals.asked.len();
    assert_eq!(
        asked, 2,
        "where the secrets are, and to remember what it had"
    );
    world.break_session(1, 0);
    world.run(10 * SECOND);
    world.presses_remove();
    world.answers_android(SIGNED);
    world.run(5 * SECOND);
    assert!(world.is_removed());
    assert_eq!(world.removals.asked.len(), asked);
    assert_eq!(world.removal().reminders, []);
}

fn vault_doesnt_have_the_list_yet() -> World {
    let mut world = ready(2, 1);
    world.has_a_vault_for_copies(
        1,
        VaultSays {
            check: recorded("no_list"),
            ..vault(everywhere(), "names")
        },
    );
    world.break_sessions(0);
    world.run(10 * SECOND);
    world
}

#[test]
fn a_removal_retries_a_vault_that_doesnt_have_the_list_yet() {
    let mut world = vault_doesnt_have_the_list_yet();
    world.asks_about(0);
    assert_eq!(world.copies_checks(), 1);
    world.run(5 * SECOND);
    assert_eq!(world.copies_checks(), 2);
    world.removals.vaults.get_mut(&1).unwrap().check = recorded("taken");
    world.run(5 * SECOND);
    assert_eq!(world.copies_checks(), 3);

    world.presses_remove();
    world.answers_android(SIGNED);
    world.run(5 * SECOND);
    assert!(world.is_removed());
    assert!(world.removal_page().open_checklist);
    assert_eq!(world.removal().reminders.len(), 1);
    assert_eq!(world.copies_checks(), 3);
}

#[test]
fn a_removal_retries_a_vault_that_doesnt_know_the_phone_yet() {
    let mut world = vault_doesnt_have_the_list_yet();
    world.removals.vaults.get_mut(&1).unwrap().check =
        json!({"error": {"class": "permanent", "code": "phone_not_registered"}});
    world.asks_about(0);
    assert_eq!(world.copies_checks(), 1);
    world.removals.vaults.get_mut(&1).unwrap().check = recorded("taken");
    world.run(5 * SECOND);
    assert_eq!(world.copies_checks(), 2);

    world.presses_remove();
    world.answers_android(SIGNED);
    world.run(5 * SECOND);
    assert!(world.is_removed());
    assert!(world.removal_page().open_checklist);
    assert_eq!(world.removal().reminders.len(), 1);
}

#[test]
fn a_removal_does_not_wait_for_another_check_when_the_person_confirms() {
    let mut world = vault_doesnt_have_the_list_yet();
    world.asks_about(0);
    assert_eq!(world.copies_checks(), 1);
    world.presses_remove();
    world.run(5 * SECOND);
    assert_eq!(world.copies_checks(), 1);
    world.answers_android(SIGNED);
    world.run(5 * SECOND);
    assert!(world.is_removed());
    assert!(world.removal().reminders.is_empty());
    assert_eq!(world.copies_checks(), 1);
}

#[test]
fn a_list_that_the_storage_doesnt_take_is_written_when_the_person_is_back() {
    let mut world = ready(2, 1);
    world.has_a_vault_for_copies(1, vault(everywhere(), "names"));
    world.break_sessions(0);
    world.run(10 * SECOND);
    world.asks_about(0);
    world.presses_remove();
    world.answers_android(SIGNED);
    world.core().storage_fails(Some(phone_core::Error::Full));
    world.run(5 * SECOND);
    assert_eq!(world.removal().reminders, []);
    assert!(world.is_removed());
    world.core().storage_fails(None);
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.removal().reminders.len(), 1);
}

// Everything at once

/// One thing that the person does about a removal, or that happens to one.
fn something_about_removals(world: &mut World) {
    if world.is_stopped() {
        return anything(world);
    }
    let facts = world.removal().clone();
    if !world.screens.prompts.is_empty() && !world.random.once_in(3) {
        let answers = [SIGNED, SIGNED, SIGNED, Answer::Cancelled, Answer::Failed];
        let answer = world.random.one_of(&answers);
        return world.answers_android(answer);
    }
    if let Some(page) = &facts.page
        && !world.random.once_in(4)
    {
        let shown = page.actions;
        let others = page.rendered.others.first().map(|its| its.handle);
        let what = match world.random.below(8) {
            0 => OnRemoval::Dismiss(shown.sheet),
            1 | 2 => OnRemoval::TryAgain(shown),
            3 => OnRemoval::Done(shown),
            4 => OnRemoval::OpenTheList(shown),
            5 => others.map_or(OnRemoval::Remove(shown), |handle| {
                OnRemoval::OtherConnection(shown, handle)
            }),
            _ => OnRemoval::Remove(shown),
        };
        world.command(Kind::Removing(what));
        return;
    }
    match world.random.below(16) {
        0..5 => {
            let offers = &facts.offers;
            if !offers.is_empty() && facts.page.is_none() {
                let offer = &offers[world.random.below(offers.len())];
                let open = offer.open;
                world.command(Kind::Removing(OnRemoval::Open(open)));
            }
        }
        5 => {
            let at = world.random.below(world.computers.len());
            let text = world.random.below(1_000).to_string();
            world.words_for(at, &text);
        }
        6 => {
            let mut verdicts = vec![
                Verdict::CountsUnheard,
                Verdict::GetsLost,
                Verdict::IsWithdrawn,
            ];
            verdicts.push(Verdict::Refuses(Refusal::Changed));
            let verdict = world.random.one_of(&verdicts);
            world.removals.verdicts.push_back(verdict);
        }
        7 => {
            let challenges = [Challenge::NoAnswer, Challenge::Refused(Refusal::TooMany)];
            let challenge = world.random.one_of(&challenges);
            world.removals.challenges.push_back(challenge);
        }
        8 => {
            let offers = [DeviceRecordOffer::Withdrawn, DeviceRecordOffer::Unavailable];
            world.removals.offer = match world.random.once_in(4) {
                true => world.random.one_of(&offers),
                false => DeviceRecordOffer::Advertised,
            };
            world.command(Kind::Removing(OnRemoval::SeesTheLine));
        }
        9 => {
            // The person still has it after all, and brings it back into the account and onto the phone.
            world.removals.lost.clear();
            let times = world.removals.removed.len() as u32 + 2;
            let all = world.computers.len();
            world.account_changes(|its| {
                for at in 0..all {
                    its.listed.entry(at).or_insert(times);
                }
            });
            world.removals.removed.clear();
            world.join(member_of(0..all));
        }
        10 => {
            let at = world.random.below(world.computers.len());
            let step = world
                .random
                .one_of(&[OnLeaving::Ask, OnLeaving::Yes, OnLeaving::Keep]);
            if step == OnLeaving::Yes {
                world
                    .removals
                    .signed_for
                    .insert(at, world.pairing_number(at));
            }
            world.command_at(at, Kind::Unpair(step));
        }
        11 => {
            let step = world.random.one_of(&[OnLeaving::Ask, OnLeaving::Keep]);
            world.command(Kind::Leave(step));
        }
        12 => {
            let mut numbers: Vec<u64> = facts.reminders.iter().map(|its| its.open).collect();
            if let Some(list) = &facts.list {
                numbers.extend(&list.rows);
                numbers.extend(list.delete.into_iter().chain(list.close));
            }
            if !numbers.is_empty() {
                let number = world.random.one_of(&numbers);
                world.command(Kind::Removing(OnRemoval::List(number)));
            }
        }
        13 => {
            let steps = world.random.below(8);
            world.half_settle(steps);
            world.dies();
        }
        14 => world.account_changes(|its| {
            let number = its.apps.len() + its.removed.len() + 7;
            its.apps.push(row(
                &format!("{number:064x}"),
                "an app",
                &format!("app-{number}-{}", its.signed),
                false,
            ));
        }),
        _ => world.go_front(),
    }
}

#[test]
fn whatever_happens_only_what_was_read_goes_and_no_list_stands_without_its_removal() {
    let seen = Mutex::new(BTreeSet::<&'static str>::new());
    cases("whatever_happens_only_what_was_read_goes", 60, |case| {
        let mut world = if case.is_multiple_of(3) {
            without_key(3, case)
        } else {
            ready(3, case)
        };
        for at in 0..3 {
            world.has_a_vault_for_copies(at, vault(everywhere(), "names"));
        }
        world.removals.is_whole = !case.is_multiple_of(4);
        world.break_sessions(0);
        world.run(10 * SECOND);
        // Every computer that was ever removed. A list of one that has come back is still right.
        let mut ever = BTreeSet::new();
        let mut before = world.pairings();
        for _ in 0..120 {
            let was_signed = world.removals.signed;
            match world.random.once_in(4) {
                true => {
                    anything(&mut world);
                    // It can take a computer off the phone by itself.
                    before = world.pairings();
                }
                false => something_about_removals(&mut world),
            }
            let span = match world.random.once_in(3) {
                true => 0,
                false => world.random.between(0, 5 * SECOND),
            };
            world.run(span);
            ever.extend(world.removals.removed.iter().cloned());
            let mut seen = seen.lock().expect("nobody panics with it");
            if world.removals.signed > was_signed {
                seen.insert("a signature");
            }
            if world.has_left_its_account() {
                // The account has let the phone go, and everything of it is gone.
                break;
            }
            // While the app is starting, nobody has read them.
            let now = match world.net.library() {
                Some(_) => world.pairings(),
                None => before.clone(),
            };
            for (at, was) in before.iter().enumerate() {
                if was.is_some() && now[at].is_none() {
                    // By a signature or by a yes on the phone's own sheet, and in both cases for exactly this one.
                    let agreed = world.removals.signed_for.get(&at);
                    assert_eq!(agreed, Some(was), "nobody has agreed to lose this pairing");
                    seen.insert("a pairing");
                }
            }
            before = now;
            if !world.removal().reminders.is_empty() {
                seen.insert("a list");
            }
            if let Some(page) = &world.removal().page {
                assert!(
                    !matches!(world.is_leaving_what(), Some(Leaves::Computer(_))),
                    "two sheets"
                );
                if page.primary == EffectiveAction::TryAgain {
                    seen.insert("a second try");
                }
            }
        }
        world.end_core();
        if let Some(lists) = lists_of(&world) {
            for at in 0..3 {
                let key = key_of(at);
                assert!(
                    !lists.contains(&key) || ever.contains(&key),
                    "{at} was never removed"
                );
            }
        }
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    if std::env::var_os("PHONE_CORE_CASE").is_none() {
        assert_eq!(
            Vec::from_iter(seen),
            ["a list", "a pairing", "a second try", "a signature"]
        );
    }
}

impl World {
    /// Android ends the app. The person opens it again, and what the storage has is what is so.
    fn dies(&mut self) {
        self.end_core();
        let mut members = None;
        with_store(self.folder.path(), |store| members = store.members().ok());
        self.membership = members.expect("they can be read").0;
        self.prepared = self.membership.clone();
        self.go_front_unopened();
        self.open();
    }

    fn has_left_its_account(&self) -> bool {
        let library = self.net.library();
        let is_in = library.map(|its| its.members().expect("they can be read").0.signed_in);
        self.started_over > 0 || is_in == Some(false)
    }

    fn pairings(&self) -> Vec<Option<i64>> {
        (0..self.computers.len())
            .map(|at| self.pairing_number(at))
            .collect()
    }
}

#[test]
fn orders_about_a_removal_never_leave_without_the_account() {
    let mut world = ready(1, 1);
    world.removes(0);
    let text = format!("{:?}{:?}", world.removals.orders, world.removal());
    for secret in [key_of(0), "computer 0".to_owned(), "an-account".to_owned()] {
        assert!(!text.contains(&secret), "{secret}");
    }
    let checks = world.tally.account_checks;
    assert!(checks > 0, "the list is looked at after a removal");
}
