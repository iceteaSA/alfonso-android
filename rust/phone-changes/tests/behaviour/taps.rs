//! The way of a tap: waiting for its computer, the line on the disk, sending, and what each kind does after a doubt.

use phone_changes::{
    Action, AgainQuestion, AgreeToPost, AnswerQuestion, Answers, ApplyPlan, Approve, Call, Clarify,
    ClearDnd, Command, CommandId, ComputerId, CreateRoom, Dismiss, Done, End, EndRoom, Event,
    Given, Invite, Keep, KeepForLater, Kind, Leave, Member, Model, Notes, OfAFeature, Order,
    Outcome, PublishPermission, Refused, Remove, Revoke, RunCommand, RunState, Runs, SavedReset,
    SetDnd, StartMove, Stop, StopMove, StorageTrouble, Tap, Unmute, UseSavedReset, When, Whom, Why,
    WhyNot,
};
use serde_json::json;

use crate::samples::raw;
use crate::support::{
    DAY, DID_NOT_RUN, LOOKED, LOST, MAC, MAYBE, MINUTE, Phone, SECOND, answer, ran, refused,
    refused_for, sends,
};

#[test]
fn a_phone_refused_stops_only_unsent_answers_and_decisions() {
    let mut phone = Phone::new();
    phone.event(Event::Paired(MAC));
    let work = Tap::Stop(stop());
    phone.tap(work);
    for (tap, _) in each().into_iter().filter(|(tap, _)| {
        matches!(
            tap.kind(),
            Kind::Answer
                | Kind::Clarify
                | Kind::Dismiss
                | Kind::Approve
                | Kind::OpenAgain
                | Kind::ParkClosed
        )
    }) {
        let id = phone.tap(tap);
        assert_eq!(phone.reply(), None);
        let said = phone.event(Event::RefusesPhone(MAC));
        assert!(said.iter().any(|action| matches!(action, Action::Reply(reply) if reply.id == id && reply.end == End::Refused(Why::NotPaired.into()))));
        assert!(sends(said).is_empty());
        phone.event(Event::SessionUp(MAC));
        assert!(phone.reply().is_none());
        phone.event(Event::SessionDown(MAC));
    }
}

#[test]
fn a_phone_refused_does_not_send_an_answer_in_doubt_again() {
    for (tap, _) in each()
        .into_iter()
        .filter(|(tap, _)| matches!(tap.kind(), Kind::Answer | Kind::Approve))
    {
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let (change, ..) = phone.sent();
        phone.event(Event::RefusesPhone(MAC));
        assert!(phone.reply().is_none());
        phone.event(Event::SessionDown(MAC));
        phone.ends(change, LOST);
        assert_eq!(phone.replied(), MAYBE);
        assert!(sends(phone.event(Event::SessionUp(MAC))).is_empty());
        phone.tap(tap);
        phone.sent();
    }
}

/// One tap of each kind, with a good answer to it.
pub fn each() -> Vec<(Tap, &'static str)> {
    let question = || "ask-1".to_owned();
    let room = || "rm_1".to_owned();
    let member = || Member::Id("agent_1".into());
    let receipt = r#"{"roomId":"rm_1","eventId":"ev","state":"committed"}"#;
    let answered = r#"{"ok":true,"alreadyAnswered":false}"#;
    let taps = vec![
        (
            Tap::Answer(AnswerQuestion {
                question: question(),
                revision: 1,
                answer: Answers::One("Yes".into()),
                photos: Vec::new(),
                notes: None,
            }),
            answered,
        ),
        (
            Tap::Clarify(Clarify {
                question: question(),
                text: "Which one?".into(),
                photos: Vec::new(),
            }),
            r#"{"requestID":"ask-1","thread":[]}"#,
        ),
        (
            Tap::KeepForLater(KeepForLater {
                question: question(),
                keep: Keep::Yes(None),
            }),
            r#"{"id":"ask-1","kept_for_later":{"at_ms":1}}"#,
        ),
        (
            Tap::Dismiss(Dismiss {
                question: question(),
                revision: 1,
                words: None,
            }),
            r#"{"ok":true}"#,
        ),
        (
            approve(),
            r#"{"ok":true,"elicitation":{"state":"answered"}}"#,
        ),
        (Tap::Stop(stop()), r#"{"runId":"run_1","state":"stopped"}"#),
        (
            Tap::SetDnd(SetDnd {
                whom: Whom::All,
                until: Some(5),
            }),
            r#"{"ok":true,"replaced_until_ms":null}"#,
        ),
        (
            Tap::ClearDnd(ClearDnd { whom: Whom::All }),
            r#"{"ok":true,"cleared":false}"#,
        ),
        (
            Tap::CreateRoom(CreateRoom {
                title: "Fleet".into(),
                members: Vec::new(),
                open: false,
            }),
            receipt,
        ),
        (
            Tap::Invite(Invite {
                room: room(),
                member: member(),
            }),
            receipt,
        ),
        (
            Tap::Remove(Remove {
                room: room(),
                member: member(),
            }),
            receipt,
        ),
        (Tap::Leave(Leave { room: room() }), receipt),
        (Tap::EndRoom(EndRoom { room: room() }), receipt),
        (
            Tap::AgreeToPost(AgreeToPost {
                room: room(),
                post: 7,
            }),
            receipt,
        ),
        (Tap::RunCommand(command()), r#"{"outcome":"applied"}"#),
        (Tap::Unmute(Unmute { mute: 3 }), r#"{"muteId":3}"#),
        (revoke(), r#"{"outcome":"revoked"}"#),
        (use_saved_reset(), r#"{"outcome":"reset"}"#),
        (
            Tap::ApplyPlan(ApplyPlan {
                fonso: "agent_1".into(),
                generation: 7,
                when: When::Now,
            }),
            r#"{"agent_id":"agent_1","outcome":"accepted"}"#,
        ),
        (
            Tap::StartMove(StartMove {
                fonso: "agent_1".into(),
                harness: "pi".into(),
                model: Model {
                    provider: "anthropic".into(),
                    model: "claude".into(),
                    variant: None,
                },
                notice_shown: true,
                before: None,
            }),
            r#"{"switchId":"s1"}"#,
        ),
        (
            Tap::StopMove(StopMove {
                fonso: "agent_1".into(),
                switch: "s1".into(),
            }),
            STOPPING,
        ),
        (of_a_feature("feature.tap", None), r#"["whatever it says"]"#),
        (publish_permission(), r#"{"result":{"records":[]}}"#),
        (
            Tap::OpenAgain(AgainQuestion {
                question: question(),
                revision: 1,
                note: None,
            }),
            r#"{"id":"ask-1","revision":2,"previous":{"outcome":"answered"}}"#,
        ),
        (
            Tap::ParkClosed(AgainQuestion {
                question: question(),
                revision: 1,
                note: None,
            }),
            r#"{"id":"ask-1","kept_for_later":{"at_ms":1}}"#,
        ),
    ];
    let kinds: Vec<Kind> = taps.iter().map(|(tap, _)| tap.kind()).collect();
    assert_eq!(kinds, Kind::ALL, "one of each");
    taps
}

/// A move to another harness that goes back, one that goes on, and a plan that waits.
const STOPPING: &str = r#"{"switch":{"switchId":"s1","agentId":"agent_1","state":"running","cancellable":false,
    "stopped":{"code":"cancelled"},"to":{"harness":"x","model":{"provider":"p","model":"m"}}}}"#;
const MOVING: &str = r#"{"switch":{"switchId":"s1","agentId":"agent_1","state":"running","cancellable":true,
    "to":{"harness":"x","model":{"provider":"p","model":"m"}}}}"#;
const WAITS: &str =
    r#"{"agent_id":"agent_1","pending":true,"generation":7,"apply_mode":"free_points"}"#;

fn stop() -> Stop {
    Stop {
        harness: "broca".into(),
        session: "ses_1".into(),
        run: "run_1".into(),
    }
}

fn approve() -> Tap {
    Tap::Approve(Approve {
        params: raw(&json!({"elicitationId": "el_1", "choiceId": "allow_once"})),
    })
}

fn revoke() -> Tap {
    Tap::Revoke(Revoke {
        params: raw(&json!({"module": "claustrum", "id": "g1"})),
    })
}

const PUBLISH_PARAMS: &str =
    r#"{ "containers_b64url": ["YQ-_"], "subject_names": {"tool": "S\u00f8me tool"} }"#;

fn publish_permission() -> Tap {
    Tap::PublishPermission(PublishPermission {
        params: serde_json::value::RawValue::from_string(PUBLISH_PARAMS.to_owned())
            .expect("publish parameters")
            .into(),
    })
}

fn of_a_feature(operation: &'static str, check: Option<i64>) -> Tap {
    Tap::OfAFeature(OfAFeature {
        call: Call {
            service: "prefrontal",
            operation,
            params: r#"{"b":1,  "a":2}"#.into(),
        },
        order: Order::feature("small", "one"),
        check,
        once: false,
    })
}

fn use_saved_reset() -> Tap {
    let reset = SavedReset {
        provider: "codex".into(),
        account: "an account".into(),
        person: None,
        kind: None,
    };
    Tap::UseSavedReset(UseSavedReset::new(reset, None))
}

fn command() -> RunCommand {
    RunCommand {
        module: "magic-context".into(),
        command: "flush".into(),
        subject: raw(&json!({"kind": "session", "session": {"session": "ses_1"}})),
        args: raw(&json!({})),
        preview: "v1".into(),
    }
}

fn is_done(end: &End) -> bool {
    matches!(end, End::Done(_))
}

#[test]
fn each_kind_can_be_done() {
    for (tap, good) in each() {
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let (change, ..) = phone.sent();
        phone.ends(change, ran(good));
        assert!(is_done(&phone.replied()), "{tap:?}");
        assert_eq!(phone.changes.wake_at(), None);
    }
}

#[test]
fn each_kind_can_be_refused() {
    for (tap, _) in each() {
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let (change, ..) = phone.sent();
        phone.ends(change, refused("some_code"));
        let end = End::Refused(Refused::with_code("some_code"));
        assert_eq!(phone.replied(), end, "{tap:?}");
        assert_eq!(phone.changes.wake_at(), None);
    }
}

#[test]
fn each_kind_that_surely_didnt_run_goes_again_and_is_not_sent_in_the_end() {
    for (tap, good) in each() {
        // A permission publish gets one attempt. Connections or Fonso setup interprets its outcome.
        if tap.kind() == Kind::PublishPermission {
            continue;
        }
        // It works in the end.
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let (change, first, _) = phone.sent();
        phone.ends(change, DID_NOT_RUN);
        phone.wait(SECOND);
        let (change, second, _) = phone.sent();
        assert_eq!(first, second, "the same call");
        phone.ends(change, ran(good));
        assert!(is_done(&phone.replied()), "{tap:?}");

        // It doesn't.
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let (mut change, ..) = phone.sent();
        while phone.now <= 30 * SECOND {
            phone.ends(change, DID_NOT_RUN);
            if phone.reply().is_some() {
                break;
            }
            phone.wait(5 * SECOND);
            (change, ..) = phone.sent();
        }
        assert_eq!(phone.replied(), End::NotSent, "{tap:?}");
        assert_eq!(phone.changes.wake_at(), None);
    }
}

/// How each kind ends when no answer ever comes, neither to a send nor to a look, and how often it was sent.
#[test]
fn each_kind_can_end_without_anybody_knowing() {
    for (tap, _) in each() {
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let mut calls = Vec::new();
        loop {
            for (change, call, time) in sends(&phone.said.clone()) {
                calls.push(call);
                phone.now += time;
                phone.ends(change, LOST);
            }
            if let Some(end) = phone.reply() {
                assert_eq!(end, MAYBE, "{tap:?}");
                break;
            }
            let at = phone.changes.wake_at().expect("it waits for something");
            phone.wait(at - phone.now);
            if let Some(end) = phone.reply() {
                assert_eq!(end, MAYBE, "{tap:?}");
                break;
            }
        }
        let longest = match tap.kind() {
            // The computer may ask the person who is there.
            Kind::Revoke => 300 * SECOND,
            // The same, and its first send already takes the whole time.
            Kind::RunCommand => 330 * SECOND,
            _ => 40 * SECOND,
        };
        assert!(phone.now <= longest, "{tap:?}: {}", phone.now);
        assert!(calls.iter().all(|call| *call == calls[0]));
        let sends = match tap.kind() {
            Kind::Stop => 3,
            // The first took 20 seconds and the second the rest.
            Kind::CreateRoom | Kind::Invite | Kind::Remove | Kind::Leave | Kind::EndRoom => 2,
            Kind::Unmute | Kind::AgreeToPost => 2,
            // They look instead, or say so.
            _ => 1,
        };
        assert_eq!(calls.len(), sends, "{tap:?}");
        // Nothing is waited for. Only the id of this request is dropped a day after the tap.
        let is_repeated = tap.kind() == Kind::UseSavedReset;
        assert_eq!(phone.changes.wake_at(), is_repeated.then_some(DAY));
    }
}

#[test]
fn nothing_goes_out_before_its_line_is_stored() {
    for (tap, _) in each() {
        let mut phone = Phone::connected();
        phone.stores = false;
        let id = phone.tap(tap.clone());
        let kind = tap.kind();
        let computer = MAC;
        // A use of a saved reset has a second line, which goes to the storage together with this one. So it stands before it.
        let line = phone.said.pop();
        assert_eq!(line, Some(Action::StoreLine { id, kind, computer }));
        match &phone.said[..] {
            [] => assert_ne!(kind, Kind::UseSavedReset),
            [Action::StoreOwed(MAC, _)] => assert_eq!(kind, Kind::UseSavedReset),
            said => panic!("{said:?}"),
        }
        // Nothing else can bring it out.
        phone.event(Event::LineStored(CommandId(77)));
        assert!(sends(&phone.said).is_empty());
        phone.event(Event::SessionUp(MAC));
        assert_eq!(phone.said, []);
        phone.event(Event::LineStored(id));
        phone.sent();
    }
}

#[test]
fn a_full_storage_ends_it_before_anything_goes_out() {
    for (trouble, why) in [
        (StorageTrouble::Full, Why::StorageFull),
        (StorageTrouble::Other, Why::Storage),
    ] {
        let mut phone = Phone::connected();
        phone.stores = false;
        let id = phone.tap(Tap::Leave(Leave {
            room: "rm_1".into(),
        }));
        phone.event(Event::LineNotStored(id, trouble));
        assert_eq!(phone.replied(), End::Refused(why.into()));
        assert_eq!(phone.changes.wake_at(), None);
    }
}

#[test]
fn a_line_that_comes_too_late_gets_the_end_that_the_person_has_heard() {
    let mut phone = Phone::connected();
    phone.stores = false;
    let id = phone.tap(Tap::RunCommand(command()));
    phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
    phone.event(Event::LineStored(id));
    assert_eq!(phone.said, [Action::EndLine(id, End::NotSent)]);
}

#[test]
fn a_tap_waits_half_a_minute_for_its_computer_and_has_no_line_yet() {
    let mut phone = Phone::new();
    phone.tap(Tap::Leave(Leave {
        room: "rm_1".into(),
    }));
    assert_eq!(phone.said, []);
    assert_eq!(phone.wait(30 * SECOND - 1), []);
    phone.wait(1);
    assert_eq!(phone.replied(), End::NotSent);
}

#[test]
fn it_waits_two_minutes_for_a_computer_that_is_being_updated() {
    let mut phone = Phone::connected();
    phone.tap(Tap::Leave(Leave {
        room: "rm_1".into(),
    }));
    // The computer says it with its refusal.
    let (change, ..) = phone.sent();
    phone.ends(change, Outcome::DidNotRun(WhyNot::Updating));
    phone.event(Event::SessionDown(MAC));
    assert_eq!(phone.wait(2 * MINUTE - 1), []);
    phone.wait(1);
    assert_eq!(phone.replied(), End::NotSent);

    // Or it was known before.
    let mut phone = Phone::new();
    phone.event(Event::Updating(MAC, true));
    phone.tap(Tap::Leave(Leave {
        room: "rm_1".into(),
    }));
    assert_eq!(phone.wait(100 * SECOND), []);
    phone.event(Event::SessionUp(MAC));
    let (change, ..) = phone.sent();
    phone.ends(
        change,
        ran(r#"{"roomId":"rm_1","eventId":"e","state":"committed"}"#),
    );
    assert!(is_done(&phone.replied()));
}

/// A restore takes hours. So the first refusal that says it is the end, and nothing goes again.
#[test]
fn a_tap_ends_at_once_when_its_computer_is_being_brought_back() {
    let restoring = Outcome::DidNotRun(WhyNot::Restoring);
    let leave = || {
        Tap::Leave(Leave {
            room: "rm_1".into(),
        })
    };
    let mut phone = Phone::connected();
    phone.tap(leave());
    let (change, ..) = phone.sent();
    phone.ends(change, restoring.clone());
    assert_eq!(phone.replied(), End::Restoring);
    assert_eq!(phone.wait(10 * MINUTE), []);

    // Also when another reason came first.
    let mut phone = Phone::connected();
    phone.tap(leave());
    let (change, ..) = phone.sent();
    phone.ends(change, DID_NOT_RUN);
    let again = sends(&phone.wait(2 * SECOND));
    phone.ends(again[0].0, restoring.clone());
    assert_eq!(phone.replied(), End::Restoring);

    // The first send may have arrived. Then nobody may say that nothing was sent.
    let mut phone = Phone::connected();
    phone.tap(leave());
    let (change, ..) = phone.sent();
    phone.ends(change, Outcome::Unknown);
    let mut end = None;
    for _ in 0..100 {
        for (change, ..) in sends(&phone.wait(SECOND)) {
            phone.ends(change, restoring.clone());
        }
        end = end.or_else(|| phone.reply());
    }
    let is_maybe = matches!(end, Some(End::MaybeArrived { .. }));
    assert!(is_maybe, "{end:?}");
}

/// It has run, and its answer is too long for the phone. Then a look says how it is, where there's one, and nothing goes again.
#[test]
fn what_has_run_without_its_answer_is_looked_at_and_never_sent_again() {
    let open = r#"{"requestID":"ask-1","question":"Now?","askedAt":1}"#;
    let quiet = r#"{"agents":[{"agentId":"a","activity":"idle"}]}"#;
    let loud =
        r#"{"agents":[{"agentId":"a","activity":"idle","dnd_layers":[{"layer":"user_fleet"}]}]}"#;
    for (tap, _) in each() {
        // It has ended with an error, so the thing is as it was.
        let refused = match tap.kind() {
            Kind::Answer | Kind::Dismiss | Kind::KeepForLater | Kind::Clarify => Some(open),
            Kind::SetDnd => Some(quiet),
            Kind::ClearDnd => Some(loud),
            Kind::ApplyPlan => Some(WAITS),
            Kind::StartMove => Some(r#"{"switch":null}"#),
            Kind::StopMove => Some(MOVING),
            _ => None,
        };
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let (change, ..) = phone.sent();
        phone.ends(change, Outcome::LeftOut);
        if let Some(refused) = refused {
            let (look, ..) = phone.looks();
            phone.event(Event::Looked(look, Some(answer(refused))));
            assert_eq!(phone.replied(), LOOKED, "{tap:?}");
        } else {
            assert_eq!(phone.replied(), MAYBE, "{tap:?}");
        }
        assert_eq!(phone.wait(MINUTE), [], "{tap:?}");
    }

    // It was done, and the look finds that.
    let mut phone = Phone::connected();
    phone.tap(Tap::ClearDnd(ClearDnd { whom: Whom::All }));
    let (change, ..) = phone.sent();
    phone.ends(change, Outcome::LeftOut);
    let (look, ..) = phone.looks();
    phone.event(Event::Looked(look, Some(answer(quiet))));
    assert_eq!(phone.replied(), End::Done(Done::Plain));
}

#[test]
fn a_doubt_stays_whatever_happens_later() {
    let mut phone = Phone::connected();
    phone.tap(Tap::Leave(Leave {
        room: "rm_1".into(),
    }));
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    phone.wait(SECOND);
    let (change, ..) = phone.sent();
    phone.ends(change, DID_NOT_RUN);
    phone.event(Event::SessionDown(MAC));
    phone.wait(MINUTE);
    assert_eq!(phone.replied(), MAYBE);
}

/// The computer looks for an invited Fonso before it looks whether it has the invitation already.
#[test]
fn a_refusal_after_a_doubt_is_no_proof_unless_it_is_about_the_thing_itself() {
    let invite = || {
        Tap::Invite(Invite {
            room: "rm_1".into(),
            member: Member::Name("Scout".into()),
        })
    };
    let rejected = r#"{"roomId":"rm_1","eventId":"e","state":"rejected","reason":"terminal"}"#;
    let maybe = |code: &str| End::MaybeArrived {
        looked: false,
        word: Some(code.into()),
    };
    for (outcome, end) in [
        (refused("name_unknown"), maybe("name_unknown")),
        (
            refused("invalid_request"),
            End::Refused(Refused::with_code("invalid_request")),
        ),
        (ran(rejected), End::Refused(Refused::with_code("terminal"))),
    ] {
        let mut phone = Phone::connected();
        phone.tap(invite());
        let (change, ..) = phone.sent();
        phone.ends(change, LOST);
        phone.wait(SECOND);
        let (change, ..) = phone.sent();
        phone.ends(change, outcome);
        assert_eq!(phone.replied(), end);
    }
}

#[test]
fn a_refusal_that_names_a_wait_is_tried_again_while_the_time_lasts() {
    let mut phone = Phone::connected();
    phone.tap(Tap::Leave(Leave {
        room: "rm_1".into(),
    }));
    let (change, first, _) = phone.sent();
    phone.ends(change, refused_for("invalid_state", 2 * SECOND));
    assert_eq!(phone.wait(2 * SECOND - 1), []);
    phone.wait(1);
    let (change, second, _) = phone.sent();
    assert_eq!(first, second, "under the same id");
    phone.ends(change, refused_for("invalid_state", 60 * SECOND));
    let end = End::Refused(Refused::with_code("invalid_state"));
    assert_eq!(phone.replied(), end, "nobody waits a minute");

    // A command isn't repeated, whatever its refusal names.
    let mut phone = Phone::connected();
    phone.tap(Tap::RunCommand(command()));
    let (change, ..) = phone.sent();
    phone.ends(change, refused_for("busy", SECOND));
    assert_eq!(phone.replied(), End::Refused(Refused::with_code("busy")));
}

/// A computer without its hub can't make a room, and it says for how long. The person hears of it at once and taps again when they want:
/// the wait can begin anew for as long as the hub isn't there.
#[test]
fn a_room_that_cannot_be_made_yet_is_refused_although_a_wait_is_named() {
    let create = |open| {
        Tap::CreateRoom(CreateRoom {
            title: "Fleet".into(),
            members: Vec::new(),
            open,
        })
    };
    let mut phone = Phone::connected();
    phone.tap(create(true));
    let (change, call, _) = phone.sent();
    assert!(call.params.contains(r#""join_policy":"open""#), "{call:?}");
    phone.ends(change, refused_for("invalid_state", SECOND));
    let end = End::Refused(Refused::with_code("invalid_state"));
    assert_eq!(phone.replied(), end);
    assert_eq!(phone.changes.wake_at(), None);

    // A computer that is only busy is asked again.
    let mut phone = Phone::connected();
    phone.tap(create(false));
    let (change, call, _) = phone.sent();
    let invites_only = r#""join_policy":"invite_only""#;
    assert!(call.params.contains(invites_only), "{call:?}");
    phone.ends(change, refused_for("store_busy", SECOND));
    phone.wait(SECOND);
    let (change, ..) = phone.sent();

    // The first one may have made the room, and this refusal says nothing about that.
    phone.ends(change, LOST);
    phone.wait(5 * SECOND);
    let (change, ..) = phone.sent();
    phone.ends(change, refused_for("invalid_state", SECOND));
    let in_doubt = End::MaybeArrived {
        looked: false,
        word: Some("invalid_state".into()),
    };
    assert_eq!(phone.replied(), in_doubt);
}

/// The notes go through a move with their answer, byte for byte, and never without it.
#[test]
fn an_answer_with_notes_waits_for_the_end_of_a_move() {
    let answer = |notes: Option<&str>| {
        Tap::Answer(AnswerQuestion {
            question: "ask-1".into(),
            revision: 1,
            answer: Answers::One("Yes".into()),
            photos: Vec::new(),
            notes: notes.map(|notes| Notes(notes.to_owned())),
        })
    };
    let mut phone = Phone::connected();
    phone.tap(answer(Some(r#"{"notes":[{"clientNoteId":"c1"}]}"#)));
    let (change, first, _) = phone.sent();
    let notes = r#""reviewRound":{"notes":[{"clientNoteId":"c1"}]}"#;
    assert!(first.params.contains(notes));
    assert!(!format!("{first:?}").contains("c1"));
    phone.ends(change, refused("agent_move_frozen"));
    assert_eq!(phone.wait(3 * SECOND - 1), []);
    phone.wait(1);
    let (_, second, _) = phone.sent();
    assert_eq!(first, second);
    // It's on another computer now. The old one can miss the review first, or the question.
    for code in ["review_not_found", "agent_move_released"] {
        let mut phone = Phone::connected();
        phone.event(Event::SessionUp(ComputerId(2)));
        let id = phone.tap(answer(Some(r#"{"notes":[{"clientNoteId":"c1"}]}"#)));
        let (change, ..) = phone.sent();
        phone.ends(change, refused(code));
        assert_eq!(phone.said, [Action::WhereIs(id)]);
        let runs = Runs::On {
            computer: ComputerId(2),
            moves: Some(2),
        };
        phone.event(Event::Runs(id, runs));
        let (_, third, _) = phone.sent();
        assert_eq!(first, third, "{code}");
    }
}

/// The computer can ask who is there before it answers. How long the revoke has waited for its turn takes nothing from that.
#[test]
fn a_revoke_has_five_minutes_for_its_answer_and_half_a_minute_to_go_out() {
    let mut phone = Phone::new();
    phone.tap(revoke());
    phone.wait(29 * SECOND);
    phone.event(Event::SessionUp(MAC));
    let (change, call, time) = phone.sent();
    assert_eq!(
        (call.service, call.operation),
        ("cingulate", "permissions.revoke")
    );
    assert_eq!(call.params, r#"{"module":"claustrum","id":"g1"}"#);
    assert_eq!(time, 5 * MINUTE);
    assert_eq!(phone.wait(5 * MINUTE), []);
    phone.ends(change, ran(r#"{"outcome":"revoked"}"#));
    assert!(is_done(&phone.replied()));

    let mut phone = Phone::new();
    phone.tap(revoke());
    phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
}

/// After a doubt its page reads the list. Neither a second call nor a look goes out from here, and a refusal that names a wait is
/// an end, too.
#[test]
fn a_revoke_goes_once_whatever_becomes_of_it() {
    for (outcome, end) in [
        (LOST, MAYBE),
        (
            refused_for("busy", SECOND),
            End::Refused(Refused::with_code("busy")),
        ),
        // What the computer has said is read by the page.
        (ran(r#"{"outcome":"refused"}"#), End::Done(Done::Plain)),
        (ran(r#"{"outcome":"a new word"}"#), End::Done(Done::Plain)),
    ] {
        let mut phone = Phone::connected();
        phone.tap(revoke());
        let (change, ..) = phone.sent();
        phone.ends(change, outcome);
        assert_eq!(phone.replied(), end);
        assert_eq!(phone.wait(10 * MINUTE), []);
    }
}

#[test]
fn a_permission_publish_goes_once_whatever_becomes_of_it() {
    for (outcome, end) in [
        (LOST, MAYBE),
        (DID_NOT_RUN, End::NotSent),
        (
            refused_for("busy", SECOND),
            End::Refused(Refused::with_code("busy")),
        ),
        (ran(r#"{"result":{"records":[]}}"#), End::Done(Done::Plain)),
    ] {
        let mut phone = Phone::connected();
        let tap = publish_permission();
        assert_eq!(
            format!("{tap:?}"),
            "PublishPermission(PublishPermission(..))"
        );
        let id = phone.tap(tap);
        let (change, call, time) = phone.sent();
        assert_eq!(
            (call.service, call.operation),
            ("cingulate", "fleet.record_publish")
        );
        assert_eq!(call.params, PUBLISH_PARAMS);
        assert_eq!(time, 20 * SECOND);
        assert_eq!(crate::support::orders(&phone.said), [Order::PERMISSIONS]);
        assert_eq!(
            phone.ends(change, outcome),
            [Action::Reply(phone_changes::Reply { id, end })]
        );
        assert_eq!(phone.event(Event::SessionDown(MAC)), []);
        assert_eq!(phone.event(Event::SessionUp(MAC)), []);
        assert_eq!(phone.wait(10 * MINUTE), []);
    }
}

/// A pending revoke can wait minutes for identity confirmation. Other permission changes wait
/// here so that time in the connection library's queue cannot shorten their response window.
#[test]
fn a_revoke_holds_up_the_next_one_but_not_a_room_change() {
    let mut phone = Phone::connected();
    phone.tap(revoke());
    let (first, ..) = phone.sent();
    phone.tap(Tap::Leave(Leave {
        room: "rm_1".into(),
    }));
    let (leave, call, _) = phone.sent();
    assert_eq!(call.operation, "rooms.leave");
    phone.ends(
        leave,
        ran(r#"{"roomId":"rm_1","eventId":"ev","state":"committed"}"#),
    );
    assert!(is_done(&phone.replied()));

    phone.tap(revoke());
    assert_eq!(sends(&phone.said), []);
    phone.wait(29 * SECOND);
    phone.ends(first, ran(r#"{"outcome":"revoked"}"#));
    let said = sends(&phone.said);
    assert!(is_done(&phone.replied()));
    let [(_, call, time)] = &said[..] else {
        panic!("{said:?}");
    };
    assert_eq!((call.operation, *time), ("permissions.revoke", 5 * MINUTE));

    // Half a minute is as long as anybody waits for it to go.
    phone.tap(revoke());
    phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
    assert_eq!(sends(&phone.said), []);
}

/// Nobody here knows what it does. So its call goes byte for byte, what the computer says is an end, and after a doubt nothing goes a
/// second time.
#[test]
fn a_change_of_a_feature_goes_once_and_as_it_is() {
    for (outcome, end) in [
        (LOST, MAYBE),
        (Outcome::LeftOut, MAYBE),
        (
            refused_for("busy", SECOND),
            End::Refused(Refused::with_code("busy")),
        ),
        (
            ran(r#"{"ok":false,"code":"changed"}"#),
            End::Done(Done::Plain),
        ),
    ] {
        let mut phone = Phone::connected();
        phone.tap(of_a_feature("feature.tap", None));
        let (change, call, time) = phone.sent();
        assert_eq!(call.params, r#"{"b":1,  "a":2}"#);
        assert_eq!(time, 20 * SECOND);
        phone.ends(change, outcome);
        assert_eq!(phone.replied(), end);
        assert_eq!(phone.wait(10 * MINUTE), []);
    }
}

#[test]
fn a_cancelled_dispatch_ends_immediately_and_releases_the_next_tap() {
    let mut phone = Phone::connected();
    phone.tap(of_a_feature("old", None));
    let (first, ..) = phone.sent();
    phone.tap(of_a_feature("new", None));
    assert!(sends(&phone.said).is_empty());
    phone.ends(first, Outcome::DidNotRun(WhyNot::NotDispatched));
    assert_eq!(phone.replied(), End::NotSent);
    let (second, call, _) = phone.sent();
    assert_eq!(call.operation, "new");
    phone.ends(second, ran("{}"));
    assert_eq!(phone.replied(), End::Done(Done::Plain));
    assert!(phone.wait(10 * MINUTE).is_empty());
}

/// The feature says how long the computer waits for its owner, but nobody waits for more than five minutes.
#[test]
fn the_check_of_a_feature_gets_its_own_time_and_holds_up_only_its_lane() {
    let mut phone = Phone::connected();
    phone.tap(of_a_feature("feature.checked", Some(2 * MINUTE)));
    let (first, _, time) = phone.sent();
    assert_eq!(time, 2 * MINUTE);
    // The next one of its lane waits here until it has ended.
    phone.tap(of_a_feature("feature.checked", Some(9 * MINUTE)));
    assert_eq!(sends(&phone.said), []);
    // One without a lane waits for nobody, and neither does a second one.
    for _ in 0..2 {
        let Tap::OfAFeature(mut free) = of_a_feature("feature.tap", None) else {
            unreachable!("it's one of a feature");
        };
        free.order = Order::Now;
        phone.tap(Tap::OfAFeature(free));
        assert_eq!(phone.sent().1.operation, "feature.tap");
    }
    phone.wait(20 * SECOND);
    phone.ends(first, ran("{}"));
    let said = sends(&phone.said);
    let [(_, call, time)] = &said[..] else {
        panic!("{said:?}");
    };
    assert_eq!((call.operation, *time), ("feature.checked", 5 * MINUTE));
}

/// "Install" may take minutes for its answer, and mustn't begin later than the person thinks.
#[test]
fn the_last_moment_of_a_features_change_is_that_of_its_beginning() {
    let given = |phone: &mut Phone| {
        let until = Some(phone.now + 10 * SECOND);
        let command = Command {
            id: CommandId(7),
            computer: MAC,
            given: Given::First,
            tap: of_a_feature("feature.checked", Some(3 * MINUTE)),
            until,
        };
        phone.event(Event::Tap(command));
    };
    let mut phone = Phone::connected();
    given(&mut phone);
    assert_eq!(phone.sent().2, 3 * MINUTE);

    let mut phone = Phone::new();
    given(&mut phone);
    phone.wait(10 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
}

#[test]
fn a_service_without_its_runner_has_done_nothing() {
    let mut phone = Phone::connected();
    phone.tap(Tap::RunCommand(command()));
    let (change, ..) = phone.sent();
    phone.ends(change, refused("provider_unavailable"));
    assert_eq!(phone.reply(), None);
    phone.wait(SECOND);
    let (change, ..) = phone.sent();
    phone.ends(change, ran(r#"{"outcome":"started"}"#));
    let End::Done(Done::Ran { how, .. }) = phone.replied() else {
        panic!("it has run");
    };
    assert_eq!(how, RunState::Started);
}

#[test]
fn the_words_of_a_command_that_has_run_or_not() {
    let after = |outcome: &str| {
        let mut phone = Phone::connected();
        phone.tap(Tap::RunCommand(command()));
        let (change, ..) = phone.sent();
        phone.ends(change, ran(&json!({ "outcome": outcome }).to_string()));
        phone.replied()
    };
    for outcome in ["applied", "scheduled", "started", "stop_incomplete"] {
        assert!(is_done(&after(outcome)), "{outcome}");
    }
    for outcome in [
        "preview_stale",
        "not_applied",
        "not_ready",
        "approval_declined",
        "approval_expired",
        "approval_unavailable",
        "approval_busy",
        "device_proof_required",
        "request_conflict",
    ] {
        assert_eq!(after(outcome), End::Refused(Refused::with_code(outcome)));
    }
    let end = End::MaybeArrived {
        looked: false,
        word: Some("of_the_future".into()),
    };
    assert_eq!(after("of_the_future"), end);
}

#[test]
fn an_answer_of_a_command_that_says_nothing_is_not_asked_for_again() {
    // The service has kept it, and would give the same one.
    for outcome in [ran("nonsense"), ran("[]")] {
        let mut phone = Phone::connected();
        phone.tap(Tap::RunCommand(command()));
        let (change, ..) = phone.sent();
        phone.ends(change, outcome);
        assert_eq!(phone.replied(), MAYBE);
        assert_eq!(phone.wait(MINUTE), []);
    }
}

#[test]
fn a_look_waits_for_no_change_and_comes_again_while_the_time_lasts() {
    let mut phone = Phone::connected();
    phone.tap(Tap::ClearDnd(ClearDnd { whom: Whom::All }));
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    let (look, call, time) = phone.looks();
    assert_eq!((call.operation, time), ("fleet.status", 10 * SECOND));
    // It fails, and then it hangs.
    phone.event(Event::Looked(look, None));
    phone.wait(SECOND);
    let (look, ..) = phone.looks();
    phone.wait(10 * SECOND);
    assert_eq!(phone.said, [Action::ForgetLook(look)]);
    phone.wait(2 * SECOND);
    // The session breaks, and the next one brings another look.
    phone.looks();
    phone.event(Event::SessionDown(MAC));
    phone.event(Event::SessionUp(MAC));
    let (look, ..) = phone.looks();
    let clear = r#"{"agents":[{"agentId":"a","activity":"idle"}]}"#;
    phone.event(Event::Looked(look, Some(answer(clear))));
    assert_eq!(phone.replied(), End::Done(Done::Plain));
}

#[test]
fn what_does_no_harm_twice_goes_once_more_when_a_look_shows_that_it_is_not_done() {
    let open = r#"{"requestID":"ask-1","question":"Now?","askedAt":1}"#;
    let quiet = r#"{"agents":[{"agentId":"a","activity":"idle"}]}"#;
    let loud =
        r#"{"agents":[{"agentId":"a","activity":"idle","dnd_layers":[{"layer":"user_fleet"}]}]}"#;
    for (tap, _) in each() {
        let not_done = match tap.kind() {
            Kind::Answer | Kind::Dismiss | Kind::KeepForLater | Kind::Clarify => open,
            Kind::SetDnd => quiet,
            Kind::ClearDnd => loud,
            Kind::ApplyPlan => WAITS,
            Kind::StartMove => r#"{"switch":null}"#,
            Kind::StopMove => MOVING,
            _ => continue,
        };
        let mut phone = Phone::connected();
        phone.tap(tap.clone());
        let (change, first, _) = phone.sent();
        phone.ends(change, LOST);
        let (look, ..) = phone.looks();
        phone.event(Event::Looked(look, Some(answer(not_done))));
        if matches!(
            tap.kind(),
            Kind::Clarify | Kind::ApplyPlan | Kind::StartMove
        ) {
            // The same words would stand there twice, and a plan and a move cost something.
            assert_eq!(phone.replied(), LOOKED);
            continue;
        }
        let (change, second, _) = phone.sent();
        assert_eq!(first, second);
        phone.ends(change, LOST);
        let (look, ..) = phone.looks();
        phone.event(Event::Looked(look, Some(answer(not_done))));
        assert_eq!(phone.replied(), LOOKED, "{tap:?}: not a third time");
    }
}

#[test]
fn an_app_that_was_stopped_hears_the_answer_before_it_gives_up() {
    let mut phone = Phone::connected();
    phone.tap(Tap::RunCommand(command()));
    let (change, ..) = phone.sent();
    phone.now += 10 * MINUTE;
    // Something else is handled first.
    phone.event(Event::Updating(MAC, false));
    assert_eq!(phone.said, []);
    assert!(phone.changes.wake_at().is_some_and(|at| at <= phone.now));
    phone.ends(change, ran(r#"{"outcome":"applied"}"#));
    assert!(is_done(&phone.replied()));
}

#[test]
fn a_change_whose_end_is_never_reported_ends_all_the_same() {
    let mut phone = Phone::connected();
    phone.tap(approve());
    let (change, ..) = phone.sent();
    assert_eq!(phone.wait(50 * SECOND - 1), []);
    phone.wait(1);
    assert_eq!(phone.replied(), MAYBE);
    // It comes after all, and changes nothing any more.
    phone.ends(change, ran(r#"{"ok":true}"#));
    assert_eq!(phone.said, []);
}

#[test]
fn an_unpaired_computer_ends_everything() {
    let mut phone = Phone::connected();
    phone.tap(Tap::RunCommand(command()));
    phone.sent();
    phone.stores = false;
    phone.tap(Tap::RunCommand(command()));
    phone.event(Event::Unpaired(MAC));
    let ends: Vec<_> = (phone.said.iter())
        .filter_map(|action| match action {
            Action::Reply(reply) => Some(reply.end.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(ends, [MAYBE, End::NotSent], "the first one was out");
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn no_words_of_the_person_get_into_a_log() {
    let secret = "Lighthouse";
    let tap = |answer| {
        Tap::Answer(AnswerQuestion {
            question: "ask-1".into(),
            revision: 1,
            answer,
            photos: Vec::new(),
            notes: None,
        })
    };
    let mut phone = Phone::connected();
    let form = Answers::Form {
        round: 1,
        answers: vec![(
            "name".into(),
            phone_changes::FormAnswer::Text(secret.into()),
        )],
    };
    for tap in [tap(Answers::One(secret.into())), tap(form)] {
        assert!(!format!("{tap:?}").contains(secret));
        phone.tap(tap);
        assert!(!format!("{:?}", phone.said).contains(secret));
        assert!(!format!("{:?}", phone.changes).contains(secret));
    }
    let request = json!({"requestID": "ask-1", "question": secret, "askedAt": 1,
        "answeredAt": 2, "answer": secret});
    let body = json!({"ok": false, "code": "conflict", "request": request});
    let mut phone = Phone::connected();
    phone.tap(tap(Answers::One("No".into())));
    let (change, ..) = phone.sent();
    let outcome = ran(&body.to_string());
    assert!(!format!("{outcome:?}").contains(secret));
    phone.ends(change, outcome);
    assert!(!format!("{:?}", phone.said).contains(secret));
}

/// An approval behind a check of the person has ten seconds. Everything after that would be a surprise.
#[test]
fn nothing_is_sent_at_the_last_moment_of_a_command_or_after_it() {
    const LAST: i64 = 10 * SECOND;
    let tap = |phone: &mut Phone| {
        phone.event(Event::Tap(Command {
            id: CommandId(7),
            computer: MAC,
            given: Given::First,
            tap: approve(),
            until: Some(LAST),
        }));
    };
    // There's no session, and the first one comes in the very moment.
    let mut phone = Phone::new();
    tap(&mut phone);
    phone.now = LAST;
    phone.event(Event::SessionUp(MAC));
    assert_eq!(phone.replied(), End::NotSent);
    assert_eq!(sends(&phone.said), []);

    // It can wait for a free place in the library, which sends nothing after the time that it has got.
    let mut phone = Phone::connected();
    phone.now = 4 * SECOND;
    tap(&mut phone);
    let (change, _, time) = phone.sent();
    assert_eq!(phone.now + time, LAST);
    phone.now = LAST;
    phone.ends(change, DID_NOT_RUN);
    assert_eq!(phone.replied(), End::NotSent);
    assert_eq!(sends(&phone.said), []);

    // An update of the computer gives a tap two minutes, but not this one.
    let mut phone = Phone::connected();
    tap(&mut phone);
    let (change, ..) = phone.sent();
    phone.now = 5 * SECOND;
    phone.ends(change, Outcome::DidNotRun(WhyNot::Updating));
    let said = phone.wait(4 * SECOND);
    let last = sends(&said).last().cloned();
    let (change, ..) = last.expect("a session that broke has sent nothing, so it goes once more");
    assert_eq!(sends(&said).len(), 1);
    // One that began in time runs to its end.
    phone.ends(change, ran(r#"{"ok":true}"#));
    assert_eq!(phone.replied(), End::Done(Done::Plain));

    let mut phone = Phone::connected();
    tap(&mut phone);
    let (change, ..) = phone.sent();
    phone.now = LAST;
    phone.ends(change, DID_NOT_RUN);
    assert_eq!(phone.replied(), End::NotSent);
    assert_eq!(phone.changes.wake_at(), None);
}

/// "Done" and "refused" are all that's read here of the answer to an approval, in both forms of a refusal.
#[test]
fn an_answer_to_an_approval_goes_once_and_its_refusal_keeps_the_code() {
    for outcome in [
        ran(r#"{"result":{"ok":false,"code":"conflict"}}"#),
        ran(r#"{"code":"conflict","message":"no"}"#),
        refused("conflict"),
        // Even one that names a wait: only the person sends an approval again.
        refused_for("conflict", SECOND),
    ] {
        let mut phone = Phone::connected();
        phone.tap(approve());
        let (change, call, _) = phone.sent();
        assert_eq!(
            (call.service, call.operation),
            ("cingulate", "consent.answer")
        );
        phone.ends(change, outcome);
        assert_eq!(
            phone.replied(),
            End::Refused(Refused::with_code("conflict"))
        );
    }
    for outcome in [LOST, ran("nonsense"), ran("{}")] {
        let mut phone = Phone::connected();
        phone.tap(approve());
        let (change, ..) = phone.sent();
        phone.ends(change, outcome);
        assert_eq!(phone.replied(), MAYBE);
        assert_eq!(phone.changes.wake_at(), None, "nobody looks here");
    }
}
