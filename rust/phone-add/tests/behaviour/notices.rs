//! Additions made on the account's other devices, against a service, a storage and a person that each test drives.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::{fakes::*, worlds::Random, *};

const FIRST: &str = "01J00000000000000000000010";
const SECOND: &str = "01J00000000000000000000011";
const DAY: u64 = 86_400_000;

fn device(letter: char) -> String {
    letter.to_string().repeat(64)
}

/// An addition that the person's other phone has allowed, three minutes ago.
pub(super) fn elsewhere(request: &str, letter: char, name: &str) -> AddView {
    AddView {
        request: request.into(),
        account: ACCOUNT.into(),
        device_id: device(letter),
        name: name.into(),
        platform: exchange::Platform::Macos,
        far: true,
        same_proved: false,
        state: AddState::Waiting,
        approved_at_ms: WALL - 180_000,
        works_at_ms: WALL + 420_000,
        approver_device_id: device('e'),
        approver_name: "Juniper phone".into(),
    }
}

/// What the person does before the system's check.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Before {
    Passes,
    Stops,
}

pub(super) struct Phone {
    pub notices: Notices,
    pub now: Now,
    pub free: bool,
    pub orders: VecDeque<Order>,
    /// What survives a restart.
    pub kept: BTreeMap<String, Bytes>,
    pub joined_at: Option<u64>,
    pub since: Option<u64>,
    pub marks: u64,
    pub answered: u64,
    pub disk_is_full: bool,
    /// The service.
    pub list: Vec<ListedAdd>,
    pub online: bool,
    pub service_ms: Option<u64>,
    pub old_challenges: bool,
    pub cancelled: Vec<String>,
    /// The cancel has arrived, and its answer got lost.
    pub loses_answers: bool,
    pub check: Before,
    pub has_key: bool,
    pub opens: bool,
    /// What went out since the start.
    pub log: Vec<String>,
}

impl Phone {
    pub fn new(views: Vec<AddView>) -> Self {
        let mut phone = Self {
            notices: Notices::new(on()),
            now: Now {
                steady: 1_000,
                boot: 1,
                wall: WALL,
            },
            free: true,
            orders: VecDeque::new(),
            kept: BTreeMap::new(),
            joined_at: Some(WALL - 30 * DAY),
            since: None,
            marks: 0,
            answered: 0,
            disk_is_full: false,
            list: views.into_iter().map(ListedAdd::Readable).collect(),
            online: true,
            service_ms: Some(WALL),
            old_challenges: false,
            cancelled: Vec::new(),
            loses_answers: false,
            check: Before::Passes,
            has_key: true,
            opens: true,
            log: Vec::new(),
        };
        phone.starts();
        phone
    }

    fn own(&self) -> Own {
        let world = World::new(false, false);
        Own {
            account: ACCOUNT.into(),
            device_id: world.identity.phone.device_key.clone(),
            name: "Pixel".into(),
            identity: self.has_key.then_some(world.identity),
        }
    }

    /// The app begins anew, and knows only what the storage has.
    pub fn starts(&mut self) {
        self.notices = Notices::new(on());
        self.orders.clear();
        self.log.clear();
        let own = self.own();
        self.hears(Heard::Own(own));
        let additions = self
            .kept
            .iter()
            .map(|(request, bytes)| (request.clone(), bytes.clone()));
        let remembered = Remembered {
            additions: additions.collect(),
            joined_at: self.joined_at,
            since: self.since,
            marks: self.marks,
            answered: self.answered,
        };
        self.hears(Heard::Remembered(remembered));
    }

    pub fn hears(&mut self, heard: Heard) {
        let orders = self.notices.handle(self.now, self.free, heard);
        self.orders.extend(orders);
    }

    pub fn view(&mut self, request: &str) -> &mut AddView {
        self.list
            .iter_mut()
            .find_map(|row| match row {
                ListedAdd::Readable(view) if view.request == request => Some(view),
                _ => None,
            })
            .expect("the service has it")
    }

    pub fn answers(&mut self, work: Work) -> Option<Answer> {
        let away = CallError::NotSent(NotSent::Unavailable);
        Some(match work {
            Work::ListAdds { account } => {
                assert_eq!(account, ACCOUNT);
                self.log.push("list".into());
                Answer::Listed(if self.online {
                    Ok(Listing {
                        rows: self.list.clone(),
                        service_ms: self.service_ms,
                    })
                } else {
                    Err(away)
                })
            }
            Work::Remember { request, content } => {
                if self.disk_is_full {
                    return Some(Answer::Remembered(false));
                }
                match content {
                    Some(content) => self.kept.insert(request, content),
                    None => self.kept.remove(&request),
                };
                Answer::Remembered(true)
            }
            Work::KeepReading { since, marks } => {
                (self.since, self.answered) = (Some(since), marks.max(self.answered));
                return None;
            }
            Work::CancelChallenge {
                selected,
                approver,
                facts,
            } => {
                assert!(facts.is_none(), "another device had the exchange");
                self.log.push(format!("question {}", selected.request));
                let (network, wait) = match (selected.far, selected.same_proved) {
                    (true, _) => ("other", 600_000),
                    (false, true) => ("same_proved", 0),
                    (false, false) => ("same", 0),
                };
                let expiry = self.now.wall + 300_000;
                let text = format!(
                    "ck-phone-device-add-cancel-v1|account.cortexkit.io|{ACCOUNT}|1|{}|{}|target|metadata|{network}|{wait}|{}|1|{}|{CANCEL_CHALLENGE}|nonce|{expiry}",
                    selected.request,
                    "0".repeat(64),
                    approver.device_id,
                    approver.key_id,
                );
                Answer::Challenge(if self.online {
                    Ok(Challenge {
                        id: CANCEL_CHALLENGE.into(),
                        text: Bytes::new(text.into_bytes()),
                        expires_at_ms: expiry,
                    })
                } else {
                    Err(away)
                })
            }
            Work::Sign { text, prompt, .. } => {
                assert!(matches!(prompt, SignFor::Cancel));
                if self.card().is_none() {
                    // It was closed a moment ago, so the app asks nobody.
                    return Some(Answer::Checked(Checked::Interrupted));
                }
                self.log.push("check".into());
                Answer::Checked(match self.check {
                    Before::Passes => Checked::Passed(Some(sign(&text, false))),
                    Before::Stops => Checked::Cancelled,
                })
            }
            Work::Cancel { request, body } => {
                assert!(
                    self.kept[&request].expose().len() > body.expose().len(),
                    "sent before it was stored"
                );
                self.log.push(format!("cancel {request}"));
                if !self.online {
                    return Some(Answer::AddView(Err(away)));
                }
                if std::mem::take(&mut self.old_challenges) {
                    let refusal = CallError::Refused(Refusal::ChallengeExpired, None);
                    return Some(Answer::AddView(Err(refusal)));
                }
                let view = self.view(&request);
                if view.state == AddState::Joined {
                    let refusal = CallError::Refused(Refusal::EnrollmentAlreadyActive, None);
                    return Some(Answer::AddView(Err(refusal)));
                }
                view.state = AddState::Cancelled;
                let view = view.clone();
                self.cancelled.push(request);
                Answer::AddView(if self.loses_answers {
                    Err(CallError::Unknown(Unknown::NoAnswer))
                } else {
                    Ok(view)
                })
            }
            Work::EndPairing { request, device_id } => {
                assert!(device_id.is_some());
                self.log.push(format!("end pairing {request}"));
                return None;
            }
            Work::OpenRemoval { device_id, by } => {
                assert_eq!(by.as_deref(), Some("Juniper phone"));
                self.log.push(format!("removal {}", &device_id[..1]));
                Answer::Opened(self.opens)
            }
            Work::OpenComputers => {
                self.log.push("computers".into());
                return None;
            }
            Work::ClearAlerts { .. } => {
                self.log.push("clear alerts".into());
                return None;
            }
            _ => panic!("nobody has asked for that here"),
        })
    }

    pub fn step(&mut self) -> bool {
        let Some(Order { number, work }) = self.orders.pop_front() else {
            return false;
        };
        if let Some(answer) = self.answers(work) {
            self.hears(Heard::Answer { number, answer });
        }
        true
    }

    pub fn settles(&mut self) {
        for _ in 0..500 {
            if !self.step() {
                return;
            }
        }
        panic!("it never ends: {:?}", self.log);
    }

    pub fn passes(&mut self, ms: u64) {
        self.now.steady += ms;
        self.now.wall += ms;
        self.hears(Heard::Woke);
        self.settles();
    }

    pub fn press(&mut self, press: Press) {
        let (_, page) = self.notices.shown().expect("a card stands there");
        let buttons = [page.main, page.second].into_iter().flatten();
        let button = buttons
            .filter(|button| button.works)
            .find(|button| button.press == press);
        self.hears(Heard::Pressed(button.expect("the button works").key));
    }

    pub fn opens_the_row(&mut self, request: &str) {
        self.hears(Heard::Open(request.into()));
        assert_eq!(self.card(), Some(request.to_owned()));
    }

    pub fn card(&self) -> Option<String> {
        self.notices.shown().map(|(request, _)| request.to_owned())
    }

    pub fn note(&self) -> Option<Text> {
        self.notices.shown().and_then(|(_, page)| page.note)
    }

    pub fn rows(&self) -> Vec<String> {
        let rows = self.notices.rows().into_iter();
        rows.map(|row| row.request).collect()
    }

    pub fn removals(&self) -> Vec<String> {
        let rows = self.notices.removals().into_iter();
        rows.map(|row| row.request).collect()
    }
}

fn one() -> Phone {
    let mut phone = Phone::new(vec![elsewhere(FIRST, 'a', "Test Mac")]);
    phone.settles();
    assert_eq!(phone.rows(), [FIRST]);
    phone
}

#[test]
fn each_condition_keeps_an_addition_out_of_the_bell() {
    let own = World::new(false, false).identity.phone.device_key;
    type Change<'a> = (&'a str, Box<dyn Fn(&mut AddView) + 'a>, bool);
    let changes: Vec<Change<'_>> = vec![
        ("waits", Box::new(|_| {}), true),
        (
            "is ready",
            Box::new(|its| its.state = AddState::Ready),
            true,
        ),
        (
            "has joined",
            Box::new(|its| its.state = AddState::Joined),
            true,
        ),
        (
            "was cancelled",
            Box::new(|its| its.state = AddState::Cancelled),
            false,
        ),
        (
            "ran out",
            Box::new(|its| its.state = AddState::Expired),
            false,
        ),
        (
            "another account",
            Box::new(|its| its.account = WRONG_REQUEST.into()),
            false,
        ),
        (
            "allowed here",
            Box::new(|its| its.approver_device_id = own.clone()),
            false,
        ),
        (
            "is this phone",
            Box::new(|its| its.device_id = own.clone()),
            false,
        ),
        (
            "older than the phone",
            Box::new(|its| its.approved_at_ms = WALL - 31 * DAY),
            false,
        ),
    ];
    for (name, change, has_a_row) in changes {
        let mut view = elsewhere(FIRST, 'a', "Test Mac");
        change(&mut view);
        let mut phone = Phone::new(vec![view]);
        phone.settles();
        assert_eq!(!phone.rows().is_empty(), has_a_row, "{name}");
        assert!(phone.card().is_none(), "nothing opens by itself: {name}");
    }
}

#[test]
fn closing_the_card_without_a_press_puts_the_row_away_for_good() {
    let mut phone = one();
    phone.opens_the_row(FIRST);
    phone.press(Press::Done);
    phone.settles();
    assert!(phone.rows().is_empty() && phone.card().is_none());
    phone.starts();
    phone.settles();
    assert!(phone.rows().is_empty());
}

#[test]
fn a_row_goes_with_each_end_that_the_list_knows() {
    for end in [Some(AddState::Cancelled), Some(AddState::Expired), None] {
        let mut phone = one();
        match end {
            Some(state) => phone.view(FIRST).state = state,
            None => phone.list.clear(),
        }
        phone.passes(200_000);
        phone.hears(Heard::Online);
        phone.settles();
        assert!(phone.rows().is_empty(), "{end:?}");
    }
}

#[test]
fn an_unreadable_entry_gets_no_row_and_ends_none() {
    for unreadable in [Some(FIRST.to_owned()), None] {
        let mut phone = one();
        phone.list = vec![ListedAdd::Unreadable(unreadable.clone())];
        phone.hears(Heard::AlertCame);
        phone.settles();
        assert_eq!(phone.rows(), [FIRST], "it may still wait");

        // A press doesn't take it for an end either.
        phone.opens_the_row(FIRST);
        phone.press(Press::NotMe);
        phone.settles();
        assert_eq!(phone.note(), Some(Text::Failed(page::Failure::NotReached)));
        assert!(!phone.log.iter().any(|line| line.starts_with("end pairing")));

        let mut fresh = Phone::new(Vec::new());
        fresh.list = vec![ListedAdd::Unreadable(unreadable)];
        fresh.hears(Heard::AlertCame);
        fresh.settles();
        assert!(fresh.rows().is_empty());
    }
}

#[test]
fn two_rows_for_one_request_say_nothing_about_it() {
    let mut phone = one();
    let mut twin = elsewhere(FIRST, 'a', "Test Mac");
    twin.state = AddState::Cancelled;
    phone.list.push(ListedAdd::Readable(twin));
    phone.hears(Heard::AlertCame);
    phone.settles();
    assert_eq!(phone.rows(), [FIRST]);
}

#[test]
fn a_new_phone_isnt_told_about_older_additions_when_it_doesnt_know_when_it_joined() {
    let old = elsewhere(FIRST, 'a', "Test Mac");
    let mut phone = Phone::new(Vec::new());
    (phone.joined_at, phone.since) = (None, None);
    phone.list = vec![ListedAdd::Readable(old)];
    phone.starts();
    phone.settles();
    assert!(phone.rows().is_empty());
    let mut later = elsewhere(SECOND, 'b', "Den");
    later.approved_at_ms = WALL;
    phone.list.insert(0, ListedAdd::Readable(later));
    phone.starts();
    phone.settles();
    assert_eq!(phone.rows(), [SECOND]);
}

/// Otherwise a phone whose clock is a day ahead would keep quiet about everything that is added on its first day.
#[test]
fn a_wrong_clock_hides_no_addition_and_brings_no_older_one() {
    for off in [0, DAY] {
        for ahead in [true, false] {
            let wall = |at: u64| if ahead { at + off } else { at - off };
            let mut before = elsewhere(FIRST, 'a', "Test Mac");
            before.approved_at_ms = WALL - 120_000;
            let mut after = elsewhere(SECOND, 'b', "Den");
            after.approved_at_ms = WALL - 30_000;
            let mut phone = Phone::new(Vec::new());
            phone.now.wall = wall(WALL);
            (phone.joined_at, phone.since) = (Some(wall(WALL - 60_000)), None);
            phone.list = vec![ListedAdd::Readable(after), ListedAdd::Readable(before)];
            phone.starts();
            phone.settles();
            assert_eq!(phone.rows(), [SECOND], "{off} ms, ahead: {ahead}");
        }
    }
}

#[test]
fn a_mark_stays_until_a_list_was_read_after_it() {
    let mut phone = Phone::new(Vec::new());
    phone.settles();
    phone.online = false;
    phone.marks = 1;
    phone.hears(Heard::Marked(1));
    phone.settles();
    assert!(phone.notices.is_unread() && phone.answered == 0);
    // The app ends, and another one begins.
    phone.list = vec![ListedAdd::Readable(elsewhere(FIRST, 'a', "Test Mac"))];
    phone.starts();
    phone.settles();
    assert!(phone.notices.is_unread() && phone.rows().is_empty());
    phone.online = true;
    let at = phone
        .notices
        .wakes_at()
        .expect("it's tried again by itself");
    phone.passes(at - phone.now.steady);
    assert!(!phone.notices.is_unread());
    assert_eq!((phone.answered, phone.rows()), (1, vec![FIRST.to_owned()]));
}

#[test]
fn a_mark_that_comes_during_a_reading_gets_one_of_its_own() {
    let mut phone = Phone::new(Vec::new());
    assert!(matches!(
        phone.orders.back(),
        Some(Order {
            work: Work::ListAdds { .. },
            ..
        })
    ));
    phone.marks = 1;
    phone.hears(Heard::Marked(1));
    phone.settles();
    assert_eq!(phone.log.iter().filter(|line| *line == "list").count(), 2);
    assert_eq!(phone.answered, 1);
}

#[test]
fn the_list_is_read_at_most_every_three_minutes_without_a_reason() {
    let mut phone = one();
    let readings = |phone: &Phone| phone.log.iter().filter(|line| *line == "list").count();
    assert_eq!(readings(&phone), 1);
    for _ in 0..3 {
        phone.passes(50_000);
        phone.hears(Heard::Online);
        phone.settles();
    }
    assert_eq!(readings(&phone), 1);
    phone.passes(30_000);
    phone.hears(Heard::Online);
    phone.settles();
    assert_eq!(readings(&phone), 2);
    phone.hears(Heard::AlertCame);
    phone.settles();
    assert_eq!(readings(&phone), 3);
}

#[test]
fn a_press_takes_it_back_after_a_check() {
    let mut phone = one();
    phone.opens_the_row(FIRST);
    phone.log.clear();
    phone.press(Press::NotMe);
    // Nothing goes out before the press is stored.
    assert!(matches!(
        phone.orders.front(),
        Some(Order {
            work: Work::Remember { .. },
            ..
        })
    ));
    assert_eq!(phone.orders.len(), 1);
    phone.settles();
    assert_eq!(
        phone.log,
        [
            "list".to_owned(),
            format!("question {FIRST}"),
            "check".into(),
            format!("cancel {FIRST}"),
            format!("end pairing {FIRST}"),
            "clear alerts".into(),
        ]
    );
    let (_, page) = phone.notices.shown().expect("the card says it");
    assert_eq!(page.title, Title::Removed);
    assert!(phone.rows().is_empty() && phone.removals().is_empty());
    phone.press(Press::Done);
    phone.settles();
    assert!(phone.card().is_none());
    phone.starts();
    phone.settles();
    assert!(phone.rows().is_empty() && phone.removals().is_empty() && phone.card().is_none());
}

/// Connected Devices on a computer can have such a proof. The text to be signed names it.
#[test]
fn an_addition_that_was_proved_to_be_near_can_be_taken_back() {
    let mut phone = one();
    let view = phone.view(FIRST);
    (view.far, view.same_proved, view.state) = (false, true, AddState::Ready);
    phone.hears(Heard::AlertCame);
    phone.settles();
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.cancelled, [FIRST]);
}

#[test]
fn the_press_survives_the_end_of_the_app_at_each_step() {
    for steps in 1..12 {
        let mut phone = one();
        phone.opens_the_row(FIRST);
        phone.press(Press::NotMe);
        for _ in 0..steps {
            phone.step();
        }
        phone.starts();
        phone.settles();
        assert_eq!(phone.cancelled, [FIRST], "after {steps} steps");
        phone.passes(5_000);
        assert!(
            phone.rows().is_empty() && phone.removals().is_empty(),
            "after {steps} steps"
        );
    }
}

#[test]
fn after_a_restart_nothing_opens_if_the_list_says_that_its_over() {
    let mut phone = one();
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.step();
    phone.view(FIRST).state = AddState::Cancelled;
    phone.starts();
    phone.settles();
    assert!(phone.card().is_none() && phone.removals().is_empty());
    assert!(phone.log.contains(&format!("end pairing {FIRST}")));
    assert!(!phone.log.contains(&"check".to_owned()));
}

#[test]
fn a_signature_that_was_stored_goes_out_again_without_another_check() {
    let mut phone = one();
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    while !phone
        .orders
        .front()
        .is_some_and(|order| matches!(order.work, Work::Cancel { .. }))
    {
        assert!(phone.step());
    }
    phone.starts();
    phone.settles();
    assert_eq!(phone.cancelled, [FIRST]);
    assert!(!phone.log.contains(&"check".to_owned()));
}

#[test]
fn a_stored_signature_that_is_too_old_gets_another_check() {
    let mut phone = one();
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    while !phone
        .orders
        .front()
        .is_some_and(|order| matches!(order.work, Work::Cancel { .. }))
    {
        assert!(phone.step());
    }
    phone.old_challenges = true;
    phone.starts();
    phone.settles();
    assert!(phone.log.contains(&"check".to_owned()));
    assert_eq!(phone.cancelled, [FIRST]);
}

#[test]
fn without_a_network_the_press_waits_and_goes_on_by_itself() {
    let mut phone = one();
    phone.online = false;
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.card().as_deref(), Some(FIRST));
    assert_eq!(phone.note(), Some(Text::Failed(page::Failure::NotReached)));
    phone.press(Press::Done);
    phone.settles();
    assert!(phone.card().is_none());
    assert_eq!(
        (phone.rows(), phone.removals()),
        (vec![FIRST.to_owned()], vec![FIRST.to_owned()])
    );

    phone.starts();
    phone.settles();
    assert!(phone.card().is_none(), "the list wasn't read yet");
    let rows = phone.notices.removals();
    let row = rows
        .first()
        .expect("it's still in the list of the computers");
    assert_eq!(row.page.name, Some("Test Mac".into()));
    assert_eq!(row.page.note, Some(Text::NotRemovedYet));

    phone.online = true;
    phone.hears(Heard::Online);
    phone.settles();
    assert_eq!(phone.cancelled, [FIRST]);
    assert!(phone.removals().is_empty());
}

#[test]
fn a_check_that_was_stopped_leaves_the_row_and_opens_no_other_one() {
    let mut phone = one();
    phone.check = Before::Stops;
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.card().as_deref(), Some(FIRST));
    phone.press(Press::Done);
    phone.settles();
    assert!(phone.card().is_none());
    assert_eq!(phone.removals(), [FIRST]);
    phone.log.clear();
    phone.hears(Heard::Online);
    phone.passes(600_000);
    assert!(phone.card().is_none() && !phone.log.contains(&"check".to_owned()));

    phone.opens_the_row(FIRST);
    assert_eq!(phone.note(), Some(Text::NotRemovedYet));
    phone.check = Before::Passes;
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.cancelled, [FIRST]);
}

#[test]
fn a_computer_that_has_joined_meanwhile_leads_to_its_removal_from_the_account() {
    for joins_during_the_check in [false, true] {
        let mut phone = one();
        phone.opens_the_row(FIRST);
        phone.press(Press::NotMe);
        if joins_during_the_check {
            while !phone.log.contains(&"check".to_owned()) {
                assert!(phone.step());
            }
        }
        phone.view(FIRST).state = AddState::Joined;
        phone.settles();
        assert!(phone.log.contains(&"removal a".to_owned()));
        assert!(phone.card().is_none() && phone.removals().is_empty());
        assert_eq!(phone.rows(), [FIRST], "the person may close that page");

        // The account removes it, and the list goes on saying that it has joined.
        phone.hears(Heard::Devices(BTreeSet::from([device('a'), device('e')])));
        phone.hears(Heard::Devices(BTreeSet::from([device('e')])));
        phone.settles();
        assert!(phone.rows().is_empty());
    }
}

#[test]
fn a_removal_page_that_cant_open_yet_is_tried_again_and_leads_to_the_computers_at_last() {
    let mut phone = one();
    phone.opens = false;
    phone.opens_the_row(FIRST);
    phone.view(FIRST).state = AddState::Joined;
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.card().as_deref(), Some(FIRST));
    // The app is ended in between: the press isn't lost.
    phone.starts();
    phone.settles();
    for _ in 0..10 {
        phone.passes(2_000);
    }
    assert!(phone.log.contains(&"computers".to_owned()));
    assert_eq!(phone.removals(), [FIRST]);
    assert!(phone.log.len() < 20, "{:?}", phone.log);
}

#[test]
fn a_wish_ends_after_a_day_and_the_row_stands_there_again() {
    let mut phone = one();
    phone.check = Before::Stops;
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.settles();
    phone.press(Press::Done);
    phone.settles();
    let at = phone.notices.wakes_at().expect("the day ends");
    assert_eq!(at, phone.now.steady + DAY);
    phone.passes(DAY);
    assert!(phone.removals().is_empty());
    assert_eq!(phone.rows(), [FIRST]);
    phone.starts();
    phone.settles();
    assert!(phone.card().is_none() && phone.removals().is_empty());
}

#[test]
fn two_additions_have_two_rows_and_a_press_counts_for_one() {
    let mut phone = Phone::new(vec![
        elsewhere(SECOND, 'b', "Den"),
        elsewhere(FIRST, 'a', "Test Mac"),
    ]);
    phone.settles();
    assert_eq!(phone.rows(), [SECOND, FIRST]);
    phone.opens_the_row(FIRST);
    phone.hears(Heard::Open(SECOND.into()));
    assert_eq!(phone.card().as_deref(), Some(FIRST), "one card at a time");
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.cancelled, [FIRST]);
    assert_eq!(phone.rows(), [SECOND]);
}

#[test]
fn two_presses_from_before_a_restart_get_one_card_after_the_other() {
    let mut phone = Phone::new(vec![
        elsewhere(SECOND, 'b', "Den"),
        elsewhere(FIRST, 'a', "Test Mac"),
    ]);
    phone.settles();
    phone.check = Before::Stops;
    for request in [FIRST, SECOND] {
        phone.opens_the_row(request);
        phone.press(Press::NotMe);
        phone.settles();
        phone.press(Press::Done);
        phone.settles();
    }
    assert_eq!(phone.removals(), [FIRST, SECOND]);
    phone.check = Before::Passes;
    phone.starts();
    phone.settles();
    assert_eq!(
        (phone.card().as_deref(), phone.cancelled.len()),
        (Some(FIRST), 1)
    );
    phone.press(Press::Done);
    phone.settles();
    assert_eq!(
        (phone.card().as_deref(), phone.cancelled.len()),
        (Some(SECOND), 2)
    );
}

#[test]
fn no_card_and_no_check_opens_over_something_else() {
    let mut phone = one();
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.free = false;
    phone.settles();
    assert!(!phone.log.contains(&"check".to_owned()));
    phone.starts();
    phone.settles();
    assert!(phone.card().is_none() && phone.removals() == [FIRST]);
    phone.free = true;
    phone.hears(Heard::Woke);
    phone.settles();
    assert_eq!(phone.cancelled, [FIRST]);
}

#[test]
fn a_lost_answer_is_found_out_by_the_list() {
    let mut phone = one();
    phone.loses_answers = true;
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.settles();
    for _ in 0..5 {
        phone.passes(2_000);
    }
    assert_eq!(phone.cancelled, [FIRST]);
    assert!(phone.removals().is_empty() && phone.rows().is_empty());
}

#[test]
fn a_phone_without_its_key_says_so() {
    let mut phone = Phone::new(vec![elsewhere(FIRST, 'a', "Test Mac")]);
    phone.has_key = false;
    phone.starts();
    phone.settles();
    assert_eq!(phone.rows(), [FIRST]);
    phone.opens_the_row(FIRST);
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.note(), Some(Text::Failed(page::Failure::NoKey)));
}

#[test]
fn a_full_storage_sends_nothing_and_says_so() {
    let mut phone = one();
    phone.disk_is_full = true;
    phone.opens_the_row(FIRST);
    phone.log.clear();
    phone.press(Press::NotMe);
    phone.settles();
    assert_eq!(phone.note(), Some(Text::Failed(page::Failure::NotReached)));
    assert!(phone.log.is_empty());
    phone.disk_is_full = false;
    phone.passes(2_000);
    assert_eq!(phone.cancelled, [FIRST]);
}

#[test]
fn a_tapped_alert_opens_the_card_of_a_single_row() {
    for (views, opens) in [
        (vec![], None),
        (vec![elsewhere(FIRST, 'a', "Test Mac")], Some(FIRST)),
        (
            vec![
                elsewhere(FIRST, 'a', "Test Mac"),
                elsewhere(SECOND, 'b', "Den"),
            ],
            None,
        ),
    ] {
        let mut phone = Phone::new(Vec::new());
        phone.settles();
        phone.list = views.into_iter().map(ListedAdd::Readable).collect();
        phone.hears(Heard::AlertTapped);
        phone.settles();
        assert_eq!(phone.card().as_deref(), opens);
    }
}

#[test]
fn removing_a_computer_that_hasnt_joined_takes_its_approval_back_too() {
    let watched = Watched {
        request: FIRST.into(),
        name: "studio".into(),
    };
    for is_listed in [true, false] {
        for restarts in [false, true] {
            let mut phone = Phone::new(Vec::new());
            let mut view = elsewhere(FIRST, 'a', "Test Mac");
            view.approver_device_id = phone.own().device_id;
            phone.settles();
            phone.list = vec![ListedAdd::Readable(view)];
            if is_listed {
                phone.hears(Heard::AlertCame);
                phone.settles();
            }
            assert!(phone.rows().is_empty(), "it was allowed here");
            let wish = phone.notices.wish(phone.now, &device('a'), Some(&watched));
            let (request, content) = wish.expect("it can still be taken back");
            phone.kept.insert(request.clone(), content.clone());
            if restarts {
                phone.starts();
            } else {
                phone.hears(Heard::Wished(request, content));
                assert_eq!(phone.card().as_deref(), Some(FIRST));
            }
            phone.settles();
            assert_eq!(phone.cancelled, [FIRST]);
        }
    }
}

#[test]
fn removing_a_computer_that_has_joined_stays_what_it_is() {
    let watched = Watched {
        request: FIRST.into(),
        name: "studio".into(),
    };
    for state in [AddState::Joined, AddState::Cancelled] {
        let mut phone = one();
        phone.view(FIRST).state = state;
        phone.hears(Heard::AlertCame);
        phone.settles();
        let wish = phone.notices.wish(phone.now, &device('a'), Some(&watched));
        assert!(wish.is_none());
    }
    let phone = one();
    assert!(phone.notices.wish(phone.now, &device('c'), None).is_none());
}

#[test]
fn nothing_about_an_addition_is_kept_longer_than_the_list_can_have_it() {
    let mut phone = one();
    phone.opens_the_row(FIRST);
    phone.press(Press::Done);
    phone.settles();
    phone.list.clear();
    for day in 1..=8 {
        assert!(phone.kept.contains_key(FIRST), "day {day}");
        phone.passes(DAY);
        phone.hears(Heard::Online);
        phone.settles();
    }
    assert!(phone.kept.is_empty());
}

/// The person, the network, the other devices and the end of the app, in any order.
#[test]
fn what_must_hold_holds_in_a_random_world() {
    for seed in 1..=150_u64 {
        let mut random = Random(seed);
        let mut phone = Phone::new(vec![
            elsewhere(SECOND, 'b', "Den"),
            elsewhere(FIRST, 'a', "Test Mac"),
        ]);
        let mut pressed: BTreeSet<String> = BTreeSet::new();
        let mut ever: BTreeSet<String> = BTreeSet::new();
        // The presses since the last start.
        let mut here: BTreeSet<String> = BTreeSet::new();
        let mut pressed_at = phone.now.wall;
        for turn in 0..160 {
            match random.next(20) {
                0..=8 => {
                    if random.next(12) == 0 && !phone.orders.is_empty() {
                        // The order is carried out, and the app ends before it hears of it.
                        let order = phone.orders.pop_front().expect("there is one");
                        let _ = phone.answers(order.work);
                        phone.starts();
                        here.clear();
                    } else {
                        phone.step();
                    }
                }
                9 => {
                    phone.starts();
                    here.clear();
                }
                10 => phone.online = random.next(4) != 0,
                11 => phone.hears(Heard::Online),
                12 => {
                    phone.check = if random.next(2) == 0 {
                        Before::Passes
                    } else {
                        Before::Stops
                    };
                }
                13 => {
                    phone.loses_answers = random.next(3) == 0;
                    phone.old_challenges = random.next(4) == 0;
                }
                14 => phone.free = random.next(3) != 0,
                15 => {
                    let request = if random.next(2) == 0 { FIRST } else { SECOND };
                    if phone.card().is_none() {
                        phone.hears(Heard::Open(request.into()));
                    }
                }
                16 => {
                    let stands = phone.notices.shown().and_then(|(request, page)| {
                        let main = page.main.filter(|main| main.works)?;
                        (main.press == Press::NotMe).then(|| (request.to_owned(), main.key))
                    });
                    if let Some((request, key)) = stands {
                        phone.hears(Heard::Pressed(key));
                        here.insert(request.clone());
                        pressed.insert(request);
                        ever.clone_from(&(&ever | &pressed));
                        pressed_at = phone.now.wall;
                    }
                }
                17 => {
                    if let Some(request) = phone.card() {
                        phone.hears(Heard::Closed);
                        let waits = phone.view(&request).state == AddState::Waiting;
                        if waits && !phone.removals().contains(&request) {
                            assert!(
                                !here.contains(&request),
                                "the press is lost: {seed}, {turn}"
                            );
                            // It was cut off before it was stored, and the person has closed the card by now.
                            pressed.remove(&request);
                        }
                    }
                }
                18 if random.next(6) == 0 => {
                    let request = if random.next(2) == 0 { FIRST } else { SECOND };
                    let view = phone.view(request);
                    if view.state == AddState::Waiting {
                        view.state = AddState::Joined;
                    }
                }
                _ => {
                    let ms = 200 + random.next(40_000);
                    phone.now.steady += ms;
                    phone.now.wall += ms;
                    phone.hears(Heard::Woke);
                }
            }
            let at = format!("seed {seed}, turn {turn}");
            for request in &phone.cancelled {
                assert!(ever.contains(request), "nobody has pressed there: {at}");
            }
        }

        // Everything works again, and the person passes each check.
        phone.orders.clear();
        (phone.online, phone.free, phone.opens) = (true, true, true);
        (phone.loses_answers, phone.old_challenges) = (false, false);
        phone.check = Before::Passes;
        phone.starts();
        for _ in 0..40 {
            phone.passes(3_000);
            // What the person hasn't pressed yet stays open to them.
            let is_settled = phone
                .notices
                .shown()
                .is_some_and(|(_, page)| page.main.is_some_and(|main| main.press == Press::Done));
            if is_settled {
                phone.press(Press::Done);
            }
        }
        assert!(phone.now.wall < pressed_at + DAY);
        for request in &pressed {
            let state = phone.view(request).state;
            let stands = phone.rows().contains(request);
            // The end of the app can cut a press off before it's stored. Then the row stands there as before.
            let is_settled = matches!(state, AddState::Cancelled | AddState::Joined);
            assert!(is_settled || stands, "seed {seed}: {request} is {state:?}");
        }
        assert!(phone.removals().is_empty(), "seed {seed}");
    }
}
