use std::collections::{HashMap, hash_map::Entry};

use remove_computer::{Keyed, Managed, Operation, Refusal, Removal, Roster};
use sentences::Language;

use super::{
    AccountRemoval, ActiveSheet, KnownPairing, consent::abandon_confirmation, contract::*,
    handles::HeldHandle,
};
use crate::{AccountRoster, Private, RemovalVisit, removing::valid_device_entries};

#[derive(Default)]
pub(super) struct DeviceRecordReads {
    pub(super) offered: bool,
    started: HashMap<DeviceRecordReadId, Option<usize>>,
    accepted: Option<usize>,
    restore_from: usize,
}

impl DeviceRecordReads {
    fn start(&mut self, id: DeviceRecordReadId) {
        let order = self.started.len();
        if let Entry::Vacant(entry) = self.started.entry(id) {
            entry.insert(Some(order));
        }
    }

    fn answer(&mut self, id: DeviceRecordReadId, offer: DeviceRecordOffer) -> bool {
        let Some(order) = self.started.get_mut(&id).and_then(Option::take) else {
            return false;
        };
        // Failure completes the read but provides no newer evidence about the offer.
        if offer == DeviceRecordOffer::Unavailable
            || self.accepted.is_some_and(|accepted| order < accepted)
        {
            return false;
        }
        self.accepted = Some(order);
        match offer {
            DeviceRecordOffer::Withdrawn => {
                self.withdraw();
                true
            }
            DeviceRecordOffer::Advertised if order >= self.restore_from => {
                self.offered = true;
                false
            }
            _ => false,
        }
    }

    pub(super) fn withdraw(&mut self) {
        self.offered = false;
        // A read already in flight cannot tell us whether the service is offering removal again.
        self.restore_from = self.started.len();
    }
}

impl KnownPairing {
    fn read(value: &LocalPairing) -> Option<Self> {
        match value {
            LocalPairing::None => Some(Self::Unpaired),
            LocalPairing::Unreadable => None,
            LocalPairing::Paired { generation, .. } => Some(Self::Paired(*generation)),
        }
    }
}

impl AccountRemoval {
    pub(super) fn apply_input(&mut self, input: Input) -> Vec<Effect> {
        let mut effects = Vec::new();
        if let Some(active) = &mut self.active {
            active.expire_checklist(input.now);
            effects.extend(active.expire_question(input.now));
        }
        match input.event {
            Event::AccountChanged(account) if self.account != account => {
                self.end_sheet(&mut effects, false);
                self.checklists.set_account(account.clone());
                self.account = account;
                self.key = None;
                self.roster = None;
                self.registry_floor = None;
                self.record_reads = DeviceRecordReads::default();
                self.used_sheets.clear();
            }
            Event::Foreground(foreground) if self.foreground != foreground => {
                self.foreground = foreground;
                if !foreground && let Some(active) = &mut self.active {
                    active.checklist = None;
                }
                if !self.keep_handed_off() && !foreground {
                    self.end_sheet(&mut effects, false);
                }
            }
            Event::Demo(demo) if self.demo != demo => {
                self.demo = demo;
                self.set_checklist_demo(demo);
                if demo && let Some(active) = &mut self.active {
                    active.checklist = None;
                }
                if !self.keep_handed_off() && demo {
                    self.end_sheet(&mut effects, false);
                }
            }
            Event::ApprovalKey(key) if self.is_current(key.account) && self.key != Some(key) => {
                let before = self.key;
                self.key = Some(key);
                if self.keep_handed_off() {
                    let active = self.active.as_mut().unwrap();
                    if key.registration != active.registration
                        || key.status == KeyStatus::ReplacedOrGone
                    {
                        active.registration_lost = true;
                        effects.extend(active.retry.take().map(|retry| retry.handle.discard()));
                    }
                } else if !self.active.as_ref().is_some_and(|active| {
                    active.needs_key
                        || (before.is_some_and(|before| before.status == KeyStatus::NotLooked)
                            && key.registration == active.registration
                            && matches!(key.status, KeyStatus::Missing | KeyStatus::Usable))
                }) {
                    self.end_sheet(&mut effects, false);
                }
            }
            Event::Registry(reading) => self.install_roster(reading, &mut effects),
            Event::Reconnect(account) if self.is_current(account) => self.invalidate_roster(),
            Event::DeviceRecordStarted(read) if self.is_current(read.account) => {
                self.record_reads.start(read.id);
            }
            Event::DeviceRecordAnswered(read, offer) if self.is_current(read.account) => {
                let was_offered = self.record_reads.offered;
                let withdrawn = self.record_reads.answer(read.id, offer);
                if withdrawn && !self.keep_handed_off() {
                    self.end_sheet(&mut effects, true);
                } else if !withdrawn && was_offered != self.record_reads.offered {
                    self.keep_handed_off();
                }
            }
            Event::Open(open) => effects.extend(self.open(open, input.now)),
            Event::Tap(Tap::Dismiss(sheet))
                if self.active.as_ref().is_some_and(|active| {
                    active.actions.sheet == sheet && active.dismissal() == Dismissal::Allowed
                }) =>
            {
                self.end_sheet(&mut effects, false);
            }
            Event::Tap(Tap::Press(actions, Press::Done)) => {
                // Closing a confirmed result needs no network or key. A local check can still
                // hold the result open after the shared library stops reporting it busy.
                if self.can_leave_confirmation(actions) {
                    self.end_sheet(&mut effects, false);
                }
            }
            Event::Tap(Tap::Press(actions, Press::OpenChecklist)) => {
                self.open_confirmed_checklist(actions, &mut effects);
            }
            Event::Tap(Tap::Press(
                actions,
                Press::OtherConnection {
                    row_handle,
                    next_sheet,
                },
            )) => {
                effects.extend(self.press_connection(actions, row_handle, next_sheet, input.now));
            }
            Event::Tap(Tap::Press(actions, press))
                if self.active.as_ref().is_some_and(|active| {
                    active.actions == actions && self.actions_eligible(active)
                }) =>
            {
                if let Some(effect) = self.active.as_mut().unwrap().press(press, input.now) {
                    if matches!(effect, Effect::CloseAndRefresh(_)) {
                        self.end_for_review_change(&mut effects);
                    }
                    effects.push(effect);
                }
            }
            Event::LocalFactsChanged(sheet, facts) => self.update_local(sheet, facts, &mut effects),
            Event::LossChecked(read, result) => {
                self.loss_checked(read, result, input.now, &mut effects);
            }
            Event::CleanupChecked(read, result) => {
                effects.extend(self.cleanup_checked(read, result))
            }
            Event::Prepared(end) => self.prepared(end, input.now, &mut effects),
            Event::KeyMade(correlation, keyed) => {
                self.key_made(correlation, keyed, input.now, &mut effects);
            }
            Event::Gate(request) => self.confirm_gate(request, input.now, &mut effects),
            Event::Decided(end) => self.decided(end, input.now, &mut effects),
            Event::ChecklistHomeChanged { preparation, home } => {
                self.checklist_home_changed(preparation, home);
            }
            Event::ChecklistCheckNow { preparation, home } => {
                effects.extend(self.checklist_check_now(preparation, home, input.now));
            }
            Event::ChecklistChecked(ticket, result) => {
                effects.extend(self.checklist_checked(ticket, result, input.now));
            }
            Event::ChecklistNamesNow { scope, home } => {
                effects.extend(self.checklist_names_now(scope, home, input.now));
            }
            Event::ChecklistNamed(ticket, result) => {
                if let Some(list) = self.checklist_named(ticket, result) {
                    effects.extend(self.accept_checklist(list));
                }
            }
            Event::ReadChecklist(account) if self.is_current(account) => {
                effects.extend(self.checklists.begin_read().map(Effect::ReadChecklist));
            }
            Event::ChecklistRead(reply) => effects.extend(self.checklist_read(reply)),
            Event::ChecklistSaved(ticket, result) => {
                effects.extend(self.checklist_saved(ticket, result));
            }
            Event::RetryChecklistSave(account) if self.is_current(account) => {
                effects.extend(self.checklists.retry_save().map(Effect::SaveChecklist));
            }
            Event::OpenSavedChecklist(action) => effects.extend(self.open_saved_checklist(action)),
            Event::EditSavedChecklist(action) => {
                effects.extend(
                    self.checklists
                        .edit_saved(action)
                        .map(Effect::SaveChecklist),
                );
            }
            Event::CloseSavedChecklist(action) => {
                effects.extend(self.close_saved_checklist(action));
            }
            _ => {}
        }
        effects
    }

    pub(super) fn is_current(&self, lifetime: AccountLifetime) -> bool {
        self.account
            .as_ref()
            .is_some_and(|account| account.lifetime == lifetime)
    }

    pub(super) fn can_leave_confirmation(&self, actions: DisplayedActions) -> bool {
        self.active.as_ref().is_some_and(|active| {
            active.actions == actions
                && active.dismissal() == Dismissal::Allowed
                && active.managed.state().removed().is_some()
        })
    }

    pub(super) fn eligible(&self) -> bool {
        self.can_open()
            && self.key.is_some_and(|key| {
                self.is_current(key.account)
                    && matches!(
                        key.status,
                        KeyStatus::Usable | KeyStatus::Missing | KeyStatus::NotLooked
                    )
            })
    }

    fn can_open(&self) -> bool {
        self.foreground && !self.demo && self.record_reads.offered && self.roster.is_some()
    }

    pub(super) fn actions_eligible(&self, active: &ActiveSheet) -> bool {
        if active.cleanup_pending() {
            return false;
        }
        if !active.post_handoff_result {
            return self.can_open()
                && (active.needs_key
                    || (self.eligible()
                        && (active.prepared.is_none()
                            || self.key.is_some_and(|key| key.status == KeyStatus::Usable))));
        }
        if !self.is_current(active.actions.sheet.account)
            || !self.foreground
            || self.demo
            || !self.record_reads.offered
        {
            return false;
        }
        // Closing to refresh is local. Only a retry needs a current reading and the original key.
        active.retry.is_none()
            || (self.eligible()
                && !active.registration_lost
                && self.key.is_some_and(|key| {
                    key.registration == active.registration && key.status == KeyStatus::Usable
                }))
    }

    fn install_roster(&mut self, reading: RegistryReading, effects: &mut Vec<Effect>) {
        if self.account.as_ref() != Some(&reading.account)
            || self
                .registry_floor
                .is_some_and(|floor| reading.revision <= floor)
        {
            return;
        }
        let was_current = self.roster.is_some();
        self.registry_floor = Some(reading.revision);
        let observed_target = self.active.as_ref().and_then(|active| {
            let target = &active.target;
            reading
                .rows
                .0
                .iter()
                .find(|row| {
                    row.identity.x25519_pubkey_hex() == target.identity.0.x25519_pubkey_hex()
                })
                .map(|row| {
                    (
                        target.matches_row(row),
                        row.identity.enrollment_id() != target.identity.0.enrollment_id(),
                    )
                })
        });
        self.roster = AccountRoster::try_from(reading).ok();
        if self.roster.is_some() {
            if let Some(active) = &mut self.active {
                let (matches_target, enrollment_replaced) = observed_target.unwrap_or_default();
                active.target_current = matches_target;
                // A returning row does not make an intervening replacement safe to review again.
                active.enrollment_replaced |= enrollment_replaced;
                // Absence is not a contradiction. A changed row for the same device id is.
                if observed_target.is_some() && !matches_target {
                    active.cleanup = None;
                }
                if active.has_handed_off() || !was_current {
                    active.bump_revision();
                }
                if !matches_target && !active.has_handed_off() {
                    self.end_for_review_change(effects);
                }
            }
        } else if was_current {
            self.invalidate_roster();
        }
    }

    fn invalidate_roster(&mut self) {
        self.roster = None;
        if let Some(active) = &mut self.active {
            active.target_current = false;
            active.discard_waiting_check_retry();
            active.visit.invalidate_roster();
            active.bump_revision();
        }
    }

    pub(super) fn end_for_review_change(&mut self, effects: &mut Vec<Effect>) {
        // The reading that exposed the change cannot open the next visit. Keep its revision.
        self.end_sheet(effects, false);
        self.invalidate_roster();
    }

    fn open(&mut self, open: OpenSheet, now: ElapsedMillis) -> Option<Effect> {
        if !self.is_current(open.sheet.account)
            || !self.used_sheets.insert(open.sheet.id)
            || self.active.is_some()
            || !self.eligible()
        {
            return None;
        }
        let visit = RemovalVisit::new(self.roster.as_ref()?, &open.target.0)?;
        if self.account.as_ref() != Some(&open.local.account)
            || !open.local.target.matches_row(visit.target())
        {
            return None;
        }
        let key = self.key?;
        let device = visit.target().identity.x25519_pubkey_hex();
        let without_key = key.status == KeyStatus::Missing;
        let removal = if without_key {
            Removal::without_key(device, now.0)
        } else {
            Removal::new(device, now.0)
        }?;
        let managed = removal.managed::<u64, u64>()?;
        let mut active = ActiveSheet::new(
            open.sheet,
            Some(open.local),
            open.language,
            visit,
            managed,
            key.registration,
            now,
        );
        active.from = open.from;
        active.needs_key = without_key;
        let request = active.take_prepare(now);
        self.active = Some(active);
        request
    }

    pub(super) fn update_local(
        &mut self,
        sheet: Sheet,
        facts: LocalFacts,
        effects: &mut Vec<Effect>,
    ) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if active.actions.sheet != sheet
            || self.account.as_ref() != Some(&facts.account)
            || active.target != facts.target
        {
            return;
        }
        if active.local.as_ref() == Some(&facts) {
            // An unversioned read failure does not replace the last known facts.
            if active.loss_unavailable {
                active.loss_unavailable = false;
                active.bump_revision();
            }
            return;
        }
        if let Some(pairing) = KnownPairing::read(&facts.pairing) {
            if !active.has_handed_off()
                && active
                    .known_pairing
                    .is_some_and(|reviewed| reviewed != pairing)
            {
                self.end_for_review_change(effects);
                return;
            }
            // A failed read must not erase a known pairing that a later read can compare against.
            active.known_pairing = Some(pairing);
        }
        active.local = Some(facts);
        active.loss_unavailable = false;
        active.key_consent = None;
        // Restoring the old facts cannot restore consent or the reviewed cleanup association.
        if let Some(confirm) = &mut active.pending_decision {
            confirm.local_changed = true;
        }
        active.cleanup = None;
        active.bump_revision();
    }

    fn key_made(
        &mut self,
        correlation: Correlation,
        keyed: Keyed,
        now: ElapsedMillis,
        effects: &mut Vec<Effect>,
    ) {
        let Some(active) = &mut self.active else {
            return;
        };
        let Some(pending) = active
            .pending_key
            .take_if(|pending| pending.correlation == correlation)
        else {
            return;
        };
        let keyed = match (keyed, self.key) {
            (Keyed::Made, Some(key)) if key.status == KeyStatus::Usable => {
                active.registration = key.registration;
                active.needs_key = false;
                active.refused_registration = None;
                Keyed::Made
            }
            (Keyed::Made, _) => Keyed::Refused(Refusal::NoKey),
            (other, _) => other,
        };
        if keyed != Keyed::Made {
            active.key_consent = None;
        }
        active.managed.key_made(pending.number, keyed, now.0);
        active.bump_revision();
        effects.extend(active.take_prepare(now));
    }

    fn prepared(&mut self, end: PrepareEnd, now: ElapsedMillis, effects: &mut Vec<Effect>) {
        let handle = match &end.result {
            PrepareResult::Preview(preview) => self.handles.hold(
                end.correlation,
                HandleSlot::Preparation,
                DriverHandle::new(preview.value.0.prepared),
            ),
            _ => None,
        };
        let Some(active) = &mut self.active else {
            effects.extend(handle.map(HeldHandle::discard));
            return;
        };
        let Some(pending) = active
            .pending_prepare
            .as_ref()
            .filter(|pending| pending.correlation == end.correlation)
        else {
            effects.extend(handle.map(HeldHandle::discard));
            return;
        };
        let number = pending.number;
        active.pending_prepare = None;
        let mut scope = None;
        let result = match end.result {
            PrepareResult::Preview(preview)
                if handle.is_some()
                    && self
                        .account
                        .as_ref()
                        .is_some_and(|account| preview.target.matches(account, &active.target))
                    && preview.value.0.entries.first().is_some_and(|first| {
                        first.roster == Roster::Devices
                            && first.id == preview.target.x25519_pubkey_hex.0
                    }) =>
            {
                let preview = preview.value.0;
                // A malformed secondary entry makes vault selection unsafe, not the SDK
                // preview unusable for the removal it already checked.
                if preview.whole
                    && active.target_current
                    && !active.question_expired(now)
                    && valid_device_entries(&preview.entries)
                {
                    scope = Some(ChecklistScope {
                        preparation: end.correlation,
                        target: active.target.clone(),
                        entries: Private(preview.entries.clone()),
                        excluded: Private(active.visit.excluded_entries().to_vec()),
                    });
                }
                active.prepared = handle;
                Ok(preview)
            }
            PrepareResult::Preview(_) => {
                effects.extend(handle.map(HeldHandle::discard));
                Err(Some(Refusal::Other))
            }
            PrepareResult::Unreachable => Err(None),
            PrepareResult::Refused(reason) => Err(Some(reason)),
            PrepareResult::ServiceWithdrawn => {
                self.record_reads.withdraw();
                self.end_sheet(effects, true);
                return;
            }
        };
        if matches!(result, Err(Some(Refusal::NoKey))) {
            active.needs_key = true;
            active.refused_registration = Some(active.registration);
        }
        active.managed.prepared(number, result, now.0);
        active.bump_revision();
        let consent = active.key_consent.take();
        match active.managed.next_step(now.0) {
            Some(Operation::Confirm(number, handle)) => {
                if consent.is_some() && consent == active.local && !active.loss_unavailable {
                    effects.extend(active.check_loss_before_confirm(number, Some(handle)));
                } else {
                    active.renew_without_consent(number, now, effects);
                    return;
                }
            }
            Some(Operation::Prepare(number)) => {
                effects.extend(active.prepared.take().map(HeldHandle::discard));
                effects.push(active.prepare_request(number, now));
                return;
            }
            _ => {}
        }
        // A preview can arrive with no time left to review it.
        effects.extend(active.expire_question(now));
        active.checklist = scope.clone().map(super::ChecklistExchange::new);
        effects.extend(scope.map(Effect::ChecklistScope));
    }

    pub(super) fn withdraw_service(&mut self, effects: &mut Vec<Effect>) {
        self.record_reads.withdraw();
        self.end_sheet(effects, true);
    }

    fn keep_handed_off(&mut self) -> bool {
        let Some(active) = self
            .active
            .as_mut()
            .filter(|active| active.has_handed_off())
        else {
            return false;
        };
        // The new facts invalidate earlier taps, but cannot unsend a signature.
        active.bump_revision();
        true
    }

    pub(super) fn end_sheet(&mut self, effects: &mut Vec<Effect>, withdrawn: bool) {
        if let Some(active) = self.active.take() {
            if let Some(key) = active.pending_key {
                effects.push(Effect::CancelMakeKey(key.correlation));
            }
            effects.extend(active.prepared.map(HeldHandle::discard));
            effects.extend(active.retry.map(|retry| retry.handle.discard()));
            if let Some(confirm) = active.pending_decision
                && !confirm.phase.has_handed_off()
            {
                effects.extend(abandon_confirmation(confirm.correlation));
            }
            if withdrawn {
                effects.push(Effect::ServiceWithdrawn(active.actions.sheet));
            }
        }
    }
}

impl ActiveSheet {
    pub(super) fn new(
        sheet: Sheet,
        local: Option<LocalFacts>,
        language: Language,
        visit: RemovalVisit,
        managed: Managed<u64, u64>,
        registration: RegistrationRevision,
        now: ElapsedMillis,
    ) -> Self {
        Self {
            actions: DisplayedActions {
                sheet,
                revision: ActionRevision(1),
            },
            target: ReviewedTarget::from(visit.target()),
            known_pairing: local
                .as_ref()
                .and_then(|local| KnownPairing::read(&local.pairing)),
            local,
            language,
            from: CameFrom::ThePerson,
            visit,
            managed,
            registration,
            registration_lost: false,
            target_current: true,
            enrollment_replaced: false,
            last_operation: 0,
            needs_key: false,
            refused_registration: None,
            pending_key: None,
            key_consent: None,
            pending_prepare: None,
            prepared: None,
            checklist: None,
            vault_key_registration_requested: false,
            confirmed_checklist: None,
            question_since: now,
            last_read: 0,
            loss_check: None,
            loss_unavailable: false,
            pending_decision: None,
            post_handoff_result: false,
            retry: None,
            cleanup: None,
        }
    }
}

impl CheckedTarget {
    pub(super) fn matches(&self, account: &Account, target: &ReviewedTarget) -> bool {
        let identity = &target.identity.0;
        self.owner == account.id
            && self.x25519_pubkey_hex.0 == identity.x25519_pubkey_hex()
            && self.ed25519_pubkey_hex.0 == identity.ed25519_pubkey_hex()
            && self.platform == target.platform
    }
}

#[cfg(test)]
mod tests {
    use remove_computer::{Entry, Operation, Preview};
    use sentences::Language;

    use super::*;
    use crate::{Private, RosterDevice, RosterIdentity, RosterPlatform};

    #[test]
    fn account_removal_forwards_scope_and_every_checked_entry_in_order() {
        let account = Account {
            lifetime: AccountLifetime(1),
            id: Private("fixture-account".to_owned()),
        };
        let sheet = Sheet {
            account: account.lifetime,
            id: SheetId(4),
        };
        let x25519 = "a0".repeat(32);
        let ed25519 = "de".repeat(32);
        let row = RosterDevice::new(
            RosterIdentity::new(&x25519, &ed25519, "enrollment").unwrap(),
            "Orchard",
            RosterPlatform::from_registry("linux"),
            "0",
            true,
        )
        .unwrap();
        let target = CheckedTarget {
            owner: account.id.clone(),
            x25519_pubkey_hex: Private(x25519.clone()),
            ed25519_pubkey_hex: Private(ed25519),
            platform: Private(row.platform.clone()),
        };
        let first = Entry {
            id: x25519.clone(),
            roster: Roster::Devices,
        };
        let app = |byte: &str| Entry {
            id: byte.repeat(32),
            roster: Roster::Devices,
        };
        let machine = Entry {
            id: "01R0JWVT407239QMRW9WZ9GPZD".to_owned(),
            roster: Roster::Keys,
        };
        let original = vec![first, machine, app("c3"), app("b2")];
        let mut reordered = original.clone();
        reordered.swap(2, 3);
        let mut changed = original.clone();
        changed[3] = app("b3");

        for (whole, entries) in [(true, original), (true, reordered), (false, changed)] {
            let mut adapter = AccountRemoval {
                account: Some(account.clone()),
                foreground: true,
                key: Some(ApprovalKey {
                    account: account.lifetime,
                    registration: RegistrationRevision(5),
                    status: KeyStatus::Usable,
                }),
                record_reads: DeviceRecordReads {
                    offered: true,
                    ..DeviceRecordReads::default()
                },
                roster: AccountRoster::new(&account.id.0, 1, vec![row.clone()]),
                ..AccountRemoval::default()
            };
            let now = ElapsedMillis(90);
            let Some(Effect::Driver(DriverRequest::Prepare { correlation, .. })) = adapter.open(
                OpenSheet {
                    sheet,
                    target: Private(row.identity.clone()),
                    local: LocalFacts {
                        account: account.clone(),
                        target: ReviewedTarget::from(&row),
                        revision: LossRevision(8),
                        pairing: LocalPairing::None,
                    },
                    language: Language::English,
                    from: CameFrom::ThePerson,
                },
                now,
            ) else {
                panic!("expected one Prepare");
            };
            let make_preview = |entries| Preview {
                prepared: 31,
                whole,
                entries,
                last_approver: false,
            };
            let effects = adapter.apply(Input {
                now,
                event: Event::Prepared(PrepareEnd {
                    correlation,
                    result: PrepareResult::Preview(CheckedPreview {
                        target: target.clone(),
                        value: Private(make_preview(entries.clone())),
                    }),
                }),
            });
            if whole {
                let [Effect::ChecklistScope(scope)] = effects.as_slice() else {
                    panic!("expected one checked preview scope, got {effects:?}");
                };
                assert_eq!(scope.preparation, correlation);
                assert_eq!(scope.target, ReviewedTarget::from(&row));
                assert_eq!(scope.entries.0, entries);
                assert!(scope.excluded.0.is_empty());
            } else {
                assert!(effects.is_empty());
            }

            // The shared question doesn't display entry IDs. Compare the managed state directly.
            let mut expected = Removal::new(&x25519, now.0)
                .unwrap()
                .managed::<u64, u64>()
                .unwrap();
            let Some(Operation::Prepare(number)) = expected.next_step(now.0) else {
                panic!("expected managed Prepare");
            };
            expected.prepared(number, Ok(make_preview(entries)), now.0);
            assert_eq!(adapter.active.unwrap().managed.state(), expected.state());
        }
    }
}
