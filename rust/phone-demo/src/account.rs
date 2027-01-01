//! The account of the phone, as far as a world has one.

use std::sync::Arc;

use cortexkit_fed_client::approvals::{ApprovalError, PendingCards};
use phone_core::phone_deletion::{Action as DeletingAction, Event as DeletingEvent};
use phone_core::phone_devices::account_removal::{
    DecisionEnd, DecisionResult, DeviceRecordOffer, DriverRequest, PrepareEnd, PrepareResult,
};
use phone_core::phone_devices::{
    Action as DevicesAction, DeletionError, Event as DevicesEvent, Private,
};
use phone_core::phone_join::Account as Standing;
use phone_core::{
    LeavePreparationFailure, Leaving, LibraryStore, Membership, Millis, Order, RemovingOrder,
    RemovingReport, Report, RouteEnd,
};

/// Does the orders that are about the account and the pairing.
pub(crate) trait Account: Send {
    /// A core has the world from now on, and this is its store. Returns how the phone stands with its account, and then the
    /// computers of the world if the phone is paired with them.
    fn begins(&mut self, library: Arc<LibraryStore>, all: &Membership) -> Vec<Report>;

    /// Does what the core wants, and returns what comes of it. `all` are the computers of the world.
    fn take(&mut self, order: Order, all: &Membership, now: Millis) -> Vec<Report>;

    /// Goes on as far as the time says.
    fn run(&mut self, _all: &Membership, _now: Millis) -> Vec<Report> {
        Vec::new()
    }

    /// When [`run`](Self::run) has something to do.
    fn wake_at(&self) -> Option<Millis> {
        None
    }

    /// The computers have a vault that knows which keys another one had.
    fn has_vaults(&self) -> bool {
        false
    }

    /// The core is gone.
    fn is_left(&mut self);
}

/// How the store says that the phone stands with its account.
pub(crate) fn standing(membership: &Membership) -> Report {
    Report::Standing(if membership.signed_in {
        Standing::Joined {
            has_computers: !membership.computers.is_empty(),
        }
    } else {
        Standing::None
    })
}

/// Who the phone belongs to, by its store.
pub(crate) fn members(library: Option<&LibraryStore>) -> Membership {
    let members = library.and_then(|library| library.members().ok());
    members
        .map(|(membership, _)| membership)
        .unwrap_or_default()
}

/// The account of a demo. The phone has belonged to it for long, nothing waits there, and nothing can be done with it: the
/// core doesn't let anybody sign in, pair or sign out in a demo.
#[derive(Default)]
pub(crate) struct Invented {
    library: Option<Arc<LibraryStore>>,
    latest_leave_review: u64,
}

impl Account for Invented {
    fn begins(&mut self, library: Arc<LibraryStore>, all: &Membership) -> Vec<Report> {
        self.latest_leave_review = 0;
        // On a full phone this can't be written. Then the phone has no computer, and the pages say so.
        let is_written = library.belongs_to_an_invented_account(all).is_ok();
        let membership = members(Some(&library));
        self.library = Some(library);
        let mut reports = vec![standing(&membership)];
        if is_written {
            reports.push(Report::Membership(membership));
        }
        reports
    }

    fn take(&mut self, order: Order, _: &Membership, _: Millis) -> Vec<Report> {
        let report = match order {
            Order::Devices(action) => nothing_waits(action),
            Order::Deleting(action) => nobody_answers(action),
            Order::Removing(order) => removing_unavailable(order).map(Report::Removing),
            // No alert ever comes from here, so any address will do.
            Order::Route(_) => Some(Report::Routed(RouteEnd::Done)),
            Order::MembersChanged => Some(Report::Membership(members(self.library.as_deref()))),
            Order::PrepareLeave(review) if review > self.latest_leave_review => {
                self.latest_leave_review = review;
                Some(Report::LeavePrepared(
                    review,
                    Err(LeavePreparationFailure::Refused("not_in_the_demo".into())),
                ))
            }
            Order::ConfirmLeave(review) => Some(Report::Left(review, Leaving::Stale)),
            _ => None,
        };
        report.into_iter().collect()
    }

    fn is_left(&mut self) {
        self.library = None;
    }
}

/// The demo that people see has no account service for this. Even an unexpected order must not open a prompt.
fn removing_unavailable(order: RemovingOrder) -> Option<RemovingReport> {
    Some(match order {
        RemovingOrder::ReadOffer(read) => {
            RemovingReport::Offered(read, DeviceRecordOffer::Unavailable)
        }
        RemovingOrder::Do(DriverRequest::Prepare { correlation, .. }) => {
            RemovingReport::Prepared(PrepareEnd {
                correlation,
                result: PrepareResult::Unreachable,
            })
        }
        RemovingOrder::Do(DriverRequest::Confirm {
            correlation,
            registration,
            ..
        }) => RemovingReport::Decided(DecisionEnd {
            correlation,
            registration,
            result: DecisionResult::CancelledOrLost,
            retry: None,
        }),
        RemovingOrder::Do(DriverRequest::Retry {
            correlation,
            registration,
            ..
        }) => RemovingReport::Decided(DecisionEnd {
            correlation,
            registration,
            result: DecisionResult::Unknown,
            retry: None,
        }),
        _ => return None,
    })
}

/// An invented account can't be deleted, so a request about that gets no answer.
pub(crate) fn nobody_answers(action: DeletingAction) -> Option<Report> {
    let event = match action {
        DeletingAction::Send(request) => DeletingEvent::NotAnswered(request.number),
        DeletingAction::Request(call, _) => {
            DeletingEvent::Requested(call, Err(DeletionError::Transport))
        }
        DeletingAction::Look(call, _) => DeletingEvent::Looked(call, Err(DeletionError::Transport)),
        // The work loop does all others itself.
        _ => return None,
    };
    Some(Report::Deleting(event))
}

/// An account's service that knows of no device that waits. The page of a card can't be played: only the client library can
/// make a card, from what the real service has signed.
pub(crate) fn nothing_waits(action: DevicesAction) -> Option<Report> {
    let event = match action {
        DevicesAction::Read(number) => DevicesEvent::Read(
            number,
            Private(Ok(PendingCards::default())),
            Box::new(Ok(None)),
        ),
        DevicesAction::Renew => DevicesEvent::Renewed(true),
        DevicesAction::Register(call, _) => {
            DevicesEvent::Registered(call, Err(ApprovalError::Transport))
        }
        DevicesAction::Answer(answer) => {
            let end = Private(Box::new(Err(ApprovalError::Transport)));
            DevicesEvent::Answered(answer.call, end)
        }
        // The work loop does all others itself, and there are no notices here to say a word about.
        _ => return None,
    };
    Some(Report::Devices(event))
}
