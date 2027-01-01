//! Orders for adding one computer, with consent and the exchange bound to the same decision.
//!
//! An adapter executes the orders in order, returns each answer with its number, and calls
//! [`Adder::handle`] with [`Event::Woke`] at [`Adder::wakes_at`]. Order numbers are scoped to
//! the instance. The adapter must discard the previous instance's work when replacing it.

#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod api;
mod machine;
mod notice;
mod record;
mod signing;
mod taking_back;

pub use add_computer_page::{
    Afterwards, Button, ButtonKey, Device, Field, Ground, Link, Look, Network, NotTaken, On, Page,
    Place, Press, RowKey, Says, Secret, Standing, System, Text, TheirName, Title, afterwards,
    typed, words,
};
pub use api::*;
pub use machine::Adder;
pub use notice::{Heard, NoticeRow, Notices, Own, Remembered, Watched};

/// Reads the standing of one account request. A missing, conflicting or unreadable
/// entry is not evidence that the computer was taken back.
pub fn standing_for(
    account: &str,
    request: &str,
    computer: Option<&str>,
    rows: &[ListedAdd],
) -> add_computer_page::Standing {
    use add_computer_page::Standing;
    let mut matching = rows.iter().filter_map(|row| match row {
        ListedAdd::Readable(view) if view.request == request && view.account == account => {
            Some(if computer.is_some_and(|key| view.device_id != key) {
                Standing::NotListed
            } else {
                match view.state {
                    AddState::Waiting | AddState::Ready => Standing::Waiting,
                    AddState::Joined => Standing::Joined,
                    AddState::Cancelled | AddState::Expired => Standing::Gone,
                }
            })
        }
        ListedAdd::Unreadable(Some(id)) if id == request => Some(Standing::NotListed),
        _ => None,
    });
    match (matching.next(), matching.next()) {
        (Some(state), None) => state,
        _ => Standing::NotListed,
    }
}

/// Whether a scan belongs to this flow. The exchange still validates the entire code.
pub fn is_add_scan(text: &str) -> bool {
    text.starts_with("https://cortexkit.io/add#")
}

/// A pending proof alias held by a readable record, for releasing other unclaimed keys after a restart.
pub fn kept_proof(record: &Record) -> Option<String> {
    let (row, _, _) = record::Row::open(record)?;
    row.decision?.pairing.proof_key
}

#[cfg(test)]
mod tests {
    use super::is_add_scan;

    #[test]
    fn scan_dispatch_keeps_even_a_damaged_add_code_with_its_validator() {
        assert!(is_add_scan("https://cortexkit.io/add#damaged"));
        assert!(!is_add_scan("https://cortexkit.io/pair#legacy"));
        assert!(!is_add_scan("https://cortexkit.io.example.net/add#damaged"));
    }
}
