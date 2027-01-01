//! The chat of Ada, on the computer of [`World`]. One computer of `phone-chat` has its words and tells them, and one of
//! `chat-files` takes the files that come with messages, by the rules of the real service.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use chat_files_fakes::{Chat as Takes, ChatViews, Takes as What, digest};
use phone_core::chat_outbox::{Address, ComputerId, Outcome};
use phone_core::phone_chat::Failure;
use phone_core::phone_chat::fakes::{Chat, Computer};
use phone_net::fakes::{Asked, FakeComputer, Reply};
use serde_json::{Value, json};

use crate::script::{Folder, Script};
use crate::world::{World, sum_of};

/// What the messages to Ada have brought.
pub struct Talk {
    computer: FakeComputer,
    views: Arc<Mutex<ChatViews>>,
}

fn params_of(asked: &Asked) -> Value {
    let body: Value = serde_json::from_slice(&asked.body).expect("it's JSON");
    body["params"].clone()
}

/// The time of day. The computers for tests in `chat-files` forget an upload after a day.
fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.expect("it's later than 1970").as_millis() as i64
}

/// The SHA-256 of each file of the tests, and the checksum that the computers for tests in `chat-files` have in its place. Theirs is a
/// simpler one, and they would refuse a file with a real one.
static SUMS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// The call that begins an upload, with the checksum that those computers understand. They compare it with the bytes that arrive.
pub fn with_the_sum_of_the_toys(mut params: Value) -> Value {
    if let Some(sum) = params["sha256"].as_str() {
        let sums = SUMS.lock().expect("no test panics here");
        params["sha256"] = sums[sum].as_str().into();
    }
    params
}

/// What the computer with the words answers.
fn answers(computer: &FakeComputer, operation: &str, params: &Value) -> Reply {
    match computer.in_its_chats(|chats| chats.answers(operation, params)) {
        Ok(body) => Reply::Body(body),
        Err(Failure::Refused { code, .. }) => Reply::Refused(code.leak(), Value::Null),
        Err(other) => panic!("a service never says {other:?}"),
    }
}

impl Talk {
    /// Ada has a chat, and nothing stands in it.
    pub fn begins(world: &World) -> Self {
        let computer = world.computer.clone();
        computer.serves_chats(Computer::with(Chat::new("opencode", "ses-1")));
        let views = Arc::new(Mutex::new(ChatViews::new(vec![Takes {
            address: Address {
                computer: ComputerId::new(computer.key().to_hex()),
                harness: "opencode".to_owned(),
                session: "ses-1".to_owned(),
            },
            is_moving: false,
            takes: What {
                files: true,
                files_alone: true,
                is_known: true,
                photo: None,
            },
            folder: 1,
            may_write: true,
        }])));
        computer.has_chats(&views, |_| false);
        for operation in [
            "session.chat_read",
            "session.chat_take_back",
            "session.stop",
        ] {
            let its = computer.clone();
            computer.answers(operation, move |asked| {
                answers(&its, operation, &params_of(asked))
            });
        }
        let (name, taken) = (computer.key().to_hex(), views.clone());
        computer.answers("upload.begin", move |asked| {
            let params = with_the_sum_of_the_toys(params_of(asked));
            let mut taken = taken.lock().expect("no test has panicked");
            match taken.answer(&name, "upload.begin", &params, &[], now()) {
                Outcome::Answered(body) => Reply::Body(body.into_bytes()),
                other => panic!("the chat takes all files: {other:?}"),
            }
        });
        let (its, taken) = (computer.clone(), views.clone());
        let sends = "session.enqueue_user_message";
        computer.answers(sends, move |asked| {
            let params = params_of(asked);
            if !its.in_its_chats(|chats| chats.chat().sends.refuses_next) {
                let name = its.key().to_hex();
                let mut taken = taken.lock().expect("no test has panicked");
                let _ = taken.answer(&name, sends, &params, &[], now());
            }
            answers(&its, sends, &params)
        });
        Self { computer, views }
    }

    /// Something happens in the chat, and whoever watches it hears of it.
    pub fn does<T>(&self, what: impl FnOnce(&mut Chat) -> T) -> T {
        let key = ("opencode".to_owned(), "ses-1".to_owned());
        (self.computer).in_its_chats(|chats| chats.change(&key, what))
    }

    /// The words of each message that has come, and the bytes of its files.
    pub fn got(&self) -> Vec<(String, Vec<Vec<u8>>)> {
        let views = self.views.lock().expect("no test has panicked");
        let arrived = views.arrived.iter();
        let arrived = arrived.map(|its| (its.text.clone(), its.parts.clone()));
        arrived.collect()
    }

    /// Ada works on it, says this, and rests.
    pub fn takes_and_replies(&self, words: &str) {
        self.does(Chat::takes_the_next).expect("a message waits");
        self.does(|chat| chat.words(words));
        self.does(Chat::rest);
    }
}

/// A phone that is paired and answers.
pub fn paired(world: &World, folder: &Folder) -> Script {
    let mut script = Script::starts(folder);
    script.does("open", json!({"folder": folder.path()}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);
    script
}

/// Waits until this is so. The program and the computer are other threads.
pub fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    for _ in 0..6_000 {
        if is_so() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("it never happens: {what}");
}

/// A picture that no other number gives.
pub fn picture(number: u8, size: usize) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\x04\0\0\0\x03\0\x08\x02\0\0\0".to_vec();
    bytes.resize(size, number);
    bytes
}

/// A photo of the person, by its path, and its bytes.
pub fn photo(folder: &Folder, number: u8, size: usize) -> (String, Vec<u8>) {
    let bytes = picture(number, size);
    (file(folder, &format!("photo {number}.png"), &bytes), bytes)
}

/// A file of the script, outside the phone's folder.
pub fn file(folder: &Folder, name: &str, bytes: &[u8]) -> String {
    let mut sums = SUMS.lock().expect("no test panics here");
    sums.insert(sum_of(bytes), digest(bytes));
    let its = folder.path().with_extension("files");
    std::fs::create_dir_all(&its).expect("there's room");
    let path = its.join(name);
    std::fs::write(&path, bytes).expect("there's room");
    path.to_str().expect("a plain name").to_owned()
}

/// The bytes that `document` has named, after a look at their checksum.
pub fn read(end: &Value) -> Vec<u8> {
    let path = end["file"].as_str().expect("a path");
    let bytes = std::fs::read(Path::new(path)).expect("it's there");
    assert_eq!(end["sha256"], sum_of(&bytes));
    assert_eq!(end["size"], bytes.len());
    bytes
}
