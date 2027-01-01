use super::Scene;
use phone_core::{
    AccountEnd, ContentReport, ContentReportOrder, End, Kind, Order, Report, ReportReason,
    ReportStatus, Signal,
};

fn report() -> Kind {
    Kind::ReportContent(ContentReport {
        id: "fedcba9876543210fedcba9876543210".to_owned(),
        reason: ReportReason::Other,
        words: "private fixture words".to_owned(),
        note: "private fixture note".to_owned(),
    })
}

fn started() -> Scene {
    let mut scene = Scene::new();
    scene.begins_with_version(None, "v1+test_3 (42)");
    scene
}

fn orders(scene: &Scene) -> Vec<ContentReportOrder> {
    scene
        .driver()
        .orders
        .iter()
        .filter_map(|order| match order {
            Order::ReportContent(report) => Some(report.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn content_report_uses_one_foreground_order_and_returns_the_driver_status() {
    let mut scene = started();
    let id = scene.command(report(), None);
    let sent = orders(&scene);
    let [order] = sent.as_slice() else {
        panic!("expected one content report")
    };
    assert_eq!(order.command, id);
    assert_eq!(
        (order.version.as_str(), order.build.as_str()),
        ("v1+test_3", "42")
    );
    assert_eq!(format!("{:?}", sent), "[ContentReportOrder(..)]");
    assert!(!scene.screens.ends.contains_key(&id));
    assert!(order.can_dispatch());
    assert!(order.claim_dispatch());
    assert!(
        !order.clone().claim_dispatch(),
        "copies cannot send a second request"
    );
    scene.says(Report::ContentReported(id, ReportStatus::Sent));
    assert_eq!(
        scene.screens.ends[&id],
        End::ContentReported(ReportStatus::Sent)
    );

    let mut replay = scene.screens.new_command(report());
    replay.again = true;
    let id = replay.id;
    scene.core().command(replay);
    scene.settle();
    assert_eq!(
        scene.screens.ends[&id],
        End::ContentReported(ReportStatus::Failed)
    );
    assert_eq!(orders(&scene).len(), 1);
}

#[test]
fn content_report_expires_in_the_background_even_if_the_app_returns() {
    let mut scene = started();
    scene.command(report(), None);
    scene.command(report(), None);
    let queued = orders(&scene);
    let [first, second] = queued.as_slice() else {
        panic!("two orders are waiting at the driver");
    };
    scene.core().signal(Signal::Back);
    assert!(
        !first.claim_dispatch(),
        "Back must revoke the permit before the work loop reads it"
    );
    scene.settle();
    let id = scene.command(report(), None);
    assert_eq!(
        scene.screens.ends[&id],
        End::ContentReported(ReportStatus::Failed)
    );
    assert_eq!(orders(&scene).len(), 2);
    assert!(!second.can_dispatch());
    scene.core().signal(Signal::Front(Vec::new()));
    scene.settle();
    assert!(
        !second.claim_dispatch(),
        "returning cannot let the old order go out"
    );
    scene.command(report(), None);
    assert!(orders(&scene).last().unwrap().claim_dispatch());
}

#[test]
fn content_report_queued_before_back_cannot_take_the_next_foreground_epoch() {
    let mut scene = started();
    let before = scene.screens.new_command(report());
    let after = scene.screens.new_command(report());
    let (old_id, new_id) = (before.id, after.id);
    let signal = scene.core().signaller();

    // Nothing advances the clock or turns the core between these submissions and signals.
    scene.core().command(before);
    signal(Signal::Back);
    signal(Signal::Front(Vec::new()));
    scene.core().command(after);
    scene.settle();

    let sent = orders(&scene);
    let ids: Vec<_> = sent.iter().map(|order| order.command).collect();
    assert_eq!(ids, vec![new_id], "only the new foreground visit can send");
    assert_eq!(
        scene.screens.ends[&old_id],
        End::ContentReported(ReportStatus::Failed)
    );
    assert!(sent[0].claim_dispatch());
}

#[test]
fn content_report_expires_when_its_account_is_removed() {
    let mut scene = started();
    scene.command(report(), None);
    let queued = orders(&scene)
        .pop()
        .expect("an order is waiting at the driver");
    scene.says(Report::AccountEnded(AccountEnd::DeviceRemoved));
    assert!(!queued.can_dispatch());
    let replacement = started();
    assert!(
        !queued.claim_dispatch(),
        "a new core cannot dispatch an old order"
    );
    assert!(orders(&replacement).is_empty());
}

#[test]
fn content_report_without_an_account_is_not_saved_for_a_future_sign_in() {
    let mut scene = started();
    scene.says(Report::Membership(Default::default()));
    let id = scene.command(report(), None);
    assert_eq!(
        scene.screens.ends[&id],
        End::ContentReported(ReportStatus::Failed)
    );
    scene.says(Report::Membership(crate::world::member_of(0..2)));
    assert!(orders(&scene).is_empty());
}

#[test]
fn content_report_with_invalid_version_is_not_ordered() {
    let mut scene = Scene::new(); // This fixture does not include a build in its version.
    let id = scene.command(report(), None);
    assert_eq!(
        scene.screens.ends[&id],
        End::ContentReported(ReportStatus::Failed)
    );
    assert!(orders(&scene).is_empty());
}
