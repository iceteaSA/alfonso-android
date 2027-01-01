use super::{AccountRemoval, ActiveSheet, contract::*};

pub(super) enum LocalCleanup {
    AwaitingReceipt(ReviewedAssociation),
    Checking(CleanupCheck),
}

impl ActiveSheet {
    pub(super) fn review_cleanup(&mut self) {
        self.cleanup = self
            .local
            .as_ref()
            .and_then(ReviewedAssociation::read)
            .map(LocalCleanup::AwaitingReceipt);
    }

    pub(super) fn start_cleanup(&mut self) -> Option<Effect> {
        let Some(LocalCleanup::AwaitingReceipt(reviewed)) = self.cleanup.take() else {
            return None;
        };
        let read = self.next_local_read();
        self.cleanup = Some(LocalCleanup::Checking(CleanupCheck {
            read,
            reviewed: reviewed.clone(),
        }));
        Some(Effect::CheckCleanup(CleanupCheck { read, reviewed }))
    }

    pub(super) fn cleanup_pending(&self) -> bool {
        matches!(self.cleanup, Some(LocalCleanup::Checking(_)))
    }
}

impl AccountRemoval {
    pub(super) fn cleanup_checked(
        &mut self,
        read: LocalRead,
        result: LocalReadResult,
    ) -> Option<Effect> {
        let active = self.active.as_mut()?;
        if !matches!(&active.cleanup, Some(LocalCleanup::Checking(check)) if check.read == read) {
            return None;
        }
        let Some(LocalCleanup::Checking(check)) = active.cleanup.take() else {
            unreachable!("only the outstanding cleanup read may settle");
        };
        active.bump_revision();
        // Consume the read even on failure. A later observation cannot reopen cleanup.
        if let LocalReadResult::Facts(facts) = result
            && ReviewedAssociation::read(&facts).as_ref() == Some(&check.reviewed)
        {
            return Some(Effect::Cleanup(CleanupInstruction {
                read,
                reviewed: check.reviewed,
            }));
        }
        None
    }
}

impl ReviewedAssociation {
    fn read(facts: &LocalFacts) -> Option<Self> {
        match &facts.pairing {
            LocalPairing::Paired {
                generation, loss, ..
            } if *loss != LossRead::Unreadable => Some(Self {
                account: facts.account.clone(),
                target: facts.target.clone(),
                generation: *generation,
                revision: facts.revision,
            }),
            _ => None,
        }
    }
}
