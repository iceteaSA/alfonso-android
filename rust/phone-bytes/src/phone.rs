//! What only the bridge has around the types of the core.

use std::fmt;
use std::path::PathBuf;

use phone_alerts::{Show, Tells};
use phone_core::{Config, Millis, Next};

use crate::features::OfFeature;

/// What the bridge has to know to open a core, as Kotlin sends it.
#[derive(Clone, Debug)]
pub struct Opening {
    /// What the core itself has to know.
    pub config: Config,
    /// The folder of `alerts.db`. The core itself never opens that file: it's for the moments in which the app doesn't run.
    pub alerts_folder: PathBuf,
    /// The way in which the world of the demo is played. Only a build with the demo looks at it.
    pub world: Option<String>,
}

/// One thing for the app, and what the time is.
#[derive(Clone, Debug)]
pub struct Down {
    /// What the core has given.
    pub next: Next,
    /// By how much the core's time of day is ahead of the phone's. It's zero but for a core that plays the demo.
    pub ahead: Millis,
    /// What the core has given in a box that it can't look into itself.
    pub feature: Option<OfFeature>,
}

/// Something that Google has brought, while the core may not even run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrived {
    /// What it is.
    pub what: Came,
    /// The tags of this app's notifications that are on the screen.
    pub on_screen: Vec<String>,
    /// The language of the app's resources, also when the app is not running.
    pub language: String,
}

/// What Google has brought.
#[derive(Clone, PartialEq, Eq)]
pub enum Came {
    /// A message: the names and the values of its data, as they are.
    Message(Vec<(String, String)>),
    /// Only the word that it has thrown away what waited for this phone, because there was too much.
    Dropped,
}

/// Without the fields: some of them can be a stranger's words.
impl fmt::Debug for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Message(_) => "Message(..)",
            Self::Dropped => "Dropped",
        })
    }
}

/// What to do about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertSays {
    /// What becomes of the notification.
    pub does: Does,
    /// To be given back when that is done, and only then. 0 when there's nothing to remember.
    pub receipt: u64,
    /// What a core that runs in this process has to hear, whether something shows or not.
    pub tells: Option<Tells>,
}

/// What becomes of a notification.
#[derive(Clone, PartialEq, Eq)]
pub enum Does {
    /// Show this one, in the place of the one with the same tag.
    Show(Box<Show>),
    /// Take the one with this tag away.
    Remove {
        /// The tag.
        tag: String,
    },
    /// Nothing at all.
    Nothing,
}

/// Without the tag, which can be the id of a thing.
impl fmt::Debug for Does {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Show(show) => f.debug_tuple("Show").field(show).finish(),
            Self::Remove { .. } => f.write_str("Remove(..)"),
            Self::Nothing => f.write_str("Nothing"),
        }
    }
}
