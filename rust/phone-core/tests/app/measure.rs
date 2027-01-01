//! How long one turn takes. It proves nothing and only prints, so it runs only when somebody asks for it:
//!
//! `cargo test --release -p phone-core --test app measure -- --ignored --nocapture`

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use phone_core::{
    Alarm, Clock, Computers, Config, DemoKeys, Driver, Given, Moment, Order, Outside, Report,
    Reports, SessionId, Stepped, Time, View, WatchId,
};
use phone_link::{Action, Event, Keeper};
use phone_views::{
    BoardSeen, DockCommand, Input, KeptBoard, Now, Part, Reach, Saved, StoreAction, ViewId, Views,
};
use serde_json::json;

use crate::computer::Computer;
use crate::entrance::{is_member, joined};
use crate::screens::Screens;
use crate::support::{Folder, START};
use crate::truth::{Truth, key_of};
use crate::world::{member_of, paired};

struct RealClock(Instant);

impl Clock for RealClock {
    fn now(&self) -> Time {
        let since = self.0.elapsed().as_millis() as i64;
        Time::unanchored(since, since, START + since)
    }

    fn sleep(&self, _: Moment, _: &Arc<Alarm>) -> Option<Duration> {
        unreachable!("nobody sleeps here")
    }
}

/// Answers at once, and remembers the watch of the fleet.
struct AtOnce {
    computer: Computer,
    truth: Truth,
    reports: Reports,
    fleet: Arc<Mutex<Option<(WatchId, Reports)>>>,
}

impl Driver for AtOnce {
    fn take(&mut self, order: Order) {
        match order {
            Order::Connect { link, .. } => self.reports.send(Report::SessionUp(link, SessionId(1))),
            // A watch of a feature. This computer never has anything to say there.
            Order::OpenWatch { call, .. } if call.service == "callosum" => {}
            Order::OpenWatch { watch, call, .. } => {
                if call.operation == "fleet.status_watch" {
                    let fleet = (watch, self.reports.clone());
                    *self.fleet.lock().expect("nobody panics with it") = Some(fleet);
                }
                for body in self.computer.open_watch(watch, &call, &self.truth) {
                    self.reports.send(Report::Notice(watch, body));
                }
            }
            Order::Read { reading, calls, .. } => {
                let bodies = calls
                    .iter()
                    .map(|call| self.computer.read(call, &self.truth));
                let bodies = bodies.collect();
                self.reports.send(Report::Answered(reading, bodies));
            }
            _ => {}
        }
    }
}

/// Another line of words from one Fonso, as its computer tells it.
fn notice(fonso: &str, number: usize) -> Vec<u8> {
    let board = json!({"statusText": format!("Line {number}"), "lanes": [], "truncated": false});
    let row = json!({"agentId": fonso, "board": board});
    let cursor = format!("run:{number}");
    json!({"kind": "changes", "cursor": cursor, "final": true, "agents": [row]})
        .to_string()
        .into_bytes()
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

const FONSOS: usize = 1_000;

fn rounds() -> usize {
    let rounds = std::env::var("PHONE_CORE_ROUNDS").ok();
    rounds.map_or(500, |rounds| rounds.parse().expect("a number"))
}

fn everybody() -> Truth {
    let mut truth = Truth::default();
    for _ in 0..FONSOS {
        truth.hire(0);
    }
    truth
}

/// How long the loop works on one notice among a thousand Fonsos, with these features beside the core.
fn one_turn(features: fn() -> Vec<phone_feature::Boxed>) -> Duration {
    let folder = Folder::new();
    is_member(folder.path(), &member_of(0..1));
    let fleet = Arc::new(Mutex::new(None));
    let its_fleet = fleet.clone();
    let config = Config {
        starts: 1,
        phone: phone_core::phone_join::GivenNames::default(),
        computers: Computers::Real,
        folder: folder.path().into(),
        cache_folder: folder.path().join("cache"),
        files_folder: folder.path().join("outgoing"),
        voice_folder: folder.path().join("voice"),
        has_microphone: true,
        sizes: crate::paintings::SIZES,
        app_version: "1.0".into(),
        fresh_cache: false,
        front: true,
        view: View::Home,
        network: Some(phone_core::PhoneNetwork::default()),
        seed: 1,
        on_screen: Vec::new(),
        open: None,
        decimal_mark: phone_core::phone_question::DecimalMark::Point,
    };
    let clock = Arc::new(RealClock(Instant::now()));
    let outside = Outside {
        demo_keys: DemoKeys::default(),
        clock: clock.clone(),
        driver: Box::new(move |reports, _| {
            reports.send(joined());
            let truth = everybody();
            Box::new(AtOnce {
                computer: Computer::new(0, &truth),
                truth,
                reports,
                fleet: its_fleet.clone(),
            })
        }),
        alerts: Arc::new(phone_core::phone_alerts::Alerts::new(
            &folder.path().join("alerts"),
            "1.0",
        )),
        recorder: phone_core::recorder(&config.cache_folder, clock.clone()),
        record: Arc::new(|_| {}),
        features: Arc::new(features),
        removes_computers: false,
    };
    let mut core = Stepped::open(config, outside, Arc::new(phone_core::Library));
    let mut screens = Screens::default();
    let settle = |core: &mut Stepped, screens: &mut Screens| {
        while core.turn() | core.store() {
            while let Some(given) = core.next(None) {
                if let Some(answer) = screens.take(given) {
                    core.command(answer);
                }
            }
        }
    };
    let everything = |screens: &Screens| {
        let rows = &screens.home.rows;
        rows.len() == FONSOS && rows.iter().all(|row| row.badge.exact)
    };
    while !everything(&screens) {
        settle(&mut core, &mut screens);
        std::thread::yield_now();
    }
    let (watch, reports) = fleet
        .lock()
        .expect("nobody panics with it")
        .clone()
        .expect("it's open");

    let turns = (0..rounds()).map(|number| {
        reports.send(Report::Notice(watch, notice("agent_0500", number)));
        let begun = Instant::now();
        assert!(core.turn());
        let took = begun.elapsed();
        while core.store() {}
        let mut batches = 0;
        while let Some(given) = core.next(None) {
            batches += u32::from(matches!(given, Given::Batch(_)));
            screens.take(given);
        }
        assert_eq!(batches, 1);
        took
    });
    median(turns.collect())
}

#[test]
#[ignore = "it only measures"]
fn how_long_one_notice_among_a_thousand_fonsos_takes() {
    println!("one turn of the loop: {:?}", one_turn(Vec::new));
    // Each of them hears that the facts have changed, whether or not its page is open.
    let with_all = one_turn(phone_all::all);
    println!("one turn of the loop with all features: {with_all:?}");

    // The same notice given to the pages alone.
    let truth = everybody();
    let mut computer = Computer::new(0, &truth);
    let mut views = Views::new(Saved::default());
    let now = Now {
        steady: 0,
        real: START,
    };
    views.handle(Input::Computers(vec![paired(0)]), now);
    let its = phone_core::ComputerKey::from(key_of(0));
    let reach = Reach::Answering;
    views.handle(
        Input::Reach {
            computer: its.clone(),
            reach,
        },
        now,
    );
    let parts = [
        (Part::Names, phone_link::Thing::Names),
        (Part::Places, phone_link::Thing::Places),
        (Part::Questions, phone_link::Thing::Questions),
        (Part::Approvals, phone_link::Thing::Approvals),
    ];
    for (part, _) in parts {
        let begun = views.begin(&its, part).expect("it's paired");
        let operation = match part {
            Part::Names => ("entorhinal", "agent.fleet_identity"),
            Part::Places => ("entorhinal", "agent.where_many"),
            Part::Questions => ("prefrontal", "ask.list_pending_for_user"),
            _ => ("cingulate", "consent.list_pending"),
        };
        let call = |params: String| phone_core::Call {
            service: operation.0,
            operation: operation.1,
            params,
        };
        let calls: Vec<phone_core::Call> = if part == Part::Places {
            let ids: Vec<&str> = begun.fonsos.iter().map(|id| id.as_str()).collect();
            let some = ids.chunks(64);
            some.map(|ids| call(json!({ "agentIds": ids }).to_string()))
                .collect()
        } else if part == Part::Approvals {
            let features = [
                phone_core::phone_approval::CLIENT_FEATURES.as_slice(),
                &["folder-choice"],
            ]
            .concat();
            vec![call(json!({ "clientFeatures": features }).to_string())]
        } else if part == Part::Questions {
            let reads = json!({ "clientFeatures": ["hire-change-titles"] });
            vec![call(reads.to_string())]
        } else {
            vec![call("{}".into())]
        };
        let bodies = calls
            .iter()
            .map(|call| computer.read(call, &truth))
            .collect();
        let answer = Input::Answer {
            computer: its.clone(),
            part,
            asked: begun.asked,
            bodies,
        };
        views.handle(answer, now);
    }
    let rows: Vec<_> = truth.fleet(0).into_values().collect();
    let resync = json!({"kind": "resync", "cursor": "run:0", "final": true, "agents": rows});
    let notice_of = |body| Input::Notice {
        computer: its.clone(),
        part: Part::Fleet,
        body,
    };
    views.handle(notice_of(resync.to_string().into_bytes()), now);
    for view in [ViewId::Home, ViewId::NeedsYou] {
        views.take(view);
    }
    let (mut handled, mut taken) = (Vec::new(), Vec::new());
    for number in 0..rounds() {
        let input = notice_of(notice("agent_0500", number + 1_000_000));
        let begun = Instant::now();
        views.handle(input, now);
        handled.push(begun.elapsed());
        let begun = Instant::now();
        assert!(views.take(ViewId::Home).is_some());
        taken.push(begun.elapsed());
    }
    println!("of it phone-views, handle: {:?}", median(handled));
    println!("of it phone-views, take:   {:?}", median(taken));

    // The same for the keeper alone.
    let mut keeper = Keeper::new(1);
    let one = phone_link::ComputerId(1);
    keeper.handle(Event::SignedIn(true), 0);
    keeper.handle(Event::Paired(vec![one]), 0);
    let link = keeper
        .handle(Event::Front, 0)
        .into_iter()
        .find_map(|action| match action {
            Action::Connect(_, link) => Some(link),
            _ => None,
        });
    let actions = keeper.handle(Event::SessionUp(link.expect("it connects")), 0);
    let watch = actions.into_iter().find_map(|action| match action {
        Action::OpenWatch {
            watch,
            thing: phone_link::Thing::Fleet,
            ..
        } => Some(watch),
        _ => None,
    });
    let watch = watch.expect("it watches the fleet");
    let handled = (0..rounds() as i64).map(|number| {
        let begun = Instant::now();
        keeper.handle(Event::Notice(watch), number);
        begun.elapsed()
    });
    println!("of it phone-link:          {:?}", median(handled.collect()));
}

/// A board of twenty lanes with eight steps each, in sentences of a usual length.
fn large_board(fonso: &str) -> KeptBoard {
    let item = |lane: usize, number: usize| {
        json!({
            "id": format!("it_{lane:02}{number:02}5ab21c3d"), "state": (["done", "active", "blocked", "pending"][number % 4]),
            "text": format!("Compare the numbers of week {number} with [the draft](/home/ada/plans/draft.md:{number}) and **say** what is missing"),
            "wait": {"on": "Bo", "ref": "item:agent_0001/it_1", "ref_state": "pending", "since_ms": START},
            "changed_at_ms": START, "follow_up": "Then tell the others in the room about it.",
        })
    };
    let lanes: Vec<_> = (0..20)
        .map(|lane| {
            let items: Vec<_> = (0..8).map(|number| item(lane, number)).collect();
            json!({
                "id": format!("ln_{lane:02}77ab21c3d"), "title": format!("The harbour, part {lane}"), "updated_at_ms": START,
                "status": "Half of it is measured. The rest waits for calm water and for a second boat.", "items": items,
            })
        })
        .collect();
    let body = json!({"agentId": fonso, "version": format!("bv2-{fonso}"), "laneBlocks": lanes});
    KeptBoard {
        computer: key_of(0).into(),
        fonso: fonso.into(),
        version: Some(format!("bv2-{fonso}")),
        body: body.to_string().into_bytes(),
        seen: BoardSeen {
            at: START,
            row: None,
            used: 1,
        },
    }
}

/// What it costs that the boards of all Fonsos are in memory from the start, and what one costs that goes by with the dock.
#[test]
#[ignore = "prints times"]
fn measure_fifty_boards_of_twenty_lanes() {
    let ids: Vec<String> = (0..50).map(|number| format!("agent_{number:04}")).collect();
    let boards: Vec<KeptBoard> = ids.iter().map(|id| large_board(id)).collect();
    let bytes: usize = boards.iter().map(|board| board.body.len()).sum();
    println!(
        "each has {} KB, all have {} KB",
        bytes / 50 / 1024,
        bytes / 1024
    );

    let folder = Folder::new();
    let opening = || phone_store::Opening {
        folder: folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    };
    let opens = |what: &str, count: usize| {
        let took = (0..30).map(|_| {
            let begun = Instant::now();
            let opened = phone_store::open(opening()).expect("the files are good");
            let took = begun.elapsed();
            assert_eq!(opened.restored.len(), count);
            took
        });
        println!(
            "opening the storage with {what}: {:?}",
            median(took.collect())
        );
    };
    drop(phone_store::open(opening()).expect("a new folder"));
    opens("no board", 0);
    let store = phone_store::open(opening()).expect("the files are good");
    let actions = boards.iter().cloned().map(StoreAction::Board).collect();
    store
        .cache
        .write(&phone_store::sort(actions).1)
        .expect("there is room");
    drop(store);
    opens("fifty boards", 50);

    let now = Now {
        steady: 0,
        real: START + 1,
    };
    let mut views = Views::new(Saved::default());
    views.handle(Input::Computers(vec![paired(0)]), now);
    let row = |id: &String| json!({"agentId": id, "displayName": id, "tag": "", "labels": [], "role": "head"});
    let rows: Vec<_> = ids.iter().map(row).collect();
    let names = json!({
        "agents": rows, "generation": 1, "incarnation": "run", "logPosition": 1, "token": "run:1", "unchanged": false,
    });
    views.handle(
        Input::Restored {
            computer: key_of(0).into(),
            part: Part::Names,
            body: names.to_string().into_bytes(),
            last_answer: START,
        },
        now,
    );
    let begun = Instant::now();
    for board in boards {
        views.handle(Input::RestoredBoard(board), now);
    }
    println!(
        "fifty boards from the disk into the pages: {:?}",
        begun.elapsed()
    );
    for way in ["the first time", "again"] {
        let mut took = Vec::new();
        for id in &ids {
            let begun = Instant::now();
            views.handle(Input::Dock(DockCommand::Passes(id.as_str().into())), now);
            let page = views.take(ViewId::Fonso(id.as_str().into()));
            took.push(begun.elapsed());
            assert!(page.is_some());
        }
        println!("one that goes by, {way}: {:?}", median(took));
    }
}
