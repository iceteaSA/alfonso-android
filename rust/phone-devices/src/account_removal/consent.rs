use remove_computer::{Decision, Operation, Press as SharedPress, Say};

use super::{
    AccountRemoval, ActiveSheet, DecisionPhase, PendingDecision, PendingLoss, PendingPrepare,
    contract::*, next_number,
};
use crate::{AccountRoster, checklist::ConfirmedCard};

// Match the managed library's deadline, which starts when asking, not when the preview arrives.
const QUESTION_HOLD_MS: i64 = 270_000;

impl ActiveSheet {
    pub(super) fn bump_revision(&mut self) {
        self.actions.revision.0 = next_number(self.actions.revision.0);
    }

    fn next_operation(&mut self) -> Correlation {
        self.last_operation = next_number(self.last_operation);
        Correlation {
            sheet: self.actions.sheet,
            operation: OperationId(self.last_operation),
        }
    }

    pub(super) fn next_local_read(&mut self) -> LocalRead {
        self.last_read = next_number(self.last_read);
        LocalRead {
            sheet: self.actions.sheet,
            id: LocalReadId(self.last_read),
        }
    }

    pub(super) fn take_prepare(&mut self, now: ElapsedMillis) -> Option<Effect> {
        let Operation::Prepare(number) = self.managed.next_step(now.0)? else {
            unreachable!("only a new question can request preparation");
        };
        Some(self.prepare_request(number, now))
    }

    pub(super) fn prepare_request(&mut self, number: u64, now: ElapsedMillis) -> Effect {
        self.checklist = None;
        self.question_since = now;
        let correlation = self.next_operation();
        self.pending_prepare = Some(PendingPrepare {
            correlation,
            number,
        });
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            registration: self.registration,
            target: self.target.clone(),
        })
    }

    pub(super) fn question_expired(&self, now: ElapsedMillis) -> bool {
        now.0 >= self.question_deadline()
    }

    pub(super) fn question_deadline(&self) -> i64 {
        self.question_since.0.saturating_add(QUESTION_HOLD_MS)
    }

    pub(super) fn expire_question(&mut self, now: ElapsedMillis) -> Option<Effect> {
        if self.pending_decision.is_some()
            || self.post_handoff_result
            || self
                .loss_check
                .as_ref()
                .is_some_and(|check| check.auto_confirm.is_some())
            || !self.question_expired(now)
        {
            return None;
        }
        // Expiry releases the material and any in-flight consent read, but leaves the question
        // visible. The managed library renews it only on a fresh Remove tap.
        if self.loss_check.take().is_some() {
            self.bump_revision();
        }
        self.prepared.take().map(|handle| handle.discard())
    }

    pub(super) fn page(
        &mut self,
        roster: Option<&AccountRoster>,
        eligible: bool,
        card: Option<ConfirmedCard<'_>>,
    ) -> Page {
        let (loss_facts, loses, fonsos) = loss_display(self.local.as_ref(), self.loss_unavailable);
        let dismissal = self.dismissal();
        let rendered = self.visit.page_with_checklist(
            self.managed.state(),
            &Say {
                language: self.language,
                name: "", // The visit supplies the captured signed name and mark.
                why: self.from.why(),
                fonsos: &fonsos,
                loses,
                keys: None,
            },
            roster,
            card.as_ref().map(|card| card.names.0),
        );
        Page {
            actions: self.actions,
            primary: self.effective_action(rendered.page.button.as_ref(), eligible, loss_facts),
            rendered,
            dismissal,
            loss_facts,
            open_checklist: card.is_some() && dismissal == Dismissal::Allowed,
        }
    }

    pub(super) fn dismissal(&self) -> Dismissal {
        if self.pending_decision.is_some() || self.cleanup_pending() {
            Dismissal::Busy
        } else {
            Dismissal::Allowed
        }
    }

    pub(super) fn has_handed_off(&self) -> bool {
        self.post_handoff_result
            || self
                .pending_decision
                .as_ref()
                .is_some_and(|decision| decision.phase.has_handed_off())
    }

    fn effective_action(
        &self,
        button: Option<&remove_computer::Button>,
        eligible: bool,
        loss_facts: LossFactsStatus,
    ) -> EffectiveAction {
        match button {
            None => EffectiveAction::None,
            Some(button) if button.works && eligible && self.loss_check.is_none() => {
                match button.press {
                    SharedPress::Remove if loss_facts == LossFactsStatus::Readable => {
                        EffectiveAction::Remove
                    }
                    SharedPress::TryAgain => EffectiveAction::TryAgain,
                    _ => EffectiveAction::Disabled,
                }
            }
            _ => EffectiveAction::Disabled,
        }
    }

    pub(super) fn press(&mut self, press: Press, now: ElapsedMillis) -> Option<Effect> {
        let (status, loses, fonsos) = loss_display(self.local.as_ref(), self.loss_unavailable);
        let (page, number) = self.managed.page(&Say {
            language: self.language,
            name: "",
            why: self.from.why(),
            fonsos: &fonsos,
            loses,
            keys: None,
        });
        match (
            press,
            self.effective_action(page.button.as_ref(), true, status),
        ) {
            (Press::Remove, EffectiveAction::Remove)
                if !self.needs_key && !self.question_expired(now) =>
            {
                self.prepared.as_ref()?;
                self.check_loss_before_confirm(number, None)
            }
            // The library cannot revoke a handle after the adapter has discarded it.
            (Press::TryAgain, EffectiveAction::TryAgain)
                if self.post_handoff_result && self.retry.is_none() =>
            {
                Some(Effect::CloseAndRefresh(self.actions.sheet))
            }
            (Press::Remove, EffectiveAction::Remove)
            | (Press::TryAgain, EffectiveAction::TryAgain)
                if self.managed.press(number, now.0) =>
            {
                self.bump_revision();
                match self.managed.next_step(now.0)? {
                    Operation::MakeKey(number) => {
                        let correlation = self.next_operation();
                        self.pending_key = Some(PendingPrepare {
                            correlation,
                            number,
                        });
                        self.key_consent = self.local.clone();
                        Some(Effect::MakeKey {
                            correlation,
                            refused_registration: self.refused_registration,
                        })
                    }
                    Operation::Prepare(number) => Some(self.prepare_request(number, now)),
                    Operation::Retry(number, handle) => Some(self.take_retry(number, handle)),
                    Operation::RefreshList => Some(Effect::CloseAndRefresh(self.actions.sheet)),
                    Operation::Confirm(_, _) => unreachable!("confirm requires a fresh loss check"),
                }
            }
            _ => None,
        }
    }

    pub(super) fn check_loss_before_confirm(
        &mut self,
        number: u64,
        auto_confirm: Option<u64>,
    ) -> Option<Effect> {
        let reviewed = self.local.clone()?;
        let read = self.next_local_read();
        self.bump_revision();
        self.loss_check = Some(PendingLoss {
            read,
            revision: self.actions.revision,
            number,
            auto_confirm,
        });
        Some(Effect::CheckLoss(LossCheck { read, reviewed }))
    }

    fn take_confirm(&mut self, pending: PendingLoss, now: ElapsedMillis) -> Option<Effect> {
        if let Some(handle) = pending.auto_confirm {
            return self.confirm(pending.number, handle);
        }
        if self.question_expired(now)
            || self.prepared.is_none()
            || !self.managed.press(pending.number, now.0)
        {
            return None;
        }
        let Some(Operation::Confirm(number, library_handle)) = self.managed.next_step(now.0) else {
            unreachable!("an unexpired checked question can only confirm");
        };
        self.confirm(number, library_handle)
    }

    fn confirm(&mut self, number: u64, library_handle: u64) -> Option<Effect> {
        let reviewed = self.local.clone()?;
        let prepared = self.prepared.take()?.consume();
        self.discard_waiting_check_retry();
        assert!(
            prepared.number() == library_handle,
            "managed preparation differs from the held handle"
        );
        let correlation = self.next_operation();
        self.pending_decision = Some(PendingDecision {
            correlation,
            number,
            reviewed,
            local_changed: false,
            phase: DecisionPhase::WaitingForPrompt,
        });
        Some(Effect::Driver(DriverRequest::Confirm {
            correlation,
            registration: self.registration,
            prepared,
        }))
    }

    pub(super) fn renew_without_consent(
        &mut self,
        number: u64,
        now: ElapsedMillis,
        effects: &mut Vec<Effect>,
    ) {
        effects.extend(self.prepared.take().map(|handle| handle.discard()));
        self.managed.decided(number, Decision::Cancelled, now.0);
        effects.extend(self.take_prepare(now));
    }

    fn take_retry(&mut self, number: u64, library_handle: u64) -> Effect {
        let material = self.retry.take().expect("retry requires a held handle");
        let retry = material.handle.consume();
        assert!(
            retry.number() == library_handle,
            "managed retry differs from the held handle"
        );
        let correlation = self.next_operation();
        self.pending_decision = Some(PendingDecision {
            correlation,
            number,
            reviewed: material.reviewed,
            local_changed: false,
            phase: DecisionPhase::Retrying,
        });
        Effect::Driver(DriverRequest::Retry {
            correlation,
            registration: self.registration,
            retry,
        })
    }
}

impl AccountRemoval {
    pub(super) fn confirm_gate(
        &mut self,
        request: GateRequest,
        now: ElapsedMillis,
        effects: &mut Vec<Effect>,
    ) {
        let Some((active, confirm)) = self.active.as_ref().and_then(|active| {
            let confirm = active.pending_decision.as_ref()?;
            (confirm.correlation == request.correlation && !confirm.phase.has_handed_off())
                .then_some((active, confirm))
        }) else {
            effects.push(gate_answer(request, GateAnswer::Deny));
            return;
        };
        let next_phase = match (confirm.phase, request.gate) {
            (DecisionPhase::WaitingForPrompt, ConfirmGate::BeforePrompt) => {
                Some(DecisionPhase::WaitingForSignature)
            }
            (DecisionPhase::WaitingForSignature, ConfirmGate::BeforeSignature) => {
                Some(DecisionPhase::HandedOff)
            }
            _ => None,
        };
        if let Some(phase) = next_phase
            && self.can_prepare_before_handoff(active)
            && !active.question_expired(now)
            && !confirm.local_changed
            && active.local.as_ref() == Some(&confirm.reviewed)
            && !active.loss_unavailable
            && loss_read(&confirm.reviewed.pairing) != LossRead::Unreadable
        {
            let active = self.active.as_mut().unwrap();
            active.pending_decision.as_mut().unwrap().phase = phase;
            if phase == DecisionPhase::HandedOff {
                active.close_check_window();
                active.review_cleanup();
            }
            effects.push(gate_answer(request, GateAnswer::Allow));
        } else {
            effects.push(gate_answer(request, GateAnswer::Deny));
            effects.extend(abandon_confirmation(request.correlation));
            self.settle_decision(Decision::Cancelled, now, effects);
        }
    }

    pub(super) fn can_prepare_before_handoff(&self, active: &ActiveSheet) -> bool {
        self.eligible()
            && active.target_current
            && !active.registration_lost
            && self.is_current(active.actions.sheet.account)
            && self.key.is_some_and(|key| {
                key.registration == active.registration && key.status == KeyStatus::Usable
            })
    }

    pub(super) fn loss_checked(
        &mut self,
        read: LocalRead,
        result: LocalReadResult,
        now: ElapsedMillis,
        effects: &mut Vec<Effect>,
    ) {
        let eligible = self
            .active
            .as_ref()
            .is_some_and(|active| self.can_prepare_before_handoff(active));
        let Some(active) = &mut self.active else {
            return;
        };
        if active
            .loss_check
            .as_ref()
            .is_none_or(|pending| pending.read != read)
        {
            return;
        }
        let pending = active.loss_check.take().unwrap();
        let still_reviewed = pending.revision == active.actions.revision;
        active.bump_revision();
        let same = matches!(&result, LocalReadResult::Facts(facts) if active.local.as_ref() == Some(facts));
        let can_confirm = still_reviewed && eligible && same && !active.question_expired(now);
        let renew = (!can_confirm && pending.auto_confirm.is_some()).then_some(pending.number);
        // A late answer still informs the question but cannot authorize the earlier tap.
        match result {
            LocalReadResult::Facts(_) if can_confirm => {
                effects.extend(active.take_confirm(pending, now));
            }
            LocalReadResult::Facts(facts) => self.update_local(read.sheet, facts, effects),
            LocalReadResult::Unavailable => active.loss_unavailable = true,
        }
        if let Some(number) = renew
            && let Some(active) = &mut self.active
        {
            active.renew_without_consent(number, now, effects);
        }
    }
}

fn gate_answer(request: GateRequest, answer: GateAnswer) -> Effect {
    Effect::Driver(DriverRequest::Gate { request, answer })
}

pub(super) fn abandon_confirmation(correlation: Correlation) -> [Effect; 2] {
    [
        Effect::Driver(DriverRequest::ClosePrompt(correlation)),
        Effect::Driver(DriverRequest::Abandon(correlation)),
    ]
}

fn loss_display(
    local: Option<&LocalFacts>,
    unavailable: bool,
) -> (LossFactsStatus, bool, Vec<&str>) {
    let Some(LocalFacts { pairing, .. }) = local else {
        return (LossFactsStatus::NotYetRead, false, Vec::new());
    };
    let fonsos = match pairing {
        LocalPairing::Paired { fonsos, .. } => fonsos.0.iter().map(String::as_str).collect(),
        _ => Vec::new(),
    };
    let loss = loss_read(pairing);
    let status = if unavailable || loss == LossRead::Unreadable {
        LossFactsStatus::Unreadable
    } else {
        LossFactsStatus::Readable
    };
    (
        status,
        unavailable || loss != LossRead::NothingToLose,
        fonsos,
    )
}

fn loss_read(pairing: &LocalPairing) -> LossRead {
    match pairing {
        LocalPairing::None => LossRead::NothingToLose,
        LocalPairing::Unreadable => LossRead::Unreadable,
        LocalPairing::Paired { loss, .. } => *loss,
    }
}
