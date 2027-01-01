//! The way of a revoke to its computer, and of its end back to the page of the permissions.
//!
//! The page has asked the person, and knows what the answer means. Here the call only becomes a tap like that of any other page,
//! with a number that nobody gives again. **It leaves the phone once.** After a doubt the library asks the computer what became
//! of it, and then the page reads the list. After an end of the app nothing is sent again either: no page is open then that could
//! want it, and the next list says how things stand.

use phone_changes::{Answer, End, Revoke, Tap};
use phone_permissions::{Call, CallId, SeenWentBack, Why};
use phone_views::{ComputerKey, Json, Now};
use serde_json::value::RawValue;

use super::taps::{Out, Owner, PageTap};
use super::{Do, Doing};
use crate::driver::Order;
use crate::permissions::WENT_BACK_SEEN;

/// How a revoke has ended. The page of the permissions reads an answer itself.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum RevokeEnd {
    Answered(Vec<u8>),
    /// The computer has refused the whole call with this code, and perhaps for this reason.
    Refused(String, Option<Why>),
    /// Surely nothing has reached the computer.
    NotSent,
    NotKnown,
}

impl Doing {
    pub(super) fn sends_went_back_seen(&mut self, seen: SeenWentBack) {
        let change = self.next_change();
        let order = Order::Change {
            report_handoff: false,
            session: None,
            change,
            computer: seen.computer.clone(),
            sequence: phone_changes::Order::PERMISSIONS,
            call: crate::calls::Call {
                service: phone_wire::services::CINGULATE,
                operation: WENT_BACK_SEEN,
                params: seen.params(),
            },
            piece: None,
            time: 10_000,
        };
        self.taps.out.insert(change, Out::WentBackSeen(seen));
        self.act(Do::Order(order));
    }

    /// The person wants a permission ended on one computer.
    pub(super) fn revokes(&mut self, call: Call, now: Now) {
        let params = RawValue::from_string(call.params).ok().map(Json::from);
        let Some((params, computer)) = params.zip(self.number_of(&call.computer)) else {
            return self.act(Do::Revoked(call.id, call.computer, RevokeEnd::NotSent));
        };
        let tap = PageTap {
            id: self.ids.next(),
            owner: Owner::Revoke(call.id, call.computer),
            computer,
            fonso: None,
            tap: Tap::Revoke(Revoke { params }),
            at: None,
            until: None,
            settles: None,
        };
        self.page_taps(tap, now);
    }

    /// `answer` is what the computer has said to it, if anything has come.
    pub(super) fn revoke_ended(
        &mut self,
        call: CallId,
        computer: ComputerKey,
        end: &End,
        answer: Option<&Answer>,
    ) {
        let end = match (end, answer) {
            (End::NotSent | End::Restoring | End::TakenBack, _) => RevokeEnd::NotSent,
            (_, Some(Answer::Body(body))) => RevokeEnd::Answered(body.clone()),
            (_, Some(Answer::Refused { code, detail, .. })) => {
                let why = detail.as_deref().and_then(Why::of_detail);
                RevokeEnd::Refused(code.clone(), why)
            }
            // Without a line on the storage nothing leaves.
            (End::Refused(_), None) => RevokeEnd::NotSent,
            (End::Done(_) | End::MaybeArrived { .. }, None) => RevokeEnd::NotKnown,
        };
        self.act(Do::Revoked(call, computer, end));
    }
}
