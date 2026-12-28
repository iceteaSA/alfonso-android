//! The move to another harness: the sheet, the yes, the way and the end.

use phone_programs::Program;
use phone_setup::{
    Came, End, Event, History, Model, ModelList, MoveCard, MoveQuestion, MoveSheet, MoveState,
    Offered, OnItsWay, Order, Place, Refusal, Runner, StartState, StepName, StopNews, Tap, Trouble,
    WatchId, WhyNot,
};
use serde_json::{Value, json};

use crate::support::*;

const STATUS: &str = "agent.switch_status";
const TARGETS: &str = "agent.switch_targets";

fn model() -> Model {
    Model {
        provider: "anthropic".into(),
        model: "claude".into(),
        variant: None,
        service_tier: None,
    }
}

fn target(harness: &str, more: &Value) -> Value {
    let mut target = json!({"harness": harness, "runnerModule": "thalamus-harness",
        "title": harness.to_uppercase(), "offered": true, "history": "sealed"});
    for (name, value) in more.as_object().expect("an object") {
        target[name] = value.clone();
    }
    target
}

fn targets(pi: &Value) -> Value {
    let same = json!({"offered": false, "reason": "same_harness"});
    json!({"targets": [target("opencode2", &same), target("claude-code", &json!({})), target("pi", pi)]})
}

fn notice(words: &str) -> Value {
    json!({ "notice": words })
}

fn record(id: &str, state: &str, more: &Value) -> Value {
    let model = json!({"provider": "anthropic", "model": "claude"});
    let mut record = json!({"switchId": id, "agentId": FAY, "state": state, "cancellable": state == "running",
        "step": "hold", "steps": [{"name": "hold", "state": "running"}], "startedAtMs": 1, "endedAtMs": null,
        "from": {"harness": "opencode2", "model": model}, "to": {"harness": "pi", "model": model}});
    for (name, value) in more.as_object().expect("an object") {
        record[name] = value.clone();
    }
    json!({ "switch": record })
}

fn never() -> Value {
    json!({"switch": null})
}

/// "Setup" is in front, and everything was read.
fn at_setup(pi: &Value, last: &Value) -> Phone {
    let mut phone = Phone::at(Place::Setup, &json!({}));
    phone.answers(TARGETS, &targets(pi));
    phone.answers(STATUS, last);
    phone
}

fn runner(harness: &str) -> Runner {
    Runner {
        module: "thalamus-harness".into(),
        harness: harness.into(),
    }
}

#[track_caller]
fn models_read_id(phone: &Phone) -> phone_setup::ReadId {
    phone
        .said
        .iter()
        .rev()
        .find_map(|order| match order {
            Order::ReadModels { id, .. } => Some(*id),
            _ => None,
        })
        .expect("a models reading")
}

#[track_caller]
fn question(phone: &Phone) -> MoveQuestion {
    match phone.tab().move_sheet {
        Some(MoveSheet::Question(question)) => question,
        sheet => panic!("no question: {sheet:?}"),
    }
}

/// Computers have two words for OpenCode 2. Whichever one a chat has, the page knows the program, also before anything was read of the harnesses, and
/// nobody is offered a move to where they are.
#[test]
fn both_words_of_a_program_are_one_harness() {
    for (home, other) in [("opencode", "opencode2"), ("opencode2", "opencode")] {
        let row = json!({"residence": {"harness": home, "state": "active"}});
        let mut phone = Phone::at(Place::Setup, &row);
        let harness = phone.tab().harness.expect("it runs somewhere");
        assert_eq!((&*harness.id, &harness.program), (home, &Program::OpenCode));
        assert_eq!(harness.name.as_deref(), Some("OpenCode 2"));

        let all = [target(other, &json!({})), target("pi", &json!({}))];
        phone.answers(TARGETS, &json!({ "targets": all }));
        phone.answers(STATUS, &never());
        phone.event(Event::OpenMove);
        let Some(MoveSheet::Harnesses { targets }) = phone.tab().move_sheet else {
            panic!("the sheet is open");
        };
        assert_eq!(targets[0].offer, Offered::No(WhyNot::RunsOnIt), "{other}");
        assert!(matches!(targets[1].offer, Offered::Yes { .. }));
        phone.event(Event::ChooseHarness(other.into()));
        assert!(matches!(
            phone.tab().move_sheet,
            Some(MoveSheet::Harnesses { .. })
        ));
    }
}

/// The computer gets the word back that it has used itself, and its record may have the other one.
#[test]
fn a_move_goes_out_with_the_word_of_the_computer() {
    let row = json!({"residence": {"harness": "claude-code", "state": "active"}});
    let mut phone = Phone::at(Place::Setup, &row);
    phone.answers(
        TARGETS,
        &json!({"targets": [target("opencode", &json!({}))]}),
    );
    phone.answers(STATUS, &never());
    phone.event(Event::OpenMove);
    phone.event(Event::ChooseHarness("opencode".into()));
    let id = models_read_id(&phone);
    let asks = |order: &Order| matches!(order, Order::ReadModels { runner: its, .. } if *its == runner("opencode"));
    assert!(phone.said.iter().any(asks), "{:?}", phone.said);
    phone.event(Event::Models(
        id,
        ModelList::Models {
            models: [model()].into(),
        },
    ));
    phone.event(Event::ChooseModel(model()));
    phone.event(Event::Confirm(question(&phone).id));
    let (id, tap) = phone.tapped();
    assert!(
        matches!(&tap, Tap::StartMove { harness, .. } if &**harness == "opencode"),
        "{tap:?}"
    );

    // The answer is lost, and the state of the move says how it ended.
    phone.event(Event::Ended(id, End::NotKnown));
    let model = json!({"provider": "anthropic", "model": "claude"});
    let to = json!({"to": {"harness": "opencode2", "model": model}});
    phone.answers(STATUS, &record("sw_1", "running", &to));
    assert_eq!(card(&phone).to.program, Program::OpenCode);
    assert_eq!(phone.tab().move_sheet, None);
}

/// The question about a move to Pi stands on the screen.
fn at_the_question(pi: &Value, last: &Value) -> Phone {
    let mut phone = at_setup(pi, last);
    phone.event(Event::OpenMove);
    phone.answers(TARGETS, &targets(pi));
    phone.event(Event::ChooseHarness("pi".into()));
    let id = models_read_id(&phone);
    assert_eq!(
        phone.said,
        [Order::ReadModels {
            id,
            computer: studio(),
            runner: runner("pi"),
        }]
    );
    phone.event(Event::Models(
        id,
        ModelList::Models {
            models: [model()].into(),
        },
    ));
    phone.event(Event::ChooseModel(model()));
    phone
}

/// A yes to Pi has gone out.
fn confirmed(last: &Value) -> (Phone, phone_setup::TapId) {
    let mut phone = at_the_question(&json!({}), last);
    phone.event(Event::Confirm(question(&phone).id));
    let (id, _) = phone.tapped();
    (phone, id)
}

fn begun(switch: &str) -> End {
    End::Done {
        switch: Some(switch.into()),
    }
}

#[track_caller]
fn card(phone: &Phone) -> MoveCard {
    phone.tab().card.expect("a card")
}

fn trouble(phone: &Phone) -> Option<Trouble> {
    match phone.tab().start?.state {
        StartState::Trouble(trouble) => Some(trouble),
        StartState::OnItsWay(_) => None,
    }
}

fn watch(phone: &Phone) -> WatchId {
    let watch = phone.said.iter().find_map(|order| match order {
        Order::Watch { id, .. } => Some(*id),
        _ => None,
    });
    watch.unwrap_or_else(|| panic!("no watch: {:?}", phone.said))
}

#[test]
fn a_notice_has_to_be_on_the_screen_before_there_is_a_yes() {
    let words = "  Exactly these words.\n";
    let mut phone = at_the_question(&notice(words), &never());
    let its = question(&phone);
    assert_eq!(its.notice.as_deref(), Some(words), "as it was served");
    assert_eq!(its.history, History::StaysBehind);
    assert!(!its.can_confirm);
    phone.event(Event::Confirm(its.id));
    phone.taps_nothing();
    phone.event(Event::NoticeShown(its.id));
    assert!(question(&phone).can_confirm);
    phone.event(Event::Confirm(its.id));
    let (_, tap) = phone.tapped();
    let expected = Tap::StartMove {
        fonso: FAY.into(),
        harness: "pi".into(),
        model: model(),
        notice_shown: true,
        before: None,
    };
    assert_eq!(tap, expected);
    phone.event(Event::Confirm(its.id));
    phone.taps_nothing();
}

#[test]
fn a_move_without_a_notice_claims_none() {
    let mut phone = at_the_question(&json!({}), &record("s0", "done", &json!({})));
    let its = question(&phone);
    phone.event(Event::Confirm(its.id));
    let (_, tap) = phone.tapped();
    let Tap::StartMove {
        notice_shown,
        before,
        ..
    } = tap
    else {
        panic!("a move: {tap:?}");
    };
    assert!(!notice_shown);
    assert_eq!(before, Some(("s0".into(), false)));
}

#[test]
fn a_notice_that_changes_makes_another_question() {
    let mut phone = at_the_question(&notice("One."), &never());
    let old = question(&phone).id;
    phone.event(Event::NoticeShown(old));
    phone.event(Event::ReadAnew);
    phone.answers(TARGETS, &targets(&notice("Two.")));
    let new = question(&phone);
    assert_ne!(new.id, old);
    assert!(new.has_changed && !new.can_confirm);
    // The person has tapped on what stood there a moment ago.
    for event in [
        Event::NoticeShown(old),
        Event::Confirm(old),
        Event::Confirm(new.id),
    ] {
        phone.event(event);
        phone.taps_nothing();
    }

    // The harness can't be chosen any more, and its row says why.
    phone.event(Event::ReadAnew);
    let gone = json!({"offered": false, "reason": "harness_unsupported"});
    phone.answers(TARGETS, &targets(&gone));
    let Some(MoveSheet::Harnesses { targets: its }) = phone.tab().move_sheet else {
        panic!("the first page");
    };
    assert_eq!(its[2].offer, Offered::No(WhyNot::NotSupported));
}

#[test]
fn what_cannot_be_read_cannot_be_chosen() {
    for odd in [
        json!({"notice": 5}),
        json!({"notice": " "}),
        json!({"history": "a new word"}),
        json!({"history": 1}),
    ] {
        let mut phone = at_setup(&odd, &never());
        phone.event(Event::OpenMove);
        phone.event(Event::ChooseHarness("pi".into()));
        assert_eq!(phone.said, [], "{odd}");
        let Some(MoveSheet::Harnesses { targets: its }) = phone.tab().move_sheet else {
            panic!("the first page");
        };
        assert_eq!(its[2].offer, Offered::No(WhyNot::Other), "{odd}");
        assert!(matches!(its[1].offer, Offered::Yes { .. }));
    }
}

#[test]
fn the_sheet_goes_forward_and_back() {
    let mut phone = at_setup(&json!({}), &never());
    phone.event(Event::ChooseHarness("pi".into()));
    assert_eq!(phone.tab().move_sheet, None, "it isn't open");
    phone.event(Event::OpenMove);
    phone.event(Event::ChooseHarness("opencode2".into()));
    assert!(matches!(
        phone.tab().move_sheet,
        Some(MoveSheet::Harnesses { .. })
    ));
    phone.event(Event::ChooseHarness("pi".into()));
    let pi_id = models_read_id(&phone);
    let other_id = phone
        .asked
        .iter()
        .map(|asked| asked.id)
        .find(|id| *id != pi_id)
        .expect("another reading that is out");
    // An answer to another reading, one that couldn't be read, and a model that isn't in it.
    phone.event(Event::Models(
        other_id,
        ModelList::Models {
            models: [model()].into(),
        },
    ));
    phone.event(Event::ChooseModel(model()));
    phone.event(Event::Models(pi_id, ModelList::Failed));
    phone.event(Event::ChooseModel(model()));
    let Some(MoveSheet::Models { models, to }) = phone.tab().move_sheet else {
        panic!("the models");
    };
    assert_eq!(
        (models, to.name.as_deref()),
        (Some(ModelList::Failed), Some("PI"))
    );
    phone.event(Event::BackInMove);
    phone.event(Event::ChooseHarness("claude-code".into()));
    let cc_id = models_read_id(&phone);
    phone.event(Event::Models(
        cc_id,
        ModelList::Models {
            models: [model()].into(),
        },
    ));
    phone.event(Event::ChooseModel(model()));
    assert_eq!(&*question(&phone).to.id, "claude-code");
    phone.event(Event::BackInMove);
    assert!(matches!(
        phone.tab().move_sheet,
        Some(MoveSheet::Models { .. })
    ));
    phone.event(Event::CloseMove);
    assert_eq!(phone.tab().move_sheet, None);
}

#[test]
fn a_move_that_has_begun_is_said_at_once_and_its_end_only_by_the_computer() {
    let (mut phone, id) = confirmed(&never());
    let start = phone.tab().start.expect("it's on its way");
    assert_eq!(start.state, StartState::OnItsWay(OnItsWay::Sending));
    phone.ends(id, begun("s1"));
    assert_eq!((phone.tab().move_sheet, phone.tab().start), (None, None));
    let its = card(&phone);
    assert_eq!(
        (&*its.switch, its.state, its.steps.len()),
        ("s1", MoveState::Moves, 0)
    );
    assert!(!its.can_stop && !phone.tab().can_move);
    let watch = watch(&phone);

    let tells = |phone: &mut Phone, record: Value| {
        phone.event(Event::Notice(watch, record.to_string().into_bytes()));
        card(phone)
    };
    let its = tells(&mut phone, record("s1", "running", &json!({})));
    assert_eq!((its.steps[0].name, its.can_stop), (StepName::Pause, true));
    let its = tells(&mut phone, record("s1", "a new word", &json!({})));
    assert_eq!(its.state, MoveState::Moves, "an unknown word is no end");
    let its = tells(&mut phone, record("s1", "done", &json!({})));
    assert_eq!((its.state, its.can_stop), (MoveState::Done, false));
    // The watch isn't needed any more, and the Fonso runs on another harness now.
    assert!(phone.said.contains(&Order::EndWatch(watch)));
    assert!(phone.wants().contains(&"agent.details"));

    // Who comes back later doesn't read of it again.
    phone.event(Event::Front(None));
    phone.front(FAY, Place::Setup);
    assert_eq!(phone.tab().card, None);
}

#[test]
fn a_refused_yes_leaves_a_new_question_behind() {
    let mut phone = at_the_question(&notice("Read this."), &never());
    let old = question(&phone).id;
    phone.event(Event::NoticeShown(old));
    phone.event(Event::Confirm(old));
    let (id, _) = phone.tapped();
    phone.ends(id, refused("model_not_served"));
    let code = Refusal::Code {
        reasons: None,
        code: "model_not_served".into(),
    };
    assert_eq!(trouble(&phone), Some(Trouble::Refused(code)));
    // Its answer was given. The next yes needs the notice before the eyes once more.
    let new = question(&phone);
    assert!(new.id != old && !new.can_confirm);
    phone.event(Event::Confirm(old));
    phone.taps_nothing();
    phone.event(Event::NoticeShown(new.id));
    phone.event(Event::Confirm(new.id));
    phone.tapped();
    assert_eq!(trouble(&phone), None);
}

#[test]
fn after_a_lost_answer_only_the_computer_says_whether_it_moves() {
    let elsewhere =
        json!({"harness": "broca", "model": {"provider": "anthropic", "model": "claude"}});
    let cases = [
        // (what there was before, what there is now, whether that's the move)
        (never(), record("s1", "running", &json!({})), true),
        (
            record("s0", "done", &json!({})),
            record("s1", "aborted", &json!({})),
            true,
        ),
        (never(), never(), false),
        (
            record("s0", "aborted", &json!({})),
            record("s0", "aborted", &json!({})),
            false,
        ),
        (
            never(),
            record("s1", "done", &json!({ "to": elsewhere })),
            false,
        ),
    ];
    for (before, now, has_begun) in cases {
        let (mut phone, id) = confirmed(&before);
        phone.ends(id, End::NotKnown);
        let start = phone.tab().start.expect("nobody knows yet");
        assert_eq!(start.state, StartState::OnItsWay(OnItsWay::Checking));
        phone.taps_nothing();
        phone.answers(STATUS, &now);
        assert_eq!(phone.tab().card.is_some(), has_begun, "{now}");
        assert_eq!(phone.tab().move_sheet.is_none(), has_begun, "{now}");
        let expected = (!has_begun).then_some(Trouble::NotKnown);
        assert_eq!(trouble(&phone), expected, "{now}");
        phone.wait(MINUTE);
        phone.taps_nothing();
    }
}

#[test]
fn a_move_that_begins_late_takes_back_the_word_that_nobody_knows() {
    let (mut phone, id) = confirmed(&never());
    phone.ends(id, End::NotKnown);
    phone.answers(STATUS, &never());
    assert_eq!(trouble(&phone), Some(Trouble::NotKnown));
    let switch = json!({"switchId": "s1", "state": "running", "to": {"harness": "pi"}});
    phone.list(vec![fonso(FAY, &json!({ "switch": switch }))]);
    let watch = watch(&phone);
    assert_eq!(phone.tab().move_sheet, None);
    let running = record("s1", "running", &json!({}));
    phone.event(Event::Notice(watch, running.to_string().into_bytes()));
    assert_eq!(trouble(&phone), None);
    assert_eq!(card(&phone).state, MoveState::Moves);
}

#[test]
fn a_stuck_move_is_tried_again_without_a_claim() {
    let stuck = record("s1", "stuck", &json!({"stopped": {"code": "move_failed"}}));
    let mut phone = at_setup(&notice("Something."), &stuck);
    let its = card(&phone);
    assert_eq!(
        (its.state, its.can_try_again),
        (MoveState::Stuck { says: None }, true)
    );
    assert!(!phone.tab().can_move);
    phone.event(Event::TryAgain("s0".into()));
    phone.taps_nothing();
    phone.event(Event::TryAgain("s1".into()));
    let (id, tap) = phone.tapped();
    let expected = Tap::StartMove {
        fonso: FAY.into(),
        harness: "pi".into(),
        model: model(),
        notice_shown: false,
        before: Some(("s1".into(), true)),
    };
    assert_eq!(tap, expected);
    phone.event(Event::TryAgain("s1".into()));
    phone.taps_nothing();

    phone.ends(id, refused("switch_notice_required"));
    let code = Refusal::Code {
        reasons: None,
        code: "switch_notice_required".into(),
    };
    assert_eq!(trouble(&phone), Some(Trouble::Refused(code)));
    phone.answers(STATUS, &stuck);
    phone.event(Event::TryAgain("s1".into()));
    let (id, _) = phone.tapped();
    phone.ends(id, begun("s1"));
    assert_eq!(card(&phone).state, MoveState::Moves);
    phone.answers(
        STATUS,
        &record("s1", "running", &json!({"cancellable": false})),
    );
    assert_eq!(
        (card(&phone).state, card(&phone).can_stop),
        (MoveState::Moves, false)
    );
}

/// The computer's sentence is there only when it names the part of CortexKit that has refused, and nothing that turns or hides a text gets
/// through with it.
#[test]
fn a_refused_step_is_told_in_the_words_of_the_computer() {
    let says = |state: &str, stopped: Value| {
        let mut phone = at_setup(&notice("Something."), &record("s1", "running", &json!({})));
        let more = json!({"cancellable": false, "stopped": stopped});
        phone.wait(5_000);
        phone.answers(STATUS, &record("s1", state, &more));
        match card(&phone).state {
            MoveState::Stuck { says } | MoveState::Stopped { says, .. } => says,
            other => panic!("{other:?}"),
        }
    };
    let named = json!({"module": "magic-context", "message": "history_changed at 7"});
    for state in ["stuck", "aborted"] {
        let refused = |message: Value, detail: &Value| {
            says(
                state,
                json!({"code": "owner_refused", "message": message, "detail": detail}),
            )
        };
        let words = "Magic Context refused a step of the move.";
        assert_eq!(refused(words.into(), &named).as_deref(), Some(words));
        let strange = "Magic\u{202e} Context\nrefused a step\u{200b} of the move. ";
        assert_eq!(refused(strange.into(), &named).as_deref(), Some(words));
        // Without the part's name, and with something else in the place of the sentence, it's as before.
        for (message, detail) in [
            (words.into(), &json!({"message": "history_changed at 7"})),
            (words.into(), &json!({"module": 7})),
            (words.into(), &Value::Null),
            (Value::Null, &named),
            (" ".into(), &named),
            (json!({"text": words}), &named),
        ] {
            assert_eq!(refused(message, detail), None);
        }
    }
}

#[test]
fn what_becomes_of_a_stop() {
    let running = record("s1", "running", &json!({}));
    let on = record("s1", "running", &json!({"cancellable": false}));
    let back = record(
        "s1",
        "running",
        &json!({"cancellable": false, "stopped": {"code": "cancelled"}}),
    );
    let stopped = record(
        "s1",
        "aborted",
        &json!({"cancellable": false, "stopped": {"code": "cancelled"},
            "steps": [{"name": "wrap_up", "state": "failed"}]}),
    );
    let other = record("s2", "running", &json!({"cancellable": false}));
    let over = MoveState::Stopped {
        by_person: true,
        during: Some(StepName::Summarize),
        says: None,
    };
    let not_known = Some(StopNews::Trouble(Trouble::NotKnown));
    let too_late = || refused("switch_not_cancellable");
    let cases = [
        (done(), &back, MoveState::GoesBack, None),
        (done(), &stopped, over.clone(), None),
        (too_late(), &on, MoveState::Moves, Some(StopNews::TooLate)),
        // It has stopped all the same, for example because of an earlier tap.
        (too_late(), &stopped, over, None),
        (too_late(), &back, MoveState::GoesBack, None),
        // Somebody has started another one meanwhile, and nothing of this is about that.
        (too_late(), &other, MoveState::Moves, None),
        (End::NotKnown, &running, MoveState::Moves, not_known),
        (End::NotKnown, &on, MoveState::Moves, None),
        (End::NotKnown, &back, MoveState::GoesBack, None),
        (
            End::NotSent,
            &running,
            MoveState::Moves,
            Some(StopNews::Trouble(Trouble::NotSent)),
        ),
    ];
    for (end, found, state, news) in cases {
        let mut phone = at_setup(&json!({}), &running);
        phone.event(Event::StopMove("s0".into()));
        phone.taps_nothing();
        phone.event(Event::StopMove("s1".into()));
        let (id, tap) = phone.tapped();
        let expected = Tap::StopMove {
            fonso: FAY.into(),
            switch: "s1".into(),
        };
        assert_eq!(tap, expected);
        assert_eq!(
            (card(&phone).stop, card(&phone).can_stop),
            (Some(OnItsWay::Sending), false)
        );
        phone.ends(id, end.clone());
        assert_eq!(
            card(&phone).state,
            MoveState::Moves,
            "nobody has said anything else yet"
        );
        assert_eq!(card(&phone).stop, Some(OnItsWay::Checking));
        phone.answers(STATUS, found);
        let its = card(&phone);
        assert_eq!(
            (its.state, its.stop_news, its.stop),
            (state, news, None),
            "{end:?} {found}"
        );
    }
}

#[test]
fn an_answer_that_a_notice_has_overtaken_changes_nothing() {
    let mut phone = at_setup(&json!({}), &record("s1", "running", &json!({})));
    let watch = watch(&phone);
    phone.wait(5 * SECOND);
    let old = phone.take(STATUS);
    let over = record("s1", "done", &json!({"cancellable": false}));
    phone.event(Event::Notice(watch, over.to_string().into_bytes()));
    let body = record("s1", "running", &json!({})).to_string().into_bytes();
    phone.event(Event::Read(old.id, Came::Answer(body)));
    assert_eq!(card(&phone).state, MoveState::Done);
}

#[test]
fn a_move_on_another_device_closes_the_sheet() {
    let mut phone = at_the_question(&json!({}), &never());
    let id = question(&phone).id;
    let switch = json!({"switchId": "s1", "state": "running", "to": {"harness": "pi"}});
    phone.list(vec![fonso(FAY, &json!({ "switch": switch }))]);
    assert_eq!(
        (phone.tab().move_sheet, phone.tab().can_move),
        (None, false)
    );
    phone.event(Event::Confirm(id));
    phone.taps_nothing();
}

#[test]
fn without_the_last_move_or_the_harnesses_no_move_is_offered() {
    let mut phone = Phone::at(Place::Setup, &json!({}));
    phone.answers(TARGETS, &targets(&json!({})));
    assert!(
        !phone.tab().can_move,
        "a lost answer could never be settled"
    );
    phone.answers(STATUS, &never());
    assert!(phone.tab().can_move);

    let mut phone = Phone::at(Place::Setup, &json!({}));
    phone.answers(STATUS, &never());
    phone.brings(TARGETS, Came::NotOffered);
    assert!(!phone.tab().can_move);
    assert_eq!(phone.tab().targets, phone_setup::Known::NotOffered);
    phone.wait(MINUTE);
    assert!(
        !phone.wants().contains(&TARGETS),
        "it isn't asked again in this session"
    );
}

fn models_ids(orders: &[Order]) -> Vec<phone_setup::ReadId> {
    orders
        .iter()
        .filter_map(|order| match order {
            Order::ReadModels { id, .. } => Some(*id),
            _ => None,
        })
        .collect()
}

#[track_caller]
fn sheet_models(phone: &Phone) -> Option<ModelList> {
    match phone.tab().move_sheet {
        Some(MoveSheet::Models { models, .. }) => models,
        other => panic!("no models sheet: {other:?}"),
    }
}

fn at_models_sheet() -> Phone {
    let mut phone = at_setup(&json!({}), &never());
    phone.event(Event::OpenMove);
    phone.event(Event::ChooseHarness("pi".into()));
    phone
}

#[test]
fn a_list_that_is_still_starting_is_asked_every_ten_seconds_until_it_has_models() {
    use phone_setup::ModelsWhy;

    let mut phone = at_models_sheet();
    let first = models_read_id(&phone);
    phone.event(Event::Models(
        first,
        ModelList::NothingToChoose(ModelsWhy::Pending),
    ));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );

    let said = phone.wait(9 * SECOND + 999);
    assert!(models_ids(&said).is_empty());
    let said = phone.wait(1);
    let ids = models_ids(&said);
    assert_eq!(ids.len(), 1, "{said:?}");
    let second = ids[0];

    // While a repeat is out, nothing asks a second one, and the reason stays on the sheet.
    let said = phone.wait(9 * SECOND);
    assert!(models_ids(&said).is_empty(), "{said:?}");
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );

    phone.event(Event::Models(
        second,
        ModelList::NothingToChoose(ModelsWhy::Pending),
    ));
    assert!(models_ids(&phone.said).is_empty());
    let said = phone.wait(999);
    assert!(models_ids(&said).is_empty());
    let said = phone.wait(1);
    let ids = models_ids(&said);
    assert_eq!(ids.len(), 1, "{said:?}");
    let third = ids[0];

    phone.event(Event::Models(
        third,
        ModelList::Models {
            models: [model()].into(),
        },
    ));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::Models {
            models: [model()].into()
        })
    );
    let said = phone.wait(MINUTE);
    assert!(models_ids(&said).is_empty(), "{said:?}");
}

#[test]
fn a_repeat_that_fails_keeps_the_reason_and_tries_at_the_next_ten_seconds() {
    use phone_setup::ModelsWhy;

    let mut phone = at_models_sheet();
    let first = models_read_id(&phone);
    phone.event(Event::Models(
        first,
        ModelList::NothingToChoose(ModelsWhy::Pending),
    ));
    let said = phone.wait(10 * SECOND);
    let ids = models_ids(&said);
    assert_eq!(ids.len(), 1);
    let second = ids[0];

    phone.event(Event::Models(second, ModelList::Failed));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );
    // No five-second failure pause here: the next try belongs to the next ten seconds.
    let said = phone.wait(5 * SECOND);
    assert!(models_ids(&said).is_empty(), "{said:?}");
    let said = phone.wait(5 * SECOND);
    let ids = models_ids(&said);
    assert_eq!(ids.len(), 1, "{said:?}");

    // A later answer with a reason that doesn't pass by itself stops the polling.
    phone.event(Event::Models(
        ids[0],
        ModelList::NothingToChoose(ModelsWhy::NoLoginFits),
    ));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::NoLoginFits))
    );
    let said = phone.wait(MINUTE);
    assert!(models_ids(&said).is_empty());
}

#[test]
fn an_unnamed_program_is_still_read_again_on_list_pending() {
    use phone_setup::ModelsWhy;

    let mut phone = at_setup(&json!({"title": ""}), &never());
    phone.event(Event::OpenMove);
    phone.event(Event::ChooseHarness("pi".into()));
    let id = models_read_id(&phone);
    phone.event(Event::Models(
        id,
        ModelList::NothingToChoose(ModelsWhy::Pending),
    ));
    // No name for people, so no reason on the sheet, and yet the list is read again.
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::Models {
            models: Vec::new().into()
        })
    );
    let said = phone.wait(10 * SECOND);
    assert_eq!(models_ids(&said).len(), 1, "{said:?}");
}

#[test]
fn chosen_left_and_chosen_again_counts_no_old_answer_and_closed_stops_asking() {
    use phone_setup::ModelsWhy;

    let mut phone = at_models_sheet();
    let old = models_read_id(&phone);
    phone.event(Event::BackInMove);
    assert!(phone.said.contains(&Order::Forget(old)), "{:?}", phone.said);
    phone.event(Event::ChooseHarness("pi".into()));
    let current = models_read_id(&phone);
    assert_ne!(old, current);

    phone.event(Event::Models(
        old,
        ModelList::Models {
            models: [model()].into(),
        },
    ));
    assert_eq!(sheet_models(&phone), None, "an old answer counted");
    phone.event(Event::Models(
        current,
        ModelList::NothingToChoose(ModelsWhy::Pending),
    ));
    assert_eq!(
        sheet_models(&phone),
        Some(ModelList::NothingToChoose(ModelsWhy::Pending))
    );

    // Closed while the ten-second timer waits: nothing is asked any more.
    phone.event(Event::CloseMove);
    assert_eq!(phone.tab().move_sheet, None);
    let said = phone.wait(MINUTE);
    assert!(models_ids(&said).is_empty(), "{said:?}");

    // Closed while a repeat is out: its late answer doesn't count on a sheet opened afterwards either.
    phone.event(Event::OpenMove);
    phone.event(Event::ChooseHarness("pi".into()));
    let before_close = models_read_id(&phone);
    phone.event(Event::Models(
        before_close,
        ModelList::NothingToChoose(ModelsWhy::Pending),
    ));
    let said = phone.wait(10 * SECOND);
    let ids = models_ids(&said);
    assert_eq!(ids.len(), 1);
    let out_at_close = ids[0];

    phone.event(Event::Front(None));
    phone.front(FAY, Place::Setup);
    phone.event(Event::OpenMove);
    phone.event(Event::ChooseHarness("pi".into()));
    let reopened = models_read_id(&phone);
    assert_ne!(reopened, out_at_close);
    phone.event(Event::Models(
        out_at_close,
        ModelList::Models {
            models: [model()].into(),
        },
    ));
    assert_eq!(sheet_models(&phone), None);
}

/// Only one of the two moves can run. When one to another computer has begun, whoever has begun it, the row and the sheet for the other
/// harness go, although the harnesses were offered a moment ago.
#[test]
fn a_fonso_on_its_way_to_another_computer_cannot_choose_another_harness() {
    let leaves = |phone: &mut Phone, is_leaving| {
        let fay = phone_setup::Fonso {
            is_leaving,
            ..fonso(FAY, &json!({}))
        };
        phone.list(vec![fay]);
    };
    let mut phone = at_the_question(&json!({}), &never());
    let question = question(&phone);
    assert!(phone.tab().can_move);
    leaves(&mut phone, true);
    assert_eq!(
        (phone.tab().can_move, phone.tab().move_sheet),
        (false, None)
    );
    phone.event(Event::Confirm(question.id));
    phone.taps_nothing();
    phone.event(Event::OpenMove);
    assert_eq!(phone.tab().move_sheet, None);
    leaves(&mut phone, false);
    assert!(phone.tab().can_move);
}
