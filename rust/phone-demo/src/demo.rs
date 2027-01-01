//! The world with a clock and a thread, as the app has it.

#[cfg(feature = "test-world")]
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use phone_core::{
    Alarm, Clock, Command, Driver, LibraryStore, MakeDriver, Millis, Moment, Order, Reports, Time,
};

use crate::player::Player;
#[cfg(feature = "test-world")]
use crate::player::Way;
#[cfg(feature = "test-world")]
use crate::test_world::{LeaveScript, RemovalScript, long::Diary};
use crate::world::World;

/// One run of the world, for one core after the other.
#[derive(Clone)]
pub struct Demo(Arc<Shared>);

struct Shared {
    clock: Arc<dyn Clock>,
    /// When the world began, on the clock that also runs while the phone sleeps.
    began: Millis,
    state: Mutex<State>,
    changed: Condvar,
}

type Person = Arc<dyn Fn(Command) + Send + Sync>;

struct State {
    player: Player,
    /// The number of the driver that plays now. The thread of an earlier one ends when it sees another number.
    driver: u64,
    /// Where the person's commands go, and those that nobody has taken yet.
    person: Option<Person>,
    done_before: Vec<Command>,
}

impl Demo {
    /// The demo that a person can look around in. It begins now.
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        let player = Player::new(World::demo(clock.now().real));
        Self::of(player, clock)
    }

    /// The test world. It begins now.
    #[cfg(feature = "test-world")]
    pub fn test_world(way: Way, clock: Arc<dyn Clock>) -> Self {
        Self::test_world_with_leaving(way, clock, Vec::new())
    }

    /// The test world with scripted responses for successive removal reviews. It begins now.
    #[cfg(feature = "test-world")]
    pub fn test_world_with_leaving(
        way: Way,
        clock: Arc<dyn Clock>,
        leave: Vec<LeaveScript>,
    ) -> Self {
        Self::of(Player::test_world_with_leaving(way, leave), clock)
    }

    /// The test world with scripted answers for removing computers from the account, see [`Player::test_world_with_removals`].
    #[cfg(feature = "test-world")]
    pub fn test_world_with_removals(
        way: Way,
        clock: Arc<dyn Clock>,
        removals: Vec<RemovalScript>,
    ) -> Self {
        Self::of(Player::test_world_with_removals(way, removals), clock)
    }

    /// The world for measuring. What was played in it stands in this file, and it goes on from there.
    #[cfg(feature = "test-world")]
    pub fn long(diary: PathBuf, clock: Arc<dyn Clock>) -> Self {
        let now = clock.now().real;
        Self::of(Player::long(Diary::open(diary, now), now), clock)
    }

    /// Something that is ordered from outside of the app, see [`Player::plays`].
    #[cfg(feature = "test-world")]
    pub fn plays(&self, name: &str) -> bool {
        let now = self.0.now();
        let plays = self.0.lock().player.plays(name, now);
        self.0.changed.notify_all();
        plays
    }

    fn of(player: Player, clock: Arc<dyn Clock>) -> Self {
        Self(Arc::new(Shared {
            began: clock.now().steady,
            clock,
            state: Mutex::new(State {
                player,
                driver: 0,
                person: None,
                done_before: Vec::new(),
            }),
            changed: Condvar::new(),
        }))
    }

    /// Where the commands go that the person has given before anybody looks. The core that has the world now gets them.
    pub fn person(&self, gives: impl Fn(Command) + Send + Sync + 'static) {
        self.0.lock().person = Some(Arc::new(gives));
        self.0.changed.notify_all();
    }

    /// The clocks for the core. Only the time of day is another one: that of the world.
    pub fn clock(&self) -> Arc<dyn Clock> {
        Arc::new(WorldClock(self.0.clone()))
    }

    /// Makes the driver of a core. A second one takes the place of the first.
    pub fn driver(&self) -> MakeDriver {
        let shared = self.0.clone();
        Box::new(move |reports, store| Box::new(Playing::start(shared.clone(), reports, store)))
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn now(&self) -> Millis {
        self.clock.now().steady - self.began
    }
}

struct WorldClock(Arc<Shared>);

impl Clock for WorldClock {
    fn now(&self) -> Time {
        let time = self.0.clock.now();
        let real = (self.0.lock().player).time_of_day(time.steady - self.0.began);
        Time { real, ..time }
    }

    fn sleep(&self, until: Moment, alarm: &Arc<Alarm>) -> Option<Duration> {
        self.0.clock.sleep(until, alarm)
    }

    fn is_up(&self, alarm: &Arc<Alarm>) {
        self.0.clock.is_up(alarm);
    }
}

/// The driver of one core, with the thread that brings the reports.
struct Playing {
    shared: Arc<Shared>,
    number: u64,
    thread: Option<JoinHandle<()>>,
}

impl Playing {
    fn start(shared: Arc<Shared>, reports: Reports, store: Arc<LibraryStore>) -> Self {
        let number = {
            let now = shared.now();
            let mut state = shared.lock();
            state.player.begins(store, now);
            state.driver += 1;
            state.driver
        };
        let its = shared.clone();
        let play = move || play(&its, number, &reports);
        let thread = thread::Builder::new().name("demo-world".into()).spawn(play);
        Self {
            shared,
            number,
            // Without a thread the reports are gone, and the core hears that its driver has died.
            thread: thread.ok(),
        }
    }
}

fn play(shared: &Shared, number: u64, reports: &Reports) {
    let mut state = shared.lock();
    while state.driver == number {
        let now = shared.now();
        for report in state.player.run(now) {
            reports.send(report);
        }
        let new = state.player.done_before(now);
        state.done_before.extend(new);
        if let Some(person) = state.person.clone()
            && !state.done_before.is_empty()
        {
            let commands = std::mem::take(&mut state.done_before);
            // Without the lock, because the core may ask for the world's time meanwhile.
            drop(state);
            commands.into_iter().for_each(|command| person(command));
            state = shared.lock();
            continue;
        }
        let due = state.player.wake_at();
        state = match due {
            Some(due) => {
                let wait = Duration::from_millis((due - now).max(1) as u64);
                let woken = shared.changed.wait_timeout(state, wait);
                woken.unwrap_or_else(PoisonError::into_inner).0
            }
            None => (shared.changed.wait(state)).unwrap_or_else(PoisonError::into_inner),
        };
    }
}

impl Driver for Playing {
    fn take(&mut self, order: Order) {
        let now = self.shared.now();
        let mut state = self.shared.lock();
        if state.driver == self.number {
            state.player.take(order, now);
            self.shared.changed.notify_all();
        }
    }
}

impl Drop for Playing {
    fn drop(&mut self) {
        {
            let mut state = self.shared.lock();
            if state.driver == self.number {
                state.driver += 1;
                state.player.is_left();
            }
        }
        self.shared.changed.notify_all();
        // It holds the lock whenever it does something, so it's nearly gone already.
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
