//! What the core promises to every page that it doesn't know. The features here do what a test tells them, and write down what they
//! hear.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};

use phone_core::phone_feature::{
    AllTold, AndroidEnd, AskAndroid, BoardTrouble, Boxed, Call, Change, CheckFor, Checked,
    Creature, Event, Facts, Failure, Feature, Fetched, Found, GoTo, Heard as HeardOfHire, HireNow,
    HireRequest, Key, Lane, MayUse, NotOwed, Now, Number, Offer, Offers, Order as Does,
    Owed as Small, OwedThere, PageNumber, Parcel, Portrait, PortraitSize, ResetState, SavedReset,
    SawNotices, Sentence, Session, SignEnd, SigningHere, Stage, Standing, Tap, TapEnd, Technical,
    Told, ToldKind, Waits, Whose, WipedBytes,
};
use phone_core::{
    Announced, Answer, Batch, ChangeEnd, ChangeNumber, ChatOrder, ChatRefusal, ChatReport,
    CommandId, ComputerKey, Computers, Config, Content, DemoKeys, Driver, End, Given, Kind, LinkId,
    Millis, Note, OnFeature, OnLeaving, Order, Outside, Prompt, Refusal, Report, Reports, Said,
    SessionId, Signal, Stepped, View, WatchEnd,
};
use serde_json::{Value, json};

use crate::computer::{Computer, Service, service_of};
use crate::entrance::{is_member, joined, names_of_the_phone};
use crate::paintings::Brush;
use crate::screens::Screens;
use crate::support::{Folder, Random, SECOND, TestClock, cases};
use crate::truth::{Truth, key_of};
use crate::world::member_of;

mod content_reporting;
mod linked_services;
mod mail;
mod makeup;
mod tap_signing;
mod the_panel;

/// What the person does on a page here: they have the feature order this.
type Orders = Vec<Does<&'static str, &'static str>>;
type Heard = Event<&'static str, Orders>;

/// What a feature has heard, and when it wants to be woken.
#[derive(Default)]
struct Diary {
    heard: Vec<Heard>,
    facts: Arc<Facts>,
    wake_at: Option<Millis>,
    waits: Arc<[Waits<&'static str>]>,
    /// What it orders with the first event of all.
    at_first: Orders,
    invalidated_tap: Option<Number>,
    dispatch_checks: Vec<Number>,
}

type Diaries = Arc<[Mutex<Diary>; 2]>;

struct Puppet<const AT: usize>(Diaries);

const NAMES: [&str; 2] = ["one", "two"];

impl<const AT: usize> Feature for Puppet<AT> {
    const NAME: &'static str = NAMES[AT];
    const CHANGES: &'static [(&'static str, &'static str)] =
        &[("prefrontal", "rooms.adjourn"), ("entorhinal", "register")];
    const KEEPS: usize = 40;
    const LASTS: usize = 1_000;
    const FETCHES: bool = true;
    const SEALS: bool = true;
    const TELLS: &'static [ToldKind] = match AT {
        0 => &[ToldKind::Asks],
        _ => &[ToldKind::Technical],
    };
    type Open = &'static str;
    type Input = Orders;
    type Page = &'static str;

    // The tests make theirs with a diary.
    fn new(_: phone_core::phone_feature::Random) -> Self {
        Self(Diaries::default())
    }

    fn hears(&mut self, event: Heard, facts: &Arc<Facts>, _: Now) -> Orders {
        let mut diary = self.0[AT].lock().expect("nobody panics with it");
        diary.facts = facts.clone();
        let orders = match &event {
            Event::Input(_, orders) => orders.clone(),
            Event::Frame(_, body) if body.as_slice() == b"first tap is stale" => {
                diary.invalidated_tap = Some(FIRST_QUEUED_TAP);
                Vec::new()
            }
            _ => std::mem::take(&mut diary.at_first),
        };
        if !matches!(event, Event::Facts | Event::Input(..)) {
            diary.heard.push(event);
        }
        orders
    }

    fn may_dispatch(&self, number: Number) -> bool {
        let mut diary = self.0[AT].lock().expect("nobody panics with it");
        diary.dispatch_checks.push(number);
        diary.invalidated_tap != Some(number)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.0[AT].lock().expect("nobody panics with it").wake_at
    }

    fn waits(&self) -> Arc<[Waits<&'static str>]> {
        let diary = self.0[AT].lock().expect("nobody panics with it");
        diary.waits.clone()
    }

    fn of_a_card(kind: &str, computer: &ComputerKey, card: &str) -> Option<&'static str> {
        (AT == 1 && kind == "vault_recovery_passkey")
            .then(|| &*format!("{card} at {computer}").leak())
    }
}

/// What the driver has got, and the sessions that it has made.
#[derive(Default)]
struct AtDriver {
    reports: Option<Reports>,
    orders: Vec<Order>,
    links: Vec<(ComputerKey, LinkId, u64)>,
    sessions: u64,
    /// This one is switched off, so it gets no session.
    is_off: Option<ComputerKey>,
    /// The test itself says what a computer offers. Else each says right behind its session that nothing more comes, as every driver
    /// does sooner or later.
    is_quiet: bool,
    /// The computers don't offer their open rooms to this phone, though the list still names them.
    keeps_its_rooms: bool,
    /// The computers, when they answer to what the lists ask. Else they say nothing.
    computers: Option<(Truth, Vec<Computer>)>,
}

struct Toy(Arc<Mutex<AtDriver>>);

impl Driver for Toy {
    fn take(&mut self, order: Order) {
        let mut at = self.0.lock().expect("nobody panics with it");
        if let Order::Connect { link, computer } = &order {
            at.links.push((computer.clone(), *link, 0));
            at.has_a_session(computer);
        }
        let answers = at.answers(&order);
        for report in answers {
            at.says(report);
        }
        at.orders.push(order);
    }
}

impl AtDriver {
    fn says(&self, report: Report) {
        self.reports.as_ref().expect("there is one").send(report);
    }

    /// What the computers say at once to what isn't of a feature.
    fn answers(&mut self, order: &Order) -> Vec<Report> {
        if let Order::PrepareLeave(review) = order {
            return vec![Report::LeavePrepared(*review, Ok(false))];
        }
        let Some((truth, computers)) = &mut self.computers else {
            return Vec::new();
        };
        let named = |key: &ComputerKey| (0..2).find(|at| key_of(*at) == key.as_str());
        let links = &self.links;
        let of = |session: &SessionId| links.iter().find(|its| its.2 == session.0);
        let of = |session| of(session).and_then(|(key, ..)| named(key));
        let is_kept = |call| self.keeps_its_rooms && service_of(call).0 == Service::Room;
        match order {
            Order::OpenWatch { watch, call, .. } if is_kept(call) => {
                vec![Report::WatchEnded(*watch, WatchEnd::NotAllowed)]
            }
            Order::Read { reading, calls, .. } if calls.iter().any(is_kept) => {
                vec![Report::Refused(
                    *reading,
                    Refusal::NotAllowed,
                    String::new(),
                    None,
                )]
            }
            Order::OpenWatch {
                watch,
                session,
                call,
            } => {
                let at = of(session).expect("a session that is there");
                let notices = computers[at].open_watch(*watch, call, truth).into_iter();
                notices.map(|body| Report::Notice(*watch, body)).collect()
            }
            Order::Read {
                reading,
                session,
                calls,
                ..
            } => {
                let at = of(session).expect("a session that is there");
                let bodies = calls.iter().map(|call| computers[at].read(call, truth));
                vec![Report::Answered(*reading, bodies.collect())]
            }
            Order::Look {
                look,
                computer,
                call,
                ..
            } => {
                let at = named(computer).expect("it's paired");
                vec![Report::Looked(*look, Some(truth.looked_at(at, call)), None)]
            }
            Order::Check(link) => vec![Report::LinkAlive(*link)],
            _ => Vec::new(),
        }
    }

    fn has_a_session(&mut self, computer: &ComputerKey) {
        if self.is_off.as_ref() == Some(computer) {
            return;
        }
        self.sessions += 1;
        let session = self.sessions;
        let its = self.links.iter_mut().rev().find(|its| its.0 == *computer);
        let its = its.expect("it's linked");
        its.2 = session;
        let link = its.1;
        self.says(Report::SessionUp(link, SessionId(session)));
        if !self.is_quiet {
            let settled = Announced {
                offers: Offers::new([], true),
                ..Announced::default()
            };
            self.says(Report::Offers(SessionId(session), settled));
        }
    }
}

struct Scene {
    core: Option<Stepped>,
    screens: Screens,
    clock: Arc<TestClock>,
    folder: Folder,
    diaries: Diaries,
    driver: Arc<Mutex<AtDriver>>,
    notes: Arc<Mutex<Vec<Note>>>,
    /// What the screens have got of the pages, since somebody looked.
    pages: Vec<(PageNumber, Option<&'static str>, bool)>,
    registered: fn() -> Vec<Boxed>,
    registered_pages: BTreeMap<&'static str, phone_all::Page>,
    brush: Arc<Brush>,
    went: Vec<GoTo>,
    /// Which computer is switched off, from the next start of the app on.
    is_off: Option<usize>,
    /// What the first feature orders with its first event, at the next start of the app.
    at_first: Orders,
    /// The features that have opened their page by themselves, and with what.
    called: Vec<(&'static str, &'static str)>,
}

impl Scene {
    /// With computers that answer to the lists. The first one has a Fonso.
    fn with_a_fonso() -> Self {
        let mut truth = Truth::default();
        truth.paints = true;
        truth.hire(0);
        let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
        Self::with(Some((truth, computers)))
    }

    fn new() -> Self {
        Self::with(None)
    }

    fn with(mut computers: Option<(Truth, Vec<Computer>)>) -> Self {
        let folder = Folder::new();
        is_member(folder.path(), &member_of(0..2));
        if let Some((truth, _)) = &mut computers {
            (truth.asked.own_device, truth.guards.own_id) = names_of_the_phone(folder.path());
        }
        let mut scene = Self {
            core: None,
            screens: Screens::default(),
            clock: TestClock::new(),
            folder,
            diaries: Arc::default(),
            driver: Arc::default(),
            notes: Arc::default(),
            pages: Vec::new(),
            registered: Vec::new,
            registered_pages: BTreeMap::new(),
            brush: Arc::default(),
            went: Vec::new(),
            is_off: None,
            at_first: Vec::new(),
            called: Vec::new(),
        };
        scene.begins(computers);
        scene
    }

    /// The app ends, if there is one, and starts.
    fn starts(&mut self) {
        self.begins(None);
    }

    fn begins(&mut self, computers: Option<(Truth, Vec<Computer>)>) {
        self.begins_with_version(computers, "1.0");
    }

    fn begins_with_version(&mut self, computers: Option<(Truth, Vec<Computer>)>, version: &str) {
        self.core = None;
        self.screens = Screens::default();
        self.diaries = Arc::default();
        self.diary(0).at_first = std::mem::take(&mut self.at_first);
        self.driver = Arc::default();
        self.driver().computers = computers;
        self.driver().is_off = self.is_off.map(|at| key_of(at).into());
        let path = self.folder.path();
        let config = Config {
            starts: 1,
            phone: phone_core::phone_join::GivenNames::default(),
            computers: Computers::Real,
            folder: path.into(),
            cache_folder: path.join("cache"),
            files_folder: path.join("outgoing"),
            voice_folder: path.join("voice"),
            has_microphone: true,
            sizes: crate::paintings::SIZES,
            app_version: version.into(),
            fresh_cache: false,
            front: true,
            view: View::Home,
            network: Some(phone_core::PhoneNetwork::default()),
            seed: 1,
            on_screen: Vec::new(),
            open: None,
            decimal_mark: phone_core::phone_question::DecimalMark::Point,
        };
        let (at_driver, diaries) = (self.driver.clone(), self.diaries.clone());
        let notes = self.notes.clone();
        let registered = self.registered;
        let outside = Outside {
            demo_keys: DemoKeys::default(),
            clock: self.clock.clone(),
            driver: Box::new(move |reports, _| {
                reports.send(joined());
                at_driver.lock().expect("nobody panics with it").reports = Some(reports);
                Box::new(Toy(at_driver.clone()))
            }),
            recorder: phone_core::recorder(&config.cache_folder, self.clock.clone()),
            alerts: Arc::new(phone_core::phone_alerts::Alerts::new(
                &path.join("alerts"),
                "1.0",
            )),
            record: Arc::new(move |note| notes.lock().expect("nobody panics with it").push(note)),
            features: Arc::new(move || {
                vec![
                    Boxed::new(Puppet::<0>(diaries.clone())),
                    Boxed::new(Puppet::<1>(diaries.clone())),
                ]
                .into_iter()
                .chain(registered())
                .collect()
            }),
            removes_computers: false,
        };
        self.core = Some(Stepped::open(config, outside, self.brush.clone()));
        self.settle();
        assert!(!self.facts().computers.is_empty(), "it has started");
    }

    fn core(&mut self) -> &mut Stepped {
        self.core.as_mut().expect("the app runs")
    }

    /// Until nothing waits any more.
    fn settle(&mut self) {
        for _ in 0..10_000 {
            let core = self.core.as_mut().expect("the app runs");
            let worked = core.turn() | core.store() | core.draw();
            while let Some(given) = core.next(None) {
                match given {
                    Given::Batch(Batch {
                        view,
                        content:
                            Content::Feature {
                                number,
                                page,
                                is_over,
                            },
                        ..
                    }) => match view {
                        View::Feature("one" | "two") => {
                            let page = page.map(|page| page.open().expect("it's a word"));
                            self.pages.push((number, page, is_over));
                        }
                        View::Feature(name) => {
                            if is_over {
                                self.registered_pages.remove(name);
                            } else if let Some(page) = page {
                                let page =
                                    phone_all::Page::of(name, page).expect("a registered page");
                                self.registered_pages.insert(name, page);
                            }
                        }
                        other => panic!("a feature page in {other:?}"),
                    },
                    Given::GoTo(place) => self.went.push(place),
                    Given::Opens { feature, what } => {
                        self.called
                            .push((feature, what.open().expect("it's a word")));
                    }
                    Given::Stopped { why, .. } => panic!("the core has stopped: {why}"),
                    Given::StartOver => {
                        // Android discards all views of the old account along with their core.
                        self.registered_pages.clear();
                        self.core = None;
                        return;
                    }
                    given => {
                        if let Some(answer) = self.screens.take(given) {
                            core.command(answer);
                        }
                    }
                }
            }
            if !worked {
                return;
            }
        }
        panic!("the core never comes to rest");
    }

    fn command(&mut self, kind: Kind, computer: Option<usize>) -> CommandId {
        let mut command = self.screens.new_command(kind);
        command.computer = computer.map(|at| key_of(at).into());
        let id = command.id;
        self.core().command(command);
        self.settle();
        id
    }

    fn remove_phone(&mut self) -> u64 {
        self.command(Kind::Leave(OnLeaving::Ask), None);
        let Some(phone_core::LeavingStep::Reviewed { review, .. }) = self
            .screens
            .app
            .as_ref()
            .and_then(|app| app.leaving.as_ref())
            .map(|facts| &facts.step)
        else {
            panic!("expected a reviewed removal");
        };
        let review = *review;
        let command = self.command(Kind::RemovePhone(review), None);
        assert_eq!(self.screens.ends.get(&command), Some(&End::Done));
        review
    }

    fn open(&mut self, feature: usize) -> PageNumber {
        let what = Parcel::new("whose");
        let feature = NAMES[feature];
        let page = self.command(Kind::Feature(OnFeature::Open { feature, what }), None);
        assert_eq!(self.screens.ends[&page], End::Done);
        page
    }

    fn close(&mut self, page: PageNumber) {
        self.command(Kind::Feature(OnFeature::Close(page)), None);
    }

    fn on_top(&mut self, page: Option<PageNumber>) {
        self.command(Kind::Feature(OnFeature::OnTop(page)), None);
    }

    /// The feature of this page orders this.
    fn orders(&mut self, page: PageNumber, orders: Orders) {
        let input = OnFeature::Input(page, Parcel::new(orders));
        self.command(Kind::Feature(input), None);
    }

    fn diary(&self, feature: usize) -> MutexGuard<'_, Diary> {
        self.diaries[feature].lock().expect("nobody panics with it")
    }

    fn heard(&self, feature: usize) -> Vec<Heard> {
        std::mem::take(&mut self.diary(feature).heard)
    }

    fn facts(&self) -> Arc<Facts> {
        self.diary(0).facts.clone()
    }

    fn session(&self, at: usize) -> Session {
        let facts = self.facts();
        let its = facts.computer_with_key(&key_of(at).into());
        its.expect("it's paired").session.expect("it answers")
    }

    fn driver(&self) -> MutexGuard<'_, AtDriver> {
        self.driver.lock().expect("nobody panics with it")
    }

    fn says(&mut self, report: Report) {
        self.driver().says(report);
        self.settle();
    }

    fn link(&self, at: usize) -> LinkId {
        let key = ComputerKey::from(key_of(at));
        let driver = self.driver();
        let its = driver.links.iter().rev().find(|its| its.0 == key);
        its.expect("it's linked").1
    }

    /// What has gone out for features since the last call.
    fn asked(&self) -> Vec<ChatOrder> {
        let orders = std::mem::take(&mut self.driver().orders).into_iter();
        let its = orders.filter_map(|order| match order {
            Order::Feature(order) => Some(order),
            _ => None,
        });
        its.collect()
    }

    /// The computers do every change that has gone out, until there's none any more. Says which.
    fn computers_do_the_changes(&mut self) -> Vec<(usize, &'static str)> {
        let mut done = Vec::new();
        loop {
            let mut driver = self.driver();
            let orders = std::mem::take(&mut driver.orders);
            let (truth, _) = driver.computers.as_mut().expect("computers that answer");
            let mut ends = Vec::new();
            for order in orders {
                if let Order::Change {
                    change,
                    computer,
                    call,
                    ..
                } = order
                {
                    let at = (0..2).find(|at| key_of(*at) == computer.as_str());
                    let at = at.expect("it's paired");
                    done.push((at, call.operation));
                    ends.push((change, ChangeEnd::Ran(truth.change_at(at, &call))));
                }
            }
            drop(driver);
            if ends.is_empty() {
                return done;
            }
            for (change, end) in ends {
                self.says(Report::ChangeEnded(change, end));
            }
        }
    }

    /// The changes that have gone out since the last call.
    /// What has gone out of hires since the last call.
    fn hired(&self) -> Vec<(ChangeNumber, String)> {
        let its = self.changed().into_iter();
        let its = its.filter(|(_, params, _)| params.contains("request_key"));
        its.map(|(change, params, _)| (change, params)).collect()
    }

    fn hires(&self) -> Vec<(String, HireNow)> {
        let facts = self.facts();
        let all = facts.hires.as_ref().expect("the last ones are known");
        let its = all.iter().map(|its| (its.key.to_string(), its.now.clone()));
        its.collect()
    }

    fn changed(&self) -> Vec<(ChangeNumber, String, Millis)> {
        let orders = std::mem::take(&mut self.driver().orders).into_iter();
        let its = orders.filter_map(|order| match order {
            Order::Change {
                change, call, time, ..
            } => Some((change, call.params, time)),
            _ => None,
        });
        its.collect()
    }
}

fn call(operation: &'static str) -> Call {
    Call {
        service: "prefrontal",
        operation,
        params: r#"{"b":1,  "a":2}"#.to_owned(),
    }
}

fn ask(number: u64, session: Session) -> Does<&'static str, &'static str> {
    Does::Ask {
        number: Number(number),
        session,
        call: call("rooms.list_for_user"),
        patience: 10 * SECOND,
    }
}

fn watch(number: u64, session: Session) -> Does<&'static str, &'static str> {
    Does::Watch {
        number: Number(number),
        session,
        call: call("rooms.watch_for_user"),
    }
}

fn tap(
    number: u64,
    scene: &Scene,
    at: usize,
    until: Option<Millis>,
) -> Does<&'static str, &'static str> {
    let facts = scene.facts();
    let its = facts.computer_with_key(&key_of(at).into());
    Does::Tap(Tap {
        number: Number(number),
        computer: its.expect("it's paired").id,
        change: Change::Call {
            expects: &[],
            call: call("rooms.adjourn"),
            lane: Lane::Free,
            check: Some(60 * SECOND),
        },
        until,
    })
}

fn sign(number: u64) -> Does<&'static str, &'static str> {
    Does::Sign {
        number: Number(number),
        bytes: b"exactly this".to_vec(),
        sentence: Sentence::ItsYou,
    }
}

fn answered(order: &ChatOrder, result: Result<Vec<u8>, ChatRefusal>) -> Report {
    match order {
        ChatOrder::Call { number, .. } => Report::Feature(ChatReport::Answered(*number, result)),
        other => panic!("that's no question: {other:?}"),
    }
}

/// The screen gets the newest page and none of a page that was left, and a feature hears nothing of one that isn't open.
#[test]
fn a_page_has_its_number_until_it_is_closed() {
    let mut scene = Scene::new();
    let first = scene.open(0);
    assert_eq!(scene.heard(0), [Event::Opened(first, "whose")]);
    scene.orders(
        first,
        vec![Does::Shows(first, "old"), Does::Shows(first, "new")],
    );
    assert_eq!(
        std::mem::take(&mut scene.pages),
        [(first, Some("new"), false)]
    );
    // One of another feature closes nothing.
    let other = scene.open(1);
    assert_eq!(scene.heard(0), []);
    let second = scene.open(0);
    let heard = [Event::Closed(first), Event::Opened(second, "whose")];
    assert_eq!(scene.heard(0), heard);
    scene.orders(first, vec![Does::Shows(second, "for nobody")]);
    scene.close(first);
    scene.orders(second, vec![Does::Shows(first, "of the last one")]);
    assert_eq!(scene.pages, []);
    assert_eq!(scene.heard(0), []);
    scene.orders(second, vec![Does::Ends(second, Some("gone"))]);
    assert_eq!(
        std::mem::take(&mut scene.pages),
        [(second, Some("gone"), true)]
    );
    assert_eq!(scene.heard(0), [Event::Closed(second)]);
    scene.close(second);
    scene.close(other);
    assert_eq!(scene.heard(0), []);
    assert_eq!(
        scene.heard(1),
        [Event::Opened(other, "whose"), Event::Closed(other)]
    );
}

#[test]
fn a_question_has_one_end_and_the_facts_come_before_that_of_a_session() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let session = scene.session(0);
    scene.heard(0);
    scene.asked();
    scene.orders(
        page,
        vec![
            ask(1, session),
            ask(2, session),
            watch(3, session),
            ask(4, session),
        ],
    );
    let out = scene.asked();
    assert_eq!(out.len(), 4);
    let refusal = ChatRefusal::Service {
        code: "busy".into(),
        message: "not now".into(),
        detail: Some(serde_json::json!({"a": 1})),
    };
    let answer = out
        .iter()
        .find(|order| matches!(order, ChatOrder::Call { .. }));
    let answer = answer.expect("a question has gone out").clone();
    scene.says(answered(&answer, Err(refusal)));
    scene.says(answered(&answer, Ok(b"twice".to_vec())));
    let refused = Failure::Refused {
        code: "busy".into(),
        detail: Some(br#"{"a":1}"#.to_vec()),
        message: Some("not now".into()),
    };
    assert_eq!(scene.heard(0), [Event::Answered(Number(1), Err(refused))]);
    scene.orders(page, vec![Does::Forget(Number(2))]);
    assert!(matches!(scene.asked()[..], [ChatOrder::Forget(_)]));

    let link = scene.link(0);
    scene.says(Report::SessionDown(link));
    let its = |facts: &Facts| {
        facts
            .computer_with_key(&key_of(0).into())
            .map(|its| its.session)
    };
    assert_eq!(its(&scene.facts()), Some(None));
    let lost = || Err(Failure::Lost);
    let mut heard = scene.heard(0);
    heard.sort_by_key(|event| format!("{event:?}"));
    let ends = [
        Event::Answered(Number(4), lost()),
        Event::WatchEnded(Number(3), Err(Failure::Lost)),
    ];
    assert_eq!(heard, ends);
    // Too late: nothing leaves, and it ends all the same.
    scene.orders(page, vec![ask(5, session)]);
    assert_eq!(scene.asked(), []);
    assert_eq!(scene.heard(0), [Event::Answered(Number(5), lost())]);
}

/// The core's own view stays the chat when a feature opens its page over it, such as the list of the sign-ins. Only the small panel beside the
/// message field leaves the newest words in sight.
#[test]
fn a_chat_under_the_page_of_a_feature_isnt_what_the_person_looks_at() {
    let mut scene = Scene::new();
    scene.registered = the_panel::its_pages;
    scene.starts();
    scene.driver().is_quiet = true;
    scene.driver().has_a_session(&key_of(0).into());
    scene.settle();
    let announced = Announced {
        offers: Offers::new([("cingulate", "presence.report")], true),
        ..Announced::default()
    };
    scene.says(Report::Offers(SessionId(scene.session(0)), announced));
    let chat = phone_core::OpenChat {
        fonso: "ada".into(),
        aim: phone_core::phone_chat::Aim::Usual,
    };
    scene.command(Kind::Open(phone_core::OpenPage::Chat(chat)), None);
    // What has gone out half a second later. The computer takes everything.
    let said = |scene: &mut Scene| -> Option<Value> {
        scene.clock.advance(SECOND / 2);
        scene.settle();
        let (change, params, _) = scene.changed().pop()?;
        let taken = ChangeEnd::Ran(Said::Body(b"{}".to_vec()));
        scene.says(Report::ChangeEnded(change, taken));
        let params: Value = serde_json::from_str(&params).expect("it's JSON");
        Some(params["focus"].clone())
    };
    // The first word was about the page before.
    let first = scene.changed().pop().expect("at once with the session");
    let taken = ChangeEnd::Ran(Said::Body(b"{}".to_vec()));
    scene.says(Report::ChangeEnded(first.0, taken));
    assert_eq!(said(&mut scene), Some(json!(["ada"])));
    let page = scene.open(0);
    scene.on_top(Some(page));
    assert_eq!(said(&mut scene), Some(Value::Null));
    scene.close(page);
    assert_eq!(said(&mut scene), Some(json!(["ada"])));
    assert_eq!(said(&mut scene), None);
    let [.., panel] = the_panel::opens(&mut scene, "ada");
    assert_eq!(said(&mut scene), None, "the chat is still in sight");
    // Something else over the panel hides both.
    let page = scene.open(0);
    scene.on_top(Some(page));
    assert_eq!(said(&mut scene), Some(Value::Null));
    scene.close(page);
    scene.on_top(Some(panel));
    assert_eq!(said(&mut scene), Some(json!(["ada"])));
}

#[test]
fn what_a_computer_offers_ends_with_its_session() {
    let mut scene = Scene::new();
    let offer = |scene: &Scene| {
        let facts = scene.facts();
        let its = facts.computer_with_key(&key_of(0).into());
        its.expect("it's paired").offers.of("aft", "shells.watch")
    };
    scene.driver().is_quiet = true;
    scene.driver().has_a_session(&key_of(0).into());
    scene.settle();
    assert_eq!(offer(&scene), Offer::NotKnownYet);
    let session = SessionId(scene.session(0));
    scene.says(Report::Offers(
        session,
        Announced {
            offers: Offers::new([("aft", "shells.watch")], true),
            reviews_presence: true,
            marks_presence: true,
            words_presence: true,
            is_quantum_safe: false,
        },
    ));
    assert_eq!(offer(&scene), Offer::Yes);
    let announces = |scene: &Scene| {
        let facts = scene.facts();
        let its = facts.computer_with_key(&key_of(0).into());
        its.map(|its| (its.reviews_presence, its.marks_presence, its.words_presence))
    };
    assert_eq!(announces(&scene), Some((true, true, true)));
    scene.driver().has_a_session(&key_of(0).into());
    scene.settle();
    assert_eq!(offer(&scene), Offer::NotKnownYet);
    assert_eq!(announces(&scene), Some((false, false, false)));
}

#[test]
fn vault_hold_is_read_again_after_an_offer_change_or_a_retry() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let studio = ComputerKey::from(key_of(0));
    let session = SessionId(scene.session(0));
    let reads = |scene: &Scene| {
        std::mem::take(&mut scene.driver().orders)
            .into_iter()
            .filter_map(|order| match order {
                Order::Read {
                    reading,
                    session,
                    calls,
                    ..
                } if calls
                    .iter()
                    .any(|call| service_of(call).0 == Service::OwnProof) =>
                {
                    Some((session, reading))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let tell = |scene: &mut Scene, reading, held| {
        let body = if held {
            json!({"state": "none", "vault_held": true})
        } else {
            json!({"state": "none"})
        };
        scene.says(Report::Answered(
            reading,
            vec![serde_json::to_vec(&body).unwrap()],
        ));
    };
    let held = |scene: &Scene| {
        scene
            .facts()
            .computers
            .iter()
            .filter(|its| its.vault_held)
            .map(|its| its.key.clone())
            .collect::<Vec<_>>()
    };
    let initial = reads(&scene);
    let initial = initial
        .into_iter()
        .find(|(its, _)| *its == session)
        .expect("initial own-proof read");
    tell(&mut scene, initial.1, true);
    assert_eq!(held(&scene), std::slice::from_ref(&studio));
    assert!(scene.screens.app.as_ref().unwrap().has_vault_hold);

    scene.orders(page, vec![Does::ReadVaultHold(page, studio.clone())]);
    scene.clock.advance(2 * SECOND);
    scene.settle();
    let retry = reads(&scene);
    assert_eq!(
        retry
            .iter()
            .map(|(session, _)| *session)
            .collect::<Vec<_>>(),
        [session]
    );
    tell(&mut scene, retry[0].1, true);

    scene.says(Report::Offers(
        session,
        Announced {
            offers: Offers::new([], true).with_vault_operation(true),
            ..Announced::default()
        },
    ));
    assert!(
        held(&scene).is_empty(),
        "the catalog is newer than the held answer"
    );
    assert!(!scene.screens.app.as_ref().unwrap().has_vault_hold);
    scene.clock.advance(2 * SECOND);
    scene.settle();
    let next = reads(&scene);
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].0, session);
    tell(&mut scene, next[0].1, false);

    scene.says(Report::Offers(
        session,
        Announced {
            offers: Offers::new([], true),
            ..Announced::default()
        },
    ));
    assert!(
        held(&scene).is_empty(),
        "the newest proof answer no longer says the vault is held"
    );
}

#[test]
fn app_lacks_only_what_the_paired_sessions_rule_out() {
    use phone_core::Lacks;
    use phone_wire::operations::OPERATIONS;
    use phone_wire::parts::Part::{self, *};

    let mut scene = Scene::new();
    let lacks = |scene: &Scene| scene.screens.app.as_ref().expect("app facts").lacks.clone();
    let offers = |scene: &mut Scene, at, offers| {
        scene.says(Report::Offers(
            SessionId(scene.session(at)),
            Announced {
                offers,
                ..Announced::default()
            },
        ));
    };
    let old = Lacks {
        computer: key_of(0).into(),
        parts: vec![
            Rooms,
            Flows,
            Catalog,
            SignIns,
            Secrets,
            Quotas,
            Budgets,
            Permissions,
            History,
            Hiring,
            MadeOf,
            Context,
            Shells,
            Search,
            Folders,
            Personalization,
            Project,
            Move,
        ],
    };
    scene.says(Report::Membership(member_of([0])));
    assert_eq!(lacks(&scene).as_slice(), std::slice::from_ref(&old));

    scene.says(Report::Membership(member_of([0, 1])));
    let full = OPERATIONS
        .iter()
        .map(|&(service, operation, _)| (service, operation));
    offers(&mut scene, 1, Offers::new(full, true));
    assert_eq!(lacks(&scene), [old]);
    scene.says(Report::Membership(member_of([1])));
    assert!(lacks(&scene).is_empty());

    // A new session says nothing yet, and what the last one has said still holds.
    scene.driver().is_quiet = true;
    scene.driver().has_a_session(&key_of(1).into());
    scene.settle();
    assert!(lacks(&scene).is_empty());
    let partial = [
        ("magic-context", "context.watch"),
        ("entorhinal", "project.get_domain"),
    ];
    offers(&mut scene, 1, Offers::new(partial, false));
    assert!(lacks(&scene).is_empty());
    offers(&mut scene, 1, Offers::new(partial, true));
    let missing = lacks(&scene);
    let has = |part: Part| !missing[0].parts.contains(&part);
    assert_eq!(missing[0].computer, key_of(1).into());
    assert!(has(Context) && !has(Project));
    let full_project = partial
        .into_iter()
        .chain([("entorhinal", "project.get_pack")]);
    offers(&mut scene, 1, Offers::new(full_project, true));
    assert!(!lacks(&scene)[0].parts.contains(&Project));
    // The menu doesn't change because the connection has gone or a new one hasn't said anything yet.
    let last = lacks(&scene);
    scene.says(Report::SessionDown(scene.link(1)));
    assert_eq!(lacks(&scene), last);
    scene.driver().has_a_session(&key_of(1).into());
    scene.settle();
    assert_eq!(lacks(&scene), last);
    offers(&mut scene, 1, Offers::new(partial, false));
    assert_eq!(lacks(&scene), last);
    scene.says(Report::Membership(member_of([])));
    assert!(lacks(&scene).is_empty());
}

/// In its first seconds a computer refuses what it offers a moment later, in the words of one that can't do it at all. A feature that asks
/// with the beginning of a session would believe that until the next one.
#[test]
fn nothing_is_asked_before_the_computer_has_said_whether_it_offers_it() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.driver().is_quiet = true;
    scene.driver().has_a_session(&key_of(0).into());
    scene.settle();
    scene.asked();
    let session = scene.session(0);
    let says = |scene: &mut Scene, known: &[(&'static str, &'static str)], is_settled| {
        let announced = Announced {
            offers: Offers::new(known.iter().copied(), is_settled),
            ..Announced::default()
        };
        scene.says(Report::Offers(SessionId(session), announced));
    };
    let operations = |scene: &Scene| {
        let asked = scene.asked().into_iter();
        let its = asked.map(|order| match order {
            ChatOrder::Call { call, .. } | ChatOrder::Watch { call, .. } => call.operation,
            other => panic!("nothing was given up: {other:?}"),
        });
        its.collect::<Vec<_>>()
    };
    scene.orders(page, vec![ask(1, session), watch(2, session)]);
    assert_eq!(operations(&scene), [""; 0]);
    // Another service is there first.
    says(&mut scene, &[("aft", "shells.watch")], false);
    assert_eq!(operations(&scene), [""; 0]);
    says(&mut scene, &[("prefrontal", "rooms.list_for_user")], false);
    assert_eq!(operations(&scene), ["rooms.list_for_user"]);
    // Nothing more comes. So it goes all the same, and the refusal says why it leads to nothing.
    says(&mut scene, &[], true);
    assert_eq!(operations(&scene), ["rooms.watch_for_user"]);
}

/// A page of keys believes a vault only by this name, and one with a limit has to know whether its card can still be answered.
#[test]
fn a_computer_has_the_names_of_its_vault_and_the_approvals_that_wait() {
    let mut truth = Truth::default();
    truth.hire(0);
    let fonso = truth.fonsos.keys().next().expect("it was hired").clone();
    let card = truth.file_card(1, &fonso, None);
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    let mut scene = Scene::with(Some((truth, computers)));
    let facts = scene.facts();
    // What its own answers are written down under.
    let own = facts.own_device.as_deref().expect("the phone has a name");
    assert!(!own.is_empty());
    let vault = |at: usize| {
        let key = facts.computer_with_key(&key_of(at).into());
        key.and_then(|its| its.vault.clone()).expect("it has a key")
    };
    for at in 0..2 {
        let name = vault(at);
        let digits = name.strip_prefix("fed-computer:").expect("its form");
        assert!(digits.len() == 32 && digits.bytes().all(|sign| sign.is_ascii_hexdigit()));
    }
    assert_ne!(vault(0), vault(1));
    let attic: ComputerKey = key_of(1).into();
    assert_eq!(facts.waiting[..], [(attic.clone(), card.as_str().into())]);
    assert!(facts.waits(&attic, &card));
    assert!(!facts.waits(&key_of(0).into(), &card));
    let (kind, version) = phone_core::Library::for_a_new_fonso();
    assert_eq!(facts.new_creature, (kind.into(), version));
    // Each round of the loop has the same piece, so that nobody has to compare it.
    let page = scene.open(0);
    assert!(Arc::ptr_eq(&facts.waiting, &scene.facts().waiting));
    let there = GoTo::Approval {
        computer: attic,
        card: card.into(),
    };
    scene.orders(page, vec![Does::GoTo(there.clone())]);
    assert_eq!(scene.went, [there]);
}

/// The facts have room for one computer's rules, so the page that the person looks at goes first.
#[test]
fn the_rules_in_the_facts_are_those_that_the_uppermost_page_wants() {
    let mut scene = Scene::with_a_fonso();
    let whose = |scene: &Scene| {
        let rules = scene.facts().service_rules.clone()?;
        (0..2).find(|at| key_of(*at) == rules.computer.as_str())
    };
    let (first, second) = (scene.open(0), scene.open(1));
    assert_eq!(whose(&scene), None);
    let of = |page, at| vec![Does::ServiceRules(page, Some(key_of(at).into()))];
    scene.orders(first, of(first, 0));
    assert_eq!(whose(&scene), Some(0));
    scene.orders(second, of(second, 1));
    scene.on_top(Some(second));
    assert_eq!(whose(&scene), Some(1));
    // A page of the core lies over both.
    scene.on_top(None);
    assert!(whose(&scene).is_some());
    scene.on_top(Some(first));
    let removal = GoTo::Removal {
        computer: key_of(0).into(),
        module: "plexus".into(),
        id: "a".into(),
    };
    scene.orders(first, vec![Does::GoTo(removal.clone())]);
    assert_eq!((whose(&scene), scene.went.pop()), (Some(0), Some(removal)));
    scene.close(first);
    assert_eq!(whose(&scene), Some(1));
    // It doesn't show them any more, and then it does again.
    scene.orders(second, vec![Does::ServiceRules(second, None)]);
    assert_eq!(whose(&scene), None);
    scene.orders(second, of(second, 1));
    // One that names its closed page has nothing to show.
    scene.orders(second, of(first, 0));
    assert_eq!(whose(&scene), Some(1));
    scene.close(second);
    assert_eq!(whose(&scene), None);
}

/// A sheet over the permissions has saved one, and nobody waits half a minute for it to stand there.
#[test]
fn a_feature_has_the_permissions_read_that_somebody_looks_at() {
    let mut scene = Scene::with_a_fonso();
    let page = scene.open(0);
    scene.orders(page, vec![Does::ServiceRules(page, Some(key_of(0).into()))]);
    let readings = |scene: &Scene| {
        let orders = std::mem::take(&mut scene.driver().orders).into_iter();
        let calls = orders.filter_map(|order| match order {
            Order::Read { calls, .. } => Some(calls),
            _ => None,
        });
        let lists = calls
            .flatten()
            .filter(|call| call.operation == "permissions.list_all");
        lists.count()
    };
    assert!(
        readings(&scene) > 0,
        "they are read when the page shows them"
    );
    scene.orders(page, vec![Does::PermissionsMayDiffer(key_of(0).into())]);
    assert_eq!(readings(&scene), 1);
    // Nobody looks at those of the other computer.
    scene.orders(page, vec![Does::PermissionsMayDiffer(key_of(1).into())]);
    assert_eq!(readings(&scene), 0);
}

#[test]
fn a_tap_leaves_once_and_its_end_is_told_also_when_the_page_is_closed() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    let until = scene.clock.time().steady + SECOND;
    let taps = vec![
        tap(1, &scene, 0, None),
        tap(2, &scene, 1, None),
        tap(3, &scene, 0, Some(until)),
    ];
    scene.orders(page, taps);
    scene.close(page);
    let out = scene.changed();
    let [(first, params, time), (second, ..), (third, ..)] = &out[..] else {
        panic!("{out:?}");
    };
    // Byte for byte, and with the time for the computer's owner.
    assert_eq!(
        (params.as_str(), *time),
        (r#"{"b":1,  "a":2}"#, 60 * SECOND)
    );
    let body = ChangeEnd::Ran(Said::Body(br#"{"result":1}"#.to_vec()));
    scene.says(Report::ChangeEnded(*first, body.clone()));
    scene.says(Report::ChangeEnded(*first, body));
    let cause = phone_core::UnknownCause::DeadlinePassed;
    scene.says(Report::ChangeEnded(*second, ChangeEnd::Unknown(cause)));
    let refused = Said::Refused {
        code: "changed".into(),
        detail: Some(b"{}".to_vec()),
        message: Some("it has changed".into()),
    };
    scene.says(Report::ChangeEnded(*third, ChangeEnd::Ran(refused)));
    let refused = TapEnd::Refused {
        code: "changed".into(),
        detail: Some(b"{}".to_vec()),
        message: Some("it has changed".into()),
    };
    let ends = [
        Event::Closed(page),
        Event::Tapped(Number(1), TapEnd::Done(br#"{"result":1}"#.to_vec())),
        Event::Tapped(Number(2), TapEnd::MayHaveRun),
        Event::Tapped(Number(3), refused),
    ];
    assert_eq!(scene.heard(0), ends);
    assert_eq!(scene.changed(), []);
}

#[test]
fn a_pending_permission_publish_is_in_the_sign_out_loss_summary() {
    use phone_core::phone_changes::{Kind as TapKind, PublishPermission, Tap as KnownTap};

    let mut scene = Scene::new();
    let page = scene.open(0);
    let key: ComputerKey = key_of(0).into();
    let computer = scene.facts().computer_with_key(&key).expect("paired").id;
    let params = serde_json::value::RawValue::from_string(
        r#"{"containers_b64url":["YQ"],"subject_names":{"tool":"Note"}}"#.into(),
    )
    .expect("publish parameters");
    scene.orders(
        page,
        vec![Does::Tap(Tap {
            number: Number(1),
            computer,
            change: Change::Known(Box::new(KnownTap::PublishPermission(PublishPermission {
                params: params.into(),
            }))),
            until: None,
        })],
    );
    assert_eq!(scene.changed().len(), 1, "the publish is still in flight");

    scene.command(Kind::Leave(OnLeaving::Ask), None);
    let app = scene.screens.app.as_ref().expect("app facts");
    let leaving = app.leaving.as_ref().expect("the sign-out summary");
    assert_eq!(
        leaving.lost.changes,
        [phone_core::LostChange {
            computer: Some(key),
            kind: TapKind::PublishPermission,
        }]
    );
}

/// Two computers can have the same number for a notice. What is owed to one is nothing to the other.
#[test]
fn a_notice_that_was_put_away_stays_away_until_its_computer_refuses() {
    let owed = |scene: &Scene, notice: i64, is_heard: bool| {
        let its = OwedThere {
            computer: key_of(0).into(),
            what: Small::NoticeDismissed { notice },
            is_heard,
        };
        assert_eq!(scene.facts().owed[..], [its]);
    };
    let mut scene = Scene::new();
    // Its computer is switched off, and the app ends before that changes.
    scene.is_off = Some(0);
    scene.starts();
    let page = scene.open(0);
    let studio = |scene: &Scene| {
        let facts = scene.facts();
        let its = facts.computer_with_key(&key_of(0).into());
        its.expect("it's paired").id
    };
    let dismissed = |scene: &Scene, notice| {
        let what = Small::NoticeDismissed { notice };
        vec![Does::Owes(studio(scene), what)]
    };
    let orders = dismissed(&scene, 7);
    scene.orders(page, orders);
    owed(&scene, 7, false);
    scene.clock.advance(10 * SECOND);
    scene.settle();
    scene.starts();
    owed(&scene, 7, false);
    assert_eq!(scene.changed(), []);

    scene.is_off = None;
    scene.starts();
    let out = scene.changed();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].1, r#"{"noticeId":7}"#);
    let refusal = phone_changes::Answer::Refused {
        code: "notice.not_found".into(),
        detail: None,
        message: None,
    };
    scene.says(Report::ChangeEnded(out[0].0, ChangeEnd::Ran(refusal)));
    assert_eq!(scene.facts().owed[..], []);
    let refused = NotOwed {
        nth: 1,
        computer: key_of(0).into(),
        what: Small::NoticeDismissed { notice: 7 },
        code: "notice.not_found".into(),
    };
    assert_eq!(scene.facts().not_owed[..], [refused]);

    // One that the computer takes is told apart from one that it hasn't heard of.
    let page = scene.open(0);
    let orders = dismissed(&scene, 8);
    scene.orders(page, orders);
    owed(&scene, 8, false);
    let out = scene.changed();
    let done = phone_changes::Answer::Body(br#"{"result":{"id":8,"state":"dismissed"}}"#.to_vec());
    scene.says(Report::ChangeEnded(out[0].0, ChangeEnd::Ran(done)));
    owed(&scene, 8, true);

    // Its sender has brought it back, and the person puts it away again. Of a refusal nothing may be left that says otherwise.
    let orders = dismissed(&scene, 8);
    scene.orders(page, orders);
    owed(&scene, 8, false);
    let out = scene.changed();
    let refusal = phone_changes::Answer::Refused {
        code: "not_allowed".into(),
        detail: None,
        message: None,
    };
    scene.says(Report::ChangeEnded(out[0].0, ChangeEnd::Ran(refusal)));
    assert_eq!(scene.facts().owed[..], []);
    assert_eq!(scene.facts().not_owed.len(), 2);
}

/// The rules for that are those of `phone_alerts`. Here it's about the way: what the page has read reaches them, and only from a page that
/// the person sees.
#[test]
fn an_alert_goes_when_the_page_has_read_that_its_notice_does_not_wait() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let ticket = [7; 16];
    let file = scene.folder.path().join("alerts/alerts.db");
    let file = rusqlite::Connection::open(file).expect("the core has made it");
    let target = format!(r#"["notice","{}","7"]"#, key_of(0));
    let line = "INSERT INTO tickets (ticket, tag, computer, kind, target, at, arrived)
                VALUES (?1, 'notice-7', ?2, 'notice', ?3, 1, 1)";
    let values = rusqlite::params![ticket, key_of(0), target];
    file.execute(line, values).expect("it can be written");
    let show = |scene: &mut Scene| {
        let ticket = phone_core::phone_alerts::Ticket::for_tests(ticket);
        let shown = crate::alerting::OnScreen::of_the_app(Some(ticket));
        scene.screens.on_screen.insert("notice-7".into(), shown);
    };
    show(&mut scene);
    let its = |scene: &Scene, at: usize, asked| {
        let facts = scene.facts();
        let computer = facts.computer_with_key(&key_of(at).into());
        vec![Does::SawNotices(SawNotices {
            computer: computer.expect("it's paired").id,
            asked,
            settled: vec![7],
            waiting: Vec::new(),
            back_to: None,
        })]
    };
    // The notice 7 of another computer, a list from before the alert, and an app that nobody sees.
    let other = its(&scene, 1, 2);
    scene.orders(page, other);
    let old = its(&scene, 0, 1);
    scene.orders(page, old);
    scene.core().signal(Signal::Back);
    scene.settle();
    let read = its(&scene, 0, 2);
    scene.orders(page, read.clone());
    assert_eq!(scene.screens.taken_away.len(), 0);
    scene
        .core()
        .signal(Signal::Front(vec!["notice-7".to_owned()]));
    scene.settle();
    scene.orders(page, read);
    let gone = scene.screens.taken_away.iter().map(|(tag, _)| &**tag);
    assert_eq!(gone.collect::<Vec<_>>(), ["notice-7"]);
}

/// What the feature has written down for the tap is there before it leaves. Else it would find nothing after an end of the app.
/// The computer says it only when it's asked how the move stands. The page mustn't say then that nothing has arrived.
#[test]
fn a_refusal_that_a_look_has_found_keeps_its_code() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let watch = dispatch_watch(&mut scene, page);
    scene.says(Report::Feature(ChatReport::Notice(
        watch,
        b"first tap is stale".to_vec(),
    )));
    scene.heard(0);
    let stop = phone_changes::StopMove {
        fonso: "ada".into(),
        switch: "sw-1".into(),
    };
    let stop = Does::Tap(Tap {
        number: FIRST_QUEUED_TAP,
        computer: scene.facts().computers[0].id,
        change: Change::Known(Box::new(phone_changes::Tap::StopMove(stop))),
        until: None,
    });
    scene.changed();
    scene.orders(page, vec![stop]);
    let out = scene.changed();
    assert_eq!(out.len(), 1, "a built-in tap keeps its own rules");
    assert!(scene.diary(0).dispatch_checks.is_empty());
    let cause = phone_core::UnknownCause::DeadlinePassed;
    scene.says(Report::ChangeEnded(out[0].0, ChangeEnd::Unknown(cause)));
    let look = scene.driver().orders.iter().find_map(|order| match order {
        Order::Look { look, call, .. } if call.operation == "agent.switch_status" => Some(*look),
        _ => None,
    });
    let status =
        br#"{"switch":{"switchId":"sw-1","agentId":"ada","state":"done","cancellable":false,
        "to":{"harness":"broca","model":{"provider":"p","model":"m"}}}}"#;
    let answer = phone_changes::Answer::Body(status.to_vec());
    scene.says(Report::Looked(look.expect("it looks"), Some(answer), None));
    let [Event::Tapped(FIRST_QUEUED_TAP, TapEnd::Refused { code, .. })] = &scene.heard(0)[..]
    else {
        panic!("it was refused");
    };
    assert_eq!(code, "switch_not_cancellable");
}

#[test]
fn a_tap_never_leaves_before_what_was_kept_for_it() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    let keep = |bytes: usize| Does::Keep {
        key: Key::lasting("open"),
        about: None,
        value: Some(vec![7; bytes]),
    };
    let not_sent = |number| Event::Tapped(Number(number), TapEnd::NotSent);
    scene.changed();
    let orders = vec![keep(2_000), tap(1, &scene, 0, None)];
    scene.orders(page, orders);
    assert_eq!(scene.heard(0), [not_sent(1)]);
    scene.core().storage_fails(Some(phone_core::Error::Full));
    let orders = vec![keep(3), tap(2, &scene, 0, None)];
    scene.orders(page, orders);
    let full = TapEnd::NotStored { is_full: true };
    assert_eq!(scene.heard(0), [Event::Tapped(Number(2), full)]);
    assert_eq!(scene.changed(), []);
    scene.core().storage_fails(None);
    let orders = vec![keep(3), tap(3, &scene, 0, None)];
    scene.orders(page, orders);
    assert_eq!(scene.changed().len(), 1);
}

const FIRST_QUEUED_TAP: Number = Number(10_001);
const NEXT_QUEUED_TAP: Number = Number(10_002);

#[test]
fn a_one_attempt_feature_tap_does_not_repeat_when_the_driver_could_not_send() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    scene.changed();
    let Does::Tap(tap) = tap(1, &scene, 0, None) else {
        unreachable!()
    };
    scene.orders(page, vec![Does::TapOnce(tap)]);
    let [(change, _, _)] = scene.changed().try_into().unwrap();
    scene.says(Report::ChangeEnded(
        change,
        ChangeEnd::DidNotRun(phone_core::NotRun::NotReady),
    ));
    assert_eq!(scene.heard(0), [Event::Tapped(Number(1), TapEnd::NotSent)]);
    scene.clock.advance(30 * SECOND);
    scene.settle();
    assert_eq!(scene.changed(), []);
}

#[test]
fn register_uses_the_longest_check_and_waits_for_an_explicit_retry() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    scene.changed();
    let params =
        r#"{"name":"Garden","roots":[],"requestKey":"press-1","workspace":{"name":"Harbour"}}"#;
    let computer = scene.facts().computers[0].id;
    let tap = |number| {
        Does::TapOnce(Tap {
            number: Number(number),
            computer,
            change: Change::Call {
                call: Call {
                    service: "entorhinal",
                    operation: "register",
                    params: params.into(),
                },
                lane: phone_feature::Lane::InTurn("hire press-1".into()),
                check: Some(phone_feature::LONGEST_CHECK),
                expects: &[],
            },
            until: None,
        })
    };
    scene.orders(page, vec![tap(1)]);
    let [(first, sent, time)] = scene.changed().try_into().unwrap();
    assert_eq!(sent, params);
    assert_eq!(time, phone_feature::LONGEST_CHECK);
    scene.says(Report::ChangeEnded(
        first,
        ChangeEnd::Unknown(phone_core::UnknownCause::DeadlinePassed),
    ));
    assert_eq!(
        scene.heard(0),
        [Event::Tapped(Number(1), TapEnd::MayHaveRun)]
    );
    scene.clock.advance(30 * SECOND);
    scene.settle();
    assert!(scene.changed().is_empty());

    scene.orders(page, vec![tap(2)]);
    let [(second, again, _)] = scene.changed().try_into().unwrap();
    assert_ne!(first, second);
    assert_eq!(sent, again);
    let body = br#"{"result":{"projectId":"p-1","workspaceId":"w-1"}}"#.to_vec();
    scene.says(Report::ChangeEnded(
        second,
        ChangeEnd::Ran(Said::Body(body.clone())),
    ));
    assert_eq!(
        scene.heard(0),
        [Event::Tapped(Number(2), TapEnd::Done(body))]
    );
}

#[test]
fn a_one_attempt_feature_tap_can_be_withdrawn_without_losing_its_answer() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    scene.changed();
    let Does::Tap(tap) = tap(1, &scene, 0, None) else {
        unreachable!()
    };
    let number = tap.number;
    scene.orders(page, vec![Does::TapOnce(tap)]);
    let [(change, _, _)] = scene.changed().try_into().unwrap();
    scene.orders(page, vec![Does::TakeBack(number)]);
    assert!(
        scene
            .driver()
            .orders
            .contains(&Order::WithdrawChange(change))
    );
    assert!(scene.heard(0).is_empty());

    let body = b"{}".to_vec();
    scene.says(Report::ChangeEnded(
        change,
        ChangeEnd::Ran(Said::Body(body.clone())),
    ));
    assert_eq!(scene.heard(0), [Event::Tapped(number, TapEnd::Done(body))]);
}

fn dispatch_watch(scene: &mut Scene, page: PageNumber) -> phone_core::phone_chat::Number {
    scene.asked();
    scene.orders(page, vec![watch(9, scene.session(0))]);
    let [ChatOrder::Watch { number, .. }] = scene.asked()[..] else {
        panic!("the feature opens one watch");
    };
    number
}

#[test]
fn a_queued_feature_call_checks_frames_before_dispatch() {
    for (invalidated, crowded) in [(true, false), (false, false), (true, true)] {
        let mut scene = Scene::new();
        let page = scene.open(0);
        let watch = dispatch_watch(&mut scene, page);
        let computer = scene.facts().computers[0].id;
        let queued = |number: Number, params: &str| {
            let mut call = call("rooms.adjourn");
            call.params = params.into();
            Does::Tap(Tap {
                number,
                computer,
                change: Change::Call {
                    expects: &[],
                    call,
                    lane: Lane::InTurn("one room".into()),
                    check: None,
                },
                until: None,
            })
        };
        let first = r#"{"seq":1}"#;
        let next = r#"{"seq":2}"#;
        let orders: Orders = vec![
            queued(FIRST_QUEUED_TAP, first),
            queued(NEXT_QUEUED_TAP, next),
        ];
        let input = OnFeature::Input(page, Parcel::new(orders));
        let command = scene.screens.new_command(Kind::Feature(input));
        scene.core().command(command);
        assert!(scene.core().turn());
        assert!(
            scene.changed().is_empty(),
            "the first write is still waiting"
        );
        assert!(scene.diary(0).dispatch_checks.is_empty());

        // The first write completes before the frame in the inbox, at the same clock reading.
        assert!(scene.core().store());
        let frame = |body: &[u8]| Report::Feature(ChatReport::Notice(watch, body.to_vec()));
        if crowded {
            for _ in 0..80 {
                scene.driver().says(frame(b"unchanged"));
            }
        }
        let body: &[u8] = if invalidated {
            b"first tap is stale"
        } else {
            b"still current"
        };
        scene.driver().says(frame(body));
        assert!(scene.core().store());
        if crowded {
            assert!(scene.core().turn());
            assert!(
                scene.changed().is_empty(),
                "the frame is beyond the first batch"
            );
            assert!(scene.diary(0).dispatch_checks.is_empty());
            // These arrive after the cutoff. The queued feature call must not wait for the queue to empty.
            for _ in 0..80 {
                scene.driver().says(frame(b"unchanged"));
            }
        }
        assert!(scene.core().turn());

        let ends = |scene: &Scene| {
            scene
                .heard(0)
                .into_iter()
                .filter(|e| matches!(e, Event::Tapped(..)))
                .collect::<Vec<_>>()
        };
        let answer =
            |number| Report::ChangeEnded(number, ChangeEnd::Ran(Said::Body(b"{}".to_vec())));
        let out = scene.changed();
        if invalidated {
            let [(change, params, _)] = &out[..] else {
                panic!("the successor leaves: {out:?}");
            };
            assert_eq!(
                params, next,
                "only the successor leaves when the first tap is stale"
            );
            assert_eq!(
                ends(&scene),
                [Event::Tapped(FIRST_QUEUED_TAP, TapEnd::NotSent)]
            );
            scene.says(answer(*change));
            scene.says(answer(*change));
            assert_eq!(
                ends(&scene),
                [Event::Tapped(NEXT_QUEUED_TAP, TapEnd::Done(b"{}".to_vec()))]
            );
            scene.clock.advance(30 * SECOND);
            scene.settle();
            assert!(ends(&scene).is_empty());
            assert!(scene.changed().is_empty());
            assert_eq!(
                scene.diary(0).dispatch_checks,
                [FIRST_QUEUED_TAP, NEXT_QUEUED_TAP]
            );
            continue;
        }

        let [(change, params, _)] = &out[..] else {
            panic!("one change leaves: {out:?}");
        };
        assert_eq!(
            params, first,
            "the successor must wait for the first answer"
        );
        assert_eq!(scene.diary(0).dispatch_checks, [FIRST_QUEUED_TAP]);
        assert!(ends(&scene).is_empty());
        scene.says(answer(*change));
        scene.says(answer(*change));
        assert_eq!(
            ends(&scene),
            [Event::Tapped(
                FIRST_QUEUED_TAP,
                TapEnd::Done(b"{}".to_vec())
            )]
        );
        let out = scene.changed();
        let [(next_change, params, _)] = &out[..] else {
            panic!("the successor leaves: {out:?}");
        };
        assert_eq!(params, next);
        scene.says(answer(*next_change));
        scene.says(answer(*next_change));
        assert_eq!(
            ends(&scene),
            [Event::Tapped(NEXT_QUEUED_TAP, TapEnd::Done(b"{}".to_vec()))]
        );
        assert_eq!(
            scene.diary(0).dispatch_checks,
            [FIRST_QUEUED_TAP, NEXT_QUEUED_TAP]
        );
        assert!(scene.changed().is_empty());
    }
}

#[test]
fn what_is_kept_goes_with_its_computer_and_outlives_the_app() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let id = |scene: &Scene, at: usize| {
        let facts = scene.facts();
        let its = facts.computer_with_key(&key_of(at).into());
        Some(its.expect("it's paired").id)
    };
    let keep = |key: Key, about, value: &str| Does::Keep {
        key,
        about,
        value: Some(value.into()),
    };
    let (first, second) = (id(&scene, 0), id(&scene, 1));
    let orders = vec![
        keep(Key::lasting("a"), first, "of the first"),
        keep(Key::lasting("b"), second, "of the second"),
        keep(Key::passing("a"), first, "of the first"),
        keep(Key::passing("b"), None, "of nobody"),
    ];
    scene.orders(page, orders);
    let finds = || {
        let keys = ["a", "b"].map(|name| [Key::lasting(name), Key::passing(name)]);
        keys.into_iter()
            .flatten()
            .map(Does::Find)
            .collect::<Orders>()
    };
    let found = |scene: &Scene| {
        let heard = scene.heard(0).into_iter();
        let values = heard.filter_map(|event| match event {
            Event::Found(key, found) => {
                let value = found.value();
                let words = value.map(|value| String::from_utf8(value).expect("words"));
                Some((key, words))
            }
            _ => None,
        });
        values.collect::<BTreeMap<_, _>>()
    };
    let whose = |a: Option<&str>| {
        BTreeMap::from([
            (Key::lasting("a"), a.map(str::to_owned)),
            (Key::passing("a"), a.map(str::to_owned)),
            (Key::lasting("b"), Some("of the second".to_owned())),
            (Key::passing("b"), Some("of nobody".to_owned())),
        ])
    };
    scene.starts();
    let page = scene.open(0);
    scene.orders(page, finds());
    assert_eq!(found(&scene), whose(Some("of the first")));
    // The other feature has its own keys.
    let other = scene.open(1);
    scene.orders(other, vec![Does::Find(Key::lasting("a"))]);
    assert!(
        scene
            .heard(1)
            .contains(&Event::Found(Key::lasting("a"), Found::Nothing))
    );

    scene.command(Kind::Unpair(OnLeaving::Ask), Some(0));
    scene.command(Kind::Unpair(OnLeaving::Yes), Some(0));
    assert!(scene.driver().orders.contains(&Order::MembersChanged));
    scene.says(Report::Membership(member_of([1])));
    assert_eq!(scene.facts().computers.len(), 1);
    scene.orders(page, finds());
    assert_eq!(found(&scene), whose(None));
}

#[test]
fn nothing_goes_out_while_the_person_signs_out() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let session = scene.session(0);
    scene.on_top(Some(page));
    scene.heard(0);
    let review = scene.remove_phone();
    assert!(scene.driver().orders.contains(&Order::ConfirmLeave(review)));
    let orders = vec![ask(1, session), tap(2, &scene, 0, None), sign(3)];
    scene.driver().orders.clear();
    scene.orders(page, orders);
    let out = std::mem::take(&mut scene.driver().orders);
    let is_ours = |order: &Order| matches!(order, Order::Feature(_) | Order::Change { .. });
    assert!(!out.iter().any(is_ours), "{out:?}");
    assert_eq!(scene.screens.prompts, []);
    let ends = [
        Event::Tapped(Number(2), TapEnd::NotSent),
        Event::Signed(Number(3), SignEnd::Cancelled),
    ];
    assert_eq!(scene.heard(0), ends);
}

#[test]
fn signing_out_withdraws_a_deposit_that_is_still_queued_at_the_driver() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    scene.changed();
    let Does::Tap(tap) = tap(1, &scene, 0, None) else {
        unreachable!()
    };
    scene.orders(page, vec![Does::TapOnce(tap)]);
    let [(change, _, _)] = scene.changed().try_into().unwrap();
    let review = scene.remove_phone();
    let out = std::mem::take(&mut scene.driver().orders);
    let withdrawal = out
        .iter()
        .position(|order| *order == Order::WithdrawChange(change));
    let leaving = out
        .iter()
        .position(|order| *order == Order::ConfirmLeave(review));
    assert!(
        matches!((withdrawal, leaving), (Some(withdrawal), Some(leaving)) if withdrawal < leaving),
        "{out:?}"
    );
}

#[test]
fn only_the_page_that_is_seen_gets_a_signature() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    let cancelled = |number| Event::Signed(Number(number), SignEnd::Cancelled);
    // It's open, and something of the core lies over it.
    scene.orders(page, vec![sign(1)]);
    assert_eq!(scene.heard(0), [cancelled(1)]);
    scene.on_top(Some(page));
    // Android has one prompt.
    scene.orders(page, vec![sign(2), sign(3)]);
    assert_eq!(scene.heard(0), [cancelled(3)]);
    let (question, _, what, message) = scene.screens.prompts.remove(0);
    assert_eq!(what, Prompt::Feature(Sentence::ItsYou));
    assert_eq!(message, b"exactly this");
    // The prompt takes the app out of the front, and nobody hears that.
    scene.core().signal(Signal::Back);
    scene.settle();
    assert!(scene.facts().in_front);
    let answer = Answer::Signed(b"the signature".to_vec());
    scene.command(Kind::Answer(question, answer), None);
    let signature = SignEnd::Signature(b"the signature".to_vec());
    assert_eq!(scene.heard(0), [Event::Signed(Number(2), signature)]);
    scene.core().signal(Signal::Front(Vec::new()));
    scene.settle();

    // Whoever unlocks the phone may be somebody else.
    scene.orders(page, vec![sign(4)]);
    scene.core().signal(Signal::Locked);
    scene.settle();
    assert_eq!(scene.heard(0), [Event::Locked, cancelled(4)]);
    assert_eq!(scene.heard(1), [Event::Locked]);
    assert_eq!(scene.screens.prompts, []);
    scene.orders(page, vec![sign(5)]);
    scene.close(page);
    assert_eq!(scene.heard(0), [Event::Closed(page), cancelled(5)]);
    assert_eq!(scene.screens.prompts, []);
}

/// A signature for a vault names the pairing, and one for the computer itself the session. Each is ready when its own part knows the key.
#[test]
fn a_vault_hears_the_keys_once_more_for_everybody_who_waits() {
    const AT_THE_VAULT: &str = "secret.phone_keys_register";
    let mut truth = Truth::default();
    truth.hire(0);
    // The vault of the second computer takes no keys.
    truth.guards.at(1).trouble = Some(("phone_key_conflict", "permanent"));
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    let mut scene = Scene::with(Some((truth, computers)));
    let calls = scene.computers_do_the_changes();
    assert!(calls.contains(&(0, AT_THE_VAULT)), "{calls:?}");
    let facts = scene.facts();
    let its = |at: usize| facts.computer_with_key(&key_of(at).into());
    let its = |at| its(at).expect("it's paired");
    let SigningHere::Ready(signer) = &its(0).signs_at_vault else {
        panic!("{:?}", its(0).signs_at_vault);
    };
    assert!(signer.pairing.is_some() && signer.session.is_none());
    let SigningHere::Ready(signer) = &its(1).signing else {
        panic!("{:?}", its(1).signing);
    };
    assert!(signer.pairing.is_none() && signer.session.is_some());
    assert!(matches!(its(1).signs_at_vault, SigningHere::Not(_)));

    let registers = |number, at: usize| Does::Register {
        number: Number(number),
        computer: its(at).id,
    };
    let pages = [scene.open(0), scene.open(1)];
    scene.heard(0);
    scene.heard(1);
    scene.orders(pages[0], vec![registers(1, 0), registers(2, 1)]);
    scene.orders(pages[1], vec![registers(3, 0)]);
    let calls = scene.computers_do_the_changes();
    assert_eq!(calls, [(0, AT_THE_VAULT), (1, AT_THE_VAULT)]);
    let no = Err(Some("phone_key_conflict".to_owned()));
    let mut heard = scene.heard(0);
    heard.sort_by_key(|event| format!("{event:?}"));
    let ends = [
        Event::Registered(Number(1), Ok(())),
        Event::Registered(Number(2), no),
    ];
    assert_eq!(heard, ends);
    assert_eq!(scene.heard(1), [Event::Registered(Number(3), Ok(()))]);

    // The session ends before the vault has answered.
    scene.orders(pages[0], vec![registers(4, 0)]);
    let link = scene.link(0);
    scene.says(Report::SessionDown(link));
    assert_eq!(scene.heard(0), [Event::Registered(Number(4), Err(None))]);
    scene.orders(pages[0], vec![registers(5, 0)]);
    assert_eq!(scene.heard(0), [Event::Registered(Number(5), Err(None))]);
}

/// Whoever has this key can save something in a vault in the name of this phone.
#[test]
fn only_the_page_that_lies_uppermost_gets_the_key_for_a_seal() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    let none = |number| Event::DepositKey(Number(number), None);
    let wants = |number| vec![Does::DepositKey(Number(number))];
    scene.orders(page, wants(1));
    assert_eq!(scene.heard(0), [none(1)]);
    scene.on_top(Some(page));
    scene.orders(page, wants(2));
    let heard = scene.heard(0);
    let [Event::DepositKey(Number(2), Some(key))] = &heard[..] else {
        panic!("{heard:?}");
    };
    assert!(key.bytes().iter().any(|byte| *byte != 0));
    assert_eq!(format!("{key:?}"), "DepositSecret(..)");

    // It's read by another thread, and the page can be gone by then.
    let command = |scene: &mut Scene, on| {
        let command = scene.screens.new_command(Kind::Feature(on));
        scene.core().command(command);
    };
    let orders = Parcel::new(wants(3));
    command(&mut scene, OnFeature::Input(page, orders));
    command(&mut scene, OnFeature::Close(page));
    scene.settle();
    assert_eq!(scene.heard(0), [Event::Closed(page), none(3)]);
}

/// Android stops the app right after the person's finger, and it goes on later. By then somebody else can have the phone.
#[test]
fn what_the_person_agrees_to_counts_for_ten_seconds() {
    for (span, counts) in [(9 * SECOND, true), (10 * SECOND, false)] {
        let mut scene = Scene::new();
        let page = scene.open(0);
        scene.on_top(Some(page));
        scene.heard(0);
        let goes_on_after = |scene: &mut Scene, question, answer| {
            let command = scene.screens.new_command(Kind::Answer(question, answer));
            scene.core().command(command);
            scene.clock.sleep_through(span);
            scene.settle();
        };

        scene.orders(page, vec![sign(1)]);
        let (question, ..) = scene.screens.prompts.remove(0);
        let signature = b"the signature".to_vec();
        goes_on_after(&mut scene, question, Answer::Signed(signature.clone()));
        let end = match counts {
            true => SignEnd::Signature(signature),
            false => SignEnd::Cancelled,
        };
        assert_eq!(scene.heard(0), [Event::Signed(Number(1), end)], "{span}");

        let what = CheckFor::DeleteHistory(scene.facts().computers[0].name.clone());
        let check = Does::Check {
            number: Number(2),
            what,
        };
        scene.orders(page, vec![check]);
        let (question, _) = scene.screens.checks_for.remove(0);
        goes_on_after(&mut scene, question, Answer::Checked(Checked::Verified));
        let end = match counts {
            true => Checked::Verified,
            false => Checked::Cancelled,
        };
        assert_eq!(scene.heard(0), [Event::Checked(Number(2), end)], "{span}");
    }
}

/// The history of answers on a computer is deleted only by the person, and nothing of that is signed.
#[test]
fn a_check_of_the_person_is_a_prompt_like_one_for_a_signature() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    let studio = scene.facts().computers[0].name.clone();
    let what = CheckFor::DeleteHistory(studio);
    let check = |number| Does::Check {
        number: Number(number),
        what: what.clone(),
    };
    let ended = |number, end| Event::Checked(Number(number), end);
    // Something of the core lies over it.
    scene.orders(page, vec![check(1)]);
    assert_eq!(scene.heard(0), [ended(1, Checked::Cancelled)]);
    scene.on_top(Some(page));
    // Android has one prompt, for both kinds.
    scene.orders(page, vec![check(2), sign(3), check(4)]);
    let cancelled = [
        Event::Signed(Number(3), SignEnd::Cancelled),
        ended(4, Checked::Cancelled),
    ];
    assert_eq!(scene.heard(0), cancelled);
    let (question, asked) = scene.screens.checks_for.remove(0);
    assert_eq!(asked, what);
    scene.core().signal(Signal::Back);
    scene.settle();
    assert!(scene.facts().in_front && !scene.facts().is_asked_elsewhere);
    let answer = Answer::Checked(Checked::Verified);
    scene.command(Kind::Answer(question, answer), None);
    assert_eq!(scene.heard(0), [ended(2, Checked::Verified)]);
    scene.core().signal(Signal::Front(Vec::new()));
    scene.settle();
    // Anything but Android's own word for it is no yes.
    scene.orders(page, vec![check(5)]);
    let (question, _) = scene.screens.checks_for.remove(0);
    scene.command(Kind::Answer(question, Answer::Failed), None);
    assert_eq!(scene.heard(0), [ended(5, Checked::Cancelled)]);

    scene.orders(page, vec![check(6)]);
    scene.core().signal(Signal::Locked);
    scene.settle();
    assert_eq!(
        scene.heard(0),
        [Event::Locked, ended(6, Checked::Cancelled)]
    );
    scene.orders(page, vec![check(7), Does::Forget(Number(7))]);
    assert_eq!(scene.heard(0), []);
    scene.orders(page, vec![check(8)]);
    scene.close(page);
    assert_eq!(
        scene.heard(0),
        [Event::Closed(page), ended(8, Checked::Cancelled)]
    );
    assert!(scene.screens.checks_for.is_empty());
}

fn opens_a_file(number: u64) -> Does<&'static str, &'static str> {
    Does::Android {
        number: Number(number),
        what: AskAndroid::OpenFile { most: 64 },
    }
}

fn androids(number: u64, end: AndroidEnd) -> Heard {
    Event::Android(Number(number), end)
}

/// A passkey may be made or a file written in the moment in which the page is closed. Whoever ordered it has to hear that, also when it
/// has given up on it.
#[test]
fn a_page_of_androids_own_has_its_end_in_any_case() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    // Something of the core lies over it.
    scene.orders(page, vec![opens_a_file(1)]);
    assert_eq!(scene.heard(0), [androids(1, AndroidEnd::Cancelled)]);
    scene.on_top(Some(page));
    // Android has one page at a time.
    scene.orders(page, vec![opens_a_file(2), sign(3), opens_a_file(4)]);
    let ends = [
        Event::Signed(Number(3), SignEnd::Cancelled),
        androids(4, AndroidEnd::Cancelled),
    ];
    assert_eq!(scene.heard(0), ends);
    let bytes = || AndroidEnd::Opened(WipedBytes::new(b"the whole file".to_vec()));
    let (question, asked) = scene.screens.androids_pages.remove(0);
    assert_eq!(asked, AskAndroid::OpenFile { most: 64 });
    scene.core().signal(Signal::Back);
    scene.settle();
    assert!(scene.facts().in_front && !scene.facts().is_asked_elsewhere);
    scene.command(Kind::Answer(question, Answer::ForAFeature(bytes())), None);
    assert_eq!(scene.heard(0), [androids(2, bytes())]);
    scene.core().signal(Signal::Front(Vec::new()));
    scene.settle();

    // Whatever closes it, the feature hears what Android says, and only then.
    type Closes = fn(&mut Scene, PageNumber);
    let ways: [(Closes, usize); 3] = [
        (
            |scene, page| scene.orders(page, vec![Does::Forget(Number(5))]),
            0,
        ),
        (
            |scene, _| {
                scene.core().signal(Signal::Locked);
                scene.settle();
            },
            1,
        ),
        (|scene, page| scene.close(page), 1),
    ];
    for (closes, others) in ways {
        scene.orders(page, vec![opens_a_file(5)]);
        let (question, _) = scene.screens.androids_pages[0].clone();
        closes(&mut scene, page);
        assert_eq!(scene.screens.closing, [question]);
        let heard = scene.heard(0);
        let is_the_end = |event: &Heard| matches!(event, Event::Android(..));
        assert!(heard.len() == others && !heard.iter().any(is_the_end));
        // Meanwhile nothing else has to wait for it.
        scene.command(Kind::Answer(question, Answer::ForAFeature(bytes())), None);
        assert_eq!(scene.heard(0), [androids(5, bytes())]);
        scene.screens.closing.clear();
    }

    // The screens have never heard of this one, so nobody could answer.
    let page = scene.open(0);
    scene.on_top(Some(page));
    scene.heard(0);
    scene.orders(page, vec![opens_a_file(6), Does::Forget(Number(6))]);
    assert_eq!(scene.heard(0), [androids(6, AndroidEnd::Cancelled)]);
    assert!(scene.screens.androids_pages.is_empty());

    // An end that belongs to another page would be a file that nobody has saved.
    for wrong in [Answer::ForAFeature(AndroidEnd::Saved), Answer::Failed] {
        scene.orders(page, vec![opens_a_file(7)]);
        let (question, _) = scene.screens.androids_pages.remove(0);
        scene.command(Kind::Answer(question, wrong), None);
        assert_eq!(scene.heard(0), [androids(7, AndroidEnd::Failed)]);
    }
}

#[test]
fn nothing_of_a_file_or_a_passkey_stands_in_a_debug_text() {
    let garden = || WipedBytes::new(b"garden".to_vec());
    let ask = phone_core::Ask::ForAFeature(AskAndroid::SaveFile {
        name: "garden".to_owned(),
        bytes: garden(),
    });
    let gave = phone_core::phone_feature::PasskeyGave::Value(garden());
    let credential = b"garden".to_vec();
    let answers = [
        AndroidEnd::Opened(garden()),
        AndroidEnd::Passkey { credential, gave },
    ];
    let mut texts = vec![format!("{ask:?}")];
    for end in answers {
        texts.push(format!("{:?}", androids(1, end.clone())));
        texts.push(format!("{:?}", Kind::Answer(1, Answer::ForAFeature(end))));
    }
    let bytes = format!("{:?}", b"garden");
    let bytes = bytes.trim_matches(['[', ']']);
    for text in texts {
        assert!(!text.contains("garden") && !text.contains(bytes), "{text}");
    }
}

/// The store's key opens a moment after the start. A feature that heard "nothing" before that would do once more what was done already.
#[test]
fn what_is_sealed_is_found_once_the_key_is_open_and_a_broken_seal_is_said() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let about = scene.facts().computers[0].id;
    let keep = |name: &str, about| Does::Keep {
        key: Key::sealed(name),
        about,
        value: Some(name.into()),
    };
    scene.orders(page, vec![keep("a", Some(about)), keep("b", None)]);
    let finds = || {
        let names = ["a", "b", "c"].map(|name| Does::Find(Key::sealed(name)));
        names.into_iter().collect::<Orders>()
    };
    let found = |name: &str, found| Event::Found(Key::sealed(name), found);
    let value = |name: &str| found(name, Found::Value(name.into()));
    let all = [value("a"), value("b"), found("c", Found::Nothing)];
    scene.heard(0);
    scene.orders(page, finds());
    assert_eq!(scene.heard(0), all);
    scene.at_first = finds();
    scene.starts();
    assert_eq!(scene.heard(0), all);

    scene.core = None;
    let file = scene.folder.path().join("sent.db");
    let connection = rusqlite::Connection::open(file).expect("the file is there");
    let query = "UPDATE sealed_for_features SET value = x'00' WHERE key = 'b'";
    assert_eq!(connection.execute(query, []).expect("it's a line"), 1);
    drop(connection);
    scene.at_first = finds();
    scene.starts();
    let all = [
        value("a"),
        found("b", Found::Unreadable),
        found("c", Found::Nothing),
    ];
    assert_eq!(scene.heard(0), all);

    // It shares the limit with what lasts and isn't sealed.
    let page = scene.open(0);
    let large = Does::Keep {
        key: Key::lasting("large"),
        about: None,
        value: Some(vec![1; 990]),
    };
    scene.heard(0);
    let orders = vec![large, keep("too much", None), tap(1, &scene, 0, None)];
    scene.orders(page, orders);
    assert_eq!(scene.heard(0), [Event::Tapped(Number(1), TapEnd::NotSent)]);
}

#[test]
fn what_waits_at_a_feature_is_a_row_of_the_bell_that_opens_its_page() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let waits = |code: &'static str, opens: &'static str| Waits {
        code,
        computer: key_of(0).into(),
        since: 5,
        opens,
    };
    scene.diary(0).waits = [waits("file", "the file"), waits("word", "the word")].into();
    scene.orders(page, Vec::new());
    let row = |scene: &Scene, at: usize| match &scene.screens.bell.rows[at].key {
        phone_core::NeedsKey::Feature(key) => key.clone(),
        other => panic!("{other:?}"),
    };
    let word = row(&scene, 1);
    assert_eq!((&*word.feature, &*word.code), ("one", "word"));
    let facts = |scene: &Scene| scene.screens.bell.facts.clone().expect("it's there");
    assert_eq!(facts(&scene).features, 2);
    let opens = |row: &phone_core::WaitsKey| Kind::Feature(OnFeature::Waits(row.clone()));
    let done = scene.command(opens(&word), None);
    assert_eq!(scene.screens.ends[&done], End::Done);
    assert_eq!(std::mem::take(&mut scene.called), [("one", "the word")]);

    // The same list once more, as another piece, changes nothing on the screen.
    let revision = scene.screens.bell.revision();
    scene.diary(0).waits = [waits("file", "the file"), waits("word", "other")].into();
    scene.orders(page, Vec::new());
    assert_eq!(scene.screens.bell.revision(), revision);
    // Only what the row opens is another thing now.
    scene.command(opens(&word), None);
    assert_eq!(std::mem::take(&mut scene.called), [("one", "other")]);

    scene.diary(0).waits = [waits("file", "the file")].into();
    scene.orders(page, Vec::new());
    assert_eq!(facts(&scene).features, 1);
    let late = scene.command(opens(&word), None);
    let gone = End::Refused(phone_core::Refused::Gone);
    assert_eq!(scene.screens.ends[&late], gone);
    assert_eq!(scene.called, []);
}

/// The list, the bell and an alert all lead to the page of approvals. For a card of this kind it's only a door.
#[test]
fn a_card_with_a_page_of_its_own_opens_that_of_its_feature() {
    let mut scene = Scene::with_a_fonso();
    let files = |is_elsewhere| {
        let mut driver = scene.driver();
        let (truth, _) = driver.computers.as_mut().expect("computers that answer");
        let fonso = truth.fonsos.keys().next().expect("there's one").clone();
        let id = truth.file_card(0, &fonso, None);
        let card = truth.cards.get_mut(&(0, id.clone())).expect("just filed");
        card.is_elsewhere = is_elsewhere;
        id
    };
    let (ordinary, recovery) = (files(false), files(true));
    let opens = |id: &str| {
        Kind::Open(phone_core::OpenPage::Approval(phone_core::ApprovalKey {
            computer: key_of(0).into(),
            id: id.into(),
        }))
    };
    scene.command(opens(&ordinary), None);
    assert_eq!(scene.called, []);
    let expected = format!("{recovery} at {}", key_of(0));
    // Whoever comes back to it from the other page and opens it again gets there again, each time once.
    for _ in 0..2 {
        scene.command(opens(&recovery), None);
        for _ in 0..3 {
            scene.clock.advance(10 * SECOND);
            // The lists come once more, and with them the card.
            scene.driver().has_a_session(&key_of(0).into());
            scene.settle();
        }
        assert_eq!(std::mem::take(&mut scene.called), [("two", &*expected)]);
    }
}

/// A feature that names the same moment for ever must not keep the phone awake.
/// One feature knows it, and it stands in the facts of all and in the state of the app, also after its page was closed.
#[test]
fn what_a_feature_tells_the_app_stays_until_it_says_something_else() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let studio = scene.facts().computers[0].key.clone();
    let asks = |its: &[ComputerKey]| Does::Tells(Told::Asks(its.into()));
    scene.orders(page, vec![asks(std::slice::from_ref(&studio))]);
    scene.close(page);
    let other = scene.open(1);
    let level = Does::Tells(Told::Technical(Some(Technical::Hacker)));
    scene.orders(other, vec![level]);
    let all = AllTold {
        technical: Some(Technical::Hacker),
        asks: Arc::new([studio]),
        ..AllTold::default()
    };
    for at in 0..2 {
        assert_eq!(
            scene.diaries[at].lock().expect("nobody panics").facts.told,
            all
        );
    }
    let app = |scene: &Scene| scene.screens.app.clone().expect("the app's state").told;
    assert_eq!(app(&scene), all);
    let page = scene.open(0);
    scene.orders(page, vec![asks(&[])]);
    assert!(app(&scene).asks.is_empty());
    assert_eq!(app(&scene).technical, Some(Technical::Hacker));
}

#[test]
fn a_moment_comes_once_and_one_that_has_passed_once_a_second_at_most() {
    let mut scene = Scene::new();
    let begun = scene.clock.time().steady;
    scene.diary(0).wake_at = Some(begun + 5 * SECOND);
    scene.core().ask();
    scene.settle();
    assert_eq!(scene.heard(0), []);
    for _ in 0..80 {
        scene.clock.advance(SECOND / 10);
        scene.settle();
    }
    let wakes = scene.heard(0);
    assert_eq!(wakes, vec![Event::Wakes; 4]);
}

#[test]
fn it_leads_elsewhere_and_writes_into_the_record() {
    let mut scene = Scene::new();
    let page = scene.open(1);
    let place = GoTo::Web("https://example.com".into());
    let orders = vec![Does::GoTo(place.clone()), Does::Note("a line".into())];
    scene.orders(page, orders);
    assert_eq!(scene.went, [place]);
    let note = Note::Feature("two", "a line".into());
    assert!(scene.notes.lock().expect("nobody panics").contains(&note));
    // A name that no feature has is a mistake in the app.
    let what = Parcel::new("whose");
    let feature = "three";
    let id = scene.command(Kind::Feature(OnFeature::Open { feature, what }), None);
    assert!(matches!(scene.screens.ends[&id], End::Refused(_)));
}

#[test]
fn a_feature_opens_its_page_only_over_an_app_that_is_seen() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    // The screen hears it once, whatever was said before it has looked.
    scene.orders(page, vec![Does::Calls("old"), Does::Calls("new")]);
    assert_eq!(std::mem::take(&mut scene.called), [("one", "new")]);
    scene.core().signal(Signal::Back);
    scene.settle();
    scene.orders(page, vec![Does::Calls("nobody sees it")]);
    assert_eq!(scene.called, []);
}

/// A page about a Fonso shows its creature wherever it comes from, and one that is only being hired has none at any computer.
#[test]
fn a_page_shows_the_pictures_that_it_asks_for() {
    let mut scene = Scene::with_a_fonso();
    let fonso = scene.facts().fonsos[0].id.clone();
    let (kind, version) = phone_core::Library::for_a_new_fonso();
    let new = Creature {
        kind: kind.into(),
        version,
        seed: [3; 32],
    };
    let sizes = [PortraitSize::Row, PortraitSize::Head];
    let whose = [Whose::Fonso(fonso), Whose::Creature(new.clone())];
    let all = whose.iter().flat_map(|of| {
        let of = of.clone();
        sizes.map(|size| Portrait {
            of: of.clone(),
            size,
        })
    });
    let mut all: Vec<Portrait> = all.collect();
    // The page where a look is picked has all kinds of one seed beside each other, and the chosen one large.
    let sprouts = phone_core::Library::for_new_fonsos()
        .iter()
        .find(|its| *its.kind != *new.kind)
        .map(|its| Creature {
            kind: its.kind.clone(),
            version: its.version,
            ..new.clone()
        });
    let sprouts = sprouts.expect("the library offers several");
    all.extend(
        [(sprouts, PortraitSize::Head), (new, PortraitSize::Large)].map(|(creature, size)| {
            Portrait {
                of: Whose::Creature(creature),
                size,
            }
        }),
    );
    let page = scene.open(0);
    scene.orders(page, vec![Does::Portraits(page, all.clone())]);
    let mut files = BTreeSet::new();
    for portrait in &all {
        let face = scene.facts().face(portrait);
        let file = face
            .file
            .unwrap_or_else(|| panic!("no picture of {portrait:?}"));
        let folder = scene.folder.path().join("cache/pictures");
        assert!(crate::paintings::is_whole(&folder, &file));
        files.insert(file);
    }
    assert_eq!(files.len(), 6, "each has its own size and its own kind");
    scene.close(page);
    assert!(scene.facts().portraits.is_empty());
    // The same once more is there already.
    let drawn = scene
        .brush
        .drawn
        .lock()
        .expect("nobody panics with it")
        .len();
    let page = scene.open(1);
    scene.orders(page, vec![Does::Portraits(page, all.clone())]);
    assert!(all.iter().all(|its| scene.facts().face(its).file.is_some()));
    assert_eq!(
        scene.brush.drawn.lock().expect("nobody panics").len(),
        drawn
    );
    scene.orders(page, vec![Does::Portraits(page, Vec::new())]);
    assert!(scene.facts().portraits.is_empty());
}

/// Nobody else asks this computer anything just now. Without a word from here, the page would say "Loading" until the patience is over.
#[test]
fn a_computer_that_says_nothing_to_a_feature_is_looked_after() {
    let mut scene = Scene::with_a_fonso();
    let page = scene.open(0);
    let session = scene.session(0);
    let is_checked = |scene: &Scene| {
        let link = scene.link(0);
        let orders = std::mem::take(&mut scene.driver().orders);
        orders.contains(&Order::Check(link))
    };
    let passes = |scene: &mut Scene, seconds| {
        for _ in 0..seconds {
            scene.clock.advance(SECOND);
            scene.settle();
        }
    };
    passes(&mut scene, 5);
    is_checked(&scene);
    scene.orders(page, vec![ask(1, session)]);
    passes(&mut scene, 9);
    assert!(!is_checked(&scene));
    passes(&mut scene, 2);
    assert!(is_checked(&scene));
}

#[test]
fn what_the_web_says_comes_to_the_feature_that_has_asked() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.heard(0);
    let fetch = |number, path: &str| Does::Fetch {
        number: Number(number),
        path: path.into(),
        patience: 10 * SECOND,
    };
    let orders = vec![fetch(1, "/v1/browse?limit=50"), fetch(2, "/v1/two")];
    scene.orders(page, orders);
    let out = std::mem::take(&mut scene.driver().orders).into_iter();
    let out = out.filter_map(|order| match order {
        Order::Web { number, path, .. } => Some((number, path)),
        _ => None,
    });
    let out: Vec<_> = out.collect();
    assert_eq!(out[0].1, "/v1/browse?limit=50");
    assert_eq!(out.len(), 2);
    scene.orders(page, vec![Does::Forget(Number(2))]);
    let forgotten = Order::ForgetWeb(out[1].0);
    assert!(scene.driver().orders.contains(&forgotten));
    let answer = Fetched {
        status: 200,
        body: b"a list".to_vec(),
    };
    for (number, _) in out {
        scene.says(Report::Web(number, Ok(answer.clone())));
    }
    assert_eq!(scene.heard(0), [Event::Fetched(Number(1), Ok(answer))]);
}

/// The page of the quotas can't be right without the ones that nobody knows about, and those are held in one place for all computers.
#[test]
fn a_saved_reset_whose_answer_is_lost_stands_in_the_facts() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let reset = SavedReset {
        provider: "claude".into(),
        account: "an account".into(),
        person: None,
        kind: None,
    };
    let facts = scene.facts();
    let use_it = Does::Tap(Tap {
        number: Number(1),
        computer: facts.computers[0].id,
        change: Change::Known(Box::new(phone_changes::Tap::UseSavedReset(
            phone_changes::UseSavedReset::new(reset.clone(), None),
        ))),
        until: None,
    });
    scene.changed();
    scene.orders(page, vec![use_it]);
    let states = |scene: &Scene| {
        let facts = scene.facts();
        let all = facts.saved_resets.0.iter();
        all.map(|its| (its.reset.clone(), its.state))
            .collect::<Vec<_>>()
    };
    assert_eq!(states(&scene), [(reset, ResetState::Running)]);
    let out = scene.changed();
    let cause = phone_core::UnknownCause::DeadlinePassed;
    scene.says(Report::ChangeEnded(out[0].0, ChangeEnd::Unknown(cause)));
    assert!(matches!(
        states(&scene)[..],
        [(_, ResetState::InDoubt { .. })]
    ));
    assert!(
        scene
            .heard(0)
            .contains(&Event::Tapped(Number(1), TapEnd::MayHaveRun))
    );
}

/// Nobody can ask that computer any more what became of it. So all others have to wait, and the phone has to know that also when the app
/// ends in the moment in which the computer goes.
#[test]
fn the_guard_of_a_saved_reset_outlives_its_computer_and_the_app() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    let reset = SavedReset {
        provider: "claude".into(),
        account: "an account".into(),
        person: None,
        kind: None,
    };
    let use_it = Does::Tap(Tap {
        number: Number(1),
        computer: scene.facts().computers[0].id,
        change: Change::Known(Box::new(phone_changes::Tap::UseSavedReset(
            phone_changes::UseSavedReset::new(reset.clone(), None),
        ))),
        until: None,
    });
    scene.changed();
    scene.orders(page, vec![use_it]);
    let out = scene.changed();
    let cause = phone_core::UnknownCause::DeadlinePassed;
    scene.says(Report::ChangeEnded(out[0].0, ChangeEnd::Unknown(cause)));
    scene.command(Kind::Unpair(OnLeaving::Ask), Some(0));
    scene.command(Kind::Unpair(OnLeaving::Yes), Some(0));
    scene.says(Report::Membership(member_of([1])));
    // Not a millisecond has passed.
    scene.starts();
    let facts = scene.facts();
    let [open] = &facts.saved_resets.0[..] else {
        panic!("the phone has forgotten it");
    };
    assert_eq!(open.reset, reset);
    assert!(matches!(open.state, ResetState::Guarded { .. }));
}

#[test]
fn new_numbers_give_a_saved_reset_back_without_an_approval() {
    use phone_all::{OnQuotas, OpenQuotas, Page, Quotas};
    use phone_wire::services::INSULA;

    for (has_card, ahead) in [(false, 0), (true, 0), (true, -2 * crate::support::MINUTE)] {
        let mut scene = Scene::new();
        let page = scene.open(0);
        let reset = SavedReset {
            provider: "codex".into(),
            account: "workspace-synthetic-shared".into(),
            person: Some("person-synthetic-first".into()),
            kind: None,
        };
        let computer = scene
            .facts()
            .computer_with_key(&key_of(0).into())
            .unwrap()
            .id;
        scene.orders(
            page,
            vec![Does::Tap(Tap {
                number: Number(1),
                computer,
                change: Change::Known(Box::new(phone_changes::Tap::UseSavedReset(
                    phone_changes::UseSavedReset::new(reset.clone(), None),
                ))),
                until: None,
            })],
        );
        let [(sent, _, _)] = &scene.changed()[..] else {
            panic!("one saved reset was sent");
        };
        scene.says(Report::ChangeEnded(
            *sent,
            ChangeEnd::Unknown(phone_core::UnknownCause::DeadlinePassed),
        ));
        scene.command(Kind::Unpair(OnLeaving::Ask), Some(0));
        scene.command(Kind::Unpair(OnLeaving::Yes), Some(0));
        scene.says(Report::Membership(member_of([1])));

        scene.clock.advance(SECOND);
        scene.registered = || {
            phone_all::all()
                .into_iter()
                .filter(|feature| feature.name == Quotas::NAME)
                .collect()
        };
        let mut truth = Truth::default();
        truth.guards.real = scene.clock.time().real;
        if has_card {
            truth.guards.at(1).ahead = ahead;
            let fonso = truth.hire(1);
            truth.file_a_lasting_one(1, &fonso, true);
        }
        let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
        scene.begins(Some((truth, computers)));
        scene.command(Kind::Show(View::Bell), None);
        assert!(scene.driver().orders.iter().any(|order| matches!(order,
            Order::Read { calls, .. } if calls.iter().any(|call| call.operation == "consent.list_pending")
        )));
        let facts = scene.facts();
        let [guard] = &facts.saved_resets.0[..] else {
            panic!("the uncertain reset survives restart");
        };
        assert_eq!(guard.reset, reset);
        assert!(matches!(guard.state, ResetState::Guarded { .. }));
        let computer = facts.computer_with_key(&key_of(1).into()).unwrap();
        assert_eq!(computer.clock_ahead.is_some(), has_card);
        let session = scene.session(1);
        scene.says(Report::Offers(
            SessionId(session),
            Announced {
                offers: Offers::new(
                    [(INSULA, "usage.get"), (INSULA, "usage.use_saved_reset")],
                    true,
                ),
                ..Announced::default()
            },
        ));

        scene.clock.advance(31 * crate::support::MINUTE);
        scene.settle();
        let (feature, what) = phone_all::Open::Quotas(OpenQuotas { account: None }).addressed();
        let page = scene.command(Kind::Feature(OnFeature::Open { feature, what }), None);
        scene.on_top(Some(page));
        let read = |scene: &mut Scene| {
            scene.asked().into_iter().find(|order| matches!(order,
                ChatOrder::Call { session: to, call, .. } if to.0 == session && call.operation == "usage.get"
            )).expect("the paired computer was asked for figures")
        };
        let mut body: Value = serde_json::from_str(include_str!(
            "../../../phone-quotas/fixtures/quota-wire-v4/usage-get-seats.json"
        ))
        .unwrap();
        body["result"][0]["fetchedAt"] = json!("2027-01-15T07:59:00Z");
        let order = read(&mut scene);
        scene.says(answered(&order, Ok(body.to_string().into_bytes())));
        let Page::Quotas(quotas) = &scene.registered_pages[Quotas::NAME] else {
            panic!("the quotas page");
        };
        let account = quotas.list.cards[0].accounts[0].key.clone();
        let input = phone_all::Input::Quotas(OnQuotas::Open(account.clone())).parcel();
        scene.command(Kind::Feature(OnFeature::Input(page, input)), None);
        let button = |scene: &Scene| {
            let Page::Quotas(quotas) = &scene.registered_pages[Quotas::NAME] else {
                panic!("the quotas page");
            };
            let account = quotas.open.as_ref().unwrap().page.as_ref().unwrap();
            format!("{:?}", account.resets.as_ref().unwrap().rows[0].button)
        };
        assert!(button(&scene).starts_with("Some(Blocked"));

        scene.clock.advance(crate::support::MINUTE);
        let refresh = phone_all::Input::Quotas(OnQuotas::Refresh).parcel();
        scene.command(Kind::Feature(OnFeature::Input(page, refresh)), None);
        let order = read(&mut scene);
        body["result"][0]["fetchedAt"] = json!(if ahead == 0 {
            "2027-01-15T08:32:00Z"
        } else {
            "2027-01-15T08:30:00Z"
        });
        scene.says(answered(&order, Ok(body.to_string().into_bytes())));
        assert_eq!(
            button(&scene),
            "Some(Hold)",
            "waiting card: {has_card}, clock: {ahead}"
        );
        let input = phone_all::Input::Quotas(OnQuotas::Held {
            account,
            kind: None,
        })
        .parcel();
        scene.command(Kind::Feature(OnFeature::Input(page, input)), None);
        let orders = std::mem::take(&mut scene.driver().orders);
        let changes = orders
            .iter()
            .filter_map(|order| match order {
                Order::Change { computer, call, .. }
                    if call.operation == "usage.use_saved_reset" =>
                {
                    Some(computer)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let [sent_to] = changes.as_slice() else {
            panic!(
                "the new hold was sent once (waiting card: {has_card}, clock: {ahead}); button: {}; resets: {:?}; orders: {orders:?}",
                button(&scene),
                scene.facts().saved_resets
            );
        };
        assert_eq!(sent_to.as_str(), key_of(1));
    }
}

/// The other computer hasn't been there since the start of the app, so nobody has heard of it yet. Its own guard must stand all the same,
/// or the person could use up a second saved reset there, which they never get back.
#[test]
fn the_guard_of_a_saved_reset_is_there_for_a_computer_that_was_not_seen() {
    let mut scene = Scene::new();
    scene.is_off = Some(1);
    scene.starts();
    let page = scene.open(0);
    let reset = SavedReset {
        provider: "claude".into(),
        account: "an account".into(),
        person: None,
        kind: None,
    };
    let use_it = Does::Tap(Tap {
        number: Number(1),
        computer: scene.facts().computers[0].id,
        change: Change::Known(Box::new(phone_changes::Tap::UseSavedReset(
            phone_changes::UseSavedReset::new(reset.clone(), None),
        ))),
        until: None,
    });
    scene.changed();
    scene.orders(page, vec![use_it]);
    let out = scene.changed();
    let may_use = |scene: &Scene| {
        let facts = scene.facts();
        let attic = facts.computer_with_key(&key_of(1).into()).expect("paired");
        let now = phone_core::Clock::now(&*scene.clock);
        let clocks = phone_changes::Now {
            steady: now.steady,
            real: now.real,
            lasting: facts.lasting(phone_feature::Now {
                steady: now.steady,
                real: now.real,
            }),
        };
        let id = phone_changes::ComputerId(attic.id.0);
        !matches!(
            facts
                .saved_resets
                .may_use(id, &reset, Some(clocks.lasting), clocks),
            MayUse::No(_)
        )
    };
    let cause = phone_core::UnknownCause::DeadlinePassed;
    scene.says(Report::ChangeEnded(out[0].0, ChangeEnd::Unknown(cause)));
    scene.is_off = None;
    scene.starts();
    assert!(!may_use(&scene), "nobody knows yet whether it was used");
    // The same when the first one goes, and the app ends in that moment.
    scene.is_off = Some(1);
    scene.starts();
    scene.command(Kind::Unpair(OnLeaving::Ask), Some(0));
    scene.command(Kind::Unpair(OnLeaving::Yes), Some(0));
    scene.says(Report::Membership(member_of([1])));
    scene.is_off = None;
    scene.starts();
    assert_eq!(scene.facts().computers.len(), 1);
    assert!(!may_use(&scene), "the phone has forgotten it");
}

fn hire(key: &str, instead_of: Option<&str>) -> HireRequest {
    HireRequest {
        key: key.into(),
        computer: key_of(0).into(),
        params: format!(r#"{{ "request_key":"{key}",  "name":"Kestrel"}}"#),
        standing: Standing::Free,
        instead_of: instead_of.map(Into::into),
    }
}

/// One press hires one Fonso, whatever becomes of the answer and of the app. So the same bytes go until the computer has said what it did.
#[test]
fn a_hire_goes_again_with_the_same_bytes_also_after_the_app_has_ended() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    assert_eq!(scene.hires(), []);
    scene.changed();
    let its = hire("key-1", None);
    scene.orders(page, vec![Does::Hire(its.clone())]);
    let out = scene.hired();
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0].1, its.params);
    let hiring = Stage::Hiring {
        waits_for_computer: false,
    };
    assert_eq!(scene.hires()[0].1.stage, hiring);

    scene.starts();
    let out = scene.hired();
    assert_eq!(out.len(), 1, "once more, and only once: {out:?}");
    assert_eq!(out[0].1, its.params);
    let [(key, now)] = &scene.hires()[..] else {
        panic!("one hire");
    };
    assert_eq!((&**key, &now.standing), ("key-1", &Standing::MayHaveHired));
    // Nobody can put it away before it's known whether somebody was hired.
    let page = scene.open(0);
    scene.orders(page, vec![Does::HireSeen("key-1".into())]);
    assert_eq!(scene.hires().len(), 1);

    let answer = br#"{"result":{"state":"started","agent_id":"agent_7"}}"#;
    let ended = ChangeEnd::Ran(phone_changes::Answer::Body(answer.to_vec()));
    scene.says(Report::ChangeEnded(out[0].0, ended));
    let heard = &scene.hires()[0].1.stage;
    assert!(
        matches!(heard, Stage::Rests(HeardOfHire::Started { .. })),
        "{heard:?}"
    );
    scene.orders(page, vec![Does::HireSeen("key-1".into())]);
    assert_eq!(scene.hires(), []);
    scene.starts();
    assert_eq!((scene.hires(), scene.hired()), (vec![], vec![]));
}

/// The form waits for a word about its hire, and this is the only one that it gets.
#[test]
fn a_hire_that_could_not_be_written_down_says_so_until_the_person_has_seen_it() {
    let mut scene = Scene::new();
    let page = scene.open(0);
    scene.changed();
    scene.core().storage_fails(Some(phone_core::Error::Full));
    scene.orders(page, vec![Does::Hire(hire("key-1", None))]);
    assert_eq!(scene.hired(), []);
    let stage = |scene: &Scene| scene.hires().pop().map(|(key, now)| (key, now.stage));
    let not_stored = Some(("key-1".to_owned(), Stage::NotStored { full: true }));
    assert_eq!(stage(&scene), not_stored);
    scene.core().storage_fails(None);
    scene.close(page);
    let page = scene.open(0);
    assert_eq!(
        stage(&scene),
        not_stored,
        "it stays with the page closed, too"
    );
    // The next one takes its place, and then goes itself.
    scene.orders(page, vec![Does::Hire(hire("key-2", Some("key-1")))]);
    assert_eq!(scene.hires().len(), 1);
    assert_eq!(scene.hired().len(), 1);
}

/// What was ordered and hasn't ended yet.
#[derive(Default)]
struct Owed {
    questions: BTreeSet<u64>,
    watches: BTreeSet<u64>,
    taps: BTreeSet<u64>,
}

/// Two features order anything at any time, while sessions end and computers answer or don't. Each thing has one end, and no computer
/// ever has more than its places.
#[test]
fn whatever_two_features_order_everything_ends_once() {
    cases("whatever_two_features_order", 60, |case| {
        let mut scene = Scene::new();
        let mut random = Random::new(case);
        let pages = [scene.open(0), scene.open(1)];
        scene.asked();
        let mut owed = [Owed::default(), Owed::default()];
        let mut out: BTreeMap<u64, (Session, bool)> = BTreeMap::new();
        let mut used = BTreeSet::new();
        let mut changes = Vec::new();
        let mut last = 0;
        for step in 0..150 {
            let is_ending = step >= 140;
            let which = random.below(2);
            match random.below(10) {
                0..5 if !is_ending => {
                    let mut orders = Vec::new();
                    for _ in 0..random.below(5) {
                        last += 1;
                        let at = random.below(2);
                        // Now and then one of a session that is long over.
                        let facts = scene.facts();
                        let session = facts.computers[at].session.unwrap_or(1);
                        let its = &mut owed[which];
                        orders.push(match random.below(5) {
                            0..2 => {
                                its.questions.insert(last);
                                ask(last, session)
                            }
                            2 => {
                                its.watches.insert(last);
                                watch(last, session)
                            }
                            3 => {
                                its.taps.insert(last);
                                tap(last, &scene, at, None)
                            }
                            _ => {
                                let any = its.questions.iter().chain(&its.watches);
                                let any: Vec<u64> = any.copied().collect();
                                let gone = if any.is_empty() {
                                    0
                                } else {
                                    random.one_of(&any)
                                };
                                its.questions.remove(&gone);
                                its.watches.remove(&gone);
                                Does::Forget(Number(gone))
                            }
                        });
                    }
                    scene.orders(pages[which], orders);
                }
                5 => {
                    let key = ComputerKey::from(key_of(random.below(2)));
                    scene.driver().has_a_session(&key);
                }
                6 => {
                    let link = scene.link(which);
                    scene.says(Report::SessionDown(link));
                }
                7 => {
                    let page = random.one_of(&[None, Some(pages[0]), Some(pages[1])]);
                    scene.on_top(page);
                }
                _ => {
                    let all: Vec<u64> = out.keys().copied().collect();
                    for number in all {
                        if random.once_in(2) {
                            let wire = phone_core::phone_chat::Number(number);
                            let (_, is_watch) = out[&number];
                            let report = match (is_watch, random.below(3)) {
                                (true, 0) => ChatReport::WatchEnded(wire, Ok(())),
                                (true, _) => ChatReport::Notice(wire, Vec::new()),
                                (false, 0) => ChatReport::TooSlow(wire),
                                (false, _) => ChatReport::Answered(wire, Ok(Vec::new())),
                            };
                            if !matches!(report, ChatReport::Notice(..)) {
                                out.remove(&number);
                            }
                            scene.says(Report::Feature(report));
                        }
                    }
                    for change in std::mem::take(&mut changes) {
                        let end = ChangeEnd::Ran(Said::Body(Vec::new()));
                        scene.says(Report::ChangeEnded(change, end));
                    }
                }
            }
            scene.settle();
            let orders = std::mem::take(&mut scene.driver().orders);
            for order in orders {
                match order {
                    Order::Feature(ChatOrder::Forget(number) | ChatOrder::Close(number)) => {
                        out.remove(&number.0);
                    }
                    Order::Feature(ChatOrder::Call {
                        number, session, ..
                    }) => {
                        assert!(used.insert(number.0), "a number is used twice");
                        out.insert(number.0, (session.0, false));
                    }
                    Order::Feature(ChatOrder::Watch {
                        number, session, ..
                    }) => {
                        assert!(used.insert(number.0), "a number is used twice");
                        out.insert(number.0, (session.0, true));
                    }
                    Order::Change { change, .. } => changes.push(change),
                    _ => {}
                }
            }
            let facts = scene.facts();
            // The driver ends by itself what was in a session.
            out.retain(|_, (session, _)| facts.computer_in(*session).is_some());
            for computer in facts.computers.iter() {
                let count = |is_watch| {
                    let its = out.values();
                    its.filter(|its| Some(its.0) == computer.session && its.1 == is_watch)
                        .count()
                };
                assert!(count(false) <= 3 && count(true) <= 4, "{out:?}");
            }
            for (its, owed) in owed.iter_mut().enumerate() {
                for event in scene.heard(its) {
                    match event {
                        Event::Answered(Number(it), _) => assert!(owed.questions.remove(&it)),
                        Event::WatchEnded(Number(it), _) => assert!(owed.watches.remove(&it)),
                        Event::Tapped(Number(it), _) => assert!(owed.taps.remove(&it)),
                        Event::Frame(Number(it), _) => assert!(owed.watches.contains(&it)),
                        _ => {}
                    }
                }
            }
        }
        // Both computers go, and nothing is left but the taps whose change has just gone out.
        for at in 0..2 {
            let link = scene.link(at);
            scene.says(Report::SessionDown(link));
        }
        for _ in 0..40 {
            scene.clock.advance(5 * SECOND);
            scene.settle();
        }
        for (its, owed) in owed.iter_mut().enumerate() {
            for event in scene.heard(its) {
                match event {
                    Event::Answered(Number(it), _) => assert!(owed.questions.remove(&it)),
                    Event::WatchEnded(Number(it), _) => assert!(owed.watches.remove(&it)),
                    Event::Tapped(Number(it), _) => assert!(owed.taps.remove(&it)),
                    _ => {}
                }
            }
            assert!(owed.questions.is_empty(), "{:?}", owed.questions);
            assert!(owed.watches.is_empty(), "{:?}", owed.watches);
            assert!(owed.taps.is_empty(), "{:?}", owed.taps);
        }
    });
}

/// Who is in a room can't be read from a computer that doesn't share its rooms. A sheet over the room hears why, as the page does, and it
/// ends when the computer offers them.
#[test]
fn why_an_open_room_cant_be_read_is_in_the_facts_until_it_can() {
    const ROOM: &str = "rm_1";
    let mut truth = Truth::default();
    truth.rooms.insert((0, ROOM.to_owned()), 3);
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    let mut scene = Scene::with(Some((truth, computers)));
    scene.driver().keeps_its_rooms = true;
    let sheet = scene.open(0);
    scene.command(Kind::Show(View::Room(ROOM.into())), None);
    scene.on_top(Some(sheet));
    // The watch is refused first. The reading that takes its place comes a little later.
    for _ in 0..40 {
        scene.clock.advance(SECOND);
        scene.settle();
    }
    let facts = scene.facts();
    let room = facts.open_room.as_ref().expect("the list names it");
    assert_eq!(room.members, None);
    assert_eq!(facts.room_trouble, Some(BoardTrouble::NotOffered));

    scene.driver().keeps_its_rooms = false;
    let link = scene.link(0);
    scene.says(Report::OperationsChanged(link));
    for _ in 0..5 {
        scene.clock.advance(SECOND);
        scene.settle();
    }
    let facts = scene.facts();
    let room = facts.open_room.as_ref().expect("it's open");
    assert!(room.members.is_some());
    assert_eq!(facts.room_trouble, None);

    scene.command(Kind::Show(View::Home), None);
    assert_eq!(scene.facts().room_trouble, None);
}

/// Whoever changes a room sees it as its page does, also from a sheet over that page, and never one that isn't open.
#[test]
fn the_open_room_is_in_the_facts_for_as_long_as_its_page_is_open() {
    const ROOM: &str = "rm_1";
    let mut truth = Truth::default();
    truth.rooms.insert((0, ROOM.to_owned()), 3);
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    let mut scene = Scene::with(Some((truth, computers)));
    let sheet = scene.open(0);
    assert_eq!(scene.facts().open_room, None);

    scene.command(Kind::Show(View::Room(ROOM.into())), None);
    scene.on_top(Some(sheet));
    let room = scene.facts().open_room.clone().expect("it's open");
    assert_eq!(
        (room.room.as_str(), room.computer.as_str()),
        (ROOM, &*key_of(0))
    );
    assert_eq!(room.members.as_ref().map(|members| members.len()), Some(4));
    assert!(room.may_leave);
    assert_eq!(room.looked, 0);

    let reads = |scene: &Scene| {
        let orders = std::mem::take(&mut scene.driver().orders).into_iter();
        let is_it = |order: &Order| matches!(order, Order::Read { calls, .. } if calls[0].operation == "rooms.read_for_user");
        orders.filter(is_it).count()
    };
    reads(&scene);
    let again = |mark| vec![Does::ReadsRoom(ROOM.into(), mark)];
    scene.orders(sheet, again(1));
    assert_eq!(
        scene.facts().open_room.as_ref().map(|its| its.looked),
        Some(1)
    );
    assert_eq!(reads(&scene), 1);

    // The computer hears that the person has read a refusal.
    let computer = scene.facts().computers[0].id;
    let owed = Small::PostSettled {
        room: ROOM.to_owned(),
        post: "send-1".to_owned(),
    };
    scene.orders(sheet, vec![Does::Owes(computer, owed)]);
    let params: Vec<String> = (scene.changed().into_iter())
        .map(|(_, params, _)| params)
        .collect();
    assert_eq!(params, [r#"{"roomId":"rm_1","sendId":"send-1"}"#]);

    scene.command(Kind::Show(View::Home), None);
    assert_eq!(scene.facts().open_room, None);
    scene.orders(sheet, again(2));
    assert_eq!(reads(&scene), 0);
}
