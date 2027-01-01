//! The saved checklists for one sign-in lifetime. The caller owns the sealed account slot and all I/O.

mod pages;
mod saves;
mod stored;

use std::collections::{HashMap, HashSet, VecDeque};

use crate::{
    Private,
    account_removal::{Account, AccountLifetime, Correlation},
};
use pages::OpenPage;
use saves::PendingSave;

pub use pages::{
    CloseOutcome, CloseSaved, ConfirmedCard, EditSaved, OpenOutcome, OpenSaved, SavedEdits,
    SavedPage, SavedReminder,
};
pub use saves::{
    ConfirmOutcome, ConfirmedList, SaveOutcome, SaveRequest, SaveResult, SaveState, SaveTicket,
};

/// A one-use read ticket. The account lifetime here is not proof of the slot's owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadTicket {
    lifetime: AccountLifetime,
    serial: u64,
}

/// Read the sealed slot for this authenticated account and return its actual owner with the ticket.
#[derive(Debug)]
pub struct ReadRequest {
    /// The account whose slot to read.
    pub account: Account,
    /// The ticket to return with the result.
    pub ticket: ReadTicket,
}

/// What the caller read from the sealed slot, before the collection checks its format.
#[derive(Debug)]
pub enum ReadValue {
    /// The slot held these bytes.
    Stored(Private<Vec<u8>>),
    /// The authenticated slot did not exist.
    Empty,
    /// Storage could not be read; its contents are unknown.
    Failed,
}

/// A finished read. The caller vouches for the owner using the authenticated slot, not the bytes.
#[derive(Debug)]
pub struct ReadReply {
    /// The ticket from the request.
    pub ticket: ReadTicket,
    /// The verified account id of the slot actually read.
    pub owner: Private<String>,
    /// The result for that slot.
    pub value: ReadValue,
}

/// What happened when a sealed-slot read returned.
#[derive(Debug)]
pub enum ReadOutcome {
    /// The ticket or actual slot owner did not match.
    Ignored,
    /// Storage facts changed. A successful read may also start the first waiting save.
    Applied(Option<SaveRequest>),
}

/// What the collection knows about storage for the active account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadState {
    /// No authenticated read has completed.
    Unread,
    /// The authenticated slot is absent.
    Empty,
    /// A valid collection has been read.
    Loaded,
    /// The read failed and may be requested again.
    Failed,
    /// The bytes were malformed. Only separately authorized recovery or account removal may clear them.
    Malformed,
}

/// In-memory checklist collection. Use one instance across account changes and assign a fresh
/// [`AccountLifetime`] to each sign-in, even when signing back into the same account.
///
/// The caller serializes storage writes with account changes and performs any account-bound
/// cleanup. Dropping this collection's account state never deletes a sealed slot.
#[derive(Debug, Default)]
pub struct ChecklistCollection {
    active: Option<Active>,
    read_serial: u64,
    save_serial: u64,
    view_revision: u64,
    demo: bool,
}

#[derive(Debug)]
struct Active {
    account: Account,
    pending_read: Option<ReadTicket>,
    slot: Slot,
    seen: HashSet<Correlation>,
    saved_confirmations: HashMap<Correlation, ConfirmedList>,
    waiting: VecDeque<ConfirmedList>,
    pending_save: Option<PendingSave>,
    save_failed: bool,
    open_saved: Option<OpenPage>,
}

#[derive(Debug)]
enum Slot {
    Unread,
    Read(Private<stored::Lists>),
    Failed,
    Malformed,
}

impl Active {
    fn committed(&self) -> Option<&stored::Lists> {
        match &self.slot {
            Slot::Read(Private(lists)) => Some(lists),
            _ => None,
        }
    }
}

impl ChecklistCollection {
    /// Switch accounts or sign out without touching storage. Repeating the current account is a no-op.
    pub fn set_account(&mut self, account: Option<Account>) {
        if self.active.as_ref().map(|active| &active.account) != account.as_ref() {
            self.active = account.map(|account| Active {
                account,
                pending_read: None,
                slot: Slot::Unread,
                seen: HashSet::new(),
                saved_confirmations: HashMap::new(),
                waiting: VecDeque::new(),
                pending_save: None,
                save_failed: false,
                open_saved: None,
            });
            self.invalidate_saved_actions();
        }
    }

    /// Hide the real account's checklist views and retire their actions. Demo does not leave the
    /// open page or interrupt account-bound storage work.
    pub fn set_demo(&mut self, demo: bool) {
        if self.demo != demo {
            self.demo = demo;
            self.invalidate_saved_actions();
        }
    }

    /// Storage facts for the current account, or `None` when signed out.
    pub fn read_state(&self) -> Option<ReadState> {
        Some(match &self.active.as_ref()?.slot {
            Slot::Unread => ReadState::Unread,
            Slot::Read(Private(lists)) if lists.is_empty() => ReadState::Empty,
            Slot::Read(_) => ReadState::Loaded,
            Slot::Failed => ReadState::Failed,
            Slot::Malformed => ReadState::Malformed,
        })
    }

    /// Request the initial read or explicitly retry a failed read. A malformed slot is not retried.
    pub fn begin_read(&mut self) -> Option<ReadRequest> {
        let active = self.active.as_mut()?;
        if active.pending_read.is_some() || !matches!(active.slot, Slot::Unread | Slot::Failed) {
            return None;
        }

        self.read_serial = self.read_serial.checked_add(1)?;
        let ticket = ReadTicket {
            lifetime: active.account.lifetime,
            serial: self.read_serial,
        };
        active.pending_read = Some(ticket);
        Some(ReadRequest {
            account: active.account.clone(),
            ticket,
        })
    }

    /// Apply a current reply only if the caller verified the slot belongs to the current account.
    /// A reply with the current ticket consumes it even when the owner is wrong; a fresh read is
    /// then needed.
    pub fn finish_read(&mut self, reply: ReadReply) -> ReadOutcome {
        let Some(active) = &mut self.active else {
            return ReadOutcome::Ignored;
        };
        if active.pending_read != Some(reply.ticket) {
            return ReadOutcome::Ignored;
        }
        active.pending_read = None;
        if active.account.id != reply.owner {
            return ReadOutcome::Ignored;
        }

        active.slot = match reply.value {
            ReadValue::Empty => Slot::Read(Private(stored::Lists::new())),
            ReadValue::Failed => Slot::Failed,
            ReadValue::Stored(Private(bytes)) => match stored::decode(&bytes) {
                Some(lists) => Slot::Read(Private(lists)),
                None => Slot::Malformed,
            },
        };
        self.invalidate_saved_actions();
        ReadOutcome::Applied(self.start_next_save())
    }
}
