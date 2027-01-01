//! What can be picked, over several computers.

use phone_hiring::{
    Around, ComputerThere, InWorkspace, Inventory, Machine, Member, PlaceKind, Places,
    ProjectThere, WorkspaceThere, places, read_elsewhere, read_inventory,
};
use serde_json::{Value, json};

use crate::support::{APP, asker, bytes, named, sample, samples};

fn member(id: &str, project: Option<&str>, leads: Option<&str>) -> Member {
    Member {
        fonso: id.into(),
        project: project.map(Into::into),
        project_name: None,
        folders: project
            .map(|id| format!("/work/{id}").into())
            .into_iter()
            .collect(),
        workspace: None,
        leads: leads.map(Into::into),
        workspace_name: None,
        is_under_another: false,
        has_a_seat: leads.is_some(),
    }
}

fn workspace(is_allowed: bool, folder: Option<&str>) -> WorkspaceThere {
    WorkspaceThere {
        id: "w-harbour".into(),
        name: Some("Harbour".into()),
        folder: folder.map(Into::into),
        is_allowed,
    }
}

fn walk() -> ProjectThere {
    ProjectThere {
        id: "p-walk".into(),
        name: "Harbour walk".into(),
        workspace: Some("w-harbour".into()),
        folders: Some(vec!["/work/p-walk".into()]),
    }
}

fn computer(name: &str) -> ComputerThere {
    ComputerThere {
        key: format!("key-of-{name}").into(),
        name: named(name),
        machine: Some(format!("machine-{name}")),
        answers: true,
        can_hire: true,
        members: Vec::new(),
        inventory: Some(Inventory {
            workspaces: vec![workspace(true, Some("/work"))],
            projects: vec![walk()],
        }),
        elsewhere: None,
    }
}

/// Juniper leads the project on studio, and Tally the workspace.
fn around() -> Around {
    let mut studio = computer("studio");
    studio.members = vec![
        member("juniper", Some("p-walk"), None),
        Member {
            is_under_another: true,
            ..member("wren", Some("p-walk"), None)
        },
        member("tally", None, Some("w-harbour")),
    ];
    let fonsos = [("juniper", "Juniper"), ("tally", "Tally"), ("wren", "Wren")];
    let fonsos = fonsos.map(|(id, name)| (id.into(), asker(id, name)));
    Around {
        computers: vec![studio],
        holders: ["juniper", "tally", "wren"]
            .map(|id| (id.into(), "key-of-studio".into()))
            .into(),
        fonsos: fonsos.into(),
        led: Default::default(),
    }
}

/// Each project and workspace in short: its name, who leads it, and the computers that can hire there.
fn short(places: &Places) -> Vec<String> {
    let on = |offers: &[phone_hiring::Offer]| {
        let on: Vec<_> = offers.iter().map(|its| &*its.computer_name.name).collect();
        on.join(", ")
    };
    let projects = places.projects.iter().map(|its| {
        let place = its.first().expect("never none");
        let PlaceKind::Project { head, .. } = &place.kind else {
            panic!("a project");
        };
        let head = head.as_ref().and_then(|head| head.name.as_deref());
        format!(
            "{} under {} on {}",
            place.name,
            head.unwrap_or("nobody"),
            on(&its.offers)
        )
    });
    let workspaces = places.workspaces.iter().map(|its| {
        let heads = its
            .offers
            .first()
            .map_or(0, |offer| match &offer.place.kind {
                PlaceKind::Workspace { heads, .. } => heads.len(),
                PlaceKind::Project { .. } | PlaceKind::New { .. } => panic!("a workspace"),
            });
        format!("{} beside {heads} on {}", its.name, on(&its.offers))
    });
    projects.chain(workspaces).collect()
}

fn inventory(around: &mut Around, at: usize) -> &mut Inventory {
    around.computers[at].inventory.as_mut().expect("one")
}

#[test]
fn a_project_stands_at_its_heads_computer_and_a_workspace_wherever_its_folder_is_allowed() {
    let mut around = around();
    assert_eq!(
        short(&places(&around)),
        [
            "Harbour walk under Juniper on studio",
            "Harbour beside 1 on studio"
        ]
    );
    // Juniper was on the other computer until a moment ago, and that one still lists her.
    let mut attic = computer("attic");
    attic.members = vec![member("juniper", Some("p-walk"), None)];
    around.computers.insert(0, attic);
    assert_eq!(
        short(&places(&around)),
        [
            "Harbour walk under Juniper on studio",
            "Harbour beside 0 on attic, studio"
        ]
    );
    // While she's moving, nobody can hire under her, and nobody can take her place either.
    around.holders.remove(&"juniper".into());
    assert_eq!(
        short(&places(&around)),
        ["Harbour beside 0 on attic, studio"]
    );
}

#[test]
fn a_project_without_a_head_stands_at_each_computer_that_has_it() {
    let mut around = around();
    around.computers[0].members.clear();
    around.computers.push(computer("attic"));
    assert_eq!(
        short(&places(&around))[0],
        "Harbour walk under nobody on attic, studio"
    );
    let place = places(&around).projects[0].offers[0].place.clone();
    assert_eq!(place.folders, ["/work/p-walk".into()]);
    assert_eq!(
        place.workspace,
        InWorkspace::In {
            id: "w-harbour".into(),
            name: "Harbour".into()
        }
    );
    assert!(!place.has_own_folder);

    // One that only knows of it would refuse the hire, because the project's folder isn't there.
    inventory(&mut around, 1).projects[0].folders = Some(Vec::new());
    assert_eq!(
        short(&places(&around))[0],
        "Harbour walk under nobody on studio"
    );
    // A project without a folder needs none.
    inventory(&mut around, 0).projects[0].folders = Some(Vec::new());
    assert_eq!(
        short(&places(&around))[0],
        "Harbour walk under nobody on attic, studio"
    );
    assert!(places(&around).projects[0].offers[0].place.has_own_folder);
    // Unless a computer that isn't paired has its folder.
    around.computers[0].elsewhere = Some(phone_hiring::Elsewhere {
        projects: vec![(
            "p-walk".into(),
            vec![Machine {
                id: "machine-boat".into(),
                name: None,
            }],
        )],
        workspaces: Vec::new(),
    });
    assert!(places(&around).projects.is_empty());
}

/// The computer of its head is off, or was never paired. Another one that has the project, too, would refuse a first Fonso.
#[test]
fn a_project_that_somebody_leads_elsewhere_isnt_without_a_head() {
    let mut around = around();
    let mut attic = computer("attic");
    attic.members = Vec::new();
    around.computers.push(attic);
    around.computers[0].answers = false;
    assert_eq!(short(&places(&around)), ["Harbour beside 0 on attic"]);
    around.computers.remove(0);
    around.led = ["p-walk".into()].into();
    assert_eq!(short(&places(&around)), ["Harbour beside 0 on attic"]);
}

#[test]
fn a_workspace_without_an_allowed_folder_is_there_and_gets_no_head() {
    let mut around = around();
    around.computers.push(computer("attic"));
    inventory(&mut around, 0).workspaces = vec![workspace(false, Some("/work"))];
    assert_eq!(short(&places(&around))[1..], ["Harbour beside 0 on attic"]);
    inventory(&mut around, 1).workspaces = vec![workspace(true, None)];
    assert_eq!(short(&places(&around))[1..], ["Harbour beside 0 on "]);
}

#[test]
fn a_computer_that_is_away_or_lets_nobody_hire_offers_no_place() {
    let mut around = around();
    around.computers[0].answers = false;
    assert_eq!(places(&around), Places::default());
    around.computers[0].answers = true;
    around.computers[0].can_hire = false;
    assert_eq!(places(&around), Places::default());
}

#[test]
fn a_project_says_its_workspace_as_far_as_somebody_knows_it() {
    let mut around = around();
    let of = |around: &Around| {
        let place = places(around).projects[0].offers[0].place.clone();
        place.workspace
    };
    inventory(&mut around, 0).projects[0].workspace = None;
    assert_eq!(of(&around), InWorkspace::Nowhere);
    // The list of the Fonsos knows more.
    around.computers[0].members[0].workspace = Some(("w-bay".into(), Some("Bay".into())));
    let bay = InWorkspace::In {
        id: "w-bay".into(),
        name: "Bay".into(),
    };
    assert_eq!(of(&around), bay);
    around.computers[0].members[0].workspace = Some(("w-bay".into(), None));
    assert_eq!(
        of(&around),
        InWorkspace::Unknown,
        "it has one without a name"
    );
}

#[test]
fn the_recorded_list_of_computers_is_read() {
    for file in ["fleet.json", "fleet-v1.1.json"] {
        let path = format!(
            "{}/fixtures/project-computers-v1/{file}",
            env!("CARGO_MANIFEST_DIR")
        );
        let whole: Value =
            serde_json::from_slice(&std::fs::read(path).expect("it's there")).expect("JSON");
        let read = read_elsewhere(&bytes(&whole[0]["reply"])).expect("it's one");
        let names = |machines: &[Machine]| -> Vec<Option<String>> {
            machines
                .iter()
                .map(|it| it.name.as_deref().map(Into::into))
                .collect()
        };
        assert_eq!(read.projects[0].0, "pj-field");
        assert_eq!(
            names(&read.projects[0].1),
            [Some("Studio Mac".into()), None]
        );
        assert_eq!(read.workspaces.len(), 2);
    }
    for file in [
        "old-member",
        "old-member-v1.1",
        "sharing-disabled",
        "sharing-disabled-v1.1",
    ] {
        let path = format!(
            "{}/fixtures/project-computers-v1/{file}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let whole: Value =
            serde_json::from_slice(&std::fs::read(path).expect("it's there")).expect("JSON");
        let read = read_elsewhere(&bytes(&whole[0]["reply"])).expect("it's one");
        assert_eq!(
            read.projects.len(),
            usize::from(file.starts_with("sharing"))
        );
    }
    assert_eq!(read_elsewhere(b"{\"code\":\"unknown_method\"}"), None);
}

/// Both ways to write a member are taken.
#[test]
fn an_inventory_is_read_with_either_kind_of_names() {
    let one = json!({ "result": {
        "workspaces": [{ "workspace_id": "w", "name": "Harbour", "root": "/work", "approval": { "state": "approved" } }],
        "projects": [
            { "project_id": "p", "name": "Harbour walk", "workspace_id": "w", "roots": ["/work/walk"] },
            { "project_id": "q" },
        ],
    } });
    let other = json!({
        "workspaces": [{ "workspaceId": "w", "name": "Harbour", "root": "/work", "approval": { "state": "approved" } }],
        "projects": [{ "projectId": "p", "name": "Harbour walk", "workspaceId": "w", "roots": ["/work/walk"] }],
    });
    let read = read_inventory(&bytes(&one)).expect("it's one");
    assert_eq!(read_inventory(&bytes(&other)), Some(read.clone()));
    let expected = ProjectThere {
        id: "p".into(),
        workspace: Some("w".into()),
        folders: Some(vec!["/work/walk".into()]),
        ..walk()
    };
    assert_eq!(read.projects, [expected]);
    let bare =
        json!({ "workspaces": [], "projects": [{ "projectId": "p", "name": "Harbour walk" }] });
    let read_bare = read_inventory(&bytes(&bare)).expect("it's one");
    assert_eq!(
        (
            &read_bare.projects[0].workspace,
            &read_bare.projects[0].folders
        ),
        (&None, &None)
    );
    assert!(read.workspaces[0].is_allowed);
    assert_eq!(read_inventory(b"{}"), None);
}

/// The Fonsos of the recorded computer: one leads a workspace, one a project, and the others were hired under that one.
#[test]
fn the_recorded_fonsos_make_a_place_each() {
    assert!(samples(APP).contains_key("fleet-hired-agents"));
    let whole = sample(APP, "fleet-hired-agents");
    let fleet = phone_wire::read_fleet_status(&bytes(&whole["reply"])).expect("a fleet");
    let phone_wire::Conditional::Full(fleet) = fleet else {
        panic!("it's whole");
    };
    let fleet = phone_wire::FleetList::from(fleet);
    let members: Vec<_> = fleet.rows().values().map(|row| Member::of(row)).collect();
    let mut studio = computer("studio");
    studio.members = members;
    studio.inventory = Some(Inventory {
        workspaces: vec![WorkspaceThere {
            id: "workspace-ocean".into(),
            name: None,
            folder: Some("/work".into()),
            is_allowed: true,
        }],
        projects: vec![ProjectThere {
            id: "project-reef".into(),
            ..walk()
        }],
    });
    let fonsos = [("agent_00000002", "Juniper"), ("agent_00000003", "Tally")];
    let around = Around {
        holders: fonsos.map(|(id, _)| (id.into(), studio.key.clone())).into(),
        fonsos: fonsos.map(|(id, name)| (id.into(), asker(id, name))).into(),
        computers: vec![studio],
        led: Default::default(),
    };
    // The name of the workspace comes from the Fonso that leads it.
    assert_eq!(
        short(&places(&around)),
        [
            "Harbour walk under Juniper on studio",
            "Ocean Lab beside 1 on studio"
        ]
    );
    assert_eq!(
        places(&around).projects[0].offers[0].place.folders,
        ["/work/hire-app/project".into()]
    );
}
