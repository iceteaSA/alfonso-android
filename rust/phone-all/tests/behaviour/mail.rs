use std::{collections::VecDeque, sync::Arc};

use phone_all::verify::{OnVerify, OpenVerify, Verify};
use phone_all::{Mail, MailPage, MailPlace, OnMail, OpenMail};
use phone_feature::{
    Change, Computer, ComputerId, Dispatch, Event, Facts, Feature, Found, Key, LONGEST_CHECK,
    Millis, Now, Number, Order, Random, SignEnd, Tap, TapEnd, world,
};
use phone_mail::view::Content;
use phone_wire::services::Extras;
use serde_json::{Value, json};

#[path = "../../../phone-mail/tests/support/mail.rs"]
mod fake;
use fake::{ADDRESS, AWAY, HOME, Services};

const FONSO: &str = "agent_0123456789abcdef";
const WALL: Millis = 1_798_586_540_000;
const SESSION: u64 = 10;

type Said = Vec<Order<OpenMail, MailPage>>;

struct App {
    feature: Mail,
    facts: Arc<Facts>,
    fake: Services,
    now: Now,
    page: Option<MailPage>,
    asks: VecDeque<(Number, u64, phone_feature::Call)>,
    watches: Vec<Number>,
    cancels: Vec<Number>,
}

impl App {
    fn new() -> Self {
        let offered = |id, machine: &'static str, session| Computer {
            machine: Some(machine.into()),
            extras: Extras {
                mail_delivery: true,
                mail_notices: true,
                gmail_addresses: true,
                ..Extras::default()
            },
            ..world::computer(id, "studio", Some(session))
        };
        let facts = Facts {
            computers: Arc::new([offered(1, HOME, SESSION), offered(2, AWAY, 20)]),
            fonsos: Arc::new([world::fonso(FONSO, "Garden", Some(ComputerId(1)))]),
            in_front: true,
            ..Facts::default()
        };
        Self {
            feature: Mail::new(Random::system()),
            facts: Arc::new(facts),
            fake: Services::default(),
            now: Now {
                steady: 100,
                real: WALL,
            },
            page: None,
            asks: VecDeque::new(),
            watches: Vec::new(),
            cancels: Vec::new(),
        }
    }

    fn send(&mut self, event: Event<OpenMail, OnMail>) -> Said {
        let orders = self.feature.hears(event, &self.facts, self.now);
        for order in &orders {
            match order {
                Order::Ask {
                    number,
                    session,
                    call,
                    patience,
                } => {
                    assert_eq!(*patience, 30_000);
                    self.asks.push_back((*number, *session, call.clone()));
                }
                Order::Watch { number, .. } => self.watches.push(*number),
                Order::Forget(number) => self.cancels.push(*number),
                Order::Shows(_, page) => self.page = Some(page.clone()),
                _ => {}
            }
        }
        orders
    }

    fn open(&mut self, number: u64, place: MailPlace) -> Said {
        self.send(Event::Opened(
            number,
            OpenMail {
                fonso: FONSO.into(),
                place,
            },
        ))
    }

    fn replies(&mut self) -> Vec<Tap> {
        let mut taps = Vec::new();
        for _ in 0..100 {
            let Some((number, session, call)) = self.asks.pop_front() else {
                return taps;
            };
            let params: Value = serde_json::from_str(&call.params).unwrap();
            let machine = if session == 20 { AWAY } else { HOME };
            let reply = self.fake.read(
                machine,
                session,
                call.service,
                call.operation,
                &params,
                self.now.real,
            );
            taps.extend(
                self.send(Event::Answered(number, Ok(reply.to_string().into_bytes())))
                    .into_iter()
                    .filter_map(|order| {
                        if let Order::TapOnce(tap) = order {
                            Some(tap)
                        } else {
                            None
                        }
                    }),
            );
        }
        panic!("the services have answered but Mail is still asking");
    }

    fn page(&self) -> &Content {
        self.page.as_ref().unwrap().page.as_deref().unwrap()
    }

    fn ready_to_commit(&mut self) -> Tap {
        self.open(1, MailPlace::Page);
        self.replies();
        let Content::List(list) = self.page() else {
            panic!("the assignment list")
        };
        self.send(Event::Input(1, OnMail::Pressed(list.assign.key)));
        self.replies();
        let Content::Pick(pick) = self.page() else {
            panic!("the picker")
        };
        let key = pick
            .rows
            .iter()
            .find(|row| row.mailbox.address.as_str() == ADDRESS && row.why_not.is_none())
            .unwrap()
            .key;
        self.send(Event::Input(1, OnMail::Picked(key)));
        self.replies();
        let Content::Rule(rule) = self.page() else {
            panic!("the rule")
        };
        self.send(Event::Input(1, OnMail::SawEnd(rule.boxes.unwrap())));
        let Content::Rule(rule) = self.page() else {
            panic!("the rule")
        };
        let main = rule.main.as_ref().unwrap();
        assert!(main.checks && main.works);
        self.send(Event::Input(1, OnMail::Pressed(main.key)));
        let [tap]: [Tap; 1] = self
            .replies()
            .try_into()
            .expect("only the reviewed change goes out");
        tap
    }

    fn reconnect(&mut self) {
        let computers = &mut Arc::make_mut(&mut self.facts).computers;
        Arc::make_mut(computers)[0].session = Some(SESSION + 1);
        self.send(Event::Facts);
    }
}

#[test]
fn mail_row_and_page_share_the_visit_and_watch_stands_invalidates_the_list() {
    let mut app = App::new();
    let row = app.open(1, MailPlace::Row);
    let Some(key) = row.iter().find_map(|it| {
        if let Order::Find(key) = it {
            Some(key.clone())
        } else {
            None
        }
    }) else {
        panic!("first visit reads the seal")
    };
    let kept = app.send(Event::Found(key, Found::Nothing));
    assert!(kept.is_empty());
    app.replies();
    assert_eq!(app.page.as_ref().unwrap().row.addresses, Some(0));
    assert!(app.page.as_ref().unwrap().page.is_none());
    assert!(
        !app.open(2, MailPlace::Page)
            .iter()
            .any(|it| matches!(it, Order::Find(_)))
    );
    assert_eq!(app.page.as_ref().unwrap().row.addresses, Some(0));
    app.replies();
    let watch = app.watches[0];
    assert!(app.send(Event::WatchStands(watch)).iter().any(
        |it| matches!(it, Order::Ask { call, .. } if call.operation == "mail.assignments_read")
    ));
    app.send(Event::Closed(2));
    assert!(app.cancels.contains(&watch));
    assert!(
        !app.open(3, MailPlace::Row)
            .iter()
            .any(|it| matches!(it, Order::Find(_)))
    );
    assert!(app.page.as_ref().unwrap().page.is_none());
}

#[test]
fn mail_a_queued_commit_cannot_leave_on_the_next_session_or_in_a_new_feature() {
    let mut app = App::new();
    let tap = app.ready_to_commit();
    let Change::Call { call, check, .. } = &tap.change else {
        panic!("a feature call")
    };
    assert_eq!(call.operation, "mail.commit");
    assert_eq!(*check, Some(LONGEST_CHECK));
    assert_eq!(tap.until, Some(app.now.steady + 30_000));
    app.reconnect();
    assert!(!app.feature.may_dispatch(tap.number));
    assert_eq!(
        app.feature.begin_dispatch(tap.number, app.now),
        Dispatch::Refuse
    );
    assert_eq!(
        Mail::new(Random::system()).begin_dispatch(tap.number, app.now),
        Dispatch::Refuse
    );
    assert!(
        app.asks
            .iter()
            .all(|(_, _, call)| call.operation != "mail.result")
    );
    assert_eq!(app.fake.committed, 0);
}

#[test]
fn mail_commit_lists_its_questions_and_waits_for_a_press_for_unknown_words() {
    let mut app = App::new();
    let tap = app.ready_to_commit();
    let Change::Call { call, expects, .. } = &tap.change else {
        panic!("a feature call")
    };
    assert_eq!(call.operation, "mail.commit");
    assert_eq!(
        *expects,
        [
            ("entorhinal", "ask_mail_assign"),
            ("entorhinal", "ask_mail_move"),
            ("entorhinal", "ask_mail_widen"),
            ("entorhinal", "ask_mail_assign_and_limit"),
            ("entorhinal", "ask_mail_move_and_limit"),
        ]
    );
    let mut facts = (*app.facts).clone();
    let studio = &mut Arc::make_mut(&mut facts.computers)[0];
    let key = studio.key.clone();
    studio.words_presence = true;
    studio.signing = super::verify::signing(&key);
    studio.offers = phone_feature::Offers::new([("callosum", "callosum.presence_watch")], true);
    let facts = Arc::new(facts);
    let mut verify = Verify::new(Random::system());
    verify.hears(Event::Facts, &facts, app.now);
    let orders = verify.hears(
        Event::Found(Key::passing("closed"), Found::Nothing),
        &facts,
        app.now,
    );
    let watch = orders
        .into_iter()
        .find_map(|order| match order {
            Order::Watch {
                number,
                session: SESSION,
                ..
            } => Some(number),
            _ => None,
        })
        .expect("the watch on the reviewed session");
    verify.hears(Event::WatchStands(watch), &facts, app.now);
    assert_eq!(
        app.feature.begin_dispatch(tap.number, app.now),
        Dispatch::Only(SESSION)
    );
    verify.hears(
        Event::Expects(key.clone(), SESSION, tap.number.0, expects),
        &facts,
        app.now,
    );

    let cases: Value = serde_json::from_str(include_str!(
        "../../../phone-verify/fixtures/presence-words-v1/cases.json"
    ))
    .unwrap();
    let mut notice = cases["words_watch"]["notices"][0].clone();
    notice["computer"] = key.as_str().into();
    notice["pairing_id"] = format!("{}:1", &key.as_str()[..8]).into();
    notice["expires_at_ms"] = (app.now.real + 290_000).into();
    notice["words"] = json!({"module": "entorhinal", "code": "ask_mail_assign"});
    let orders = verify.hears(
        Event::Frame(watch, notice.to_string().into_bytes()),
        &facts,
        app.now,
    );
    assert!(orders.contains(&Order::Calls(OpenVerify::ByItself)));
    let orders = verify.hears(Event::Opened(2, OpenVerify::ByItself), &facts, app.now);
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Order::Sign { .. }))
    );
    let sheet = orders
        .iter()
        .find_map(|order| match order {
            Order::Shows(_, page) => page.sheet.as_ref(),
            _ => None,
        })
        .expect("a sheet with the original summary");
    assert_eq!(sheet.approve, phone_verify::Approve::Works);
    assert!(matches!(sheet.asks, phone_verify::Asks::Text(_)));
    app.now.steady = sheet.works_from;
    let orders = verify.hears(
        Event::Input(2, OnVerify::Touch(sheet.id, phone_verify::Touch::Approve)),
        &facts,
        app.now,
    );
    let (number, signature) = orders
        .into_iter()
        .find_map(|order| match order {
            Order::Sign { number, bytes, .. } => {
                Some((number, SignEnd::Signature(super::verify::sign(&bytes))))
            }
            _ => None,
        })
        .expect("one press starts the check");
    let orders = verify.hears(Event::Signed(number, signature), &facts, app.now);
    let answer = orders
        .into_iter()
        .find_map(|order| match order {
            Order::Ask {
                number,
                session: SESSION,
                call,
                ..
            } if call.operation == "callosum.presence_answer" => Some(number),
            _ => None,
        })
        .expect("the signed answer on the commit's session");
    verify.hears(Event::Answered(answer, Ok(b"{}".to_vec())), &facts, app.now);
    let committed = app.fake.commit(
        HOME,
        SESSION,
        &serde_json::from_str(&call.params).unwrap(),
        app.now.real,
    );
    verify.hears(
        Event::ExpectsNoMore(key, SESSION, tap.number.0, true),
        &facts,
        app.now,
    );
    app.send(Event::Tapped(
        tap.number,
        TapEnd::Done(committed.to_string().into_bytes()),
    ));
    assert_eq!(app.fake.committed, 1);
}

#[test]
fn mail_a_lost_commit_result_is_read_once_the_connection_returns_and_settles_after_close() {
    let mut app = App::new();
    let tap = app.ready_to_commit();
    assert_eq!(
        app.feature.begin_dispatch(tap.number, app.now),
        Dispatch::Only(SESSION)
    );
    assert_eq!(
        app.feature.begin_dispatch(tap.number, app.now),
        Dispatch::Refuse
    );
    let Change::Call { call, .. } = tap.change else {
        panic!("a feature call")
    };
    app.fake.commit(
        HOME,
        SESSION,
        &serde_json::from_str(&call.params).unwrap(),
        app.now.real,
    );
    app.send(Event::Closed(1));
    app.reconnect();
    app.send(Event::Tapped(tap.number, TapEnd::MayHaveRun));
    app.now.steady += 1_000;
    app.now.real += 1_000;
    app.send(Event::Wakes);
    assert!(
        app.asks
            .iter()
            .any(|(_, session, call)| *session == SESSION + 1 && call.operation == "mail.result")
    );
    assert!(
        app.replies().is_empty(),
        "settlement does not send another commit"
    );
    assert_eq!(app.feature.wake_at(), None);
    assert_eq!(app.fake.committed, 1);
    let orders = app.open(2, MailPlace::Row);
    assert!(
        orders.iter().any(|it| matches!(it, Order::Find(_))),
        "the settled visit is gone"
    );
    assert!(!format!("{:?}", app.feature).contains(ADDRESS));
    assert_eq!(
        app.fake.source_reads,
        [
            (HOME.into(), "plexus"),
            (HOME.into(), "cerebellum"),
            (AWAY.into(), "plexus"),
            (AWAY.into(), "cerebellum")
        ]
    );
}

#[test]
fn mail_only_keeps_one_sealed_snapshot_and_drops_it_when_its_fonso_goes() {
    let mut app = App::new();
    let first = app.open(1, MailPlace::Row);
    let key = first
        .iter()
        .find_map(|order| match order {
            Order::Find(key) => Some(key.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(key, phone_feature::Key::sealed(FONSO));
    app.send(Event::Found(key.clone(), Found::Nothing));
    app.replies();
    Arc::make_mut(&mut app.facts).fonsos = Arc::default();
    let orders = app.send(Event::Facts);
    assert!(orders.iter().any(|order| matches!(order, Order::Keep { key: found, about: None, value: None } if *found == key)));
}
