//! The page of a question, from the second tap to its end.

use phone_question::{AnsweredBy, NotYet, Notice, Settled, State, What, Why};
use phone_store::Error;

use super::*;
use crate::driver::{NotRun, UnknownCause};

#[test]
fn a_closed_questions_own_page_sends_the_revision_and_reads_the_new_opening() {
    use phone_question::{AgainAction, ClosedActions};

    let mut bench = Bench::new();
    bench.seen.computers[0].park_closed = false;
    bench.sees();
    let given = |text: &str| {
        let fixture: Value = serde_json::from_str(text).unwrap();
        fixture["reply"]["result"].clone()
    };
    let closed = given(include_str!(
        "../../../../phone-question/fixtures/ask-open-again-v1.1/get-closed.json"
    ));
    let open = given(include_str!(
        "../../../../phone-question/fixtures/ask-open-again-v1.1/get-reopened.json"
    ));
    let number = bench.opens(closed["requestID"].as_str().unwrap());
    bench.look_ends(Some(&closed));
    assert!(matches!(
        bench.page().closed_actions,
        Some(ClosedActions::Offered {
            open: true,
            park: false,
            ..
        })
    ));
    let page = bench.page().number;
    bench.on_question(
        number,
        OnQuestion::Again {
            page,
            action: AgainAction::Open,
            confirm: false,
        },
    );
    let page = bench.page().number;
    bench.on_question(
        number,
        OnQuestion::Again {
            page,
            action: AgainAction::Open,
            confirm: true,
        },
    );
    let (_, operation, params) = bench.changes.last().expect("there is a change");
    assert_eq!(*operation, "ask.reopen");
    assert_eq!(params, &json!({"id": closed["requestID"], "revision": 1}));
    let receipt: Value = serde_json::from_str(include_str!(
        "../../../../phone-question/fixtures/ask-open-again-v1.1/reopen-answer.json"
    ))
    .unwrap();
    bench.change_ends(ChangeEnd::Ran(Answer::Body(
        receipt["reply"].to_string().into_bytes(),
    )));
    assert_eq!(
        bench.page().notice,
        None,
        "there was an acknowledgement, not a lost reply"
    );
    bench.look_ends(Some(&open));
    assert_eq!(bench.page().state, State::Open);
    assert!(bench.page().previous.is_some());
    assert!(bench.changes.is_empty());
}

/// Nothing leaves before everything that has to be there is on the storage, one thing after the other.
#[test]
fn an_answer_leaves_after_its_words_and_its_line() {
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.stores = false;
    bench.answers(number, "Friday");
    // Typing has saved by itself, so more than one write can be before it.
    let has_line = |bench: &Bench| {
        let mut jobs = bench.jobs.iter();
        jobs.any(|job| matches!(job, Job::StartCommand { .. }))
    };
    while !has_line(&bench) {
        let said = bench.said();
        assert_eq!(said.last().unwrap(), "keep the half", "{said:?}");
        bench.storage_says(&Ok(()));
    }
    assert_eq!(bench.said(), ["line ask.answer"]);
    assert!(bench.changes.is_empty(), "without its line nothing leaves");
    assert_eq!(bench.page().state, State::Sending);
    bench.storage_says(&Ok(()));
    assert_eq!(bench.said(), ["change ask.persist_answer"]);
    let (_, _, params) = &bench.changes[0];
    assert_eq!(params["answer"], "Friday");
    assert_eq!(params["expectedRevision"], 1);

    bench.stores = true;
    bench.change_ends(recorded("ask-1", "Friday"));
    let said = bench.said();
    assert!(said.contains(&"end of the line".into()), "{said:?}");
    assert!(said.contains(&"settled ask-1@1".into()), "{said:?}");
    assert!(said.contains(&"delete the half".into()), "{said:?}");
    let page = bench.page();
    assert_eq!(page.notice, Some(Notice::AnswerSent));
    assert!(matches!(
        page.state,
        State::Settled(Settled::Answered {
            by: Some(AnsweredBy::Here),
            ..
        })
    ));
}

#[test]
fn a_phone_refused_keeps_the_unsent_answer_and_disables_sending() {
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.stores = false;
    bench.answers(number, "Friday");
    while !bench
        .jobs
        .iter()
        .any(|job| matches!(job, Job::StartCommand { .. }))
    {
        assert!(
            !bench.jobs.is_empty(),
            "the answer must still be going through storage"
        );
        bench.storage_says(&Ok(()));
    }
    bench.hear(Fact::RefusesPhone(1));
    bench.sees();
    let page = bench.page();
    assert_eq!(page.state, State::Open);
    assert_eq!(
        page.notice,
        Some(Notice::NotDone(What::Answer, Why::NotPaired))
    );
    assert_eq!(page.can.send, Err(NotYet::NotPaired));
    assert!(bench.changes.is_empty());

    bench.stores = true;
    bench.storage_says(&Ok(()));
    bench.hear(Fact::SessionUp(1));
    bench.sees();
    assert_eq!(
        bench.page().can.send,
        Ok(()),
        "the typed answer is still there"
    );
    assert!(
        bench.changes.is_empty(),
        "pairing does not retry the answer"
    );
}

#[test]
fn when_the_words_or_the_line_cannot_be_stored_nothing_leaves() {
    for fails_at in ["keep the half", "line ask.answer"] {
        let mut bench = Bench::new();
        let number = bench.opens_listed("ask-1");
        bench.stores = false;
        bench.answers(number, "Friday");
        for _ in 0..6 {
            let is_it = |job: &Job| {
                let what = match job {
                    Job::KeepAnswer(..) => "keep the half",
                    Job::StartCommand { .. } => "line ask.answer",
                    _ => "",
                };
                what == fails_at
            };
            // The answer is waiting behind the last "keep".
            let is_here = bench.jobs.iter().any(is_it) && bench.page().state == State::Sending;
            if is_here {
                bench.said();
                bench.storage_says(&Err(Error::Full));
                break;
            }
            bench.storage_says(&Ok(()));
        }
        assert!(bench.changes.is_empty(), "{fails_at}");
        let page = bench.page();
        assert_eq!(page.state, State::Open, "{fails_at}");
        let not_stored = Notice::NotDone(What::Answer, Why::NotStored);
        assert_eq!(page.notice, Some(not_stored), "{fails_at}");
        // The words are kept once the storage takes something again.
        bench.stores = true;
        bench.storage_says(&Ok(()));
        bench.waits(10 * SECOND);
        if fails_at == "keep the half" {
            let said = bench.said();
            assert!(said.contains(&"keep the half".into()), "{said:?}");
        }
    }
}

#[test]
fn each_end_of_a_change_reaches_the_page() {
    let not_done = |why| Some(Notice::NotDone(What::Answer, why));
    for (end, notice) in [
        (NotRun::NoConnection, not_done(Why::Unreachable)),
        (NotRun::NotReady, not_done(Why::Unreachable)),
        (NotRun::Restoring, not_done(Why::Restoring)),
        (
            NotRun::NotOffered,
            not_done(Why::Refused("unknown_method".into())),
        ),
    ] {
        let mut bench = Bench::new();
        let number = bench.opens_listed("ask-1");
        bench.answers(number, "Friday");
        // It's tried again for a while, and after that it hasn't been sent.
        for _ in 0..200 {
            if bench.page().state != State::Sending {
                break;
            }
            if bench.changes.is_empty() {
                bench.waits(SECOND);
            } else {
                bench.change_ends(ChangeEnd::DidNotRun(end));
            }
        }
        let page = bench.page();
        assert_eq!(page.state, State::Open, "{end:?}");
        assert_eq!(page.notice, notice, "{end:?}");
        let said = bench.said();
        assert!(!said.iter().any(|word| word.starts_with("settled")));
    }

    // Nobody knows. A look finds it recorded.
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.answers(number, "Friday");
    bench.said();
    bench.change_ends(ChangeEnd::Unknown(UnknownCause::ConnectionEnded));
    assert_eq!(bench.said(), ["look ask.get"]);
    bench.look_ends(Some(&answered("ask-1", 1, "Friday")));
    assert_eq!(bench.page().notice, Some(Notice::AnswerSent));
    assert!(bench.said().contains(&"settled ask-1@1".into()));
    assert!(bench.changes.is_empty(), "it didn't go a second time");
}

/// The computer tells everybody of an answer while its reply to this phone still travels.
#[test]
fn that_the_question_is_gone_waits_for_the_end_of_our_own_answer() {
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.answers(number, "Friday");
    bench.said();
    bench.lists("ask-1", None);
    assert_eq!(bench.page().state, State::Sending);
    assert_eq!(bench.said(), [""; 0], "nobody asks who has answered it");
    bench.change_ends(recorded("ask-1", "Friday"));
    let page = bench.page();
    assert_eq!(page.notice, Some(Notice::AnswerSent));
    assert!(
        matches!(
            &page.state,
            State::Settled(Settled::Answered {
                by: Some(AnsweredBy::Here),
                ..
            })
        ),
        "{:?}",
        page.state
    );

    // When ours surely didn't run, somebody else has ended it.
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.answers(number, "Friday");
    bench.lists("ask-1", None);
    bench.said();
    bench.hear(Fact::SessionDown(1));
    while bench.page().state == State::Sending {
        if !bench.changes.is_empty() {
            bench.change_ends(ChangeEnd::DidNotRun(NotRun::NoConnection));
        }
        bench.waits(SECOND);
    }
    let said = bench.said();
    assert!(said.contains(&"look ask.get".into()), "{said:?}");
}

/// The page can be left at any moment. The answer goes its way all the same, and nothing of the page stays behind.
#[test]
fn a_page_that_is_left_still_sends_what_was_tapped() {
    for left_after in 0..5 {
        let mut bench = Bench::new();
        let number = bench.opens_listed("ask-1");
        bench.stores = false;
        bench.answers(number, "Friday");
        for step in 0..5 {
            if step == left_after {
                bench.does(Doing::closes);
                assert!(bench.doing.questions.page().is_none());
            }
            bench.storage_says(&Ok(()));
        }
        assert_eq!(bench.changes.len(), 1, "left after {left_after}");
        bench.stores = true;
        bench.change_ends(recorded("ask-1", "Friday"));
        assert!(bench.said().contains(&"settled ask-1@1".into()));
        bench.waits(20 * SECOND);
        assert_eq!(bench.doing.machines(), 0, "left after {left_after}");
    }
}

#[test]
fn two_pages_one_after_the_other_do_not_touch_each_other() {
    let mut bench = Bench::new();
    let first = bench.opens_listed("ask-1");
    bench.answers(first, "Friday");
    let second = bench.opens_listed("ask-2");
    assert_ne!(first, second);
    let before = bench.page();
    // What the screen still shows of the first page can be tapped until the second one is drawn.
    bench.on_question(first, OnQuestion::Dismiss { page: 1 });
    assert_eq!(bench.page(), before);
    bench.change_ends(recorded("ask-1", "Friday"));
    assert_eq!(bench.page(), before);
    assert!(bench.said().contains(&"settled ask-1@1".into()));

    // And the same question once more, while its answer is on its way.
    bench.answers(second, "Monday");
    bench.does(Doing::closes);
    let third = bench.opens("ask-2");
    assert_ne!(second, third);
    assert_eq!(bench.page().state, State::Sending);
    bench.on_question(second, OnQuestion::AskBack { page: u64::MAX });
    bench.change_ends(recorded("ask-2", "Monday"));
    assert_eq!(bench.page().notice, Some(Notice::AnswerSent));
}

#[test]
fn a_new_round_shows_at_once_and_an_old_list_changes_nothing() {
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.answers(number, "Friday");
    bench.change_ends(recorded("ask-1", "Friday"));
    let is_settled = |bench: &Bench| matches!(bench.page().state, State::Settled(_));
    assert!(is_settled(&bench));
    bench.lists("ask-1", Some(&question("ask-1", 1)));
    assert!(is_settled(&bench), "the list is simply old");
    bench.lists("ask-1", Some(&question("ask-1", 2)));
    assert_eq!(bench.page().state, State::Open);
    // The entry stays as it is: it hides the old version, and the pages show the new one.
    assert_eq!(bench.doing.wants().settled[0].version, 1);
    bench.seen.forgotten = vec![phone_views::NeedsKey::Question("ask-1".into())];
    bench.said();
    bench.sees();
    assert_eq!(bench.said(), ["settled "]);
    assert!(bench.doing.wants().settled.is_empty());
}

#[test]
fn leaving_the_front_saves_what_is_half_written() {
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.on_question(
        number,
        OnQuestion::Typed {
            field: phone_question::Field::Words,
            number: 0,
            text: "Fri".into(),
        },
    );
    assert_eq!(bench.said(), [""; 0], "not for each letter");
    bench.does(|doing, now| {
        assert!(doing.back(now).is_empty(), "nothing is under way");
    });
    assert_eq!(bench.said(), ["keep the half"]);
}

/// Before the keys are open nobody can say what is half written, so there's no page yet that could be typed into.
#[test]
fn a_page_waits_for_the_keys() {
    let mut bench = Bench::with(Found::default());
    bench.lists("ask-1", Some(&question("ask-1", 1)));
    bench.said();
    bench.opens("ask-1");
    assert_eq!(bench.said(), [""; 0]);
    assert!(bench.doing.questions.page().is_none());
    bench.does(|doing, now| doing.unlocked(Vec::new(), Vec::new(), Vec::new(), now));
    assert_eq!(bench.said()[0], "read the half");
    assert_eq!(bench.page().state, State::Open);
}

/// One change, and three jobs that write: the words, the line, and the end of both. The last job finds nothing left.
#[test]
fn an_answer_costs_three_writes() {
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    bench.on_question(
        number,
        OnQuestion::Chose {
            question: None,
            option: "Staging".into(),
        },
    );
    bench.waits(600);
    bench.said();
    let page = bench.page().number;
    bench.on_question(number, OnQuestion::Send { page });
    bench.change_ends(recorded("ask-1", "Staging"));
    bench.waits(60 * SECOND);
    assert_eq!(
        bench.said(),
        [
            "keep the half",
            "line ask.answer",
            "change ask.persist_answer",
            "end of the line",
            "settled ask-1@1",
            "delete the half",
            "tidy",
        ]
    );
}

#[test]
fn typing_for_a_minute_writes_at_most_twelve_times() {
    let mut bench = Bench::new();
    let number = bench.opens_listed("ask-1");
    let mut text = String::new();
    for _ in 0..200 {
        text.push('a');
        bench.on_question(
            number,
            OnQuestion::Typed {
                field: phone_question::Field::Words,
                number: 0,
                text: text.clone(),
            },
        );
        bench.waits(300);
    }
    let writes = bench.said();
    assert!(
        writes.iter().all(|word| word == "keep the half"),
        "{writes:?}"
    );
    assert!((1..=12).contains(&writes.len()), "{} writes", writes.len());
}

/// A Fonso proposes to retire another one. The names behind its ids are here, as they are for a person who can read the page.
fn proposal_to_retire(bench: &mut Bench) -> PageNumber {
    let mut record = question("ask-1", 1);
    record["purpose"] = "hire_decision".into();
    record["options"] = json!([{ "label": "Approve" }, { "label": "Decline" }]);
    record["hireDecision"] =
        json!({ "action": "retire", "agentId": "wren", "name": "Harbour-signs" });
    bench.lists("ask-1", Some(&record));
    let number = bench.opens("ask-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&record));
    }
    let wren = phone_views::Asker {
        fonso: "wren".into(),
        name: Some("Harbour-signs".into()),
        face: phone_views::Face::default(),
    };
    let names = phone_question::Names {
        fonsos: [("wren".into(), wren)].into(),
        ..phone_question::Names::default()
    };
    let names = phone_question::Event::Names(Arc::new(names));
    bench.does(|doing, now| doing.tell_question(&"ask-1".into(), names, now));
    bench.said();
    number
}

/// The yes and the no to a proposal reach the page with the number of what the person has seen.
#[test]
fn a_yes_to_a_proposal_goes_only_with_the_page_that_was_seen() {
    let mut bench = Bench::new();
    let number = proposal_to_retire(&mut bench);
    // This page didn't say yet whom it's about.
    bench.on_question(number, OnQuestion::Approve { page: 1 });
    assert!(bench.changes.is_empty());
    assert_eq!(bench.page().notice, Some(Notice::Updated));

    let page = bench.page().number;
    bench.on_question(number, OnQuestion::Approve { page });
    let (_, operation, params) = &bench.changes[0];
    assert_eq!(operation, "ask.persist_answer");
    assert_eq!(params["answer"], "Approve");
    assert_eq!(params["expectedRevision"], 1);

    let mut bench = Bench::new();
    let number = proposal_to_retire(&mut bench);
    let reply = OnQuestion::Typed {
        field: phone_question::Field::Reply,
        number: 0,
        text: "The printer still asks.".into(),
    };
    bench.on_question(number, reply);
    let page = bench.page().number;
    bench.on_question(number, OnQuestion::Decline { page });
    let (_, _, params) = &bench.changes[0];
    assert_eq!(params["answer"], "Decline");
    assert_eq!(params["reply"], "The printer still asks.");
}
