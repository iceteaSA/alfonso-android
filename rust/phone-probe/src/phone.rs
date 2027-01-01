//! The core with everything that Kotlin does around it.

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::thread;
use std::time::Instant;

use fed_core::profile::RendezvousConfig;
use phone_all::{
    Artifacts, ArtifactsPage, Input, Journey, JourneyPage, OnArtifacts, OnJourney, Open,
    OpenArtifacts, OpenJourney, Page as Any,
};
use phone_core::chat_files::File as Attached;
use phone_core::phone_alerts::Alerts;
use phone_core::phone_approval::{Checked, NoCheck};
use phone_core::phone_chat::Aim;
use phone_core::phone_documents::Stored;
use phone_core::phone_feature::{AndroidEnd, Feature as _};
use phone_core::phone_join::{self, Page, Refusal as No, Trouble};
use phone_core::phone_question::DecimalMark;
use phone_core::phone_record::Computer;
use phone_core::{
    Answer, ApprovalKeyIs, Ask, Batch, Clock as _, Command, CommandId, ComputerKey, Computers,
    Config, Content, Cores, DemoKeys, End as Ended, FonsoId, Given, Handle, Kind, LibraryStore,
    MakeDriver, OnVoice, OpenChat, OpenPage, Outside, PageNumber, PhoneNetwork, Question, Refused,
    Signal, Sizes, Stage, View, Zeroizing,
};
use phone_net::Parts;
use serde_json::{Value, json};

use crate::attached::{copies, sum_of};
use crate::calling::Telephone;
use crate::chat::{Chat, Took};
use crate::clock::ComputerClock;
use crate::deeds::Deed;
use crate::features::wanted;
use crate::kept::{Kept, random};
use crate::lines::{self, Check, Op, PageName, Refusal};
use crate::log::Log;
use crate::over::Lost;
use crate::pages::Pages;
use crate::pass::{Pass, WithPass, from_google};
use crate::shown::{code, page, told};
use crate::speaking::Recorder;
use crate::traffic::TrafficLog;
use crate::until::{PhoneStands, phone_stands};

/// After so many panics in a row the program ends. On a phone, Kotlin has a page for that.
const PANICS: u32 = 3;

/// Nobody sees the pictures of the Fonsos here. They're fetched and drawn all the same, because the app does that, too.
const SIZES: Sizes = Sizes {
    dock: 48,
    sheet: 48,
    list: 48,
    call: 48,
    look: 48,
};

/// What the one loop hears.
pub enum Happens {
    Line(Zeroizing<String>),
    InputEnded,
    /// Something from the core with this number. The core gives the next thing only when this was taken, with the page that has to
    /// come whole, if there's one.
    Given(Handle, Given, Sender<Option<View>>),
    /// The driver has got the store, so what no page says can be read now. The pages can be there before. The number counts the
    /// cores of this process, because this can still come from the last one.
    StoreOpened(u32),
    /// What the command with this number has waited for on a thread of its own.
    Came(u64, Came),
}

/// What comes from a thread that works for one command. A command waits for one thing at a time.
pub enum Came {
    /// A file of a page of the web: where it lies, if it's to be had.
    PageFile(Option<PathBuf>),
    /// The files of the person lie in the app's folder, or why not.
    Files(Result<Vec<Attached>, Refusal>),
    /// A document was read from its beginning to its end: where it lies, the checksum of its bytes and how many there are. `None`
    /// when it can't be read.
    Document(Option<(PathBuf, String, u64)>),
}

/// One phone.
pub struct Phone {
    cores: Arc<Cores>,
    core: Handle,
    happens: Sender<Happens>,
    log: Log,
    trust: Option<crate::proof::AlternateTrust>,
    check: Check,
    /// The folder. `None` until the script has named it.
    pub kept: Option<Kept>,
    /// The store of the open core, which the driver got. The program reads from it what no page says: the phone's public key and
    /// the names of the computers.
    store: Arc<Mutex<Weak<LibraryStore>>>,
    /// How many cores were opened, and whether the store of the last one was read.
    opened: (u32, bool),
    /// The addresses that are tried beside those that the app knows by itself.
    addresses: Arc<Mutex<Vec<String>>>,
    pub pages: Pages,
    traffic: TrafficLog,
    /// The names of the paired computers.
    pub computers: Vec<String>,
    view: View,
    open: Option<OpenPage>,
    /// The pages of features that are open, the uppermost last.
    pub(crate) features: Vec<(&'static str, PageNumber)>,
    front: bool,
    is_locked: bool,
    /// All cores of this program count by the same one.
    clock: Arc<ComputerClock>,
    /// The number of the network that the phone is in, or none. It has no addresses, so the app knows of no private network.
    network: Option<u64>,
    /// How many networks there were.
    networks: u64,
    panics: u32,
    /// The commands that haven't ended.
    deeds: Vec<Deed>,
    /// The command whose pairing runs.
    pub pairing: Option<u64>,
    /// The command that is at the field in which the person writes. There's one field, so what several commands write goes through
    /// it one after the other, in the order of their lines.
    pub field: Option<u64>,
    /// Why the core has refused something.
    refused: HashMap<CommandId, String>,
    /// How the core's commands have ended whose end somebody waits for.
    ends: HashMap<CommandId, Option<Ended>>,
    /// The recorder.
    pub recorder: Recorder,
    /// Android's part of a call.
    pub telephone: Telephone,
    /// What has come from other threads, by the number of the command that waits.
    came: HashMap<u64, Came>,
    /// The list of what this Fonso has made is open, on the page with this number.
    artifacts: Option<(FonsoId, PageNumber)>,
    /// The open page about the move of a Fonso.
    journey: Option<(FonsoId, PageNumber)>,
    /// Nobody needs the document any more that lies over the chat, so the person can go back.
    may_go_back: bool,
    /// The person has gone from the search to one of its hits, so it's still open under the chat.
    pub at_a_hit: bool,
}

impl Phone {
    pub fn new(
        happens: Sender<Happens>,
        log: Log,
        trust: Option<crate::proof::AlternateTrust>,
    ) -> Self {
        Self {
            cores: Arc::new(Cores::new()),
            core: 0,
            happens,
            log,
            trust,
            check: Check::default(),
            kept: None,
            store: Arc::default(),
            opened: (0, false),
            addresses: Arc::default(),
            pages: Pages::default(),
            traffic: TrafficLog::new(),
            computers: Vec::new(),
            view: View::Home,
            open: None,
            features: Vec::new(),
            front: true,
            is_locked: false,
            clock: Arc::new(ComputerClock::new()),
            network: Some(1),
            networks: 1,
            panics: 0,
            deeds: Vec::new(),
            pairing: None,
            field: None,
            refused: HashMap::new(),
            ends: HashMap::new(),
            came: HashMap::new(),
            recorder: Recorder::default(),
            telephone: Telephone::default(),
            artifacts: None,
            journey: None,
            may_go_back: false,
            at_a_hit: false,
        }
    }

    // The core

    /// Opens a core in the folder, in place of an open one. With a pass, the next sign-in ends with it.
    pub fn opens(&mut self, mut pass: Option<Pass>) -> Result<(), Refusal> {
        let kept = self.kept.as_ref().ok_or_else(not_open)?;
        let service = service(&kept.control_url).ok_or_else(|| {
            let message = "\"control_url\" isn't the https address of a service";
            Refusal::new("bad_request", message)
        })?;
        let signing_keys = if phone_net::SigningKeys::is_cortexkit_service(&kept.control_url) {
            phone_net::SigningKeys::default()
        } else {
            self.trust
                .as_ref()
                .and_then(|trust| trust.for_service(&kept.control_url))
                .ok_or_else(|| {
                    Refusal::new(
                        "account_key_trust_required",
                        "this service needs its own --root and --keys",
                    )
                })?
        };
        let seed = random().map_err(|_| folder_failed())?;
        self.cores.close(self.core);
        *lock(&self.store) = Weak::new();
        if let View::Step | View::Search = self.view {
            // They were open in the last core. The chat under them is opened again.
            self.view = View::Chat;
        }
        self.at_a_hit = false;
        let opened = self.opened.0 + 1;
        self.opened = (opened, false);
        let config = Config {
            starts: 0,
            phone: phone_join::GivenNames {
                by_person: Some(kept.device_name.clone()),
                ..phone_join::GivenNames::default()
            },
            computers: Computers::Real,
            folder: kept.store(),
            cache_folder: kept.cache(),
            files_folder: kept.outgoing(),
            voice_folder: kept.recordings(),
            has_microphone: true,
            sizes: SIZES,
            app_version: concat!(env!("CARGO_PKG_VERSION"), " (0)").to_owned(),
            fresh_cache: self.panics > 1,
            front: self.front,
            view: self.view.clone(),
            open: self.open.clone(),
            decimal_mark: DecimalMark::Point,
            network: self.phone_network(),
            seed,
            on_screen: Vec::new(),
        };
        (*lock(&self.addresses)).clone_from(&kept.addresses);
        let (store, addresses) = (self.store.clone(), self.addresses.clone());
        let happens = self.happens.clone();
        let log = self.log.clone();
        let recorder = phone_core::recorder(&kept.cache(), self.clock.clone());
        let its_recorder = recorder.clone();
        let capture = self.traffic.capture(opened);
        let parts = move |its: Arc<LibraryStore>| {
            *lock(&store) = Arc::downgrade(&its);
            let _ = happens.send(Happens::StoreOpened(opened));
            let (log, addresses) = (log.clone(), addresses.clone());
            let (records, numbers) = (its_recorder.clone(), its_recorder.clone());
            Parts {
                store: its,
                service: service.clone(),
                signing_keys: signing_keys.clone(),
                // Nobody signs in there, see `pass`.
                sign_in: String::new(),
                more_addresses: Arc::new(move || lock(&addresses).clone()),
                record: Arc::new(move |line| {
                    phone_net::record(&line, &records);
                    log.line("net", &line);
                }),
                numbered: Arc::new(move |number, key| {
                    numbers.driver_calls(number, Computer::of(key.as_str()));
                }),
            }
        };
        let mut real = phone_net::maker_with_traffic(parts, self.traffic.observer(opened));
        let driver: MakeDriver = Box::new(move |reports, store| {
            let driver: Box<dyn phone_core::Driver> = match pass.take() {
                None => real(reports, store),
                Some(pass) => Box::new(WithPass::new(real(reports.clone(), store), pass, reports)),
            };
            capture.wraps(driver)
        });
        let log = self.log.clone();
        let outside = Outside {
            demo_keys: DemoKeys::default(),
            clock: self.clock.clone(),
            driver,
            record: Arc::new(move |note| log.line("core", &note)),
            recorder,
            alerts: Arc::new(Alerts::new(&kept.alerts(), env!("CARGO_PKG_VERSION"))),
            features: Arc::new(wanted),
            removes_computers: true,
        };
        self.pages = Pages::default();
        self.features.clear();
        (self.artifacts, self.journey) = (None, None);
        if let Some(OpenPage::Chat(chat)) = &self.open {
            // The core opens it again by itself.
            self.pages.chat = Some(Chat::opened(chat.fonso.clone(), None, None));
        }
        self.refused.clear();
        self.ends.clear();
        self.core = self.cores.open(config, outside);
        // Kotlin says these after each start.
        self.signal(Signal::Metered(false));
        self.signal(Signal::LocalNetwork(true));
        self.tells_of_the_lock();
        self.waits_for_the_core();
        Ok(())
    }

    /// A thread that takes from the core what it gives, one after the other.
    fn waits_for_the_core(&self) {
        let (cores, core, happens) = (self.cores.clone(), self.core, self.happens.clone());
        thread::spawn(move || {
            let (taken, is_taken) = channel();
            let mut again = None;
            loop {
                let given = cores.next_batch(core, again.take()).given;
                let is_last = match given {
                    Given::Nothing => continue,
                    Given::Closed => return,
                    Given::StartOver | Given::Stopped { gone: true, .. } => true,
                    _ => false,
                };
                let sent = happens.send(Happens::Given(core, given, taken.clone()));
                if sent.is_err() || is_last {
                    return;
                }
                let Ok(lost) = is_taken.recv() else { return };
                again = lost;
            }
        });
    }

    pub fn command(&mut self, kind: Kind) -> CommandId {
        self.command_about(None, kind)
    }

    /// A command whose end somebody waits for with [`take_end`](Self::take_end).
    pub fn asks(&mut self, computer: Option<ComputerKey>, kind: Kind) -> CommandId {
        let id = self.command_about(computer, kind);
        self.ends.insert(id, None);
        id
    }

    pub fn take_end(&mut self, command: CommandId) -> Option<Ended> {
        self.ends.get(&command)?.as_ref()?;
        self.ends.remove(&command)?
    }

    /// A command about something that is on this computer.
    pub fn command_about(&mut self, computer: Option<ComputerKey>, kind: Kind) -> CommandId {
        // The store remembers the numbers of an earlier run.
        let id = random().unwrap_or_default();
        self.cores.command(
            self.core,
            Command {
                id,
                again: false,
                computer,
                seen_revision: None,
                kind,
            },
        );
        id
    }

    /// A command whose end nobody waits for, not even the record.
    pub fn tells(&self, kind: Kind) {
        let command = Command {
            id: random().unwrap_or_default(),
            again: false,
            computer: None,
            seen_revision: None,
            kind,
        };
        self.cores.command(self.core, command);
    }

    fn signal(&self, signal: Signal) {
        self.cores.signal(self.core, signal);
    }

    /// Takes one thing from the core.
    pub fn takes(&mut self, core: Handle, given: Given, taken: &Sender<Option<View>>) {
        // What an earlier core has still given is about nothing any more.
        let mut lost = None;
        if core == self.core {
            match given {
                Given::Question(question) => self.answers(question),
                Given::Batch(batch) => lost = self.shows(batch),
                Given::Reply(reply) => {
                    if let Some(end) = self.ends.get_mut(&reply.id) {
                        *end = Some(reply.end);
                    } else if !matches!(reply.end, Ended::Done | Ended::Did(_)) {
                        self.refused.insert(reply.id, refusal_code(&reply.end));
                    }
                }
                Given::Recorder(order) => {
                    if let Some(id) = self.recorder.does(order) {
                        self.command(Kind::Voice(OnVoice::IsOff(id)));
                    }
                }
                Given::Call(order) => {
                    if let Some(report) = self.telephone.does(order) {
                        self.signal(Signal::Call(report));
                    }
                }
                Given::StartOver => self.has_left(),
                Given::Stopped { gone, .. } => self.has_stopped(gone),
                // The program has neither alerts nor pictures, and no key of a proof. It shows nothing of the account's own requests.
                Given::DeleteTheOld { .. }
                | Given::TakeAway(_)
                | Given::Alert { .. }
                | Given::Show(_)
                | Given::GoTo(_)
                | Given::AddingPlace { .. }
                | Given::Opens { .. }
                | Given::TakeBack(_)
                | Given::Nothing
                | Given::Closed => {}
            }
        }
        let _ = taken.send(lost);
    }

    /// What Android would answer.
    fn answers(&mut self, question: Question) {
        let answer = match question.ask {
            Ask::WrapKey(key) => match self.kept.as_mut().map(|kept| kept.wrap(&key)) {
                Some(Ok(wrapped)) => Answer::Key(Zeroizing::new(wrapped)),
                _ => Answer::Failed,
            },
            Ask::UnwrapKeys(wrapped) => {
                let key = self.kept.as_ref().and_then(|kept| kept.unwrap(&wrapped));
                key.map_or(Answer::Gone, Answer::Key)
            }
            Ask::ForAFeature(_) => Answer::ForAFeature(AndroidEnd::Cancelled),
            Ask::Check { .. } | Ask::CheckFor(_) | Ask::CheckAdding(_) | Ask::CheckToRun(_) => {
                Answer::Checked(match self.check {
                    Check::Yes => Checked::Verified,
                    Check::No => Checked::NotPossible(NoCheck::Other),
                    Check::Cancelled => Checked::Cancelled,
                })
            }
            Ask::SignIn(phone_join::Ask::Google { .. }) => Answer::SignIn(from_google()),
            Ask::SignIn(_) => Answer::SignIn(phone_join::AndroidAnswer::NotAvailable),
            // No Android holds this program's keys, so it can't prove that it's the genuine app. Everything goes on without it.
            Ask::NewProofKey { .. } | Ask::Sign { .. } => Answer::Failed,
            Ask::DeleteKey(_) => Answer::Deleted,
            // Nothing here can draw, so a photo goes as it is, also to a model that wants smaller ones.
            Ask::MakeSmaller(_) => Answer::Smaller(None),
            // For the same reason it has no approval key and never gets one.
            Ask::LookAtApprovalKey(_) | Ask::ApprovalKey { .. } => {
                Answer::ApprovalKey(ApprovalKeyIs::NoScreenLock)
            }
            Ask::SignApproval { .. } | Ask::TapKey { .. } | Ask::SignByTap { .. } => Answer::Failed,
        };
        self.command(Kind::Answer(question.number, answer));
    }

    /// Waits for a file of the open page on a thread of its own, as whoever draws a page does.
    pub fn asks_for_a_page_file(&self, id: u64, page: PageNumber, file: u64) {
        let (cores, core, happens) = (self.cores.clone(), self.core, self.happens.clone());
        let folder = self
            .kept
            .as_ref()
            .map(|kept| kept.cache().join("documents"));
        thread::spawn(move || {
            let find = || match cores.page_file(core, page, file)? {
                Stored::Own(path) => Some((PathBuf::from(&*path), None)),
                Stored::Folder(name) => Some((folder.as_ref()?.join(&*name), Some(name))),
                Stored::Memory => None,
            };
            let can_be_read = |path: &PathBuf| File::open(path).is_ok();
            let mut found = find();
            if let Some((path, Some(name))) = &found
                && !can_be_read(path)
            {
                cores.signal(core, Signal::DocumentGone(name.clone()));
                found = find();
            }
            let path = found.map(|(path, _)| path).filter(can_be_read);
            let _ = happens.send(Happens::Came(id, Came::PageFile(path)));
        });
    }

    /// Copies files of the person into the app's folder.
    pub fn copies(&self, id: u64, paths: Vec<String>) {
        let Some(folder) = self.kept.as_ref().map(Kept::outgoing) else {
            return;
        };
        let happens = self.happens.clone();
        thread::spawn(move || {
            let copied = copies(&paths, &folder);
            let _ = happens.send(Happens::Came(id, Came::Files(copied)));
        });
    }

    /// Reads a document as it lies on the phone. When it can't be read, the core hears of it, as from every screen, and brings it
    /// once more.
    pub fn reads_a_document(&self, id: u64, stored: Stored) {
        let (cores, core, happens) = (self.cores.clone(), self.core, self.happens.clone());
        let folder = self.kept.as_ref().map(Kept::cache);
        thread::spawn(move || {
            let (path, name) = match stored {
                Stored::Own(path) => (PathBuf::from(&*path), None),
                Stored::Folder(name) => {
                    let folder = folder.unwrap_or_default().join("documents");
                    (folder.join(&*name), Some(name))
                }
                // Only "Show all" gives this, which the probe never says. No file has this name.
                Stored::Memory => (PathBuf::new(), None),
            };
            let read = sum_of(&path).ok().map(|(sum, size)| (path, sum, size));
            if let (None, Some(name)) = (&read, name) {
                cores.signal(core, Signal::DocumentGone(name));
            }
            let _ = happens.send(Happens::Came(id, Came::Document(read)));
        });
    }

    pub fn came(&mut self, id: u64, what: Came) {
        // The command can be over meanwhile, and a script may use its number again.
        if self.deeds.iter().any(|deed| deed.id == id) {
            self.came.insert(id, what);
        }
    }

    pub fn take_what_came(&mut self, id: u64) -> Option<Came> {
        self.came.remove(&id)
    }

    /// Takes in a batch, and tells it.
    fn shows(&mut self, batch: Batch) -> Option<View> {
        if let Content::Document(_)
        | Content::Fields(_)
        | Content::Calls(_)
        | Content::Feature { .. } = &batch.content
        {
            // Only the command that has opened the document or the page of a feature, speaks into a field, or calls, says something
            // about it.
            return self.pages.take(batch);
        }
        if let Content::Commands(..) = &batch.content {
            // The commands of a script look at it, and the page of the chat has what an earlier run has left.
            return self.pages.take(batch);
        }
        if let Content::Chat(number, news) = batch.content {
            return match self.pages.chat.as_mut()?.take(number, *news) {
                Took::Nothing => None,
                Took::Lost => Some(View::Chat),
                Took::News(news) => {
                    lines::tell_all(json!({ "chat": news }));
                    None
                }
            };
        }
        let content = match batch.content {
            Content::Step(news) => {
                return self.is_over_the_chat(View::Step, |pages| pages.step.take(*news));
            }
            Content::Search(news) => {
                return self.is_over_the_chat(View::Search, |pages| pages.search.take(*news));
            }
            content => content,
        };
        let batch = Batch { content, ..batch };
        let name = match (&batch.view, &batch.content) {
            (View::App, _) => PageName::App,
            (View::Home, _) => PageName::Home,
            (View::Bell, _) => PageName::Bell,
            (View::Fonso(fonso), _) => PageName::Fonso {
                fonso: fonso.as_str().to_owned(),
            },
            (_, Content::Question(_, page)) => PageName::Question {
                question: page.question.as_str().to_owned(),
            },
            (_, Content::Approval { page, .. }) => PageName::Approval {
                approval: page.id.clone(),
                computer: None,
            },
            _ => return None,
        };
        let lost = self.pages.take(batch);
        if lost.is_none() {
            if name == PageName::App {
                self.looks_at_the_phone();
            }
            if let Some(page) = page(&self.pages, &name) {
                lines::tell_all(json!({ "page": page }));
            }
        }
        lost
    }

    /// Takes in a batch of a step or the search, and tells the page.
    fn is_over_the_chat(
        &mut self,
        view: View,
        take: impl FnOnce(&mut Pages) -> Result<bool, Lost>,
    ) -> Option<View> {
        match take(&mut self.pages) {
            Err(Lost) => return Some(view),
            Ok(false) => return None,
            Ok(true) => {}
        }
        let fonso = self.pages.chat.as_ref()?.fonso.as_str().to_owned();
        let words = None;
        let name = match view {
            View::Step => PageName::Step { fonso, words },
            _ => PageName::Search { fonso, words },
        };
        if let Some(page) = page(&self.pages, &name) {
            lines::tell_all(json!({ "page": page }));
        }
        None
    }

    pub fn store_opened(&mut self, opened: u32) {
        if self.opened.0 == opened {
            self.opened.1 = true;
            self.looks_at_the_phone();
        }
    }

    /// Notes what the page and the store say about the phone itself.
    fn looks_at_the_phone(&mut self) {
        let Some(app) = &self.pages.app else { return };
        if let Some(Page::SignIn {
            trouble: Some(Trouble::Refused(No::Declined | No::AccountDeleted | No::DeviceRemoved)),
            ..
        }) = app.joining
        {
            self.is_listed(false);
            return;
        }
        // While it leaves its account, the store is just being replaced.
        if !matches!(app.stage, Stage::NoComputer | Stage::Ready) {
            self.computers.clear();
            return;
        }
        let store = lock(&self.store).upgrade();
        let Some((membership, _)) = store.and_then(|store| store.members().ok()) else {
            return;
        };
        let names = membership.computers.into_iter().map(|its| its.name);
        self.computers = names.collect();
        let is_known = self
            .kept
            .as_ref()
            .is_some_and(|its| its.public_key.is_some());
        if !is_known {
            self.is_listed(true);
        }
    }

    /// Notes whether the account may have this phone on its list.
    pub fn is_listed(&mut self, maybe: bool) {
        let key = if maybe { self.public_key() } else { None };
        let Some(kept) = &mut self.kept else { return };
        if kept.maybe_listed == maybe && kept.public_key == key {
            return;
        }
        (kept.maybe_listed, kept.public_key) = (maybe, key);
        // When it can't be written, the script hears it from the next thing that needs the disk, and that is soon.
        let _ = kept.save();
    }

    /// The public key by which the account's list knows this phone. `None` before it has begun to join.
    pub fn public_key(&self) -> Option<String> {
        let store = lock(&self.store).upgrade();
        let keys = store.and_then(|store| store.device_keys().ok().flatten());
        let kept = || self.kept.as_ref()?.public_key.clone();
        keys.map(|keys| keys.public().to_hex()).or_else(kept)
    }

    /// Whether the phone surely has never asked to join: its keys are made before that.
    pub fn has_never_asked(&self) -> bool {
        let store = lock(&self.store).upgrade();
        let has_no_keys = store.is_some_and(|store| matches!(store.device_keys(), Ok(None)));
        // With a file that couldn't be read any more, the keys may be gone, too.
        let has_lost_them = self.pages.app.as_ref().is_none_or(|app| app.lost.is_some());
        has_no_keys && !has_lost_them
    }

    /// The phone has left its account, or was thrown out.
    fn has_left(&mut self) {
        self.is_listed(false);
        self.computers.clear();
        (self.view, self.open) = (View::Home, None);
        self.opens_again();
    }

    fn has_stopped(&mut self, gone: bool) {
        if !gone {
            return;
        }
        lines::tell_all(json!({"core_stopped": true}));
        for deed in std::mem::take(&mut self.deeds) {
            let why = Refusal::new(
                "core_stopped",
                "a panic in the core; its place is on standard error",
            );
            lines::end(Some(deed.id), Err(why));
        }
        (self.pairing, self.field) = (None, None);
        self.panics += 1;
        if self.panics >= PANICS {
            std::process::exit(1);
        }
        self.opens_again();
    }

    fn opens_again(&mut self) {
        if let Err(why) = self.opens(None) {
            lines::tell_all(json!({"cant_open": why.code}));
            std::process::exit(1);
        }
    }

    // The commands

    pub fn line(&mut self, line: &str) {
        if line.trim().is_empty() {
            return;
        }
        let asked = match lines::read(line) {
            Ok(asked) => asked,
            Err((id, why)) => return lines::end(id, Err(why)),
        };
        let id = asked.id;
        let at_once = match asked.op {
            Op::Open(_) if self.kept.is_some() => {
                let message = "one process is one phone; start another one";
                Err(Refusal::new("already_open", message))
            }
            Op::Open(open) => {
                self.check = open.check;
                match self.opens_folder(Path::new(&open.folder)) {
                    Ok(()) => return self.deeds.push(Deed::open(id, asked.time)),
                    Err(why) => Err(why),
                }
            }
            _ if self.kept.is_none() => Err(not_open()),
            Op::Front => {
                self.is_in_front(true);
                Ok(json!({}))
            }
            Op::Back => {
                self.is_in_front(false);
                Ok(json!({}))
            }
            Op::Network(network) => {
                self.networks += u64::from(network.there);
                self.network = network.there.then_some(self.networks);
                self.signal(Signal::Network(self.phone_network()));
                Ok(json!({}))
            }
            Op::Lock | Op::Unlock => {
                self.is_locked = matches!(asked.op, Op::Lock);
                self.tells_of_the_lock();
                Ok(json!({}))
            }
            Op::Presence => Ok(self.what_was_told()),
            Op::Traffic => Ok(self.traffic.take()),
            Op::State(name) => page(&self.pages, &name).ok_or_else(|| {
                let message = "this page isn't there; \"show\" brings it";
                Refusal::new("not_shown", message)
            }),
            op => return self.deeds.push(Deed::new(id, asked.time, op)),
        };
        lines::end(Some(id), at_once);
    }

    fn opens_folder(&mut self, folder: &Path) -> Result<(), Refusal> {
        self.kept = Some(Kept::open(folder).map_err(|_| folder_failed())?);
        let opened = self.opens(None);
        if opened.is_err() {
            self.kept = None;
        }
        opened
    }

    fn is_in_front(&mut self, front: bool) {
        self.front = front;
        self.signal(if front {
            Signal::Front(Vec::new())
        } else {
            Signal::Back
        });
    }

    fn tells_of_the_lock(&self) {
        self.signal(match self.is_locked {
            true => Signal::Locked,
            false => Signal::Unlocked,
        });
    }

    /// What each computer was told last about where the person is.
    fn what_was_told(&self) -> Value {
        let now = self.clock.now().steady;
        let app = self.pages.app.as_ref();
        let name_of = |key: &ComputerKey| {
            let row = app?.computers.iter().find(|row| row.key == *key)?;
            Some(row.name.name.to_string())
        };
        let all = self.cores.told_person(self.core).into_iter();
        let all = all.filter_map(|its| Some(told(&its, &name_of(&its.computer)?, now)));
        json!({ "computers": all.collect::<Vec<_>>() })
    }

    /// Whoever wants to do something in the app has to open it.
    pub fn comes_to_the_front(&mut self) {
        if !self.front {
            self.is_in_front(true);
        }
    }

    /// The person opens the page of a Fonso at what it runs on, where its moves stand. If it's open already, it's opened anew.
    pub fn opens_the_journey(&mut self, fonso: FonsoId) {
        let number = self.opens_a_feature(Open::Journey(OpenJourney {
            fonso: fonso.clone(),
        }));
        self.journey = Some((fonso, number));
    }

    pub fn does_in_the_journey(&mut self, did: OnJourney) {
        if let Some(number) = self.open_page_of(Journey::NAME) {
            self.does_at_a_feature(number, Input::Journey(did));
        }
    }

    /// The Fonso whose move the page is about, and the page once something of it is there.
    pub fn journey(&self) -> Option<(&FonsoId, Option<&JourneyPage>)> {
        let is_open = |number: &PageNumber| self.open_page_of(Journey::NAME) == Some(*number);
        let (fonso, number) = self.journey.as_ref().filter(|(_, its)| is_open(its))?;
        let page = match self.pages.features.with(*number) {
            Some(Any::Journey(page)) => Some(page),
            _ => None,
        };
        Some((fonso, page))
    }

    /// The person opens the page of a Fonso at what it has made. If this list is open already, it's opened anew.
    pub fn opens_the_artifacts(&mut self, fonso: FonsoId) {
        let number = self.opens_a_feature(Open::Artifacts(OpenArtifacts {
            fonso: fonso.clone(),
            is_in_front: true,
        }));
        self.artifacts = Some((fonso, number));
    }

    /// "Show older artifacts".
    pub fn wants_older_artifacts(&mut self) {
        if let Some(number) = self.open_page_of(Artifacts::NAME) {
            self.does_at_a_feature(number, Input::Artifacts(OnArtifacts::Older));
        }
    }

    /// The Fonso whose list is open, and the list once something of it is there.
    pub fn artifacts(&self) -> Option<(&FonsoId, Option<&ArtifactsPage>)> {
        let is_open = |number: &PageNumber| self.open_page_of(Artifacts::NAME) == Some(*number);
        let (fonso, number) = self.artifacts.as_ref().filter(|(_, its)| is_open(its))?;
        let page = match self.pages.features.with(*number) {
            Some(Any::Artifacts(page)) => Some(page),
            _ => None,
        };
        Some((fonso, page))
    }

    /// The person looks at this page.
    pub fn looks_at(&mut self, view: View, open: Option<OpenPage>) -> CommandId {
        self.closes_all_features();
        let before = self.pages.chat.take();
        self.pages.chat = match &open {
            Some(OpenPage::Chat(chat)) => Some(Chat::opened(chat.fonso.clone(), None, before)),
            // It only lies over the chat.
            Some(OpenPage::Document(_)) => before,
            _ => None,
        };
        self.may_go_back = false;
        self.at_a_hit = false;
        self.pages.step.closes();
        self.pages.search.closes();
        (self.view, self.open) = (view.clone(), open.clone());
        self.command(open.map_or(Kind::Show(view), Kind::Open))
    }

    /// Now this page is on the screen, over a chat that stays open, or it's that chat again.
    pub fn covers(&mut self, view: View) {
        self.may_go_back = false;
        self.view = view;
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn is_shown(&self, view: &View, open: Option<&OpenPage>) -> bool {
        // The list of a Fonso's artifacts lies over it, or the page about its move.
        let is_covered = [Artifacts::NAME, Journey::NAME]
            .iter()
            .any(|name| self.open_page_of(name).is_some());
        self.view == *view && self.open.as_ref() == open && !is_covered
    }

    /// Whether the page that was opened last is this one.
    pub fn has_open(&self, page: &OpenPage) -> bool {
        self.open.as_ref() == Some(page)
    }

    /// Nobody needs this document any more. It stays open until somebody wants the page below it.
    pub fn is_done_with(&mut self, document: &OpenPage) {
        self.may_go_back = self.has_open(document);
    }

    /// Whether a chat is on the screen, or under a step or the search. What is known of one that a document covers can be old.
    pub fn is_in_a_chat(&self) -> bool {
        matches!(self.view, View::Chat | View::Step | View::Search)
    }

    /// The person wants to see or do something in this chat, and only a document that nobody needs any more lies over it.
    pub fn goes_back_to_the_chat(&mut self, named: &str) {
        let Some(chat) = self.pages.chat.as_ref().filter(|_| self.may_go_back) else {
            return;
        };
        let fonso = chat.fonso.clone();
        if self.pages.names(&fonso, named) {
            self.looks_at(View::Chat, Some(chat_page(fonso)));
        }
    }

    pub fn was_refused(&mut self, command: CommandId) -> Option<String> {
        self.refused.remove(&command)
    }

    /// From now on these are tried as well, at the next pairing and whenever a computer is looked for.
    pub fn tries(&mut self, addresses: Vec<String>) {
        let Some(kept) = &mut self.kept else { return };
        let before = kept.addresses.len();
        for address in addresses {
            if !kept.addresses.contains(&address) {
                kept.addresses.push(address);
            }
        }
        if kept.addresses.len() > before {
            // When it can't be written, the next thing that needs the disk says so.
            let _ = kept.save();
        }
        (*lock(&self.addresses)).clone_from(&kept.addresses);
    }

    fn phone_network(&self) -> Option<PhoneNetwork> {
        self.network.map(|number| PhoneNetwork {
            connections: [number].into(),
            addresses: Vec::new(),
            // The library finds it by itself where this program runs.
            proxy: None,
        })
    }

    /// How the phone stands. `None` while nobody knows it yet.
    pub fn stands(&self) -> Option<PhoneStands> {
        // The home page is there before the store can be read as a whole.
        phone_stands(&self.pages).filter(|_| self.opened.1)
    }

    /// Something has happened, or a moment has come. Each command looks whether it can go on.
    pub fn goes_on(&mut self) {
        let now = Instant::now();
        // One that ends can let another one go on.
        loop {
            let deeds = std::mem::take(&mut self.deeds);
            let before = deeds.len();
            let mut left = Vec::with_capacity(before);
            for mut deed in deeds {
                match deed.goes_on(self, now) {
                    None => left.push(deed),
                    Some(end) => {
                        self.pairing.take_if(|its| *its == deed.id);
                        self.field.take_if(|its| *its == deed.id);
                        self.came.remove(&deed.id);
                        lines::end(Some(deed.id), end);
                    }
                }
            }
            // One that leaves the account ends all others that sign in or pair.
            let is_leaving = left.iter().any(Deed::leaves);
            left.retain(|deed| {
                let goes = is_leaving && deed.is_in_the_way();
                if goes {
                    self.pairing.take_if(|its| *its == deed.id);
                    let why = Refusal::new("leaving", "the phone is leaving its account");
                    lines::end(Some(deed.id), Err(why));
                }
                !goes
            });
            self.deeds = left;
            if self.deeds.len() == before || self.deeds.is_empty() {
                return;
            }
        }
    }

    pub fn wake_at(&self) -> Option<Instant> {
        self.deeds.iter().map(Deed::wake_at).min()
    }
}

/// The chat of a Fonso, where the person left it.
pub fn chat_page(fonso: FonsoId) -> OpenPage {
    OpenPage::Chat(OpenChat {
        fonso,
        aim: Aim::Usual,
    })
}

/// Why a command wasn't done, in the word that says the most.
pub fn refusal_code(end: &Ended) -> String {
    match end {
        Ended::Refused(Refused::Code(word)) => word.clone(),
        Ended::Refused(Refused::Files(why)) => code(why),
        Ended::Refused(Refused::Photo(why)) => code(why),
        Ended::Refused(Refused::Voice(why)) => code(why),
        Ended::Refused(why) => code(why),
        end => code(end),
    }
}

/// A plain address only leads to a service of a test on this very computer.
fn service(address: &str) -> Option<RendezvousConfig> {
    let is_here = ["http://127.0.0.1:", "http://[::1]:"];
    let is_here = is_here.iter().any(|begin| address.starts_with(begin));
    RendezvousConfig::for_service(address, is_here).ok()
}

pub fn not_open() -> Refusal {
    Refusal::new("not_open", "the first line of each run is \"open\"")
}

pub fn folder_failed() -> Refusal {
    Refusal::new("folder", "the folder can't be read or written")
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
