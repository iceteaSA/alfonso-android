//! Commands with "/" in a chat, through the whole core: one run for each press, a true word about it after every start, and a chat that
//! never waits for them.

use std::collections::BTreeMap;
use std::sync::Mutex;

use phone_core::phone_approval::Checked;
use phone_core::phone_changes::{RunCommand, Tap};
use phone_core::phone_commands::{Doing, How, PreviewState, SummaryStep, WhyNothing};
use phone_core::{End, Error, Kind, OnCommands, Refused, View};
use serde_json::{Value, json};

use crate::agree::any_time;
use crate::changing::Manner;
use crate::chats::{ends_and_opens, talking};
use crate::slash::Claim;
use crate::support::{DAY, HOUR, MINUTE, SECOND, cases};
use crate::world::World;

/// Chats whose computers have commands. The first one is open, and everything has come.
fn with_commands(computers: usize, fonsos: usize, case: u64) -> (World, Vec<String>) {
    let (mut world, ids) = talking(computers, fonsos, case);
    world.slash.is_open = true;
    world.opens_the_chat(&ids[0]);
    world.run(5 * SECOND);
    (world, ids)
}

fn is_reversible(command: &str) -> bool {
    let number: u32 = command[1..].parse().expect("a number");
    number % 4 < 2
}

fn end_of(world: &World) -> Option<How> {
    let page = world.commands_page()?.1;
    page.page.end.as_ref().map(|end| end.how.clone())
}

fn asked(world: &World, operation: &str) -> Vec<Value> {
    let asked = world.slash.asked.iter();
    let asked = asked.filter(|(its, _)| *its == operation);
    asked.map(|(_, params)| params.clone()).collect()
}

#[test]
fn a_command_goes_from_the_slash_to_its_end() {
    let (mut world, _) = with_commands(1, 1, 1);
    world.slash.ends_with = Some("applied");
    // The list is there before anybody wants it, and nothing is on the page.
    assert_eq!(asked(&world, "commands.list").len(), 1);
    assert!(world.screens.commands.is_none());

    world.types_a_slash();
    world.run(SECOND);
    let page = &world.commands_page().expect("a list").1.page;
    assert_eq!(page.list.len(), 8);
    let chosen = page.list[1].key.clone();
    world.with_commands(OnCommands::Field {
        text: "/Command 1".into(),
        has_more: false,
    });
    world.run(SECOND);
    assert_eq!(world.commands_page().expect("a page").1.page.list.len(), 1);

    world.with_commands(OnCommands::Pick(chosen));
    world.run(SECOND);
    let page = world.commands_page().expect("a card").1;
    // The text goes from the field, and the command stands there.
    assert_eq!(page.emptied, 1);
    let card = page.page.card.as_ref().expect("a card");
    assert_eq!(card.preview.state, PreviewState::IsThere);
    let press = world.presses_run(false).expect("there's a button");
    world.run(5 * SECOND);
    assert_eq!(end_of(&world), Some(How::Applied));
    assert_eq!(world.commands_page().expect("a page").1.emptied, 1);
    let run = &world.slash.presses[&press].run;
    let (params, _) = run.as_ref().expect("it has left");
    assert_eq!(params["request_id"], format!("{press:016x}"));
    assert_eq!(params["subject"]["kind"], "session");
    assert_eq!(world.tally.operations["commands.run"], 1);

    world.with_commands(OnCommands::Dismiss);
    world.run(SECOND);
    assert_eq!(end_of(&world), None);
    // Nothing is left for the next start.
    ends_and_opens(&mut world);
    world.run(MINUTE);
    assert_eq!(world.screens.commands, None);
    let app = world.screens.app.as_ref().expect("the page");
    assert!(app.untold.is_empty());
}

#[test]
fn only_a_page_runs_a_command() {
    let (mut world, _) = with_commands(1, 1, 2);
    let json = |text: &str| {
        let raw = serde_json::value::RawValue::from_string(text.to_owned());
        raw.expect("it's JSON").into()
    };
    let tap = Tap::RunCommand(RunCommand {
        module: "garden".into(),
        command: "c0".into(),
        subject: json("{}"),
        args: json("{}"),
        preview: "v1".into(),
    });
    let id = world.command_at(0, Kind::Tap(tap));
    // And an input for another opening of the chat does nothing.
    let page = world.screens.chat.as_ref().expect("the chat").number;
    let slash = OnCommands::Field {
        text: "/".into(),
        has_more: false,
    };
    let input = phone_core::PageInput::Commands(slash);
    world.command(Kind::OnPage(page + 1, input));
    world.run(MINUTE);
    let refused = End::Refused(Refused::Malformed);
    assert_eq!(world.screens.ends[&id], refused);
    assert!(world.screens.commands.is_none());
    assert!(world.slash.presses.is_empty());
}

#[test]
fn a_command_that_destroys_waits_for_the_person_twice() {
    let (mut world, _) = with_commands(1, 1, 3);
    world.slash.ends_with = Some("applied");
    let command = world.picks_a_command(|id| id.ends_with('3') || id.ends_with('7'));
    world.presses_run(true);
    world.run(SECOND);
    assert_eq!(world.screens.run_checks.len(), 1);
    // Android's page takes the app out of the front, and its computers stay connected.
    world.go_back();
    world.run(40 * SECOND);
    assert!(world.account);
    assert!(!world.tally.operations.contains_key("commands.run"));
    world.go_front();
    world.answers_the_check_to_run(Checked::Verified);
    world.run(3 * SECOND);
    let card = world.commands_page().expect("a page").1.page.card.clone();
    let waits = card.and_then(|card| card.doing);
    assert!(
        matches!(waits, Some(Doing::WaitsForApproval)) || end_of(&world) == Some(How::Applied),
        "{waits:?}"
    );
    world.run(6 * MINUTE);
    assert_eq!(end_of(&world), Some(How::Applied));
    assert_eq!(world.slash.count(&command), 1);

    // Whoever leaves the chat has the check closed, and nothing runs.
    let command = world.picks_a_command(|id| id.ends_with('3') || id.ends_with('7'));
    world.presses_run(true);
    world.run(SECOND);
    assert_eq!(world.screens.run_checks.len(), 1);
    world.show(View::Home);
    world.run(MINUTE);
    assert!(world.screens.run_checks.is_empty());
    assert_eq!(world.slash.count(&command), 0);
}

/// Whoever unlocks the phone may be somebody else, and doesn't have the card in front of them.
#[test]
fn what_was_allowed_before_the_phone_was_locked_and_has_not_left_never_does() {
    let (mut world, _) = with_commands(1, 1, 4);
    let command = world.picks_a_command(|id| id.ends_with('3') || id.ends_with('7'));
    world.presses_run(true);
    world.run(SECOND);
    world.vanish(0, 0);
    world.run(SECOND);
    world.answers_the_check_to_run(Checked::Verified);
    world.run(SECOND);
    world.lock();
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(world.slash.count(&command), 0);
    assert!(
        world
            .slash
            .presses
            .values()
            .all(|press| press.run.is_none())
    );
    let card = world.commands_page().expect("a page").1.page.card.clone();
    let notice = card.expect("the card").notice;
    let nothing = phone_core::phone_commands::Notice::NothingRan(WhyNothing::NotReached);
    assert_eq!(notice, Some(nothing));
}

/// The app ends after each single thing that follows a press. What it says after the next start is what has really happened.
#[test]
fn an_app_that_ends_at_any_moment_after_a_press_says_afterwards_what_is_true() {
    let mut said = BTreeMap::<&str, u32>::new();
    for steps in 0..60 {
        let (mut world, ids) = with_commands(1, 1, 5);
        world.slash.ends_with = Some("applied");
        let command = world.picks_a_command(is_reversible);
        world.presses_run(false);
        for _ in 0..steps {
            world.does_one_thing();
        }
        // What the screen has got by now, the person has read, and the next start needn't say it again.
        world.check_the_commands();
        let is_open = steps % 2 == 0;
        world.end_core();
        // Also when it comes back an hour later, or the clock is wrong by then.
        match steps % 5 {
            1 | 2 => world.run_the_world(HOUR + MINUTE),
            3 => world.clock.set_real(world.real() + 400 * DAY),
            _ => {}
        }
        world.go_front_unopened();
        world.open();
        if is_open {
            world.opens_the_chat(&ids[0]);
        }
        world.run(2 * SECOND);
        // The app has opened the chat again by itself, and what it says there goes when the chat is opened once more.
        world.check_the_commands();
        if steps % 5 == 4 {
            // Only now, because a page may say of a computer that isn't there when it was seen last, and that would be wrong.
            world.clock.set_real(world.real() - 400 * DAY);
        }
        world.run(28 * SECOND);
        world.check_the_commands();
        let library = world.net.library().expect("the app is open");
        library.tidy().expect("it can be written");
        world.opens_the_chat(&ids[0]);
        world.run(5 * SECOND);
        world.check_the_commands();
        let ran = world.slash.count(&command);
        let what = match world.slash.claims.get(&command) {
            Some(Claim::HasRun) => "it has run",
            Some(Claim::HasNotRun) => "nothing has run",
            Some(Claim::NobodyKnows) => {
                let (page, runs) = (&world.screens.commands, world.slash.tells());
                panic!("somebody knows it, after {steps} steps: {page:?} {runs}")
            }
            None => {
                // Nothing was written down when the app ended.
                let (page, runs) = (&world.screens.commands, world.slash.tells());
                let chat = world.screens.chat.as_ref().map(|chat| &chat.facts);
                let of = format!("after {steps} steps: {page:?} {chat:?} {runs}");
                assert_eq!(ran, 0, "not a word {of}");
                "not a word"
            }
        };
        *said.entry(what).or_default() += 1;
    }
    println!("{said:?}");
    assert_eq!(said.len(), 3, "{said:?}");
}

#[test]
fn what_nobody_finds_out_is_said_as_open() {
    let (mut world, ids) = with_commands(1, 1, 6);
    world.slash.ends_with = Some("applied");
    world.slash.finds_out_nothing = true;
    let command = world.picks_a_command(is_reversible);
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.presses_run(false);
    world.run(2 * SECOND);
    assert_eq!(world.slash.count(&command), 1);
    world.slash.asks_after = Some(20 * SECOND);
    ends_and_opens(&mut world);
    world.opens_the_chat(&ids[0]);
    world.run(10 * SECOND);
    // The library hasn't found it out. The line says that it's open.
    let page = &world.commands_page().expect("a page").1.page;
    assert_eq!(page.open_run.as_ref().expect("a line").key.id, command);
    assert_eq!(end_of(&world), None);
    world.run(20 * SECOND);
    assert_eq!(end_of(&world), Some(How::Open));
    assert_eq!(world.sends_of(1), 0, "it's never sent again");
}

/// Two runs were out at the same computer, and the library doesn't know which line is whose.
#[test]
fn two_runs_that_cannot_be_told_apart_are_both_open() {
    let (mut world, ids) = with_commands(1, 2, 7);
    world.slash.ends_with = Some("applied");
    for id in &ids {
        world.opens_the_chat(id);
        world.run(3 * SECOND);
        world.manners.insert(0, Manner::Slow(MINUTE));
        world.picks_a_command(is_reversible);
        world.presses_run(false);
        world.run(2 * SECOND);
    }
    ends_and_opens(&mut world);
    for id in &ids {
        world.opens_the_chat(id);
        world.run(20 * SECOND);
        assert_eq!(end_of(&world), Some(How::Open));
    }
}

#[test]
fn a_chat_never_waits_for_its_commands() {
    let silences = [
        None,
        Some("session.details"),
        Some("commands.list"),
        Some("commands.preview"),
    ];
    let runs = silences.map(|silent| {
        let (mut world, ids) = talking(1, 1, 8);
        world.slash.is_open = true;
        world.slash.silent = silent;
        // A slow computer shows at once who waits for whom.
        world.delay = 700;
        world.opens_the_chat(&ids[0]);
        while world.slash.asked.is_empty() {
            world.run(100);
        }
        // The first question about commands has arrived. It has left behind the whole chat, and not beside it.
        assert!(!world.lines().is_empty(), "the commands have come first");
        let mut pages = Vec::new();
        for second in 0..90 {
            if second == 20 {
                world.types_a_slash();
            }
            if second % 7 == 0 {
                let word = format!("w{} ", 1_000 + second);
                world.in_the_chat(&ids[0], |chat| chat.words(&word));
            }
            world.run(SECOND);
            let page = world.screens.chat.as_ref().expect("the chat");
            pages.push((page.rows.clone(), page.facts.clone()));
        }
        assert_eq!(
            asked(&world, "session.details").len(),
            1 + usize::from(silent == Some("session.details"))
        );
        (pages, world.talks.asked.clone())
    });
    let [well, others @ ..] = runs;
    for (silent, other) in silences[1..].iter().zip(others) {
        assert_eq!(other, well, "without an answer to {silent:?}");
    }
}

#[test]
fn the_details_of_a_chat_are_asked_for_once_for_files_and_commands() {
    let (mut world, _) = with_commands(1, 1, 9);
    let details = asked(&world, "session.details");
    assert_eq!(details.len(), 1);
    assert_eq!(details[0]["attachmentLimits"], true);
    assert_eq!(details[0]["commandSubject"], true);
    let names: Vec<_> = details[0].as_object().expect("an object").keys().collect();
    assert_eq!(names.len(), 4, "{names:?}");
    // Typing asks for nothing again. The question for the list has only its subject, because the service refuses any other member.
    world.types_a_slash();
    world.run(SECOND);
    assert_eq!(asked(&world, "session.details").len(), 1);
    let list = &asked(&world, "commands.list")[0];
    assert_eq!(list.as_object().expect("an object").len(), 1);
    assert_eq!(
        list["subject"]["session"]["runner"],
        "a runner that the app doesn't know"
    );
}

#[test]
fn the_page_says_how_far_a_summary_is() {
    let (mut world, ids) = talking(1, 1, 10);
    world.slash.is_open = true;
    world.slash.ends_with = Some("scheduled");
    world.slash.section = json!({"state": "idle", "unsummarized_messages": 880});
    world.opens_the_chat(&ids[0]);
    world.run(5 * SECOND);
    let reads = asked(&world, "session_data.read").len();
    assert!(
        (1..=2).contains(&reads),
        "at once, and when the watch stands: {reads}"
    );
    world.picks_a_command(|id| id == "wrapup");
    world.slash.presses.clear();
    let press = world.presses_run(false).expect("a button");
    world.run(3 * SECOND);
    assert!(world.slash.presses[&press].run.is_some());
    let summary = |world: &World| {
        let card = world.commands_page()?.1.page.card.as_ref()?;
        match card.doing.clone()? {
            Doing::Summarizes(summary) => summary,
            other => panic!("{other:?}"),
        }
    };
    let running = |done: u64| {
        json!({"state": "running", "unsummarized_messages": 880 - done, "wrapup": {
            "started_ms": 1, "total_messages": 880, "done_messages": done, "runs_done": 1}})
    };
    for done in [0, 340, 700] {
        world.summary_is(running(done));
        world.run(2 * SECOND);
        let summary = summary(&world).expect("it's known");
        assert_eq!((summary.done, summary.total), (Some(done), Some(880)));
    }
    // With the card away, a line says the same.
    world.with_commands(OnCommands::Drop);
    world.run(SECOND);
    let line = world
        .commands_page()
        .expect("a page")
        .1
        .page
        .summary
        .clone();
    assert_eq!(line.expect("a line").done, Some(700));
    // Nobody looks, so nobody asks.
    world.show(View::Home);
    world.run(SECOND);
    let before = asked(&world, "session_data.read").len();
    world.summary_is(running(800));
    world.run(5 * SECOND);
    assert_eq!(asked(&world, "session_data.read").len(), before);
    // What was missed is there when they come back.
    world.opens_the_chat(&ids[0]);
    world.run(5 * SECOND);
    let line = world
        .commands_page()
        .expect("a page")
        .1
        .page
        .summary
        .clone();
    let line = line.expect("a line");
    assert_eq!((line.step, line.done), (SummaryStep::Runs, Some(800)));
    // A new session begins everything anew.
    world.break_session(0, 0);
    world.run(10 * SECOND);
    world.summary_is(running(850));
    world.run(3 * SECOND);
    let line = world
        .commands_page()
        .expect("a page")
        .1
        .page
        .summary
        .clone();
    assert_eq!(line.expect("a line").done, Some(850));
}

/// One thing happens to the phone, its computers or the person.
fn something(world: &mut World, ids: &[String]) {
    let at = world.random.below(world.computers.len());
    let id = world.random.one_of(ids);
    let known_after = world.random.between(0, 2 * SECOND);
    let what = world.random.below(40);
    world.trace(&format!("DOES {what} with {id}, {at}"));
    match what {
        0..14 => world.does_something_with_commands(),
        14..17 => world.opens_the_chat(&id),
        17 => world.show(View::Home),
        18 | 19 => world.break_session(at, known_after),
        20 => world.vanish(at, known_after),
        21 | 22 => world.come_back(at),
        23 if world.has_network() => world.lose_network(),
        23 | 24 => world.change_network(known_after),
        25 | 26 => {
            let manner = match world.random.below(7) {
                0 => Manner::DoesNotRun(
                    (world.random)
                        .one_of(&[phone_core::NotRun::Updating, phone_core::NotRun::Restoring]),
                ),
                1 => Manner::DoesNotRun(phone_core::NotRun::NotReady),
                2 => Manner::Vanishes,
                3 => Manner::LosesTheAnswer,
                4 => Manner::Slow(world.random.between(0, 15 * SECOND)),
                5 => Manner::Late(world.random.between(0, 15 * SECOND)),
                _ => Manner::Refuses("name_unknown"),
            };
            world.manners.insert(at, manner);
        }
        27 | 28 => {
            world.manners.remove(&at);
        }
        29 => world.slash.works(at),
        30 => world.slash.restarts(at),
        31 => world.lock(),
        32 => world.go_back(),
        33 => world.go_front(),
        34 => {
            let is_full = world.random.once_in(2);
            world.slash.was_full |= is_full;
            world.core().storage_fails(is_full.then_some(Error::Full));
        }
        35 => {
            // The library loses its patience with old lines, by a clock that somebody has set. Not back: then other things on the
            // screen are wrong, such as when a computer was seen last.
            let days = world.random.below(400) as i64;
            world.sets_the_clock_ahead(days * DAY);
        }
        36 => {
            let goal = world.random.below(world.computers.len());
            world.change_truth(|truth| {
                let fonso = truth.fonsos.get_mut(&id).expect("it stays");
                fonso.is_moving = !fonso.is_moving;
                if !fonso.is_moving {
                    fonso.epoch += 1;
                    fonso.at = goal;
                }
            });
        }
        37 => {
            world.library.loses = match world.random.once_in(2) {
                true => Some(4),
                false => None,
            };
        }
        _ => is_killed(world),
    }
    if world.random.once_in(4)
        && let Some(library) = world.net.library()
    {
        library.tidy().expect("it can be written");
    }
}

/// The app ends in the middle of whatever it has to do, and is opened again, now and then after an hour.
fn is_killed(world: &mut World) {
    let steps = world.random.below(12);
    world.half_settle(steps);
    world.end_core();
    world.screens.chat = None;
    if world.random.once_in(3) {
        let away = world.random.between(0, 2 * HOUR);
        world.run(away);
    }
    opens_again(world);
    let steps = world.random.below(12);
    world.half_settle(steps);
}

fn opens_again(world: &mut World) {
    world.go_front_unopened();
    world.open();
    world.slash.was_full = false;
}

/// The person looks at each chat and closes everything that has ended there.
fn sees_every_end(world: &mut World, ids: &[String]) {
    for id in ids.iter().chain(ids) {
        world.opens_the_chat(id);
        world.run(10 * SECOND);
        world.check_the_commands();
        for _ in 0..6 {
            world.with_commands(OnCommands::Dismiss);
            world.run(SECOND);
            world.check_the_commands();
        }
        if let Some((_, page)) = world.commands_page() {
            assert_eq!(page.page.open_run, None);
            let doing = page.page.card.as_ref().and_then(|card| card.doing.as_ref());
            assert!(
                doing.is_none_or(|doing| *doing == Doing::Checks),
                "{doing:?}"
            );
        }
    }
}

#[test]
fn whatever_happens_a_press_runs_once_and_its_page_says_the_truth() {
    let seen = Mutex::new(BTreeMap::<&str, u32>::new());
    cases("whatever_happens_a_press_runs_once", 120, |case| {
        let (mut world, ids) = with_commands(1 + (case % 2) as usize, 2, case);
        for _ in 0..150 {
            something(&mut world, &ids);
            // A person waits for what comes, so most of the time is short.
            let span = match world.random.below(4) {
                0 => any_time(&mut world.random).min(3 * MINUTE),
                _ => world.random.between(0, 2 * SECOND),
            };
            world.run(span);
            world.check_the_commands();
        }
        world.library.loses = None;
        if world.has_a_core() {
            world.core().storage_fails(None);
        }
        world.change_truth(|truth| {
            for id in &ids {
                truth.fonsos.get_mut(id).expect("it stays").is_moving = false;
            }
        });
        world.is_well();
        world.run(7 * MINUTE);
        // Everything has an end, and nothing is left of it when the person has seen it.
        sees_every_end(&mut world, &ids);
        if world.slash.was_full {
            world.end_core();
            world.screens.chat = None;
            opens_again(&mut world);
            world.run(MINUTE);
            sees_every_end(&mut world, &ids);
        }
        world.run(11 * MINUTE);
        world.end_core();
        let opening = phone_store::Opening {
            folder: world.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        };
        let sent = phone_store::open(opening).expect("the files are free").sent;
        assert_eq!(sent.kept_runs(), Ok(Vec::new()));
        let mut seen = seen.lock().expect("nobody panics with it");
        for what in &world.slash.seen {
            *seen.entry(what).or_default() += 1;
        }
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    // A world in which nothing ever runs would prove nothing.
    for what in [
        "it has run",
        "it was stale",
        "it wasn't ready",
        "it was refused",
        "nothing was reached",
        "nobody knows",
        "somebody has said no",
        "another word",
        "an approval",
        "a check",
        "a run that was repeated",
        "a run that is looked for",
        "after a start: it has run",
        "after a start: nothing has run",
        "after a start: nobody knows",
    ] {
        assert!(seen.contains_key(what), "{what} has never come up");
    }
}
