use phone_all::{Input, Makeup, OnMakeup, Open, OpenMakeup, Page};
use phone_makeup::{Tab, Tap};

use super::*;

#[test]
fn makeup_shows_the_count_of_plugins_turned_off_elsewhere_through_the_core() {
    let (mut scene, page) = opens_plugins(json!({"plugins": [
        {"package": "@example/mail", "title": "Mail", "state": "granted", "permission_id": "p1", "shared": true},
        {"package": "@example/maps", "title": "Maps", "state": "granted", "permission_id": "p2", "shared": true},
    ]}));
    for (count, name) in [(1, "mail"), (2, "maps")] {
        turns_off(&mut scene, page, name);
        let Page::Makeup(shown) = &scene.registered_pages[Makeup::NAME] else {
            panic!("the makeup page")
        };
        let bar = shown.bar.as_ref().unwrap();
        assert_eq!(bar.ends_elsewhere, count);
    }
}

fn opens_plugins(plugins: Value) -> (Scene, PageNumber) {
    let mut scene = Scene::with_a_fonso();
    scene.registered = || {
        phone_all::all()
            .into_iter()
            .filter(|feature| feature.name == Makeup::NAME)
            .collect()
    };
    let mut truth = Truth::default();
    let fonso = truth.hire(0);
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    scene.begins(Some((truth, computers)));
    let session = SessionId(scene.session(0));
    scene.says(Report::Offers(
        session,
        Announced {
            offers: Offers::new(
                [
                    ("prefrontal", "agent.configuration"),
                    ("plexus", "plugin_access.list"),
                    ("cingulate", "permissions.list_all"),
                    ("cingulate", "permissions.revoke"),
                ],
                true,
            ),
            ..Announced::default()
        },
    ));
    scene.asked();
    let (feature, what) = Open::Makeup(OpenMakeup {
        fonso: fonso.into(),
        tab: Some(Tab::Plugins),
        draft: None,
    })
    .addressed();
    let page = scene.command(Kind::Feature(OnFeature::Open { feature, what }), None);
    scene.on_top(Some(page));
    let mut read_plugins = false;
    for _ in 0..10 {
        for order in scene.asked() {
            let ChatOrder::Call { call, .. } = &order else {
                continue;
            };
            let body = match call.operation {
                "agent.configuration" => {
                    json!({"persona": {"id": "garden"}, "revision": 1, "capabilities": [], "flows": []})
                }
                "plugin_access.list" => {
                    read_plugins = true;
                    plugins.clone()
                }
                _ => continue,
            };
            scene.says(answered(&order, Ok(body.to_string().into_bytes())));
        }
    }
    assert!(read_plugins);
    (scene, page)
}

fn turns_off(scene: &mut Scene, page: PageNumber, name: &str) {
    let change = Tap::Plugin {
        package: format!("@example/{name}").into(),
        on: false,
    };
    let input = Input::Makeup(OnMakeup::Changes(change)).parcel();
    scene.command(Kind::Feature(OnFeature::Input(page, input)), None);
}

#[test]
fn makeup_turns_a_shared_plugin_off_on_all_computers_through_the_core() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../phone-makeup/fixtures/permissions-last-read-v1/revoke-shared-all-computers.json"
    ))
    .unwrap();
    let (mut scene, page) = opens_plugins(json!({"plugins": [
        {"package": "@example/mail", "title": "Mail", "state": "granted", "permission_id": "mail-shared", "shared": true},
    ]}));
    turns_off(&mut scene, page, "mail");
    let input = Input::Makeup(OnMakeup::Save).parcel();
    scene.command(Kind::Feature(OnFeature::Input(page, input)), None);
    assert!(
        !scene
            .driver()
            .orders
            .iter()
            .any(|order| matches!(order, Order::Change { .. }))
    );
    let reads: Vec<_> = scene.asked().into_iter().filter(|order| {
        matches!(order, ChatOrder::Call { call, .. } if call.operation == "permissions.list_all")
    }).collect();
    let [read @ ChatOrder::Call { session, call, .. }] = reads.as_slice() else {
        panic!("expected one permissions lookup: {reads:?}");
    };
    assert_eq!(session.0, scene.session(0));
    assert_eq!(call.service, "cingulate");
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        fixture["read"]["request"]
    );
    scene.says(answered(
        read,
        Ok(fixture["read"]["reply"].to_string().into_bytes()),
    ));

    let sent: Vec<_> = std::mem::take(&mut scene.driver().orders)
        .into_iter()
        .filter_map(|order| match order {
            Order::Change { computer, call, .. } => Some((computer, call)),
            _ => None,
        })
        .collect();
    let [(computer, call)] = sent.as_slice() else {
        panic!("expected one revoke: {sent:?}")
    };
    assert_eq!(computer.as_str(), key_of(0));
    assert_eq!(
        (call.service, call.operation),
        ("cingulate", "permissions.revoke")
    );
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        fixture["revoke"]["request"]
    );
}
