//! Changes: calls that do something on a computer, each of them once.
//!
//! One of them can have a piece of a file with it. **Its bytes are read only when the change before it in its sequence has ended,**
//! so there is one piece in memory for each sequence, and none for those that wait. A few questions go this way, too, because
//! their place among the changes matters, such as how much of a file is there. The computer's own list says which they are.

use std::collections::HashMap;
use std::fs::File;
use std::future::poll_fn;
use std::io::{self, ErrorKind, Read as _, Seek as _, SeekFrom};
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use cortexkit_fed_client::{ChangeOrder, OperationKind, OriginCallError, OriginRequest};
use fed_core::frame::CallSurface;
use phone_core::{
    Call, ChangeEnd, ChangeNumber, FilePiece, Millis, NotRun, PieceForm, Report, Sequence,
};
use tokio::time::{Instant, sleep_until};
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::computer::{Computer, Session, Shared, body_of, deadline, kind_in, lock, since};
use crate::meanings;
use crate::record::Line;

/// The services of a computer start one after the other. Until a session is this old, an operation that isn't in its list
/// may still come.
pub(crate) const SERVICES_START: Duration = Duration::from_secs(5);

/// A slot exists from the moment the driver accepts a change until it hands it to the wire library or ends it.
#[derive(Clone, Default)]
pub(crate) struct Waiting(Arc<Mutex<HashMap<ChangeNumber, CancellationToken>>>);

impl Waiting {
    pub fn accepts(&self, number: ChangeNumber) -> Pending {
        let cancelled = CancellationToken::new();
        lock(&self.0).insert(number, cancelled.clone());
        Pending {
            waiting: Some(self.clone()),
            number,
            cancelled,
        }
    }

    pub fn withdraw(&self, number: ChangeNumber) {
        let mut waiting = lock(&self.0);
        if let Some(token) = waiting.remove(&number) {
            token.cancel();
        }
    }
}

/// Carries the slot through the order channel and the driver task. Dropping either can't leave an entry behind.
pub(crate) struct Pending {
    waiting: Option<Waiting>,
    number: ChangeNumber,
    cancelled: CancellationToken,
}

impl Pending {
    pub fn was_withdrawn(&self) -> bool {
        self.cancelled.is_cancelled()
    }

    /// Taking the slot and withdrawing it compete under one lock. Only the winner can decide whether it leaves.
    pub fn take_slot(&mut self) -> bool {
        self.waiting
            .take()
            .is_some_and(|waiting| lock(&waiting.0).remove(&self.number).is_some())
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.take_slot();
    }
}

#[cfg(test)]
mod withdrawal_tests {
    use super::*;

    #[test]
    fn withdrawal_and_wire_handover_cannot_both_win_the_slot() {
        let waiting = Waiting::default();
        let number = ChangeNumber(1);
        let mut pending = waiting.accepts(number);
        let start = std::sync::Barrier::new(2);
        let handed_over = std::thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                waiting.withdraw(number);
            });
            start.wait();
            pending.take_slot()
        });
        assert_ne!(handed_over, pending.was_withdrawn());
        assert!(lock(&waiting.0).is_empty());
    }

    #[test]
    fn dropping_a_change_with_the_channel_or_task_releases_the_slot() {
        let waiting = Waiting::default();
        let pending = waiting.accepts(ChangeNumber(2));
        assert_eq!(lock(&waiting.0).len(), 1);
        drop(pending);
        assert!(lock(&waiting.0).is_empty());
    }
}

/// How far a change has come, for the one behind it in its sequence.
#[derive(Clone, Default)]
pub(crate) struct Ahead {
    /// The library has it and keeps its place, or it never gets it.
    is_handed_over: CancellationToken,
    /// Its end was told.
    has_ended: CancellationToken,
}

/// A change on its way to the library.
struct ToChange {
    required: Option<phone_core::SessionId>,
    report_handoff: bool,
    number: ChangeNumber,
    sequence: Sequence,
    call: Call,
    piece: Option<FilePiece>,
    begun: Instant,
    until: Instant,
    /// The one before it in its sequence.
    before: Option<Ahead>,
    /// Lets the one behind it go to the library. Dropped as soon as the library has this one.
    next: Option<DropGuard>,
    /// Says that this one has ended, when it's dropped with everything else.
    end: Option<DropGuard>,
}

/// Brings a change to the library, which keeps the order of each sequence: the first one that asks there gets the first turn, and the
/// next one goes only when it has really ended, also when nobody waits for its answer any more and over a new connection. So all that
/// is left to do here is to hand each one over after the one before it, also when that one has to wait for a service that starts.
/// **It doesn't wait for the end of the one before,** and one in no sequence waits for nothing.
///
/// There are two exceptions, and both wait for the report of the end, which can come before the end itself. One with a piece of a file
/// waits for it, because the piece would lie in memory meanwhile. And a question waits for it and is waited for, because the library
/// orders only what changes something.
pub(crate) fn begin(
    shared: &Arc<Shared>,
    computer: &Arc<Computer>,
    pending: Pending,
    sequence: Sequence,
    (call, piece): (Call, Option<FilePiece>),
    time: Millis,
    (required, report_handoff): (Option<phone_core::SessionId>, bool),
) {
    let begun = Instant::now();
    let (before, next, end) = match &sequence {
        Sequence::Now => (None, None, None),
        Sequence::InTurn(name) => {
            let mut last = lock(&computer.handing_over);
            last.retain(|_, its| !its.has_ended.is_cancelled());
            let own = Ahead::default();
            let before = last.insert(name.clone(), own.clone());
            let next = own.is_handed_over.drop_guard();
            (before, Some(next), Some(own.has_ended.drop_guard()))
        }
    };
    let change = ToChange {
        required,
        report_handoff,
        number: pending.number,
        sequence,
        call,
        piece,
        begun,
        until: begun + Duration::from_millis(deadline(time)),
        before,
        next,
        end,
    };
    let (its, computer) = (shared.clone(), computer.clone());
    shared.tasks.spawn(change.run(its, computer, pending));
}

impl ToChange {
    async fn run(mut self, shared: Arc<Shared>, computer: Arc<Computer>, mut pending: Pending) {
        let withdrawn = pending.cancelled.clone();
        let end = tokio::select! {
            biased;
            () = withdrawn.cancelled() => ChangeEnd::DidNotRun(NotRun::NotDispatched),
            end = self.ends(&shared, &computer, &mut pending) => end,
        };
        pending.take_slot();
        let end = if pending.was_withdrawn() {
            self.pass_its_turn(&shared);
            ChangeEnd::DidNotRun(NotRun::NotDispatched)
        } else {
            end
        };
        shared.note(Line::Called {
            computer: computer.number,
            operation: self.call.operation,
            end: match &end {
                ChangeEnd::Ran(_) => "Ran".to_owned(),
                ChangeEnd::DidNotRun(why) => format!("{why:?}"),
                ChangeEnd::Unknown(cause) => format!("Unknown: {cause:?}"),
            },
            took: since(self.begun),
        });
        // Every way through `ends` leads to this terminal report.
        shared.outlet.tell(Report::ChangeEnded(self.number, end));
    }

    fn pass_its_turn(&mut self, shared: &Shared) {
        if let Some(before) = self.before.take() {
            let (next, end) = (self.next.take(), self.end.take());
            // Drop this request now, but don't let its successor jump the request ahead of it.
            shared.tasks.spawn(async move {
                before.is_handed_over.cancelled().await;
                drop(next);
                before.has_ended.cancelled().await;
                drop(end);
            });
        }
    }

    async fn ends(
        &mut self,
        shared: &Shared,
        computer: &Computer,
        pending: &mut Pending,
    ) -> ChangeEnd {
        let before = self.before.clone();
        if let Some(before) = &before {
            let far_enough = match self.piece {
                Some(_) => &before.has_ended,
                None => &before.is_handed_over,
            };
            if let Err(why) = self.waits_for(far_enough).await {
                return ChangeEnd::DidNotRun(why);
            }
        }
        // The link may have reconnected while the change waited for its turn.
        let session = match self.required {
            Some(id) => computer.session_with(id),
            None => computer.session(),
        };
        let Some(session) = session else {
            return ChangeEnd::DidNotRun(NotRun::NoConnection);
        };
        let kind = match self.is_offered(&session).await {
            Ok(kind) => kind,
            Err(why) => return ChangeEnd::DidNotRun(why),
        };
        if let (OperationKind::Query, Some(before)) = (kind, &before)
            && let Err(why) = self.waits_for(&before.has_ended).await
        {
            return ChangeEnd::DidNotRun(why);
        }
        let (mut head, mut raw) = (body_of(&self.call), None);
        if let Some(piece) = &self.piece {
            let bytes = match read(piece.clone()).await {
                Ok(bytes) => bytes,
                Err(why) => return ChangeEnd::DidNotRun(why),
            };
            match piece.form {
                PieceForm::Raw => raw = Some(bytes),
                PieceForm::Base64(member) => head = body_with(&self.call, member, &bytes),
            }
        }
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            // It has waited for the service all the time.
            return ChangeEnd::DidNotRun(NotRun::NotReady);
        }
        let left = deadline(left.as_millis().try_into().unwrap_or(Millis::MAX));
        if !pending.take_slot() {
            return ChangeEnd::DidNotRun(NotRun::NotDispatched);
        }
        if self.piece.is_some() {
            shared.outlet.tell(Report::ChangeLeaves(self.number));
        }
        // From here on the end of the session is the library's matter. What has left is asked about in the next one, and what still
        // waits for its turn fails at once as never sent. Whoever wants it done sends it again there.
        let (end, is_session_over) = match kind {
            OperationKind::Mutate => self.hand_over(shared, &session, (head, raw), left).await,
            OperationKind::Query => self.ask(shared, &session, (head, raw), left).await,
        };
        if is_session_over {
            session.lose();
        }
        end
    }

    /// Waits until the change before this one is far enough, but not longer than this one has time.
    async fn waits_for(&self, far_enough: &CancellationToken) -> Result<(), NotRun> {
        tokio::select! {
            biased;
            () = far_enough.cancelled() => Ok(()),
            () = sleep_until(self.until) => Err(NotRun::NotReady),
        }
    }

    /// The only place where a change is handed to the library.
    ///
    /// Says how it has ended, and whether the session takes nothing any more.
    async fn hand_over(
        &mut self,
        shared: &Shared,
        session: &Session,
        (head, bytes): (Vec<u8>, Option<Vec<u8>>),
        time: u64,
    ) -> (ChangeEnd, bool) {
        let request = match bytes {
            Some(payload) => OriginRequest::Framed { head, payload },
            None => OriginRequest::Unary {
                surface: CallSurface::Management,
                body: head,
            },
        };
        let order = match &self.sequence {
            Sequence::Now => ChangeOrder::Now,
            Sequence::InTurn(name) => ChangeOrder::InTurn(name.clone().into_owned()),
        };
        let going = (shared.library).call_mutating_with_verdict(
            &session.wire,
            self.call.service,
            request,
            order,
            time,
        );
        let mut going = pin!(going);
        if self.report_handoff {
            // Report at the handoff, before polling can let the computer answer or send a notice.
            // The first poll may only enqueue in the library; the phone must account for that.
            shared
                .outlet
                .tell(Report::ChangeHandedOver(self.number, session.id));
        }
        // With the first look at it, it has its place in the library's line. Only then may the next one come.
        let ended = poll_fn(|context| match going.as_mut().poll(context) {
            Poll::Ready(result) => Poll::Ready(Some(result)),
            Poll::Pending => Poll::Ready(None),
        });
        let ended = ended.await;
        self.next = None;
        let result = match ended {
            Some(result) => result,
            None => going.await,
        };
        let is_over = is_session_over(&result);
        (meanings::change(result), is_over)
    }

    /// The same for a question. The library refuses to keep a record of something that changes nothing, and gives it no turn
    /// either. So what comes behind it is let go only after its end.
    async fn ask(
        &self,
        shared: &Shared,
        session: &Session,
        (head, bytes): (Vec<u8>, Option<Vec<u8>>),
        time: u64,
    ) -> (ChangeEnd, bool) {
        let (library, wire, service) = (&shared.library, &session.wire, self.call.service);
        let result = match bytes {
            Some(payload) => {
                let result = library.call_framed(wire, service, head, payload, time);
                result.await
            }
            None => {
                let surface = CallSurface::Management;
                let result = library.call_unary(wire, service, surface, head, time);
                result.await
            }
        };
        let is_over = is_session_over(&result);
        (meanings::question(result), is_over)
    }

    /// Waits until the computer offers the operation, while its services may still be starting.
    async fn is_offered(&self, session: &Session) -> Result<OperationKind, NotRun> {
        let give_up = (session.since + SERVICES_START).min(self.until);
        let mut known = None;
        loop {
            let list = tokio::select! {
                biased;
                () = session.over() => return Err(NotRun::NoConnection),
                list = session.wire.wait_for_catalog_change(known) => list,
                () = sleep_until(give_up) => return Err(NotRun::NotOffered),
            };
            let Ok(list) = list else {
                session.lose();
                return Err(NotRun::NoConnection);
            };
            if let Some(kind) = kind_in(&list, &self.call) {
                return Ok(kind);
            }
            known = Some(list.generation);
        }
    }
}

/// The body of a call that has a piece of a file as base64 among its parameters, for a computer that takes no bytes behind them.
fn body_with(call: &Call, member: &str, bytes: &[u8]) -> Vec<u8> {
    // The parameters are an object that the work loop has written. Nothing has to be read of it to add one member at its end.
    let params = call.params.trim_end();
    let params = params.strip_suffix('}').unwrap_or(params);
    let comma = if params.ends_with('{') { "" } else { "," };
    let text = STANDARD.encode(bytes);
    body_of(&Call {
        params: format!(r#"{params}{comma}"{member}":"{text}"}}"#),
        ..*call
    })
}

/// Reads a piece of a file. It can take a while on a slow storage, so it happens beside everything else.
async fn read(piece: FilePiece) -> Result<Vec<u8>, NotRun> {
    let read = tokio::task::spawn_blocking(move || -> io::Result<Vec<u8>> {
        let mut file = File::open(&piece.path)?;
        file.seek(SeekFrom::Start(piece.offset))?;
        let length = usize::try_from(piece.length).map_err(|_| ErrorKind::InvalidInput)?;
        let mut bytes = vec![0; length];
        file.read_exact(&mut bytes)?;
        Ok(bytes)
    });
    match read.await {
        Ok(Ok(bytes)) => Ok(bytes),
        // It's gone, or shorter than it was. Neither ever gets better.
        Ok(Err(error))
            if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::UnexpectedEof) =>
        {
            Err(NotRun::NotReadable)
        }
        // For example too many open files. The next try can go well.
        Ok(Err(_)) | Err(_) => Err(NotRun::NotReady),
    }
}

fn is_session_over<T>(result: &Result<T, OriginCallError>) -> bool {
    matches!(result, Err(OriginCallError::SessionClosed))
}
