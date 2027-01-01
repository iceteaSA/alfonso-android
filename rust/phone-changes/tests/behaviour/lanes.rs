//! Which changes wait for each other. The library keeps the order, and here it's only named.

use phone_changes::{Action, ComputerId, End, Event, Order, Owed, RunCommand, Stop, Tap, Ticket};
use serde_json::json;

use crate::samples::raw;
use crate::support::{DID_NOT_RUN, LOST, MAC, MAYBE, Phone, SECOND, orders, ran};
use crate::taps::each;

fn stop() -> Tap {
    Tap::Stop(Stop {
        harness: "broca".into(),
        session: "ses_1".into(),
        run: "run_1".into(),
    })
}

const STOPPED: &str = r#"{"runId":"run_1","state":"stopped"}"#;

#[test]
fn a_stop_goes_at_once_whatever_is_out_and_gets_its_three_tries() {
    let mut phone = Phone::connected();
    for (tap, _) in each() {
        phone.tap(tap);
    }
    phone.event(Event::Owe(MAC, Owed::NoticeRead { notice: 1 }));
    phone.tap(stop());
    let (change, call, time) = phone.sent();
    assert_eq!((call.operation, time), ("session.stop", 6 * SECOND));
    assert_eq!(orders(&phone.said), [Order::Now]);

    // Only the stop goes on. Nothing else has asked for anything meanwhile.
    phone.now += 6 * SECOND;
    phone.ends(change, LOST);
    assert_eq!(phone.wait(299), []);
    phone.wait(1);
    let (change, second, _) = phone.sent();
    assert_eq!(second, call, "under the same id");
    phone.now += 6 * SECOND;
    phone.ends(change, LOST);
    phone.wait(300);
    let (change, ..) = phone.sent();
    phone.now += 6 * SECOND;
    phone.ends(change, LOST);
    assert_eq!(phone.replied(), MAYBE, "the button comes back");
}

#[test]
fn a_stop_gets_its_three_tries_also_when_the_computer_comes_back_late() {
    let mut phone = Phone::new();
    phone.tap(stop());
    phone.wait(29 * SECOND);
    phone.event(Event::SessionUp(MAC));
    let (change, ..) = phone.sent();
    phone.now += 6 * SECOND;
    phone.ends(change, DID_NOT_RUN);
    phone.wait(300);
    let (change, ..) = phone.sent();
    phone.ends(change, ran(STOPPED));
    assert!(matches!(phone.replied(), End::Done(_)));

    // Without a computer its half minute counts like any other.
    let mut phone = Phone::new();
    phone.tap(stop());
    phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
}

/// The table of all lanes. Who changes one changes what a person waits for.
#[test]
fn every_tap_names_its_lane_and_publication_waits_for_revocation() {
    let mut phone = Phone::connected();
    let mut named = Vec::new();
    let mut revoke = None;
    for (tap, _) in each() {
        let publishing = matches!(tap, Tap::PublishPermission(_));
        phone.tap(tap);
        if publishing {
            // Both changes need their full response window. The second may not overtake the first.
            assert!(phone.said.is_empty());
            phone.ends(revoke.take().unwrap(), ran(r#"{"outcome":"revoked"}"#));
        }
        let (change, call, _) = phone.sent();
        if call.operation == "permissions.revoke" {
            revoke = Some(change);
        }
        let [order] = &orders(&phone.said)[..] else {
            panic!("one send has one order");
        };
        named.push((call.operation, order.clone()));
    }
    let room = Order::room("rm_1");
    let question = Order::question("ask-1");
    let saved_reset = Order::saved_reset(&phone_changes::SavedReset {
        provider: "codex".into(),
        account: "an account".into(),
        person: None,
        kind: None,
    });
    assert_eq!(
        named,
        [
            ("ask.persist_answer", Order::Now),
            ("ask.request_clarification", question.clone()),
            ("ask.keep_for_later", question.clone()),
            ("ask.resolve_user_ask_checked", Order::Now),
            ("consent.answer", Order::Now),
            ("session.stop", Order::Now),
            ("dnd.set", Order::DO_NOT_DISTURB),
            ("dnd.clear", Order::DO_NOT_DISTURB),
            ("rooms.create", Order::NEW_ROOMS),
            ("rooms.invite", room.clone()),
            ("rooms.remove", room.clone()),
            ("rooms.leave", room.clone()),
            ("rooms.adjourn", room.clone()),
            ("rooms.signal", room),
            ("commands.run", Order::chat("ses_1")),
            ("notice.unmute", Order::mute(3)),
            ("permissions.revoke", Order::PERMISSIONS),
            ("usage.use_saved_reset", saved_reset),
            ("runner_head.flush", Order::plan("agent_1")),
            ("agent.switch_harness", Order::harness("agent_1")),
            ("agent.switch_harness_cancel", Order::Now),
            ("feature.tap", Order::feature("small", "one")),
            ("fleet.record_publish", Order::PERMISSIONS),
            ("ask.reopen", question.clone()),
            ("ask.keep_for_later", question),
        ]
    );
}

#[test]
fn a_command_goes_in_turn_with_its_chat() {
    let order = |subject| {
        let mut phone = Phone::connected();
        phone.tap(Tap::RunCommand(RunCommand {
            module: "magic-context".into(),
            command: "flush".into(),
            subject: raw(&subject),
            args: raw(&json!({})),
            preview: "1".into(),
        }));
        orders(&phone.said).remove(0)
    };
    let session = json!({"runner": "thalamus-harness", "harness": "opencode2", "session": "ses_9"});
    let chat = json!({"kind": "session", "session": session});
    assert_eq!(order(chat), Order::chat("ses_9"));
    // Something that this version doesn't know has a lane of its own.
    let one = order(json!({"kind": "folder", "id": 1}));
    assert_ne!(one, order(json!({"kind": "folder", "id": 2})));
    assert_eq!(one, order(json!({"kind": "folder", "id": 1})));
}

/// The library has let a tap wait until its time was over, so it was never sent. The person may try again.
#[test]
fn a_tap_whose_turn_never_came_is_not_sent() {
    let mut phone = Phone::connected();
    let (leave, _) = each().swap_remove(11);
    phone.tap(leave);
    let (change, call, time) = phone.sent();
    assert_eq!((call.operation, time), ("rooms.leave", 20 * SECOND));
    phone.wait(time);
    phone.ends(change, DID_NOT_RUN);
    phone.wait(SECOND);
    // It waits once more for what is left of its half minute.
    let (change, _, time) = phone.sent();
    assert_eq!(time, 9 * SECOND);
    phone.wait(time);
    phone.ends(change, DID_NOT_RUN);
    assert_eq!(phone.replied(), End::NotSent);
}

#[test]
fn what_others_send_hears_at_once_whether_there_is_a_session() {
    let mut phone = Phone::connected();
    phone.queue(1);
    phone.event(Event::SessionDown(MAC));
    assert_eq!(phone.said, [], "it was handed on already");
    phone.queue(2);
    assert_eq!(phone.said, [Action::DidNotGo(Ticket(2))]);
    phone.event(Event::Queue {
        ticket: Ticket(3),
        computer: ComputerId(2),
    });
    assert_eq!(phone.said, [Action::DidNotGo(Ticket(3))]);
    phone.event(Event::SessionUp(MAC));
    phone.queue(4);
    assert_eq!(phone.said, [Action::YourTurn(Ticket(4))]);
    assert_eq!(phone.changes.wake_at(), None);
}
