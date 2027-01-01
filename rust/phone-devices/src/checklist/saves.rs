use std::collections::btree_map::Entry;

use remove_computer::KeyList;

use super::{
    Account, AccountLifetime, Active, ChecklistCollection, Correlation, Private, Slot, stored,
};

/// A checked list of key and password names for a confirmed whole-computer removal, before renewal or edits.
#[derive(Debug)]
pub struct ConfirmedList {
    /// The account lifetime, sheet and decision operation of the confirmed removal.
    pub confirmation: Correlation,
    /// The full device id reviewed for that removal.
    pub device_id: Private<String>,
    /// The checklist built by `KeyList::new` from the vault's names for this removal.
    pub list: Private<KeyList>,
}

/// A one-use write ticket, never part of the stored bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveTicket {
    lifetime: AccountLifetime,
    serial: u64,
}

/// Write these bytes to this account's sealed slot, or delete the slot if the bytes are absent.
#[derive(Debug)]
pub struct SaveRequest {
    /// The authenticated account and lifetime that own the slot.
    pub account: Account,
    /// Return this ticket once the write settles. Check its currency atomically with the write.
    pub ticket: SaveTicket,
    /// The proposed whole collection, not an update to individual rows.
    pub bytes: Private<Option<Vec<u8>>>,
}

/// Whether the collection took ownership of a confirmed list.
#[derive(Debug)]
pub enum ConfirmOutcome {
    /// The confirmation was already seen, belonged to another account, or lacked a full device id.
    Ignored,
    /// The list is now owned by the account. If it can be saved immediately, start this write.
    Accepted(Option<SaveRequest>),
}

/// The caller's result for a requested write to the sealed slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveResult {
    /// The write committed while the ticket was current.
    Committed,
    /// The write failed and did not change the stored collection.
    Failed,
}

/// What happened when a sealed-slot write returned.
#[derive(Debug)]
pub enum SaveOutcome {
    /// The ticket no longer matches an outstanding write.
    Ignored,
    /// The write failed. The committed collection did not change and waiting saves are paused.
    Failed,
    /// A confirmation's write committed.
    Saved {
        /// The exact confirmation that is now durable.
        confirmation: Correlation,
        /// The next save started by this result, if any.
        next: Option<SaveRequest>,
    },
    /// An edit or deletion committed. Previously paused confirmations still require an explicit retry
    /// unless this was the queued deletion issued by that retry.
    Edited {
        /// The next save started by this result, if any.
        next: Option<SaveRequest>,
    },
}

/// Write status for the current account, independent of the read status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    /// No write is outstanding or failed. Confirmations may still be waiting for a read.
    Idle,
    /// A write is outstanding; only its matching success changes the committed collection.
    Pending,
    /// A write failed. Any waiting saves require an explicit retry, even after a successful edit.
    Failed,
}

#[derive(Debug)]
pub(super) struct PendingSave {
    ticket: SaveTicket,
    change: SaveChange,
    proposed: Private<stored::Lists>,
    left_completion: Option<Private<String>>,
}

#[derive(Debug)]
pub(super) enum SaveChange {
    Confirmation(Correlation),
    Edit { undo_complete_page: Option<u64> },
    Prune { resume_queue: bool },
}

impl PendingSave {
    pub(super) fn untick_ticket_for(&self, generation: u64) -> Option<SaveTicket> {
        matches!(self.change, SaveChange::Edit { undo_complete_page: Some(page) } if page == generation)
            .then_some(self.ticket)
    }
}

impl Active {
    fn is_left_complete(&self, id: &str, list: &KeyList) -> bool {
        list.is_done()
            && self
                .open_saved
                .as_ref()
                .is_none_or(|page| page.device.0 != id)
    }

    fn has_left_completed(&self) -> bool {
        self.committed().is_some_and(|lists| {
            lists
                .iter()
                .any(|(id, list)| self.is_left_complete(id, list))
        })
    }
}

impl ChecklistCollection {
    /// Take ownership of a checked confirmation without waiting for storage or retaining its sheet.
    pub fn accept_confirmed(&mut self, confirmed: ConfirmedList) -> ConfirmOutcome {
        let Some(active) = &mut self.active else {
            return ConfirmOutcome::Ignored;
        };
        if confirmed.confirmation.sheet.account != active.account.lifetime
            || !stored::is_device_id(&confirmed.device_id.0)
            || !active.seen.insert(confirmed.confirmation)
        {
            return ConfirmOutcome::Ignored;
        }

        active.waiting.push_back(confirmed);
        let save = if active.save_failed {
            None
        } else {
            self.start_next_save()
        };
        ConfirmOutcome::Accepted(save)
    }

    /// Write facts for the current account, or `None` when signed out.
    pub fn save_state(&self) -> Option<SaveState> {
        let active = self.active.as_ref()?;
        Some(if active.pending_save.is_some() {
            SaveState::Pending
        } else if active.save_failed {
            SaveState::Failed
        } else {
            SaveState::Idle
        })
    }

    /// Whether this write still owns the active account's pending slot. The caller must check
    /// this atomically with the sealed write, serialized with account changes and slot cleanup.
    pub fn is_current_save(&self, ticket: SaveTicket) -> bool {
        self.active
            .as_ref()
            .and_then(|active| active.pending_save.as_ref())
            .is_some_and(|pending| pending.ticket == ticket)
    }

    /// Settle only a matching write. A dropped proposal can be rebuilt for a confirmation, not an edit.
    pub fn finish_save(&mut self, ticket: SaveTicket, result: SaveResult) -> SaveOutcome {
        let Some(active) = &mut self.active else {
            return SaveOutcome::Ignored;
        };
        let Some(pending) = active
            .pending_save
            .take_if(|pending| pending.ticket == ticket)
        else {
            return SaveOutcome::Ignored;
        };

        self.invalidate_saved_actions();
        let active = self
            .active
            .as_mut()
            .expect("matching save has an active account");
        let close_after_save = active
            .open_saved
            .as_mut()
            .is_some_and(|page| page.close_after.take_if(|close| *close == ticket).is_some());
        if result == SaveResult::Failed {
            active.save_failed = true;
            return SaveOutcome::Failed;
        }

        if close_after_save
            || active
                .open_saved
                .as_ref()
                .is_some_and(|page| !pending.proposed.0.contains_key(&page.device.0))
        {
            active.open_saved = None;
        }
        active
            .saved_confirmations
            .retain(|_, old| pending.proposed.0.contains_key(&old.device_id.0));
        active.slot = Slot::Read(pending.proposed);
        match pending.change {
            SaveChange::Confirmation(confirmation) => {
                let saved = active
                    .waiting
                    .pop_front()
                    .expect("a confirmation save owns the first waiting list");
                // The card uses only this confirmation's fresh names, not the renewed list.
                active
                    .saved_confirmations
                    .retain(|_, old| old.device_id != saved.device_id);
                active.saved_confirmations.insert(confirmation, saved);
                active.save_failed = false;
                SaveOutcome::Saved {
                    confirmation,
                    next: self.start_next_save(),
                }
            }
            SaveChange::Prune { resume_queue: true } => {
                active.save_failed = false;
                SaveOutcome::Edited {
                    next: self.start_next_save(),
                }
            }
            SaveChange::Edit { .. }
            | SaveChange::Prune {
                resume_queue: false,
            } => {
                // A fresh user edit does not retry work paused by an earlier save failure.
                active.save_failed &= !active.waiting.is_empty() || active.has_left_completed();
                let next = if !active.save_failed {
                    self.start_next_save()
                } else {
                    pending
                        .left_completion
                        .and_then(|id| self.start_prune(Some(&id.0)))
                };
                SaveOutcome::Edited { next }
            }
        }
    }

    pub(super) fn left_saved(&mut self, device: Private<String>) -> Option<SaveRequest> {
        let active = self.active.as_mut()?;
        if let Some(pending) = &mut active.pending_save {
            // A final tick may be in the proposal but not yet in the committed collection.
            if pending
                .proposed
                .0
                .get(&device.0)
                .is_some_and(KeyList::is_done)
            {
                pending.left_completion = Some(device);
            }
            return None;
        }
        let complete = active.committed()?.get(&device.0)?;
        if !active.is_left_complete(&device.0, complete) {
            return None;
        }
        let only = active.save_failed.then_some(device.0.as_str());
        self.start_prune(only)
    }

    /// After a failure, try the first waiting change against the still-committed collection.
    pub fn retry_save(&mut self) -> Option<SaveRequest> {
        if self.save_state() != Some(SaveState::Failed) {
            return None;
        }
        self.start_next_save()
    }

    pub(super) fn start_next_save(&mut self) -> Option<SaveRequest> {
        if let Some(prune) = self.start_prune(None) {
            return Some(prune);
        }
        let active = self.active.as_ref()?;
        if active.pending_save.is_some() {
            return None;
        }

        let confirmed = active.waiting.front()?;
        let mut proposed = active.committed()?.clone();
        match proposed.entry(confirmed.device_id.0.clone()) {
            Entry::Vacant(slot) => {
                slot.insert(confirmed.list.0.clone());
            }
            Entry::Occupied(mut slot) => slot.get_mut().renew(confirmed.list.0.clone()),
        }
        self.start_save(proposed, SaveChange::Confirmation(confirmed.confirmation))
    }

    // While saves are paused, leaving a newly completed page authorizes only its
    // own deletion. An earlier failed deletion still needs an explicit retry.
    fn start_prune(&mut self, only: Option<&str>) -> Option<SaveRequest> {
        let active = self.active.as_ref()?;
        let committed = active.committed()?;
        if active.pending_save.is_some() {
            return None;
        }
        let due = |id: &str, list: &KeyList| {
            only.is_none_or(|selected| selected == id) && active.is_left_complete(id, list)
        };
        if !committed.iter().any(|(id, list)| due(id, list)) {
            return None;
        }
        let mut proposed = committed.clone();
        proposed.retain(|id, list| !due(id, list));
        self.start_save(
            proposed,
            SaveChange::Prune {
                resume_queue: only.is_none(),
            },
        )
    }

    pub(super) fn start_save(
        &mut self,
        proposed: stored::Lists,
        change: SaveChange,
    ) -> Option<SaveRequest> {
        let active = self.active.as_mut()?;
        if active.pending_save.is_some() || active.committed().is_none() {
            return None;
        }
        let Ok(bytes) = stored::encode(&proposed) else {
            active.save_failed = true;
            self.invalidate_saved_actions();
            return None;
        };
        self.save_serial = self.save_serial.checked_add(1)?;
        let ticket = SaveTicket {
            lifetime: active.account.lifetime,
            serial: self.save_serial,
        };
        active.pending_save = Some(PendingSave {
            ticket,
            change,
            proposed: Private(proposed),
            left_completion: None,
        });
        let request = SaveRequest {
            account: active.account.clone(),
            ticket,
            bytes: Private(bytes),
        };
        self.invalidate_saved_actions();
        Some(request)
    }
}
