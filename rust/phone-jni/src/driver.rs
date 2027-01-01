//! Who talks to the computers. For the person's own ones that's the real driver, and for a demo a world in memory.
//!
//! **Every build has the demo, and exactly one of two things beside it.** A debug build of the app is signed with a key that everybody
//! has. A computer that pairs with it would trust whatever is signed with that key later. So only a release build has the real driver and
//! the addresses of the services. A debug build has the large test world in its place, with an account that lets everybody in, and
//! that one is in no release. `scripts/check-app.py` looks into the finished app for both.
//!
//! **A demo is its folder.** All its files lie in one that is called `demo`, and nothing else does. As long as that folder is
//! there, the next core goes on with the same invented computers, as after a panic. When it was deleted, the demo is over, and the
//! next one begins anew.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use phone_bytes::Opening;
use phone_core::phone_record::Recorder;
use phone_core::{Clock, Computers, DemoKeys, Handle, MakeDriver, Millis};
use phone_demo::Demo;

use crate::bridge::BRIDGE;
use crate::clock::PhoneClock;

#[cfg(all(feature = "net", feature = "test-world"))]
compile_error!(
    "the real computers and the test world never belong into one library: --no-default-features"
);

#[cfg(not(any(feature = "net", feature = "test-world")))]
compile_error!("the library needs one of the features `net` and `test-world`");

/// Everything about the computers that a new core needs.
pub(crate) struct Source {
    pub driver: MakeDriver,
    pub clock: Arc<dyn Clock>,
    /// The computers are others than those that the phone has kept answers of.
    pub is_new: bool,
    /// The keys of a demo. Nobody looks at them for other computers.
    pub demo_keys: DemoKeys,
    /// The world, if the computers are invented.
    pub world: Option<Demo>,
}

/// The drivers of this process.
#[derive(Default)]
pub(crate) struct Drivers {
    #[cfg(not(feature = "net"))]
    test_worlds: test_world::Worlds,
    demo: Mutex<Option<Running>>,
    /// The world of each open core that has one.
    played: Mutex<HashMap<Handle, Demo>>,
}

/// The demo that was begun last.
struct Running {
    folder: PathBuf,
    world: Demo,
    keys: DemoKeys,
}

impl Drivers {
    pub fn new() -> Self {
        Self::default()
    }

    /// `None` when the opening can't be right. A demo beside the files of the real app is the worst that could happen here, so both sides
    /// are looked at.
    pub fn choose(
        &self,
        opening: &Opening,
        clock: &Arc<dyn Clock>,
        recorder: &Arc<Recorder>,
    ) -> Option<Source> {
        match (opening.config.computers, is_apart(opening)) {
            (Computers::Demo, true) => Some(self.demo(&opening.config.folder, clock)),
            (Computers::Real, false) => self.own(opening, clock, recorder),
            _ => None,
        }
    }

    #[cfg(feature = "net")]
    fn own(&self, _: &Opening, clock: &Arc<dyn Clock>, recorder: &Arc<Recorder>) -> Option<Source> {
        real::source(clock, recorder)
    }

    #[cfg(not(feature = "net"))]
    fn own(&self, opening: &Opening, clock: &Arc<dyn Clock>, _: &Arc<Recorder>) -> Option<Source> {
        self.test_worlds.source(opening, clock)
    }

    fn demo(&self, folder: &Path, clock: &Arc<dyn Clock>) -> Source {
        let mut demo = lock(&self.demo);
        let goes_on = demo
            .take()
            .filter(|its| its.folder == folder && folder.exists());
        let is_new = goes_on.is_none();
        let running = demo.insert(goes_on.unwrap_or_else(|| Running {
            folder: folder.to_owned(),
            world: Demo::new(clock.clone()),
            keys: DemoKeys::default(),
        }));
        Source {
            driver: running.world.driver(),
            clock: running.world.clock(),
            is_new,
            demo_keys: running.keys.clone(),
            world: Some(running.world.clone()),
        }
    }

    pub fn belongs_to(&self, handle: Handle, world: Option<Demo>) {
        if let Some(world) = world {
            world.person(move |command| BRIDGE.gives(handle, command));
            lock(&self.played).insert(handle, world);
        }
    }

    /// For the world to measure in: a reply that is played into the open chat, or `stop`. `false` when it can't be done now.
    #[cfg(feature = "test-world")]
    pub fn plays(&self, name: &str) -> bool {
        let played = lock(&self.played);
        // The app has one core at a time, and the newest has the highest number.
        let newest = played.iter().max_by_key(|(handle, _)| **handle);
        newest.is_some_and(|(_, world)| world.plays(name))
    }

    pub fn closed(&self, handle: Handle) {
        lock(&self.played).remove(&handle);
    }

    /// How far the time of day of this core is ahead of the phone's.
    pub fn ahead(&self, handle: Handle) -> Millis {
        let world = lock(&self.played).get(&handle).cloned();
        world.map_or(0, |world| world.clock().now().real - PhoneClock.now().real)
    }
}

/// Whether all files lie in one folder that is there for a demo and nothing else.
fn is_apart(opening: &Opening) -> bool {
    let config = &opening.config;
    let Some(home) = config.folder.parent() else {
        return false;
    };
    let is_in_it = |path: &Path| {
        let inside = path.strip_prefix(home);
        let is_plain = |part| matches!(part, Component::Normal(_));
        inside.is_ok_and(|inside| inside != Path::new("") && inside.components().all(is_plain))
    };
    home.file_name() == Some(OsStr::new("demo"))
        && [
            &config.folder,
            &config.cache_folder,
            &config.files_folder,
            &opening.alerts_folder,
        ]
        .into_iter()
        .all(|path| is_in_it(path))
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(feature = "net")]
mod real {
    use fed_core::profile::RendezvousConfig;
    use phone_core::phone_record::Computer;
    use phone_net::Parts;

    use super::*;
    use crate::record;

    /// Where the person signs in, and what the account's requests go to.
    const ACCOUNT: &str = "http://127.0.0.1:4700";
    /// Where the phone joins the account. It also has the list of the account's computers and the relay.
    ///
    /// **Only on this branch both are the stand-in of `phone-net` on a throwaway computer,** which `adb reverse` brings to the phone.
    const DEVICES: &str = "http://127.0.0.1:4700";

    /// `None` when [`DEVICES`] can't be read as an address.
    pub(super) fn source(clock: &Arc<dyn Clock>, recorder: &Arc<Recorder>) -> Option<Source> {
        let service = RendezvousConfig::for_service(DEVICES, true).ok()?;
        let recorder = recorder.clone();
        let driver = phone_net::maker(move |store| {
            let (records, numbers) = (recorder.clone(), recorder.clone());
            Parts {
                store,
                service: service.clone(),
                signing_keys: phone_net::SigningKeys::default(),
                sign_in: ACCOUNT.into(),
                more_addresses: Arc::new(Vec::new),
                record: Arc::new(move |line| record::net(line, &records)),
                numbered: Arc::new(move |number, key| {
                    numbers.driver_calls(number, Computer::of(key.as_str()));
                }),
            }
        });
        Some(Source {
            driver,
            clock: clock.clone(),
            is_new: false,
            demo_keys: DemoKeys::default(),
            world: None,
        })
    }
}

#[cfg(not(feature = "net"))]
mod test_world {
    use phone_demo::Way;

    use super::*;

    /// The test worlds of this process, one for each folder and each way to play it. A world goes on when its core has panicked, so
    /// that the next core finds it where real computers would be by then.
    #[derive(Default)]
    pub(super) struct Worlds(Mutex<HashMap<(PathBuf, String), Demo>>);

    impl Worlds {
        /// `None` when the app names no way to play the world, or one that doesn't exist.
        pub fn source(&self, opening: &Opening, clock: &Arc<dyn Clock>) -> Option<Source> {
            let name = opening.world.clone()?;
            let way = Way::read(&name)?;
            if way == Way::Long {
                return Some(self.long(opening, name, clock));
            }
            let mut is_new = false;
            let mut worlds = lock(&self.0);
            let key = (opening.config.folder.clone(), name);
            let world = worlds.entry(key).or_insert_with(|| {
                is_new = true;
                Demo::test_world(way, clock.clone())
            });
            Some(Source {
                driver: world.driver(),
                clock: world.clock(),
                is_new,
                demo_keys: DemoKeys::default(),
                world: Some(world.clone()),
            })
        }

        /// The world to measure in. It stays the same one when the app is started anew, so what the phone has kept of it is still right.
        fn long(&self, opening: &Opening, name: String, clock: &Arc<dyn Clock>) -> Source {
            let folder = opening.config.folder.clone();
            // Beside the folder of the core, which has only files that it knows.
            let diary = folder.with_file_name("long-world");
            let mut worlds = lock(&self.0);
            let world = worlds.entry((folder, name)).or_insert_with(|| {
                if let Some(home) = diary.parent() {
                    let _ = std::fs::create_dir_all(home);
                }
                Demo::long(diary, clock.clone())
            });
            Source {
                driver: world.driver(),
                clock: world.clock(),
                is_new: false,
                demo_keys: DemoKeys::default(),
                world: Some(world.clone()),
            }
        }
    }
}
