use remove_computer::{KeyList, KeyPage, KeysLeft};
use sentences::Language;

use super::{
    AccountLifetime, ChecklistCollection, Correlation, Private, SaveRequest, SaveTicket,
    saves::SaveChange,
};

/// A reminder or confirmed card's one-use action to open its saved list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenSaved(Private<ViewKey<OpenTarget>>);

/// A one-use action to toggle a specific displayed row or delete the displayed list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditSaved(Private<ViewKey<Edit>>);

/// A one-use action to leave the displayed checklist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseSaved(Private<ViewKey<()>>);

/// What happened when opening a saved checklist.
#[derive(Debug)]
pub enum OpenOutcome {
    /// The reminder or confirmed card no longer matches the collection.
    Ignored,
    /// The checklist opened. Leaving the previous page may have started a write.
    Opened(Option<SaveRequest>),
}

/// What happened when closing a saved checklist.
#[derive(Debug)]
pub enum CloseOutcome {
    /// The close action no longer matches the open page.
    Ignored,
    /// The page stays open until the write undoing a tick settles.
    Deferred,
    /// The page closed and may have started a write to remove completed lists.
    Closed(Option<SaveRequest>),
}

#[derive(Debug)]
pub(super) struct OpenPage {
    pub(super) device: Private<String>,
    generation: u64,
    pub(super) close_after: Option<SaveTicket>,
}

#[derive(Clone, PartialEq, Eq)]
struct ViewKey<T> {
    lifetime: AccountLifetime,
    revision: u64,
    action: T,
}

#[derive(Clone, PartialEq, Eq)]
enum OpenTarget {
    Reminder(String),
    Confirmation(Correlation),
}

#[derive(Clone, PartialEq, Eq)]
enum Edit {
    Toggle(usize),
    Delete,
}

/// One unfinished committed list on Sign-ins & keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedReminder {
    /// The shared reminder wording.
    pub display: Private<KeysLeft>,
    /// Opens exactly the list shown by this reminder.
    pub open: OpenSaved,
}

/// The names and Open action for the current saved list from one exact confirmation.
#[derive(Debug)]
pub struct ConfirmedCard<'a> {
    /// Only the names newly confirmed by this removal, for `Say::keys`.
    pub names: Private<&'a KeyList>,
    /// Opens the saved list, which can also contain earlier unfinished rows.
    pub open: OpenSaved,
}

/// The committed checklist currently open. A pending write never previews its proposed changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPage {
    /// The shared checklist wording and rows.
    pub display: Private<KeyPage>,
    /// Absent while a save is outstanding, when these controls must not work.
    pub edits: Option<SavedEdits>,
    /// Absent once a close request is waiting for an untick to settle.
    pub close: Option<CloseSaved>,
}

/// The controls for one display of a saved checklist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedEdits {
    /// One action per displayed row, in the same order. Each toggles only that occurrence.
    pub rows: Vec<EditSaved>,
    /// Deletes the checklist, not any key or password.
    pub delete: EditSaved,
}

impl ChecklistCollection {
    /// Get the card for a confirmed removal of the entire computer, not just one app connection.
    /// Keep the card generic until that confirmation's own write succeeds, even if an earlier
    /// list for the same computer is already saved.
    pub fn confirmed_card(&self, confirmation: Correlation) -> Option<ConfirmedCard<'_>> {
        if self.demo {
            return None;
        }
        let active = self.active.as_ref()?;
        let saved = active.saved_confirmations.get(&confirmation)?;
        let list = active.committed()?.get(&saved.device_id.0)?;
        (!list.is_done()).then_some(ConfirmedCard {
            names: Private(&saved.list.0),
            open: OpenSaved(Private(ViewKey {
                lifetime: active.account.lifetime,
                revision: self.view_revision,
                action: OpenTarget::Confirmation(confirmation),
            })),
        })
    }

    /// The reminders for unfinished committed lists, even while a save is pending or failed.
    pub fn saved_reminders(&self, language: Language) -> Vec<SavedReminder> {
        if self.demo {
            return Vec::new();
        }
        let Some(active) = &self.active else {
            return Vec::new();
        };
        let Some(lists) = active.committed() else {
            return Vec::new();
        };
        lists
            .iter()
            .filter_map(|(id, list)| {
                Some(SavedReminder {
                    display: Private(list.left(language)?),
                    open: OpenSaved(Private(ViewKey {
                        lifetime: active.account.lifetime,
                        revision: self.view_revision,
                        action: OpenTarget::Reminder(id.clone()),
                    })),
                })
            })
            .collect()
    }

    /// Open a current reminder or confirmed card. Replacing the page retires all of its actions.
    pub fn open_saved(&mut self, OpenSaved(Private(key)): OpenSaved) -> OpenOutcome {
        let Some(active) = &mut self.active else {
            return OpenOutcome::Ignored;
        };
        if self.demo
            || key.lifetime != active.account.lifetime
            || key.revision != self.view_revision
        {
            return OpenOutcome::Ignored;
        }
        let device = match key.action {
            OpenTarget::Reminder(device) => device,
            OpenTarget::Confirmation(confirmation) => {
                let Some(saved) = active.saved_confirmations.get(&confirmation) else {
                    return OpenOutcome::Ignored;
                };
                saved.device_id.0.clone()
            }
        };
        let list = active.committed().and_then(|lists| lists.get(&device));
        if list.is_none_or(|list| list.is_done()) {
            return OpenOutcome::Ignored;
        }
        let previous = active.open_saved.replace(OpenPage {
            device: Private(device),
            generation: self.view_revision,
            close_after: None,
        });
        self.invalidate_saved_actions();
        OpenOutcome::Opened(previous.and_then(|page| self.left_saved(page.device)))
    }

    /// Close the current page. An in-flight untick of a completed list must commit first.
    pub fn close_saved(&mut self, CloseSaved(Private(key)): CloseSaved) -> CloseOutcome {
        let Some(active) = &mut self.active else {
            return CloseOutcome::Ignored;
        };
        let Some(page) = &mut active.open_saved else {
            return CloseOutcome::Ignored;
        };
        if self.demo
            || key.lifetime != active.account.lifetime
            || key.revision != self.view_revision
            || page.close_after.is_some()
        {
            return CloseOutcome::Ignored;
        }
        if let Some(ticket) = active
            .pending_save
            .as_ref()
            .and_then(|save| save.untick_ticket_for(page.generation))
        {
            page.close_after = Some(ticket);
            self.invalidate_saved_actions();
            return CloseOutcome::Deferred;
        }
        let previous = active.open_saved.take().expect("there is an open page");
        self.invalidate_saved_actions();
        CloseOutcome::Closed(self.left_saved(previous.device))
    }

    /// The open saved checklist, with actions for its current committed rows.
    pub fn saved_page(&self, language: Language) -> Option<SavedPage> {
        if self.demo {
            return None;
        }
        let active = self.active.as_ref()?;
        let page = active.open_saved.as_ref()?;
        let display = active.committed()?.get(&page.device.0)?.page(language);
        let edits = active.pending_save.is_none().then(|| {
            let key = |action| {
                EditSaved(Private(ViewKey {
                    lifetime: active.account.lifetime,
                    revision: self.view_revision,
                    action,
                }))
            };
            SavedEdits {
                rows: (0..display.rows.len())
                    .map(|row| key(Edit::Toggle(row)))
                    .collect(),
                delete: key(Edit::Delete),
            }
        });
        Some(SavedPage {
            display: Private(display),
            edits,
            close: page
                .close_after
                .is_none()
                .then_some(CloseSaved(Private(ViewKey {
                    lifetime: active.account.lifetime,
                    revision: self.view_revision,
                    action: (),
                }))),
        })
    }

    /// Save a single current edit. Refuse stale actions or any edit while another save is pending.
    pub fn edit_saved(&mut self, EditSaved(Private(key)): EditSaved) -> Option<SaveRequest> {
        let active = self.active.as_ref()?;
        // A row index is meaningful only on the exact page revision that supplied the action.
        if self.demo
            || key.lifetime != active.account.lifetime
            || key.revision != self.view_revision
            || active.pending_save.is_some()
        {
            return None;
        }
        let page = active.open_saved.as_ref()?;
        let id = &page.device.0;
        let mut proposed = active.committed()?.clone();
        let undo_complete_page = match key.action {
            Edit::Toggle(row) => {
                let list = proposed.get_mut(id)?;
                let was_done = list.is_done();
                list.press(row);
                (was_done && !list.is_done()).then_some(page.generation)
            }
            Edit::Delete => {
                proposed.remove(id)?;
                None
            }
        };
        self.start_save(proposed, SaveChange::Edit { undo_complete_page })
    }

    pub(super) fn invalidate_saved_actions(&mut self) {
        // A revision is never reused, including when a device id or an account returns.
        self.view_revision = self
            .view_revision
            .checked_add(1)
            .expect("checklist view revision exhausted");
    }
}
