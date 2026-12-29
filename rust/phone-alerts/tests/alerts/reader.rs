//! The cases that the push service has recorded for the apps: what happens after each message, and what is on the screen
//! then. And whether the samples are still those of their owners.

use std::fs;
use std::path::Path;

use phone_alerts::Action;
use sha2::{Digest as _, Sha256};

use crate::support::*;
use crate::system::runs_faster;

#[test]
fn every_recorded_case_ends_as_the_push_service_says() {
    if runs_faster("reader::every_recorded_case_ends_as_the_push_service_says") {
        return;
    }
    let samples = fixture("push-fcm-v1.1/reader.json");
    let cases = samples["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 17);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let mut phone = Phone::unpaired();
        // Two computers with the same key, as in the case with two of them.
        phone.pair(STUDIO, Some(MACHINE), &[FIRST]);
        phone.pair(LAPTOP, Some("another-machine"), &[FIRST]);
        phone.now = case["now_ms"].as_str().unwrap().parse().unwrap();
        for (number, step) in case["messages"].as_array().unwrap().iter().enumerate() {
            let data = step["data"].as_object().unwrap();
            let data = data.iter().map(|(name, it)| (name, it.as_str().unwrap()));
            let did = match phone.get(&phone_alerts::Message::new(data)) {
                Action::Show(show) if show.not_opened.is_some() => "show_fixed",
                Action::Show(_) => "show_sealed",
                Action::Remove { .. } => "remove",
                Action::Nothing(_) => "nothing",
            };
            assert_eq!(step["result"], did, "{name}, message {number}");
            let expected = step["on_screen"].as_object().unwrap();
            let there: Vec<&String> = phone.screen.keys().collect();
            let mut tags: Vec<&String> = expected.keys().collect();
            tags.sort();
            assert_eq!(there, tags, "{name}, message {number}");
            for (tag, text) in expected {
                let show = &phone.screen[tag];
                if text == "sealed" {
                    assert_eq!(show.not_opened, None, "{name}");
                } else {
                    assert_eq!(
                        (english(&show.title).as_str(), english(&show.text).as_str()),
                        ("Alfonso", text.as_str().unwrap())
                    );
                }
            }
        }
    }
}

#[test]
fn the_samples_are_byte_for_byte_those_of_their_owners() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let readme = fs::read_to_string(fixtures.join("README.md")).unwrap();
    let digest = |path: &Path| hex(&Sha256::digest(fs::read(path).unwrap()));
    let mut files = 0;
    for folder in fs::read_dir(&fixtures).unwrap() {
        let folder = folder.unwrap();
        if !folder.file_type().unwrap().is_dir() {
            continue;
        }
        let list = folder.path().join("SHA256SUMS");
        assert!(readme.contains(&digest(&list)), "{list:?}");
        for line in fs::read_to_string(&list).unwrap().lines() {
            let (sum, name) = line.split_once("  ").unwrap();
            assert_eq!(digest(&folder.path().join(name)), sum, "{name}");
            files += 1;
        }
    }
    assert!(files > 80, "{files}");
}
