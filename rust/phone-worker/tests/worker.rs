//! The transport removes the recording's envelope before the rules see an answer.

use phone_worker::{Action, End, Loss, Notice, Order, State, Worker};
use serde_json::{Value, json};

macro_rules! sample {
    ($name:literal) => {
        serde_json::from_str::<Value>(include_str!(concat!(
            "../fixtures/worker-control-v1/",
            $name,
            ".json"
        )))
        .unwrap()
    };
}

fn one(orders: Vec<Order>, find: impl Fn(&Order) -> Option<u64>) -> u64 {
    let found = orders.iter().filter_map(find).collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{orders:?}");
    found[0]
}

fn ask(orders: Vec<Order>) -> u64 {
    one(orders, |order| match order {
        Order::Ask(id, _) => Some(*id),
        _ => None,
    })
}

fn send(orders: Vec<Order>) -> u64 {
    one(orders, |order| match order {
        Order::Send(id, _, _) => Some(*id),
        _ => None,
    })
}

fn receives(worker: &mut Worker, number: u64, sample: &Value, at: i64) -> Vec<Order> {
    let reply = &sample["reply"];
    match sample["frame"].as_str() {
        Some("response") => reads(worker, number, &reply["result"], at),
        Some("error") => {
            let detail = reply.get("detail").map(Value::to_string);
            worker.answered(
                number,
                End::Refused(
                    reply["code"].as_str().unwrap(),
                    detail.as_deref().map(str::as_bytes),
                ),
                at,
            )
        }
        _ => panic!("expected a recorded frame"),
    }
}

fn reads(worker: &mut Worker, number: u64, body: &Value, at: i64) -> Vec<Order> {
    worker.answered(number, End::Answer(body.to_string().as_bytes()), at)
}

fn opens(execution: &str) -> (Worker, u64) {
    let mut worker = Worker::default();
    assert!(worker.row(Some(execution.into()), true).is_empty());
    assert!(worker.view().actions.is_empty());
    let id = ask(worker.link(true, true, true, false));
    assert!(worker.view().reserves);
    (worker, id)
}

fn reading(sample: &Value) -> (Worker, Vec<Order>) {
    let (mut worker, id) = opens(sample["request"]["params"]["worker"].as_str().unwrap());
    let orders = receives(&mut worker, id, sample, 0);
    (worker, orders)
}

fn pressing(sample: &Value, action: Action) -> (Worker, u64) {
    let execution = sample["request"]["params"]["worker"].as_str().unwrap();
    let (mut worker, id) = opens(execution);
    reads(
        &mut worker,
        id,
        &json!({"worker": execution, "state": "running", "actions": [action.word()]}),
        0,
    );
    let orders = worker.press(action, 0);
    let id = if action == Action::Cancel {
        ask(orders);
        worker.tick(3000);
        let question = worker.view().question.unwrap();
        send(worker.confirm(question.mark, question.loss, 3000))
    } else {
        send(orders)
    };
    assert_eq!(worker.view().sending, Some(action));
    (worker, id)
}

#[test]
fn worker_recorded_states_and_actions() {
    for (sample, state, actions, notice) in [
        (
            sample!("running-clean"),
            State::Running,
            vec![Action::Pause, Action::Cancel],
            None,
        ),
        (
            sample!("running-with-loss"),
            State::Running,
            vec![Action::Pause, Action::Cancel],
            None,
        ),
        (
            sample!("paused"),
            State::PausedByYou,
            vec![Action::Resume, Action::Cancel],
            None,
        ),
        (
            sample!("resuming"),
            State::Resuming,
            vec![Action::Cancel],
            None,
        ),
        (sample!("finished"), State::Ended, vec![], None),
        (
            sample!("campaign-slice"),
            State::Running,
            vec![],
            Some(Notice::Campaign),
        ),
    ] {
        let (mut worker, orders) = reading(&sample);
        assert_eq!(worker.view().state, Some(state));
        assert_eq!(worker.view().actions, actions);
        assert_eq!(worker.view().notice, notice);
        if state == State::Resuming {
            assert!(worker.tick(2999).is_empty());
            ask(worker.tick(3000));
        } else {
            assert_eq!(worker.wake_at(), None);
        }
        assert_eq!(orders.contains(&Order::ReadWork), state == State::Ended);
    }
    // Made up: the same campaign refusal also describes a step of a paused plan.
    let mut paused = sample!("campaign-slice");
    paused["reply"]["result"]["state"] = json!("paused");
    assert_eq!(
        reading(&paused).0.view().notice,
        Some(Notice::CampaignPaused)
    );
}

#[test]
fn worker_recorded_applied_actions() {
    for (sample, action, state) in [
        (sample!("pause"), Action::Pause, State::Paused),
        (sample!("resume"), Action::Resume, State::Running),
        (sample!("resume-pending"), Action::Resume, State::Resuming),
        (sample!("cancel"), Action::Cancel, State::Ended),
    ] {
        let (mut worker, id) = pressing(&sample, action);
        assert!(worker.press(action, 3600).is_empty());
        let orders = receives(&mut worker, id, &sample, 4000);
        assert!(orders.contains(&Order::ReadWork));
        ask(orders);
        assert_eq!(worker.view().state, Some(state));
        assert_eq!(worker.view().sending, None);
    }
}

#[test]
fn worker_recorded_refusals() {
    for (sample, action, notice) in [
        (
            sample!("invalid-params"),
            Action::Pause,
            Some(Notice::Refused("invalid_params".into())),
        ),
        (
            sample!("campaign-worker"),
            Action::Pause,
            Some(Notice::Refused("campaign_worker".into())),
        ),
        (
            sample!("operator-required"),
            Action::Pause,
            Some(Notice::OnlyLooks),
        ),
        (
            sample!("pause-unsupported"),
            Action::Pause,
            Some(Notice::PauseUnsupported),
        ),
        (sample!("worker-finished"), Action::Cancel, None),
        (
            sample!("worker-not-found"),
            Action::Pause,
            Some(Notice::NotFound),
        ),
    ] {
        let (mut worker, id) = pressing(&sample, action);
        let orders = receives(&mut worker, id, &sample, 4000);
        assert_eq!(worker.view().notice, notice);
        assert_eq!(worker.view().sending, None);
        assert_eq!(orders.contains(&Order::ReadWork), notice.is_none());
        if matches!(
            notice,
            None | Some(Notice::PauseUnsupported | Notice::OnlyLooks | Notice::NotFound)
        ) {
            assert!(worker.view().actions.is_empty());
        }
    }
}

#[test]
fn worker_busy_retries_only_with_a_time() {
    let mut sample = sample!("worker-busy");
    let (mut worker, mut id) = pressing(&sample, Action::Pause);
    for at in [0, 1000] {
        assert!(receives(&mut worker, id, &sample, at).is_empty());
        assert!(worker.tick(at + 999).is_empty());
        id = send(worker.tick(at + 1000));
    }
    ask(receives(&mut worker, id, &sample, 2000));
    assert_eq!(worker.view().notice, Some(Notice::Busy));
    sample["reply"].as_object_mut().unwrap().remove("detail");
    let (mut worker, id) = pressing(&sample, Action::Resume);
    ask(receives(&mut worker, id, &sample, 0));
    assert_eq!(worker.view().notice, Some(Notice::OnlyFonso));
    assert!(worker.view().actions.is_empty());

    let (mut worker, id) = opens("bg_checkout");
    let body = json!({"worker": "bg_checkout", "state": "running", "actions": [], "refusal": sample!("worker-busy")["reply"]});
    assert!(reads(&mut worker, id, &body, 0).is_empty());
    assert_eq!(worker.view().notice, None);
    assert!(worker.tick(999).is_empty());
    ask(worker.tick(1000));
}

#[test]
fn worker_stops_only_for_the_loss_and_execution_that_were_shown() {
    let clean = sample!("running-clean");
    let both = sample!("running-with-loss");
    let (mut worker, _) = reading(&clean);
    let id = ask(worker.press(Action::Cancel, 0));
    let question = worker.view().question.unwrap();
    assert!(!question.ready);
    assert!(
        worker
            .confirm(question.mark, question.loss, 2000)
            .is_empty()
    );
    receives(&mut worker, id, &both, 2500);
    let newest = worker.view().question.unwrap();
    assert!(newest.ready);
    assert_eq!(
        newest.loss,
        Some(Loss {
            commits: 1,
            uncommitted: true
        })
    );
    assert!(
        worker
            .confirm(question.mark, question.loss, 2600)
            .is_empty()
    );
    send(worker.confirm(newest.mark, newest.loss, 2600));

    let (mut worker, _) = reading(&both);
    let old_read = ask(worker.press(Action::Cancel, 0));
    let old = worker.view().question.unwrap();
    let new_read = ask(worker.row(Some("bg_fresh".into()), true));
    assert!(worker.view().question.is_none());
    assert!(receives(&mut worker, old_read, &both, 1000).is_empty());
    assert!(receives(&mut worker, new_read, &both, 1000).is_empty());
    assert!(worker.view().actions.is_empty());
    assert!(worker.confirm(old.mark, old.loss, 4000).is_empty());
}

#[test]
fn worker_question_can_name_each_loss_or_wait_for_a_missing_reading() {
    let mut sample = sample!("running-with-loss");
    for (wire, wanted) in [
        (
            json!({"commits": 1, "uncommitted": false}),
            Some(Loss {
                commits: 1,
                uncommitted: false,
            }),
        ),
        (
            json!({"commits": 0, "uncommitted": true}),
            Some(Loss {
                commits: 0,
                uncommitted: true,
            }),
        ),
        (
            json!({"commits": 0, "uncommitted": false}),
            Some(Loss {
                commits: 0,
                uncommitted: false,
            }),
        ),
        (Value::Null, None),
    ] {
        sample["reply"]["result"]["cancel_loses"] = wire;
        let (mut worker, _) = reading(&sample);
        let id = ask(worker.press(Action::Cancel, 0));
        assert_eq!(worker.view().question.unwrap().loss, wanted);
        worker.answered(id, End::Lost, 100);
        worker.tick(2999);
        assert!(!worker.view().question.unwrap().ready);
        worker.tick(3000);
        assert!(worker.view().question.unwrap().ready);
        worker.dismiss();
        assert!(worker.view().question.is_none());
    }
}

#[test]
fn worker_stop_does_not_use_an_old_estimate_after_the_wait() {
    let (mut worker, _) = reading(&sample!("running-clean"));
    ask(worker.press(Action::Cancel, 0));
    let old = worker.view().question.unwrap();
    assert!(old.loss.is_some());
    assert!(!old.ready);

    worker.tick(3000);
    assert!(worker.confirm(old.mark, old.loss, 3000).is_empty());
    let fallback = worker.view().question.unwrap();
    assert!(fallback.ready);
    assert_eq!(fallback.loss, None);
    send(worker.confirm(fallback.mark, fallback.loss, 3000));
}

#[test]
fn worker_that_ends_closes_its_question() {
    let (mut worker, _) = reading(&sample!("running-clean"));
    let question = ask(worker.press(Action::Cancel, 0));
    worker.row(None, false);
    assert!(worker.view().question.is_none());
    assert!(
        worker
            .answered(question, End::Refused("worker_finished", None), 500)
            .is_empty()
    );

    let (mut worker, _) = reading(&sample!("running-clean"));
    let id = ask(worker.press(Action::Cancel, 0));
    assert_eq!(
        worker.answered(id, End::Refused("worker_finished", None), 500),
        vec![Order::ReadWork]
    );
    assert!(worker.view().question.is_none());
    assert!(worker.view().actions.is_empty());
}

#[test]
fn worker_lost_press_is_not_replayed_when_the_computer_comes_back() {
    let (mut worker, id) = pressing(&sample!("pause"), Action::Pause);
    assert!(worker.answered(id, End::Lost, 100).is_empty());
    worker.link(true, false, false, false);
    worker.tick(19_999);
    assert_eq!(worker.view().notice, None);
    assert_eq!(worker.view().sending, Some(Action::Pause));
    assert!(worker.tick(20_000).is_empty());
    assert_eq!(worker.view().notice, Some(Notice::NoAnswer));
    let id = ask(worker.link(true, true, true, false));
    assert!(worker.view().actions.is_empty());
    receives(&mut worker, id, &sample!("paused"), 21_000);
    assert_eq!(worker.view().state, Some(State::PausedByYou));
    assert_eq!(worker.view().actions, [Action::Resume, Action::Cancel]);
}

#[test]
fn worker_random_sequence_never_sends_for_a_question_about_another_execution() {
    let (mut worker, mut read) = opens("bg_a");
    let mut seed = 284u32;
    let mut execution = "bg_a";
    let mut last_question = None;
    for at in (0..100_000).step_by(100) {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let orders = match seed >> 29 {
            0 => {
                execution = if execution == "bg_a" { "bg_b" } else { "bg_a" };
                worker.row(Some(execution.into()), true)
            }
            1 => {
                let body = json!({"worker": execution, "actions": ["cancel", "future"], "state": "running",
                    "cancel_loses": {"commits": seed % 3, "uncommitted": seed.is_multiple_of(2)}});
                reads(&mut worker, read, &body, at)
            }
            2 => worker.press(Action::Cancel, at),
            3 => {
                last_question = worker.view().question.map(|its| (execution, its));
                vec![]
            }
            4 => {
                if let Some((shown, old)) = last_question {
                    let orders = worker.confirm(old.mark, old.loss, at);
                    assert!(shown == execution || orders.is_empty());
                    orders
                } else {
                    vec![]
                }
            }
            _ => worker.tick(at),
        };
        for order in orders {
            match order {
                Order::Ask(id, target) => {
                    assert_eq!(&*target, execution);
                    read = id;
                }
                Order::Send(id, target, Action::Cancel) => {
                    assert_eq!(&*target, execution);
                    worker.answered(id, End::Lost, at);
                }
                Order::Send(..) => panic!("an action without an offer"),
                _ => (),
            }
        }
    }
}
