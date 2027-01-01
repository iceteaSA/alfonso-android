//! The pages of the features. The core carries them in boxes that it can't look into, and `phone-all` knows what is in them.
//!
//! Nothing here names a feature. All of it follows from the list in `phone-all`.

use std::collections::HashMap;
use std::fmt;

use phone_all::{Input, NAMES, Open, Page};
use phone_core::{Batch, Content, Given, Millis, Next, PageNumber, View};
use phone_views::WaitsKey;

use crate::down::{Bytes, down_after};
use crate::phone::Down;

/// What a screen says about the page of a feature.
///
/// **Several pages can be open at once, at most one of each feature,** and opening one closes none of the core's.
#[derive(Clone)]
pub enum OnFeature {
    /// Open this page. If one of this feature is open, it's closed. **The number of this command is the number of the opening:** the page
    /// has it in `opening`, and the screen names it in `Close` and `OnTop`. It stays the same when a new core opens the page once more.
    Open(Open),
    /// The person has tapped this row of the bell. The page follows in `Core.leads`, or the end is `Refused.Gone` when nothing waits there
    /// any more.
    Waits(WaitsKey),
    /// The person has done something on the page with this number, which is the `number` of the page that they saw. It gets no end: the
    /// page is the answer. Nothing happens if that page isn't open any more, also when another core has opened it anew: then what they
    /// saw may be something else by now.
    Input(PageNumber, Input),
    /// The page was left.
    Close(PageNumber),
    /// This page of a feature lies uppermost now, or, with `None`, a page of the core. To be said after each change, also after a page
    /// was opened. What the person looks at goes before everything else of the features.
    OnTop(Option<PageNumber>),
    /// The window has reopened every form Android gave it, including forms behind other pages.
    Restored,
}

/// Without what the person has done, as in the core.
impl fmt::Debug for OnFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(_) => f.write_str("Open(..)"),
            Self::Waits(_) => f.write_str("Waits(..)"),
            Self::Input(..) => f.write_str("Input(..)"),
            Self::Close(_) => f.write_str("Close(..)"),
            Self::OnTop(_) => f.write_str("OnTop(..)"),
            Self::Restored => f.write_str("Restored"),
        }
    }
}

impl OnFeature {
    pub(crate) fn into_core(self) -> phone_core::OnFeature {
        match self {
            Self::Open(open) => {
                let (feature, what) = open.addressed();
                phone_core::OnFeature::Open { feature, what }
            }
            Self::Waits(row) => phone_core::OnFeature::Waits(row),
            Self::Input(page, input) => phone_core::OnFeature::Input(page, input.parcel()),
            Self::Close(page) => phone_core::OnFeature::Close(page),
            Self::OnTop(page) => phone_core::OnFeature::OnTop(page),
            Self::Restored => phone_core::OnFeature::Restored,
        }
    }

    /// The way back, for the tests.
    #[cfg(feature = "examples")]
    pub(crate) fn of(on: &phone_core::OnFeature) -> Self {
        match on {
            phone_core::OnFeature::Open { feature, what } => {
                Self::Open(Open::of(feature, what.clone()).expect("a feature of the list"))
            }
            phone_core::OnFeature::Waits(row) => Self::Waits(row.clone()),
            phone_core::OnFeature::Input(page, input) => Self::Input(
                *page,
                Input::in_parcel(input).expect("an input of the list"),
            ),
            phone_core::OnFeature::Close(page) => Self::Close(*page),
            phone_core::OnFeature::OnTop(page) => Self::OnTop(*page),
            phone_core::OnFeature::Restored => Self::Restored,
        }
    }
}

/// The name of a feature as the core has it, written in Rust's code.
pub(crate) fn name_of_feature(name: &str) -> Option<&'static str> {
    NAMES.iter().find(|its| **its == name).copied()
}

/// What is in a box of the core. It goes beside what the core gives.
#[derive(Clone, Debug)]
pub enum OfFeature {
    /// For [`Content::Feature`].
    Page {
        /// The revision of the page that this one is compared with. A piece that is the same as there is left out. `None` when nothing is
        /// left out.
        follows: Option<u64>,
        /// The page. Both are large and of different size, so each stands by itself.
        page: Box<Page>,
    },
    /// For [`Given::Opens`].
    Opens(Box<Open>),
}

impl Down {
    /// Opens the box in it, if there is one.
    pub fn new(next: Next, ahead: Millis) -> Self {
        let feature = match &next.given {
            Given::Batch(Batch {
                view: View::Feature(name),
                content: Content::Feature { page, .. },
                ..
            }) => {
                let page = page.clone().and_then(|page| Page::of(name, page));
                page.map(|page| OfFeature::Page {
                    follows: None,
                    page: Box::new(page),
                })
            }
            Given::Opens { feature, what } => {
                Open::of(feature, what.clone()).map(|open| OfFeature::Opens(Box::new(open)))
            }
            _ => None,
        };
        Self {
            next,
            ahead,
            feature,
        }
    }
}

/// The pages of the features as Kotlin has them, for one core.
///
/// The core gives the whole page each time. Whatever in it is the same piece in memory as last time hasn't changed, so it isn't written
/// again, and Kotlin takes the object that it has.
#[derive(Default)]
pub struct Sent(HashMap<&'static str, Last>);

struct Last {
    number: PageNumber,
    revision: u64,
    down: Down,
}

impl Sent {
    /// Kotlin has lost this page, so the next one of it goes whole.
    pub fn is_lost(&mut self, view: &View) {
        if let View::Feature(name) = view {
            self.0.remove(name);
        }
    }

    /// This page was closed. It can be large, and nobody needs it any more.
    pub fn is_closed(&mut self, page: PageNumber) {
        self.0.retain(|_, last| last.number != page);
    }

    /// Writes one thing for the app.
    pub fn down(&mut self, next: Next, ahead: Millis) -> Bytes {
        self.writes(Down::new(next, ahead))
    }

    pub(crate) fn writes(&mut self, mut down: Down) -> Bytes {
        let (name, revision, number) = match &down.next.given {
            Given::Batch(Batch {
                view: View::Feature(name),
                revision,
                content: Content::Feature { number, .. },
            }) => (*name, *revision, *number),
            _ => return down_after(&down, None),
        };
        // Another opening is another page.
        let last = (self.0.remove(name)).filter(|last| last.number == number);
        let Some(OfFeature::Page { follows, .. }) = &mut down.feature else {
            // It has ended without a last word.
            return down_after(&down, None);
        };
        *follows = last.as_ref().map(|last| last.revision);
        let bytes = down_after(&down, last.as_ref().map(|last| &last.down));
        let last = Last {
            number,
            revision,
            down,
        };
        self.0.insert(name, last);
        bytes
    }
}
