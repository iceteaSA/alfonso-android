//! Removing a computer, and signing out: what the person reads before, and what is left afterwards.

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};

use phone_core::phone_devices::PromptFor;
use phone_core::phone_join::{Action, Page, Stopping};
use phone_core::{
    AccountEnd, AccountTrouble, Answer, Beginning, Closed, Command, End, Error, Field, Kind,
    Leaves, Leaving, LeavingFacts, LeavingStep, LostAnswer, LostDraft, LostPost, Membership, Older,
    OnAccount, OnJoining, OnLeaving, OnQuestion, OpenPage, Order, PageInput, Post, Prompt,
    ProxyTrouble, Refused, Report, Signal, SignedOut, Stage, WhySignedOut, WouldBeLost,
    phone_question,
};
use phone_devices::{Private, SignerError};

use crate::changing::Manner;
use crate::support::{MINUTE, SECOND, cases};
use crate::truth::key_of;
use crate::world::World;

mod numbered;

/// Words that the person has written, so that they can be looked for in the files.
const DRAFT: &str = "Something for later, and much more than eighty characters of it, because a page only needs to say how it began";
const POST: &str = "A post that waits";
const HALF: &str = "Half an answer";

impl World {
    fn leaving(&self) -> Option<&LeavingFacts> {
        self.screens.app.as_ref()?.leaving.as_ref()
    }

    fn step(&self) -> Option<LeavingStep> {
        self.leaving().map(|facts| facts.step.clone())
    }

    fn leaves(&mut self, step: OnLeaving) {
        self.command(Kind::Leave(step));
        self.settle();
    }

    pub(crate) fn review(&self) -> u64 {
        match self.step() {
            Some(LeavingStep::Reviewed { review, .. }) => review,
            step => panic!("expected a reviewed removal, got {step:?}"),
        }
    }

    pub(crate) fn remove_phone(&mut self) -> Option<End> {
        self.leaving_input(Kind::RemovePhone(self.review()))
    }

    fn leaving_input(&mut self, kind: Kind) -> Option<End> {
        let id = self.command(kind);
        self.settle();
        self.screens.ends.get(&id).cloned()
    }

    fn sign_out_anyway(&mut self) {
        self.leaves(OnLeaving::Anyway(self.anyway()));
    }

    fn anyway(&self) -> u64 {
        self.leaving()
            .and_then(|facts| facts.anyway)
            .expect("the sheet offers local sign-out")
    }

    fn prepared_reviews(&self) -> Vec<u64> {
        self.entrance
            .orders
            .iter()
            .filter_map(|order| match order {
                Order::PrepareLeave(review) => Some(*review),
                _ => None,
            })
            .collect()
    }

    fn confirmed_reviews(&self) -> Vec<u64> {
        self.entrance
            .orders
            .iter()
            .filter_map(|order| match order {
                Order::ConfirmLeave(review) => Some(*review),
                _ => None,
            })
            .collect()
    }

    fn unpairs(&mut self, at: usize, step: OnLeaving) -> Option<End> {
        let id = self.command_at(at, Kind::Unpair(step));
        self.settle();
        self.screens.ends.get(&id).cloned()
    }

    fn signed_out(&self) -> Option<SignedOut> {
        self.screens.app.as_ref()?.signed_out
    }

    fn drafts(&mut self, at: usize, field: Field, text: &str) -> Option<End> {
        let text = text.to_owned();
        let id = self.command_at(
            at,
            Kind::Draft {
                field,
                text,
                edition: 0,
                cursor: None,
                answers: None,
                urgent: false,
            },
        );
        self.settle();
        self.screens.ends.get(&id).cloned()
    }

    fn posts(&mut self, at: usize, text: &str) -> Option<End> {
        let post = Post {
            edition: 0,
            room: "rm_1".into(),
            text: text.to_owned(),
            urgent: false,
            answers: None,
        };
        let id = self.command_at(at, Kind::Post(post));
        self.settle();
        self.screens.ends.get(&id).cloned()
    }

    /// The words in the store that nobody has sent, between two cores.
    fn written_words(&self) -> Vec<phone_store::WrittenWords> {
        let opening = phone_store::Opening {
            folder: self.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        };
        let sent = phone_store::open(opening).expect("the files are good").sent;
        sent.written_words().expect("they can be read")
    }

    /// No byte of these is in any file of the phone.
    fn nothing_is_left_of(&self, texts: &[&str]) {
        for file in fs::read_dir(self.folder.path()).expect("the folder is there") {
            let path = file.expect("it can be read").path();
            let bytes = fs::read(&path).unwrap_or_default();
            for text in texts {
                let is_there = bytes
                    .windows(text.len())
                    .any(|part| part == text.as_bytes());
                assert!(!is_there, "{text} is in {}", path.display());
            }
        }
    }
}

/// Two computers. For the first one there are words of each kind that nobody has sent.
fn with_words() -> (World, String) {
    let mut world = World::new(2, 1);
    let (mut fonso, mut question) = (String::new(), String::new());
    world.change_truth(|truth| {
        truth.paints = true;
        fonso = truth.hire(0);
        truth.hire(1);
        truth.rooms.insert((0, "rm_1".into()), 1);
        question = truth.ask(&fonso);
    });
    world.open();
    world.run(MINUTE);
    world.check_pages();
    let field = Field::Fonso(fonso.as_str().into());
    assert_eq!(world.drafts(0, field, DRAFT), Some(End::Done));
    world.open_page(OpenPage::Question {
        question: question.as_str().into(),
        sender: None,
    });
    world.run(SECOND);
    let (page, _) = world.screens.question.clone().expect("the page is there");
    let typed = OnQuestion::Typed {
        field: phone_question::Field::Words,
        number: 1,
        text: HALF.to_owned(),
    };
    world.command(Kind::OnPage(page, PageInput::Question(typed)));
    world.run(5 * SECOND);
    world.show(phone_core::View::Home);
    // The computer is gone before the post could go there.
    world.vanish(0, 0);
    world.run(SECOND);
    assert_eq!(world.posts(0, POST), Some(End::Done));
    world.run(SECOND);
    (world, question)
}

fn what_is_open(fonso: &str, question: &str) -> WouldBeLost {
    let computer = || key_of(0).into();
    WouldBeLost {
        posts: vec![LostPost {
            computer: computer(),
            room: "rm_1".into(),
            words: Beginning(POST.to_owned()),
            may_have_arrived: false,
        }],
        messages: Vec::new(),
        changes: Vec::new(),
        approvals: 0,
        answers: vec![LostAnswer {
            computer: computer(),
            question: question.into(),
        }],
        drafts: vec![LostDraft {
            computer: computer(),
            field: Field::Fonso(fonso.into()),
            words: Beginning(DRAFT.chars().take(80).collect()),
            files: 0,
        }],
        recordings: 0,
        notes: Vec::new(),
    }
}

fn first_fonso(world: &World) -> String {
    let mut fonsos = world.truth.fonsos.iter();
    let first = fonsos.find(|(_, fonso)| fonso.at == 0);
    first.expect("there is one").0.clone()
}

// Signing out

fn waiting_on_approval() -> World {
    let mut world = World::with_an_empty_phone(1);
    world.entrance.needs_approval = true;
    world.joins_until_it_waits();
    assert_waiting(&world, Stopping::No);
    world
}

fn assert_waiting(world: &World, wanted: Stopping) {
    assert!(
        matches!(world.joining(), Some(Page::WaitingForApproval { stopping, .. }) if *stopping == wanted)
    );
}

fn waiting_after_approval() -> World {
    let mut world = waiting_on_approval();
    let library = world.net.library().expect("there is a driver");
    library.device_keys_or_new().unwrap();
    world.approves();
    world.entrance.approval_unusable = true;
    world.does(OnJoining::StopWaiting);
    world.run(SECOND);
    assert_waiting(&world, Stopping::AlreadyIn);
    assert!(!world.membership.signed_in);
    assert!(world.confirmed_reviews().is_empty());
    world
}

#[test]
fn waiting_for_approval_cannot_sign_out() {
    let mut world = waiting_on_approval();
    for tap in [OnLeaving::Ask, OnLeaving::Yes, OnLeaving::Anyway(1)] {
        world.leaves(tap);
        assert_eq!(world.step(), None);
    }
    world.run(SECOND);
    assert_waiting(&world, Stopping::No);
    assert!(world.confirmed_reviews().is_empty());
    assert_eq!(world.started_over, 0);
}

#[test]
fn waiting_after_approval_can_sign_out_or_keep_the_request() {
    let mut world = waiting_after_approval();
    world.leaves(OnLeaving::Ask);
    let first = world.review();
    world.leaves(OnLeaving::Keep);
    assert_eq!(world.step(), None);
    assert_waiting(&world, Stopping::AlreadyIn);
    assert!(world.confirmed_reviews().is_empty());
    assert!(world.has_ordered(&Order::ForgetLeave(first)));

    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    assert_eq!(world.confirmed_reviews().len(), 1);
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert_eq!(world.stage(), Stage::SignedOut);
    assert!(matches!(world.joining(), Some(Page::SignIn { .. })));
    assert_eq!(world.leaving(), None);
}

#[test]
fn waiting_after_approval_can_sign_out_anyway_with_new_keys() {
    let mut world = waiting_after_approval();
    let id = |world: &World| world.net.library().unwrap().own_device_id().unwrap();
    let old = id(&world).expect("the request has a device key");
    world.entrance.leaves = Leaving::NotConfirmed;
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    assert_eq!(id(&world).as_deref(), Some(old.as_str()));
    world.sign_out_anyway();
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert!(matches!(world.joining(), Some(Page::SignIn { .. })));
    assert_eq!(world.signed_out().unwrap().why, WhySignedOut::StillListed);
    assert_eq!(id(&world), None);
    world.entrance.needs_approval = false;
    world.joins();
    assert_ne!(id(&world).expect("the next sign-in has a device key"), old);
}

#[test]
fn waiting_after_approval_can_sign_out_even_if_joined_in_between() {
    let mut world = waiting_after_approval();
    world.leaves(OnLeaving::Ask);
    world.entrance.approval_unusable = false;
    world.delay = SECOND;
    world.go_back();
    world.settle();
    world.go_front();
    world.settle();
    assert!(
        world
            .entrance
            .orders
            .iter()
            .any(|order| matches!(order, Order::Joining(Action::AskAgain { .. })))
    );
    assert_waiting(&world, Stopping::AlreadyIn);

    world.remove_phone();
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    world.run(SECOND);
    assert_eq!(world.joining(), Some(&Page::NoComputer { after_all: true }));
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert!(matches!(world.joining(), Some(Page::SignIn { .. })));
}

#[test]
fn waiting_after_approval_can_find_its_way_out_after_the_app_ends() {
    for removed in [true, false] {
        let mut world = waiting_after_approval();
        world.entrance.leaves = if removed {
            Leaving::Gone
        } else {
            Leaving::NotConfirmed
        };
        world.leaves(OnLeaving::Ask);
        world.remove_phone();
        assert_eq!(world.step(), Some(LeavingStep::UnderWay));
        assert_eq!(world.confirmed_reviews().len(), 1);
        world.end_core();

        // The first poll can't tell whether the removal took effect. Cancellation asks again once the service is back.
        world.entrance.is_away = true;
        world.entrance.orders.clear();
        world.open();
        world.run(SECOND);
        assert_waiting(&world, Stopping::Failed);
        world.entrance.is_away = false;
        world.does(OnJoining::StopWaiting);
        world.run(SECOND);
        assert!(world.confirmed_reviews().is_empty());
        if removed {
            assert!(matches!(world.joining(), Some(Page::SignIn { .. })));
        } else {
            assert_waiting(&world, Stopping::AlreadyIn);
            world.leaves(OnLeaving::Ask);
            assert!(matches!(world.step(), Some(LeavingStep::Reviewed { .. })));
        }
    }
}

#[test]
fn the_page_names_everything_that_would_be_lost_and_keep_it_changes_nothing() {
    let (mut world, question) = with_words();
    let fonso = first_fonso(&world);
    world.leaves(OnLeaving::Ask);
    let facts = LeavingFacts {
        what: Leaves::Phone,
        lost: what_is_open(&fonso, &question),
        step: LeavingStep::Reviewed {
            review: 1,
            warned: false,
        },
        anyway: None,
    };
    assert_eq!(world.leaving(), Some(&facts));
    let text = format!("{facts:?}");
    for word in [DRAFT, POST, HALF] {
        assert!(!text.contains(&word[..10]), "{text}");
    }
    world.leaves(OnLeaving::Keep);
    assert_eq!(world.leaving(), None);
    // While the page isn't there, a yes does nothing: the person can't have read what would be lost.
    world.leaves(OnLeaving::Yes);
    world.leaves(OnLeaving::Anyway(1));
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(world.started_over, 0);
    world.check_pages();
}

#[test]
fn after_signing_out_nothing_of_the_old_account_is_anywhere() {
    let (mut world, question) = with_words();
    let fonso = first_fonso(&world);
    let pictures = world.cache.path().join("pictures");
    assert!(fs::read_dir(&pictures).is_ok_and(|mut files| files.next().is_some()));
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert!(!pictures.exists());
    assert_eq!(world.stage(), Stage::SignedOut);
    assert!(matches!(world.joining(), Some(Page::SignIn { .. })));
    let told = SignedOut {
        why: WhySignedOut::ByThePerson,
        posts: 1,
        changes: 0,
        answers: 1,
        drafts: 1,
        notes: 0,
        recordings: 0,
    };
    assert_eq!(world.signed_out(), Some(told));
    assert_eq!(world.leaving(), None);
    assert_eq!(world.screens.home.rows, []);
    assert!(world.screens.cleared > 0);
    world.run(MINUTE);
    world.end_core();
    world.nothing_is_left_of(&[DRAFT, POST, HALF, &fonso, &question, &key_of(0), &key_of(1)]);

    // The next account has nothing of the last one either. Only what was lost stands there until it's read.
    world.open();
    world.run(SECOND);
    assert_eq!(world.signed_out(), Some(told));
    world.command(Kind::ForgetLost);
    world.settle();
    assert_eq!(world.signed_out(), None);
    world.come_back(0);
    world.joins();
    world.pairs(1);
    world.run(MINUTE);
    world.leaves(OnLeaving::Ask);
    let lost = world.leaving().map(|facts| facts.lost.clone());
    assert_eq!(lost, Some(WouldBeLost::default()));
}

/// The keys of the proof go with the account, all of them, and only when the new store is there.
#[test]
fn signing_out_deletes_every_key_of_the_proof() {
    let mut world = World::with_an_empty_phone(2);
    world.joins();
    world.pairs(0);
    world.pairs(1);
    let keys = world.screens.proof_keys.clone();
    assert_eq!(keys.len(), 2);
    world.leaves(OnLeaving::Ask);
    world.storage_hangs = true;
    world.remove_phone();
    world.run(SECOND);
    assert_eq!(world.screens.proof_keys, keys);
    world.storage_hangs = false;
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert!(world.screens.proof_keys.is_empty());
}

#[test]
fn from_the_yes_on_nothing_new_goes_out() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::NotConfirmed;
    world.leaves(OnLeaving::Ask);
    world.delay = 5 * SECOND;
    world.remove_phone();
    world.forget_the_past();
    // The account's service takes ten seconds. Meanwhile the computer that the post is for is there again.
    world.delay = 100;
    world.come_back(0);
    let mut other = world.phone_network.clone();
    other.connections = [99].into();
    world.signal(Signal::Network(Some(other)));
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    let not_now = Some(End::Refused(Refused::NotNow));
    assert_eq!(world.posts(1, "one more"), not_now);
    let field = Field::Room("rm_1".into());
    assert_eq!(world.drafts(1, field, "one more"), not_now);
    world.run(9 * SECOND);
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    assert!(world.living_session(0).is_some());
    assert_eq!(world.tally.changes, 0);
    world.run(2 * SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    // "Keep it": everything goes on as if nothing had been, and the post arrives.
    world.leaves(OnLeaving::Keep);
    world.delay = 100;
    world.run(2 * MINUTE);
    let posted = (world.truth.asked.posts.iter()).any(|(_, _, _, text)| text == POST);
    assert!(posted);
}

#[test]
fn what_is_written_after_the_question_is_named_before_it_goes() {
    let (mut world, _) = with_words();
    world.vanish(1, 0);
    world.run(SECOND);
    world.leaves(OnLeaving::Ask);
    let posts = |world: &World| world.leaving().map(|facts| facts.lost.posts.len());
    assert_eq!(posts(&world), Some(1));
    assert_eq!(world.posts(1, "written since"), Some(End::Done));
    world.remove_phone();
    // They haven't read it yet.
    assert!(world.review() > 0);
    assert_eq!(posts(&world), Some(2));
    world.remove_phone();
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
}

/// On the page both posts look the same, and still the person has read of only one.
#[test]
fn the_same_words_once_more_are_named_before_they_go() {
    let (mut world, _) = with_words();
    world.leaves(OnLeaving::Ask);
    assert_eq!(world.posts(0, POST), Some(End::Done));
    world.remove_phone();
    assert!(matches!(world.step(), Some(LeavingStep::Reviewed { .. })));
    let posts = world.leaving().map(|facts| facts.lost.posts.len());
    assert_eq!(posts, Some(2));
    world.remove_phone();
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
}

#[test]
fn without_a_word_from_the_account_the_person_can_leave_all_the_same() {
    for (end, step) in [
        (Leaving::NotConfirmed, LeavingStep::NotConfirmed),
        (
            Leaving::Refused("last_device".into()),
            LeavingStep::Refused("last_device".into()),
        ),
    ] {
        let (mut world, _) = with_words();
        world.entrance.leaves = end;
        world.leaves(OnLeaving::Ask);
        // "Sign out anyway" is offered only after the account hasn't confirmed it, so here it does nothing.
        world.leaves(OnLeaving::Anyway(world.review()));
        assert!(matches!(world.step(), Some(LeavingStep::Reviewed { .. })));
        world.remove_phone();
        world.run(SECOND);
        assert_eq!(world.step(), Some(step));
        assert_eq!(world.started_over, 0);
        // Another try can go well.
        world.leaves(OnLeaving::Yes);
        world.remove_phone();
        world.run(SECOND);
        assert_eq!(world.started_over, 0);
        world.sign_out_anyway();
        world.run(SECOND);
        assert_eq!(world.started_over, 1);
        let told = SignedOut {
            why: WhySignedOut::StillListed,
            posts: 1,
            changes: 0,
            answers: 1,
            drafts: 1,
            notes: 0,
            recordings: 0,
        };
        assert_eq!(world.signed_out(), Some(told));
        // It stands there until the person has read it.
        world.end_core();
        world.nothing_is_left_of(&[DRAFT, POST, HALF]);
        world.open();
        world.settle();
        assert_eq!(world.signed_out(), Some(told));
        world.command(Kind::ForgetLost);
        world.settle();
        assert_eq!(world.signed_out(), None);
        world.end_core();
        world.open();
        world.settle();
        assert_eq!(world.signed_out(), None);
    }
}

#[test]
fn an_account_that_ends_asks_nobody_and_says_afterwards_what_was_open() {
    for (end, why) in [
        (AccountEnd::DeviceRemoved, WhySignedOut::DeviceRemoved),
        (AccountEnd::AccountDeleted, WhySignedOut::AccountDeleted),
    ] {
        // In the middle of signing out, too.
        for is_leaving in [false, true] {
            let (mut world, _) = with_words();
            if is_leaving {
                world.leaves(OnLeaving::Ask);
                world.remove_phone();
            }
            world.report(Report::AccountEnded(end));
            world.run(SECOND);
            assert_eq!(world.started_over, 1);
            // In the first case that's what they have just said yes to.
            let why = match is_leaving && end == AccountEnd::DeviceRemoved {
                true => WhySignedOut::ByThePerson,
                false => why,
            };
            let told = world.signed_out().expect("the person has to know");
            assert_eq!((told.why, told.posts, told.answers), (why, 1, 1));
            world.end_core();
            world.nothing_is_left_of(&[DRAFT, POST, HALF]);
        }
    }
}

/// The account is asked then, and only its word throws away what the person has written.
#[test]
fn a_computer_that_refuses_the_phone_takes_nothing_away() {
    let (mut world, question) = with_words();
    let open = what_is_open(&first_fonso(&world), &question);
    let (_, _, link) = world.last_numbers();
    world.report(Report::LinkRefused(link));
    world.run(2 * MINUTE);
    assert_eq!(world.started_over, 0);
    world.leaves(OnLeaving::Ask);
    let lost = world.leaving().map(|facts| facts.lost.clone());
    assert_eq!(lost, Some(open));
    world.leaves(OnLeaving::Keep);

    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    let told = world.signed_out().expect("the person has to know");
    assert_eq!(told.why, WhySignedOut::DeviceRemoved);
    assert_eq!((told.posts, told.answers, told.drafts), (1, 1, 1));
}

/// The answer got lost, and the phone was taken off all the same. The connection to the account finds that out later.
#[test]
fn a_removal_without_an_answer_ends_as_signing_out_when_the_account_says_so() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::NotConfirmed;
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    let told = world.signed_out().map(|told| told.why);
    assert_eq!(told, Some(WhySignedOut::ByThePerson));
}

/// A post that has gone out may have arrived. The page before says so, and afterwards nobody calls it lost.
#[test]
fn a_post_without_an_answer_isnt_called_lost() {
    let (mut world, _) = with_words();
    world.manners.insert(1, Manner::LosesTheAnswer);
    assert_eq!(world.posts(1, "is on its way"), Some(End::Done));
    world.run(SECOND);
    world.leaves(OnLeaving::Ask);
    let facts = world.leaving().expect("it asks");
    let posts = facts.lost.posts.iter();
    let posts: Vec<_> = posts
        .map(|post| (&*post.words.0, post.may_have_arrived))
        .collect();
    assert_eq!(posts, [(POST, false), ("is on its way", true)]);
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    let told = world.signed_out().expect("the person has to know");
    assert_eq!((told.posts, told.changes), (1, 1));
}

impl World {
    /// The person has said yes, and the account wants to have it signed.
    fn leaves_with_a_signature(&mut self) -> u64 {
        self.leaves(OnLeaving::Ask);
        let review = self.review();
        self.remove_phone();
        self.report(Report::LeavingToSign(
            review,
            Private(b"to be signed".to_vec()),
        ));
        self.settle();
        review
    }

    fn has_ordered(&self, order: &Order) -> bool {
        self.entrance.orders.contains(order)
    }

    fn signs(&mut self, answer: Answer) {
        let (number, ..) = self.screens.prompts.remove(0);
        self.command(Kind::Answer(number, answer));
        self.settle();
    }
}

fn signed(review: u64, end: Result<Vec<u8>, SignerError>) -> Order {
    Order::SignLeaving(review, Private(end))
}

/// The account lets a phone with an approval key go only with a signature of that key.
#[test]
fn the_person_signs_with_the_approval_key_that_the_phone_leaves() {
    for (answer, end) in [
        (Answer::Signed(vec![1, 2, 3]), Ok(vec![1, 2, 3])),
        (Answer::Cancelled, Err(SignerError::Cancelled)),
        (Answer::Gone, Err(SignerError::KeyLost)),
        (Answer::Failed, Err(SignerError::Failed)),
    ] {
        let (mut world, _) = with_words();
        let review = world.leaves_with_a_signature();
        let (_, key, what, message) = world.screens.prompts[0].clone();
        assert!(key.starts_with("approval-"));
        assert_eq!(what, Prompt::Account(PromptFor::Leave));
        assert_eq!(message, b"to be signed");
        world.signs(answer);
        assert!(world.has_ordered(&signed(review, end.clone())), "{end:?}");
    }
}

#[test]
fn a_person_who_closes_the_prompt_gets_a_new_review_unless_an_earlier_attempt_is_uncertain() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::Cancelled;
    let review = world.leaves_with_a_signature();
    world.signs(Answer::Cancelled);
    world.run(SECOND);
    let next = world.review();
    assert!(next > review);
    // Nothing has failed, so there's no way around the account's word either.
    world.leaves(OnLeaving::Anyway(next));
    world.run(SECOND);
    assert_eq!((world.review(), world.started_over), (next, 0));
    // The same after a try that had failed.
    world.entrance.leaves = Leaving::NotConfirmed;
    world.remove_phone();
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    world.entrance.leaves = Leaving::Cancelled;
    world.leaves(OnLeaving::Yes);
    world.remove_phone();
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    world.leaves(OnLeaving::Keep);
    world.run(SECOND);
    world.check_pages();
}

/// The question has run out. A prompt that stays open would sign for nothing.
#[test]
fn the_prompt_closes_when_the_leaving_has_its_end() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::Refused("too_late".to_owned());
    world.leaves_with_a_signature();
    assert_eq!(world.screens.prompts.len(), 1);
    // Android's page takes the app out of the front, and it isn't gone for that.
    world.go_back();
    world.settle();
    assert_eq!(world.screens.prompts.len(), 1);
    world.run(SECOND);
    assert_eq!(world.screens.prompts, []);
    assert_eq!(
        world.step(),
        Some(LeavingStep::Refused("too_late".to_owned()))
    );
}

#[test]
fn a_different_review_cannot_displace_the_pending_leaving_prompt() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::Cancelled;
    let review = world.leaves_with_a_signature();
    let original = world.screens.prompts.clone();
    assert_eq!(original.len(), 1);
    world.report(Report::LeavingToSign(
        review + 1,
        Private(b"from another review".to_vec()),
    ));
    world.report(Report::Left(review + 1, Leaving::Gone));
    world.settle();
    assert!(world.has_ordered(&signed(review + 1, Err(SignerError::Failed))));
    assert_eq!(world.screens.prompts, original);
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    world.signs(Answer::Cancelled);
    assert!(world.has_ordered(&signed(review, Err(SignerError::Cancelled))));
    world.run(SECOND);
    assert!(world.review() > review);
}

/// An answer is owed in any case. Otherwise the driver would wait for it.
#[test]
fn a_question_for_a_signature_that_nobody_expects_is_answered() {
    let (mut world, _) = with_words();
    let review = 17;
    world.report(Report::LeavingToSign(
        review,
        Private(b"to be signed".to_vec()),
    ));
    world.settle();
    assert_eq!(world.screens.prompts, []);
    assert!(world.has_ordered(&signed(review, Err(SignerError::Failed))));
}

/// While the approval key is being registered, nobody can say which key has to sign.
#[test]
fn a_registration_prompt_can_be_closed_without_abandoning_the_phone_sheet() {
    let (mut world, _) = with_words();
    world.command(Kind::Account(OnAccount::SetUp));
    world.settle();
    assert_eq!(
        world.screens.prompts[0].2,
        Prompt::Account(PromptFor::SetUp)
    );
    world.leaves(OnLeaving::Ask);
    assert_eq!(world.step(), Some(LeavingStep::Checking));
    assert_eq!(world.screens.prompts.len(), 1);
    assert!(!world.has_ordered(&Order::PrepareLeave(1)));
    world.leaves(OnLeaving::Keep);
    assert_eq!(world.step(), None);
    assert_eq!(world.screens.prompts.len(), 1);
    world.leaves(OnLeaving::Ask);
    assert_eq!(world.step(), Some(LeavingStep::Checking));
    world.signs(Answer::Cancelled);
    assert!(
        world.registering.is_none(),
        "the registration prompt was cancelled"
    );
    let review = world.review();
    // None begins now either.
    world.command(Kind::Account(OnAccount::SetUp));
    world.settle();
    assert_eq!(world.screens.prompts, []);
    assert_eq!(world.remove_phone(), Some(End::Done));
    assert_eq!(world.confirmed_reviews(), [review]);
}

#[test]
fn a_registration_that_is_signed_has_its_end_before_the_phone_leaves() {
    let (mut world, _) = with_words();
    world.holds_registrations = true;
    world.command(Kind::Account(OnAccount::SetUp));
    world.settle();
    world.signs(Answer::Signed(vec![1, 2, 3]));
    world.leaves(OnLeaving::Ask);
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::Checking));
    assert!(!world.has_ordered(&Order::PrepareLeave(1)));
    // The account has taken it. The storage has the key before the driver looks which one has to sign.
    world.storage_hangs = true;
    world.finishes_the_registration();
    world.settle();
    assert!(!world.has_ordered(&Order::PrepareLeave(1)));
    world.storage_hangs = false;
    world.settle();
    assert!(world.has_ordered(&Order::PrepareLeave(world.review())));
    let library = world.net.library().expect("there is a driver");
    assert!(library.approval_key().expect("it can be read").is_some());
}

#[test]
fn returning_while_the_registration_write_waits_does_not_prepare_with_the_old_key() {
    let (mut world, _) = with_words();
    world.holds_registrations = true;
    world.command(Kind::Account(OnAccount::SetUp));
    world.settle();
    world.signs(Answer::Signed(vec![1, 2, 3]));
    world.leaves(OnLeaving::Ask);
    world.go_back();
    world.settle();
    world.storage_hangs = true;
    world.finishes_the_registration();
    world.settle();

    world.go_front();
    world.settle();
    assert_eq!(world.step(), Some(LeavingStep::Checking));
    assert!(world.prepared_reviews().is_empty());
    world.storage_hangs = false;
    world.settle();
    assert_eq!(world.prepared_reviews(), [world.review()]);
    let library = world.net.library().expect("there is a driver");
    assert!(library.approval_key().expect("it can be read").is_some());
}

/// Whoever signs with another key can't be believed, so nothing goes. The same with an account that isn't active.
#[test]
fn a_service_that_cant_be_believed_empties_no_phone() {
    let (mut world, _) = with_words();
    let trouble = |world: &World| {
        world
            .screens
            .app
            .as_ref()
            .and_then(|app| app.account_trouble)
    };
    world.report(Report::AccountEnded(AccountEnd::OtherKey));
    world.run(MINUTE);
    assert_eq!(trouble(&world), Some(AccountTrouble::OtherKey));
    assert_eq!(world.started_over, 0);
    // The next list is signed with the right key.
    let list = phone_core::phone_join::Event::ListThere;
    world.report(Report::Joining(list));
    world.settle();
    assert_eq!(trouble(&world), None);
    for told in [
        Some(AccountTrouble::NotActive),
        None,
        Some(AccountTrouble::NoCommonVersion(Older::ThisApp)),
        Some(AccountTrouble::NoCommonVersion(Older::TheOther)),
        Some(AccountTrouble::Proxy(ProxyTrouble::Refuses)),
        None,
    ] {
        world.report(Report::AccountTrouble(told));
        world.run(MINUTE);
        assert_eq!(trouble(&world), told);
    }
    world.come_back(0);
    world.run(2 * MINUTE);
    world.check_pages();
}

/// At whatever point the app ends, the phone is signed out completely or not at all, and the next core knows which.
#[test]
fn the_app_can_end_at_every_step_of_signing_out() {
    cases("the_app_can_end_at_every_step_of_signing_out", 60, |case| {
        let (mut world, _) = with_words();
        world.random = crate::support::Random::new(case);
        world.leaves(OnLeaving::Ask);
        let yes = world.command(Kind::RemovePhone(world.review()));
        for _ in 0..case % 20 {
            world.half_settle(1);
            if world.screens.starts_over {
                break;
            }
            if case % 2 == 0 {
                world.run(20);
            }
        }
        if world.started_over == 0 {
            world.end_core();
            // What the store says, and nothing else, decides what the next core knows.
            let mut stored = Membership::default();
            crate::entrance::with_store(world.folder.path(), |store| {
                stored = store.members().expect("it can be read").0;
            });
            if stored == Membership::default() {
                world.membership = stored.clone();
                world.prepared = stored;
                world.screens.begin_anew();
            }
            world.open();
        }
        world.run(MINUTE);
        if world.membership.signed_in {
            // Nothing is lost, and nobody goes on with it by himself.
            assert_eq!(world.started_over, 0);
            assert_ne!(world.step(), Some(LeavingStep::UnderWay));
            assert_eq!(world.screens.home.rows.len(), 2);
            assert!(world.screens.ends.contains_key(&yes));
        } else {
            assert_eq!(world.stage(), Stage::SignedOut);
            assert_eq!(world.screens.home.rows, []);
            assert!(world.screens.cleared > 0, "Kotlin still has something");
            world.end_core();
            world.nothing_is_left_of(&[DRAFT, POST, HALF, &key_of(0)]);
        }
    });
}

#[test]
fn a_yes_that_is_given_to_the_next_core_asks_again() {
    let (mut world, question) = with_words();
    let fonso = first_fonso(&world);
    for kind in [
        Kind::Leave(OnLeaving::Yes),
        Kind::Leave(OnLeaving::Anyway(1)),
        Kind::RemovePhone(1),
    ] {
        let command = Command {
            again: true,
            ..world.screens.new_command(kind)
        };
        world.give(command);
        world.run(SECOND);
        assert!(matches!(world.step(), Some(LeavingStep::Reviewed { .. })));
        let lost = world.leaving().map(|facts| facts.lost.clone());
        assert_eq!(lost, Some(what_is_open(&fonso, &question)));
        world.leaves(OnLeaving::Keep);
    }
    assert_eq!(world.started_over, 0);
}

#[test]
fn the_leaving_screen_explains_a_failed_store_replacement_and_retries() {
    let (mut world, _) = with_words();
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    world.core().storage_fails(Some(Error::Full));
    world.run(SECOND);
    assert_eq!(
        world.stage(),
        Stage::CantOpen {
            why: Closed::Full,
            leaves: Some(WhySignedOut::ByThePerson),
        }
    );
    assert_eq!(world.started_over, 0);
    world.core().storage_fails(None);
    world.command(Kind::KeysAgain);
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert_eq!(world.stage(), Stage::SignedOut);
    let lost = world
        .signed_out()
        .expect("what was lost survives the retry");
    assert_eq!(lost.why, WhySignedOut::ByThePerson);
    assert_eq!((lost.posts, lost.answers, lost.drafts), (1, 1, 1));
}

/// Somebody still works with the store. The loop can't wait for ever, and the next core begins again with what is true then.
#[test]
fn a_driver_that_doesnt_end_stops_the_core_after_five_seconds() {
    let (mut world, _) = with_words();
    world.net.never_ends(true);
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    world.run(4 * SECOND);
    assert_eq!(world.started_over, 0);
    let ends = AssertUnwindSafe(|| world.run(2 * SECOND));
    let panic = catch_unwind(ends).expect_err("it goes on for ever");
    let why = panic.downcast_ref::<&str>().map(|why| (*why).to_owned());
    let why = why.or_else(|| panic.downcast_ref::<String>().cloned());
    assert!(why.is_some_and(|why| why.contains("the driver doesn't end")));
}

// Removing one computer

#[test]
fn removing_a_computer_names_what_waits_there_and_leaves_the_other_one_alone() {
    let (mut world, question) = with_words();
    let fonso = first_fonso(&world);
    world.come_back(1);
    let other = Field::Room("rm_2".into());
    world.drafts(1, other, "for the other computer");
    assert_eq!(
        world.unpairs(0, OnLeaving::Yes),
        Some(End::Done),
        "nobody has asked"
    );
    assert_eq!(world.membership.computers.len(), 2);
    assert_eq!(world.unpairs(0, OnLeaving::Ask), Some(End::Done));
    let facts = LeavingFacts {
        what: Leaves::Computer(key_of(0).into()),
        lost: what_is_open(&fonso, &question),
        step: LeavingStep::Asks,
        anyway: None,
    };
    assert_eq!(world.leaving(), Some(&facts));
    assert_eq!(
        world.unpairs(1, OnLeaving::Yes),
        Some(End::Done),
        "not this one"
    );
    assert_eq!(world.membership.computers.len(), 2);
    assert_eq!(world.unpairs(0, OnLeaving::Yes), Some(End::Done));
    assert_eq!(world.leaving(), None);
    world.run(MINUTE);
    assert_eq!(world.membership.computers.len(), 1);
    world.check_pages();
    // It's the same after a start.
    world.end_core();
    // Its words are gone from the store, and the other computer's are still there.
    let words = world.written_words();
    assert_eq!(words.len(), 1, "{words:?}");
    assert_eq!(words[0].computer, key_of(1).into());
    world.open();
    world.run(MINUTE);
    world.check_pages();
    assert_eq!(
        world.unpairs(0, OnLeaving::Ask),
        Some(End::Refused(Refused::NotPaired))
    );
}

#[test]
fn words_for_a_fonso_that_has_moved_are_neither_named_nor_lost() {
    let (mut world, question) = with_words();
    let fonso = first_fonso(&world);
    world.come_back(0);
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&fonso).expect("it's there");
        fonso.at = 1;
        fonso.epoch += 1;
    });
    world.run(MINUTE);
    world.unpairs(0, OnLeaving::Ask);
    let lost = world.leaving().map(|facts| facts.lost.clone());
    let lost = lost.expect("the page is there");
    assert_eq!((&lost.answers[..], &lost.drafts[..]), (&[][..], &[][..]));
    world.unpairs(0, OnLeaving::Yes);
    world.run(MINUTE);
    world.check_pages();
    world.end_core();
    let words = world.written_words();
    assert_eq!(
        words.len(),
        2,
        "the draft and the half answer to {question}"
    );
    assert!(words.iter().all(|its| its.computer == key_of(1).into()));
}

#[test]
fn a_removed_computer_can_be_paired_again_and_the_last_one_leaves_the_page_of_an_empty_phone() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    world.pairs(0);
    for _ in 0..2 {
        world.run(MINUTE);
        world.check_pages();
        let keys = world.screens.proof_keys.clone();
        world.unpairs(0, OnLeaving::Ask);
        assert_eq!(world.unpairs(0, OnLeaving::Yes), Some(End::Done));
        world.run(SECOND);
        assert_eq!(
            world.joining(),
            Some(&Page::NoComputer { after_all: false })
        );
        assert_eq!(world.stage(), Stage::NoComputer);
        assert!(
            world.account,
            "still signed in, and the next pairing needs the list"
        );
        assert!(!keys.is_empty());
        assert_eq!(
            world.screens.proof_keys, keys,
            "the departure may still need the old proof"
        );
        world.pairs(0);
        world.run(SECOND);
        assert!(
            world.screens.proof_keys.is_disjoint(&keys),
            "the new pairing retires the old proof"
        );
    }
}

#[test]
fn a_removal_that_cant_be_written_changes_nothing_and_says_so() {
    let mut world = World::new(1, 1);
    world.comes_to_rest();
    world.unpairs(0, OnLeaving::Ask);
    world.core().storage_fails(Some(Error::Full));
    let refused = Some(End::Refused(Refused::StorageFull));
    assert_eq!(world.unpairs(0, OnLeaving::Yes), refused);
    assert_eq!(world.step(), Some(LeavingStep::Asks));
    world.core().storage_fails(None);
    world.run(MINUTE);
    assert_eq!(world.membership.computers.len(), 1);
    assert_eq!(world.unpairs(0, OnLeaving::Yes), Some(End::Done));
    world.run(SECOND);
    assert_eq!(world.membership.computers, []);
}

/// The driver hears of a computer that is gone before anything else about it can be ordered.
#[test]
fn the_driver_is_told_of_a_removal_and_never_of_what_isnt_its_own() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    world.pairs(0);
    world.unpairs(0, OnLeaving::Ask);
    world.unpairs(0, OnLeaving::Yes);
    world.run(SECOND);
    // Without a computer nobody can offer others, so the driver stops listening for offers. That order may come after the one about the
    // removal, because it names no computer.
    let listens = |order: &&Order| {
        matches!(
            order,
            Order::Joining(phone_core::phone_join::Action::ListenForOffers(_))
        )
    };
    let mut orders = world.entrance.orders.iter().rev();
    let last = orders.find(|order| !listens(order));
    assert!(matches!(last, Some(Order::MembersChanged)), "{last:?}");
    let malformed = world.command(Kind::Unpair(OnLeaving::Ask));
    let anyway = world.command_at(0, Kind::Unpair(OnLeaving::Anyway(1)));
    world.settle();
    for id in [malformed, anyway] {
        let refused = End::Refused(Refused::Malformed);
        assert_eq!(world.screens.ends.get(&id), Some(&refused));
    }
}
