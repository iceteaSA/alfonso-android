use sentences::Language;

use super::{AccountRemoval, contract::*};
use crate::checklist::{
    CloseOutcome, CloseSaved, ConfirmOutcome, ConfirmedCard, ConfirmedList, OpenOutcome, OpenSaved,
    ReadOutcome, ReadReply, ReadState, SaveOutcome, SaveResult, SaveState, SaveTicket, SavedPage,
    SavedReminder,
};

impl AccountRemoval {
    /// One reminder per unfinished, saved checklist for the current account.
    pub fn saved_checklist_reminders(&self, language: Language) -> Vec<SavedReminder> {
        self.checklists.saved_reminders(language)
    }

    /// The open saved checklist, independent of any removal sheet.
    pub fn saved_checklist_page(&self, language: Language) -> Option<SavedPage> {
        self.checklists.saved_page(language)
    }

    /// The current slot's read status, including a failed or malformed read.
    pub fn checklist_read_state(&self) -> Option<ReadState> {
        self.checklists.read_state()
    }

    /// The current slot's write status, including a failed save that needs an explicit retry.
    pub fn checklist_save_state(&self) -> Option<SaveState> {
        self.checklists.save_state()
    }

    /// Check this atomically with the sealed write, serialized with account changes and cleanup.
    pub fn is_current_checklist_save(&self, ticket: SaveTicket) -> bool {
        self.checklists.is_current_save(ticket)
    }

    pub(super) fn accept_checklist(&mut self, list: ConfirmedList) -> Option<Effect> {
        let confirmation = list.confirmation;
        let ConfirmOutcome::Accepted(save) = self.checklists.accept_confirmed(list) else {
            return None;
        };
        // The account owns the list now. The sheet keeps only the identity needed to draw
        // its own card after that confirmation's write commits.
        if let Some(active) = &mut self.active {
            active.confirmed_checklist = Some(confirmation);
        }
        save.map(Effect::SaveChecklist)
    }

    pub(super) fn checklist_read(&mut self, reply: ReadReply) -> Option<Effect> {
        match self.checklists.finish_read(reply) {
            ReadOutcome::Applied(next) => next.map(Effect::SaveChecklist),
            ReadOutcome::Ignored => None,
        }
    }

    pub(super) fn checklist_saved(
        &mut self,
        ticket: SaveTicket,
        result: SaveResult,
    ) -> Option<Effect> {
        let was_named = self.confirmed_checklist_card().is_some();
        let outcome = self.checklists.finish_save(ticket, result);
        self.refresh_checklist_card(was_named);
        match outcome {
            SaveOutcome::Saved { next, .. } | SaveOutcome::Edited { next } => {
                next.map(Effect::SaveChecklist)
            }
            SaveOutcome::Ignored | SaveOutcome::Failed => None,
        }
    }

    pub(super) fn set_checklist_demo(&mut self, demo: bool) {
        let was_named = self.confirmed_checklist_card().is_some();
        self.checklists.set_demo(demo);
        self.refresh_checklist_card(was_named);
    }

    fn refresh_checklist_card(&mut self, was_named: bool) {
        if was_named != self.confirmed_checklist_card().is_some()
            && let Some(active) = &mut self.active
        {
            // The generic link and the saved list are different destinations. A tap from
            // the old card must not act on the replacement, even on the same sheet.
            active.bump_revision();
        }
    }

    fn confirmed_checklist_card(&self) -> Option<ConfirmedCard<'_>> {
        self.checklists
            .confirmed_card(self.active.as_ref()?.confirmed_checklist?)
    }

    pub(super) fn open_confirmed_checklist(
        &mut self,
        actions: DisplayedActions,
        effects: &mut Vec<Effect>,
    ) {
        if self.demo || !self.can_leave_confirmation(actions) {
            return;
        }
        let Some(card) = self.confirmed_checklist_card() else {
            return;
        };
        if let OpenOutcome::Opened(save) = self.checklists.open_saved(card.open) {
            self.end_sheet(effects, false);
            effects.extend(save.map(Effect::SaveChecklist));
        }
    }

    pub(super) fn open_saved_checklist(&mut self, action: OpenSaved) -> Option<Effect> {
        match self.checklists.open_saved(action) {
            OpenOutcome::Opened(save) => save.map(Effect::SaveChecklist),
            OpenOutcome::Ignored => None,
        }
    }

    pub(super) fn close_saved_checklist(&mut self, action: CloseSaved) -> Option<Effect> {
        match self.checklists.close_saved(action) {
            CloseOutcome::Closed(save) => save.map(Effect::SaveChecklist),
            CloseOutcome::Deferred | CloseOutcome::Ignored => None,
        }
    }
}
