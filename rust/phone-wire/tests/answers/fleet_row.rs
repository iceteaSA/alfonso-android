use phone_wire::{
    Activity, ApplyMode, Conditional, FleetList, FleetRow, Held, HeldState, HoldHolder, HoldLayer,
    LastTurnFailed, PlanApplies, ReleaseReason, RowGroup, RunningWork, Seat, SwitchState,
    read_fleet_status,
};
use serde_json::{Value, json as value};

use std::path::Path;

use super::{bytes, json, sample};

/// The list that a whole answer makes.
pub fn whole(answer: &Value) -> FleetList {
    match read_fleet_status(&bytes(answer)).unwrap() {
        Conditional::Full(full) => full.into(),
        Conditional::Unchanged => panic!("a whole answer"),
    }
}

/// The list that a whole answer with these rows makes.
pub fn rows(agents: Value) -> FleetList {
    whole(&value!({ "agents": agents, "token": "t:1", "unchanged": false }))
}

/// A row with nothing but what every row has, and `more`.
fn row(more: Value) -> FleetRow {
    let mut row = value!({ "agentId": "agent_a", "activity": "unknown" });
    row.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    let list = rows(value!([row]));
    assert!(list.unreadable().is_empty(), "{:?}", list.unreadable());
    FleetRow::clone(&list.rows()["agent_a"])
}

fn fleet() -> Value {
    json(sample!("fleet-two-call-v3/core-served.json"))["full"]["result"].clone()
}

#[test]
fn a_row_keeps_not_known_apart_from_none() {
    let list = whole(&fleet());
    assert_eq!(list.rows().len(), 4);
    assert_eq!(list.unread_notices(), Some(0));
    let lone = &list.rows()["agent_0000000000000001"];
    assert_eq!(
        (&lone.residence, &lone.activity),
        (&None, &Activity::Unknown)
    );
    assert_eq!(lone.pending_ask_count, None, "not known is not zero");
    let busy = &list.rows()["agent_0000000000000003"];
    assert_eq!(busy.activity, Activity::Busy);
    assert_eq!(busy.activity_at_ms, Some(12000));
    assert_eq!(busy.pending_ask_count, Some(1));
    let session = busy.residence.as_ref().unwrap();
    assert_eq!(
        (session.harness.as_str(), session.session.as_deref()),
        ("opencode", Some("session-current"))
    );
    assert_eq!(busy.project.as_ref().unwrap().id, "project-team");
    let board = list.rows()["agent_0000000000000004"]
        .board
        .as_ref()
        .unwrap();
    assert_eq!(
        (&board.status_text, board.lanes.as_deref()),
        (&None, Some(&[][..]))
    );
}

#[test]
fn a_row_sums_up_its_lanes_and_its_running_work() {
    let list = whole(&fleet());
    let busy = &list.rows()["agent_0000000000000003"];
    let board = busy.board.as_ref().unwrap();
    assert_eq!(board.status_state.as_deref(), Some("focused"));
    let [lane] = board.lanes.as_deref().unwrap() else {
        panic!("one lane")
    };
    assert_eq!((lane.blocked, lane.on_user), (3, 2));
    assert_eq!(
        busy.work,
        Some(RunningWork {
            masons: 1,
            sidekicks: 2,
            consults: 1,
            campaigns: 0
        })
    );
}

#[test]
fn an_answer_that_nothing_changed_is_not_an_empty_fleet() {
    let unchanged =
        json(sample!("fleet-two-call-v3/core-served.json"))["unchanged"]["result"].clone();
    assert!(matches!(
        read_fleet_status(&bytes(&unchanged)),
        Ok(Conditional::Unchanged)
    ));
    assert!(read_fleet_status(br#"{"token":"t:1","unchanged":false}"#).is_err());
    let Ok(Conditional::Full(full)) = read_fleet_status(&bytes(&fleet())) else {
        panic!("a whole answer")
    };
    assert_eq!(full.token.as_deref(), Some("8480e91c334bbd83:1"));
}

#[test]
fn a_computer_says_which_parts_it_could_not_read() {
    let list = whole(&json(sample!(
        "fleet-status-v1/response.degraded-head.json"
    )));
    let degraded = &list.rows()["agent-a"];
    assert_eq!(
        degraded.unavailable_groups,
        [RowGroup::Board, RowGroup::Asks]
    );
    assert_eq!((&degraded.board, degraded.pending_ask_count), (&None, None));
    let healthy = &list.rows()["agent-b"];
    assert_eq!(healthy.unavailable_groups, []);
    assert_eq!(healthy.pending_ask_count, Some(1));
}

#[test]
fn holds_name_who_set_them_and_when_they_end() {
    let list = whole(&json(sample!(
        "fleet-status-v1/response.dnd-three-layers-active.json"
    )));
    let holds: Vec<_> = list.rows()["agent_*"]
        .holds
        .iter()
        .map(|hold| (hold.layer.clone(), hold.until_ms))
        .collect();
    assert_eq!(
        holds,
        [
            (HoldLayer::UserFleet, Some(1_700_000_060_000)),
            (HoldLayer::UserAgent, Some(1_700_000_120_000)),
            (HoldLayer::AgentSelf, Some(1_700_000_180_000)),
        ]
    );
    let endless = whole(&json(sample!("agent-dnd-v1/fleet-user-layers-indefinite.json"))["result"]);
    let holds = &endless.rows()["agent_*"].holds;
    assert_eq!(holds.len(), 2);
    assert!(holds.iter().all(|hold| hold.until_ms.is_none()));
}

/// The person's own hold has no end, on the layer and on the claim. The Fonso must still be in the list.
#[test]
fn a_hold_without_an_end_keeps_the_row_readable() {
    let row = row(value!({"dnd_layers": [{
        "layer": "move_hold",
        "held_by": [
            {"claim": "person"},
            {"claim": "restart", "until_ms": 1_700_000_060_000_i64},
            {"claim": "a_later_kind"},
        ],
    }]}));
    let [hold] = &row.holds[..] else {
        panic!("one hold")
    };
    assert_eq!((&hold.layer, hold.until_ms), (&HoldLayer::MoveHold, None));
    let claims: Vec<_> = hold
        .held_by
        .iter()
        .map(|held| (held.claim.clone(), held.until_ms))
        .collect();
    assert_eq!(
        claims,
        [
            (HoldHolder::Person, None),
            (HoldHolder::Restart, Some(1_700_000_060_000)),
            (HoldHolder::Other("a_later_kind".into()), None),
        ]
    );
}

#[test]
fn a_waiting_plan_says_when_it_is_taken_over() {
    for (sample, pending, mode, applies, internal) in [
        (
            sample!("fleet-status-v1/response.pending-plan-idle-apply-now.json"),
            2,
            ApplyMode::Now,
            PlanApplies::NextRun,
            false,
        ),
        (
            sample!("fleet-status-v1/response.pending-plan-internal-only.json"),
            1,
            ApplyMode::FreePoints,
            PlanApplies::Rebuild,
            true,
        ),
        (
            sample!("fleet-status-v1/response.pending-plan-model-visible.json"),
            1,
            ApplyMode::FreePoints,
            PlanApplies::Rebuild,
            false,
        ),
        (
            sample!("fleet-status-v1/response.pending-plan-next-view-fallback.json"),
            1,
            ApplyMode::NextRun,
            PlanApplies::NextRun,
            false,
        ),
    ] {
        let list = whole(&json(sample));
        let plan = list.rows()["switch-app-head"].plan.clone().unwrap();
        assert_eq!(plan.pending, pending);
        assert_eq!(plan.pending_generation, Some(pending));
        assert_eq!(plan.apply_mode, Some(mode));
        assert_eq!(plan.applies, Some(applies));
        assert_eq!(plan.internal_only, Some(internal));
        assert_eq!(plan.since_ms, Some(1_700_000_000_000));
    }
}

#[test]
fn a_row_names_whom_the_fonso_reports_to_and_where_it_sits() {
    let list = whole(&json(sample!(
        "fleet-status-v1/response.reporting-tree.json"
    )));
    let head = &list.rows()["agent_00000003"];
    assert_eq!(head.seat, Some(Seat::WorkspaceHead));
    assert_eq!(
        head.workspace.as_ref().unwrap().name.as_deref(),
        Some("Ocean Lab")
    );
    let link = head.reports_to.as_ref().unwrap();
    assert_eq!(
        (link.agent_id.as_str(), link.name.as_str()),
        ("agent_00000002", "parent")
    );
    assert_eq!(head.reports, None);
    let hired = &list.rows()["agent_00000006"];
    assert_eq!(hired.supervisor_agent_id.as_deref(), Some("agent_00000005"));
    assert_eq!((&hired.reports_to, &hired.seat), (&None, &None));
}

#[test]
fn a_row_names_an_open_move_to_another_harness() {
    let answer = json(sample!("harness-switch-app-v1/fleet-status.json"))["replies"][0].clone();
    let list = whole(&answer);
    let switch = list.rows()["switch-app-head"].switch.as_ref().unwrap();
    assert_eq!(switch.state, SwitchState::Running);
    assert_eq!(switch.to_harness, "claude-code");
}

#[test]
fn a_release_says_why_and_who_holds_the_fonso_now() {
    let release = |sample| {
        let list = rows(value!([json(sample)["row"]]));
        let row = &list.rows()["agent_00000001"];
        (row.residence.is_some(), row.released_here.clone())
    };
    let (resident, released) = release(sample!("session-ended-v1/fleet-held-elsewhere.json"));
    let released = released.unwrap();
    assert!(!resident);
    assert_eq!(released.at_ms, 1_700_000_000_100);
    assert!(!released.end_confirmed);
    assert_eq!(released.reason, ReleaseReason::HeldElsewhere);
    assert_eq!(
        released.holder_box.as_deref(),
        Some("22222222222222222222222222222222")
    );
    assert_eq!(
        release(sample!("session-ended-v1/fleet-live-again.json")),
        (true, None)
    );
}

#[test]
fn a_release_needs_its_time_its_confirmation_and_its_reason() {
    let good = value!({"atMs": 42, "endConfirmed": true, "reason": "moved"});
    let read = |release: Value| row(value!({ "releasedHere": release }));
    assert_eq!(
        read(good.clone()).released_here.unwrap().reason,
        ReleaseReason::Moved
    );
    for field in ["atMs", "endConfirmed", "reason"] {
        let mut broken = good.clone();
        broken.as_object_mut().unwrap().remove(field);
        let row = read(broken);
        assert_eq!(row.released_here, None, "{field}");
        assert_eq!(row.left_out, ["releasedHere"], "{field}");
    }
    // Neither the record nor its detail may be a list that happens to have the right values in the right order.
    let mut detail = good.clone();
    detail["detail"] = value!([]);
    for broken in [value!([42, true, "moved"]), detail] {
        assert_eq!(read(broken).left_out, ["releasedHere"]);
    }
    let mut more = good;
    more["detail"] = value!({"extra": {"nested": true}});
    assert_eq!(read(more.clone()).released_here.unwrap().holder_box, None);
    more["detail"]["holderBox"] = value!("computer-b");
    assert_eq!(
        read(more).released_here.unwrap().holder_box.as_deref(),
        Some("computer-b")
    );
}

/// What only adds to a row never costs the row, and the row says that it was there.
#[test]
fn broken_extras_are_left_out_and_named() {
    let mut answer = fleet();
    let row = &mut answer["agents"][1];
    let lane = row["board"]["lanes"][0].clone();
    row["board"]["lanes"] = value!([{ "title": 7 }, lane]);
    row["work"] = value!({ "masons": "many" });
    row["project"] = value!({ "name": "no id" });
    row["plan"] = value!({ "pending": -1 });
    row["reports"] = value!([{ "name": "no id" }]);
    row["switch"] = value!("running");
    let list = whole(&answer);
    let row = &list.rows()["agent_0000000000000003"];
    assert_eq!(row.board.as_ref().unwrap().lanes.as_ref().unwrap().len(), 1);
    assert_eq!((&row.work, &row.project, &row.plan), (&None, &None, &None));
    assert_eq!((&row.reports, &row.switch), (&None, &None));
    assert_eq!(row.activity, Activity::Busy);
    let mut left_out = row.left_out.clone();
    left_out.sort_unstable();
    assert_eq!(
        left_out,
        [
            "board.lanes",
            "plan",
            "project",
            "reports",
            "switch",
            "work"
        ]
    );
}

#[test]
fn a_broken_row_is_returned_beside_the_others() {
    for (field, broken) in [
        ("activity", value!(7)),
        ("pendingAskCount", value!("three")),
        ("board", value!([])),
        ("dnd_layers", value!([{}])),
    ] {
        let mut answer = fleet();
        answer["agents"][1][field] = broken;
        let list = whole(&answer);
        assert_eq!(list.rows().len(), 3, "{field}");
        let unreadable = &list.unreadable()["agent_0000000000000003"];
        assert_eq!(
            unreadable.agent_id.as_deref(),
            Some("agent_0000000000000003")
        );
        assert!(
            unreadable.reason.starts_with(field),
            "{}",
            unreadable.reason
        );
    }
}

#[test]
fn a_row_that_names_no_fonso_is_returned_too() {
    let answer =
        value!({"agents": [{"activity": "idle"}, 7, {"agentId": "agent_a", "activity": "idle"}]});
    let Ok(Conditional::Full(full)) = read_fleet_status(&bytes(&answer)) else {
        panic!("a whole answer")
    };
    let mut list = FleetList::default();
    let changes = list.replace(full);
    assert_eq!(changes.agents, ["agent_a"]);
    assert_eq!(changes.nameless.len(), 2);
    assert_eq!(changes.nameless[0].raw.get(), r#"{"activity":"idle"}"#);
}

#[test]
fn unknown_words_are_kept() {
    let row = row(value!({
        "activity": "dreaming",
        "unavailableGroups": ["weather"],
        "dnd_layers": [{"layer": "moon"}],
        "seat": "later_seat",
        "workspace": {"id": "ws-a"},
        "releasedHere": {"atMs": 1, "endConfirmed": true, "reason": "something_new"},
        "switch": {"switchId": "s", "state": "resting", "to": {"harness": "h"}},
        "plan": {"pending": 1, "applies": "someday", "apply_mode": "at_noon"},
    }));
    assert_eq!(row.activity, Activity::Other("dreaming".into()));
    assert_eq!(row.unavailable_groups, [RowGroup::Other("weather".into())]);
    assert_eq!(row.holds[0].layer, HoldLayer::Other("moon".into()));
    assert_eq!(row.seat, Some(Seat::Other("later_seat".into())));
    assert_eq!(row.workspace.unwrap().name, None);
    assert_eq!(
        row.released_here.unwrap().reason,
        ReleaseReason::Other("something_new".into())
    );
    assert_eq!(
        row.switch.unwrap().state,
        SwitchState::Other("resting".into())
    );
    let plan = row.plan.unwrap();
    assert_eq!(plan.applies, Some(PlanApplies::Other("someday".into())));
    assert_eq!(plan.apply_mode, Some(ApplyMode::Other("at_noon".into())));
}

#[test]
fn a_project_names_the_folder_the_fonso_works_in() {
    let folder = |project: Value| {
        row(value!({ "project": project }))
            .project
            .expect("a project")
            .folder
    };
    let both = value!({"id": "p", "working_root": "/work/reef/tools", "roots": ["/work/reef"]});
    assert_eq!(folder(both).as_deref(), Some("/work/reef/tools"));
    let roots = value!({"id": "p", "roots": ["", "/work/reef", "/work/sea"]});
    assert_eq!(folder(roots).as_deref(), Some("/work/reef"));
    assert_eq!(folder(value!({"id": "p"})), None);
}

#[test]
fn a_restored_chat_and_a_failed_first_start_have_distinct_causes() {
    let samples = json(sample!("not-confirmed-here-0111/samples.json"));
    for (case, expected) in [
        ("computer-replaced", Some("computer_replaced")),
        ("chat-missing", Some("restored_chat_missing")),
        ("residence-pending", Some("residence_pending")),
        ("works-again", None),
        ("first-start-failed", None),
    ] {
        let detail = &samples[format!("details-{case}")];
        let id = detail["request"]["params"]["agentId"].as_str().unwrap();
        let list = whole(&samples[format!("fleet-{case}")]["reply"]["result"]);
        let held = list.rows()[id].held.as_ref();
        if case == "chat-missing" {
            let row = &list.rows()[id];
            assert!(row.residence.is_none());
            assert!(row.released_here.as_ref().unwrap().end_confirmed);
            assert_eq!(detail["reply"]["result"]["status"]["retrying"], false);
        }
        assert_eq!(held.is_some(), case != "works-again");
        assert_eq!(held.and_then(|it| it.admission_reason.as_deref()), expected);
        if let Some(held) = held {
            assert_eq!(held.code, detail["reply"]["result"]["status"]["code"]);
        }
    }
}

#[test]
fn a_fonso_that_waits_for_a_permission_says_so_until_it_has_it() {
    let samples = json(sample!("held-for-module-v1/samples.json"));
    let row = |name: &str| {
        let list = whole(&samples[name]["reply"]["result"]);
        FleetRow::clone(list.rows().values().next().expect("a Fonso"))
    };
    let waits = Held {
        admission_reason: None,
        state: HeldState::Waiting,
        code: "waiting_for_permission".to_owned(),
        text: "This Fonso needs key-guard in its chat. Allow it on the card in Approvals."
            .to_owned(),
        card_id: Some("el_00000000000000000001".to_owned()),
    };
    assert_eq!(row("fleet-waiting-for-permission").held, Some(waits));
    let refused = row("fleet-not-allowed").held.expect("it still waits");
    assert_eq!((&*refused.code, refused.card_id), ("not_allowed", None));
    assert_eq!(row("fleet-runs-again").held, None);

    // A reason that can't be read costs nothing but itself.
    let strange = self::row(value!({ "status": {"state": 7} }));
    assert_eq!((strange.held, strange.left_out), (None, vec!["status"]));
}

#[test]
fn a_failed_turn_stays_on_the_row_until_one_ends_well() {
    let failed = whole(&json(sample!(
        "fleet-status-v1/response.last-turn-failed.json"
    )));
    let why = LastTurnFailed {
        at_ms: 1_700_000_000_000,
        in_a_row: 1,
        code: Some("model_error".to_owned()),
        message: Some("Fixture error".to_owned()),
    };
    assert_eq!(failed.rows()["agent-a"].last_turn_failed, Some(why));
    let recovered = whole(&json(sample!(
        "fleet-status-v1/response.last-turn-recovered.json"
    )));
    assert_eq!(recovered.rows()["agent-a"].last_turn_failed, None);

    // The words of a provider can be missing, and that it has failed counts all the same.
    let bare = row(value!({ "last_turn_failed": {"at_ms": 5, "in_a_row": 3} }));
    assert_eq!(bare.last_turn_failed.map(|its| its.in_a_row), Some(3));
}

#[test]
fn every_recorded_status_is_read_whole() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/fleet-status-v1");
    let mut count = 0;
    for file in std::fs::read_dir(folder).expect("the folder") {
        let path = file.expect("a file").path();
        let text = std::fs::read_to_string(&path).expect("a text");
        let recorded = json(&text);
        let answer = recorded.get("result").unwrap_or(&recorded);
        let list = whole(answer);
        assert!(
            list.unreadable().is_empty(),
            "{path:?}: {:?}",
            list.unreadable()
        );
        count += 1;
    }
    assert!(count >= 15, "{count}");
}

/// A chat that was brought in from another program can't use its model here, and then it's started once more with another one.
#[test]
fn an_import_that_stopped_or_starts_again_says_so() {
    let of_import = value!({"importId": "import-04", "rowId": "row-02"});
    let stopped = value!({"state": "failed", "code": "invalid_params", "retrying": false,
        "text": "The chat's program can't use the chat's model here.",
        "causes": [{"code": "import_model_not_usable", "group": "limit", "values": {"model": {"id": "claude"}}}],
        "import": of_import});
    let again = value!({"state": "waiting", "text": "Its imported chat is being started again.", "import": of_import});
    for (status, state, code) in [
        (stopped, HeldState::Failed, "invalid_params"),
        (again, HeldState::Waiting, ""),
    ] {
        let text = status["text"].as_str().unwrap().to_owned();
        let expected = Held {
            admission_reason: None,
            state,
            code: code.to_owned(),
            text,
            card_id: None,
        };
        assert_eq!(row(value!({ "status": status })).held, Some(expected));
    }
}
