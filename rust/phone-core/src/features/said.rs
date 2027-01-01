//! What goes between the features and the screens, for all of them alike.

use phone_feature::{PageNumber, Parcel};
use phone_views::WaitsKey;

/// What a screen says about the page of a feature. What is in it, only that feature knows: see `phone-all`, which makes the parcels.
///
/// **Several pages can be open at once, at most one of each feature,** and opening one closes none of the core's. When a new core
/// starts, the screens open the pages that were open once more, each with a new command.
#[derive(Clone, Debug, PartialEq)]
pub enum OnFeature {
    /// Open the page of this feature. If one is open, it's closed. **The [id](crate::Command::id) of this command is the number of the
    /// page** from then on: every batch of the page has it, and the screen names it in everything below. So the screen knows it at once.
    ///
    /// Given to the next core with [`again`](crate::Command::again), it opens nothing.
    Open {
        /// The name of the feature.
        feature: &'static str,
        /// Which page of it.
        what: Parcel,
    },
    /// The person has tapped this row of the bell: the key of a [`NeedsKey::Feature`](phone_views::NeedsKey::Feature). The feature's page
    /// follows as a [`Given::Opens`](crate::Given::Opens), or [`Refused::Gone`](crate::Refused::Gone) when nothing waits there any more.
    ///
    /// Given to the next core with [`again`](crate::Command::again), it opens nothing.
    Waits(WaitsKey),
    /// The person has done something on this page. **It gets no reply. The page is the answer.** Nothing happens if the page isn't open
    /// any more.
    Input(PageNumber, Parcel),
    /// The page was left. One that isn't open any more stays closed.
    Close(PageNumber),
    /// This page of a feature lies uppermost now, or, with `None`, a page of the core. To be said after each change, also after a page
    /// was opened. What the person looks at goes before everything else of the features.
    OnTop(Option<PageNumber>),
    /// Android has reopened all the forms it brought back. A later activity in the same core doesn't start a new restoration.
    Restored,
}
