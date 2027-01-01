//! New devices of the account in the work loop: what the rules hear and when, Android's prompt, the approval key and the bell.
//!
//! No request can be made here, because only the client library makes one of a service's answer. The whole way of a yes is tested
//! with the real driver, in `whole_way` of `phone-net`.

use std::time::Duration;

use cortexkit_fed_client::approvals::ApprovalError;
use fed_core::rdv::approval_notices::DeviceApprovalResolved;
use fed_core::rdv::{DecimalString, SignedPayload};
use phone_core::phone_devices::{
    Action, Approvals, Arrival, Check, Devices, Event, Key, Member, Notice, Now, PromptFor,
    SetUpLine, TerminalReason,
};
use phone_core::{
    Answer, Kind, LeavingStep, Note, OnAccount, OnLeaving, OpenPage, Order, Prompt, Report,
    Reports, Told, View,
};

use crate::entrance::with_store;
use crate::screens::public_key;
use crate::support::{MINUTE, SECOND};
use crate::world::{World, at_rest};

fn notice() -> Notice {
    let ulid = |end: &str| format!("01ARZ3NDEKTSV4RRFFQ69G5F{end}");
    let resolved = DeviceApprovalResolved::new(
        ulid("A1"),
        DecimalString::from(2_u64),
        ulid("A2"),
        "active".to_owned(),
        "3".to_owned(),
    );
    let payload = SignedPayload::DeviceApprovalResolved(resolved.expect("it's a good one"));
    Notice::read(&payload).expect("it's about a device")
}

impl World {
    fn on_account(&mut self, input: OnAccount) {
        self.command(Kind::Account(input));
        self.settle();
    }

    fn approvals(&self) -> Approvals {
        let account = self.screens.account.as_ref();
        account.expect("the page is there").approvals
    }

    fn arrival(&self) -> Option<Arrival> {
        self.screens.account.as_ref()?.arrival
    }

    /// The person does something with Android's prompt.
    fn answers_the_prompt(&mut self, answer: Answer) {
        let (number, ..) = self.screens.prompts.remove(0);
        self.command(Kind::Answer(number, answer));
        self.settle();
    }

    fn is_registered(&self) -> bool {
        let mut is_there = false;
        with_store(self.folder.path(), |store| {
            is_there = store.approval_key().expect("it can be read").is_some();
        });
        is_there
    }

    /// Whether the computers think that the app is in front.
    fn is_connected(&self) -> bool {
        self.account
    }
}

// Notices and lists

#[test]
fn a_notice_gets_its_word_from_the_rules_and_leads_to_a_reading() {
    let mut world = at_rest(1);
    let read = world.lists_read;
    assert!(read > 0, "the start reads them");
    world.report(Report::Devices(Event::Notice(notice())));
    world.settle();
    assert_eq!(world.words, [(notice().mark().clone(), true)]);
    assert_eq!(world.lists_read, read + 1);
    // Its receipt was lost. It gets another one and is no news.
    world.run(MINUTE);
    world.report(Report::Devices(Event::Notice(notice())));
    world.run(MINUTE);
    assert_eq!(world.words.len(), 2);
    assert_eq!(world.lists_read, read + 1);
    world.check_pages();
}

/// The driver tells the names only when they change, and waits with the connection for a word about a notice.
#[test]
fn what_comes_before_the_storage_has_spoken_waits_for_it() {
    let mut world = World::with_an_empty_phone(1);
    world.entrance.needs_approval = true;
    world.joins_until_it_waits();
    // Another device lets the phone in, and just then the storage is slow.
    world.approves();
    world.storage_hangs = true;
    world.run(20 * SECOND);
    assert!(world.membership.signed_in);
    world.report(Report::Devices(Event::Notice(notice())));
    world.run(SECOND);
    assert_eq!(world.words, []);
    assert_eq!(world.lists_read, 0);
    world.storage_hangs = false;
    world.settle();
    assert_eq!(world.words, [(notice().mark().clone(), true)]);
    assert!(world.lists_read > 0);
}

#[test]
fn the_bell_says_that_nothing_waits_only_when_the_account_has_said_so() {
    let mut world = at_rest(1);
    let says = |world: &World| {
        let bell = world.screens.bell.facts.clone().expect("it's there");
        (bell.nothing_waits, bell.account)
    };
    assert_eq!(says(&world), (true, 0));
    world.refuses = Some(ApprovalError::Transport);
    world.on_account(OnAccount::LookAgain);
    assert_eq!(says(&world), (false, 0));
    let section = world.screens.account.clone().expect("it's there").section;
    assert_eq!(section.check, Check::Failed);
    world.refuses = None;
    world.run(MINUTE);
    // To open the bell asks again, because the last answer was none.
    world.show(View::Bell);
    world.settle();
    assert_eq!(says(&world), (true, 0));
    world.check_pages();
}

#[test]
fn each_return_to_the_front_reads_the_lists() {
    let mut world = at_rest(1);
    world.go_back();
    world.run(5 * MINUTE);
    let read = world.lists_read;
    world.run(MINUTE);
    assert_eq!(world.lists_read, read, "nobody looks");
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.lists_read, read + 1);
}

/// The page `App` says it, and nobody is asked. A reason that isn't an end throws nothing away.
#[test]
fn an_account_that_ends_by_the_word_of_its_lists_ends_as_by_any_other() {
    let mut world = at_rest(1);
    let revoked = ApprovalError::Terminal(TerminalReason::Revoked);
    world.refuses = Some(revoked);
    world.on_account(OnAccount::LookAgain);
    world.run(MINUTE);
    assert_eq!(world.started_over, 0);
    let noted = world.notes.lock().unwrap().contains(&Note::AccountRefuses);
    assert!(noted);
    world.refuses = Some(ApprovalError::Terminal(TerminalReason::DeviceRemoved));
    world.on_account(OnAccount::LookAgain);
    world.refuses = None;
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
}

// A tapped alert

#[test]
fn a_tapped_alert_leads_to_what_waits_or_says_that_nothing_does() {
    let mut world = at_rest(1);
    world.refuses = Some(ApprovalError::Transport);
    world.show(View::Account);
    world.on_account(OnAccount::AlertTapped);
    assert_eq!(world.arrival(), Some(Arrival::Failed));
    world.refuses = None;
    world.on_account(OnAccount::LookAgain);
    assert_eq!(world.arrival(), Some(Arrival::NothingWaits));
    world.show(View::Home);
    world.settle();
    assert_eq!(world.arrival(), None);
    assert_eq!(world.screens.places, []);
}

/// The alert has started the app. The page says at once that it's looking, long before the store is open.
#[test]
fn an_alert_that_starts_the_app_is_answered_as_soon_as_the_account_is_there() {
    let mut world = World::new(1, 1);
    world.view = View::Account;
    world.storage_hangs = true;
    world.open();
    world.on_account(OnAccount::AlertTapped);
    assert_eq!(world.arrival(), Some(Arrival::Checking));
    world.storage_hangs = false;
    world.run(SECOND);
    assert_eq!(world.arrival(), Some(Arrival::NothingWaits));
}

/// The row was tapped just when its request went, or the page is opened again by a new core.
#[test]
fn a_card_that_isnt_there_any_more_says_so() {
    let mut world = World::new(1, 1);
    let id = phone_core::phone_devices::CardId {
        kind: phone_core::phone_devices::Kind::Device,
        id: "gone".into(),
    };
    world.view = View::Account;
    world.person.open = Some(OpenPage::Card(id));
    world.open();
    world.run(SECOND);
    assert_eq!(world.arrival(), Some(Arrival::NothingWaits));
}

// The approval key

#[test]
fn approvals_are_set_up_with_one_prompt_and_stay_so() {
    let mut world = at_rest(1);
    assert_eq!(world.approvals().key, Key::ToSetUp);
    world.on_account(OnAccount::SetUp);
    let (_, key, what, message) = world.screens.prompts[0].clone();
    assert_eq!(what, Prompt::Account(PromptFor::SetUp));
    assert_eq!(message, b"what the service wants signed");
    assert!(world.screens.approval_keys.contains(&key));
    world.answers_the_prompt(Answer::Signed(vec![1, 2, 3]));
    assert_eq!(world.approvals().key, Key::Ready);
    world.end_core();
    assert!(world.is_registered());
    world.open();
    world.run(SECOND);
    assert_eq!(world.approvals().key, Key::Ready);
    // The person has removed the screen lock, and Android has deleted the key with it.
    world.end_core();
    world.screens.approval_keys.clear();
    world.open();
    world.run(SECOND);
    assert_eq!(world.approvals().key, Key::Elsewhere);
}

#[test]
fn every_other_answer_of_android_has_its_meaning() {
    let line = |line| (Key::ToSetUp, Some(line));
    for (answer, expected) in [
        (Answer::Cancelled, (Key::ToSetUp, None)),
        (Answer::Gone, line(SetUpLine::NoKey)),
        (Answer::Failed, line(SetUpLine::NoKey)),
        (Answer::Deleted, line(SetUpLine::NoKey)),
    ] {
        let mut world = at_rest(1);
        world.on_account(OnAccount::SetUp);
        let text = format!("{answer:?}");
        world.answers_the_prompt(answer);
        let approvals = world.approvals();
        assert_eq!((approvals.key, approvals.line), expected, "{text}");
        assert!(!approvals.is_setting_up);
        world.end_core();
        assert!(!world.is_registered());
    }
    let mut world = at_rest(1);
    world.end_core();
    world.screens.has_no_lock = true;
    world.open();
    world.run(SECOND);
    assert_eq!(world.approvals().key, Key::NoScreenLock);
    // They come back from Android's page with a lock.
    world.go_back();
    world.screens.has_no_lock = false;
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.approvals().key, Key::ToSetUp);
}

/// Android's page takes the app out of the front, and that isn't leaving.
#[test]
fn a_prompt_that_takes_the_app_out_of_the_front_stays_open() {
    let mut world = at_rest(1);
    world.on_account(OnAccount::SetUp);
    world.go_back();
    world.run(MINUTE);
    assert!(world.is_connected());
    assert_eq!(world.screens.prompts.len(), 1);
    // The person takes very long. Then the computers are let go, and the prompt still counts.
    world.run(3 * MINUTE);
    assert!(!world.is_connected());
    assert_eq!(world.screens.prompts.len(), 1);
    let read = world.lists_read;
    world.answers_the_prompt(Answer::Signed(vec![1, 2, 3]));
    assert_eq!(world.approvals().key, Key::Ready);
    // From here on the rules know that nobody looks.
    world.run(5 * MINUTE);
    assert_eq!(world.lists_read, read);
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.lists_read, read + 1);
}

#[test]
fn a_prompt_that_leads_to_nothing_any_more_is_closed() {
    let mut world = at_rest(1);
    world.on_account(OnAccount::SetUp);
    world.on_account(OnAccount::LeaveSetUp);
    // The toy screens say so if it wasn't open.
    assert_eq!(world.screens.prompts, []);
    assert_eq!(world.registering, None, "the driver has dropped it, too");
    // The service's question has run out.
    world.on_account(OnAccount::SetUp);
    let call = world.registering.clone().expect("it waits").0;
    world.report(Report::Devices(Event::SigningOver(call)));
    world.settle();
    assert_eq!(world.screens.prompts, []);
}

/// What was done on the page of an earlier core doesn't count, but a tapped alert does.
#[test]
fn a_command_that_is_given_again_begins_no_setting_up() {
    let mut world = at_rest(1);
    for (input, prompts, arrival) in [
        (OnAccount::SetUp, 0, None),
        (OnAccount::AlertTapped, 0, Some(Arrival::NothingWaits)),
    ] {
        let mut command = world.screens.new_command(Kind::Account(input));
        command.again = true;
        world.give(command);
        world.settle();
        assert_eq!(world.screens.prompts.len(), prompts);
        assert_eq!(world.arrival(), arrival);
    }
}

/// Every membership has a key of its own, and the one that is over goes with everything else.
#[test]
fn signing_out_deletes_the_approval_key_and_the_next_account_gets_another_one() {
    let mut world = World::with_an_empty_phone(1);
    let mut keys = Vec::new();
    for is_registered in [true, false] {
        world.joins();
        world.on_account(OnAccount::SetUp);
        if is_registered {
            world.answers_the_prompt(Answer::Signed(vec![1, 2, 3]));
        }
        let key = world.screens.approval_keys.first().cloned();
        let key = key.expect("Android has made one");
        assert!(!keys.contains(&key), "it's the same name again");
        keys.push(key.clone());
        world.command(Kind::Leave(OnLeaving::Ask));
        world.settle();
        if !is_registered {
            let leaving = world
                .screens
                .app
                .as_ref()
                .and_then(|app| app.leaving.as_ref());
            assert_eq!(
                leaving.map(|facts| &facts.step),
                Some(&LeavingStep::Checking)
            );
            assert_eq!(
                world.screens.prompts[0].2,
                Prompt::Account(PromptFor::SetUp)
            );
            world.answers_the_prompt(Answer::Cancelled);
            assert!(world.screens.approval_keys.contains(&key));
        }
        world.remove_phone();
        world.settle();
        let leaving = world.screens.app.clone().and_then(|app| app.leaving);
        assert_eq!(leaving.map(|facts| facts.step), Some(LeavingStep::UnderWay));
        world.run(SECOND);
        assert_eq!(world.screens.deleted.last(), Some(&key));
        assert!(world.screens.approval_keys.is_empty());
    }
    assert_eq!(world.started_over, 2);
}

#[test]
fn the_toy_key_is_one_that_can_be_read() {
    assert_eq!(public_key().len(), 91);
}

/// The rules are asked with the toy driver in these tests. So it has to end whatever they order.
#[test]
fn the_toy_driver_says_that_nothing_waits() {
    let mut world = World::new(1, 1);
    let (reports, heard) = Reports::heard();
    let mut driver = world.driver_alone(reports);
    let now = Now {
        steady: 0,
        real: 1_900_000_000_000,
    };
    let mut devices = Devices::new(now);
    devices.handle(
        Event::SignedIn(Member {
            own_device: "ab".repeat(32),
            registration: None,
            seen: Vec::new(),
            deletion: None,
        }),
        now,
    );
    for action in devices.handle(Event::Front, now) {
        if matches!(action, Action::Read(_)) {
            driver.take(Order::Devices(action));
        }
    }
    world.carry_orders();
    while let Some(told) = heard.next(Duration::ZERO) {
        if let Told::Report(Report::Devices(event)) = told {
            devices.handle(event, now);
        }
    }
    assert_eq!(devices.section().check, Check::Checked);
    assert!(devices.section().nothing_waits);
}
