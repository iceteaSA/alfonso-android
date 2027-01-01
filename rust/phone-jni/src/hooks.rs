//! What the tests of `bridge/` need beside the functions of the app. Kotlin's side is `TestHooks.kt` in its debug build.
//!
//! Texts go across as bytes in UTF-8. Java's own way through JNI changes some of them.

#![allow(unsafe_code)]

use std::collections::HashMap;
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use jni::errors::Result;
use jni::objects::{JByteArray, JObject, JString};
use jni::sys::{jint, jlong};
use jni::{Env, EnvUnowned};
use phone_bytes::examples::{self, Example, FeaturePages, Pages, Random, Up, cards, worded};
use phone_core::phone_alerts::{OpenKey, PhoneKey, SenderKey, SenderKeys};
use phone_core::phone_documents::Stored;
use phone_core::{Alarm, Clock, Filled, Handle, Moment, Time, VideoIsOver};

use crate::bridge::{BRIDGE, Fills};
use crate::clock::PhoneClock;
use crate::java::{ExceptionWithoutWords, bytes};

// ---- Planted panics and hangs ----

/// What a work loop does the next time it looks at the clock, which is in every turn.
#[derive(Clone, Copy, Default, PartialEq)]
enum What {
    #[default]
    Works,
    Panics,
    /// Until it's told to work again.
    Hangs,
}

#[derive(Default)]
pub(crate) struct Plant {
    what: Mutex<What>,
    changed: Condvar,
}

impl Plant {
    fn what(&self) -> MutexGuard<'_, What> {
        self.what.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn act(&self) {
        // The clock is also read by the threads of Java, and those must stay well.
        if thread::current().name() != Some("core-loop") {
            return;
        }
        let mut what = self.what();
        while *what == What::Hangs {
            what = (self.changed.wait(what)).unwrap_or_else(PoisonError::into_inner);
        }
        let panics = std::mem::take(&mut *what) == What::Panics;
        drop(what);
        assert!(!panics, "a planted panic");
    }
}

/// What tests have told the library to do wrong: a [`Plant`] for each core that was opened, one file that is given for every file of a
/// page of the web, and the name of the function for alerts that panics.
#[derive(Default)]
pub(crate) struct Planted(
    Mutex<HashMap<Handle, Arc<Plant>>>,
    Mutex<Option<Stored>>,
    /// The function for alerts that panics each time.
    Mutex<String>,
);

/// A video that a test has made up.
pub(crate) type Planting =
    Arc<dyn Fn(&mut [u8], u64) -> std::result::Result<Filled, VideoIsOver> + Send + Sync>;

struct PlantedClock(Arc<dyn Clock>, Arc<Plant>);

impl Planted {
    pub fn clock(&self, clock: Arc<dyn Clock>) -> (Arc<dyn Clock>, Arc<Plant>) {
        let plant = Arc::<Plant>::default();
        (Arc::new(PlantedClock(clock, plant.clone())), plant)
    }

    pub fn belongs_to(&self, handle: Handle, plant: Arc<Plant>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(handle, plant);
    }

    pub fn page_file(&self) -> Option<Stored> {
        self.1
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Panics if a test has chosen this function. Tests look for the panic's text, because no record may ever have it.
    pub fn acts_in(&self, function: &str) {
        let planted = self.2.lock().unwrap_or_else(PoisonError::into_inner);
        let panics = *planted == function;
        drop(planted);
        assert!(!panics, "a planted panic, and what {function} has read");
    }

    fn set(&self, handle: Handle, what: What) {
        let plants = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // The installed app doesn't tell its number, so 0 stands for the core that was opened last.
        let newest = plants.keys().max().copied().unwrap_or_default();
        let handle = if handle == 0 { newest } else { handle };
        if let Some(plant) = plants.get(&handle) {
            *plant.what() = what;
            plant.changed.notify_all();
        }
    }
}

impl Clock for PlantedClock {
    fn now(&self) -> Time {
        self.1.act();
        self.0.now()
    }

    fn sleep(&self, until: Moment, alarm: &Arc<Alarm>) -> Option<Duration> {
        self.0.sleep(until, alarm)
    }

    fn is_up(&self, alarm: &Arc<Alarm>) {
        self.0.is_up(alarm);
    }
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_plant")]
extern "system" fn plant<'a>(mut env: EnvUnowned<'a>, _: JObject<'a>, handle: jlong, what: jint) {
    env.with_env(|_| -> Result<_> {
        let what = match what {
            0 => What::Works,
            1 => What::Panics,
            _ => What::Hangs,
        };
        BRIDGE.planted.set(handle, what);
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// From now on this function for alerts panics each time. An empty name takes that back.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_plantInAlerts")]
extern "system" fn plant_in_alerts<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    function: JByteArray<'a>,
) {
    env.with_env(|env| -> Result<_> {
        let function = String::from_utf8_lossy(&bytes(env, &function)?).into_owned();
        let planted = &BRIDGE.planted.2;
        *planted.lock().unwrap_or_else(PoisonError::into_inner) = function;
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

// The key pairs of a phone and of a computer that seals alerts for it, from the published examples of that way of sealing.
const PHONE: [u8; 32] = [0x22; 32];
const PHONE_PUBLIC: &str = "0faa684ed28867b97f4a6a2dee5df8ce974e76b7018e3f22a1c4cf2678570f20";
const SENDER: [u8; 32] = [0x11; 32];
const SENDER_PUBLIC: &str = "7b4e909bbe7ffe44c465a220037d608ee35897d31ef972f07f74892cb0f73f13";

fn from_hex(text: &str) -> Vec<u8> {
    let pairs = text.as_bytes().chunks(2);
    let pairs = pairs.map(|pair| std::str::from_utf8(pair).expect("it's ASCII"));
    pairs
        .map(|pair| u8::from_str_radix(pair, 16).expect("two digits"))
        .collect()
}

/// Puts everything into the file of the alerts that a paired computer and this phone would have put there. So an alert that
/// [`seal`] has made opens, without any core and without a pairing. `key` is any new key for the file, and `wrapped` what Android has made
/// of it. The computer has this pinned key.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_prepareAlerts")]
extern "system" fn prepare_alerts<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    folder: JString<'a>,
    app_version: JString<'a>,
    computer: JString<'a>,
    key: JByteArray<'a>,
    wrapped: JByteArray<'a>,
) {
    env.with_env(|env| -> Result<_> {
        let folder = folder.try_to_string(env)?;
        let app_version = app_version.try_to_string(env)?;
        let computer = computer.try_to_string(env)?;
        let alerts = BRIDGE.alerts(folder.as_ref(), &app_version);
        let key = OpenKey::from_unwrapped(bytes(env, &key)?).expect("it's a key");
        let phone = PhoneKey {
            public: PHONE_PUBLIC.into(),
            secret: PHONE.to_vec().into(),
        };
        let put = alerts.put_phone_keys(&key, &bytes(env, &wrapped)?, &[phone]);
        put.expect("it can be written");
        let id = cortexkit_push_seal::sender_key_id(&from_hex(SENDER_PUBLIC));
        let id: String = id.iter().map(|byte| format!("{byte:02x}")).collect();
        let named = SenderKeys {
            computer: &computer.as_str().into(),
            pairing: 1,
            machine: None,
            keys: &[SenderKey {
                id: &id,
                public_key: SENDER_PUBLIC,
            }],
            takes_seal_key: false,
            steady: PhoneClock.now().steady,
        };
        alerts.put_sender_keys(&named).expect("it can be written");
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// What a computer with these keys would seal, still without the base64 around it.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_seal")]
extern "system" fn seal<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    text: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> {
        let (sender, phone) = (from_hex(SENDER_PUBLIC), from_hex(PHONE_PUBLIC));
        let sealed = cortexkit_push_seal::seal_auth(&SENDER, &sender, &phone, &bytes(env, &text)?);
        env.byte_array_from_slice(&sealed.expect("it can be sealed"))
    })
    .resolve::<ExceptionWithoutWords>()
}

/// Every file of every page of the web lies at this place from now on. An empty one takes that back.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_plantPageFile")]
extern "system" fn plant_page_file<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    path: JByteArray<'a>,
) {
    env.with_env(|env| -> Result<_> {
        let path = String::from_utf8_lossy(&bytes(env, &path)?).into_owned();
        let stored = (!path.is_empty()).then(|| Stored::Own(path.into()));
        let planted = &BRIDGE.planted.1;
        *planted.lock().unwrap_or_else(PoisonError::into_inner) = stored;
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// A video of these bytes. The first time somebody asks for bytes at a place they aren't there yet, and behind `breaks_at` they never
/// come.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_plantVideo")]
extern "system" fn plant_video<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    video: JByteArray<'a>,
    breaks_at: jlong,
) -> jlong {
    env.with_env(|env| -> Result<_> {
        let video = bytes(env, &video)?.to_vec();
        let asked = Mutex::new(std::collections::HashSet::new());
        let fills: Planting = Arc::new(move |into, at| {
            if at >= breaks_at.cast_unsigned() {
                return Err(VideoIsOver);
            }
            let from = usize::try_from(at).unwrap_or(usize::MAX);
            if from >= video.len() {
                return Ok(Filled::End);
            }
            let mut asked = asked.lock().unwrap_or_else(PoisonError::into_inner);
            if asked.insert(at) {
                return Ok(Filled::NotYet);
            }
            let count = into.len().min(video.len() - from);
            into[..count].copy_from_slice(&video[from..from + count]);
            Ok(Filled::Bytes(count))
        });
        Ok(BRIDGE.plays(0, Fills::Planted(fills)))
    })
    .resolve::<ExceptionWithoutWords>()
}

// ---- Examples of everything that crosses ----

struct Making {
    random: Random,
    pages: Pages,
    features: FeaturePages,
    /// The text of the example that was made last.
    text: String,
}

impl Making {
    fn new(seed: u64) -> Self {
        Self {
            random: Random::new(seed),
            pages: Pages::default(),
            features: FeaturePages::default(),
            text: String::new(),
        }
    }
}

static MAKING: LazyLock<Mutex<Making>> = LazyLock::new(|| Mutex::new(Making::new(0)));

fn making() -> MutexGuard<'static, Making> {
    MAKING.lock().unwrap_or_else(PoisonError::into_inner)
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_begin")]
extern "system" fn begin<'a>(mut env: EnvUnowned<'a>, _: JObject<'a>, seed: jlong) {
    env.with_env(|_| -> Result<_> {
        *making() = Making::new(seed.cast_unsigned());
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// Gives the bytes of an example, and keeps its text for the next call.
fn give<'a>(mut env: EnvUnowned<'a>, make: impl FnOnce(&mut Making) -> Example) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> {
        let mut making = making();
        let example = make(&mut making);
        making.text = example.text;
        env.byte_array_from_slice(&example.bytes)
    })
    .resolve::<ExceptionWithoutWords>()
}

/// Anything that goes down.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_example")]
extern "system" fn example<'a>(env: EnvUnowned<'a>, _: JObject<'a>) -> JByteArray<'a> {
    give(env, |making| examples::next(&mut making.random))
}

/// What to do about an alert.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_alertSays")]
extern "system" fn alert_says<'a>(env: EnvUnowned<'a>, _: JObject<'a>) -> JByteArray<'a> {
    give(env, |making| examples::alert_says(&mut making.random))
}

/// What a tapped alert opens.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_target")]
extern "system" fn target<'a>(env: EnvUnowned<'a>, _: JObject<'a>) -> JByteArray<'a> {
    give(env, |making| examples::target(&mut making.random))
}

/// A batch that leads on from the last one of its page. Its text is that of all lists after it.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_change")]
extern "system" fn change<'a>(env: EnvUnowned<'a>, _: JObject<'a>) -> JByteArray<'a> {
    give(env, |making| making.pages.change(&mut making.random))
}

/// The next page of a feature. Its text is that of the whole page, also when some of it isn't in the bytes.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_featurePage")]
extern "system" fn feature_page<'a>(env: EnvUnowned<'a>, _: JObject<'a>) -> JByteArray<'a> {
    give(env, |making| making.features.change(&mut making.random))
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_exampleText")]
extern "system" fn example_text<'a>(mut env: EnvUnowned<'a>, _: JObject<'a>) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> { env.byte_array_from_slice(making().text.as_bytes()) })
        .resolve::<ExceptionWithoutWords>()
}

/// One of the things that go up, as Rust would write it.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_up")]
extern "system" fn up<'a>(env: EnvUnowned<'a>, _: JObject<'a>, which: jint) -> JByteArray<'a> {
    give(env, |making| {
        Up::ALL[which as usize].example(&mut making.random)
    })
}

/// Reads what Kotlin has written, as the app does, and gives it as Rust writes it. Empty when it can't be read.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_again")]
extern "system" fn again<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    which: jint,
    written: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env: &mut Env<'a>| -> Result<_> {
        let again = Up::ALL[which as usize].again(&bytes(env, &written)?);
        env.byte_array_from_slice(again.as_deref().unwrap_or_default())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// The page of a recorded card, read at this moment. Empty when it isn't a card.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_card")]
extern "system" fn card<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    card: JByteArray<'a>,
    vault: JByteArray<'a>,
    real: jlong,
    steady: jlong,
    picks: JByteArray<'a>,
    language: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env: &mut Env<'a>| -> Result<_> {
        let card = bytes(env, &card)?;
        let vault = bytes(env, &vault)?;
        let picks = bytes(env, &picks)?;
        let language = bytes(env, &language)?;
        let recorded = cards::Recorded {
            card: &card,
            vault: &String::from_utf8_lossy(&vault),
            real,
            steady,
            picks: &picks,
            language: &String::from_utf8_lossy(&language),
        };
        let words = "Dear Anna, the tide tables are ready. ";
        let made = cards::open(&recorded, |size| words.chars().cycle().take(size).collect());
        env.byte_array_from_slice(made.as_ref().map_or(&[][..], |made| &made.bytes))
    })
    .resolve::<ExceptionWithoutWords>()
}

/// A catalog or project picture, replayed through the same feature the app opens.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_packagePage")]
extern "system" fn package_page<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    which: JByteArray<'a>,
    plugins: JByteArray<'a>,
    no_packages: JByteArray<'a>,
    notes: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env: &mut Env<'a>| -> Result<_> {
        let which = bytes(env, &which)?;
        let plugins = bytes(env, &plugins)?;
        let no_packages = bytes(env, &no_packages)?;
        let notes = bytes(env, &notes)?;
        let page = examples::catalog::page(
            &String::from_utf8_lossy(&which),
            &plugins,
            &no_packages,
            &notes,
        );
        env.byte_array_from_slice(page.as_deref().unwrap_or_default())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// A page that a test has made, with the words that the app has for it.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_worded")]
extern "system" fn in_words<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    page: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env: &mut Env<'a>| -> Result<_> {
        let page = bytes(env, &page)?;
        env.byte_array_from_slice(&worded::page(&page).bytes)
    })
    .resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_TestHooks_removal")]
extern "system" fn removal<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    which: JByteArray<'a>,
    language: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env: &mut Env<'a>| -> Result<_> {
        let which = bytes(env, &which)?;
        let language = bytes(env, &language)?;
        let page = examples::removal::page(
            &String::from_utf8_lossy(&which),
            &String::from_utf8_lossy(&language),
        );
        env.byte_array_from_slice(&page)
    })
    .resolve::<ExceptionWithoutWords>()
}
