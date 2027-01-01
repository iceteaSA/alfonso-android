//! `phone-probe`: the app without its screens, for tests against real computers. One process is one phone, and a script is its person.
//!
//! The work loop, the driver and the store are the app's own, unchanged. What Kotlin does around them is done here: it opens the core,
//! takes each page, answers the core's questions to Android, and does what the person wants.
//!
//! | File | What it does |
//! |---|---|
//! | `lines` | the commands and their ends as JSON lines |
//! | `phone` | the core with everything around it |
//! | `deeds` | what each command does, page by page |
//! | `talking` | the same for the commands in a chat |
//! | `speaking` | a voice message from a WAV file, and the recorder |
//! | `calling` | a call with a Fonso, up to the answer of its provider |
//! | `running` | the same for the commands with "/" of a chat |
//! | `models` | the model of a Fonso, and choosing another one |
//! | `features` | the pages that the core doesn't know, as far as a command opens them |
//! | `noticing` | the same for the notices in the bell |
//! | `roomy` | the same for making a room and changing who is in one |
//! | `opened` | the same for a document that a row of a chat names |
//! | `made` | what a Fonso has made |
//! | `pages`, `shown`, `until` | the pages, the pages as JSON, what can be waited for |
//! | `chat`, `rows` | the page of a chat, and its rows as JSON |
//! | `attached` | files from a path of this computer, on their way beside a message or an answer |
//! | `pass` | signing in with a token |
//! | `kept`, `clock`, `log` | the folder, the time, the app's record |
//!
//! Three threads: this one decides everything, one reads the lines, and one for each core waits for what the core gives. While a file
//! is waited for, copied or read, there is one more for it.

mod attached;
mod calling;
mod chat;
mod clock;
mod deeds;
mod features;
mod kept;
mod lines;
mod log;
mod made;
mod models;
mod moves;
mod noticing;
mod opened;
mod over;
mod pages;
mod pass;
mod phone;
mod proof;
mod roomy;
mod rows;
mod running;
mod shown;
mod speaking;
mod spending;
mod talking;
mod threads;
mod traffic;
mod until;

use std::fs::OpenOptions;
use std::io::BufRead as _;
use std::path::PathBuf;
use std::process::exit;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use zeroize::Zeroizing;

use crate::log::Log;
use crate::phone::{Happens, Phone};
use crate::proof::AlternateTrust;

/// For somebody who has started it in the wrong way.
const USAGE: &str = "phone-probe [--log <file>] [--root <file> --keys <file>], and then one command as JSON in each line; see its README";

fn main() {
    // The words of a panic can hold what somebody has written, so only its place is said.
    std::panic::set_hook(Box::new(|panic| {
        if let Some(place) = panic.location() {
            eprintln!("a panic at {}:{}", place.file(), place.line());
        }
    }));
    let Some((log, trust)) = arguments() else {
        eprintln!("{USAGE}");
        exit(2);
    };
    let (sender, happens) = channel();
    let its = sender.clone();
    thread::spawn(move || read_lines(&its));
    work(Phone::new(sender, log, trust), &happens);
}

fn arguments() -> Option<(Log, Option<AlternateTrust>)> {
    let mut arguments = std::env::args_os().skip(1);
    let (mut log, mut root, mut keys) = (None, None, None);
    while let Some(name) = arguments.next() {
        let into = match name.to_str()? {
            "--log" => &mut log,
            "--root" => &mut root,
            "--keys" => &mut keys,
            _ => return None,
        };
        if into.replace(PathBuf::from(arguments.next()?)).is_some() {
            return None;
        }
    }
    let trust = match (root, keys) {
        (Some(root), Some(keys)) => Some(AlternateTrust::read(&root, &keys)?),
        (None, None) => None,
        _ => return None,
    };
    let file = match log {
        Some(path) => Some(
            OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)
                .ok()?,
        ),
        None => None,
    };
    Some((Log::new(file), trust))
}

fn read_lines(happens: &Sender<Happens>) {
    let mut input = std::io::stdin().lock();
    loop {
        let mut line = Zeroizing::new(String::new());
        // What isn't UTF-8 can't be JSON, and whoever sends it isn't a script of ours.
        let is_end = !matches!(input.read_line(&mut line), Ok(length) if length > 0);
        let message = if is_end {
            Happens::InputEnded
        } else {
            Happens::Line(line)
        };
        if happens.send(message).is_err() || is_end {
            return;
        }
    }
}

fn work(mut phone: Phone, happens: &Receiver<Happens>) {
    loop {
        let wait = phone.wake_at().map_or(Duration::from_secs(3_600), |at| {
            at.saturating_duration_since(Instant::now())
        });
        match happens.recv_timeout(wait) {
            Ok(Happens::Line(line)) => phone.line(&line),
            // An app that Android ends isn't asked either. Nothing is closed and nobody says goodbye.
            Ok(Happens::InputEnded) => exit(0),
            Ok(Happens::Given(core, given, taken)) => phone.takes(core, given, &taken),
            Ok(Happens::StoreOpened(opened)) => phone.store_opened(opened),
            Ok(Happens::Came(id, what)) => phone.came(id, what),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        phone.goes_on();
    }
}
