use fed_core::identity::DeviceKeypair;
use phone_core::{AddingOrder, AddingReport, AddingRoster, AddingScope, Order, Report};
use phone_net::fakes::{ACCOUNT, Device, ServiceSeen};

use crate::scene::Scene;

#[test]
fn control_advertises_adding_using_the_latest_signed_roster() {
    let mut scene = Scene::still();
    scene.service.removal_features(Some("add-computer"));
    scene.order(Order::Network {
        addresses: Vec::new(),
        proxy: None,
    });
    scene.order(Order::Adding(AddingOrder::Inspect(AddingScope::for_test(
        ACCOUNT.to_owned(),
        1,
    ))));
    scene.order(Order::Account(true));
    sees_offer(&scene);
    assert_eq!(scene.service.control_device_features(), [None]);

    reopen_control(&mut scene, 1);
    let offered = Some("add-computer".to_owned());
    assert_eq!(
        scene.service.control_device_features(),
        [None, offered.clone()]
    );

    let keys = DeviceKeypair::generate().unwrap();
    scene
        .service
        .changes(Device::new(keys.public(), "Older Computer"));
    while !matches!(
        scene.next(),
        Report::Adding(AddingReport::Roster(_, AddingRoster::OnlyOlderComputers))
    ) {}
    reopen_control(&mut scene, 2);
    assert_eq!(
        scene.service.control_device_features(),
        [None, offered, None]
    );

    // The feature must be asked for again even if the control connection stays open.
    scene.service.lists(&[]);
    sees_offer(&scene);
}

fn sees_offer(scene: &Scene) {
    while !matches!(
        scene.next(),
        Report::Adding(AddingReport::Inspected {
            offered: Some(true),
            ..
        })
    ) {}
}

fn reopen_control(scene: &mut Scene, number: usize) {
    scene.order(Order::Account(false));
    scene.order(Order::Account(true));
    scene.until(
        scene
            .service
            .until(|log| log.contains(&ServiceSeen::Connected(number))),
    );
}
