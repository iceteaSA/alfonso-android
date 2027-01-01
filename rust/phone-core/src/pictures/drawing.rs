//! The library that draws, `cortexkit-avatar`.

use std::sync::{Arc, LazyLock};

use phone_pictures::{Color, Drawing, Kind, Offered};
use phone_views::Mood;

/// Draws. In the app it's always the [`Library`]; a test can have another one that hangs or panics.
#[doc(hidden)]
pub trait Painter: Send + Sync {
    /// The pixels from the top left to the bottom right: red, green, blue and alpha, the colors multiplied with alpha.
    /// `None` if it can't be drawn.
    fn draw(&self, drawing: &Drawing) -> Option<Vec<u8>>;

    /// The color that stands for a Fonso. It takes no drawing. `None` if there is none.
    fn color(&self, genome: &[u8], kind: &str, version: u32) -> Option<Color>;
}

/// The real one.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct Library;

impl Library {
    /// Everything that the library draws. Its own list has only what is offered for new Fonsos. Some can be missing there: the
    /// oldest, which isn't offered any more but which some Fonsos still have, and the newest ones, which every app learns to draw before
    /// they're offered. A Fonso that got one of these from another app would have no picture here otherwise.
    pub fn kinds() -> Vec<Kind> {
        let offered = avatar::types().iter();
        let mut kinds: Vec<Kind> = offered
            .map(|kind| Kind {
                name: kind.wire.into(),
                versions: kind.versions.into(),
            })
            .collect();
        let learned = [avatar::FOLDED_PAPER, avatar::ABSTRACT].map(|name| (name, 1));
        for (name, version) in learned.into_iter().chain([(avatar::CLASSIC, 2)]) {
            if kinds.iter().all(|kind| *kind.name != *name) {
                kinds.push(Kind {
                    name: name.into(),
                    versions: vec![version],
                });
            }
        }
        kinds
    }

    /// The kind that a new Fonso gets, and the version that the library gives to new ones of it. That can be an older one than the
    /// newest that it draws, as long as not every app can draw that.
    pub fn for_a_new_fonso() -> (&'static str, u32) {
        let mut kinds = avatar::types().iter();
        let wild = kinds.find(|kind| kind.wire == avatar::WILD);
        // The library has had it from the beginning.
        wild.map_or((avatar::WILD, 1), |kind| (kind.wire, kind.current_version))
    }

    /// All kinds that a new Fonso can get, in the order of the library. It's the same list each time, so nobody has to compare it.
    pub fn for_new_fonsos() -> Arc<[Offered]> {
        static ALL: LazyLock<Arc<[Offered]>> = LazyLock::new(|| {
            let kinds = avatar::types().iter().map(|kind| Offered {
                kind: kind.wire.into(),
                version: kind.current_version,
                versions: kind.versions.into(),
            });
            kinds.collect()
        });
        ALL.clone()
    }
}

fn mood(mood: Mood) -> avatar::Mood {
    match mood {
        Mood::Neutral => avatar::Mood::Neutral,
        Mood::Working => avatar::Mood::Working,
        Mood::Waiting => avatar::Mood::Waiting,
        Mood::Blocked => avatar::Mood::Blocked,
        Mood::Sleepy => avatar::Mood::Sleepy,
    }
}

impl Painter for Library {
    fn draw(&self, drawing: &Drawing) -> Option<Vec<u8>> {
        let options = avatar::ImageOptions {
            // "Drop" leaves it out.
            ground_shadow: if drawing.shadow {
                avatar::GroundShadow::Keep
            } else {
                avatar::GroundShadow::Drop
            },
            // As Android keeps the pixels of a picture, so that Kotlin only copies them.
            alpha: avatar::Alpha::Premultiplied,
        };
        let image = avatar::render_image(
            &drawing.genome,
            &drawing.kind,
            drawing.version,
            mood(drawing.mood),
            drawing.pixels,
            &options,
        );
        Some(image.ok()?.pixels)
    }

    fn color(&self, genome: &[u8], kind: &str, version: u32) -> Option<Color> {
        let color = avatar::identity_colour(genome, kind, version).ok()?;
        Some([color.r, color.g, color.b])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOODS: [Mood; 5] = [
        Mood::Neutral,
        Mood::Working,
        Mood::Waiting,
        Mood::Blocked,
        Mood::Sleepy,
    ];

    fn drawing(kind: &str, version: u32) -> Drawing {
        let length = if kind == avatar::CLASSIC {
            1_024
        } else {
            16_384
        };
        let genome: Vec<u8> = (0..length).map(|place| (place * 7 % 251) as u8).collect();
        Drawing {
            file: "one".into(),
            genome: genome.into(),
            kind: kind.into(),
            version,
            mood: Mood::Neutral,
            pixels: 48,
            shadow: true,
            with_color: true,
        }
    }

    #[test]
    fn a_creature_that_is_made_here_can_be_drawn() {
        let (kind, version) = Library::for_a_new_fonso();
        let creature = |seed| phone_pictures::Creature {
            kind: kind.into(),
            version,
            seed: [seed; 32],
        };
        let draws = |seed| {
            let one = Drawing {
                genome: creature(seed).genome(),
                ..drawing(kind, version)
            };
            Library.draw(&one).expect("it's drawn")
        };
        assert_eq!((kind, version), ("creature.wild", 6));
        assert_ne!(draws(1), draws(2));
    }

    /// One seed gives a creature of each kind that is offered, so that the person compares only the kinds.
    #[test]
    fn every_kind_that_is_offered_is_drawn_from_one_seed() {
        let all = Library::for_new_fonsos();
        let (usual, version) = Library::for_a_new_fonso();
        assert!(
            (all.iter()).any(|its| (&*its.kind, its.version) == (usual, version)),
            "the usual kind is one of them"
        );
        let mut seen = std::collections::HashSet::new();
        for its in all.iter() {
            assert!(its.versions.contains(&its.version), "{}", its.kind);
            let creature = phone_pictures::Creature {
                kind: its.kind.clone(),
                version: its.version,
                seed: [5; 32],
            };
            let one = Drawing {
                genome: creature.genome(),
                ..drawing(&its.kind, its.version)
            };
            let pixels = Library.draw(&one).expect("it's drawn");
            assert!(seen.insert(pixels), "{} looks like another one", its.kind);
        }
    }

    #[test]
    fn every_kind_that_is_named_is_drawn_in_every_mood_and_the_next_version_isnt() {
        let kinds = Library::kinds();
        assert_eq!(kinds.len(), 10);
        for Kind { name, versions } in kinds {
            for version in &versions {
                let mut one = drawing(&name, *version);
                for mood in MOODS {
                    one.mood = mood;
                    let pixels = Library.draw(&one).expect("it's drawn");
                    assert_eq!(pixels.len(), 48 * 48 * 4, "{name} {version}");
                    let (all, _) = pixels.as_chunks::<4>();
                    let is_multiplied =
                        |[red, green, blue, alpha]: &[u8; 4]| red.max(green).max(blue) <= alpha;
                    assert!(all.iter().all(is_multiplied), "{name} {version}");
                    assert!(all.iter().any(|pixel| pixel[3] > 0), "{name} {version}");
                }
                assert!(Library.color(&one.genome, &name, *version).is_some());
            }
            let next = versions.iter().max().expect("each has one") + 1;
            assert_eq!(Library.draw(&drawing(&name, next)), None);
            assert_eq!(Library.color(&[], &name, next), None);
        }
    }

    #[test]
    fn a_mood_is_the_one_with_the_same_name_in_the_library() {
        for one in MOODS {
            assert_eq!(format!("{one:?}"), format!("{:?}", mood(one)));
        }
    }

    #[test]
    fn beside_a_field_the_creature_has_no_shadow() {
        let mut one = drawing(avatar::WILD, 5);
        // Something is there at all.
        let covered = |one: &Drawing| {
            let pixels = Library.draw(one).expect("it's drawn");
            pixels.chunks(4).filter(|pixel| pixel[3] > 0).count()
        };
        let with = covered(&one);
        one.shadow = false;
        assert!(covered(&one) < with);
    }
}
