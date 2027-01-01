//! Whether the player plays right, by the small world that both phone apps have for it, and whether a mistake in a world shows
//! when it's loaded.

use std::collections::BTreeMap;

use phone_core::phone_chat::Number;
use phone_core::phone_feature::Failure;
use phone_core::{Call, ChatOrder, ChatReport, LinkId, Order, Report, SessionId, WebNumber};
use phone_demo::{NoAnswer, Player};
use phone_link::{Action, ComputerId, Event, Keeper};
use serde_json::{Value, json};

use crate::files::{Folder, call};

const MINUTE: i64 = 60_000;

/// The number of a link.
fn a_link() -> LinkId {
    let mut keeper = Keeper::new(1);
    let paired = Event::Paired(vec![ComputerId(1)]);
    let actions = [Event::SignedIn(true), paired, Event::Front]
        .into_iter()
        .flat_map(|event| keeper.handle(event, 0));
    let link = actions.into_iter().find_map(|action| match action {
        Action::Connect(_, link) => Some(link),
        _ => None,
    });
    link.expect("the keeper connects to a computer")
}

/// A phone that is connected to the only computer, without a core.
pub struct Phone {
    pub player: Player,
    link: LinkId,
    session: SessionId,
    /// What each watch has brought, by its number. The watches are those of a chat, because everybody can make their numbers.
    pub heard: BTreeMap<u64, Vec<Value>>,
}

impl Phone {
    pub fn new(folder: &Folder, now: i64) -> Self {
        let world = folder.world(now).expect("a world without a mistake");
        let computer = world.membership().computers[0].key.clone();
        let mut player = Player::new(world);
        let link = a_link();
        player.take(Order::Connect { link, computer }, 0);
        let delay = player.world().delay;
        let reports = player.run(delay);
        let [Report::SessionUp(_, session), Report::Offers(..)] = reports[..] else {
            panic!("no session: {reports:?}")
        };
        Self {
            player,
            link,
            session,
            heard: BTreeMap::new(),
        }
    }

    fn computer(&self) -> phone_core::ComputerKey {
        self.player.world().membership().computers[0].key.clone()
    }

    pub fn watches(&mut self, number: u64, call: Call, now: i64) {
        self.heard.insert(number, Vec::new());
        let order = ChatOrder::Watch {
            number: Number(number),
            computer: self.computer(),
            session: self.session,
            call,
        };
        self.player.take(Order::Chat(order), now);
    }

    pub fn hears(&mut self, now: i64) {
        for report in self.player.run(now) {
            match report {
                Report::Chat(ChatReport::WatchStands(_)) => {}
                Report::Chat(ChatReport::Notice(Number(number), body)) => {
                    let body = serde_json::from_slice(&body).expect("it's JSON");
                    self.heard.get_mut(&number).expect("it's open").push(body);
                }
                other => panic!("only watches are open: {other:?}"),
            }
        }
    }
}

/// What must come back was written by hand, and not by a player.
#[test]
fn the_player_plays_as_the_format_says() {
    let folder = Folder::read("check");
    let expected = folder.json("expected.json");
    let now = expected["now"].as_i64().expect("a moment");
    let plays = expected["plays"].as_array().expect("a list");
    // It must make no difference whether somebody looks after each play or sleeps until the end.
    for is_asleep in [false, true] {
        let mut phone = Phone::new(&folder, now);
        let mut last = 0;
        for (number, play) in (0..).zip(plays) {
            let at = play["at"].as_i64().expect("a moment");
            last = at;
            if !is_asleep {
                phone.hears(at);
            }
            if let Some(operation) = play["watch"].as_str() {
                phone.watches(number, call(operation, &play["params"]), at);
                continue;
            }
            let operation = play["call"].as_str().expect("an operation");
            let what = format!("play {number}: {operation} at {at}");
            let answer = (phone.player).call(0, &call(operation, &play["params"]), at);
            match play["fails"].as_str() {
                Some("not offered") => assert_eq!(answer, Err(NoAnswer::NotOffered), "{what}"),
                Some("not ready") => assert_eq!(answer, Err(NoAnswer::NotReady), "{what}"),
                Some(other) => panic!("{what} fails with {other}"),
                None => {
                    let body = answer.unwrap_or_else(|why| panic!("{what}: {why:?}"));
                    let body: Value = serde_json::from_slice(&body).expect("it's JSON");
                    assert_eq!(body, play["gives"], "{what}");
                }
            }
        }
        phone.hears(last + MINUTE);
        for (number, play) in (0..).zip(plays) {
            if play.get("watch").is_some() {
                let heard = Value::from(phone.heard[&number].clone());
                assert_eq!(heard, play["gives"], "play {number}, asleep: {is_asleep}");
            }
        }
    }
    assert!(plays.len() >= 30, "only {} plays", plays.len());
}

#[test]
fn a_recorded_call_cannot_answer_a_session_bound_lookup() {
    let folder = Folder::read("check");
    let mut phone = Phone::new(&folder, 0);
    let look = phone_core::LookNumber(1);
    let oak = json!({"session": "oak", "text": "Hello", "clientMessageId": "c-1"});
    // Playing the recorded call would produce notices even if the player hid the reply.
    phone.watches(1, call("session.transcript_watch", &oak), 100);
    let initial = phone.player.run(200);
    assert!(matches!(
        initial.as_slice(),
        [
            Report::Chat(ChatReport::WatchStands(Number(1))),
            Report::Chat(ChatReport::Notice(Number(1), _))
        ]
    ));
    let order = Order::LookInSession {
        look,
        computer: phone.computer(),
        session: phone.session,
        call: call("session.enqueue_user_message", &oak),
        time: 1_000,
    };
    phone.player.take(order, 200);
    let reports = phone.player.run(200 + phone.player.world().delay);
    assert!(
        matches!(reports.as_slice(), [Report::Looked(id, None, None)] if *id == look),
        "{reports:?}"
    );
}

#[test]
fn media_prepare_answers_only_in_the_named_session() {
    let folder = Folder::read("check");
    let mut phone = Phone::new(&folder, 0);
    let look = phone_core::LookNumber(1);
    let delay = phone.player.world().delay;
    for (number, session) in [phone.session, SessionId(0)].into_iter().enumerate() {
        let now = (number as i64 + 1) * (1 + delay);
        phone.player.take(
            Order::LookInSession {
                look,
                computer: phone.computer(),
                session,
                call: Call {
                    service: "colliculus",
                    operation: "media.prepare",
                    params: r#"{"kind":"transcribe"}"#.to_owned(),
                },
                time: 5_000,
            },
            now,
        );
        let reports = phone.player.run(now + delay);
        match reports.as_slice() {
            [Report::Looked(id, Some(phone_core::Said::Body(body)), Some(from))]
                if session == phone.session =>
            {
                assert_eq!(
                    (*id, body.as_slice(), *from),
                    (look, b"{}".as_slice(), session)
                )
            }
            [Report::Looked(id, None, None)] if session != phone.session => assert_eq!(*id, look),
            other => panic!("unexpected answer for {session:?}: {other:?}"),
        }
    }
}

/// `delay` belongs to replies. A notice that comes of the same change is there first.
#[test]
fn a_reply_takes_its_time_and_a_notice_none() {
    let mut folder = Folder::read("check");
    folder.index(|index| index["delay"] = json!(40));
    let mut phone = Phone::new(&folder, 0);
    let oak = json!({"session": "oak", "text": "Hello", "clientMessageId": "c-1"});
    phone.watches(1, call("session.transcript_watch", &oak), 100);
    let reading = Order::Look {
        look: phone_core::LookNumber(1),
        computer: phone.computer(),
        call: call("session.enqueue_user_message", &oak),
        time: 1_000,
    };
    phone.player.take(reading, 200);
    let at = |player: &mut Player, now| {
        let names = player.run(now).into_iter().map(|report| match report {
            Report::Chat(ChatReport::WatchStands(_)) => "watch",
            Report::Chat(ChatReport::Notice(..)) => "notice",
            Report::Looked(..) => "reply",
            other => panic!("{other:?}"),
        });
        names.collect::<Vec<_>>()
    };
    assert_eq!(at(&mut phone.player, 200), ["watch", "notice", "notice"]);
    assert_eq!(at(&mut phone.player, 239), [""; 0]);
    assert_eq!(at(&mut phone.player, 240), ["reply"]);
}

/// A page that the core carries without knowing it gets the same as a chat. Both count from 1, so the same number twice is no mistake,
/// and closing the watch of the one leaves the other open.
#[test]
fn a_feature_gets_its_answers_and_notices_as_a_chat_does() {
    let folder = Folder::read("check");
    let mut phone = Phone::new(&folder, 0);
    let oak = json!({"session": "oak", "text": "Hello", "clientMessageId": "c-1"});
    let number = Number(1);
    let watch = |phone: &Phone| ChatOrder::Watch {
        number,
        computer: phone.computer(),
        session: phone.session,
        call: call("session.transcript_watch", &oak),
    };
    let (chat, feature) = (watch(&phone), watch(&phone));
    phone.player.take(Order::Chat(chat), 100);
    phone.player.take(Order::Feature(feature), 100);
    phone.player.run(100);
    let close = Order::Chat(ChatOrder::Close(number));
    phone.player.take(close, 100);
    let calls = |phone: &Phone, number, operation| {
        Order::Feature(ChatOrder::Call {
            number: Number(number),
            computer: phone.computer(),
            session: phone.session,
            call: call(operation, &oak),
            patience: 1_000,
        })
    };
    let sends = calls(&phone, 2, "session.enqueue_user_message");
    let unknown = calls(&phone, 3, "budget.read");
    phone.player.take(sends, 200);
    // It has reached the computer already, and ends like every other one.
    let back = Order::Feature(ChatOrder::TakeBack(Number(2)));
    phone.player.take(back, 200);
    phone.player.take(unknown, 200);
    let (mut notices, mut answers) = (0, Vec::new());
    for report in phone.player.run(400) {
        match report {
            Report::Feature(ChatReport::Notice(its, _)) if its == number => notices += 1,
            Report::Feature(ChatReport::Answered(its, answer)) => {
                answers.push((its.0, answer.is_ok()));
            }
            other => panic!("nobody has asked for it: {other:?}"),
        }
    }
    assert!(notices > 0, "the watch of the feature is still open");
    assert_eq!(answers, [(2, true), (3, false)]);
}

/// A page asks what a computer offers before it shows a button, so the world must say what it has and nothing else.
#[test]
fn a_session_says_what_the_world_has() {
    use phone_core::phone_feature::Offer;
    let world = Folder::read("alfonso").world(0).expect("no mistake");
    let mut player = Player::new(world);
    let computer = player.world().membership().computers[0].key.clone();
    let link = a_link();
    player.take(Order::Connect { link, computer }, 0);
    let reports = player.run(1_000);
    let offers = reports.iter().find_map(|report| match report {
        Report::Offers(_, announced) => Some(&announced.offers),
        _ => None,
    });
    let offers = offers.expect("right behind the session");
    let service = |operation: &str| {
        let mut all = phone_wire::operations::OPERATIONS.iter();
        let its = all.find(|(_, name, _)| *name == operation);
        its.expect("the app knows it").0
    };
    let of = |operation| offers.of(service(operation), operation);
    // One that is only read, one that is only watched, and one that only a line of `changes` answers.
    for operation in ["fleet.status", "ask.watch_pending_for_user", "rooms.post"] {
        assert_eq!(of(operation), Offer::Yes, "{operation}");
    }
    assert_eq!(of("shells.watch"), Offer::No);
}

/// A demo reaches no network, so the public catalog can't be read there.
#[test]
fn nobody_on_the_web_is_asked() {
    let mut phone = Phone::new(&Folder::read("check"), 0);
    let number = WebNumber(7);
    let web = Order::Web {
        number,
        path: "/v1/anything".into(),
        patience: 10_000,
    };
    phone.player.take(web, 100);
    let reports = phone.player.run(1_000);
    assert_eq!(reports, [Report::Web(number, Err(Failure::Lost))]);
}

/// A computer that is silent goes on, and says afterwards what has become of it.
#[test]
fn what_follows_goes_on_while_the_computer_is_silent() {
    let mut folder = Folder::read("check");
    folder.index(|index| {
        let steps = index["steps"].as_array_mut().expect("a list");
        steps.push(json!({"at": 4_500, "computer": "barn", "reachable": false}));
        steps.push(json!({"at": 9_000, "computer": "barn", "reachable": true}));
    });
    let mut phone = Phone::new(&folder, 0);
    let oak = json!({"session": "oak", "text": "Hello"});
    let sends = call("session.enqueue_user_message", &oak);
    phone.player.call(0, &sends, 1_000).expect("it's taken");
    phone.watches(1, call("session.transcript_watch", &oak), 1_000);
    phone.hears(4_000);
    assert_eq!(phone.heard[&1].len(), 1);
    let reports = phone.player.run(8_999);
    assert_eq!(
        reports,
        [Report::SessionDown(phone.link)],
        "its watches are over"
    );
    let page = call("session.transcript_page", &oak);
    let page = phone.player.call(0, &page, 9_500).expect("a page");
    let page: Value = serde_json::from_slice(&page).expect("it's JSON");
    let answer = &page["result"]["messages"][3];
    assert_eq!(answer["text"], "The hay is dry.");
    assert_eq!(
        answer["createdAtMs"], 6_200,
        "the moment at which it was due"
    );
}

#[test]
fn a_mistake_in_a_world_shows_when_it_is_loaded() {
    type Break = fn(&mut Folder);
    let cases: &[(&str, Break)] = &[
        ("its mark is", |folder| {
            folder.index(|index| index["mark"] = json!("another"));
        }),
        ("its format is 2", |folder| {
            folder.index(|index| index["format"] = json!(2));
        }),
        ("unknown field `colour`", |folder| {
            folder.index(|index| index["colour"] = json!("red"));
        }),
        ("unknown field `makes`", |folder| {
            folder.index(|index| index["steps"][0]["makes"] = json!([]));
        }),
        ("unknown field `answers`", |folder| {
            folder.index(|index| index["changes"][0]["answers"] = json!({}));
        }),
        ("unknown field `reachable`", |folder| {
            folder.index(|index| index["changes"][0]["then"][0]["reachable"] = json!(true));
        }),
        ("missing field `clock`", |folder| {
            folder.index(|index| _ = index.as_object_mut().unwrap().remove("clock"));
        }),
        ("missing field `reply`", |folder| {
            folder.index(|index| _ = index["changes"][0].as_object_mut().unwrap().remove("reply"));
        }),
        ("there is no file \"oak/none.json\"", |folder| {
            folder.index(|index| {
                index["steps"][0]["answers"]["fleet.status"] = json!("oak/none.json")
            });
        }),
        ("there is no file \"Hay.json\"", |folder| {
            folder.index(|index| index["steps"][0]["answers"]["fleet.status"] = json!("Hay.json"));
        }),
        ("there is no computer \"attic\"", |folder| {
            folder.index(|index| index["steps"][1]["computer"] = json!("attic"));
        }),
        ("there is no computer \"attic\"", |folder| {
            let post = json!({"computer": "attic", "room": "rm_1", "text": "Hello"});
            folder.index(|index| index["posts"] = json!([post]));
        }),
        ("\"barn\" has no list \"elm\"", |folder| {
            folder.index(|index| index["changes"][0]["adds"] = json!({"elm": ["oak/you.json"]}));
        }),
        ("\"barn\" has no list \"elm\"", |folder| {
            folder.put("oak/page.json", r#"{"result": ["@list.elm"]}"#);
        }),
        // Also in a file that is only sent once a fact holds.
        ("\"barn\" has no list \"elm\"", |folder| {
            folder.put("gate/answered.json", r#"{"result": "@list.elm"}"#);
        }),
        ("can't have \"@list.oak\"", |folder| {
            folder.put(
                "oak/hello.json",
                r#"{"createdAtMs": 1, "before": "@list.oak"}"#,
            );
        }),
        ("a list can't be called \"old oak\"", |folder| {
            folder.index(|index| index["lists"]["barn"]["old oak"] = json!([]));
        }),
        ("the steps aren't in the order of time", |folder| {
            folder.index(|index| index["steps"][0]["at"] = json!(5_000));
        }),
        (
            "what follows \"session.enqueue_user_message oak\"",
            |folder| {
                folder.index(|index| index["changes"][0]["then"][0]["after"] = json!(1_000));
            },
        ),
        ("\"names\" doesn't say how", |folder| {
            folder.index(|index| _ = index["names"].as_object_mut().unwrap().remove("ask.get"));
        }),
        ("hay.json: ", |folder| {
            folder.put("hay.json", "{\"result\": ")
        }),
        ("oak/you.json: ", |folder| {
            folder.put("oak/you.json", "not JSON")
        }),
        ("is a list's value and not JSON", |folder| {
            folder.put("oak/you.txt", "Hello");
            folder.index(|index| index["changes"][0]["adds"] = json!({"oak": ["oak/you.txt"]}));
        }),
        ("no file has a member \"readAt\"", |folder| {
            folder.index(|index| {
                index["moments"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("readAt"))
            });
        }),
        ("\"seenAt\" isn't a moment: \"yesterday\"", |folder| {
            folder.put("hay.json", r#"{"seenAt": "yesterday"}"#);
        }),
        ("\"seenAt\" isn't a moment: true", |folder| {
            folder.put("hay.json", r#"{"seenAt": [null, true]}"#);
        }),
        ("\"seenAt\" isn't a moment: 1.5", |folder| {
            folder.put("hay.json", r#"{"seenAt": 1.5}"#);
        }),
        ("stands in for itself in a circle", |folder| {
            folder.index(|index| {
                index["instead"]["gate/answered.json"] = json!({"never": "gate/open.json"});
            });
        }),
        ("isn't ready, so nothing else can come of it", |folder| {
            folder.index(|index| index["changes"][3]["makes"] = json!(["elm heard"]));
        }),
        ("only a computer that falls silent", |folder| {
            folder.index(|index| index["steps"][1]["restarts"] = json!(true));
        }),
    ];
    let whole = Folder::read("check");
    whole.world(0).expect("without a mistake it's loaded");
    for (expected, breaks) in cases {
        let mut folder = whole.clone();
        breaks(&mut folder);
        let mistake = folder.world(0).expect_err(expected).to_string();
        assert!(mistake.contains(expected), "{expected}: {mistake}");
    }
}

/// Everything in a world that looks like a moment close to its beginning has to be named as one, or it would stay behind when the
/// world is played on another day.
#[test]
fn no_moment_of_a_world_is_forgotten() {
    const YEAR: i64 = 366 * 24 * 60 * MINUTE;
    fn look(value: &Value, name: &str, starts_at: i64, names: &[Value], file: &str) {
        match value {
            Value::Array(values) => {
                let each = values.iter();
                each.for_each(|value| look(value, name, starts_at, names, file));
            }
            Value::Object(members) => {
                let each = members.iter();
                each.for_each(|(name, value)| look(value, name, starts_at, names, file));
            }
            Value::Number(number) => {
                let is_near = number
                    .as_i64()
                    .is_some_and(|at| (at - starts_at).abs() < YEAR);
                assert!(!is_near || names.contains(&name.into()), "{file}: {name}");
            }
            Value::String(text) => {
                let is = |at: usize, mark: u8| text.as_bytes().get(at) == Some(&mark);
                let is_one = is(4, b'-') && is(7, b'-') && is(10, b'T') && is(13, b':');
                assert!(!is_one || names.contains(&name.into()), "{file}: {name}");
            }
            _ => {}
        }
    }
    for world in ["alfonso", "world"] {
        let folder = Folder::read(world);
        let index = folder.json("index.json");
        let starts_at = index["starts_at"].as_i64().expect("a moment");
        let names = index["moments"].as_array().expect("a list");
        for file in folder.names().filter(|name| *name != "index.json") {
            look(&folder.json(file), "", starts_at, names, file);
        }
    }
}
