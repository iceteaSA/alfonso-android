//! The account's notices about new devices, removals, linked accounts and the deletion of the account: each waits for the word of the rules, and a receipt
//! goes out only when the notice's mark is on the storage.
//!
//! **The connection to the account's service is deaf while a notice waits here.** The library reads nothing from it meanwhile,
//! answers no check and doesn't even look whether it was told to close. So the wait is short, and it ends at once when the
//! connection is to be closed. A notice without a receipt costs nothing: the account sends it again with the next connection.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortexkit_fed_client::StoreError;
use cortexkit_fed_client::control::ControlError;
use fed_core::rdv::SignedPayload;
use phone_core::{AddingReport, Report};
use phone_devices::{Event, Mark, Notice};
use phone_store::LibraryStore;
use tokio::sync::oneshot;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::computer::{Shared, lock};
use crate::outlet::Outlet;
use crate::record::{AccountLine, Line, Receipt};

/// **A guard:** the rules answer in the same moment. Without an account they say nothing, and a loop that is stuck doesn't
/// either. The connection does nothing else for so long, see above.
const PATIENCE: Duration = Duration::from_secs(10);

/// The notice that waits for a word. The library hands them on one after the other, so there's one at most.
pub(crate) struct Notices {
    outlet: Arc<Outlet>,
    waits: Mutex<Option<(Mark, oneshot::Sender<()>)>>,
}

impl Notices {
    pub fn new(outlet: Arc<Outlet>) -> Self {
        Self {
            outlet,
            waits: Mutex::default(),
        }
    }

    /// `phone-devices` has taken a notice in, so it can get its mark and its receipt. A confirmation that comes too late is thrown
    /// away. Then the notice has no mark, and the service sends it again.
    pub fn confirm(&self, mark: &Mark) {
        let mut waits = lock(&self.waits);
        if let Some((_, word)) = waits.take_if(|(its, _)| its == mark) {
            let _ = word.send(());
        }
    }

    /// Hands a notice to the work loop, for `phone-devices`, and waits until it's confirmed. `false` when that hasn't happened in time.
    async fn is_confirmed(&self, notice: Notice, closing: &CancellationToken) -> bool {
        if closing.is_cancelled() {
            return false;
        }
        let (word, said) = oneshot::channel();
        *lock(&self.waits) = Some((notice.mark().clone(), word));
        self.outlet.tell(Report::Devices(Event::Notice(notice)));
        let said = tokio::select! {
            biased;
            () = closing.cancelled() => false,
            said = timeout(PATIENCE, said) => matches!(said, Ok(Ok(()))),
        };
        *lock(&self.waits) = None;
        said
    }
}

/// An addition has come or has ended. Which one it was isn't taken from here: it's a reason to read the account's list, and the storage keeps
/// that reason until the list was read. So the receipt can go out at once.
async fn additions_have_changed(shared: &Shared) -> Result<bool, ControlError> {
    let note = |receipt| shared.note(Line::Account(AccountLine::Notice("addition", receipt)));
    match shared.with_store(LibraryStore::mark_additions).await {
        Some(Ok(marks)) => {
            note(Receipt::Given);
            let marks = u64::try_from(marks).unwrap_or_default();
            shared
                .outlet
                .tell(Report::Adding(AddingReport::ListHasChanged(Some(marks))));
            Ok(true)
        }
        Some(Err(error)) => {
            note(Receipt::NotKept);
            Err(ControlError::Store(StoreError::Backend(Box::new(error))))
        }
        None => Err(ControlError::Store(StoreError::Backend(
            "keeping a mark has panicked".into(),
        ))),
    }
}

/// Takes in what the library has checked. `true` lets it send the receipt.
///
/// What isn't about a device, a removal, a link or the deletion of the account, and what can't be read, gets no receipt, and that is no error: a receipt says
/// that the phone has stored it, and an error would end the connection and bring the same thing back with the next one.
pub(crate) async fn take_in(
    shared: &Shared,
    payload: &SignedPayload,
    closing: &CancellationToken,
) -> Result<bool, ControlError> {
    if matches!(payload, SignedPayload::ComputerAdded(_)) {
        return additions_have_changed(shared).await;
    }
    let Some(kind) = (payload.notice_context()).map(|context| context.family.as_str()) else {
        // For example that a device has joined. The list says so, too.
        return Ok(false);
    };
    let note = |receipt| shared.note(Line::Account(AccountLine::Notice(kind, receipt)));
    let Some(notice) = Notice::read(payload) else {
        note(Receipt::Unreadable);
        return Ok(false);
    };
    let Mark { notice_id, version } = notice.mark().clone();
    if !shared.notices.is_confirmed(notice, closing).await {
        note(Receipt::NoWord);
        return Ok(false);
    }
    let kept = shared.with_store(move |store| store.see_notice(&notice_id, version, kind));
    match kept.await {
        Some(Ok(())) => {
            note(Receipt::Given);
            Ok(true)
        }
        // With an error the library connects anew, and the account sends the notice again.
        Some(Err(error)) => {
            note(Receipt::NotKept);
            Err(ControlError::Store(StoreError::Backend(Box::new(error))))
        }
        None => Err(ControlError::Store(StoreError::Backend(
            "keeping a notice has panicked".into(),
        ))),
    }
}
