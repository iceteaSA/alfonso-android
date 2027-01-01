//! The demo as a person goes through it: the whole core with invented computers, and what follows from each thing that they do.

use phone_all::worker::{OnWorker, OpenWorker};
use phone_core::phone_approval::{State as ApprovalState, Tap as ApprovalTap};
use phone_core::phone_chat::{Aim, Shows};
use phone_core::phone_details::{WorkKey, WorkKind};
use phone_core::phone_question::{Field, Settled, State};
use phone_core::{
    End, FonsoId, Kind, NeedsKey, OnApproval, OnJoining, OnLeaving, OnQuestion, OpenChat, OpenPage,
    PageInput, Post, Refused, RoomId, Stage, ToFonso, View,
};
use phone_demo::{Player, World};

use crate::app::App;

const SECOND: i64 = 1_000;

/// The present moment on the phone, which is another one than that of the story.
pub(super) const NOW: i64 = 1_900_000_000_000;
pub(super) const QUESTION: &str = "ask_1f5087db919ced5c";
pub(super) const ROOM: &str = "rm_1f1c5b2fad778434";

fn demo() -> App {
    let mut app = App::demo(Player::new(World::demo(NOW)));
    app.run_until(3 * SECOND);
    app
}

#[test]
fn worker_in_the_demo_can_pause_resume_and_stop() {
    let mut app = App::demo_with_features(Player::new(World::demo(NOW)));
    app.run_until(3 * SECOND);
    let juniper = fonso(&app, "Juniper");
    let work = WorkKey {
        id: "wi_demo_lower_loop".into(),
        kind: WorkKind::Mason,
    };
    app.command(None, Kind::Show(View::Details(juniper.clone())));
    waits(&mut app, 2);
    app.command(
        None,
        Kind::OnDetails(
            juniper.clone(),
            phone_core::OnDetails::Card(Some(work.clone())),
        ),
    );
    let (feature, what) = phone_all::Open::Worker(OpenWorker {
        fonso: juniper,
        work,
    })
    .addressed();
    let number = app.command(
        None,
        Kind::Feature(phone_core::OnFeature::Open { feature, what }),
    );
    waits(&mut app, 2);
    let controls = |app: &App| {
        let Some(phone_all::Page::Worker(page)) =
            phone_all::Page::of(feature, app.features[&number].clone())
        else {
            panic!("the open card has no controls page");
        };
        page.controls
    };
    let input = |app: &mut App, input| {
        app.command(
            None,
            Kind::Feature(phone_core::OnFeature::Input(
                number,
                phone_all::Input::Worker(input).parcel(),
            )),
        );
        waits(app, 2);
    };
    for (before, after) in [
        ("pause", "resume"),
        ("resume", "pause"),
        ("cancel", "cancel"),
    ] {
        let shown = controls(&app);
        let action = *shown
            .actions
            .iter()
            .find(|action| action.word() == before)
            .expect("the computer offers the action");
        input(
            &mut app,
            OnWorker::Press {
                action,
                mark: shown.mark,
            },
        );
        assert!(
            controls(&app)
                .actions
                .iter()
                .any(|action| action.word() == after)
        );
    }
    let question = controls(&app).question.expect("stop asks first");
    let loss = question.loss.expect("the demo has something to lose");
    assert!(question.ready && loss.commits == 1 && loss.uncommitted);
    input(
        &mut app,
        OnWorker::Confirm {
            mark: question.mark,
            loss: Some(loss),
        },
    );
    let stopped = controls(&app);
    assert!(stopped.actions.is_empty() && stopped.question.is_none());
    assert!(!stopped.reserves, "the work row no longer says it runs");
}

fn waits(app: &mut App, seconds: i64) {
    app.run_until(app.now() + seconds * SECOND);
}

fn fonso(app: &App, name: &str) -> FonsoId {
    app.home_by_name()[name].fonso.clone()
}

pub(super) fn opens_the_chat(app: &mut App, name: &str) {
    let chat = OpenChat {
        fonso: fonso(app, name),
        aim: Aim::Usual,
    };
    app.command(None, Kind::Open(OpenPage::Chat(chat)));
    waits(app, 2);
    assert_eq!(app.chat_facts.shows, Shows::Chat);
}

fn says(app: &mut App, text: &str) {
    let fonso = fonso(app, "Juniper");
    let read = app.command(
        None,
        Kind::ReadDraft(phone_core::Field::Fonso(fonso.clone())),
    );
    app.run_until(app.now());
    let End::Draft(field) = &app.ends[&read] else {
        panic!("no chat draft")
    };
    let to = ToFonso {
        fonso,
        edition: field.edition,
        text: text.into(),
        files: Vec::new(),
    };
    app.command(None, Kind::Send(to));
}

#[test]
fn studio_has_three_fonsos_a_question_an_approval_and_a_room() {
    let mut app = demo();
    let facts = app.app.as_ref().expect("the app's facts");
    assert_eq!((&facts.stage, &facts.joining), (&Stage::Ready, &None));
    assert_eq!(
        app.home_by_name()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Cedar", "Juniper", "Maple"]
    );
    assert_eq!((app.bell_facts.questions, app.bell_facts.approvals), (1, 1));
    // Ten minutes ago in the story is ten minutes ago on this phone.
    let asked = app.bell.iter().find_map(|row| {
        matches!(&row.key, NeedsKey::Question(_))
            .then_some(row.asked_at)
            .flatten()
    });
    assert_eq!(asked, Some(NOW - 14_350 * SECOND), "{:?}", app.bell);

    for name in ["Juniper", "Cedar", "Maple"] {
        opens_the_chat(&mut app, name);
        assert!(!app.said().is_empty(), "{name}");
    }
    app.command(None, Kind::Show(View::Fonso(fonso(&app, "Juniper"))));
    waits(&mut app, 2);
    let board = &app.fonso.as_ref().expect("the page is there").board;
    assert_eq!((board.trouble, board.unreadable_lanes), (None, 0));
    app.command(None, Kind::Show(View::Rooms));
    waits(&mut app, 2);
    app.command(None, Kind::Show(View::Room(RoomId::from(ROOM))));
    waits(&mut app, 2);
    let facts = app.room_facts.as_ref().expect("the page is there");
    assert_eq!((facts.trouble, facts.can_post), (None, Some(true)));
    assert!(!app.room.is_empty(), "{:?}", app.room);

    let notes = app.notes.lock().expect("nobody panics with it");
    let unreadable = |note: &&phone_core::Note| matches!(note, phone_core::Note::Unreadable { .. });
    assert_eq!(notes.iter().find(unreadable), None);
}

#[test]
fn each_message_gets_an_answer_and_the_second_another_one() {
    let mut app = demo();
    opens_the_chat(&mut app, "Juniper");
    // It waits for the answer to its question, and "Working" would stand there until the person does something.
    assert!(!app.chat_facts.works, "{:?}", app.chat_facts);
    let before = app.said().len();
    says(&mut app, "Find the \"west\" entrance, please. 🌱");
    waits(&mut app, 1);
    assert_eq!(
        app.said()[before],
        (true, "Find the \"west\" entrance, please. 🌱".to_owned())
    );
    assert!(app.chat_facts.works, "{:?}", app.chat_facts);
    // The words that have come so far are the beginning of what comes.
    app.run_until(app.now() + 2_000);
    let grows = app.said().get(before + 1).map(|(_, words)| words.clone());
    waits(&mut app, 20);
    let said = app.said();
    assert_eq!(said.len(), before + 2, "{said:?}");
    let (by_person, first) = said[before + 1].clone();
    assert!(!by_person && first.starts_with("I'd love to, but this is a demo"));
    let grows = grows.expect("the first words are there");
    assert!(first.starts_with(&grows) && first.len() > grows.len());
    assert!(!app.chat_facts.works);

    // Two at once are answered one after the other.
    says(&mut app, "@now");
    waits(&mut app, 1);
    says(&mut app, "And then?");
    waits(&mut app, 60);
    let said = app.said();
    let tail = &said[before + 2..];
    assert_eq!(tail.len(), 4, "{tail:?}");
    assert_eq!(tail[0], (true, "@now".to_owned()));
    let answers: Vec<_> = tail.iter().filter(|(by_person, _)| !by_person).collect();
    assert!(answers[0].1.starts_with("Still a demo"));
    assert!(answers[1].1.starts_with("This is as far as the demo goes"));
}

/// Opens the question and gives this answer.
fn answers(app: &mut App, option: &str) {
    let page = OpenPage::Question {
        question: QUESTION.into(),
        sender: None,
    };
    app.command(None, Kind::Open(page));
    waits(app, 1);
    let (page, its) = app.question.clone().expect("the page is there");
    assert_eq!(its.state, State::Open);
    let chose = OnQuestion::Chose {
        question: None,
        option: option.into(),
    };
    app.on_page(page, PageInput::Question(chose));
    let seen = app.question.as_ref().expect("the page is there").1.number;
    app.on_page(page, PageInput::Question(OnQuestion::Send { page: seen }));
    let its = &app.question.as_ref().expect("the page is there").1;
    let is_answered = matches!(its.state, State::Settled(Settled::Answered { .. }));
    assert!(is_answered, "{:?} {:?}", its.state, its.notice);
}

#[test]
fn an_answer_settles_the_question_and_the_chat_goes_on_with_it() {
    for (option, words) in [
        ("Keep the later train", "The later train it is."),
        ("Take the earlier one", "The earlier train, then."),
    ] {
        let mut app = demo();
        answers(&mut app, option);
        waits(&mut app, 5);
        assert_eq!(app.bell_facts.questions, 0);
        opens_the_chat(&mut app, "Juniper");
        let last = app.said().pop().expect("somebody has said something").1;
        assert!(last.starts_with(words), "{last}");
    }
}

/// The person can also answer in their own words or dismiss the question, and the Fonso says something to both.
#[test]
fn own_words_and_a_dismissed_question_are_heard_as_well() {
    for (is_dismissed, words) in [
        (false, "Got it. I'll put that"),
        (true, "All right, the train back stays open"),
    ] {
        let mut app = demo();
        let page = OpenPage::Question {
            question: QUESTION.into(),
            sender: None,
        };
        app.command(None, Kind::Open(page));
        waits(&mut app, 1);
        let ask = app.question.as_ref().expect("the page is there").0;
        let on = |app: &mut App, what: &dyn Fn(u64) -> OnQuestion| {
            let seen = app.question.as_ref().expect("the page is there").1.number;
            app.on_page(ask, PageInput::Question(what(seen)));
            waits(app, 1);
        };
        if is_dismissed {
            // The first tap only asks whether it was meant.
            on(&mut app, &|page| OnQuestion::Dismiss { page });
            assert_eq!(app.bell_facts.questions, 1);
            on(&mut app, &|page| OnQuestion::Dismiss { page });
        } else {
            on(&mut app, &|_| OnQuestion::Typed {
                field: Field::Words,
                number: 1,
                text: "Whichever is cheaper".into(),
            });
            // Here, too, it's the second tap that sends.
            on(&mut app, &|page| OnQuestion::SendWords { page });
            on(&mut app, &|page| OnQuestion::SendWords { page });
        }
        waits(&mut app, 5);
        assert_eq!(app.bell_facts.questions, 0, "{words}");
        opens_the_chat(&mut app, "Juniper");
        let last = app.said().pop().expect("somebody has said something").1;
        assert!(last.starts_with(words), "{last}");
    }
}

/// Opens the approval from the bell and presses this button. Nothing real is allowed in a demo, so nobody is asked who they are.
fn decides(app: &mut App, option: &str) {
    let key = app.bell.iter().find_map(|row| match &row.key {
        NeedsKey::Approval(key) => Some(key.clone()),
        NeedsKey::Question(_) | NeedsKey::Feature(_) => None,
    });
    let key = key.expect("the approval is in the bell");
    app.command(None, Kind::Open(OpenPage::Approval(key)));
    waits(app, 1);
    let (number, page) = app.approval.clone().expect("the page is there");
    assert!(page.options.iter().all(|offer| !offer.needs_check));
    let tap = ApprovalTap {
        version: page.version,
        choices: page.choices,
        option: option.into(),
    };
    app.on_page(number, PageInput::Approval(OnApproval::Tap(tap)));
    let state = &app.approval.as_ref().expect("the page is there").1.state;
    assert!(matches!(state, ApprovalState::Settled(_)), "{state:?}");
}

/// A person does these in any order. Each has its end, and afterwards nobody works for ever.
#[test]
fn whatever_the_person_does_first_everything_comes_to_its_end() {
    let orders = [
        "maq", "mqa", "amq", "aqm", "qma", "qam", "mmaq", "qamm", "amqm",
    ];
    for (at, order) in orders.into_iter().enumerate() {
        let mut app = demo();
        for what in order.chars() {
            match what {
                'm' => {
                    opens_the_chat(&mut app, "Juniper");
                    says(&mut app, "And the weather?");
                }
                // Each of the two answers comes at each place in some order.
                'q' => answers(
                    &mut app,
                    ["Keep the later train", "Take the earlier one"][at % 2],
                ),
                _ => decides(&mut app, ["approve", "deny"][at / 2 % 2]),
            }
            waits(&mut app, at as i64 % 3);
        }
        waits(&mut app, 60);
        let bell = &app.bell_facts;
        assert_eq!((bell.questions, bell.approvals), (0, 0), "{order}");
        for name in ["Juniper", "Cedar", "Maple"] {
            opens_the_chat(&mut app, name);
            assert!(!app.chat_facts.works, "{order}: {name} works for ever");
            let (by_person, last) = app.said().pop().expect("somebody has said something");
            if name == "Cedar" {
                // Its work goes on by itself from the moment at which the app sees it.
                assert!(last.starts_with("Done: the page"), "{order}: {last}");
            }
            assert!(!by_person, "{order}: {name} hasn't answered {last:?}");
        }
        opens_the_chat(&mut app, "Juniper");
        let said = app.said();
        let sent = said.iter().filter(|(_, words)| words == "And the weather?");
        assert_eq!(
            sent.count(),
            order.matches('m').count(),
            "{order}: {said:?}"
        );
        let notes = app.notes.lock().expect("nobody panics with it");
        let unreadable =
            |note: &&phone_core::Note| matches!(note, phone_core::Note::Unreadable { .. });
        assert_eq!(notes.iter().find(unreadable), None, "{order}");
    }
}

#[test]
fn the_approval_can_be_allowed_and_refused_without_a_check() {
    for (option, words) in [("approve", "It's on its way."), ("deny", "Not sent.")] {
        let mut app = demo();
        decides(&mut app, option);
        waits(&mut app, 5);
        assert_eq!(app.bell_facts.approvals, 0);
        opens_the_chat(&mut app, "Maple");
        let last = app.said().pop().expect("somebody has said something").1;
        assert!(last.starts_with(words), "{last}");
    }
}

#[test]
fn a_post_gets_an_answer() {
    let mut app = demo();
    let room = RoomId::from(ROOM);
    app.command(None, Kind::Show(View::Room(room.clone())));
    waits(&mut app, 2);
    let computer = app
        .room_facts
        .as_ref()
        .and_then(|facts| facts.computer.clone());
    let before = app.room.len();
    for (number, answer) in [(1, "Noted."), (2, "Read."), (3, "Read.")] {
        let read = app.command(
            computer.clone(),
            Kind::ReadDraft(phone_core::Field::Room(room.clone())),
        );
        app.run_until(app.now());
        let End::Draft(field) = &app.ends[&read] else {
            panic!("no room draft")
        };
        let post = Post {
            room: room.clone(),
            edition: field.edition,
            text: format!("I'll bring a can, number {number}."),
            urgent: false,
            answers: None,
        };
        app.command(computer.clone(), Kind::Post(post));
        waits(&mut app, 1);
        assert_eq!(app.room.len(), before + 2 * number - 1, "{:?}", app.room);
        waits(&mut app, 4);
        assert_eq!(app.room.len(), before + 2 * number, "{:?}", app.room);
        let last = format!("{:?}", app.room.last());
        assert!(last.contains(answer), "{last}");
    }
}

/// Signing in, pairing and signing out would lead out of the demo, or make the real app take it for its own.
#[test]
fn nothing_about_the_account_can_be_done() {
    let mut app = demo();
    let computer = app.app.as_ref().expect("the app's facts").computers[0]
        .key
        .clone();
    let all = [
        (None, Kind::Leave(OnLeaving::Ask)),
        (None, Kind::Leave(OnLeaving::Yes)),
        (
            None,
            Kind::Joining(OnJoining::Scanned(phone_core::phone_join::Secret::new(
                "a code",
            ))),
        ),
        (Some(computer), Kind::Unpair(OnLeaving::Yes)),
        (None, Kind::Account(phone_core::OnAccount::SetUp)),
    ];
    for (computer, kind) in all {
        let what = format!("{kind:?}");
        let number = app.command(computer, kind);
        waits(&mut app, 2);
        let refused = End::Refused(Refused::Code("not_in_the_demo".into()));
        assert_eq!(app.ends.get(&number), Some(&refused), "{what}");
    }
    let facts = app.app.as_ref().expect("the app's facts");
    assert_eq!((&facts.stage, facts.computers.len()), (&Stage::Ready, 1));
    assert_eq!((&facts.joining, &facts.leaving), (&None, &None));
}
