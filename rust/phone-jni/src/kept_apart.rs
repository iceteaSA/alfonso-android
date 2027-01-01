//! Whether a demo stays among itself: no socket, no file outside of its folder, and no question to Android.
//!
//! It runs in the library as people have it, with the real driver beside the demo. The functions of the system that open a socket or a
//! file have another one in front of them in this test program: whoever calls them is written down, also the libraries in C. So
//! nobody can go past it by being quick.

// Taking the place of a function of the system can only be unsafe. It's in no app.
#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_int, c_uint};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use phone_bytes::Opening;
use phone_core::phone_approval::{State as ApprovalState, Tap};
use phone_core::phone_chat::{Aim, Row as ChatRow, Says};
use phone_core::phone_question::{Answering, DecimalMark, Settled, State};
use phone_core::{
    Batch, CallOrder, Command, ComputerKey, Computers, Config, Content, End, FonsoId, Given,
    Handle, Kind, ListChange, NeedsKey, OnAccount, OnApproval, OnJoining, OnLeaving, OnQuestion,
    OpenChat, OpenPage, PageInput, PhoneNetwork, Post, Refused, RoomId, Signal, Sizes, Stage,
    ToFonso, View,
};

use crate::bridge::BRIDGE;

static SOCKETS: AtomicUsize = AtomicUsize::new(0);
/// Every file that was opened for writing, and every folder that was made.
static WRITTEN: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// What is written down belongs to the whole program, so only one of the tests here runs at a time.
static ONE: Mutex<()> = Mutex::new(());

/// SAFETY of all functions here: they have the form of those whose place they take, and hand on what they get to the system
/// itself. The callers keep the promises of the originals, such as a path that ends in a zero.
fn is_written(path: *const c_char) {
    let path = unsafe { CStr::from_ptr(path) };
    let path = PathBuf::from(path.to_string_lossy().into_owned());
    let mut written = WRITTEN.lock().unwrap_or_else(PoisonError::into_inner);
    written.push(path);
}

#[unsafe(no_mangle)]
extern "C" fn socket(domain: c_int, kind: c_int, protocol: c_int) -> c_int {
    SOCKETS.fetch_add(1, Ordering::SeqCst);
    unsafe { libc::syscall(libc::SYS_socket, domain, kind, protocol) as c_int }
}

/// The system's `open` looks at `mode` only when it makes a file. It's handed on as it came. Rust can't write a function that may be called
/// with or without it, and on these processors it makes no difference.
#[allow(invalid_runtime_symbol_definitions)]
#[unsafe(no_mangle)]
extern "C" fn open(path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    if flags & (libc::O_WRONLY | libc::O_RDWR | libc::O_CREAT) != 0 {
        is_written(path);
    }
    unsafe { libc::syscall(libc::SYS_openat, libc::AT_FDCWD, path, flags, mode) as c_int }
}

#[unsafe(no_mangle)]
extern "C" fn open64(path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    open(path, flags, mode)
}

#[unsafe(no_mangle)]
extern "C" fn mkdir(path: *const c_char, mode: c_uint) -> c_int {
    is_written(path);
    unsafe { libc::syscall(libc::SYS_mkdirat, libc::AT_FDCWD, path, mode) as c_int }
}

/// What the pages have said so far, as far as this test needs it.
struct Phone {
    handle: Handle,
    last_command: u64,
    fonso: Option<FonsoId>,
    stage: Option<Stage>,
    bell: Vec<NeedsKey>,
    computer: Option<ComputerKey>,
    question: Option<(u64, phone_core::phone_question::Page)>,
    approval: Option<(u64, phone_core::phone_approval::Page)>,
    works: bool,
    chat: Vec<ChatRow>,
    posts: usize,
    ends: Vec<(u64, End)>,
}

impl Phone {
    fn opens(folder: &Path) -> Self {
        let handle = BRIDGE.open_as(&opening(folder, Computers::Demo));
        Self {
            handle: handle.expect("a demo in its folder"),
            last_command: 0,
            fonso: None,
            stage: None,
            bell: Vec::new(),
            computer: None,
            question: None,
            approval: None,
            works: false,
            chat: Vec::new(),
            posts: 0,
            ends: Vec::new(),
        }
    }

    fn does(&mut self, kind: Kind) -> u64 {
        self.does_at(None, kind)
    }

    fn does_at(&mut self, computer: Option<ComputerKey>, kind: Kind) -> u64 {
        self.last_command += 1;
        let command = Command {
            id: self.last_command,
            again: false,
            computer,
            seen_revision: None,
            kind,
        };
        BRIDGE.cores.command(self.handle, command);
        self.last_command
    }

    fn until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        let end = Instant::now() + Duration::from_secs(60);
        while !is_so(self) {
            assert!(Instant::now() < end, "never happened: {what}");
            match BRIDGE.cores.next_batch(self.handle, None).given {
                Given::Batch(batch) => self.takes(batch),
                Given::Reply(reply) => self.ends.push((reply.id, reply.end)),
                Given::Nothing => {}
                Given::Question(question) => panic!("the demo asks Android: {question:?}"),
                // Every core gives this order first. In a demo there's no call that Android could end.
                Given::Call(CallOrder::HangUpAll) => {}
                other => panic!("{what}: {other:?}"),
            }
        }
    }

    fn takes(&mut self, batch: Batch) {
        match batch.content {
            Content::App(facts) => self.stage = Some(facts.stage),
            Content::Home(ListChange::Fresh(rows), _) => {
                self.fonso = rows
                    .into_iter()
                    .find(|row| row.name.as_deref() == Some("Juniper"))
                    .map(|row| row.fonso);
            }
            Content::Home(ListChange::Changes(steps), _) => {
                for step in steps {
                    if let phone_core::Change::Put { row, .. } | phone_core::Change::Replace(row) =
                        step
                        && row.name.as_deref() == Some("Juniper")
                    {
                        self.fonso = Some(row.fonso);
                    }
                }
            }
            Content::Bell(change, _) => {
                let rows = match change {
                    ListChange::Fresh(rows) => rows,
                    ListChange::Changes(steps) => {
                        let rows = steps.into_iter().filter_map(|step| match step {
                            phone_core::Change::Put { row, .. } => Some(row),
                            _ => None,
                        });
                        rows.collect()
                    }
                };
                self.computer = rows
                    .first()
                    .map(|row| row.computer.clone())
                    .or(self.computer.take());
                self.bell.extend(rows.into_iter().map(|row| row.key));
            }
            Content::Question(number, page) => self.question = Some((number, *page)),
            Content::Approval { number, page, .. } => self.approval = Some((number, *page)),
            Content::Room(news) => {
                self.posts += match news.rows {
                    ListChange::Fresh(rows) => rows.len(),
                    ListChange::Changes(steps) => steps.len(),
                };
            }
            Content::Chat(_, batch) => {
                self.works = batch.facts.works;
                if batch.is_new {
                    self.chat.clear();
                }
                phone_core::phone_chat::apply(&mut self.chat, &batch.changes)
                    .expect("chat changes follow one another");
            }
            _ => {}
        }
    }
}

fn opening(home: &Path, computers: Computers) -> Opening {
    let size = 48;
    Opening {
        config: Config {
            starts: 0,
            phone: phone_core::phone_join::GivenNames::default(),
            computers,
            folder: home.join("store"),
            cache_folder: home.join("cache"),
            sizes: Sizes {
                dock: size,
                sheet: size,
                list: size,
                call: size,
                look: size,
            },
            app_version: "1".into(),
            fresh_cache: false,
            files_folder: home.join("outgoing"),
            voice_folder: home.join("voice"),
            has_microphone: false,
            front: true,
            view: View::Home,
            open: None,
            decimal_mark: DecimalMark::Point,
            network: Some(PhoneNetwork::default()),
            seed: 1,
            on_screen: Vec::new(),
        },
        alerts_folder: home.join("alerts"),
        world: None,
    }
}

fn has_a_choice(page: &phone_core::phone_question::Page) -> bool {
    match &page.answering {
        Some(Answering::Plain { options, .. }) => options.iter().any(|its| its.is_chosen),
        _ => false,
    }
}

fn a_folder(name: &str) -> PathBuf {
    let name = format!("alfonso-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the test");
    folder
}

#[test]
fn a_demo_opens_no_socket_writes_only_into_its_folder_and_asks_android_nothing() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let top = a_folder("kept-apart");
    let home = top.join("demo");
    let before = WRITTEN.lock().unwrap_or_else(PoisonError::into_inner).len();
    let mut phone = Phone::opens(&home);
    BRIDGE.cores.signal(phone.handle, Signal::Metered(false));
    phone.until("the pages are there", |phone| {
        phone.stage == Some(Stage::Ready) && phone.fonso.is_some() && phone.bell.len() == 2
    });
    let fonso = phone.fonso.clone().expect("a Fonso");

    phone.does(Kind::Open(OpenPage::Chat(OpenChat {
        fonso: fonso.clone(),
        aim: Aim::Usual,
    })));
    phone.until("the chat is there", |phone| !phone.chat.is_empty());
    phone.does(Kind::Send(ToFonso {
        fonso: fonso.clone(),
        text: "Hello?".into(),
        edition: 0,
        files: Vec::new(),
    }));
    phone.until("it works", |phone| phone.works);
    phone.until("it has answered", |phone| {
        !phone.works && phone.chat.iter().any(|row| {
            matches!(&row.says, Says::Words(words) if words.words.plain().contains("you'd see every step in this chat."))
        })
    });

    phone.does(Kind::Open(OpenPage::Question {
        question: "ask_1f5087db919ced5c".into(),
        sender: None,
    }));
    phone.until("the question is there", |phone| phone.question.is_some());
    let (page, _) = phone.question.clone().expect("the page");
    let chose = OnQuestion::Chose {
        question: None,
        option: "Keep the later train".into(),
    };
    phone.does(Kind::OnPage(page, PageInput::Question(chose)));
    phone.until("the option is chosen", |phone| {
        phone
            .question
            .as_ref()
            .is_some_and(|(_, its)| has_a_choice(its))
    });
    // The page takes "Send" only half a second after the choice, so that nobody sends with a double tap.
    std::thread::sleep(Duration::from_millis(600));
    let seen = phone.question.as_ref().expect("the page").1.number;
    let send = OnQuestion::Send { page: seen };
    phone.does(Kind::OnPage(page, PageInput::Question(send)));
    phone.until("it's answered", |phone| {
        let state = phone.question.as_ref().map(|(_, page)| &page.state);
        matches!(state, Some(State::Settled(Settled::Answered { .. })))
    });

    let key = phone.bell.iter().find_map(|key| match key {
        NeedsKey::Approval(key) => Some(key.clone()),
        NeedsKey::Question(_) | NeedsKey::Feature(_) => None,
    });
    phone.does(Kind::Open(OpenPage::Approval(key.expect("an approval"))));
    phone.until("the approval is there", |phone| phone.approval.is_some());
    // Nor does a new card take a tap at once: it could have come under the finger.
    std::thread::sleep(Duration::from_millis(800));
    let (number, page) = phone.approval.clone().expect("the page");
    let tap = Tap {
        version: page.version,
        choices: page.choices,
        option: "approve".into(),
    };
    phone.does(Kind::OnPage(
        number,
        PageInput::Approval(OnApproval::Tap(tap)),
    ));
    phone.until("it's allowed", |phone| {
        let state = phone.approval.as_ref().map(|(_, page)| &page.state);
        matches!(state, Some(ApprovalState::Settled(_)))
    });

    let room = RoomId::from("rm_1f1c5b2fad778434");
    phone.does(Kind::Show(View::Room(room.clone())));
    phone.until("the room is there", |phone| phone.posts >= 2);
    phone.posts = 0;
    let post = Post {
        room,
        text: "I'll bring a spare key.".into(),
        edition: 0,
        urgent: false,
        answers: None,
    };
    let post = phone.does_at(phone.computer.clone(), Kind::Post(post));
    phone.until("the post has its end", |phone| {
        phone.ends.iter().any(|(id, _)| *id == post)
    });
    let end = phone.ends.iter().find(|(id, _)| *id == post);
    assert_eq!(end.map(|(_, end)| end), Some(&End::Done));

    // Everything that would lead to a real account.
    for kind in [
        Kind::Leave(OnLeaving::Yes),
        Kind::Leave(OnLeaving::Anyway(17)),
        Kind::RemovePhone(23),
        Kind::Unpair(OnLeaving::Yes),
        Kind::Account(OnAccount::SetUp),
        Kind::Joining(OnJoining::Scanned(phone_core::phone_join::Secret::new(
            "a code",
        ))),
    ] {
        let what = format!("{kind:?}");
        let id = phone.does(kind);
        phone.until(&what, |phone| phone.ends.iter().any(|(its, _)| *its == id));
        let refused = End::Refused(Refused::Code("not_in_the_demo".into()));
        let end = phone.ends.iter().find(|(its, _)| *its == id);
        assert_eq!(end.map(|(_, end)| end), Some(&refused), "{what}");
    }
    for view in [
        View::Details(fonso.clone()),
        View::Fonso(fonso),
        View::Permissions,
        View::Bell,
    ] {
        let id = phone.does(Kind::Show(view));
        phone.until("the page is shown", |phone| {
            phone.ends.iter().any(|(its, _)| *its == id)
        });
    }
    BRIDGE.cores.signal(phone.handle, Signal::Back);
    let id = phone.does(Kind::KeysAgain);
    phone.until("it's in the back", |phone| {
        phone.ends.iter().any(|(its, _)| *its == id)
    });
    BRIDGE.close(phone.handle);

    assert_eq!(SOCKETS.load(Ordering::SeqCst), 0, "sockets were opened");
    let written = WRITTEN.lock().unwrap_or_else(PoisonError::into_inner)[before..].to_vec();
    assert!(
        written.len() > 5,
        "nobody has written anything: {written:?}"
    );
    let outside: Vec<&PathBuf> = written
        .iter()
        .filter(|path| !path.starts_with(&home) && !path.starts_with("/dev"))
        .collect();
    assert_eq!(outside, Vec::<&PathBuf>::new(), "outside of {home:?}");

    // The demo is over with its folder, and the next one begins anew.
    fs::remove_dir_all(&home).expect("it can be deleted");
    let left: Vec<_> = fs::read_dir(&top).expect("a folder").collect();
    assert!(left.is_empty(), "{left:?}");
    let mut next = Phone::opens(&home);
    next.until("the question waits again", |phone| phone.bell.len() == 2);
    BRIDGE.close(next.handle);
    let _ = fs::remove_dir_all(&top);
}

/// Neither may stand in the place of the other, whatever Kotlin says.
#[test]
fn a_demo_and_the_real_app_never_share_a_folder() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let top = a_folder("not-shared");
    let app = top.join("app");
    let demo = top.join("demo");
    let is_opened = |opening: &Opening| match BRIDGE.open_as(opening) {
        Ok(handle) => {
            BRIDGE.close(handle);
            true
        }
        Err(_) => false,
    };
    assert!(!is_opened(&opening(&app, Computers::Demo)));
    assert!(!is_opened(&opening(&demo, Computers::Real)));
    let mut mixed = opening(&demo, Computers::Demo);
    mixed.alerts_folder = app.join("alerts");
    assert!(!is_opened(&mixed));
    mixed.alerts_folder = demo.join("../app/alerts");
    assert!(!is_opened(&mixed));
    mixed.alerts_folder = demo.join("alerts");
    assert!(is_opened(&mixed));
    assert!(!app.exists());
    let _ = fs::remove_dir_all(&top);
}
