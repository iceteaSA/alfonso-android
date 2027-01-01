use std::collections::HashSet;

use super::contract::{
    Correlation, DriverHandle, DriverRequest, Effect, HandleDiscard, HandleSlot,
};

#[derive(Default)]
pub(super) struct HandleRecord {
    // Keep numbers after the material is gone: late callbacks can outlive even the account.
    seen: HashSet<u64>,
}

// Not Copy: only the current owner can give the material up.
pub(super) struct HeldHandle(HandleDiscard);

impl HandleRecord {
    pub(super) fn len(&self) -> usize {
        self.seen.len()
    }

    pub(super) fn hold(
        &mut self,
        origin: Correlation,
        slot: HandleSlot,
        handle: DriverHandle,
    ) -> Option<HeldHandle> {
        if handle.number() == 0 || !self.seen.insert(handle.number()) {
            return None;
        }
        Some(HeldHandle(HandleDiscard {
            origin,
            slot,
            handle,
        }))
    }
}

impl HeldHandle {
    pub(super) fn number(&self) -> u64 {
        self.0.handle.number()
    }

    pub(super) fn consume(self) -> DriverHandle {
        self.0.handle
    }

    pub(super) fn discard(self) -> Effect {
        Effect::Driver(DriverRequest::Discard(self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account_removal::{AccountLifetime, OperationId, Sheet, SheetId};

    const ORIGIN: Correlation = Correlation {
        sheet: Sheet {
            account: AccountLifetime(1),
            id: SheetId(4),
        },
        operation: OperationId(2),
    };
    const LATE: Correlation = Correlation {
        sheet: Sheet {
            account: AccountLifetime(3),
            id: SheetId(5),
        },
        operation: OperationId(7),
    };

    #[test]
    fn account_removal_taking_a_handle_does_not_make_its_number_reusable() {
        let mut record = HandleRecord::default();
        let number = DriverHandle::new(31);
        let mut preparation = record.hold(ORIGIN, HandleSlot::Preparation, number);
        assert!(record.hold(LATE, HandleSlot::Retry, number).is_none());

        assert_eq!(preparation.take().unwrap().consume(), number);
        assert!(preparation.take().is_none());
        assert!(
            record
                .hold(ORIGIN, HandleSlot::Preparation, number)
                .is_none()
        );
        assert!(record.hold(LATE, HandleSlot::Retry, number).is_none());
    }

    #[test]
    fn account_removal_discarding_retry_leaves_no_handle_to_take_or_hold_again() {
        let mut record = HandleRecord::default();
        let number = DriverHandle::new(31);
        let mut retry = record.hold(ORIGIN, HandleSlot::Retry, number);
        let discarded = retry.take().unwrap().discard();
        assert!(
            matches!(discarded, Effect::Driver(DriverRequest::Discard(notice))
            if notice.origin == ORIGIN && notice.slot == HandleSlot::Retry && notice.handle == number)
        );
        assert!(retry.take().is_none());
        assert!(record.hold(LATE, HandleSlot::Retry, number).is_none());
        assert!(record.hold(LATE, HandleSlot::Preparation, number).is_none());
    }
}
