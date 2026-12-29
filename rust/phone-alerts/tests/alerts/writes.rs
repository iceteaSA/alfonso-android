//! A full phone, and the end of the process at each single write. A child process does the work, and a small library
//! stands between it and the system. See `system.c` of `phone-store`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use phone_alerts::{Action, Alerts, Error, NotOpened, Why};

use crate::support::*;
use crate::system::through_our_system;

const ROLE: &str = "ALERTS_TEST_ROLE";
const FOLDER: &str = "ALERTS_TEST_FOLDER";
const NO_SPACE: i32 = 28;
const THE_END: i32 = 0;

fn sent() -> phone_alerts::Message {
    message("delivery", "a", &question("a", 6, "And now?"))
}

/// Does nothing in an ordinary run.
#[test]
fn child() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let folder = PathBuf::from(std::env::var(FOLDER).unwrap());
    let alerts = Alerts::new(&folder, APP);
    println!();
    if role == "begins" {
        let keys = [phone_key(PHONE_KEY)];
        println!(
            "put: {:?}",
            alerts.put_phone_keys(&known_key(), WRAPPED, &keys)
        );
        return;
    }
    let key = alerts.key().ok().flatten().map(|_| known_key());
    let answer = alerts.alert(&sent(), key.as_ref(), &[] as &[&str], THEN);
    match &answer.action {
        Action::Show(show) => println!("shown: {} {:?}", english(&show.text), show.not_opened),
        other => println!("other: {other:?}"),
    }
    println!("done: {:?}", alerts.done(answer.receipt));
}

/// Runs a child that is refused all writes from one on, and gives back what it has said. `None` when it needed fewer.
fn run(role: &str, prepared: &Folder, first: usize, error: i32) -> Option<(Folder, String)> {
    let folder = Folder::new();
    for entry in fs::read_dir(prepared.path()).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), folder.path().join(entry.file_name())).unwrap();
    }
    let mut child = Command::new(std::env::current_exe().unwrap());
    through_our_system(&mut child);
    let ran = child
        .args([
            "--exact",
            "writes::child",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ROLE, role)
        .env(FOLDER, folder.path())
        .env("STORE_TEST_REFUSE", first.to_string())
        .env("STORE_TEST_ERROR", error.to_string())
        .env("STORE_TEST_LOG", folder.file("log"))
        .output()
        .unwrap();
    assert!(ran.status.success(), "write {first}: {ran:?}");
    let log = fs::read_to_string(folder.file("log")).unwrap_or_default();
    log.contains("refused")
        .then(|| (folder, String::from_utf8(ran.stdout).unwrap()))
}

/// Refuses at the first write, then at the second, and so on until the child needs no more. Gives back how many it was.
fn at_every_write(
    role: &str,
    prepared: &Folder,
    error: i32,
    look: impl Fn(&Folder, &str) + Sync,
) -> usize {
    let next = AtomicUsize::new(0);
    let refused = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                while let Some((folder, said)) =
                    run(role, prepared, next.fetch_add(1, Ordering::Relaxed), error)
                {
                    look(&folder, &said);
                    refused.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    refused.into_inner()
}

/// A phone that has shown an older alert about the same question.
fn prepared() -> Folder {
    let mut phone = Phone::new();
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let Phone { folder, alerts, .. } = phone;
    drop(alerts);
    folder
}

#[test]
fn on_a_full_phone_the_alert_shows_anyway() {
    let real = AtomicUsize::new(0);
    let refused = at_every_write("alert", &prepared(), NO_SPACE, |folder, said| {
        let full = NotOpened::File(Error::Full);
        // Without the file there's no key either.
        let fixed = [&full, &NotOpened::NoKey]
            .map(|why| format!("shown: A decision needs you Some({why:?})\n"));
        if said.contains("shown: And now? None\n") {
            real.fetch_add(1, Ordering::Relaxed);
        } else {
            assert!(fixed.iter().any(|fixed| said.contains(fixed)), "{said}");
        }
        assert!(
            said.contains("done: Ok(())") || said.contains("done: Err(Full)"),
            "{said}"
        );
        // With room again, everything is as before, and the alert shows if nobody knows that it was seen.
        let alerts = Alerts::new(folder.path(), APP);
        let answer = alerts.alert(&sent(), Some(&known_key()), &["b"], THEN);
        match answer.action {
            Action::Show(show) => assert_eq!(
                (english(&show.text).as_str(), show.not_opened),
                ("And now?", None)
            ),
            other => {
                assert_eq!(other, Action::Nothing(Why::NotNewer));
                assert!(
                    said.contains("shown: And now?") && said.contains("done: Ok(())"),
                    "{said}"
                );
            }
        }
    });
    assert!(refused > 5, "only {refused} writes");
    assert!(real.into_inner() > 0);
}

#[test]
fn an_alert_that_nobody_has_seen_shows_again_whenever_the_process_ends() {
    let refused = at_every_write("alert", &prepared(), THE_END, |folder, said| {
        let alerts = Alerts::new(folder.path(), APP);
        assert_eq!(alerts.key().unwrap().as_deref(), Some(WRAPPED));
        let answer = alerts.alert(&sent(), Some(&known_key()), &["b"], THEN);
        match answer.action {
            Action::Show(show) => {
                assert_eq!(
                    (english(&show.text).as_str(), show.not_opened),
                    ("And now?", None)
                );
                assert!(alerts.tap(&show.ticket.unwrap().to_hex()).is_some());
            }
            other => {
                assert_eq!(other, Action::Nothing(Why::NotNewer));
                assert!(said.contains("shown: And now?"), "{said}");
            }
        }
    });
    assert!(refused > 5, "only {refused} writes");
}

#[test]
fn a_file_that_was_only_half_begun_is_begun_again() {
    let refused = at_every_write("begins", &Folder::new(), THE_END, |folder, _| {
        let alerts = Alerts::new(folder.path(), APP);
        put_phone_key(&alerts);
        pair(&alerts, STUDIO, Some(MACHINE), &[FIRST]);
        let answer = alerts.alert(&sent(), Some(&known_key()), &["b"], THEN);
        assert_eq!(shown(answer.action).text, "And now?");
    });
    assert!(refused > 10, "only {refused} writes");
}

/// The steps between the writes: the process ends before the alert is on the screen, or before it's remembered.
#[test]
fn between_two_steps_nothing_is_lost_and_at_worst_something_shows_twice() {
    let mut phone = Phone::new();
    let answer = phone.ask(&sent());
    shown(answer.action);
    phone.restart();
    let answer = phone.ask(&sent());
    phone.act(&answer.action);
    phone.restart();
    // It's on the screen, but nobody has remembered it. The same tag takes its own place.
    phone.get(&sent());
    assert_eq!(phone.texts(), [("a", "And now?".to_owned())]);
    phone.restart();
    assert_eq!(nothing(phone.get(&sent())), Why::NotNewer);

    let gone = serde_json::json!({"kind": "retraction", "askId": "a", "eventAtMs": 7});
    let gone = message("retraction", "a", &gone);
    let answer = phone.ask(&gone);
    assert!(matches!(answer.action, Action::Remove { .. }));
    phone.restart();
    assert!(matches!(phone.get(&gone), Action::Remove { .. }));
    phone.restart();
    assert_eq!(nothing(phone.get(&sent())), Why::NotNewer);
}
