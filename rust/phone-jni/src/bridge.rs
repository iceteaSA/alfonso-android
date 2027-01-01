//! The functions on bytes, without Java.

use std::collections::{HashMap, HashSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use phone_bytes::{AlertSays, Arrived, Bytes, Came, Does, Malformed, Opening, Sent};
use phone_core::phone_alerts::{Action, Alerts, Answer, Message, Now, OpenKey};
use phone_core::phone_record::{Line, Recorder};
use phone_core::{
    Clock, Computers, Cores, Filled, Given, Handle, Kind, Millis, Next, OnFeature, Outside,
    PageNumber, Video, VideoIsOver, Zeroizing,
};

use crate::clock::PhoneClock;
use crate::driver::Drivers;
use crate::record;

/// The one of this process.
pub(crate) static BRIDGE: LazyLock<Bridge> =
    LazyLock::new(|| Bridge::new(cfg!(feature = "test-hooks")));

/// So many videos can still be asked about.
const MOST_VIDEOS: usize = 4;

/// The answers of [`Bridge::fill`] that are no count of bytes. `LoadingVideo.kt` has the same numbers.
pub(crate) const NOT_YET: i32 = 0;
pub(crate) const AT_THE_END: i32 = -1;
pub(crate) const IS_OVER: i32 = -2;

/// A video that was given to a player. "Try again" gives the page another one, and the old player must not read from that.
struct Playing {
    number: i64,
    core: Handle,
    fills: Fills,
}

/// Who has the bytes.
#[derive(Clone)]
pub(crate) enum Fills {
    Real(Video),
    #[cfg(feature = "test-hooks")]
    Planted(crate::hooks::Planting),
}

pub(crate) struct Bridge {
    pub(crate) cores: Cores,
    drivers: Drivers,
    /// The numbers of cores that couldn't be opened, because the bytes of their configuration couldn't be read, and the last
    /// of these numbers. They are below zero, where no real core has one.
    unopened: Mutex<(Handle, HashSet<Handle>)>,
    /// The alerts by their folder. An app has one folder, and so there's one of them for the whole process, also when a core follows
    /// another: whoever handles an alert that arrives has to use the same one.
    alerts: Mutex<HashMap<PathBuf, Arc<Alerts>>>,
    /// What Kotlin has of the features' pages, by core.
    sent: Mutex<HashMap<Handle, Sent>>,
    /// Pages of features that were closed, until the thread that writes them has seen it. The main thread closes them, and it never
    /// waits for one that is being written.
    closed: Mutex<Vec<(Handle, PageNumber)>>,
    /// The records by Android's cache folder. There's one of each for the whole process, for the same reason. The one of a demo isn't here,
    /// see [`recorder_of_a_demo`].
    recorders: Mutex<HashMap<PathBuf, Arc<Recorder>>>,
    /// The core that is open now beside the alerts in this folder.
    beside: Mutex<HashMap<PathBuf, Handle>>,
    /// The number that was given last, and the videos that the player may still ask about, the newest at the end.
    videos: Mutex<(i64, VecDeque<Playing>)>,
    /// Bytes that can't be read are a mistake in the app. A test has to notice it at once. In an app they're refused.
    is_strict: bool,
    #[cfg(feature = "test-hooks")]
    pub planted: crate::hooks::Planted,
}

/// The record of a demo. It belongs to one core and has no thread of its own, unlike the one of the app: that thread gathers lines for some
/// seconds and doesn't end with the core, so it would make the folder of the demo anew after it was deleted. Without it, only the threads of
/// the core write.
fn recorder_of_a_demo(cache_folder: &Path) -> Arc<Recorder> {
    let (folder, now) = of_a_record(cache_folder);
    Arc::new(Recorder::new(folder, now, Arc::new(record::zone)))
}

fn of_a_record(cache_folder: &Path) -> (PathBuf, phone_core::phone_record::Now) {
    let folder = phone_core::record_folder(cache_folder);
    (folder, phone_core::record_clock(Arc::new(PhoneClock)))
}

impl Bridge {
    pub fn new(is_strict: bool) -> Self {
        Self {
            cores: Cores::new(),
            drivers: Drivers::new(),
            unopened: Mutex::default(),
            alerts: Mutex::default(),
            recorders: Mutex::default(),
            beside: Mutex::default(),
            videos: Mutex::default(),
            sent: Mutex::default(),
            closed: Mutex::default(),
            is_strict,
            #[cfg(feature = "test-hooks")]
            planted: crate::hooks::Planted::default(),
        }
    }

    /// Opens a core. It always gives a number. What went wrong comes with the first [`next_batch`](Self::next_batch).
    pub fn open(&self, opening: &[u8]) -> Handle {
        let opened = phone_bytes::opening(opening).and_then(|opening| self.open_as(&opening));
        opened.unwrap_or_else(|malformed| {
            self.complain(malformed);
            let mut unopened = self.unopened();
            unopened.0 -= 1;
            let handle = unopened.0;
            unopened.1.insert(handle);
            handle
        })
    }

    pub(crate) fn open_as(&self, opening: &Opening) -> Result<Handle, Malformed> {
        let clock: Arc<dyn Clock> = Arc::new(PhoneClock);
        let recorder = match opening.config.computers {
            Computers::Demo => recorder_of_a_demo(&opening.config.cache_folder),
            Computers::Real => self.recorder(&opening.config.cache_folder),
        };
        let source = self.drivers.choose(opening, &clock, &recorder);
        let source = source.ok_or(Malformed)?;
        let mut config = opening.config.clone();
        config.fresh_cache |= source.is_new;
        if source.is_new && config.computers == Computers::Demo {
            // The folder of an earlier demo is gone, and its alerts would still hold a file in it.
            self.lock_alerts().remove(&opening.alerts_folder);
        }
        #[cfg(feature = "test-hooks")]
        let (clock, plant) = self.planted.clock(source.clock);
        #[cfg(not(feature = "test-hooks"))]
        let clock = source.clock;
        let outside = Outside {
            clock,
            driver: source.driver,
            record: Arc::new(record::note),
            features: Arc::new(phone_all::all),
            recorder,
            alerts: self.alerts(&opening.alerts_folder, &opening.config.app_version),
            demo_keys: source.demo_keys,
            removes_computers: true,
        };
        let handle = self.cores.open(config, outside);
        self.beside().insert(opening.alerts_folder.clone(), handle);
        self.drivers.belongs_to(handle, source.world);
        #[cfg(feature = "test-hooks")]
        self.planted.belongs_to(handle, plant);
        Ok(handle)
    }

    /// Ends a core and waits until its threads are gone, at most two seconds.
    pub fn close(&self, handle: Handle) {
        self.unopened().1.remove(&handle);
        self.videos().1.retain(|playing| playing.core != handle);
        self.beside().retain(|_, core| *core != handle);
        self.cores.close(handle);
        self.sent().remove(&handle);
        self.drivers.closed(handle);
    }

    pub fn command(&self, handle: Handle, id: i64, command: &[u8]) {
        // The number only has to come back as it was. Java has none without a sign.
        let command = phone_bytes::command(id.cast_unsigned(), command);
        if command.kind == Kind::Malformed {
            self.complain(Malformed);
        }
        if let Kind::Feature(OnFeature::Close(page)) = &command.kind {
            self.closed().push((handle, *page));
        }
        self.cores.command(handle, command);
    }

    /// A command that doesn't come from Java, but from a world whose person has done something before anybody looks.
    pub fn gives(&self, handle: Handle, command: phone_core::Command) {
        self.cores.command(handle, command);
    }

    /// See [`Drivers::plays`].
    #[cfg(feature = "test-world")]
    pub fn world_plays(&self, name: &str) -> bool {
        self.drivers.plays(name)
    }

    /// Waits for the next thing. `again` names a page that has to come whole, or is empty.
    pub fn next_batch(&self, handle: Handle, again: &[u8]) -> Bytes {
        if self.unopened().1.contains(&handle) {
            let given = Given::Stopped {
                gone: true,
                why: Malformed.to_string(),
            };
            let loop_ran = PhoneClock.now().awake;
            let next = Next { given, loop_ran };
            return Sent::default().down(next, 0);
        }
        let again = phone_bytes::view(again).unwrap_or_else(|malformed| {
            self.complain(malformed);
            None
        });
        // Only one thread of Kotlin asks for the things of a core, so nothing overtakes anything between these lines.
        let mut sent = self.sent().remove(&handle).unwrap_or_default();
        if let Some(lost) = &again {
            sent.is_lost(lost);
        }
        let next = self.cores.next_batch(handle, again);
        self.closed().retain(|(core, page)| {
            if *core == handle {
                sent.is_closed(*page);
            }
            *core != handle
        });
        let is_open = next.given != Given::Closed;
        let bytes = sent.down(next, self.drivers.ahead(handle));
        if is_open {
            self.sent().insert(handle, sent);
        }
        bytes
    }

    pub fn signal(&self, handle: Handle, signal: &[u8]) {
        match phone_bytes::signal(signal) {
            Ok(signal) => self.cores.signal(handle, signal),
            Err(malformed) => self.complain(malformed),
        }
    }

    /// Waits for a file of the page of the web that is open. Empty when it isn't to be had. See [`Cores::page_file`].
    pub fn page_file(&self, handle: Handle, page: i64, file: i64) -> Option<Bytes> {
        #[cfg(feature = "test-hooks")]
        if let Some(stored) = self.planted.page_file() {
            return Some(phone_bytes::stored(&stored));
        }
        let stored = (self.cores).page_file(handle, page.cast_unsigned(), file.cast_unsigned());
        stored.map(|stored| phone_bytes::stored(&stored))
    }

    /// The number of the video of this page for [`fill`](Self::fill), or 0 when the page has none.
    pub fn video(&self, handle: Handle, page: i64) -> i64 {
        match self.cores.video(handle, page.cast_unsigned()) {
            Some(video) => self.plays(handle, Fills::Real(video)),
            None => 0,
        }
    }

    pub(crate) fn plays(&self, core: Handle, fills: Fills) -> i64 {
        let mut videos = self.videos();
        videos.0 += 1;
        let number = videos.0;
        videos.1.push_back(Playing {
            number,
            core,
            fills,
        });
        // One page is open at a time, and nobody tells when a player is done. So the oldest ones go by themselves.
        while videos.1.len() > MOST_VIDEOS {
            videos.1.pop_front();
        }
        number
    }

    /// Fills `into` with bytes of a video, see [`Video::fill`]: how many, [`NOT_YET`], [`AT_THE_END`] or [`IS_OVER`].
    pub fn fill(&self, video: i64, into: &mut [u8], at: i64, patience: i64) -> i32 {
        let fills = {
            let videos = self.videos();
            let playing = videos.1.iter().find(|playing| playing.number == video);
            playing.map(|playing| playing.fills.clone())
        };
        let filled = match fills {
            Some(Fills::Real(video)) => video.fill(into, at.cast_unsigned(), patience),
            #[cfg(feature = "test-hooks")]
            Some(Fills::Planted(planted)) => planted(into, at.cast_unsigned()),
            None => Err(VideoIsOver),
        };
        match filled {
            Ok(Filled::Bytes(count)) => i32::try_from(count).unwrap_or(i32::MAX),
            Ok(Filled::NotYet) => NOT_YET,
            Ok(Filled::End) => AT_THE_END,
            Err(VideoIsOver) => IS_OVER,
        }
    }

    fn closed(&self) -> MutexGuard<'_, Vec<(Handle, PageNumber)>> {
        self.closed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn sent(&self) -> MutexGuard<'_, HashMap<Handle, Sent>> {
        self.sent.lock().unwrap_or_else(PoisonError::into_inner)
    }

    // An alert, for which no core has to run

    /// The key of the file of the alerts, as Android has wrapped it. `None` when there's none or nobody can say.
    ///
    /// Like the three functions below, it ends with an answer whatever happens in it: nothing of an alert may wait for a core, or for the
    /// next version of the app.
    pub fn alert_key(&self, folder: &Path, app_version: &str) -> Option<Vec<u8>> {
        let key = self.without_a_panic("alertKey", || self.alerts(folder, app_version).key());
        key?.unwrap_or_else(|error| {
            record::line(&format!("the key of the alerts: {error:?}"));
            None
        })
    }

    /// What to do about a message from Google, or about its word that it has dropped some. When that can't be found out, the answer is the
    /// fixed text for this kind of message.
    ///
    /// `real` is the time of day.
    pub fn alert(
        &self,
        folder: &Path,
        app_version: &str,
        arrived: &[u8],
        key: Option<Zeroizing<Vec<u8>>>,
        real: Millis,
    ) -> Bytes {
        let Arrived {
            what,
            on_screen,
            language,
        } = phone_bytes::arrived(arrived).unwrap_or_else(|bad| {
            self.complain(bad);
            // Something has come all the same.
            let what = Came::Message(Vec::new());
            Arrived {
                what,
                on_screen: Vec::new(),
                language: String::new(),
            }
        });
        let message = match what {
            Came::Message(fields) => Some(Message::new(fields)),
            Came::Dropped => None,
        };
        let answer = self.without_a_panic("alert", || {
            let alerts = self.alerts(folder, app_version);
            let now = Now {
                steady: PhoneClock.now().steady,
                real,
            };
            let answer = match &message {
                Some(message) => {
                    let key = key.and_then(|key| OpenKey::from_unwrapped(key).ok());
                    let card = self.card_beside(folder);
                    alerts.alert_beside_in(
                        message,
                        key.as_ref(),
                        &on_screen,
                        card.as_ref(),
                        now,
                        &language,
                    )
                }
                None => alerts.were_dropped(&on_screen, now),
            };
            let Answer {
                action,
                receipt,
                tells,
            } = answer;
            record::says(Line::new(match &action {
                Action::Show(_) => "an alert has come and is shown",
                Action::Remove { .. } => "an alert has come that takes another one away",
                Action::Nothing(_) => "an alert has come that nobody needs to see",
            }));
            // No word of the alert and no id.
            record::line(&match &action {
                Action::Show(show) => format!("an alert: {show:?}"),
                Action::Remove { .. } => "an alert goes".to_owned(),
                Action::Nothing(why) => format!("an alert shows nothing: {why:?}"),
            });
            AlertSays {
                does: match action {
                    Action::Show(show) => Does::Show(show),
                    Action::Remove { tag } => Does::Remove { tag },
                    Action::Nothing(_) => Does::Nothing,
                },
                receipt: alerts.keep(receipt),
                tells,
            }
        });
        let answer = answer.unwrap_or_else(|| {
            let show = Alerts::fixed(&message.unwrap_or_default());
            AlertSays {
                does: Does::Show(Box::new(show)),
                receipt: 0,
                tells: None,
            }
        });
        phone_bytes::alert_says(&answer)
    }

    /// What an alert has asked for is done.
    pub fn alert_done(&self, folder: &Path, app_version: &str, receipt: i64) {
        let done = self.without_a_panic("alertDone", || {
            self.alerts(folder, app_version)
                .done_with(receipt.cast_unsigned())
        });
        if let Some(Err(error)) = done {
            record::line(&format!("an alert can't be remembered: {error:?}"));
        }
    }

    /// What a tapped alert opens, without using up its ticket.
    pub fn tap(&self, folder: &Path, app_version: &str, ticket: &str) -> Option<Bytes> {
        let tapped = self.without_a_panic("tap", || self.alerts(folder, app_version).tap(ticket));
        tapped?.map(|target| phone_bytes::target(&target))
    }

    /// The app no longer needs the ticket of a tapped alert.
    pub fn was_opened(&self, folder: &Path, app_version: &str, ticket: &str) {
        let done = self.without_a_panic("wasOpened", || {
            self.alerts(folder, app_version).was_opened(ticket)
        });
        if let Some(Err(error)) = done {
            record::line(&format!("an alert ticket can't be forgotten: {error:?}"));
        }
    }

    /// `None` after a panic. Its place in the code is in the record.
    fn without_a_panic<T>(&self, name: &str, work: impl FnOnce() -> T) -> Option<T> {
        record::listen_for_panics();
        #[cfg(not(feature = "test-hooks"))]
        let _ = name;
        // It's safe to go on after a panic: a write to alerts.db that wasn't finished is taken back, and the locks here can still be taken.
        catch_unwind(AssertUnwindSafe(|| {
            #[cfg(feature = "test-hooks")]
            self.planted.acts_in(name);
            work()
        }))
        .ok()
    }

    fn card_beside(&self, folder: &Path) -> Option<phone_core::ApprovalKey> {
        let core = self.beside().get(folder).copied()?;
        self.cores.card_in_front(core)
    }

    fn beside(&self) -> MutexGuard<'_, HashMap<PathBuf, Handle>> {
        (self.beside.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    fn videos(&self) -> MutexGuard<'_, (i64, VecDeque<Playing>)> {
        (self.videos.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    fn complain(&self, malformed: Malformed) {
        assert!(!self.is_strict, "{malformed}");
        record::line("the app has sent bytes that can't be read");
    }

    fn unopened(&self) -> MutexGuard<'_, (Handle, HashSet<Handle>)> {
        (self.unopened.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_alerts(&self) -> MutexGuard<'_, HashMap<PathBuf, Arc<Alerts>>> {
        self.alerts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn recorder(&self, cache_folder: &Path) -> Arc<Recorder> {
        let mut all = self
            .recorders
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let its = all.entry(cache_folder.to_owned()).or_insert_with(|| {
            let (folder, now) = of_a_record(cache_folder);
            Arc::new(Recorder::with_a_thread(folder, now, Arc::new(record::zone)))
        });
        record::is_there(its);
        its.clone()
    }

    pub(crate) fn alerts(&self, folder: &Path, app_version: &str) -> Arc<Alerts> {
        let mut all = self.lock_alerts();
        (all.entry(folder.to_owned()))
            .or_insert_with(|| Alerts::new(folder, app_version).into())
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In an app, the core lives on, and whoever has sent it hears of it.
    #[test]
    fn what_cant_be_read_is_refused_in_an_app() {
        let bridge = Bridge::new(false);
        let handle = bridge.open(b"nothing that anybody knows");
        let text = |bytes: Bytes| String::from_utf8_lossy(&bytes).into_owned();
        assert!(text(bridge.next_batch(handle, &[])).contains(&Malformed.to_string()));
        bridge.command(handle, 7, b"and this neither");
        bridge.signal(handle, &[]);
        bridge.close(handle);
        let next = Next {
            given: Given::Closed,
            loop_ran: 0,
        };
        let closed = Sent::default().down(next, 0);
        assert_eq!(bridge.next_batch(handle, &[])[..], closed[..]);
    }

    #[test]
    #[should_panic(expected = "can't be read")]
    fn what_cant_be_read_is_a_panic_in_a_test() {
        Bridge::new(true).command(1, 7, b"nothing that anybody knows");
    }
}
