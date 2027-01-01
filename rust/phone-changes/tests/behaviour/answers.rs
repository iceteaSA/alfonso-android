//! What each recorded answer of the real services means here, and that the requests are the recorded ones.

use phone_causes::fakes::without_causes;
use phone_changes::{
    Action, Answer, AnswerQuestion, Answers, ApplyPlan, ClearDnd, Command, CommandId, Done, End,
    Event, Given, Gone, HereHeard, KeysHeard, Outcome, Refused, SetDnd, Tap, When, Whom, Why,
};
use serde_json::{Value, json};

use crate::samples::{self, LOOKS, Sample};
use crate::support::{LOST, MAC, Phone};

fn code(refused: &Refused) -> String {
    let Why::Code(code) = &refused.why else {
        panic!("a computer never says {:?}", refused.why);
    };
    let question = refused.question.as_ref();
    let question = question.map(|question| format!(", now {:?}", question.state));
    let problems = refused.problems.iter();
    let problems = problems.map(|it| format!(", {} {}", it.question, it.reason));
    let problems: String = problems.collect();
    format!("refused: {code}{}{problems}", question.unwrap_or_default())
}

fn words(end: &End) -> String {
    match end {
        // The one refusal of a computer that has a word of its own here.
        End::Refused(refused) if refused.why == Why::Moving => "refused: it moves".to_owned(),
        End::Done(Done::Plain) => "done".to_owned(),
        End::Done(done) => format!("done: {done:?}"),
        End::Refused(refused) => code(refused),
        end => format!("{end:?}"),
    }
}

/// What follows when this is the answer to a tap, or to the send of an owed thing.
fn after(sample: &Sample) -> String {
    let mut phone = Phone::connected();
    let is_owed = match samples::owed(&sample.method, &sample.params) {
        Some(owed) => {
            phone.event(Event::Owe(MAC, owed));
            true
        }
        None => {
            phone.tap(samples::tap(&sample.method, &sample.params));
            false
        }
    };
    let (change, ..) = phone.sent();
    phone.ends(change, Outcome::Ran(sample.answer.clone()));
    match &phone.said[..] {
        [Action::Reply(reply)] => words(&reply.end),
        // The photos were brought again, and the same request is out once more.
        [Action::Send { .. }] => "goes again with new uploads".to_owned(),
        [Action::WhereIs(_)] => "asks where the Fonso is".to_owned(),
        [Action::DeleteOwed { gone, .. }] => match gone {
            Gone::Done(_) => "gone: done".to_owned(),
            Gone::Refused(_, code) => format!("gone: {code}"),
            gone => panic!("{gone:?}"),
        },
        [Action::KeysHeard(_, KeysHeard::Taken { seal_with, .. })] => {
            format!("taken: {seal_with:?}")
        }
        [Action::KeysHeard(_, KeysHeard::Refused(why))] => format!("refused: {why:?}"),
        [Action::HereHeard(_, HereHeard::Refused(code))] => format!("refused: {code}"),
        [Action::HereHeard(_, heard)] => format!("{heard:?}"),
        [] if is_owed => "still owed".to_owned(),
        [] => "goes again".to_owned(),
        said => panic!("{said:?}"),
    }
}

/// One line for each recorded answer that a tap or an owed thing can get.
const ANSWERS: &[(&str, &str)] = &[
    ("agent-dnd-v1/clear-agent.json", "done"),
    ("agent-dnd-v1/clear-fleet-indefinite.json", "done"),
    ("agent-dnd-v1/person-clear.json", "done"),
    ("agent-dnd-v1/person-hold.json", "done"),
    ("agent-dnd-v1/person-wake-move-remains.json", "done"),
    (
        "agent-dnd-v1/refused-blank-agent.json",
        "refused: invalid_request",
    ),
    (
        "agent-dnd-v1/refused-not-operator.json",
        "refused: operator_required",
    ),
    (
        "agent-dnd-v1/refused-person-route-required.json",
        "refused: person_route_required",
    ),
    (
        "agent-dnd-v1/refused-unknown-head.json",
        "refused: unknown_head",
    ),
    (
        "agent-dnd-v1/refused-unknown-scope-kind.json",
        "refused: invalid_request",
    ),
    (
        "agent-dnd-v1/refused-until-not-in-future.json",
        "refused: until_not_in_future",
    ),
    (
        "agent-dnd-v1/refused-user-dnd-person-route-required.json",
        "refused: person_route_required",
    ),
    ("agent-dnd-v1/replaced-clear-person.json", "done"),
    ("agent-dnd-v1/replaced-set-person.json", "done"),
    ("agent-dnd-v1/restart-clear-no-claim.json", "done"),
    ("agent-dnd-v1/restart-clear.json", "done"),
    ("agent-dnd-v1/restart-hold.json", "done"),
    ("agent-dnd-v1/set-agent-indefinite.json", "done"),
    ("agent-dnd-v1/set-agent.json", "done"),
    ("agent-dnd-v1/set-fleet-indefinite.json", "done"),
    ("agent-dnd-v1/set-fleet.json", "done"),
    ("ask-attachments-v1/answer-two-photos.json", "done"),
    (
        "ask-attachments-v1/clarification-after-agent-file.json",
        "done",
    ),
    ("ask-attachments-v1/clarification-one-photo.json", "done"),
    (
        "ask-attachments-v1/refused-expired.json",
        "goes again with new uploads",
    ),
    (
        "ask-attachments-v1/refused-incomplete.json",
        "goes again with new uploads",
    ),
    (
        "ask-attachments-v1/refused-other-mime.json",
        "refused: attachment_not_image",
    ),
    (
        "ask-attachments-v1/refused-pdf.json",
        "refused: attachment_not_image",
    ),
    (
        "ask-attachments-v1/refused-policy.json",
        "refused: attachments_not_supported_for_ask",
    ),
    (
        "ask-attachments-v1/refused-too-many.json",
        "refused: invalid_request",
    ),
    (
        "ask-attachments-v1/refused-unknown.json",
        "goes again with new uploads",
    ),
    ("ask-attachments-v1/review-verdict-photo.json", "done"),
    (
        "ask-dismiss-checked-v1/answer-two-photos-expected-revision.json",
        "done",
    ),
    (
        "ask-dismiss-checked-v1/dismiss-never-edited-at-1.json",
        "done",
    ),
    ("ask-dismiss-checked-v1/dismiss-revised-at-2.json", "done"),
    (
        "ask-dismiss-checked-v1/dismiss-stale-refused.json",
        "refused: ask_revised, now Open",
    ),
    (
        "ask-dismiss-checked-v1/refused-missing.json",
        "refused: invalid_request",
    ),
    (
        "ask-dismiss-checked-v1/refused-null.json",
        "refused: invalid_request",
    ),
    (
        "ask-dismiss-checked-v1/refused-zero.json",
        "refused: invalid_request",
    ),
    ("ask-form-v1/legacy-replies.json#persist_answer", "done"),
    (
        "ask-form-v1/persist-answer-revised-legacy-conflict.json",
        "refused: ask_revised, now Open",
    ),
    (
        "ask-form-v1/replies.json#persist_answer_conflict",
        "refused: conflict, now Answered",
    ),
    (
        "ask-form-v1/replies.json#persist_answer_invalid_answers",
        "refused: invalid_answers, route not_an_option, retry_window off_step, ghost unknown_question",
    ),
    (
        "ask-form-v1/replies.json#persist_answer_revised",
        "refused: ask_revised, now Open",
    ),
    ("ask-form-v1/replies.json#persist_answer_success", "done"),
    (
        "ask-form-v1/replies.json#persist_answer_unknown_kind_sent",
        "refused: invalid_answers, shade wrong_type",
    ),
    ("ask-keep-for-later-v1/clear.json", "done"),
    ("ask-keep-for-later-v1/keep-with-note.json", "done"),
    ("ask-keep-for-later-v1/keep-without-note.json", "done"),
    (
        "ask-keep-for-later-v1/refused-not-open.json",
        "refused: ask_not_open",
    ),
    (
        "ask-keep-for-later-v1/refused-not-user.json",
        "refused: ask_not_user_ask",
    ),
    (
        "cingulate-presence-v1/refuse-device-caller.json",
        "refused: presence_device_not_allowed",
    ),
    (
        "cingulate-presence-v1/refuse-device-computer.json",
        "refused: presence_device_not_allowed",
    ),
    (
        "cingulate-presence-v1/refuse-device-simulator.json",
        "refused: presence_device_not_allowed",
    ),
    (
        "cingulate-presence-v1/refuse-focus.json",
        "refused: invalid_params",
    ),
    (
        "cingulate-presence-v1/refuse-shows-inline.json",
        "refused: invalid_params",
    ),
    (
        "cingulate-presence-v1/refuse-state.json",
        "refused: invalid_params",
    ),
    (
        "cingulate-presence-v1/refuse-ttl-ms.json",
        "refused: invalid_params",
    ),
    ("cingulate-presence-v1/report-cktui.json", "Taken"),
    ("cingulate-presence-v1/report-desktop.json", "Taken"),
    ("cingulate-presence-v1/report-phone.json", "Taken"),
    (
        "desktop-operator-v1/ask-persist-answer-form-multi-own.json",
        "done",
    ),
    (
        "desktop-operator-v1/ask-persist-answer-form-single-own.json",
        "done",
    ),
    (
        "desktop-operator-v1/ask-persist-answer-single-choice.json",
        "done",
    ),
    ("desktop-operator-v1/ask-persist-answer-typed.json", "done"),
    ("desktop-operator-v1/ask-request-clarification.json", "done"),
    (
        "desktop-operator-v1/refused-form-own-answer-empty.json",
        "refused: invalid_answers, pick own_answer_empty",
    ),
    (
        "desktop-operator-v1/refused-form-own-answer-repeated.json",
        "refused: invalid_answers, pick own_answer_repeated",
    ),
    (
        "desktop-operator-v1/refused-form-own-answer-too-long.json",
        "refused: invalid_answers, pick own_answer_too_long",
    ),
    (
        "desktop-operator-v1/rooms-dismiss-rejected-create.json",
        "gone: done",
    ),
    (
        "desktop-operator-v1/rooms-dismiss-rejected-gone.json",
        "gone: done",
    ),
    (
        "desktop-operator-v1/rooms-dismiss-rejected-invalid-params.json",
        "gone: invalid_params",
    ),
    (
        "desktop-operator-v1/rooms-dismiss-rejected-post.json",
        "gone: done",
    ),
    (
        "desktop-operator-v1/rooms-mark-shared-read-offline.json",
        "gone: done",
    ),
    ("fed-app-reads-v1/ask.keep_for_later.json", "done"),
    ("fed-app-reads-v1/ask.persist_answer.json", "done"),
    (
        "fed-app-reads-v1/ask.persist_answer.json#retryReply",
        "done",
    ),
    ("fed-app-reads-v1/ask.request_clarification.json", "done"),
    ("notice-app-v1/notice-app.json#samples#1", "gone: done"),
    ("notice-app-v1/notice-app.json#samples#2", "gone: done"),
    ("notice-app-v1/notice-app.json#samples#3", "gone: done"),
    ("notice-app-v1/notice-app.json#samples#4", "gone: done"),
    ("notice-app-v1/notice-app.json#samples#6", "done"),
    ("notice-app-v1/notice-app.json#samples#7", "done"),
    ("notice-app-v1/notice-app.json#samples#8", "gone: done"),
    ("notice-app-v1/notice-app.json#samples#9", "gone: done"),
    (
        "notice-app-v1/notice-app.json#samples#10",
        "gone: notice.not_found",
    ),
    (
        "notice-app-v1/notice-app.json#samples#11",
        "gone: notice.mute_invalid",
    ),
    ("notice-app-v1/notice-app.json#samples#18", "gone: done"),
    ("notice-app-v1/notice-app.json#samples#19", "gone: done"),
    (
        "phone-commands-v4/08-run-flush-stale.json",
        "refused: preview_stale",
    ),
    (
        "phone-commands-v4/11-run-flush-scheduled.json",
        "done: Ran(Scheduled)",
    ),
    (
        "phone-commands-v4/12-run-flush-repeat.json",
        "done: Ran(Scheduled)",
    ),
    (
        "push-auth-v1/sender-key-ack-unknown.json",
        "refused: UnknownKey",
    ),
    (
        "push-auth-v1/sender-key-ack.json",
        "taken: Some(\"19bd195f8fa9ecb9\")",
    ),
    (
        "rooms-operator-v1/invite/already-member.json",
        "refused: already_exists",
    ),
    (
        "rooms-operator-v1/invite/not-a-member.json",
        "refused: forbidden",
    ),
    (
        "rooms-operator-v1/invite/remote-agent-id.json",
        "done: Room(<shared-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/invite/remote-agent-name.json",
        "done: Room(<shared-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/invite/success.json",
        "done: Room(rm_operator_invite_vector, finished: true)",
    ),
    (
        "rooms-operator-v1/invite/unknown-agent.json",
        "refused: name_unknown",
    ),
    (
        "rooms-operator-v1/lifecycle/rooms-dismiss-rejected-create.json",
        "gone: done",
    ),
    (
        "rooms-operator-v1/lifecycle/rooms-dismiss-rejected-gone.json",
        "gone: done",
    ),
    (
        "rooms-operator-v1/lifecycle/rooms-dismiss-rejected-invalid-params.json",
        "gone: invalid_params",
    ),
    (
        "rooms-operator-v1/lifecycle/rooms-dismiss-rejected-post.json",
        "gone: done",
    ),
    (
        "rooms-operator-v1/lifecycle/adjourn-retry.json",
        "done: Room(rm_foreign_lifecycle, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/adjourn.json",
        "done: Room(rm_foreign_lifecycle, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/adjourned-refusal.json",
        "refused: terminal",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-create.json",
        "done: Room(<shared-room-id>, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-invite.json",
        "done: Room(<shared-room-id>, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-leave-after-leaving.json",
        "refused: unknown_member",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-leave.json",
        "done: Room(<shared-room-id>, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-signal-agree-bad-target.json",
        "refused: signal_target_not_post",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-signal-agree-on-post.json",
        "done: Room(<shared-room-id>, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-signal-agree.json",
        "done: Room(<shared-room-id>, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/create-committed.json",
        "done: Room(<empty-room-id>, finished: true)",
    ),
    (
        "rooms-operator-v1/lifecycle/create-invitees.json",
        "done: Room(<invited-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/create-probe-room-mix.json",
        "refused: forbidden",
    ),
    (
        "rooms-operator-v1/lifecycle/create-rejected-retry.json",
        "refused: already_exists",
    ),
    (
        "rooms-operator-v1/lifecycle/create-retry.json",
        "done: Room(<empty-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/create.json",
        "done: Room(<empty-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/external-invitee.json",
        "refused: operator_cannot_invite_external",
    ),
    (
        "rooms-operator-v1/lifecycle/forged-creator.json",
        "done: Room(<forged-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/invite-probe-room-mix.json",
        "refused: forbidden",
    ),
    (
        "rooms-operator-v1/lifecycle/invite-rejected-retry.json",
        "refused: terminal",
    ),
    (
        "rooms-operator-v1/lifecycle/invite-retry.json",
        "done: Room(<empty-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/invite.json",
        "done: Room(<empty-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/leave-rejected-retry.json",
        "refused: terminal",
    ),
    (
        "rooms-operator-v1/lifecycle/leave-retry.json",
        "done: Room(<invited-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/leave.json",
        "done: Room(<invited-room-id>, finished: false)",
    ),
    (
        "rooms-operator-v1/lifecycle/member-cap-camel-refused.json",
        "refused: invalid_request",
    ),
    (
        "rooms-operator-v1/lifecycle/refused-create-hub-not-ready.json",
        "refused: invalid_state",
    ),
    (
        "rooms-operator-v1/lifecycle/refused-meeting-create-hub-not-ready.json",
        "refused: invalid_state",
    ),
    (
        "rooms-operator-v1/lifecycle/room-create-pending.json",
        "still owed",
    ),
    (
        "rooms-operator-v1/lifecycle/title-empty.json",
        "refused: title_empty",
    ),
    (
        "rooms-operator-v1/lifecycle/title-too-long.json",
        "refused: title_too_long",
    ),
    (
        "rooms-operator-v1/lifecycle/unknown-worker.json",
        "refused: agent_unknown",
    ),
    (
        "rooms-operator-v1/remove/caller-not-a-member.json",
        "refused: forbidden",
    ),
    ("rooms-operator-v1/remove/chair.json", "refused: forbidden"),
    (
        "rooms-operator-v1/remove/not-a-member.json",
        "refused: unknown_member",
    ),
    ("rooms-operator-v1/remove/person.json", "refused: forbidden"),
    (
        "rooms-operator-v1/remove/repeat-send-id.json",
        "done: Room(rm_operator_remove_vector, finished: true)",
    ),
    ("rooms-operator-v1/remove/self.json", "refused: forbidden"),
    (
        "rooms-operator-v1/remove/success.json",
        "done: Room(rm_operator_remove_vector, finished: true)",
    ),
    (
        "harness-switch-app-v1/cancel-before-point-of-no-return.json",
        "done",
    ),
    ("harness-switch-app-v1/cancel-chain-started.json", "done"),
    (
        "harness-switch-app-v1/cancel-switch-not-cancellable.json",
        "refused: switch_not_cancellable",
    ),
    (
        "harness-switch-app-v1/start-agent-archived.json",
        "refused: agent_archived",
    ),
    (
        "harness-switch-app-v1/start-agent-moving.json",
        "refused: it moves",
    ),
    (
        "harness-switch-app-v1/start-agent-unknown.json",
        "refused: agent_unknown",
    ),
    (
        "harness-switch-app-v1/start-harness-unsupported.json",
        "refused: harness_unsupported",
    ),
    (
        "harness-switch-app-v1/start-invalid-params.json",
        "refused: invalid_params",
    ),
    (
        "harness-switch-app-v1/start-model-not-served.json",
        "refused: model_not_served",
    ),
    (
        "harness-switch-app-v1/start-move-check-unavailable.json",
        "refused: move_check_unavailable",
    ),
    (
        "harness-switch-app-v1/start-move-unavailable.json",
        "refused: move_unavailable",
    ),
    (
        "harness-switch-app-v1/start-same-harness.json",
        "refused: same_harness",
    ),
    (
        "harness-switch-app-v1/start-store-unavailable.json",
        "refused: store_unavailable",
    ),
    (
        "harness-switch-app-v1/start-switch-in-progress.json",
        "refused: switch_in_progress",
    ),
    (
        "harness-switch-app-v1/start.json",
        "done: Moves(00000000000000000000000000000001)",
    ),
    (
        "harness-switch-app-v2/cancel-before-point-of-no-return.json",
        "done",
    ),
    ("harness-switch-app-v2/cancel-chain-started.json", "done"),
    (
        "harness-switch-app-v2/start-harness-unsupported.json",
        "refused: harness_unsupported",
    ),
    (
        "harness-switch-app-v2/start-invalid-params.json",
        "refused: invalid_params",
    ),
    (
        "harness-switch-app-v2/start-switch-notice-required.json",
        "refused: switch_notice_required",
    ),
    ("plan-change-view-v1/flush-explicit-now.json", "done"),
    ("plan-change-view-v1/flush-idle.json", "done"),
    (
        "plan-change-view-v1/flush-next-view-unsupported.json",
        "refused: next_view_unsupported",
    ),
    ("plan-change-view-v1/flush-next-view.json", "done"),
    ("plan-change-view-v1/flush-parked.json", "done"),
    (
        "plan-change-view-v1/flush-pending-changed.json",
        "refused: pending_changed",
    ),
    (
        "plan-change-view-v1/flush-refused.json",
        "refused: runner_head_not_runner_head",
    ),
    ("plan-change-view-v1/flush-running.json", "done"),
    ("plan-change-view-v1/flush-unchanged.json", "done"),
    ("runner-head-flush-v1/already_pending.json", "done"),
    (
        "runner-head-flush-v1/already_pending_next_view.json",
        "done",
    ),
    ("runner-head-flush-v1/changed.json", "done"),
    ("runner-head-flush-v1/configured-persona.json", "done"),
    (
        "runner-head-flush-v1/refused-non-operator.json",
        "refused: operator_required",
    ),
    (
        "runner-head-flush-v1/refused-plugin-head.json",
        "refused: runner_head_not_runner_head",
    ),
    ("runner-head-flush-v1/unchanged.json", "done"),
    (
        "stop-answers/1-stop.json",
        "done: Stopped(was_running: true)",
    ),
    (
        "stop-answers/2-stop-repeat.json",
        "done: Stopped(was_running: true)",
    ),
    (
        "stop-answers/3-stop-unknown-run.json",
        "done: Stopped(was_running: false)",
    ),
    ("stop-answers/4-stop-refused.json", "refused: unsupported"),
    (
        "stop-answers/5-stop-held.json",
        "done: Stopped(was_running: true)",
    ),
];

/// What a tap finds in the answer to its look, after its first send was lost.
fn found(sample: &Sample, tap: Tap) -> String {
    let mut phone = Phone::connected();
    phone.tap(tap);
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    let (look, call, _) = phone.looks();
    assert_eq!(call.operation, sample.method);
    phone.event(Event::Looked(look, Some(sample.answer.clone())));
    match phone.reply() {
        Some(end) => words(&end),
        None => {
            phone.sent();
            "once more".to_owned()
        }
    }
}

/// Somebody has answered "Something else" to the first version of the question, or has turned something about do not
/// disturb on or off for good.
fn looking(sample: &Sample) -> [String; 2] {
    if sample.method == "fleet.status" {
        let whom = Whom::All;
        let set = SetDnd { whom, until: None };
        let clear = ClearDnd { whom: Whom::All };
        return [
            found(sample, Tap::SetDnd(set)),
            found(sample, Tap::ClearDnd(clear)),
        ];
    }
    if sample.method == "runner_head.pending_changes" {
        let id = sample.params["agent_id"].as_str().expect("an id");
        return [When::Now, When::NextReduction].map(|when| {
            let fonso = id.to_owned();
            let plan = ApplyPlan {
                fonso,
                generation: 1,
                when,
            };
            found(sample, Tap::ApplyPlan(plan))
        });
    }
    if sample.method == "agent.switch_status" {
        let start = json!({"agentId": "switch-app-head", "harness": "claude-code",
            "model": {"provider": "anthropic", "model": "claude"}});
        let stop = json!({"switchId": "00000000000000000000000000000001"});
        return [
            ("agent.switch_harness", start),
            ("agent.switch_harness_cancel", stop),
        ]
        .map(|(method, params)| found(sample, samples::tap(method, &params)));
    }
    let question = "any".to_owned();
    let answer = Tap::Answer(AnswerQuestion {
        question: question.clone(),
        revision: 1,
        answer: Answers::One("Something else".into()),
        photos: Vec::new(),
        notes: None,
    });
    let keep = samples::tap("ask.keep_for_later", &json!({ "id": question }));
    [found(sample, answer), found(sample, keep)]
}

/// One line for each recorded answer that a look can get: for an answer and for "keep for later" without a note, for
/// turning do not disturb on and off for all Fonsos, for applying the first plan now and with the next shortening, or for
/// starting a move to Claude Code and stopping it.
const SEEN: &[(&str, [&str; 2])] = &[
    (
        "agent-dnd-v1/fleet-person-clear.json",
        ["once more", "done"],
    ),
    ("agent-dnd-v1/fleet-person-hold.json", ["once more", "done"]),
    ("agent-dnd-v1/fleet-replaced.json", ["once more", "done"]),
    (
        "agent-dnd-v1/fleet-restart-clear.json",
        ["once more", "done"],
    ),
    (
        "agent-dnd-v1/fleet-restart-hold.json",
        ["once more", "done"],
    ),
    (
        "agent-dnd-v1/fleet-user-layers-indefinite.json",
        ["done", "once more"],
    ),
    (
        "ask-attachments-v1/ask-read-both.json",
        [
            "refused: conflict, now Answered",
            "refused: ask_not_open, now Answered",
        ],
    ),
    (
        "ask-attachments-v1/ask-read-bytes-and-link.json",
        ["once more", "once more"],
    ),
    (
        "ask-attachments-v1/ask-read-pictures.json",
        ["once more", "once more"],
    ),
    (
        "ask-attachments-v1/ask-read-source-file.json",
        ["once more", "once more"],
    ),
    (
        "ask-attachments-v1/read-parked-policy-ask.json",
        ["once more", "once more"],
    ),
    (
        "ask-attachments-v1/read-review-ask.json",
        ["once more", "once more"],
    ),
    (
        "ask-dismiss-checked-v1/never-edited-read.json",
        ["once more", "once more"],
    ),
    (
        "ask-dismiss-checked-v1/read-after-stale.json",
        ["refused: ask_revised, now Open", "once more"],
    ),
    (
        "ask-form-v1/legacy-records.json#answered_get",
        [
            "refused: conflict, now Answered",
            "refused: ask_not_open, now Answered",
        ],
    ),
    (
        "ask-form-v1/records.json#answered_get",
        [
            "refused: conflict, now Answered",
            "refused: ask_not_open, now Answered",
        ],
    ),
    (
        "ask-form-v1/records.json#kinds_get",
        ["once more", "once more"],
    ),
    (
        "ask-form-v1/records.json#silence_resolved_get",
        [
            "refused: conflict, now WentAhead",
            "refused: ask_not_open, now WentAhead",
        ],
    ),
    (
        "ask-form-v1/records.json#two_round_answered_get",
        [
            "refused: conflict, now Answered",
            "refused: ask_not_open, now Answered",
        ],
    ),
    (
        "ask-form-v1/records.json#two_round_open_get",
        ["refused: ask_revised, now Open", "once more"],
    ),
    (
        "ask-form-v1/records.json#unknown_kind_answered_get",
        [
            "refused: conflict, now Answered",
            "refused: ask_not_open, now Answered",
        ],
    ),
    (
        "ask-form-v1/records.json#unknown_kind_get",
        ["once more", "once more"],
    ),
    (
        "ask-keep-for-later-v1/get-kept.json",
        ["once more", "once more"],
    ),
    (
        "desktop-operator-v1/ask-get-without-residence.json",
        ["once more", "once more"],
    ),
    (
        "desktop-operator-v1/fleet-status-with-pending-ask-without-residence.json",
        ["once more", "done"],
    ),
    ("fed-app-reads-v1/ask.get.json", ["once more", "once more"]),
    (
        "harness-switch-app-v1/fleet-status.json",
        ["once more", "done"],
    ),
    (
        "harness-switch-app-v1/status-aborted-cancelled.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-aborted-check-failed.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-aborted-check-stalled.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-aborted-wrap-up-stalled.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-check.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v1/status-code-history.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v1/status-done.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v1/status-first-view.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v1/status-hold-blocked.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v1/status-hold-running.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v1/status-hold-waiting.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v1/status-import.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v1/status-move-memory.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v1/status-pending.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v1/status-start.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v1/status-stuck-abort-unconfirmed.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-stuck-move-failed.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-stuck-source-advanced.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-stuck-timed-out.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v1/status-translate.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v1/status-unknown-step.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v1/status-wrap-up-waiting.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-aborted-cancelled.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-aborted-check-failed.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-aborted-check-stalled.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-aborted-spend-limit.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-aborted-step-refused.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-aborted-wrap-up-stalled.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-check.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-code-history.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-done.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-first-view.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-hold-blocked.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-hold-running.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-hold-waiting.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-import.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-leave.json",
        [
            "done: Moves(00000000000000000000000000000001)",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-move-memory.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-pending.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-seal-cancelled.json",
        ["MaybeArrived { looked: true, word: None }", "done"],
    ),
    (
        "harness-switch-app-v2/status-seal-pending.json",
        ["done: Moves(00000000000000000000000000000001)", "once more"],
    ),
    (
        "harness-switch-app-v2/status-seal-running.json",
        ["done: Moves(00000000000000000000000000000001)", "once more"],
    ),
    (
        "harness-switch-app-v2/status-sealed-done.json",
        [
            "done: Moves(00000000000000000000000000000001)",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-sealed-export-without-summary.json",
        ["done: Moves(00000000000000000000000000000001)", "once more"],
    ),
    (
        "harness-switch-app-v2/status-sealed-hold.json",
        ["done: Moves(00000000000000000000000000000001)", "once more"],
    ),
    (
        "harness-switch-app-v2/status-sealed-start-without-memory.json",
        [
            "done: Moves(00000000000000000000000000000001)",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-start.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-stuck-abort-unconfirmed.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-stuck-move-failed.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-stuck-source-advanced.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-stuck-step-refused.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-stuck-timed-out.json",
        ["done: Moves(00000000000000000000000000000001)", "done"],
    ),
    (
        "harness-switch-app-v2/status-translate.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "harness-switch-app-v2/status-unknown-step.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "refused: switch_not_cancellable",
        ],
    ),
    (
        "harness-switch-app-v2/status-wrap-up-waiting.json",
        ["MaybeArrived { looked: true, word: None }", "once more"],
    ),
    (
        "plan-change-view-v1/fleet-status-internal-only.json",
        ["once more", "done"],
    ),
    (
        "plan-change-view-v1/fleet-status-model-change.json",
        ["once more", "done"],
    ),
    (
        "plan-change-view-v1/fleet-status-notice-templates.json",
        ["once more", "done"],
    ),
    (
        "plan-change-view-v1/fleet-status.json",
        ["once more", "done"],
    ),
    (
        "plan-change-view-v1/pending-after-idle-apply-now.json",
        ["done", "MaybeArrived { looked: true, word: None }"],
    ),
    (
        "plan-change-view-v1/pending-facts-only.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "plan-change-view-v1/pending-inherited-automatic.json",
        ["MaybeArrived { looked: true, word: None }", "done"],
    ),
    (
        "plan-change-view-v1/pending-inherited-explicit.json",
        ["done", "MaybeArrived { looked: true, word: None }"],
    ),
    (
        "plan-change-view-v1/pending-model.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "plan-change-view-v1/pending-next-view.json",
        ["MaybeArrived { looked: true, word: None }", "done"],
    ),
    (
        "plan-change-view-v1/pending-none.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "plan-change-view-v1/pending-templates-only.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "plan-change-view-v1/pending-tool-schema.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "runner-head-flush-v1/pending-hash-only.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "runner-head-flush-v1/pending-none.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "runner-head-flush-v1/pending-tools-and-text.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
    (
        "runner-head-flush-v1/pending-tools-only.json",
        [
            "MaybeArrived { looked: true, word: None }",
            "MaybeArrived { looked: true, word: None }",
        ],
    ),
];

fn is_look(sample: &Sample) -> bool {
    LOOKS.contains(&sample.method.as_str())
}

/// Compares lines with what the crate says, and names all that differ at once.
fn compare<T: PartialEq + std::fmt::Debug>(lines: Vec<(&str, T)>, said: Vec<(String, T)>) {
    let without = said
        .iter()
        .filter(|(name, _)| !lines.iter().any(|line| line.0 == name));
    let without: Vec<_> = without.collect();
    assert!(without.is_empty(), "samples without a line: {without:#?}");
    let gone = lines
        .iter()
        .filter(|line| !said.iter().any(|(name, _)| line.0 == name));
    let gone: Vec<_> = gone.collect();
    assert!(gone.is_empty(), "lines without a sample: {gone:#?}");
    for (name, said) in &said {
        let line = lines.iter().find(|line| line.0 == name);
        let (_, line) = line.expect("it was looked for above");
        assert_eq!(said, line, "{name}");
    }
    assert_eq!(lines.len(), said.len(), "a line stands there twice");
}

#[test]
fn each_recorded_answer_means_what_its_line_says() {
    let samples = samples::all();
    let said = samples.iter().filter(|sample| !is_look(sample));
    let said = said.map(|sample| (sample.name.clone(), after(sample)));
    let lines = ANSWERS.iter().map(|(name, end)| (*name, (*end).to_owned()));
    compare(lines.collect(), said.collect());
}

/// The same as the computer said it before it had causes.
fn from_an_older_computer(answer: &Answer) -> Answer {
    let strip = |bytes: &[u8]| {
        let whole: Value = serde_json::from_slice(bytes).expect("JSON");
        without_causes(&whole).to_string().into_bytes()
    };
    match answer {
        Answer::Body(body) => Answer::Body(strip(body)),
        Answer::Refused {
            code,
            detail,
            message,
        } => Answer::Refused {
            code: code.clone(),
            detail: detail.as_deref().map(strip),
            message: message.clone(),
        },
    }
}

#[test]
fn causes_change_nothing_about_what_an_answer_means() {
    let mut with_causes = 0;
    for mut sample in samples::all() {
        let before = from_an_older_computer(&sample.answer);
        let has_none = without_causes_in(&sample.answer);
        if is_look(&sample) || has_none {
            continue;
        }
        with_causes += 1;
        let now = after(&sample);
        sample.answer = before;
        assert_eq!(now, after(&sample), "{}", sample.name);
    }
    assert!(with_causes >= 30, "{with_causes}");
}

fn without_causes_in(answer: &Answer) -> bool {
    let (Answer::Body(bytes)
    | Answer::Refused {
        detail: Some(bytes),
        ..
    }) = answer
    else {
        return true;
    };
    !String::from_utf8_lossy(bytes).contains("\"causes\"")
}

#[test]
fn each_recorded_reading_shows_what_its_line_says() {
    let samples = samples::all();
    let said = samples.iter().filter(|sample| is_look(sample));
    let said = said.map(|sample| (sample.name.clone(), looking(sample)));
    let lines = SEEN
        .iter()
        .map(|(name, ends)| (*name, ends.map(str::to_owned)));
    compare(lines.collect(), said.collect());
}

/// Recorded requests that this app never makes.
const NOT_OURS: &[(&str, &str)] = &[
    (
        "cingulate-presence-v1/",
        "of other devices, and with another time. `phone-wire` compares the one of a phone",
    ),
    ("agent-dnd-v1/refused-unknown-scope", "a mistake on purpose"),
    ("ask-form-v1/", "only the answers were recorded"),
    (
        "notice-app-v1/notice-app.json#samples#11",
        "a mistake on purpose",
    ),
    (
        "rooms-operator-v1/lifecycle/committed-signal-agree.json",
        "it names no post",
    ),
    (
        "rooms-operator-v1/lifecycle/external-invitee",
        "a mistake on purpose",
    ),
    (
        "rooms-operator-v1/lifecycle/forged-creator",
        "a mistake on purpose",
    ),
    (
        "rooms-operator-v1/lifecycle/member-cap",
        "a mistake on purpose",
    ),
    (
        "rooms-operator-v1/lifecycle/refused-meeting",
        "this app makes no meetings",
    ),
    ("rooms-operator-v1/remove/person", "a mistake on purpose"),
    ("rooms-operator-v1/remove/self", "a mistake on purpose"),
];

#[test]
fn the_requests_are_the_recorded_ones() {
    let mut compared = 0;
    for sample in samples::all() {
        if is_look(&sample)
            || NOT_OURS
                .iter()
                .any(|(name, _)| sample.name.starts_with(name))
        {
            continue;
        }
        let mut phone = Phone::connected();
        match samples::owed(&sample.method, &sample.params) {
            Some(owed) => phone.event(Event::Owe(MAC, owed)),
            None => phone.event(Event::Tap(Command {
                id: CommandId(0xab),
                computer: MAC,
                given: Given::First,
                tap: samples::tap(&sample.method, &sample.params),
                until: None,
            })),
        };
        let (_, call, _) = phone.sent();
        assert_eq!(call.operation, sample.method, "{}", sample.name);
        let mut ours: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let mut theirs = sample.params.clone();
        let (ours, theirs) = (
            ours.as_object_mut().expect("an object"),
            theirs.as_object_mut().expect("an object"),
        );
        for name in ["sendId", "clientRequestId", "request_id"] {
            if sample.method == "rooms.dismiss_rejected" {
                // Here it names the post, and not this command.
                break;
            }
            if let Some(id) = ours.remove(name) {
                assert_eq!(id, "00000000000000ab");
                theirs.remove(name);
            }
        }
        for name in ["answeredAt", "at", "atMs"] {
            if let Some(at) = ours.remove(name) {
                assert_eq!(at, crate::support::REAL);
                // Some answers were recorded without it. It's still a part of the operation.
                theirs.remove(name);
            }
        }
        if sample.method == "runner_head.flush" {
            // This app always says which plan was on the screen, and when it's to be taken over.
            for name in ["pending_generation", "when"] {
                if !theirs.contains_key(name) {
                    assert!(ours.remove(name).is_some());
                }
            }
        }
        if !theirs.contains_key("expectedRevision") || theirs["expectedRevision"].is_null() {
            // This app always names the version that the person saw.
            ours.remove("expectedRevision");
            theirs.remove("expectedRevision");
        }
        if sample.name.ends_with("refused-zero.json")
            || sample
                .name
                .ends_with("rooms-dismiss-rejected-invalid-params.json")
        {
            continue;
        }
        if sample.method == "rooms.create" {
            // The default is said out loud, and the number of members isn't looked at by any computer any more.
            assert_eq!(ours.remove("join_policy"), Some("invite_only".into()));
            theirs.remove("join_policy");
            theirs.remove("member_cap");
        }
        assert_eq!(ours, theirs, "{}", sample.name);
        compared += 1;
    }
    assert!(compared > 70, "only {compared}");
}
