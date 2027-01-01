//! Invented pictures of invented Fonsos, and the real library behind a counter.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};

use phone_core::{FileName, Library, Painter, Sizes};
use phone_pictures::{Color, Drawing};
use serde_json::{Value, json};

/// The kinds that the library draws, each with the version that a new Fonso gets, and one from its future.
const KINDS: [(&str, u32); 11] = [
    ("creature.wild", 5),
    ("creature.wild-plus", 3),
    ("creature.sprouts", 3),
    ("creature.pixel-critters", 3),
    ("creature.knitted-toys", 3),
    ("creature.small-robots", 3),
    ("creature.drawn-heads", 3),
    ("creature.classic", 2),
    ("creature.from-tomorrow", 1),
    ("creature.folded-paper", 1),
    ("creature.abstract", 1),
];

/// A picture that a Fonso can have, by its number. Everything about it follows from that.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Painting(pub u64);

impl Painting {
    pub fn kind(self) -> (&'static str, u32) {
        KINDS[self.0 as usize % KINDS.len()]
    }

    pub fn can_be_drawn(self) -> bool {
        self.kind().0 != "creature.from-tomorrow"
    }

    pub fn fingerprint(self) -> String {
        format!("{:016x}", 0xface_0000 + self.0)
    }

    pub fn genome(self) -> Vec<u8> {
        let length = match self.kind().0 {
            "creature.classic" => 1_024,
            _ => 16_384,
        };
        let byte = |place: u64| ((place * 31 + 7) * (self.0 * 2 + 3) % 251) as u8;
        (0..length).map(byte).collect()
    }

    pub fn color(self) -> Color {
        let (kind, version) = self.kind();
        let color = Library.color(&self.genome(), kind, version);
        color.expect("the library knows it")
    }

    /// What the list of names says about it.
    pub fn named(self) -> Value {
        let (kind, version) = self.kind();
        json!({"type": kind, "version": version, "fingerprint": self.fingerprint()})
    }

    /// The row with the genome.
    pub fn row(self, fonso: &str) -> Value {
        let genome = self.genome();
        let genome: String = genome.iter().map(|byte| format!("{byte:02x}")).collect();
        let mut row = self.named();
        row["agentId"] = fonso.into();
        row["genome"] = genome.into();
        row
    }

    /// The name of its file in this mood and size. The creature stands on its shadow; the name of a file without one ends
    /// with `-n`.
    pub fn file(self, mood: phone_core::Mood, pixels: u32) -> String {
        let mood = format!("{mood:?}").to_lowercase();
        format!("{}-{mood}-{pixels}", self.fingerprint())
    }
}

/// Small ones, so that a test with many pictures is quick.
pub const SIZES: Sizes = Sizes {
    dock: 26,
    sheet: 19,
    list: 20,
    call: 40,
    look: 32,
};

/// Whether this is a whole picture with the edge that its name says, read as Kotlin does.
pub fn is_whole(folder: &Path, name: &str) -> bool {
    let Ok(bytes) = fs::read(folder.join(name)) else {
        return false;
    };
    let edge: u32 = (name.split('-').nth(2).expect("the size"))
        .parse()
        .expect("a number");
    bytes[..4] == *b"FACE"
        && bytes[4..8] == edge.to_le_bytes()
        && bytes.len() == 8 + 4 * (edge * edge) as usize
}

type Pixels = Arc<Mutex<HashMap<(FileName, bool), Option<Vec<u8>>>>>;

/// The library, which remembers what it has drawn for any test. The same input always gives the same picture, so nobody
/// sees the difference, and a run with a thousand pictures takes a second.
#[derive(Default)]
pub struct Brush {
    /// The names of all pictures that it was asked for.
    pub drawn: Mutex<Vec<FileName>>,
    /// Whoever draws one of these pictures panics.
    pub panics: Mutex<BTreeSet<String>>,
}

impl Painter for Brush {
    fn draw(&self, drawing: &Drawing) -> Option<Vec<u8>> {
        static DRAWN: LazyLock<Pixels> = LazyLock::new(Pixels::default);
        self.drawn.lock().unwrap().push(drawing.file.clone());
        let fingerprint = drawing.file.split('-').next().expect("it begins with it");
        let panics = self.panics.lock().unwrap().contains(fingerprint);
        assert!(!panics, "asked to panic");
        let key = (drawing.file.clone(), drawing.shadow);
        if let Some(pixels) = DRAWN.lock().unwrap().get(&key) {
            return pixels.clone();
        }
        let pixels = Library.draw(drawing);
        DRAWN.lock().unwrap().insert(key, pixels.clone());
        pixels
    }

    fn color(&self, genome: &[u8], kind: &str, version: u32) -> Option<Color> {
        Library.color(genome, kind, version)
    }
}

impl Brush {
    /// The pictures that were drawn since the last call.
    pub fn work(&self) -> Vec<String> {
        let drawn = std::mem::take(&mut *self.drawn.lock().unwrap());
        drawn.iter().map(|name| name.to_string()).collect()
    }
}
