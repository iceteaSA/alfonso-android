use super::{AccountRemoval, ActiveSheet, contract::*};

impl AccountRemoval {
    pub(super) fn press_connection(
        &mut self,
        actions: DisplayedActions,
        row_handle: u64,
        next_sheet: SheetId,
        now: ElapsedMillis,
    ) -> Option<Effect> {
        if !self.eligible()
            || !self.is_current(actions.sheet.account)
            || self.used_sheets.contains(&next_sheet)
        {
            return None;
        }
        let key = self.key.filter(|key| key.status == KeyStatus::Usable)?;
        let active = self.active.as_mut()?;
        if active.actions != actions || active.dismissal() != Dismissal::Allowed {
            return None;
        }
        let (_, removal) = active.visit.press(
            row_handle,
            active.managed.state(),
            self.roster.as_ref(),
            now.0,
        )?;
        let managed = removal
            .managed::<u64, u64>()
            .expect("a row opens a new removal before its first request");
        let previous = self.active.take().unwrap();
        self.used_sheets.insert(next_sheet);
        // Only the visit carries over: it remembers confirmed exclusions and the selected mark.
        // The new target's pairing and loss facts must come from a read for the new sheet.
        let mut next = ActiveSheet::new(
            Sheet {
                account: actions.sheet.account,
                id: next_sheet,
            },
            None,
            previous.language,
            previous.visit,
            managed,
            key.registration,
            now,
        );
        let prepare = next.take_prepare(now);
        self.active = Some(next);
        prepare
    }
}
