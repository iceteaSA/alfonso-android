//! What a script does: starts the program, writes a line, waits for its end.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// Only stops a test that hangs.
const LIMIT: Duration = Duration::from_secs(60);

/// A folder of its own, deleted at the end. Its phone can be started again and again.
pub struct Folder(PathBuf);

impl Folder {
    /// A phone and the public trust files of the service it will join.
    pub fn with_world(world: super::world::World) -> (super::world::World, Self) {
        let folder = Self::new();
        let root = world.service.signing_root();
        let public_key: String = root
            .public_key
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        std::fs::write(
            folder.0.with_extension("root.json"),
            json!({
                "key_id": root.key_id, "public_key": public_key,
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            folder.0.with_extension("keys.json"),
            world.service.signing_list(1),
        )
        .unwrap();
        (world, folder)
    }

    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("probe-{}-{number}", std::process::id());
        Self(Path::new(env!("CARGO_TARGET_TMPDIR")).join(name))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn log(&self) -> PathBuf {
        self.0.with_extension("log")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        let _ = std::fs::remove_dir_all(self.0.with_extension("files"));
        let _ = std::fs::remove_file(self.log());
        let _ = std::fs::remove_file(self.0.with_extension("root.json"));
        let _ = std::fs::remove_file(self.0.with_extension("keys.json"));
    }
}

/// The program while it runs.
pub struct Script {
    process: Child,
    input: Option<ChildStdin>,
    lines: Receiver<Value>,
    last: u64,
    log: PathBuf,
    /// Lines that nobody has waited for yet.
    kept: Vec<Value>,
    /// Both ways, in their order. Pages that come unasked aren't in it.
    pub transcript: Vec<String>,
}

impl Script {
    /// Starts the program without a line.
    pub fn starts(folder: &Folder) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_phone-probe"));
        let root = folder.0.with_extension("root.json");
        if root.exists() {
            command
                .arg("--root")
                .arg(root)
                .arg("--keys")
                .arg(folder.0.with_extension("keys.json"));
        }
        let mut process = command
            .arg("--log")
            .arg(folder.log())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the program is there");
        let out = BufReader::new(process.stdout.take().expect("it's piped"));
        let (sender, lines) = channel();
        std::thread::spawn(move || {
            for line in out.lines().map_while(Result::ok) {
                let line = serde_json::from_str(&line).expect("each line is JSON");
                if sender.send(line).is_err() {
                    return;
                }
            }
        });
        Self {
            input: process.stdin.take(),
            process,
            lines,
            last: 0,
            log: folder.log(),
            kept: Vec::new(),
            transcript: Vec::new(),
        }
    }

    /// Starts it and opens the phone in this folder. Returns what it says about the phone.
    pub fn opens(folder: &Folder) -> (Self, Value) {
        let mut script = Self::starts(folder);
        let phone = script.does("open", json!({"folder": folder.0}));
        (script, phone)
    }

    /// Writes a command. Returns its number.
    pub fn asks(&mut self, op: &str, members: Value) -> u64 {
        self.last += 1;
        let mut line = json!({"id": self.last, "op": op});
        let all = line.as_object_mut().expect("it's an object");
        all.extend(members.as_object().expect("members").clone());
        self.transcript.push(format!("> {line}"));
        let input = self.input.as_mut().expect("it runs");
        writeln!(input, "{line}").expect("it reads");
        self.last
    }

    /// The next line for which this is so.
    fn waits(&mut self, what: &str, is_it: impl Fn(&Value) -> bool) -> Value {
        if let Some(at) = self.kept.iter().position(&is_it) {
            return self.kept.remove(at);
        }
        let end = Instant::now() + LIMIT;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let Ok(line) = self.lines.recv_timeout(left) else {
                let log = std::fs::read_to_string(&self.log).unwrap_or_default();
                let last = self.kept.last();
                panic!("no {what}; {:#?}; {last:?}; {log}", self.transcript);
            };
            if line["event"].get("page").is_none() {
                self.transcript.push(format!("< {line}"));
            }
            if is_it(&line) {
                return line;
            }
            self.kept.push(line);
        }
    }

    /// The next event of a command with this member.
    pub fn hears(&mut self, id: u64, member: &str) -> Value {
        let mut line = self.waits(member, |line| {
            line["id"] == id && line["event"].get(member).is_some()
        });
        line["event"][member].take()
    }

    /// How a command has ended.
    pub fn end(&mut self, id: u64) -> Result<Value, Value> {
        let is_end = |line: &Value| line["id"] == id && line.get("event").is_none();
        let mut line = self.waits("end", is_end);
        match line.get_mut("ok") {
            Some(ok) => Ok(ok.take()),
            None => Err(line["error"].take()),
        }
    }

    /// A command that has to succeed.
    pub fn does(&mut self, op: &str, members: Value) -> Value {
        let id = self.asks(op, members);
        let end = self.end(id);
        end.unwrap_or_else(|why| panic!("{op}: {why}; {:#?}", self.transcript))
    }

    /// A command that has to fail. Returns its code and the whole error.
    pub fn fails(&mut self, op: &str, members: Value) -> (String, Value) {
        let id = self.asks(op, members);
        let Err(why) = self.end(id) else {
            panic!("{op} has succeeded; {:#?}", self.transcript);
        };
        let code = why["code"].as_str().expect("each error has a code");
        (code.to_owned(), why)
    }

    /// Every line that has gone in and that the program has said.
    pub fn transcript(&self) -> String {
        format!("{:?}", self.transcript)
    }

    /// Somebody kills it, without any warning.
    pub fn gets_killed(mut self) {
        self.process.kill().expect("it runs");
        self.process.wait().expect("it has ended");
    }

    /// The input ends, and the program with it. It has nothing to complain about.
    pub fn ends(mut self) {
        drop(self.input.take());
        let status = self.process.wait().expect("it ends");
        // The examples of the README come from here: `cargo test -p phone-probe --test probe -- --nocapture`.
        println!("{}", self.transcript.join("\n"));
        assert!(status.success(), "{status}");
        let mut complaints = String::new();
        let errors = self.process.stderr.as_mut().expect("it's piped");
        errors.read_to_string(&mut complaints).expect("it's text");
        assert_eq!(complaints, "");
    }
}

/// A test that has failed leaves no process behind.
impl Drop for Script {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
