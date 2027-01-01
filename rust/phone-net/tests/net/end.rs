//! The end of the driver: ordered, at any moment, and by a panic.

use std::thread;
use std::time::Duration;

use phone_core::{Order, Report, Told};
use phone_net::fakes::{Device, Reply, Seen, ServiceSeen};
use phone_net::{AccountLine, Line, LinkLine};

use crate::scene::*;

#[test]
fn it_says_goodbye_everywhere_and_then_nothing_more() {
    let mut scene = Scene::still();
    // Take the initial roster before pairing so the driver has a change to report.
    scene.standing();
    let computers = [scene.computer(), scene.computer()];
    let keys = computers
        .each_ref()
        .map(|computer| scene.phone.pairs(computer));
    scene.order(Order::MembersChanged);
    let links = keys.each_ref().map(|key| scene.connect(key));
    scene.order(Order::Account(true));
    // The roster and the link handshakes run independently; each must report before shutdown.
    let mut roster = false;
    let mut sessions = [None; 2];
    for _ in 0..3 {
        match scene.next() {
            Report::Membership(membership) if !roster => {
                assert!(membership.signed_in);
                assert_eq!(membership.computers.len(), keys.len());
                for key in &keys {
                    assert!(
                        membership
                            .computers
                            .iter()
                            .any(|computer| computer.key == *key)
                    );
                }
                roster = true;
            }
            Report::SessionUp(link, session) => {
                let at = links
                    .iter()
                    .position(|its| *its == link)
                    .expect("one of the two links");
                assert!(sessions[at].replace(session).is_none());
            }
            other => panic!("expected one roster and two sessions, got {other:?}"),
        }
    }
    assert!(roster);
    let [Some(session), Some(_)] = sessions else {
        panic!("both computers must have a session");
    };
    let service = scene.service.clone();
    computers[0].answers("ask.list", |_| Reply::Later);
    computers[0].answers("ask.answer", |_| Reply::Later);
    scene.read(session, &[call(READ, "{}")], LONG);
    scene.watch(session, "{}");
    scene.change(&keys[0], call(CHANGE, "{}"), LONG);
    scene.asked(&computers[0], 2);
    scene.drop_driver();
    for computer in &computers {
        scene.sees(computer, |log| {
            log.contains(&Seen::Goodbye(0, "fed_shutdown".to_owned()))
        });
    }
    assert_eq!(scene.told(), Told::DriverGone);
    scene.until(service.until(|log| log.contains(&ServiceSeen::Over(0))));
}

/// Nobody answers the goodbye there, and the library would wait ten seconds for it.
#[test]
fn a_computer_that_doesnt_answer_holds_up_nothing() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.falls_silent();
    scene.drop_driver();
    scene.pass(Duration::from_millis(1_600));
    assert_eq!(scene.told(), Told::DriverGone);
}

/// Numbers by chance that are the same in each run.
struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) % end
    }
}

/// Each run is dropped at another moment: before anything, in a handshake, in the middle of a list, a reading, a write.
/// `PHONE_NET_CASES` asks for another number of runs than a hundred.
#[test]
fn dropped_at_a_hundred_random_moments() {
    let runs = std::env::var("PHONE_NET_CASES");
    let runs = runs.map_or(100, |runs| runs.parse().expect("a number"));
    for seed in 0..runs {
        let mut random = Random(seed);
        let mut scene = Scene::real();
        let computer = scene.computer();
        let key = scene.phone.pairs(&computer);
        scene
            .service
            .lists(&[Device::new(computer.key(), "studio")]);
        scene.order(Order::Account(true));
        let link = scene.connect(&key);
        // Without a session there's a moment, too: the change before it ends at once.
        scene.change(&key, call(CHANGE, "{}"), LONG);
        let mut session = None;
        for _ in 0..random.below(30) {
            // Some moments pass by themselves, and some with something new.
            for _ in 0..random.below(1_000) {
                thread::yield_now();
            }
            if let Some(Told::Report(report)) = scene.heard.next(Duration::ZERO)
                && let Report::SessionUp(_, its) = report
            {
                session = Some(its);
            }
            match (random.below(7), session) {
                (0, Some(session)) => {
                    scene.read(session, &[call(READ, "{}"), call(READ_TOO, "{}")], LONG);
                }
                (1, Some(session)) => {
                    scene.watch(session, "{}");
                }
                (2, _) => {
                    scene.change(&key, call(CHANGE, "{}"), LONG);
                }
                (3, _) => {
                    computer.notify("ask.watch", b"news");
                }
                (4, _) => scene.order(Order::Check(link)),
                (5, _) => {
                    let name = format!("studio {}", random.below(100));
                    let device = Device::new(computer.key(), &name);
                    scene.service.lists(&[device]);
                }
                _ if random.below(4) == 0 => computer.breaks(),
                _ => {}
            }
        }
        scene.drop_driver();
        // What it told before is there now. From here on there's only one thing to hear.
        let mut told = scene.heard.next(Duration::ZERO);
        while let Some(Told::Report(_)) = told {
            told = scene.heard.next(Duration::ZERO);
        }
        assert_eq!(
            told.unwrap_or_else(|| scene.told()),
            Told::DriverGone,
            "seed {seed}"
        );
        // Its thread is at its end, and nobody holds the store any more.
        let folder = scene.phone.folder();
        drop(scene);
        assert!(folder.open().is_ok(), "seed {seed}");
    }
}

#[test]
fn a_panic_in_any_task_stops_the_driver() {
    type Which = fn(&Line) -> bool;
    let deaths: [(&str, Which); 7] = [
        ("the desk", |line| *line == Line::Begun),
        ("the links", |line| *line == Line::Link(1, LinkLine::Up)),
        ("a check", |line| {
            matches!(line, Line::Link(_, LinkLine::Checked(_)))
        }),
        ("the account", |line| {
            *line == Line::Account(AccountLine::List)
        }),
        ("a watch", |line| matches!(line, Line::WatchOpened(..))),
        ("a reading", |line| {
            matches!(
                line,
                Line::Called {
                    operation: "ask.list",
                    ..
                }
            )
        }),
        ("a change", |line| {
            matches!(
                line,
                Line::Called {
                    operation: "ask.answer",
                    ..
                }
            )
        }),
    ];
    for (name, which) in deaths {
        let mut scene = Scene::dying(which);
        let computer = scene.computer();
        let key = scene.phone.pairs(&computer);
        scene.order(Order::Account(true));
        let link = scene.connect(&key);
        loop {
            match scene.told() {
                Told::DriverGone => break,
                Told::Report(Report::SessionUp(_, session)) => {
                    scene.order(Order::Check(link));
                    scene.watch(session, "{}");
                    scene.read(session, &[call(READ, "{}")], LONG);
                    scene.change(&key, call(CHANGE, "{}"), LONG);
                }
                Told::Report(_) => {}
            }
        }
        let died = |line: &Line| matches!(line, Line::Died(why) if why == "this one dies");
        assert!(scene.record().iter().any(died), "{name}");
        // Orders go nowhere, and that's all.
        scene.connect(&key);
        drop(scene);
    }
}
