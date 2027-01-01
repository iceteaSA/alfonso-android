//! The five functions without Java: cores by their numbers, and their threads.

use std::collections::{BTreeSet, HashMap};
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use phone_alerts::Alerts;
use phone_documents::Stored;
use phone_record::Recorder;
use phone_views::{ApprovalKey, FonsoId};

use crate::clock::{Alarm, Clock};
use crate::coloring;
use crate::demo::DemoKeys;
use crate::documents::asked;
use crate::documents::folder::{self, Folder, Shelf};
use crate::documents::player::Videos;
use crate::documents::{self, Bench, Documenting, Papers, RowsNews, Video, reading};
use crate::driver::MakeDriver;
use crate::features::MakeFeatures;
use crate::kotlin::{Command, Config, Given, Kind, Next, Note, Signal, View};
use crate::left::Left;
use crate::notes::ShownText;
use crate::noting;
use crate::pages::{PageNumber, Unarrived};
use crate::pictures;
use crate::pictures::drawing::{Library, Painter};
use crate::pictures::easel::{self, Artist, Begin, Easel};
use crate::presence::ToldPerson;
use crate::reader::{self, Desk, Reader};
use crate::record_page;
use crate::shared::{Alive, Look, Shared, words_of};
use crate::storing::{Job, Storing};
use crate::voicing::measuring;
use crate::work::{Message, Work};
use crate::work_loop::WorkLoop;

/// Takes the lines for the app's record. It's called on the thread of the work loop, so it must not wait for anything.
pub type Record = Arc<dyn Fn(Note) + Send + Sync>;

/// What a core needs from outside.
pub struct Outside {
    /// The time.
    pub clock: Arc<dyn Clock>,
    /// Makes what talks to the computers.
    pub driver: MakeDriver,
    /// Hears what has happened. It's for the log of the phone's system.
    pub record: Record,
    /// The record that the person can look at. What the core notes gets into it by itself. **There is one for the whole process,** because
    /// whoever talks to the computers and whoever handles an alert write into it, too.
    pub recorder: Arc<Recorder>,
    /// The alerts of this phone. **There is one for the whole process:** whoever handles an alert that arrives uses the same one, so
    /// the two never wait for each other's lock.
    pub alerts: Arc<Alerts>,
    /// The keys of a demo. A core with [real](crate::Computers::Real) computers never looks at them.
    pub demo_keys: DemoKeys,
    /// Makes the pages that the core doesn't know. A core with none of them works, too.
    pub features: MakeFeatures,
    /// Whether a computer can be removed from the account here. **The app always has it,** and the account's service still decides whether
    /// it offers this. Tests about something else leave it out, so that nothing of it is asked there. A core with
    /// [invented](crate::Computers::Demo) computers never offers it.
    pub removes_computers: bool,
}

/// The number of an open core.
pub type Handle = i64;

/// All open cores of a process.
///
/// A handle is a number that is looked up and not an address. So a late call finds nothing, instead of memory that belongs
/// to somebody else by now.
#[derive(Default)]
pub struct Cores {
    last: AtomicI64,
    cores: Mutex<HashMap<Handle, Arc<Core>>>,
}

impl Cores {
    /// No core yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a core. It always gives a number: what goes wrong is told by [`next_batch`](Self::next_batch).
    pub fn open(&self, config: Config, outside: Outside) -> Handle {
        self.open_with(config, outside, Arc::new(Library))
    }

    /// For tests: a core for which somebody else draws.
    #[doc(hidden)]
    pub fn open_with(&self, config: Config, outside: Outside, painter: Arc<dyn Painter>) -> Handle {
        let handle = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        let core = Arc::new(Core::open(config, outside, painter));
        self.lock().insert(handle, core);
        handle
    }

    /// Ends a core and waits until its threads are gone, at most two seconds. Nothing happens for a number without a core.
    pub fn close(&self, handle: Handle) {
        // The lock is given back before the wait, so that nobody else waits for a core that hangs.
        let core = self.lock().remove(&handle);
        if let Some(core) = core {
            core.shared.close(&core.inbox, &core.alarm());
        }
    }

    /// Gives the core a command. It returns at once and says nothing: the answer is a reply.
    pub fn command(&self, handle: Handle, command: Command) {
        if let Some(core) = self.find(handle) {
            core.command(command);
        }
    }

    /// Tells the core what has happened to the app or the phone. It returns at once.
    pub fn signal(&self, handle: Handle, signal: Signal) {
        if let Some(core) = self.find(handle) {
            core.signal(signal);
        }
    }

    /// Waits for the next thing for the app. To be called by one thread, again and again.
    ///
    /// `again` names a page whose last batch couldn't be used. The page comes whole then. In front, the call returns within
    /// 20 seconds even when nothing has happened. In the back it waits without an end.
    pub fn next_batch(&self, handle: Handle, again: Option<View>) -> Next {
        match self.find(handle) {
            Some(core) => core.next(again),
            None => Next {
                given: Given::Closed,
                loop_ran: 0,
            },
        }
    }

    /// The approval that the person has on the screen just now and that needs no alert, for
    /// [`Alerts::alert_beside`](phone_alerts::Alerts::alert_beside). It's a change of settings: their page goes over to each newer card by
    /// itself, and each of these cards comes with an alert, too. It returns at once and can be asked from any thread.
    pub fn card_in_front(&self, handle: Handle) -> Option<ApprovalKey> {
        self.find(handle)?.shared.card_in_front()
    }

    /// The video of the open document, for Android's player, while the page is [`Playing`](phone_documents::State::Playing) or
    /// shows a whole one. `None` for a page that isn't open any more. After a "Try again" it's another one.
    ///
    /// The player reads on a thread of its own and never through the work loop.
    pub fn video(&self, handle: Handle, page: PageNumber) -> Option<Video> {
        self.find(handle)?.videos.of(page)
    }

    /// Waits for a file of the page of the web that is open, by its number in [`WebPage::files`](phone_documents::WebPage::files), and
    /// says where it lies. It's called on a thread that is there for nothing else, never on the one of the screen.
    ///
    /// `None` when it isn't to be had: no such file, one that can't be loaded, a page that is closed or was replaced by a newer one,
    /// a core that ends. The page gets the same empty answer for all of them. **It returns after 30 seconds at the latest.**
    ///
    /// Android may delete a file at any time. When it can't be opened, say
    /// [`Signal::DocumentGone`](crate::Signal::DocumentGone) and call this once more. The core first looks whether the file is really
    /// gone and holds the second call back until then, because the same missing file would be named again otherwise. **That time
    /// counts within the 30 seconds of the call.** So a file that has to be loaded again has a little less than 30 seconds to come,
    /// and nobody waits longer.
    pub fn page_file(&self, handle: Handle, page: PageNumber, file: u64) -> Option<Stored> {
        // The core is let go before the wait, so that a call never keeps it alive.
        let inbox = self.find(handle)?.inbox.clone();
        asked::ask(&inbox, page, file)
    }

    /// For tests.
    #[doc(hidden)]
    pub fn look(&self, handle: Handle) -> Option<Look> {
        self.find(handle).map(|core| core.shared.look())
    }

    /// What each computer was told last about where the person is, also after its session. The screens never need it. It's for a test with
    /// real computers, because these tell no phone what they have heard.
    #[doc(hidden)]
    pub fn told_person(&self, handle: Handle) -> Vec<ToldPerson> {
        self.find(handle)
            .map_or_else(Vec::new, |core| core.shared.told_person())
    }

    fn find(&self, handle: Handle) -> Option<Arc<Core>> {
        self.lock().get(&handle).cloned()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Handle, Arc<Core>>> {
        self.cores.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One core, as the calls from outside see it.
struct Core {
    shared: Arc<Shared>,
    inbox: Sender<Message>,
    videos: Arc<Videos>,
}

/// A core that nobody closes ends, too.
impl Drop for Core {
    fn drop(&mut self) {
        self.shared.end(&self.inbox);
    }
}

/// What a core consists of. The loop has the messages, the storage its jobs, and the drawing thread the artist.
struct Parts {
    core: Core,
    messages: Receiver<Message>,
    jobs: (Sender<Job>, Receiver<Job>),
    storing: Storing,
    artist: Artist,
    reader: Reader,
    documents: ForDocuments,
}

/// What the two threads of the documents do. The folder keeps its unfinished files from one thread to the next.
#[derive(Clone)]
struct ForDocuments {
    folder: Arc<Mutex<Folder>>,
    reader: reading::Reader,
}

impl ForDocuments {
    fn in_the_folder<T>(&self, work: impl FnOnce(&mut Folder) -> T) -> T {
        work(&mut self.folder.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Parts {
    fn new(config: &Config, outside: &mut Outside, painter: Arc<dyn Painter>) -> Self {
        let clock = Arc::new(crate::clock::AgeClock::new(
            outside.clock.clone(),
            config.starts,
        ));
        outside.clock = clock.clone();
        let (inbox, messages) = channel();
        let shelf = Shelf::default();
        let left = Left::default();
        Self {
            core: Core {
                shared: Shared::new(config, clock.clone()),
                inbox,
                videos: Arc::default(),
            },
            messages,
            jobs: channel(),
            storing: Storing::new(
                config,
                clock.clone(),
                outside.alerts.clone(),
                shelf.clone(),
                left.clone(),
            ),
            artist: Artist {
                folder: pictures::folder::Folder::below(&config.cache_folder, left.clone()),
                painter,
                clock,
            },
            reader: Reader::below(&config.cache_folder),
            documents: ForDocuments {
                folder: Arc::new(Mutex::new(Folder::below(&config.cache_folder, shelf))),
                reader: reading::Reader::below(&config.cache_folder, left),
            },
        }
    }
}

/// What begins the threads that are there only while they have something to do.
struct Threads {
    drawing: Begin,
    laying_out: reader::Begin,
    in_the_folder: documents::Begin<folder::Job>,
    reading: documents::Begin<reading::Job>,
    coloring: documents::Begin<coloring::Job>,
    measuring: documents::Begin<measuring::Measure>,
    recording: documents::Begin<record_page::Job>,
}

fn work_loop(
    config: Config,
    mut outside: Outside,
    core: (Arc<Shared>, Sender<Message>, Arc<Videos>),
    messages: Receiver<Message>,
    jobs: Sender<Job>,
    threads: Threads,
) -> WorkLoop {
    let (shared, inbox, videos) = core;
    let (record, recorder) = (outside.record, outside.recorder.clone());
    outside.record = Arc::new(move |note| {
        recorder.write(noting::words(&note));
        record(note);
    });
    let clock = outside.clock.clone();
    let now = clock.now();
    let bell = inbox.clone();
    let easel = Easel::new(threads.drawing, inbox.clone());
    let desk = Desk::new(threads.laying_out, inbox.clone());
    let parts = documents::Parts {
        clock: clock.clone(),
        inbox: inbox.clone(),
        folder: Bench::new(threads.in_the_folder),
        reader: Bench::new(threads.reading),
        videos,
    };
    let papers = Papers::new(
        Documenting::new(parts, &config.cache_folder),
        Bench::new(threads.coloring),
    );
    WorkLoop {
        work: Work::new(
            config,
            outside,
            shared.clone(),
            inbox,
            jobs,
            (
                easel,
                desk,
                papers,
                Bench::new(threads.measuring),
                Bench::new(threads.recording),
            ),
            now,
        ),
        messages,
        shared,
        clock,
        alarm: Alarm::new(move || {
            let _ = bell.send(Message::Wake);
        }),
    }
}

/// Begins a thread that counts as one of the core. The end of the core is only known when it's gone.
fn spawn(
    shared: &Arc<Shared>,
    name: &str,
    work: impl FnOnce(Arc<Shared>) + Send + 'static,
) -> io::Result<()> {
    let alive = Alive::new(shared);
    let thread = thread::Builder::new().name(name.into()).spawn(move || {
        // `alive` goes last, when everything of the thread is gone and its end is known.
        let alive = alive;
        work(alive.shared());
    });
    thread.map(drop)
}

/// Makes the drawing threads of a core, one after the other, each when there is something to draw.
///
/// None of them can end the core. What the library does wrong costs one picture, see [`Artist`], and a phone that has no
/// room for another thread shows its Fonsos without new faces.
fn drawing_threads(shared: &Arc<Shared>, inbox: &Sender<Message>, artist: Artist) -> Begin {
    let (shared, inbox) = (shared.clone(), inbox.clone());
    let mut is_first = true;
    Box::new(move |to_do| {
        let (inbox, artist) = (inbox.clone(), artist.clone());
        let tells = std::mem::take(&mut is_first);
        let work = move |shared: Arc<Shared>| {
            if let Err(why) = easel::stand_behind_the_others()
                && tells
            {
                let _ = inbox.send(Message::Note(Note::DrawsAmongTheOthers(why)));
            }
            for job in to_do {
                if shared.has_ended() {
                    break;
                }
                let Some(done) = artist.work(job, || shared.has_ended()) else {
                    break;
                };
                let _ = inbox.send(Message::Drawn(done));
            }
        };
        spawn(&shared, "core-pictures", work).is_ok()
    })
}

/// Makes the threads for some part of the documents, one after the other. Each does what comes, and says after each job what
/// became of it.
fn threads_for<J: Send + 'static, D: 'static>(
    (shared, inbox): (&Arc<Shared>, &Sender<Message>),
    name: &'static str,
    work: impl Fn(J) -> D + Clone + Send + 'static,
    message: fn(D) -> Message,
) -> documents::Begin<J> {
    let (shared, inbox) = (shared.clone(), inbox.clone());
    Box::new(move |to_do| {
        let (inbox, work) = (inbox.clone(), work.clone());
        let work = move |shared: Arc<Shared>| {
            for job in to_do {
                if shared.has_ended() {
                    break;
                }
                let _ = inbox.send(message(work(job)));
            }
        };
        spawn(&shared, name, work).is_ok()
    })
}

/// Makes the threads that lay out documents for the notes, one after the other, each when there is something to read.
fn reading_threads(shared: &Arc<Shared>, inbox: &Sender<Message>, reader: Reader) -> reader::Begin {
    let (shared, inbox) = (shared.clone(), inbox.clone());
    Box::new(move |to_do| {
        let (inbox, reader) = (inbox.clone(), reader.clone());
        let work = move |shared: Arc<Shared>| {
            for job in to_do {
                if shared.has_ended() {
                    break;
                }
                let _ = inbox.send(Message::HasRead(reader.work(job)));
            }
        };
        spawn(&shared, "core-notes", work).is_ok()
    })
}

impl Core {
    fn command(&self, command: Command) {
        if matches!(command.kind, Kind::ReportContent(_)) {
            return self.shared.queue_content_report(&self.inbox, command);
        }
        // When the loop is gone, nobody reads it.
        let _ = (self.inbox).send(Message::Command(command, self.shared.now()));
    }

    fn signal(&self, signal: Signal) {
        self.shared.queue_signal(&self.inbox, signal);
    }

    fn open(config: Config, mut outside: Outside, painter: Arc<dyn Painter>) -> Self {
        let Parts {
            core,
            messages,
            jobs: (jobs, to_do),
            mut storing,
            artist,
            reader,
            documents,
        } = Parts::new(&config, &mut outside, painter);

        let inbox = core.inbox.clone();
        core.spawn("core-store", move |_| {
            let work = AssertUnwindSafe(|| {
                loop {
                    let job = match to_do.try_recv() {
                        Ok(job) => job,
                        Err(TryRecvError::Disconnected) => break,
                        // Room is given back to the phone only while nobody waits for the storage, a little at a time.
                        Err(TryRecvError::Empty) if storing.gives_room_back() => continue,
                        Err(TryRecvError::Empty) => match to_do.recv() {
                            Ok(job) => job,
                            Err(_) => break,
                        },
                    };
                    if let Some(stored) = storing.work(job) {
                        let _ = inbox.send(Message::Stored(stored));
                    }
                    storing.clear_up();
                }
            });
            if let Err(panic) = catch_unwind(work) {
                let _ = inbox.send(Message::StoreGone(words_of(panic)));
            }
        });

        let (inbox, videos) = (core.inbox.clone(), core.videos.clone());
        core.spawn("core-loop", move |shared| {
            let its = (&shared, &inbox);
            let (folder, reading) = (documents.clone(), documents.reader);
            let recorder = outside.recorder.clone();
            let threads = Threads {
                drawing: drawing_threads(&shared, &inbox, artist),
                laying_out: reading_threads(&shared, &inbox, reader),
                in_the_folder: threads_for(
                    its,
                    "core-folder",
                    move |job| folder.in_the_folder(|folder| folder.work(job)),
                    Message::InTheFolder,
                ),
                reading: threads_for(
                    its,
                    "core-documents",
                    move |job| reading.work(job),
                    Message::ReadADocument,
                ),
                coloring: threads_for(
                    its,
                    "core-colors",
                    |job| {
                        // Nobody waits for colors. Should Android not allow it, they come all the same.
                        let _ = easel::stand_behind_the_others();
                        coloring::Job::work(job)
                    },
                    Message::Colored,
                ),
                measuring: threads_for(its, "core-voice", measuring::work, Message::Measured),
                recording: threads_for(
                    its,
                    "core-its-record",
                    move |job| record_page::work(&recorder, job),
                    Message::OfTheRecord,
                ),
            };
            let parts = (shared.clone(), inbox, videos);
            let work = move || work_loop(config, outside, parts, messages, jobs, threads).run();
            if let Err(panic) = catch_unwind(AssertUnwindSafe(work)) {
                shared.stop(words_of(panic));
            }
        });
        core
    }

    fn spawn(&self, name: &str, work: impl FnOnce(Arc<Shared>) + Send + 'static) {
        if let Err(error) = spawn(&self.shared, name, work) {
            self.shared.stop(format!("no thread: {error}"));
        }
    }

    fn next(&self, again: Option<View>) -> Next {
        let next = || self.shared.next(again, &self.inbox, &self.alarm());
        catch_unwind(AssertUnwindSafe(next)).unwrap_or_else(|panic| {
            // The loop may be well, but something for the app is lost. So it ends like after a panic of its own.
            let why = words_of(panic);
            self.shared.stop(why.clone());
            self.shared.end(&self.inbox);
            Next {
                given: Given::Stopped { gone: false, why },
                loop_ran: self.shared.look().loop_ran,
            }
        })
    }

    /// Wakes a thread that waits in one of the calls from outside.
    fn alarm(&self) -> Arc<Alarm> {
        let shared = Arc::downgrade(&self.shared);
        Alarm::new(move || {
            if let Some(shared) = shared.upgrade() {
                shared.ring();
            }
        })
    }
}

/// A core without threads. A test does each step of the loop and of the storage when it wants to, so a random run with the
/// same seed is the same run.
///
/// Everything but the waiting is the same code as in a real core. Dropping it is the end of the process: what the storage
/// hasn't begun is lost.
#[doc(hidden)]
pub struct Stepped {
    core: Core,
    work_loop: WorkLoop,
    storing: Storing,
    to_do: Receiver<Job>,
    hold_add_writes: bool,
    add_write: Option<Job>,
    artist: Artist,
    /// What each drawing thread would have got.
    drawing: Receiver<Receiver<easel::Job>>,
    /// The one that would be there now.
    easel: Option<Receiver<easel::Job>>,
    /// The same for the thread that reads documents.
    reader: Reader,
    reading: Receiver<Receiver<reader::Job>>,
    desk: Option<Receiver<reader::Job>>,
    /// The same for the two threads of the documents.
    documents: ForDocuments,
    folder: SteppedThread<folder::Job>,
    reads: SteppedThread<reading::Job>,
    colors: SteppedThread<coloring::Job>,
    /// The same for the one that measures recordings.
    measures: SteppedThread<measuring::Measure>,
    /// The same for the one of the record.
    records: SteppedThread<record_page::Job>,
    recorder: Arc<Recorder>,
}

/// A thread that does a job only when a test says so.
struct SteppedThread<J> {
    /// What each thread would have got.
    threads: Receiver<Receiver<J>>,
    /// The one that would be there now.
    now: Option<Receiver<J>>,
}

impl<J: Send + 'static> SteppedThread<J> {
    fn new() -> (documents::Begin<J>, Self) {
        let (begin, threads) = channel();
        let begin = Box::new(move |to_do| begin.send(to_do).is_ok());
        (begin, Self { threads, now: None })
    }

    fn next(&mut self) -> Option<J> {
        loop {
            match self.now.as_ref().map(Receiver::try_recv) {
                Some(Ok(job)) => return Some(job),
                Some(Err(TryRecvError::Empty)) => return None,
                // That thread has gone.
                Some(Err(TryRecvError::Disconnected)) | None => {
                    self.now = Some(self.threads.try_recv().ok()?);
                }
            }
        }
    }
}

impl Stepped {
    /// Opens a core.
    pub fn open(config: Config, mut outside: Outside, painter: Arc<dyn Painter>) -> Self {
        let Parts {
            core,
            messages,
            jobs: (jobs, to_do),
            storing,
            artist,
            reader,
            documents,
        } = Parts::new(&config, &mut outside, painter);
        let parts = (core.shared.clone(), core.inbox.clone(), core.videos.clone());
        let (threads, drawing) = channel();
        let begin: Begin = Box::new(move |to_do| threads.send(to_do).is_ok());
        let (threads, reading) = channel();
        let begin_reading: reader::Begin = Box::new(move |to_do| threads.send(to_do).is_ok());
        let (in_the_folder, folder) = SteppedThread::new();
        let (begin_documents, reads) = SteppedThread::new();
        let (coloring, colors) = SteppedThread::new();
        let (measuring, measures) = SteppedThread::new();
        let (recording, records) = SteppedThread::new();
        let recorder = outside.recorder.clone();
        let threads = Threads {
            drawing: begin,
            laying_out: begin_reading,
            in_the_folder,
            reading: begin_documents,
            coloring,
            measuring,
            recording,
        };
        let mut work_loop = work_loop(config, outside, parts, messages, jobs, threads);
        work_loop.turn(None);
        Self {
            work_loop,
            core,
            storing,
            to_do,
            hold_add_writes: false,
            add_write: None,
            artist,
            drawing,
            easel: None,
            reader,
            reading,
            desk: None,
            documents,
            folder,
            reads,
            colors,
            measures,
            records,
            recorder,
        }
    }

    /// This version of a document is on the screen, for a test about its notes that opens no document.
    pub fn shows_a_text(&self, shown: ShownText) {
        let _ = self.core.inbox.send(Message::ShowsAText(shown));
    }

    /// Whether a job tells removed computers that this phone has left, in place of [`DEPARTS`](crate::DEPARTS).
    pub fn departs(&mut self, departs: bool) {
        self.work_loop.work.back_jobs.departs(departs);
    }

    /// Show the add-computer entry in the stepped harness when its fake service offers it.
    pub fn enable_adding(&mut self) {
        self.work_loop.work.adding.enable_for_test();
    }

    /// See [`Cores::command`].
    pub fn command(&self, command: Command) {
        self.core.command(command);
    }

    /// See [`Cores::signal`].
    pub fn signal(&self, signal: Signal) {
        self.core.signal(signal);
    }

    /// See [`Cores::card_in_front`].
    pub fn card_in_front(&self) -> Option<ApprovalKey> {
        self.core.shared.card_in_front()
    }

    /// See [`Cores::told_person`].
    pub fn told_person(&self) -> Vec<ToldPerson> {
        self.core.shared.told_person()
    }

    /// See [`signal`](Self::signal), for another thread.
    pub fn signaller(&self) -> impl Fn(Signal) + Send + use<> {
        let inbox = self.core.inbox.clone();
        let shared = Arc::downgrade(&self.core.shared);
        move |signal| {
            if let Some(shared) = shared.upgrade() {
                shared.queue_signal(&inbox, signal);
            }
        }
    }

    /// One turn of the loop, if a message waits or a moment has come. Says whether there was one.
    pub fn turn(&mut self) -> bool {
        let first = self.work_loop.messages.try_recv().ok();
        let runs = first.is_some() || self.work_loop.is_due();
        if runs {
            self.work_loop.turn(first);
        }
        runs
    }

    /// Whoever waits for the next batch asks the loop whether it still runs, as [`Cores::next_batch`] does.
    pub fn ask(&self) {
        let _ = self.core.inbox.send(Message::Wake);
    }

    /// One job of the storage. Says whether there was one.
    pub fn store(&mut self) -> bool {
        if self.add_write.is_some() {
            return false;
        }
        let Ok(job) = self.to_do.try_recv() else {
            return self.storing.gives_room_back();
        };
        if self.hold_add_writes
            && matches!(
                job,
                Job::Adding(
                    _,
                    _,
                    crate::adding::StoreOrder::Begin { .. }
                        | crate::adding::StoreOrder::Finish { .. }
                        | crate::adding::StoreOrder::Write(_)
                )
            )
        {
            self.add_write = Some(job);
            return true;
        }
        self.store_step(job);
        true
    }

    fn store_step(&mut self, job: Job) {
        if let Some(stored) = self.storing.work(job) {
            let _ = self.core.inbox.send(Message::Stored(stored));
        }
        self.storing.clear_up();
    }

    /// Pause the storage thread before each addition write, to test killing the process there.
    pub fn hold_add_writes(&mut self) {
        self.hold_add_writes = true;
    }

    /// Whether a write is paused before it reaches the file.
    pub fn has_add_write(&self) -> bool {
        self.add_write.is_some()
    }

    /// Write to the file, leaving its answer queued for the next turn of the core.
    pub fn perform_add_write(&mut self) {
        let job = self.add_write.take().expect("an addition write is paused");
        self.store_step(job);
    }

    /// One job of the drawing thread. Says whether there was one.
    pub fn draw(&mut self) -> bool {
        loop {
            let next = self.easel.as_ref().map(Receiver::try_recv);
            match next {
                Some(Ok(job)) => {
                    if let Some(done) = self.artist.work(job, || false) {
                        let _ = self.core.inbox.send(Message::Drawn(done));
                    }
                    return true;
                }
                Some(Err(TryRecvError::Empty)) => return false,
                // That thread has gone.
                Some(Err(TryRecvError::Disconnected)) | None => {
                    self.easel = self.drawing.try_recv().ok();
                    if self.easel.is_none() {
                        return false;
                    }
                }
            }
        }
    }

    /// One job of the thread that reads documents. Says whether there was one.
    pub fn read(&mut self) -> bool {
        loop {
            let next = self.desk.as_ref().map(Receiver::try_recv);
            match next {
                Some(Ok(job)) => {
                    let done = self.reader.work(job);
                    let _ = self.core.inbox.send(Message::HasRead(done));
                    return true;
                }
                Some(Err(TryRecvError::Empty)) => return false,
                // That thread has gone.
                Some(Err(TryRecvError::Disconnected)) | None => {
                    self.desk = self.reading.try_recv().ok();
                    if self.desk.is_none() {
                        return false;
                    }
                }
            }
        }
    }

    /// One job of the thread that has the folder of documents. Says whether there was one.
    pub fn works_in_the_folder(&mut self) -> bool {
        let Some(job) = self.folder.next() else {
            return false;
        };
        let done = self.documents.in_the_folder(|folder| folder.work(job));
        let _ = self.core.inbox.send(Message::InTheFolder(done));
        true
    }

    /// One job of the thread that reads documents. Says whether there was one.
    pub fn reads_a_document(&mut self) -> bool {
        let Some(job) = self.reads.next() else {
            return false;
        };
        let done = self.documents.reader.work(job);
        let _ = self.core.inbox.send(Message::ReadADocument(done));
        true
    }

    /// One job of the thread for the colors of code. Says whether there was one.
    pub fn colors_code(&mut self) -> bool {
        let Some(job) = self.colors.next() else {
            return false;
        };
        let _ = self.core.inbox.send(Message::Colored(job.work()));
        true
    }

    /// One job of the thread that measures recordings. Says whether there was one.
    pub fn measures_a_recording(&mut self) -> bool {
        let Some(job) = self.measures.next() else {
            return false;
        };
        let done = measuring::work(job);
        let _ = self.core.inbox.send(Message::Measured(done));
        true
    }

    /// One job of the thread of the record. Says whether there was one.
    pub fn works_on_the_record(&mut self) -> bool {
        let Some(job) = self.records.next() else {
            return false;
        };
        let done = record_page::work(&self.recorder, job);
        let _ = self.core.inbox.send(Message::OfTheRecord(done));
        true
    }

    /// From now on so many bytes are free on the phone, and the folder of documents takes nothing or everything. The second one
    /// is about the notes of its files.
    pub fn documents_have_room(&mut self, free: Option<u64>, takes: bool, takes_notes: bool) {
        self.documents.in_the_folder(|folder| {
            folder.free = free;
            folder.is_full = !takes;
            folder.takes_no_notes = !takes_notes;
        });
    }

    /// These rows of a chat are near the screen, or the chat is closed. The page of a chat will say it from inside.
    pub fn rows_are_near(
        &self,
        chat: phone_documents::Chat,
        rows: Option<Vec<phone_documents::Row>>,
    ) {
        let _ = self.core.inbox.send(Message::Near(chat, rows));
    }

    /// The rows that whoever shows a chat has got since the last call: the answers, and then what has changed.
    pub fn take_rows(&mut self) -> Vec<RowsNews> {
        let papers = &mut self.work_loop.work.papers;
        let mut rows = std::mem::take(&mut papers.shown_rows);
        rows.extend(papers.documenting.take_rows());
        rows
    }

    /// The same as [`Cores::page_file`] without the wait: the end comes here. It's closed after it, or instead of it when the file
    /// isn't to be had.
    pub fn asks_for_a_file(&self, page: PageNumber, file: u64) -> Receiver<Option<Stored>> {
        let (caller, end) = channel();
        let _ = (self.core.inbox).send(Message::PageNeeds(page, file, caller));
        end
    }

    /// See [`Cores::video`].
    pub fn video(&self, page: PageNumber) -> Option<Video> {
        self.core.videos.of(page)
    }

    /// What loading and keeping documents has cost this core since it was opened.
    pub fn work_of_the_documents(&self) -> crate::documents::DocumentWork {
        self.work_loop.work.papers.documenting.work()
    }

    /// Whether there would be a drawing thread now.
    pub fn has_drawing_thread(&self) -> bool {
        self.work_loop.work.has_drawing_thread()
    }

    /// The storage refuses everything from now on with this error, or works again.
    pub fn storage_fails(&mut self, error: Option<phone_store::Error>) {
        self.storing.fails = error;
    }

    /// Begin the next leaving action at the end of the number space, without issuing earlier offers.
    pub fn exhaust_leaving_numbers(&mut self) {
        self.work_loop.work.leaving_number = u64::MAX;
    }

    /// The next thing for the app, if there is one.
    pub fn next(&self, again: Option<View>) -> Option<Given> {
        self.core.shared.next_now(again, &self.core.inbox)
    }

    /// When the loop has to run although no message waits.
    pub fn wake_at(&self) -> Option<phone_views::Millis> {
        self.work_loop.work.wake_at()
    }

    /// The messages to this Fonso that its chat doesn't show yet. The page of a chat isn't here yet, which will have them.
    pub fn messages_of(&self, fonso: &FonsoId) -> Vec<Unarrived> {
        let doing = self.work_loop.work.doing.as_ref();
        doing.map_or_else(Vec::new, |doing| doing.messages_of(fonso))
    }

    /// What a computer shows of a chat, as its page will read it.
    pub fn chat_shows(&self, shows: chat_outbox::ChatShows) {
        let _ = self.core.inbox.send(Message::ChatShows(shows));
    }

    /// How many bytes of texts are held for the open step.
    pub fn held_for_the_step(&self) -> usize {
        let chatting = self.work_loop.work.chats.chatting.as_ref();
        chatting.map_or(0, |chatting| chatting.held_for_the_step())
    }

    /// What the rows of the open chat have cost so far.
    pub fn work_of_the_chat(&self) -> phone_chat::Work {
        let chatting = self.work_loop.work.chats.chatting.as_ref();
        chatting.map(|chatting| chatting.work()).unwrap_or_default()
    }

    /// The Fonsos of whose messages there was something new to show since the last call.
    pub fn news_of_messages(&mut self) -> BTreeSet<FonsoId> {
        std::mem::take(&mut self.work_loop.work.chats.news)
    }

    /// See [`Cores::look`].
    pub fn look(&self) -> Look {
        self.core.shared.look()
    }
}
