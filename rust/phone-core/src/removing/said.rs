//! What goes between the screens and the removal of a lost computer from the account.

use std::fmt;

use phone_devices::account_removal::{DisplayedActions, Page, Sheet};
use phone_views::ComputerKey;
use remove_computer::{KeyPage, KeysLeft};
use sentences::Sentence;

use crate::joining::WouldBeLost;

/// Everything about removing a computer from the account that a page can show. Without the feature it's empty for good.
///
/// Every number in it is one that the core has given for what is shown just now. A tap gives it back, and one that is old by then does
/// nothing.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct RemovalFacts {
    /// The open sheet, over whatever is open. No sheet about removing a computer only from the phone is there at the same time. **Signing
    /// out goes before it:** [`AppFacts::leaving`](crate::AppFacts::leaving) can come while this one can't be closed yet.
    pub page: Option<Page>,
    /// What its card about lost words lists, as on the page before a computer is removed from the phone. Empty without such a card, and also
    /// when nobody could read it, which the page says itself.
    pub lost: WouldBeLost,
    /// The computers that can be removed from the account now, paired or not. **A computer that isn't among them gets no line at
    /// all,** and the page for it says nothing about why.
    pub offers: Vec<RemovalOffer>,
    /// One for each list of keys and passwords that isn't done, for "Sign-ins & keys".
    pub reminders: Vec<KeysReminder>,
    /// The list that is open.
    pub list: Option<KeysToChange>,
}

/// The line for one computer.
#[derive(Clone, PartialEq, Eq)]
pub struct RemovalOffer {
    /// The computer, as in [`PairedRow::key`](crate::PairedRow::key) and [`AccountRow::key`](crate::AccountRow::key).
    pub computer: ComputerKey,
    /// What stands above the button, or beside the link for a computer that isn't paired.
    pub text: Sentence,
    /// The button, or the link.
    pub label: Sentence,
    /// For [`OnRemoval::Open`].
    pub open: u64,
}

/// A list that isn't done.
#[derive(Clone, PartialEq, Eq)]
pub struct KeysReminder {
    /// What it says.
    pub words: KeysLeft,
    /// Opens the list, with [`OnRemoval::List`].
    pub open: u64,
}

/// The open list. Its controls are numbers for [`OnRemoval::List`].
#[derive(Clone, PartialEq, Eq)]
pub struct KeysToChange {
    /// What it says.
    pub words: KeyPage,
    /// One number for each row of `words`, in the same order: it ticks the row off, or takes the tick back. Empty while the last change
    /// is being written, and then nothing in the list can be tapped.
    pub rows: Vec<u64>,
    /// "Delete this list". It deletes no key. Not there while something is being written.
    pub delete: Option<u64>,
    /// The person goes back. Not there when they have done so already, and the last change is still being written.
    pub close: Option<u64>,
}

/// What the person does about it. It's done at once, and what comes of it is on the page. [`Refused::Changed`](crate::Refused::Changed)
/// for something that isn't shown any more, and [`Refused::NotNow`](crate::Refused::NotNow) while another sheet about removing or signing
/// out is open. **None of it is given to the next core:** a tap was one on what the last core had shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnRemoval {
    /// The page of a computer is open, whether or not it has the line. The account's service is asked once more whether it offers this.
    SeesTheLine,
    /// The line of [`RemovalOffer::open`]. The sheet comes when the phone has looked what would be lost.
    Open(u64),
    /// The sheet is closed by its button, by going back, or by a tap beside it. It stays while the page can't be closed.
    Dismiss(Sheet),
    /// The button that removes. Android asks the person for it once.
    Remove(DisplayedActions),
    /// The button that tries again.
    TryAgain(DisplayedActions),
    /// The button that closes the sheet after a removal.
    Done(DisplayedActions),
    /// The button on the card with the names of the keys.
    OpenTheList(DisplayedActions),
    /// "Remove…" beside another connection, with [`OtherConnection::handle`](phone_devices::OtherConnection::handle).
    OtherConnection(DisplayedActions, u64),
    /// Something about a list of keys: the number that a [`KeysReminder`] or a [`KeysToChange`] has for it.
    List(u64),
}

/// How many there are, and nothing about whom. The sheet itself keeps what it says out of its text.
impl fmt::Debug for RemovalFacts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RemovalFacts")
            .field("page", &self.page)
            .field("offers", &self.offers.len())
            .field("reminders", &self.reminders.len())
            .field("list", &self.list.is_some())
            .finish()
    }
}

/// Without the computer.
impl fmt::Debug for RemovalOffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemovalOffer(..)")
    }
}

/// Without the name of the computer.
impl fmt::Debug for KeysReminder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeysReminder(..)")
    }
}

/// Without a name.
impl fmt::Debug for KeysToChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeysToChange(..)")
    }
}
