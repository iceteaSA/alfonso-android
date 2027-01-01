//! The worlds and their player. Most tests have the real core as the one who looks.

mod alfonso;
mod app;
mod files;
mod format;
mod list;
mod long;
mod removing;
mod walk;

use std::collections::{BTreeMap, BTreeSet};

use app::App;
use phone_core::phone_approval::{self as approval, Checked, Tap as ApprovalTap};
use phone_core::phone_devices::Key;
use phone_core::phone_join::{Address, Page as Joining, Secret, SignInWith};
use phone_core::phone_question::{
    AnsweredBy, Field as QuestionField, Page, RecordedWhole, Settled, State,
};
use phone_core::phone_words::StyledText;
use phone_core::{
    Answer, End, Face, HomeRow, Kind, Mood, NeedsKey, NeedsRow, OnAccount, OnApproval, OnJoining,
    OnQuestion, OpenPage, PageInput, PageNumber, Reach, Speech, Stage, Standing, View, Words,
};
use phone_demo::{Player, Way, World};
use serde_json::{Value, json};

const SECOND: i64 = 1_000;

fn story(until: i64) -> App {
    let mut app = App::open(Player::test_world(Way::Story), 0);
    app.run_until(until);
    app
}

fn names<'a>(rows: impl IntoIterator<Item = &'a HomeRow>) -> BTreeSet<&'a str> {
    rows.into_iter()
        .filter_map(|row| row.name.as_deref())
        .collect()
}

fn working(app: &App) -> BTreeSet<&str> {
    names(app.home.iter().filter(|row| row.mood == Mood::Working))
}

#[test]
fn the_story_is_the_one_that_the_readme_tells() {
    let mut app = story(3 * SECOND);
    assert_eq!(
        app.app.as_ref().map(|facts| &facts.stage),
        Some(&Stage::Ready)
    );
    assert_eq!(app.home.len(), 20);
    assert_eq!(working(&app).len(), 6, "{:?}", working(&app));
    assert_eq!((app.bell_facts.questions, app.bell_facts.approvals), (3, 0));

    app.run_until(7 * SECOND);
    assert!(working(&app).contains("Quill"));

    app.run_until(16 * SECOND);
    assert_eq!(app.bell_facts.questions, 4);
    assert!(!working(&app).contains("Ember"));

    app.run_until(35 * SECOND);
    assert_eq!(app.bell_facts.approvals, 1);
    assert_eq!(app.bell_facts.silent.len(), 1);
    let away = |row: &&HomeRow| {
        matches!(
            row.standing,
            Standing::NotAnswering {
                last_answer: Some(_)
            }
        )
    };
    assert_eq!(
        app.home.iter().filter(away).count(),
        6,
        "the attic is silent"
    );

    app.run_until(45 * SECOND);
    assert_eq!(app.bell_facts.silent, []);
    assert!(
        working(&app).contains("Lark"),
        "it has begun while nobody saw it"
    );

    app.run_until(80 * SECOND);
    assert_eq!((app.bell_facts.questions, app.bell_facts.approvals), (3, 0));
    let updating = |row: &&HomeRow| row.standing == Standing::Updating;
    assert_eq!(
        app.home.iter().filter(updating).count(),
        6,
        "the attic restarts"
    );

    app.run_until(100 * SECOND);
    assert!(
        app.home
            .iter()
            .all(|row| row.reach == Some(Reach::Answering))
    );
    let quill = &app.home_by_name()["Quill"];
    assert_eq!(
        quill.speech,
        Speech::Words(StyledText::plain("Both harbours are done.").into())
    );
    assert!(
        app.bell
            .iter()
            .all(|row| matches!(row.words, Words::Text(_)))
    );
}

/// Each fact stands in several files: in a notice, in the list, and in what a watch begins with. If they didn't agree, an
/// app would show something else after a lost connection.
#[test]
fn an_app_that_opens_now_shows_the_same_as_one_that_has_listened() {
    let world = World::test_world();
    let mut moments = world.moments();
    moments.push(i64::MAX);
    for pair in moments.windows(2) {
        // Long enough after the step for everything to be read twice, and before the next one.
        let at = pair[0] + 3 * SECOND + 900;
        assert!(
            at < pair[1],
            "two steps less than four seconds apart: {}",
            pair[0]
        );
        let listened = story(at);
        let mut opened = App::open(Player::test_world(Way::Story), pair[0] + 10);
        opened.run_until(at);
        let (listened_rows, opened_rows) = (answering(&listened), answering(&opened));
        assert!(opened_rows.len() >= 14, "after the step at {}", pair[0]);
        for (name, row) in &opened_rows {
            let same = listened_rows.get(name) == Some(row);
            assert!(same, "{name} after the step at {}", pair[0]);
        }
        let both = [&listened, &opened].map(bell);
        assert!(both[0] == both[1], "the bell after the step at {}", pair[0]);
    }
}

/// The rows of the computers that answer. The computers that know a picture aren't compared: one that is silent hasn't told
/// a new app about it.
fn answering(app: &App) -> BTreeMap<String, HomeRow> {
    let mut rows = app.home_by_name();
    rows.retain(|_, row| row.reach == Some(Reach::Answering));
    for row in rows.values_mut() {
        row.face = Face::default();
    }
    rows
}

fn bell(app: &App) -> Vec<NeedsRow> {
    let mut rows = app.bell.clone();
    for asker in rows.iter_mut().filter_map(|row| row.fonso.as_mut()) {
        asker.face = Face::default();
    }
    rows
}

#[test]
fn every_body_can_be_read() {
    let app = story(120 * SECOND);
    let notes = app.notes.lock().expect("nobody panics with it");
    let unreadable = notes.iter().filter(|note| {
        matches!(
            note,
            phone_core::Note::Unreadable { .. } | phone_core::Note::WatchEnded(..)
        )
    });
    assert_eq!(
        unreadable.collect::<Vec<_>>(),
        Vec::<&phone_core::Note>::new()
    );
}

#[test]
fn in_a_still_picture_nothing_happens() {
    let player = Player::test_world(Way::Still);
    let mut app = App::open(player, 0);
    app.run_until(5 * SECOND);
    assert!(app.home == still_rows(), "another picture the second time");
    let (rows, time) = (app.home.clone(), app.player.time_of_day(5 * SECOND));
    assert_eq!(app.player.wake_at(), None);
    app.run_until(3_600 * SECOND);
    assert!(app.home == rows, "something has happened");
    assert_eq!(
        app.player.time_of_day(3_600 * SECOND),
        time,
        "its clock runs"
    );
    assert_eq!((app.bell_facts.questions, app.bell_facts.approvals), (4, 1));
}

/// The same picture each time, in the same order.
fn still_rows() -> Vec<HomeRow> {
    let mut app = App::open(Player::test_world(Way::Still), 0);
    app.run_until(5 * SECOND);
    app.home
}

#[test]
fn by_chance_the_same_number_gives_the_same_run_and_the_end_is_that_of_the_story() {
    let last = answering(&story(120 * SECOND));
    let mut runs = BTreeSet::new();
    for seed in 0..12 {
        let play = || {
            let mut app = App::open(Player::test_world(Way::Chance(seed)), 0);
            // The slowest story takes twice as long as the written one.
            app.run_until(200 * SECOND);
            app
        };
        let app = play();
        if seed < 3 {
            let (first, second) = (app.arrived.borrow(), play());
            for (one, other) in first.iter().zip(second.arrived.borrow().iter()) {
                assert_eq!(one, other, "seed {seed}");
            }
        }
        runs.insert(format!("{:?}", app.arrived.borrow()));
        for (name, row) in answering(&app) {
            assert!(
                last.get(&name) == Some(&row),
                "{name} at the end of the run {seed}"
            );
        }
    }
    assert_eq!(runs.len(), 12, "two numbers gave the same run");
}

#[test]
fn a_way_is_read_from_its_name() {
    assert_eq!(Way::read("still"), Some(Way::Still));
    assert_eq!(Way::read("story"), Some(Way::Story));
    assert_eq!(Way::read("empty"), Some(Way::Empty));
    assert_eq!(Way::read("chance:12"), Some(Way::Chance(12)));
    assert_eq!(Way::read("chance:"), None);
    assert_eq!(Way::read(""), None);
}

/// An app can check each picture that it gets against what the names promise.
#[test]
fn every_computer_has_the_pictures_of_its_fonsos() {
    let world = World::test_world();
    let mut player = Player::test_world(Way::Story);
    let mut read = |place: usize, operation: &'static str| -> Value {
        let body = player.call(place, &files::call(operation, &json!({})), 0);
        serde_json::from_slice(&body.expect("the computer offers it")).expect("it's JSON")
    };
    let mut seen = BTreeSet::new();
    let mut types = BTreeSet::new();
    for place in 0..world.membership().computers.len() {
        let names = read(place, "agent.fleet_identity");
        let names = names["result"]["agents"].as_array().expect("a list");
        let pictures = read(place, "agent.avatar_read");
        for avatar in pictures["result"]["avatars"].as_array().expect("a list") {
            let row = names.iter().find(|row| row["agentId"] == avatar["agentId"]);
            let named = &row.expect("a Fonso with a name")["avatar"];
            for member in ["fingerprint", "type", "version"] {
                assert_eq!(avatar[member], named[member]);
            }
            assert_eq!(avatar["genome"].as_str().map(str::len), Some(32_768));
            types.insert(avatar["type"].to_string());
            seen.insert(avatar["agentId"].to_string());
        }
    }
    assert_eq!((seen.len(), types.len()), (20, 7));
}

// ---- What the person does ----

fn opens_question(app: &mut App, question: &str) -> PageNumber {
    let page = OpenPage::Question {
        question: question.into(),
        sender: None,
    };
    let number = app.command(None, Kind::Open(page));
    app.run_until(app.now() + SECOND);
    let page = app.question.as_ref().expect("the page is there");
    assert_eq!(page.1.state, State::Open, "{question}");
    assert_eq!(app.ends.get(&number), Some(&End::Done));
    page.0
}

fn on_question(app: &mut App, page: PageNumber, what: OnQuestion) {
    app.on_page(page, PageInput::Question(what));
}

fn sends(app: &mut App, page: PageNumber) {
    // Words need a second tap. With an option, choosing it was the first one.
    for _ in 0..2 {
        let its = &app.question.as_ref().expect("the page is there").1;
        if its.state == State::Open {
            let seen = its.number;
            on_question(app, page, OnQuestion::Send { page: seen });
        }
    }
}

/// What has just crossed, for whoever has to understand a failure.
fn crossed(app: &App) -> String {
    let reports = app.arrived.borrow();
    let reports =
        reports.iter().rev().take(6).map(|(at, what)| {
            format!("{at} REPORT {}", what.chars().take(200).collect::<String>())
        });
    let orders = app.taken.iter().rev().take(6).cloned();
    reports.chain(orders).collect::<Vec<_>>().join("\n")
}

fn answered(app: &App) -> &RecordedWhole {
    let page = &app.question.as_ref().expect("the page is there").1;
    match &page.state {
        State::Settled(Settled::Answered {
            by: Some(AnsweredBy::Here),
            answer: Some(answer),
            ..
        }) => answer,
        other => panic!(
            "not answered: {other:?}, {:?}\n{}",
            page.notice,
            crossed(app)
        ),
    }
}

/// Whatever the person answers, the world has it, and the bell of a new app doesn't name the question any more.
#[test]
fn each_kind_of_question_can_be_answered_in_any_order_with_the_story() {
    let mut app = story(3 * SECOND);
    let page = opens_question(&mut app, "ask_soup_order");
    let leek = OnQuestion::Chose {
        question: None,
        option: "Leek".into(),
    };
    on_question(&mut app, page, leek);
    sends(&mut app, page);
    assert_eq!(answered(&app), &RecordedWhole::Words("Leek".into()));
    assert_eq!(app.bell_facts.questions, 2);

    // The story has gone on meanwhile, and Ember asks.
    app.run_until(14 * SECOND);
    assert_eq!(app.bell_facts.questions, 3);
    let page = opens_question(&mut app, "ask_harbour_light");
    let typed = OnQuestion::Typed {
        field: QuestionField::Words,
        number: 1,
        text: "Only \"in\" winter".into(),
    };
    on_question(&mut app, page, typed);
    sends(&mut app, page);
    let words = RecordedWhole::Words("Only \"in\" winter".into());
    assert_eq!(answered(&app), &words);

    let page = opens_question(&mut app, "ask_weather_report");
    let days = OnQuestion::Stepped {
        question: "days".into(),
        up: true,
    };
    on_question(&mut app, page, days);
    sends(&mut app, page);
    assert!(matches!(answered(&app), RecordedWhole::Rounds(rounds) if rounds.len() == 1));
    assert_eq!(app.bell_facts.questions, 1);

    app.run_until(60 * SECOND);
    assert_eq!(
        app.bell_facts.questions, 0,
        "Ember was answered at the computer"
    );
    let unreadable = app.notes.lock().expect("nobody panics with it");
    let is_bad = |note: &&phone_core::Note| matches!(note, phone_core::Note::Unreadable { .. });
    assert_eq!(unreadable.iter().filter(is_bad).count(), 0);
}

#[test]
fn a_question_can_be_kept_for_later_asked_back_and_dismissed() {
    let mut app = story(3 * SECOND);
    let page = opens_question(&mut app, "ask_harbour_light");
    fn of(app: &App) -> &Page {
        &app.question.as_ref().expect("the page is there").1
    }
    on_question(&mut app, page, OnQuestion::Keep);
    assert!(of(&app).kept.is_some());
    assert_eq!(app.bell_facts.questions, 2, "it has gone behind the others");
    on_question(&mut app, page, OnQuestion::TakeBack);
    assert!(of(&app).kept.is_none());
    // Soon after the last time, the core waits a moment before it reads the list again.
    app.run_until(app.now() + 3 * SECOND);
    assert_eq!(app.bell_facts.questions, 3);

    let typed = OnQuestion::Typed {
        field: QuestionField::Back,
        number: 1,
        text: "Who pays for it?".into(),
    };
    on_question(&mut app, page, typed);
    let seen = of(&app).number;
    on_question(&mut app, page, OnQuestion::AskBack { page: seen });
    let thread = of(&app).thread.iter().map(|entry| entry.says.plain());
    let thread: Vec<String> = thread.collect();
    assert_eq!(thread, ["Who pays for it?"], "{}", crossed(&app));

    for _ in 0..2 {
        let seen = of(&app).number;
        on_question(&mut app, page, OnQuestion::Dismiss { page: seen });
    }
    let state = &of(&app).state;
    let is_dismissed = matches!(state, State::Settled(Settled::Dismissed { .. }));
    assert!(is_dismissed, "{state:?}");
    // Soon after the last time, the core waits a moment before it reads the list again.
    app.run_until(app.now() + 3 * SECOND);
    let harbour = NeedsKey::Question("ask_harbour_light".into());
    assert!(app.bell.iter().all(|row| row.key != harbour));
}

#[test]
fn the_approval_asks_for_a_check_and_takes_the_answer() {
    for option in ["allow", "deny"] {
        let mut app = story(30 * SECOND);
        let row = app.bell.iter().find_map(|row| match &row.key {
            NeedsKey::Approval(key) => Some(key.clone()),
            NeedsKey::Question(_) | NeedsKey::Feature(_) => None,
        });
        let key = row.expect("the approval is in the bell");
        app.command(None, Kind::Open(OpenPage::Approval(key)));
        app.run_until(app.now() + SECOND);
        let (number, page) = app.approval.clone().expect("the page is there");
        let offer = page.options.iter().find(|offer| offer.id == option);
        assert_eq!(
            offer.map(|offer| offer.needs_check),
            Some(option == "allow")
        );
        let tap = ApprovalTap {
            version: page.version,
            choices: page.choices,
            option: option.into(),
        };
        app.on_page(number, PageInput::Approval(OnApproval::Tap(tap)));
        if let Some((number, _)) = app.checks.pop() {
            assert_eq!(option, "allow", "a no needs no check");
            let verified = Answer::Checked(Checked::Verified);
            app.command(None, Kind::Answer(number, verified));
            app.run_until(app.now() + SECOND);
        }
        let state = &app.approval.as_ref().expect("the page is there").1.state;
        assert!(
            matches!(state, approval::State::Settled(_)),
            "{option}: {state:?}"
        );
        assert_eq!(app.bell_facts.approvals, 0);
    }
}

#[test]
fn a_fonso_has_a_board_with_something_that_waits() {
    let mut app = story(14 * SECOND);
    let ember = app.home_by_name()["Ember"].fonso.clone();
    app.command(None, Kind::Show(View::Fonso(ember)));
    app.run_until(app.now() + SECOND);
    let facts = app.fonso.as_ref().expect("the page is there");
    assert_eq!(facts.board.trouble, None);
    let [lane] = app.lanes.as_slice() else {
        panic!("one lane: {:?}", app.lanes)
    };
    assert_eq!((lane.lane.items.len(), lane.lane.finished), (5, 2));
    assert!(lane.lane.waits_for_you);
    assert_eq!(app.needs.len(), 1, "its question");

    app.run_until(60 * SECOND);
    assert!(!app.lanes[0].lane.waits_for_you, "somebody has answered");
    assert_eq!(app.needs.len(), 0);

    // Each Fonso has one, and every board can be read. By then all computers answer for good.
    app.run_until(100 * SECOND);
    for (name, row) in app.home_by_name() {
        app.command(None, Kind::Show(View::Fonso(row.fonso)));
        app.run_until(app.now() + SECOND);
        let board = &app.fonso.as_ref().expect("the page is there").board;
        assert_eq!((board.trouble, board.unreadable_lanes), (None, 0), "{name}");
        assert_eq!(board.as_of, None, "{name}");
    }
}

#[test]
fn a_post_is_on_its_way_and_never_arrives() {
    let mut app = story(3 * SECOND);
    app.command(None, Kind::Show(View::Rooms));
    for until in [5, 100] {
        app.run_until(until * SECOND);
        let rooms = app.rooms.as_ref().expect("the page is there");
        let texts: Vec<_> = rooms.posts.iter().map(|post| &*post.text).collect();
        assert_eq!(texts, ["Is there still some soup for the harbour?"]);
    }
}

/// "Look around first" stands only on the first page. A phone that belongs to an account, or is on its way into one, offers no demo.
#[test]
fn only_the_first_page_offers_a_demo() {
    let offers = |app: &App| app.app.as_ref().is_some_and(|facts| facts.offers_demo);
    let mut app = App::open(Player::test_world(Way::Empty), 0);
    app.run_until(SECOND);
    assert!(offers(&app), "{:?}", app.app);
    let does = |app: &mut App, what| {
        app.command(None, Kind::Joining(what));
        app.run_until(app.now() + SECOND);
    };
    // The browser is open, or Android's sheet lies over the app.
    does(&mut app, OnJoining::SignIn(SignInWith::Google));
    assert!(!offers(&app), "{:?}", app.app);
    let address = Address::new("somebody@example.test");
    does(&mut app, OnJoining::SignIn(SignInWith::Email(address)));
    assert!(!offers(&app), "the code is on its way");
    does(&mut app, OnJoining::EnterCode(Secret::new("12345678")));
    assert!(!offers(&app), "it has an account and no computer");
    assert!(!offers(&story(5 * SECOND)), "it has both");
}

/// Signing in, pairing one computer after the other, and the way out, as a person would go it.
#[test]
fn a_phone_without_an_account_signs_in_and_pairs() {
    let mut app = App::open(Player::test_world(Way::Empty), 0);
    let joining = |app: &App| app.app.as_ref().and_then(|facts| facts.joining.clone());
    app.run_until(SECOND);
    assert!(
        matches!(joining(&app), Some(Joining::SignIn { .. })),
        "{:?}",
        joining(&app)
    );
    let does = |app: &mut App, what| {
        app.command(None, Kind::Joining(what));
        app.run_until(app.now() + SECOND);
    };
    let address = Address::new("somebody@example.test");
    does(&mut app, OnJoining::SignIn(SignInWith::Email(address)));
    does(&mut app, OnJoining::EnterCode(Secret::new("12345678")));
    assert!(
        matches!(
            joining(&app),
            Some(Joining::NoComputer { after_all: false })
        ),
        "{:?}",
        joining(&app)
    );
    for (number, fonsos) in [(1, 7), (2, 14), (3, 20)] {
        does(
            &mut app,
            OnJoining::Scanned(Secret::new(format!("text {number}"))),
        );
        app.run_until(app.now() + 10 * SECOND);
        does(&mut app, OnJoining::Accepted(true));
        assert!(
            matches!(joining(&app), Some(Joining::Paired { .. })),
            "{:?}",
            joining(&app)
        );
        does(&mut app, OnJoining::Close);
        app.run_until(app.now() + 5 * SECOND);
        let facts = app.app.as_ref().expect("the facts are there");
        assert_eq!((facts.computers.len(), joining(&app)), (number, None));
        let here = app.home.iter().filter(|row| row.on.is_some());
        assert_eq!(here.count(), fonsos);
    }
}

#[test]
fn approvals_can_be_set_up_and_no_device_waits() {
    let mut app = story(5 * SECOND);
    let account = |app: &App| app.account.clone().expect("the page is there");
    assert!(account(&app).section.nothing_waits, "{:?}", app.account);
    assert_eq!(account(&app).approvals.key, Key::ToSetUp);

    app.command(None, Kind::Show(View::Account));
    app.command(None, Kind::Account(OnAccount::SetUp));
    app.run_until(app.now() + SECOND);
    assert_eq!(account(&app).approvals.key, Key::Ready);
    assert!(app.approval_key.is_some());
}

/// Its computers are invented, and nobody has to know where somebody is who looks at them.
#[test]
fn nobody_is_told_where_the_person_is() {
    let mut app = story(5 * SECOND);
    app.command(None, Kind::Show(View::Bell));
    app.run_until(app.now() + 4 * 60 * SECOND);
    let is_it = |order: &String| order.contains("presence.report");
    assert!(!app.taken.iter().any(is_it));
}
