//! The account's notices about new devices, and their receipts.

use phone_core::{AddingReport, Order, Report};
use phone_devices::{Action, Event};
use phone_net::fakes::{ACCOUNT, Instead, ServiceSeen, Waiting};
use phone_net::{AccountLine, Line, Receipt};
use serde_json::json;

use crate::approver::*;
use crate::scene::*;

/// What the phone announces, by the alphabet.
const ANNOUNCED: [&str; 2] = ["account-deletion-v1", "device-approval-v1"];
const CAPABILITIES: &str = "device/capabilities";

fn count(scene: &Scene, is_one: impl Fn(&ServiceSeen) -> bool) -> usize {
    scene.service.log().iter().filter(|its| is_one(its)).count()
}

fn connections(scene: &Scene) -> usize {
    count(scene, |its| matches!(its, ServiceSeen::Connected(_)))
}

fn announcements(scene: &Scene) -> usize {
    count(
        scene,
        |its| matches!(its, ServiceSeen::Asked(route) if route == CAPABILITIES),
    )
}

/// Goes on until the rules have given their word about this version of a notice.
///
/// A row says nothing about that: it can come from a reading that was under way already, before the notice was heard. Then nobody
/// would hear it any more, because after this a test waits only for the service.
fn word(scene: &mut Scene, approver: &mut Approver, waiting: &Waiting, version: u64) {
    approver.until(scene, |its| {
        (its.words.iter()).any(|it| it.notice_id == waiting.notice && it.version == version)
    });
}

/// Waits until the service has this receipt.
fn receipt(scene: &Scene, waiting: &Waiting, version: u64) {
    let its = ServiceSeen::Receipt(waiting.notice.clone(), version);
    scene.service_sees(|log| log.contains(&its));
}

/// The versions of a notice that have got their receipt so far.
fn receipts(scene: &Scene, waiting: &Waiting) -> Vec<u64> {
    let log = scene.service.log();
    let its = log.iter().filter_map(|line| match line {
        ServiceSeen::Receipt(notice, version) if *notice == waiting.notice => Some(*version),
        _ => None,
    });
    its.collect()
}

/// The marks in the store.
fn marks(scene: &Scene) -> Vec<(String, u64, String)> {
    let seen = scene.phone.store.seen_notices().unwrap().into_iter();
    seen.map(|its| (its.notice_id, its.version, its.kind))
        .collect()
}

/// Waits until the record says so of a notice, this often.
fn noted(scene: &Scene, what: Receipt, times: usize) {
    let is_it =
        |line: &&Line| matches!(line, Line::Account(AccountLine::Notice(_, its)) if *its == what);
    scene.until(async {
        while scene.record().iter().filter(is_it).count() < times {
            tokio::task::yield_now().await;
        }
    });
}

fn sorted(mut words: Vec<String>) -> Vec<String> {
    words.sort();
    words
}

/// Without the announcement the account sends neither notices nor alerts to this phone.
#[test]
fn the_phone_announces_once_that_it_stores_the_notices() {
    let mut scene = Scene::real();
    // The first attempt fails. The library tries it again with the next connection.
    let busy = Instead::says(500, r#"{"error":"internal","message":"internal"}"#);
    scene.service.instead(CAPABILITIES, busy);
    scene.order(Order::Account(true));
    scene.until(async {
        while announcements(&scene) < 1 {
            tokio::task::yield_now().await;
        }
    });
    let phone = scene.phone.key();
    assert_eq!(scene.service.capabilities(phone), [""; 0]);
    scene.service.breaks();
    scene.order(Order::CheckAccount);
    scene.until(async {
        while sorted(scene.service.capabilities(phone)) != ANNOUNCED {
            tokio::task::yield_now().await;
        }
    });
    assert_eq!(announcements(&scene), 2);
    // From now on the list says it, and nobody announces it again.
    for round in 3..5 {
        scene.service.breaks();
        scene.order(Order::CheckAccount);
        let list = |line: &&Line| **line == Line::Account(AccountLine::List);
        scene.until(async {
            while scene.record().iter().filter(list).count() < round {
                tokio::task::yield_now().await;
            }
        });
    }
    assert_eq!(announcements(&scene), 2);
}

#[test]
fn a_notice_leads_to_a_reading_and_gets_its_receipt() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    let joins = scene.service.somebody_joins("Mila’s phone");
    approver.keeps_secret(&joins);
    // The person looks at nothing. The row is there by itself.
    approver.until(&mut scene, |its| its.devices.section().rows.len() == 1);
    word(&mut scene, &mut approver, &joins, 2);
    receipt(&scene, &joins, 2);
    assert_eq!(
        marks(&scene),
        [(joins.notice.clone(), 2, "approval".to_owned())]
    );
    // Its end is news, too, under the same id.
    scene.service.becomes(&joins.id, "cancelled");
    approver.until(&mut scene, |its| its.devices.section().nothing_waits);
    word(&mut scene, &mut approver, &joins, 3);
    receipt(&scene, &joins, 3);
    let removal = scene.service.somebody_removes("an old laptop");
    approver.until(&mut scene, |its| its.devices.section().rows.len() == 1);
    word(&mut scene, &mut approver, &removal, 2);
    receipt(&scene, &removal, 2);
    assert_eq!(
        marks(&scene),
        [
            (joins.notice, 3, "approval".to_owned()),
            (removal.notice, 2, "removal".to_owned())
        ]
    );
}

#[test]
fn a_notice_whose_receipt_was_lost_comes_again_and_is_no_news() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    scene.service.loses_receipts(true);
    let waiting = scene.service.somebody_joins("a tablet");
    approver.until(&mut scene, |its| its.devices.section().rows.len() == 1);
    word(&mut scene, &mut approver, &waiting, 2);
    let lost = ServiceSeen::ReceiptLost(waiting.notice.clone(), 2);
    scene.service_sees(|log| log.contains(&lost));
    scene.service.loses_receipts(false);
    scene.service.breaks();
    approver.until(&mut scene, |its| its.words.len() == 2);
    receipt(&scene, &waiting, 2);
    assert_eq!(approver.words[0], approver.words[1]);
    assert_eq!(marks(&scene).len(), 1);
}

/// What the store knows, the rules know after the next start.
#[test]
fn a_mark_is_known_after_a_new_start() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    scene.service.loses_receipts(true);
    let waiting = scene.service.somebody_joins("a tablet");
    let lost = ServiceSeen::ReceiptLost(waiting.notice.clone(), 2);
    approver.until(&mut scene, |its| its.devices.section().rows.len() == 1);
    word(&mut scene, &mut approver, &waiting, 2);
    scene.service_sees(|log| log.contains(&lost));
    scene.service.loses_receipts(false);
    scene.starts_again();
    let mut approver = Approver::ready(&mut scene);
    // The lists are read at the start. After that, only news would lead to another reading.
    approver.until(&mut scene, |its| its.devices.section().rows.len() == 1);
    scene.order(Order::Account(true));
    approver.until(&mut scene, |its| !its.words.is_empty());
    receipt(&scene, &waiting, 2);
    let mark = approver.words[0].clone();
    assert_eq!(mark.notice_id, waiting.notice);
}

/// A receipt says "stored". When the storage fails, that would be a lie, and nobody would ever send the notice again.
#[test]
fn a_mark_that_cant_be_kept_gives_no_receipt() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    approver.is_mute = true;
    let waiting = scene.service.somebody_joins("a tablet");
    approver.until(&mut scene, |its| !its.words.is_empty());
    scene.phone.is_closed(true);
    let confirm = Action::Confirm(approver.words[0].clone());
    scene.order(Order::Devices(confirm));
    noted(&scene, Receipt::NotKept, 1);
    assert!(receipts(&scene, &waiting).is_empty());
    scene.phone.is_closed(false);
    assert!(marks(&scene).is_empty());
    approver.is_mute = false;
    // The library connects anew by itself, and the notice comes again.
    approver.until(&mut scene, |its| its.words.len() == 2);
    receipt(&scene, &waiting, 2);
    assert_eq!(marks(&scene).len(), 1);
}

/// The account lists the links that wait, so the row comes from there, as for a new device, and the notice needn't come again.
#[test]
fn a_link_that_waits_gets_its_receipt_and_its_row_from_the_list() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    let link = scene.service.somebody_links();
    approver.until(&mut scene, |its| its.devices.section().rows.len() == 1);
    word(&mut scene, &mut approver, &link, 1);
    receipt(&scene, &link, 1);
    assert_eq!(
        marks(&scene),
        [(link.notice.clone(), 1, "merge".to_owned())]
    );
    scene.service.becomes(&link.id, "cancelled");
    approver.until(&mut scene, |its| its.devices.section().rows.is_empty());
    word(&mut scene, &mut approver, &link, 2);
    receipt(&scene, &link, 2);
}

/// While a notice waits for its word, the library doesn't look at its connection at all. So closing it has to end the wait.
#[test]
fn a_notice_without_a_word_holds_up_no_end() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    approver.is_mute = true;
    // The second one is in the same line behind the first, and mustn't begin to wait then.
    for name in ["a tablet", "a laptop"] {
        scene.service.somebody_joins(name);
    }
    approver.until(&mut scene, |its| !its.words.is_empty());
    scene.order(Order::Account(false));
    let closed = Line::Account(AccountLine::Closed);
    scene.until(async {
        while !scene.record().contains(&closed) {
            tokio::task::yield_now().await;
        }
    });
    let mark = approver.words[0].clone();
    // It comes too late, and nothing is kept without a receipt.
    scene.order(Order::Devices(Action::Confirm(mark)));
    scene.all();
    assert!(marks(&scene).is_empty());
    let receipts = count(&scene, |its| matches!(its, ServiceSeen::Receipt(..)));
    assert_eq!(receipts, 0);
}

/// A loop that is stuck doesn't stop the connection for longer than this.
#[test]
fn a_notice_without_a_word_is_given_up_after_a_while() {
    let mut scene = Scene::still();
    let mut approver = Approver::connected(&mut scene);
    approver.is_mute = true;
    scene.service.somebody_joins("a tablet");
    approver.until(&mut scene, |its| !its.words.is_empty());
    scene.pass(std::time::Duration::from_secs(9));
    let before = scene.record().len();
    scene.pass(std::time::Duration::from_secs(2));
    noted(&scene, Receipt::NoWord, 1);
    let line = Line::Account(AccountLine::Notice("approval", Receipt::NoWord));
    assert!(
        scene.record()[before..].contains(&line),
        "it came too early"
    );
    // The connection lives, and goes on with the next one.
    approver.is_mute = false;
    let next = scene.service.somebody_removes("a laptop");
    approver.until(&mut scene, |its| its.words.len() == 2);
    receipt(&scene, &next, 2);
    assert_eq!(connections(&scene), 1);
}

/// A later version of the service can say more in a notice than this one can read. That one is passed over, without a receipt, and
/// costs nothing else.
#[test]
fn a_notice_that_nobody_here_can_read_costs_nothing_but_itself() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    let before = connections(&scene);
    scene.service.says(&json!({
        "type": "device_approval_resolved", "notice_id": "01JNTC00000000000000000009",
        "enrollment_id": "01JREQ00000000000000000009", "state": "active", "state_version": "3",
        "something": "new",
    }));
    let waiting = scene.service.somebody_joins("a tablet");
    approver.keeps_secret(&waiting);
    approver.until(&mut scene, |its| !its.words.is_empty());
    receipt(&scene, &waiting, 2);
    assert_eq!(connections(&scene), before);
    assert_eq!(approver.words.len(), 1);
}

/// The names are needed only for the device that another one replaces.
#[test]
fn the_devices_of_the_account_are_told_when_they_have_changed() {
    use phone_net::fakes::Device;
    let mut scene = Scene::real();
    scene.hears_devices = true;
    let computer = scene.computer();
    let studio = Device::new(computer.key(), "studio");
    scene.service.lists(std::slice::from_ref(&studio));
    scene.order(Order::Account(true));
    assert_eq!(scene.next(), Report::Devices(Event::Connected));
    let names = |scene: &Scene| match scene.next() {
        Report::Devices(Event::Names(devices)) => {
            let mut names: Vec<_> = devices.into_iter().map(|its| its.name).collect();
            names.sort();
            names
        }
        other => panic!("{other:?} instead of the names"),
    };
    assert_eq!(names(&scene), ["a phone", "studio"]);
    scene.service.changes(studio.offline());
    let loft = Device::new(computer.key(), "loft");
    scene.service.changes(loft);
    assert_eq!(names(&scene), ["a phone", "loft"]);
}

/// What the service has recorded of an addition and of its end, without the number that each connection counts anew.
fn recorded_additions() -> Vec<serde_json::Value> {
    let recorded = include_str!("../../fixtures/add-computer-v1/notices.json");
    let recorded: serde_json::Value = serde_json::from_str(recorded).unwrap();
    let frames = recorded["frames"].as_array().unwrap().iter();
    frames
        .map(|frame| {
            let frame: serde_json::Value =
                serde_json::from_str(frame["frame"].as_str().unwrap()).unwrap();
            let mut payload = frame["payload"].clone();
            payload.as_object_mut().unwrap().remove("server_seq");
            payload
        })
        .collect()
}

fn additions_marked(scene: &Scene) -> i64 {
    let kept = scene.phone.store.noticed_additions(ACCOUNT).unwrap();
    assert!(kept.additions.is_empty(), "nothing is taken from a frame");
    kept.marks - kept.answered
}

/// The receipt says "stored", and the service never says it again after that. So the mark is on the storage before.
#[test]
fn each_recorded_frame_of_an_addition_leaves_a_mark_and_then_gets_its_receipt() {
    let mut scene = Scene::real();
    let _approver = Approver::connected(&mut scene);
    for (payload, count) in recorded_additions().iter().zip(1..) {
        scene.service.says(payload);
        let notice = payload["notice_id"].as_str().unwrap().to_owned();
        scene.service_sees(|log| log.contains(&ServiceSeen::Receipt(notice.clone(), 0)));
        assert_eq!(additions_marked(&scene), count);
    }
    let marked = |report: &Report| {
        matches!(
            report,
            Report::Adding(AddingReport::ListHasChanged(Some(2)))
        )
    };
    assert!(scene.all_as_it_came().iter().any(marked));
}

#[test]
fn an_addition_whose_mark_cant_be_kept_gets_no_receipt() {
    let mut scene = Scene::real();
    let _approver = Approver::connected(&mut scene);
    let payload = &recorded_additions()[0];
    let notice = payload["notice_id"].as_str().unwrap().to_owned();
    let receipt = ServiceSeen::Receipt(notice, 0);
    scene.phone.is_closed(true);
    scene.service.says(payload);
    noted(&scene, Receipt::NotKept, 1);
    assert!(!scene.service.log().contains(&receipt));
    scene.phone.is_closed(false);
    assert_eq!(additions_marked(&scene), 0);
}

#[test]
fn the_recorded_notices_are_those_of_the_service() {
    use sha2::{Digest as _, Sha256};
    let file = include_bytes!("../../fixtures/add-computer-v1/notices.json");
    let digits: String = Sha256::digest(file)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let sums = include_str!("../../fixtures/add-computer-v1/SHA256SUMS");
    assert!(sums.contains(&format!("{digits}  notices.json\n")));
}
