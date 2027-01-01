//! Computers that other devices of the account have added, through the whole core: the row, the card, the press, the check.

use cortexkit_add_computer::Platform;
use cortexkit_fed_client::{ClientStore as _, added_computer::AddedComputer};
use fed_core::identity::PublicKey;
use phone_add::{self as add, AddState, AddView, Answer, Bytes, Work};
use phone_core::phone_devices::{AdditionRow, Row};
use phone_core::{
    AddingPage, AddingReport, AddingTicket, Kind, OnAccount, OnAdding, OnLeaving, Report, Signal,
};

use crate::adding::{ACCOUNT, signs_up};
use crate::support::SECOND;
use crate::truth::key_of;
use crate::world::World;

const FIRST: &str = "01JFK4R20GYTWVX3J0F8A8HNB0";
const SECOND_ONE: &str = "01JFK4R20GYTWVX3J0F8A8HNB1";
const QUESTION: &str = "01JFK4R20GYTWVX3J0F8A8HNB2";

/// The account's service. It answers at once.
#[derive(Default)]
pub(crate) struct Service {
    /// It answers in this world.
    pub is_on: bool,
    life: Option<u64>,
    pub list: Vec<AddView>,
    pub is_offline: bool,
    /// What was asked for, in its order.
    pub log: Vec<&'static str>,
}

impl Service {
    pub fn watches(&mut self, life: u64) {
        self.life = Some(life);
    }

    pub fn is_its(&self, life: u64) -> bool {
        self.life == Some(life)
    }

    fn view(&mut self, request: &str) -> &mut AddView {
        let mut all = self.list.iter_mut();
        all.find(|view| view.request == request)
            .expect("it's listed")
    }
}

impl World {
    pub(crate) fn noticed_takes(&mut self, ticket: AddingTicket, work: Work) {
        let away = add::CallError::NotSent(add::NotSent::Unavailable);
        let wall = u64::try_from(self.real()).unwrap();
        let service = &mut self.adding.noticed;
        let answer = match work {
            Work::ListAdds { .. } => {
                service.log.push("list");
                let rows = service.list.iter().cloned().map(add::ListedAdd::Readable);
                Answer::Listed(match service.is_offline {
                    true => Err(away),
                    false => Ok(rows.collect::<Vec<_>>().into()),
                })
            }
            Work::CancelChallenge {
                selected, approver, ..
            } => {
                service.log.push("question");
                let expires_at_ms = wall + 300_000;
                let text = format!(
                    "ck-phone-device-add-cancel-v1|account.cortexkit.io|{}|1|{}|{}|target|metadata|other|600000|{}|1|{}|{QUESTION}|nonce|{expires_at_ms}",
                    selected.account,
                    selected.request,
                    "0".repeat(64),
                    approver.device_id,
                    approver.key_id,
                );
                Answer::Challenge(match service.is_offline {
                    true => Err(away),
                    false => Ok(add::Challenge {
                        id: QUESTION.into(),
                        text: Bytes::new(text.into_bytes()),
                        expires_at_ms,
                    }),
                })
            }
            Work::Cancel { request, .. } => {
                service.log.push("cancel");
                let view = service.view(&request);
                view.state = AddState::Cancelled;
                Answer::AddView(Ok(view.clone()))
            }
            Work::EndPairing { request, .. } => {
                service.log.push("end pairing");
                let store = self.net.library().unwrap();
                store.end_added_pairing(ACCOUNT, &request, None).unwrap();
                return;
            }
            other => panic!("unexpected order {other:?}"),
        };
        self.add_reply(ticket, answer);
    }

    fn additions(&self) -> Vec<AdditionRow> {
        let account = self.screens.account.as_ref().expect("the account is there");
        let rows = account.section.rows.iter();
        rows.filter_map(|row| match row {
            Row::Addition(row) => Some(row.clone()),
            _ => None,
        })
        .collect()
    }

    fn card(&self) -> Option<&AddingPage> {
        self.screens.app.as_ref()?.adding.page.as_ref()
    }

    fn wanted(&self) -> Vec<(u64, String)> {
        let adding = &self.screens.app.as_ref().unwrap().adding;
        let rows = adding.wanted_removals.iter();
        rows.map(|row| (row.life, sentences::text(&row.words)))
            .collect()
    }

    fn taps_the_row(&mut self, life: u64) {
        self.command(Kind::Adding(OnAdding::OpenPending { life }));
        self.settle();
        assert_eq!(self.card().map(|card| card.life), Some(life));
    }

    fn presses_on_the_card(&mut self, press: add::Press) {
        let card = self.card().expect("a card stands there");
        let buttons = [card.main, card.second].into_iter().flatten();
        let button = buttons
            .filter(|button| button.works)
            .find(|button| button.press == press)
            .expect("the button works");
        self.command(Kind::Adding(OnAdding::Press {
            life: card.life,
            button: button.number,
        }));
        self.settle();
    }

    /// Kotlin has drawn the card, and the person passes the check that comes, or stops it.
    fn checks(&mut self, passes: bool) {
        let life = self.card().expect("the card says what it's for").life;
        assert!(self.screens.prompts.is_empty(), "before the card was drawn");
        self.command(Kind::Adding(OnAdding::Shown {
            life,
            removal_drawn: true,
        }));
        self.settle();
        assert!(
            !self.screens.prompts.is_empty(),
            "no check after {:?}: {:?}",
            self.adding.noticed.log,
            self.card().map(|card| &card.words)
        );
        let (number, key, _, message) = self.screens.prompts.remove(0);
        let answer = match passes {
            true => phone_core::Answer::Signed(self.screens.sign(&key, &message)),
            false => phone_core::Answer::Cancelled,
        };
        self.command(Kind::Answer(number, answer));
        self.settle();
    }

    fn starts_anew(&mut self) {
        self.end_core();
        self.adding.noticed.log.clear();
        self.open();
        self.run(10 * SECOND);
    }
}

fn added(world: &World, request: &str, name: &str, device: usize) -> AddView {
    let wall = u64::try_from(world.real()).unwrap();
    AddView {
        request: request.into(),
        account: ACCOUNT.into(),
        device_id: key_of(device),
        name: name.into(),
        platform: Platform::Macos,
        far: true,
        same_proved: false,
        state: AddState::Waiting,
        approved_at_ms: wall + 1_000,
        works_at_ms: wall + 601_000,
        approver_device_id: "ee".repeat(32),
        approver_name: "Juniper phone".into(),
    }
}

/// The phone can't add computers itself. What it says about the others doesn't hang on that.
fn phone() -> World {
    let mut world = World::new(3, 65);
    world.membership.computers.pop();
    world.adding.enabled = false;
    world.adding.noticed.is_on = true;
    signs_up(&mut world);
    world
}

fn with_one() -> World {
    let mut world = phone();
    let view = added(&world, FIRST, "Test Mac", 2);
    world.adding.noticed.list.push(view);
    world.signal(Signal::AdditionAlert);
    world.settle();
    world
}

#[test]
fn an_addition_elsewhere_gets_a_row_a_card_a_check_and_is_gone() {
    let mut world = with_one();
    let [row] = &world.additions()[..] else {
        panic!("one row")
    };
    assert_eq!(sentences::text(&row.title), "A computer was added");
    let text = "“Test Mac” is in your account, allowed on Juniper phone.";
    assert_eq!(sentences::text(&row.text), text);
    assert_eq!(sentences::text(&row.name), "“Test Mac”");
    let account = world.screens.account.as_ref().unwrap();
    assert_eq!(account.section.count, 1);
    assert!(!account.section.nothing_waits);
    assert!(world.card().is_none(), "nothing opens by itself");

    let life = row.life;
    world.taps_the_row(life);
    world.presses_on_the_card(add::Press::NotMe);
    world.checks(true);
    let card = world.card().expect("it says that it's gone");
    assert_eq!(card.kind, add::Title::Removed);
    assert!(world.additions().is_empty() && world.wanted().is_empty());
    world.presses_on_the_card(add::Press::Done);
    assert!(world.card().is_none());
    assert!(
        world
            .screens
            .account
            .as_ref()
            .unwrap()
            .section
            .nothing_waits
    );
    let log = ["list", "question", "cancel", "end pairing"];
    assert!(world.adding.noticed.log.ends_with(&log));
    world.starts_anew();
    assert!(world.additions().is_empty() && world.card().is_none());
    world.check_pages();
}

#[test]
fn a_mark_of_the_service_leads_to_a_reading_and_nothing_is_said_without_it() {
    let mut world = phone();
    let before = world.adding.noticed.log.len();
    world.adding.noticed.is_offline = true;
    let marks = world.net.library().unwrap().mark_additions().unwrap();
    let marks = u64::try_from(marks).unwrap();
    world.report(Report::Adding(AddingReport::ListHasChanged(Some(marks))));
    world.settle();
    assert_eq!(world.adding.noticed.log.len(), before + 1);
    let section = &world.screens.account.as_ref().unwrap().section;
    assert!(section.rows.is_empty() && !section.nothing_waits);
    // The app ends before it could be read.
    let view = added(&world, FIRST, "Test Mac", 2);
    world.adding.noticed.list.push(view);
    world.starts_anew();
    assert!(
        !world
            .screens
            .account
            .as_ref()
            .unwrap()
            .section
            .nothing_waits
    );
    world.adding.noticed.is_offline = false;
    world.run(700 * SECOND);
    assert_eq!(world.additions().len(), 1);
}

#[test]
fn the_press_goes_on_after_the_end_of_the_app() {
    let mut world = with_one();
    let life = world.additions()[0].life;
    world.taps_the_row(life);
    world.presses_on_the_card(add::Press::NotMe);
    world.starts_anew();
    let card = world.card().expect("the card comes back by itself");
    assert_eq!(card.kind, add::Title::WasAdded);
    world.checks(true);
    assert_eq!(world.card().unwrap().kind, add::Title::Removed);
}

#[test]
fn without_a_network_the_removal_waits_in_the_list_of_the_computers() {
    let mut world = with_one();
    let life = world.additions()[0].life;
    world.taps_the_row(life);
    world.adding.noticed.is_offline = true;
    world.presses_on_the_card(add::Press::NotMe);
    assert!(
        world.card().unwrap().words.note.is_some(),
        "the card says so"
    );
    world.presses_on_the_card(add::Press::Done);
    assert!(world.card().is_none());
    assert_eq!(world.wanted().len(), 1);
    let adding = &world.screens.app.as_ref().unwrap().adding;
    assert_eq!(adding.wanted_removals[0].name, "“Test Mac”");
    world.starts_anew();
    assert!(world.card().is_none());
    assert_eq!(world.wanted().len(), 1);
    world.adding.noticed.is_offline = false;
    world.go_back();
    world.settle();
    world.go_front();
    world.settle();
    world.checks(true);
    assert!(world.wanted().is_empty() && world.additions().is_empty());
}

#[test]
fn a_computer_that_has_joined_meanwhile_opens_its_removal_from_the_account() {
    let mut world = World::new(3, 65);
    world.membership.computers.pop();
    world.can_remove_computers();
    world.adding.noticed.is_on = true;
    signs_up(&mut world);
    let view = added(&world, FIRST, "Test Mac", 2);
    world.adding.noticed.list.push(view);
    world.signal(Signal::AdditionAlert);
    world.settle();
    let life = world.additions()[0].life;
    world.taps_the_row(life);
    world.adding.noticed.view(FIRST).state = AddState::Joined;
    world.presses_on_the_card(add::Press::NotMe);
    let removal = &world.screens.app.as_ref().unwrap().removal;
    let page = removal
        .page
        .as_ref()
        .expect("the page that removes it is open");
    assert_eq!(
        sentences::text(page.rendered.page.text.as_ref().unwrap()),
        "It was added to your account, allowed on Juniper phone."
    );
    assert!(world.card().is_none() && world.wanted().is_empty());
    assert!(world.screens.prompts.is_empty());
}

#[test]
fn two_additions_have_two_rows_and_one_card_at_a_time() {
    let mut world = with_one();
    let second = added(&world, SECOND_ONE, "Den", 3);
    world.adding.noticed.list.insert(0, second);
    world.signal(Signal::AdditionAlert);
    world.settle();
    let rows = world.additions();
    assert_eq!(rows.len(), 2);
    world.taps_the_row(rows[1].life);
    // A tap that was made on the other row a moment ago.
    world.command(Kind::Adding(OnAdding::OpenPending { life: rows[0].life }));
    world.settle();
    assert_eq!(world.card().unwrap().life, rows[1].life);
    world.presses_on_the_card(add::Press::NotMe);
    world.checks(true);
    assert_eq!(world.adding.noticed.view(FIRST).state, AddState::Cancelled);
    assert_eq!(
        world.adding.noticed.view(SECOND_ONE).state,
        AddState::Waiting
    );
    assert_eq!(world.additions().len(), 1);
}

#[test]
fn a_tapped_alert_opens_the_card_of_the_only_one_also_when_it_starts_the_app() {
    for starts_the_app in [false, true] {
        let mut world = phone();
        let view = added(&world, FIRST, "Test Mac", 2);
        world.adding.noticed.list.push(view);
        if starts_the_app {
            world.end_core();
            world.open();
        }
        world.command(Kind::Account(OnAccount::AdditionTapped));
        world.run(10 * SECOND);
        assert!(world.card().is_some(), "starts the app: {starts_the_app}");
    }
}

/// A phone that has added the computer itself, a minute ago, and is paired with it.
fn with_an_own_addition() -> World {
    let mut world = phone();
    let mut view = added(&world, FIRST, "Test Mac", 0);
    let peer = PublicKey::from_hex(&key_of(0)).unwrap();
    let store = world.net.library().unwrap();
    store
        .unpair(peer, &phone_store::ForSent::default())
        .unwrap();
    let own = store.own_device_id().unwrap().unwrap();
    let computer = AddedComputer {
        key: peer,
        name: "Test Mac".into(),
        machine_id: [0x32; 16],
    };
    let local = PublicKey::from_hex(&own).unwrap();
    store
        .add_pin(ACCOUNT.into(), FIRST.into(), local, computer, None)
        .watch_removal()
        .pin_peer(peer)
        .unwrap();
    world.reports_the_members(&store);
    view.approver_device_id = world.adding_own_device();
    world.adding.noticed.list.push(view);
    world.run(10 * SECOND);
    world
}

impl World {
    fn adding_own_device(&self) -> String {
        let store = self.net.library().unwrap();
        store.approval_key().unwrap().unwrap().device_id
    }

    fn removes_the_computer(&mut self) {
        self.command_at(0, Kind::Unpair(OnLeaving::Ask));
        self.settle();
        self.command_at(0, Kind::Unpair(OnLeaving::Yes));
        self.settle();
        let store = self.net.library().unwrap();
        let peer = PublicKey::from_hex(&key_of(0)).unwrap();
        assert!(!store.is_pinned(peer).unwrap());
    }
}

#[test]
fn removing_a_computer_that_hasnt_joined_takes_its_approval_back_too() {
    for ends_between in [false, true] {
        let mut world = with_an_own_addition();
        assert!(world.additions().is_empty(), "the person has added it here");
        world.removes_the_computer();
        if ends_between {
            world.starts_anew();
        }
        world.checks(true);
        assert_eq!(world.adding.noticed.view(FIRST).state, AddState::Cancelled);
        assert!(world.wanted().is_empty());
    }
}

#[test]
fn a_removal_whose_check_was_stopped_stays_in_the_list_of_the_computers() {
    let mut world = with_an_own_addition();
    world.removes_the_computer();
    world.checks(false);
    world.presses_on_the_card(add::Press::Done);
    assert!(world.card().is_none());
    let [(life, words)] = &world.wanted()[..] else {
        panic!("one row")
    };
    assert_eq!(
        words, "This phone hasn’t removed it yet. You can try again.",
        "the sentence of the card"
    );
    world.taps_the_row(*life);
    world.presses_on_the_card(add::Press::Done);
    assert_eq!(world.wanted().len(), 1, "looking at it changes nothing");

    world.starts_anew();
    // The press is given again, and the person stops it once more.
    world.checks(false);
    world.presses_on_the_card(add::Press::Done);
    let [(life, _)] = &world.wanted()[..] else {
        panic!("one row")
    };
    world.taps_the_row(*life);
    world.presses_on_the_card(add::Press::NotMe);
    world.checks(true);
    assert!(world.wanted().is_empty());
}

#[test]
fn removing_a_computer_that_has_joined_ends_only_the_pairing() {
    let mut world = with_an_own_addition();
    world.adding.noticed.view(FIRST).state = AddState::Joined;
    world.signal(Signal::AdditionAlert);
    world.settle();
    world.removes_the_computer();
    assert!(world.card().is_none() && world.wanted().is_empty());
}
