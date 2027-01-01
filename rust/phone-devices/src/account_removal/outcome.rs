use remove_computer::{Decision, Operation};

use super::{AccountRemoval, DecisionPhase, RetryMaterial, contract::*, handles::HeldHandle};

impl AccountRemoval {
    pub(super) fn decided(
        &mut self,
        end: DecisionEnd,
        now: ElapsedMillis,
        effects: &mut Vec<Effect>,
    ) {
        let mut retry = end
            .retry
            .and_then(|retry| self.handles.hold(end.correlation, HandleSlot::Retry, retry));
        let Some(active) = self.active.as_mut().filter(|active| {
            active
                .pending_decision
                .as_ref()
                .is_some_and(|decision| decision.correlation == end.correlation)
        }) else {
            effects.extend(retry.map(HeldHandle::discard));
            return;
        };

        let decision = active.pending_decision.as_ref().unwrap();
        let result = if decision.phase.has_handed_off() {
            match end.result {
                DecisionResult::Confirmed(receipt) => {
                    // Match the SDK target against the signed question, not today's roster.
                    // Managed also checks the scope and the full ordered list from the preview.
                    if receipt
                        .target
                        .matches(&decision.reviewed.account, &decision.reviewed.target)
                    {
                        receipt.into_value()
                    } else {
                        Decision::Unknown(None)
                    }
                }
                DecisionResult::Refused(reason) if decision.phase == DecisionPhase::HandedOff => {
                    Decision::Refused(reason)
                }
                // A refusal of a retry cannot prove that the first decision did not count.
                DecisionResult::CancelledOrLost
                | DecisionResult::Refused(_)
                | DecisionResult::ServiceWithdrawn
                | DecisionResult::Unknown => {
                    if matches!(end.result, DecisionResult::ServiceWithdrawn) {
                        self.record_reads.withdraw();
                    }
                    if end.registration == active.registration && !active.registration_lost {
                        active.retry = retry.take().map(|handle| RetryMaterial {
                            handle,
                            reviewed: decision.reviewed.clone(),
                        });
                    }
                    Decision::Unknown(active.retry.as_ref().map(|retry| retry.handle.number()))
                }
            }
        } else {
            effects.extend(retry.take().map(HeldHandle::discard));
            if decision.phase == DecisionPhase::WaitingForSignature {
                effects.push(Effect::Driver(DriverRequest::ClosePrompt(end.correlation)));
            }
            match end.result {
                DecisionResult::CancelledOrLost => Decision::Cancelled,
                DecisionResult::Refused(reason) => Decision::Refused(reason),
                DecisionResult::ServiceWithdrawn => {
                    // The driver has already ended the call; only the sheet and offer need closing.
                    active.pending_decision = None;
                    self.withdraw_service(effects);
                    return;
                }
                // Even a matching receipt cannot prove a removal when no signature was handed over.
                DecisionResult::Confirmed(_) | DecisionResult::Unknown => Decision::Unknown(None),
            }
        };
        effects.extend(retry.map(HeldHandle::discard));
        self.settle_decision(result, now, effects);
    }

    pub(super) fn settle_decision(
        &mut self,
        result: Decision<u64>,
        now: ElapsedMillis,
        effects: &mut Vec<Effect>,
    ) {
        let active = self.active.as_mut().unwrap();
        let decision = active.pending_decision.take().unwrap();
        if !decision.phase.has_handed_off() || matches!(&result, Decision::Refused(_)) {
            active.checklist = None;
        }
        let whole_receipt = matches!(&result, Decision::Confirmed { whole: true, .. });
        active.managed.decided(decision.number, result, now.0);
        active.post_handoff_result = decision.phase.has_handed_off();
        active.bump_revision();

        if active.managed.state().removed().is_some() {
            if whole_receipt {
                active.checklist_receipt_accepted(decision.correlation);
            }
            effects.extend(active.start_cleanup());
        } else if active.retry.is_none() {
            active.cleanup = None;
        }

        let Some(step) = active.managed.next_step(now.0) else {
            return;
        };
        let Operation::Prepare(number) = step else {
            unreachable!("a new question is the only follow-up after settling a decision");
        };
        let active = self.active.as_ref().unwrap();
        if active.enrollment_replaced || !active.target_current {
            self.end_for_review_change(effects);
        } else if self.can_prepare_before_handoff(active) {
            let active = self.active.as_mut().unwrap();
            active.post_handoff_result = false;
            effects.push(active.prepare_request(number, now));
        } else {
            self.end_sheet(effects, false);
        }
    }
}
