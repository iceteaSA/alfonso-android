use phone_hiring::{
    Action, Event, Field, InWorkspace, NewProject, NewWorkspace, Place, PlaceKind, ProjectAnswer,
    ProjectProblem, RegisterRequest, RegisterStatus,
};
use serde_json::{Value, json};

use crate::support::{Phone, at, opening, params};

fn draft(project: NewProject, workspace: NewWorkspace) -> Place {
    Place {
        kind: PlaceKind::New { project, workspace },
        name: "".into(),
        workspace: InWorkspace::Unknown,
        folders: Vec::new(),
        has_own_folder: true,
    }
}

fn starts() -> Phone {
    let place = draft(
        NewProject::LikeTheFonso,
        NewWorkspace::Named("Harbour".into()),
    );
    let mut phone = Phone::ready(opening(place));
    phone.types(Field::Name, "  Juniper  ");
    phone
}

fn register(phone: &mut Phone) -> RegisterRequest {
    phone.actions.clear();
    phone.does(Event::Hire {
        page: phone.hiring.page().number,
    });
    let [Action::Register(request)] = phone.actions.as_slice() else {
        panic!("one register: {:?}", phone.actions)
    };
    request.clone()
}

fn made() -> ProjectAnswer {
    ProjectAnswer::Made {
        project: "p-1".into(),
        workspace: "w-1".into(),
        name: Some("JUNIPER".into()),
    }
}

fn answer(phone: &mut Phone, request: &RegisterRequest, answer: ProjectAnswer, continues: bool) {
    phone.actions.clear();
    phone.does(Event::Registered {
        computer: request.computer.clone(),
        key: request.key.clone(),
        answer,
        continues,
    });
}

#[test]
fn register_and_hire_are_one_frozen_press() {
    let mut phone = starts();
    let place = phone.hiring.page().place.clone();
    let old = phone.hiring.save();
    let request = register(&mut phone);
    assert_eq!(
        serde_json::from_str::<Value>(&request.params).unwrap(),
        json!({
            "name": "Juniper", "roots": [], "workspace": { "name": "Harbour" }, "requestKey": request.key,
        })
    );
    assert_eq!(
        phone.hiring.page().register,
        Some(RegisterStatus::Making {
            with_workspace: true,
            retrying: false,
        })
    );
    phone
        .types(Field::Name, "Wren")
        .types(Field::Purpose, "Not on the page.");
    phone.does(Event::Place(at(place.unwrap(), "loft")));
    let other = RegisterRequest {
        computer: "key-of-loft".into(),
        ..request.clone()
    };
    answer(&mut phone, &other, made(), true);
    assert!(phone.actions.is_empty());
    answer(&mut phone, &request, made(), true);
    assert_eq!(
        phone.hiring.page().place.as_ref().unwrap().name.as_ref(),
        "JUNIPER"
    );
    let [Action::Hire(hire)] = phone.actions.as_slice() else {
        panic!("one hire")
    };
    let hire = hire.clone();
    let hire_key = phone.hiring.key().unwrap().to_owned();
    assert_eq!(params(&hire)["placement"], json!({"project_id":"p-1"}));
    assert_eq!(params(&hire)["name"], "Juniper");
    assert!(params(&hire)["purpose"].is_null());
    answer(&mut phone, &request, made(), true);
    assert!(phone.actions.is_empty());

    let mut restored = Phone::with(phone_hiring::Hiring::restore(&old).unwrap());
    restored.gets_everything();
    restored.does(Event::HiresAreKnown);
    assert_eq!(register(&mut restored), request);
    answer(&mut restored, &request, made(), true);
    let [Action::Hire(replay)] = restored.actions.as_slice() else {
        panic!("one replay")
    };
    assert_eq!(restored.hiring.key(), Some(hire_key.as_str()));
    assert_eq!(replay.params, hire.params);
}

#[test]
fn register_retry_replays_the_same_key_and_never_resumes_on_restore_by_itself() {
    let mut phone = starts();
    let request = register(&mut phone);
    answer(&mut phone, &request, ProjectAnswer::Unknown, true);
    assert_eq!(phone.hiring.page().register, Some(RegisterStatus::Unknown));
    assert!(phone.actions.is_empty());
    phone.does(Event::TryAgain);
    assert_eq!(phone.actions, [Action::Register(request.clone())]);

    let mut restored = Phone::with(phone_hiring::Hiring::restore(&phone.hiring.save()).unwrap());
    restored.gets_everything();
    restored.does(Event::HiresAreKnown);
    assert!(restored.actions.is_empty());
    assert_eq!(
        restored.hiring.page().register,
        Some(RegisterStatus::Unknown)
    );
    restored.does(Event::TryAgain);
    assert_eq!(restored.actions, [Action::Register(request.clone())]);
    answer(&mut restored, &request, made(), false);
    assert!(restored.actions.is_empty());
    let mut back = Phone::with(phone_hiring::Hiring::restore(&restored.hiring.save()).unwrap());
    back.gets_everything();
    back.does(Event::HiresAreKnown);
    let hire = back.presses().expect("only an explicit press hires now");
    assert_eq!(params(&hire)["placement"], json!({"project_id":"p-1"}));
}

#[test]
fn register_refusal_leaves_the_form_editable_and_the_key_reusable() {
    for problem in [
        ProjectProblem::ProjectTaken,
        ProjectProblem::WorkspaceTaken,
        ProjectProblem::InvalidName { workspace: true },
        ProjectProblem::NotVerified,
        ProjectProblem::NotSent,
        ProjectProblem::Refused {
            code: "store_error".into(),
            reasons: None,
        },
    ] {
        let mut phone = starts();
        let request = register(&mut phone);
        answer(
            &mut phone,
            &request,
            ProjectAnswer::NotMade(problem.clone()),
            true,
        );
        assert_eq!(
            phone.hiring.page().register,
            Some(RegisterStatus::Problem(problem))
        );
        assert!(phone.actions.is_empty());
        assert_eq!(register(&mut phone), request);
    }
}

#[test]
fn register_a_retry_that_could_not_leave_does_not_settle_the_first_send() {
    let mut phone = starts();
    let first = register(&mut phone);
    answer(&mut phone, &first, ProjectAnswer::Unknown, true);
    phone.does(Event::TryAgain);
    assert!(matches!(phone.actions.as_slice(), [Action::Register(retry)] if retry == &first));
    answer(
        &mut phone,
        &first,
        ProjectAnswer::NotMade(ProjectProblem::NotSent),
        true,
    );
    assert_eq!(phone.hiring.page().register, Some(RegisterStatus::Unknown));
    phone.does(Event::TryAgain);
    assert!(matches!(phone.actions.as_slice(), [Action::Register(retry)] if retry == &first));
}

#[test]
fn register_needs_both_recorded_id_fields() {
    let reply =
        br#"{"result":{"projectId":"p-1","workspaceId":"w-1","name":"JUNIPER","another":42}}"#;
    assert_eq!(ProjectAnswer::read(reply), made());
    for reply in [
        r#"{"projectId":"p-1"}"#,
        r#"{"projectId":"","workspaceId":"w-1"}"#,
        r#"{"project_id":"p-1","workspace_id":"w-1"}"#,
    ] {
        assert_eq!(
            ProjectAnswer::read(reply.as_bytes()),
            ProjectAnswer::Unknown
        );
    }
}

#[test]
fn register_refusal_reads_where_the_name_was_rejected() {
    let refused =
        |code: &str, detail: &str| ProjectAnswer::refused(code.into(), Some(detail.as_bytes()));
    for (code, detail, problem) in [
        (
            "name_taken",
            r#"{"project_id":"p-1"}"#,
            ProjectProblem::ProjectTaken,
        ),
        (
            "name_taken",
            r#"{"workspace_id":"w-1"}"#,
            ProjectProblem::WorkspaceTaken,
        ),
        (
            "invalid_name",
            r#"{"reason":"empty","field":"name"}"#,
            ProjectProblem::InvalidName { workspace: false },
        ),
        (
            "invalid_name",
            r#"{"reason":"too_long","field":"workspace"}"#,
            ProjectProblem::InvalidName { workspace: true },
        ),
        (
            "invalid_name",
            r#"{"reason":"characters"}"#,
            ProjectProblem::InvalidName { workspace: false },
        ),
        ("operator_declined", "{}", ProjectProblem::NotVerified),
        (
            "operator_presence_unavailable",
            "{}",
            ProjectProblem::NotVerified,
        ),
    ] {
        assert_eq!(refused(code, detail), ProjectAnswer::NotMade(problem));
    }
    for code in ["hub_write_unsettled", "hub_not_ready", "module_timeout"] {
        assert_eq!(refused(code, "{}"), ProjectAnswer::Unknown);
    }
    assert_eq!(
        refused("request_key_conflict", "null"),
        ProjectAnswer::NotMade(ProjectProblem::Refused {
            code: "request_key_conflict".into(),
            reasons: None,
        })
    );
}

#[test]
fn register_reads_all_recorded_registry_answers() {
    use ProjectAnswer::{Made, NotMade, Unknown};
    use ProjectProblem::{
        InvalidName, NotVerified, ProjectTaken, Refused, WorkspaceGone, WorkspaceTaken,
    };

    let fixture = include_str!("../../fixtures/projects-place-v1/phone-creation.json");
    let cases: Vec<Value> = serde_json::from_str(fixture).unwrap();
    let mut ran = 0;
    for row in cases {
        if row["request"]["method"] != "register" {
            continue;
        }
        ran += 1;
        let case = row["case"].as_str().unwrap();
        let reply = &row["reply"];
        let answer = match reply["code"].as_str() {
            Some(code) => {
                ProjectAnswer::refused(code.into(), Some(reply["detail"].to_string().as_bytes()))
            }
            None => ProjectAnswer::read(reply.to_string().as_bytes()),
        };
        let expected = match case {
            "project-existing-workspace" => Made {
                project: "pj-phone-existing".into(),
                workspace: "wk-phone-studio".into(),
                name: Some("Workspace project".into()),
            },
            "project-new-workspace" | "project-replay" => Made {
                project: "pj-phone-both".into(),
                workspace: "wk-phone-home".into(),
                name: Some("Garden".into()),
            },
            "project-no-workspace" => Unknown,
            "roots" => NotMade(Refused {
                code: "write_not_permitted".into(),
                reasons: None,
            }),
            "empty" => NotMade(InvalidName { workspace: false }),
            "invisible" => NotMade(InvalidName { workspace: true }),
            "project-name-taken" => NotMade(ProjectTaken),
            "workspace-name-taken" => NotMade(WorkspaceTaken),
            "workspace-gone" => NotMade(WorkspaceGone),
            "both-workspace-fields" => NotMade(Refused {
                code: "invalid_params".into(),
                reasons: None,
            }),
            "declined" | "unavailable" => NotMade(NotVerified),
            _ => panic!("a new register case needs an expectation: {case}"),
        };
        assert_eq!(answer, expected, "{case}");
    }
    assert_eq!(ran, 13);
}

#[test]
fn register_name_taken_goes_away_when_the_fonso_gets_a_different_name() {
    let mut phone = starts();
    let old = register(&mut phone);
    answer(
        &mut phone,
        &old,
        ProjectAnswer::NotMade(ProjectProblem::ProjectTaken),
        true,
    );
    phone.types(Field::Name, "Wren");
    assert_eq!(phone.hiring.page().register, None);
    let new = register(&mut phone);
    assert_ne!(old.key, new.key);
    assert_eq!(
        serde_json::from_str::<Value>(&new.params).unwrap()["name"],
        "Wren"
    );
}
