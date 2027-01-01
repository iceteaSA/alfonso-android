//! Small helpers for the tests: invented Fonsos with invented pictures, and random numbers.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_pictures::{Color, Genome, Kind, Sizes, Use};
use phone_views::{Mood, Picture};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;
pub const DAY: Millis = 24 * HOUR;

/// The time of day at the beginning of each test.
pub const REAL: Millis = 1_800_000_000_000;

pub const MOODS: [Mood; 5] = [
    Mood::Neutral,
    Mood::Working,
    Mood::Waiting,
    Mood::Blocked,
    Mood::Sleepy,
];

/// The seven kinds of the library, and one from its future.
pub const KINDS: [&str; 8] = [
    "creature.classic",
    "creature.wild",
    "creature.wild-plus",
    "creature.sprouts",
    "creature.pixel-critters",
    "creature.knitted-toys",
    "creature.small-robots",
    "creature.from-tomorrow",
];

/// What this version of the app can draw: everything but the last one, in version 2.
pub fn kinds() -> Vec<Kind> {
    let known = KINDS[..7].iter().map(|name| Kind {
        name: (*name).into(),
        versions: vec![1, 2],
    });
    known.collect()
}

/// The sizes as the look of the app has them, at this density.
pub fn sizes(density: f32) -> Sizes {
    let pixels = |dp: f32| (dp * density).round() as u32;
    Sizes {
        dock: pixels(66.0),
        sheet: pixels(38.0),
        list: pixels(40.0),
        call: pixels(250.0),
        look: pixels(148.0),
    }
}

pub fn fonso(number: usize) -> FonsoId {
    format!("agent_{number:016x}").into()
}

pub fn computer(number: usize) -> ComputerKey {
    format!("key-of-{number}").into()
}

/// What a genome is, by its number. Everything about it follows from that, as it does from a real one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Look(pub u32);

impl Look {
    /// Those that can be drawn in every mood.
    pub fn good() -> impl Iterator<Item = Self> {
        (0..)
            .map(Self)
            .filter(|look| look.can_be_drawn() && MOODS.iter().all(|mood| !look.panics(*mood)))
    }

    pub fn fingerprint(self) -> String {
        format!("{:016x}", self.0)
    }

    pub fn of(fingerprint: &str) -> Self {
        Self(u32::from_str_radix(fingerprint, 16).expect("one of these"))
    }

    pub fn kind(self) -> &'static str {
        KINDS[self.0 as usize % 8]
    }

    /// Some have none, and those can't be drawn.
    pub fn version(self) -> Option<i64> {
        (self.0 % 13 != 5).then_some(2)
    }

    pub fn can_be_drawn(self) -> bool {
        self.kind() != KINDS[7] && self.version().is_some()
    }

    /// The library has a mistake that this one brings to light.
    pub fn panics(self, mood: Mood) -> bool {
        self.0 % 11 == 5 && mood != Mood::Neutral
    }

    pub fn genome(self) -> Genome {
        self.0.to_be_bytes().repeat(4).into()
    }

    pub fn color(self) -> Color {
        [self.0 as u8, (self.0 >> 8) as u8, 200]
    }

    pub fn picture(self, computers: &[ComputerKey]) -> Arc<Picture> {
        Arc::new(Picture {
            kind: self.kind().into(),
            version: self.version(),
            fingerprint: self.fingerprint().into(),
            computers: computers.into(),
        })
    }

    /// A row of an answer.
    pub fn row(self, fonso: &FonsoId) -> String {
        let genome: String = (self.genome().iter())
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let version = (self.version())
            .map(|version| format!(r#""version":{version},"#))
            .unwrap_or_default();
        format!(
            r#"{{"agentId":"{fonso}","fingerprint":"{}",{version}"type":"{}","genome":"{genome}"}}"#,
            self.fingerprint(),
            self.kind()
        )
    }
}

/// The name that the design gives to a file.
pub fn name(look: Look, mood: Mood, place: Use, sizes: &Sizes) -> String {
    let mood = format!("{mood:?}").to_lowercase();
    format!("{}-{mood}-{}", look.fingerprint(), sizes.of(place))
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_PICTURES_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_PICTURES_CASE={} cargo test -p phone-pictures {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_PICTURES_CASE") {
        return run(only);
    }
    let count = number("PHONE_PICTURES_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}
