//! A voice message from a WAV file: through the app's own driver to a computer that turns it into text, and into the field.

use std::sync::{Arc, Mutex};

use phone_net::fakes::{Offer, Reply};
use serde_json::{Value, json};

use crate::script::Folder;
use crate::talk::{Talk, file, paired, until};
use crate::world::{World, sum_of};

/// So many bytes of a recording in a second.
const SECOND: usize = 32_000;

/// A recording of this length, as a program writes it that isn't the app.
fn wav(seconds: usize) -> Vec<u8> {
    let sound = vec![7; seconds * SECOND];
    let mut bytes =
        b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0".to_vec();
    bytes.extend(b"LIST\x04\0\0\0abcddata");
    bytes.extend((sound.len() as u32).to_le_bytes());
    bytes.extend(sound);
    bytes
}

/// What the computer has got.
#[derive(Default)]
struct Got {
    sha256: String,
    bytes: Vec<u8>,
    pieces: usize,
    is_committed: bool,
    jobs: usize,
    fails: bool,
}

/// The computer of Ada can turn speech into text from now on.
fn listens(world: &World) -> Arc<Mutex<Got>> {
    let computer = &world.computer;
    computer.offers_also(&[
        Offer::Reads("colliculus", "context.for_agent"),
        Offer::Changes("striatum", "route.select"),
        Offer::Changes("colliculus", "media.upload_begin"),
        Offer::Takes("colliculus", "media.upload_append", 64 * 1024),
        Offer::Reads("colliculus", "media.upload_status"),
        Offer::Changes("colliculus", "media.upload_commit"),
        Offer::Changes("colliculus", "media.submit"),
        Offer::Reads("colliculus", "media.status"),
        Offer::Reads("colliculus", "media.result"),
        Offer::Changes("colliculus", "media.cancel"),
    ]);
    let got = Arc::new(Mutex::new(Got::default()));
    let answers = |operation: &str, answer: fn(&mut Got, &Value, &[u8]) -> Value| {
        let got = got.clone();
        computer.answers(operation, move |asked| {
            let body: Value = serde_json::from_slice(&asked.body).expect("it's JSON");
            let bytes = asked.bytes.as_deref().unwrap_or_default();
            let mut got = got.lock().expect("no test panics here");
            let answer = answer(&mut got, &body["params"], bytes);
            Reply::Body(json!({ "result": answer }).to_string().into_bytes())
        });
    };
    answers("context.for_agent", |_, _, _| {
        let privacy = json!({ "transcribe": { "media": "remote_allowed" } });
        json!({ "version": "1", "terms": [], "privacy": privacy })
    });
    answers(
        "route.select",
        |_, _, _| json!({ "decision_id": "d1", "engine": { "model": "m1" } }),
    );
    answers("media.upload_begin", |got, params, _| {
        got.sha256 = params["sha256"].as_str().expect("a sum").to_owned();
        got.bytes.clear();
        got.is_committed = false;
        json!({ "upload_id": "u1" })
    });
    answers("media.upload_append", |got, params, bytes| {
        assert_eq!(params["offset"], got.bytes.len());
        got.bytes.extend(bytes);
        got.pieces += 1;
        json!({ "received": got.bytes.len() })
    });
    answers("media.upload_status", |got, _, _| {
        let state = if got.is_committed {
            "committed"
        } else {
            "open"
        };
        json!({ "received": got.bytes.len(), "state": state })
    });
    answers("media.upload_commit", |got, _, _| {
        got.is_committed = true;
        assert_eq!(sum_of(&got.bytes), got.sha256);
        json!({ "state": "committed", "mime": "audio/wav", "bytes": got.bytes.len(), "sha256": got.sha256 })
    });
    answers("media.submit", |got, _, _| {
        got.jobs += 1;
        json!({ "job_id": format!("j{}", got.jobs) })
    });
    answers("media.status", |got, _, _| {
        if got.fails {
            json!({ "status": "failed", "failure": { "code": "engine_failed", "class": "permanent" } })
        } else {
            json!({ "status": "done" })
        }
    });
    answers(
        "media.result",
        |_, _, _| json!({ "text": "Water the beans" }),
    );
    got
}

#[test]
fn a_recording_becomes_text_in_the_field_and_one_that_fails_waits_for_a_word() {
    let (world, folder) = Folder::with_world(World::new());
    let _talk = Talk::begins(&world);
    let got = listens(&world);
    let mut script = paired(&world, &folder);
    let beans = file(&folder, "beans.wav", &wav(5));
    let says = |file: &str| json!({ "fonso": "Ada", "file": file });
    assert_eq!(
        script.does("speak", says(&beans)),
        json!({ "text": "Water the beans" })
    );
    {
        let got = got.lock().expect("no test panics here");
        assert_eq!(got.bytes.len(), 44 + 5 * SECOND);
        assert_eq!(got.bytes[44..], vec![7; 5 * SECOND]);
        assert!(
            got.pieces > 1,
            "no piece is larger than what the computer takes"
        );
        assert_eq!(got.jobs, 1);
    }

    got.lock().expect("no test panics here").fails = true;
    let (code, why) = script.fails("speak", says(&beans));
    assert_eq!(
        (code.as_str(), &why["its_code"]),
        ("refused", &json!("engine_failed"))
    );
    got.lock().expect("no test panics here").fails = false;
    let ada = |what: &str| json!({ "fonso": "Ada", "do": what });
    let both = json!({ "text": "Water the beans Water the beans" });
    assert_eq!(script.does("speech", ada("use")), both);
    assert_eq!(script.fails("speech", ada("discard")).0, "nothing_said");
    let text = file(&folder, "plan.txt", b"Beans to the left");
    assert_eq!(script.fails("speak", says(&text)).0, "not_a_recording");

    // A message of the script leaves nothing of them in the field, and nobody needs the sound any more.
    let recordings = folder.path().join("voice");
    let count = || std::fs::read_dir(&recordings).map_or(0, Iterator::count);
    assert_eq!(count(), 2);
    script.asks("write", json!({ "fonso": "Ada", "text": "Thank you" }));
    until("the recordings go", || count() == 0);
    script.ends();
}
