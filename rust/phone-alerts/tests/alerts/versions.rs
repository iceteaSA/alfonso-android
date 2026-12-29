//! A file that another version of the app has made.

use std::fs;
use std::path::{Path, PathBuf};

use phone_alerts::{
    Action, Alerts, KeysRefused, Message, SenderKey, SenderKeys, SenderSecret, Target, Why,
    Zeroizing,
};
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::support::*;

const DAY: i64 = 24 * HOUR;
/// The version of the app after an update.
const LATER: &str = "2.0";
/// What the first computer and the phone alone have.
const SECRET: [u8; 32] = [0x77; 32];
/// Until when the confirmation in the file counts.
const UNTIL: i64 = NOW + DAY;
const MESSAGE: &str = "m:90b3143fc36080027afe9f269bfa5eb0";

/// An `alerts.db` of each version, with at least one line of every kind.
fn old_file(version: u32) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/files/alerts-{version}.db"))
}

/// A phone with this file, on which the app was just updated. Nobody has opened it since.
fn updated(version: u32) -> Phone {
    let mut phone = Phone::unpaired();
    phone.folder = Folder::new();
    fs::copy(old_file(version), phone.folder.file("alerts.db")).unwrap();
    phone.alerts = Alerts::new(phone.folder.path(), LATER);
    phone
}

/// The public halves of the phone's keys, the newest first.
fn phones_keys() -> [String; 2] {
    [phone_key([0x44; 32]).public, PHONE.to_owned()]
}

fn from_mila(id: &str) -> Value {
    with(&question(id, 5, "Which?"), json!({"agentId": "mila"}))
}

fn confirmation(at: i64) -> Value {
    json!({"kind": "confirmation_waiting", "computer": STUDIO, "computer_name": "Studio", "request_ref": "ref",
        "notificationId": "c1", "eventAtMs": at, "expires_at_ms": UNTIL})
}

/// The first computer names these keys, and takes everything that the phone can tell it.
fn names(phone: &Phone, keys: &[Signer], steady: i64) {
    let ids: Vec<String> = keys.iter().map(Signer::id).collect();
    let keys: Vec<SenderKey> = (ids.iter().zip(keys))
        .map(|(id, key)| SenderKey {
            id,
            public_key: key.public,
        })
        .collect();
    let answer = SenderKeys {
        computer: &computer(STUDIO),
        pairing: PAIRING,
        machine: Some(MACHINE),
        keys: &keys,
        takes_seal_key: true,
        steady,
    };
    phone.alerts.put_sender_keys(&answer).unwrap();
}

/// The phone has changed its key, and its one computer has taken the first key only. That one doesn't name its second key any more. A
/// second computer was unpaired while something of it was on the screen.
fn fill(phone: &mut Phone) {
    let studio = computer(STUDIO);
    names(phone, &[FIRST, SECOND], HOUR);
    let alerts = &phone.alerts;
    (alerts.phone_key_was_taken(&studio, PAIRING, PHONE)).unwrap();
    let secrets = [SenderSecret {
        key_id: FIRST.id(),
        secret: Zeroizing::new(SECRET),
    }];
    (alerts.put_secrets(&known_key(), WRAPPED, &studio, PAIRING, &secrets)).unwrap();
    let keys = [phone_key([0x44; 32]), phone_key(PHONE_KEY)];
    (alerts.put_phone_keys(&known_key(), WRAPPED, &keys)).unwrap();
    names(phone, &[FIRST], 2 * HOUR);
    let faces = [("mila".into(), "one-neutral-96".into())];
    phone.alerts.put_faces(&faces, &[]).unwrap();

    phone.hear("delivery", "before", &from_mila("before"));
    let message = json!({
        "kind": "agent_message", "eventAtMs": 25, "agentId": "ada", "callKey": "c", "sessionId": "s",
        "runner": "broca", "harness": "broca", "excerpt": "The notes are ready.",
        "sender": {"kind": "agent", "id": "ada", "name": "Ada"}
    });
    shown(phone.hear("notice", MESSAGE, &message));
    phone.hear("confirmation_waiting", "c1", &confirmation(50));
    let ended = json!({"kind": "retraction", "computer": STUDIO, "request_ref": "ref", "notificationId": "c1", "eventAtMs": 60});
    let removed = phone.hear("retraction", "c1", &ended);
    assert!(matches!(removed, Action::Remove { .. }));

    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[LAPTOP_SIGNER]);
    let text = with(
        &question("of the laptop", 5, "Where?"),
        json!({"machineId": OTHER_MACHINE}),
    );
    shown(phone.get(&signed(LAPTOP_SIGNER, "delivery", "of the laptop", &text)));
    (phone.alerts.forget_computer(&computer(LAPTOP), PAIRING)).unwrap();
}

/// Run it by hand when the file gets a new version, and never again for that version once an app with it is released:
/// `cargo test -p phone-alerts -- --ignored make_the_file_of_this_version`
#[test]
#[ignore = "writes a file into the repository"]
fn make_the_file_of_this_version() {
    let version = 1;
    assert!(
        !old_file(version).exists(),
        "files of old versions stay as they are"
    );
    let mut phone = Phone::unpaired();
    fill(&mut phone);
    // The log goes into the file when that is closed.
    phone.alerts = Alerts::new(&phone.folder.file("elsewhere"), APP);
    let file = phone.folder.file("alerts.db");
    (Connection::open(&file).unwrap())
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    fs::create_dir_all(old_file(version).parent().unwrap()).unwrap();
    fs::copy(file, old_file(version)).unwrap();
}

/// A table that is empty in the old file would show nothing about how a new version reads it.
#[test]
fn the_file_of_this_version_has_a_line_of_every_kind() {
    let folder = Folder::new();
    fs::copy(old_file(1), folder.file("alerts.db")).unwrap();
    let connection = Connection::open(folder.file("alerts.db")).unwrap();
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table'")
        .unwrap();
    let names = statement.query_map([], |row| row.get(0)).unwrap();
    let names: Vec<String> = names.map(Result::unwrap).collect();
    assert!(names.len() > 14, "{names:?}");
    for name in names {
        let query = format!("SELECT EXISTS (SELECT 1 FROM \"{name}\")");
        let has_a_line: bool = connection.query_row(&query, [], |row| row.get(0)).unwrap();
        assert!(has_a_line, "{name} is empty");
    }
}

/// Google updates the app by night. Nobody has opened the new version yet, so it hasn't put its keys into the file again. An alert still
/// shows its text with those that are there.
#[test]
fn an_alert_that_comes_after_an_update_and_before_the_first_start_shows_its_text() {
    let mut phone = updated(1);
    assert_eq!(phone.alerts.key().unwrap().as_deref(), Some(WRAPPED));
    let mut opens = |id: &str, seal: &dyn Fn(&[u8]) -> Vec<u8>| {
        let sealed = seal(from_mila(id).to_string().as_bytes());
        let sent: Message = envelope("delivery", id, &base64(&sealed));
        let show = shown(phone.get(&sent));
        assert_eq!((&*show.text, show.not_opened), ("Which?", None), "{id}");
        assert_eq!(show.face.as_deref(), Some("one-neutral-96"), "{id}");
    };
    for (at, key) in phones_keys().iter().enumerate() {
        opens(&format!("first-{at}"), &|text| FIRST.seal_to(key, text));
        // The computer has named this one until shortly before the update.
        opens(&format!("second-{at}"), &|text| SECOND.seal_to(key, text));
        opens(&format!("secret-{at}"), &|text| {
            FIRST.seal_with(key, SECRET, text)
        });
    }
    // What was seen before the update isn't shown again.
    let seen = phone.hear("delivery", "before", &from_mila("before"));
    assert_eq!(nothing(seen), Why::NotNewer);
    // An end of a confirmation isn't here: it counts for ten minutes only, on a clock that version 1 didn't write down.
}

#[test]
fn a_file_of_version_2_keeps_its_sender_keys_when_names_are_added() {
    let mut phone = updated(2);
    let first = from_mila("after-update");
    let sent = envelope(
        "delivery",
        "after-update",
        &base64(&FIRST.seal_to(PHONE, first.to_string().as_bytes())),
    );
    assert_eq!(shown(phone.get(&sent)).text, "Which?");
    let connection = Connection::open(phone.folder.file("alerts.db")).unwrap();
    let name = || {
        connection
            .query_row(
                "SELECT name FROM computers WHERE computer = ?1",
                [STUDIO],
                |row| row.get::<_, Option<String>>(0),
            )
            .unwrap()
    };
    assert_eq!(name(), None);
    phone
        .alerts
        .rename_senders(&[(computer(STUDIO), PAIRING, Some("Harbour".into()))])
        .unwrap();
    assert_eq!(name().as_deref(), Some("Harbour"));
    phone
        .alerts
        .forget_computer(&computer(STUDIO), PAIRING)
        .unwrap();
    assert_eq!(name(), None);
}

#[test]
fn a_file_of_version_1_opens_with_everything_in_it() {
    let phone = updated(1);
    let alerts = &phone.alerts;
    let copy = Connection::open(old_copy(&phone)).unwrap();
    let ticket = |tag| -> Vec<u8> {
        copy.query_row("SELECT ticket FROM tickets WHERE tag = ?1", [tag], |row| {
            row.get(0)
        })
        .unwrap()
    };
    // The first start finds the keys, so Android isn't asked for anything.
    let keys = phones_keys();
    assert_eq!(alerts.has_phone_keys(&keys), Ok(true));
    let told = alerts.acknowledgement(&computer(STUDIO), PAIRING, Some(&known_key()));
    let told = told.unwrap().unwrap();
    assert_eq!(
        (told.ids, told.seal_key),
        (vec![FIRST.id()], Some(keys[0].clone()))
    );
    assert_eq!(told.secret_ids.len(), 1);
    // The computer has taken the first key only, so that one stays, however long it takes.
    let paired = [(computer(STUDIO), PAIRING)];
    let kept = |_: &[String]| panic!("the computer still seals with it");
    alerts.let_old_keys_go(&paired, 90 * DAY, kept).unwrap();

    let target = alerts.tap(&hex(&ticket("before")));
    let Some(Target::Question { computer: its, .. }) = target else {
        panic!("{target:?}");
    };
    assert_eq!(its, computer(STUDIO));
    assert!(matches!(
        alerts.tap(&hex(&ticket(MESSAGE))),
        Some(Target::Message {
            event_at_ms: 25,
            ..
        })
    ));
    let left = alerts.of_forgotten_computers(&["of the laptop"]).unwrap();
    assert_eq!(left.len(), 1);
    // The pairing with the other computer is over, and nothing from it comes in any more.
    let key = SenderKey {
        id: &LAPTOP_SIGNER.id(),
        public_key: LAPTOP_SIGNER.public,
    };
    let late = put(alerts, LAPTOP, None, &[key]);
    assert_eq!(late, Err(KeysRefused::OldPairing));
}

/// A second one beside the file that is in use, so that it can be looked at.
fn old_copy(phone: &Phone) -> PathBuf {
    let copy = phone.folder.file("copy.db");
    fs::copy(old_file(1), &copy).unwrap();
    copy
}

/// A step that was changed after it had been on phones would leave old files without the change, and nobody would notice. Until the first
/// release this says that the file has to be made anew.
#[test]
fn a_new_file_has_the_same_tables_as_one_that_grew_from_version_1() {
    let tables = |phone: Phone| -> Vec<String> {
        phone.alerts.key().unwrap();
        let connection = Connection::open(phone.folder.file("alerts.db")).unwrap();
        let mut statement = connection
            .prepare("SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name")
            .unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    };
    assert_eq!(tables(updated(1)), tables(Phone::unpaired()));
}
