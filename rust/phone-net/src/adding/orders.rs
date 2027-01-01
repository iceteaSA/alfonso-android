use cortexkit_add_computer::Platform;
use phone_add::{self as add, Answer, Bytes, Facts, Work};
use phone_join::Secret;

use super::{
    AddState, AddView, ApprovalNetwork, ApproveBody, ApprovedBy, CallError, CancelBody, Client,
    ComputerPlatform, ExchangeDigests, ExchangeState, FrozenApproval, ListedAdd, MessageBody,
    Messages, NotSent, ObservedNetwork, PhoneApprover, Refusal, StatementBody, Taken, TargetKeys,
    Unknown,
};

impl Client {
    pub(super) async fn execute(&self, token: &Secret, work: Work) -> Option<Answer> {
        Some(match work {
            Work::Take { find } => Answer::Taken(
                self.take(token, find.digits())
                    .await
                    .map(convert)
                    .map_err(convert),
            ),
            Work::SendMessage { request, body } => Answer::Sent(
                self.send_kept_message(token, &request, body)
                    .await
                    .map_err(convert),
            ),
            Work::ReadMessages {
                request,
                after,
                wait_s,
            } => Answer::Messages(
                self.read_messages(token, &request, after, wait_s)
                    .await
                    .map(convert)
                    .map_err(convert),
            ),
            Work::Challenge(facts) => {
                Answer::Challenge(self.challenge(token, &facts).await.map_err(convert))
            }
            Work::Approve { request, body } => Answer::AddView(
                self.approve_kept(token, &request, body)
                    .await
                    .map(convert)
                    .map_err(convert),
            ),
            Work::LeaveStatement { request, body } => Answer::Sent(
                self.leave_kept(token, &request, body)
                    .await
                    .map_err(convert),
            ),
            Work::CancelChallenge {
                selected,
                approver,
                facts,
            } => Answer::Challenge(
                self.challenge_to_cancel(token, selected, &approver, facts.as_deref())
                    .await
                    .map_err(convert),
            ),
            Work::Cancel { request, body } => Answer::AddView(
                self.cancel_kept(token, &request, body)
                    .await
                    .map(convert)
                    .map_err(convert),
            ),
            Work::ListAdds { account } => Answer::Listed(
                self.list(token, &account)
                    .await
                    .map(|(rows, clock_ahead)| add::Listing {
                        rows: rows.into_iter().map(convert).collect(),
                        service_ms: clock_ahead.and_then(|ahead| {
                            u64::try_from(super::driver::wall_millis().saturating_add(ahead)).ok()
                        }),
                    })
                    .map_err(convert),
            ),
            Work::Decline { request } => {
                Answer::Sent(self.decline(token, &request).await.map_err(convert))
            }
            _ => return None,
        })
    }

    async fn challenge(&self, token: &Secret, facts: &Facts) -> Result<add::Challenge, CallError> {
        let frozen = FrozenApproval {
            request_id: &facts.request,
            account: &facts.account,
            m0: facts.m0.expose(),
            keys: target(facts),
            name: &facts.computer.name,
            platform: convert(facts.computer.platform),
            network: classification(facts.far),
            wait_ms: facts.wait_ms,
        };
        let checked = self
            .approve_challenge(token, &frozen, approver(facts))
            .await?;
        Ok(add::Challenge {
            id: checked.id().to_owned(),
            text: Bytes::new(checked.signing_text().as_bytes().to_vec()),
            expires_at_ms: checked.expires_at_ms(),
        })
    }

    async fn challenge_to_cancel(
        &self,
        token: &Secret,
        selected: add::AddView,
        approver: &add::Approver,
        facts: Option<&Facts>,
    ) -> Result<add::Challenge, CallError> {
        let digests = facts
            .map(|facts| ExchangeDigests::from_exchange(facts.m0.expose(), target(facts)))
            .transpose()?;
        let approver = PhoneApprover {
            device_id: &approver.device_id,
            actor_key_id: &approver.key_id,
        };
        let checked = self
            .cancel_challenge(token, &selected.into(), digests.as_ref(), approver)
            .await?;
        Ok(add::Challenge {
            id: checked.id().to_owned(),
            text: Bytes::new(checked.signing_text().as_bytes().to_vec()),
            expires_at_ms: checked.expires_at_ms(),
        })
    }

    async fn send_kept_message(
        &self,
        token: &Secret,
        request: &str,
        body: Bytes,
    ) -> Result<(), CallError> {
        let body = MessageBody::from_bytes(body.expose().to_vec())?;
        self.send_message(token, request, &body).await
    }

    async fn approve_kept(
        &self,
        token: &Secret,
        request: &str,
        body: Bytes,
    ) -> Result<AddView, CallError> {
        let body = ApproveBody::from_bytes(body.expose().to_vec())?;
        self.approve(token, request, &body).await
    }

    async fn cancel_kept(
        &self,
        token: &Secret,
        request: &str,
        body: Bytes,
    ) -> Result<AddView, CallError> {
        let body = CancelBody::from_bytes(body.expose().to_vec())?;
        self.cancel(token, request, &body).await
    }

    async fn leave_kept(
        &self,
        token: &Secret,
        request: &str,
        body: Bytes,
    ) -> Result<(), CallError> {
        let body = StatementBody::from_bytes(body.expose().to_vec())?;
        self.leave_statement(token, request, &body).await
    }
}

fn target(facts: &Facts) -> TargetKeys<'_> {
    TargetKeys {
        x25519_pubkey_hex: &facts.computer.device_key,
        ed25519_pubkey_hex: &facts.computer.ed25519,
        machine_ed25519_pubkey_hex: &facts.computer.machine_key,
    }
}

fn approver(facts: &Facts) -> PhoneApprover<'_> {
    PhoneApprover {
        device_id: &facts.device_id,
        actor_key_id: &facts.key_id,
    }
}

fn classification(far: bool) -> ApprovalNetwork {
    if far {
        ApprovalNetwork::Other
    } else {
        ApprovalNetwork::Same
    }
}

fn convert<A: Into<B>, B>(value: A) -> B {
    value.into()
}

impl From<Taken> for add::Taken {
    fn from(mut taken: Taken) -> Self {
        Self {
            request: taken.request_id,
            m0: Bytes::new(std::mem::take(&mut *taken.m0)),
            expires_at_ms: taken.expires_at_ms,
        }
    }
}

impl From<Messages> for add::Messages {
    fn from(messages: Messages) -> Self {
        Self {
            request: messages.request_id,
            state: messages.state.into(),
            expires_at_ms: messages.expires_at_ms,
            messages: messages
                .messages
                .into_iter()
                .map(|mut message| {
                    (
                        message.number,
                        Bytes::new(std::mem::take(&mut *message.body)),
                    )
                })
                .collect(),
            network: messages.network.map(convert),
        }
    }
}

impl From<ObservedNetwork> for add::Network {
    fn from(network: ObservedNetwork) -> Self {
        match network {
            ObservedNetwork::Same => Self::Same,
            ObservedNetwork::Other { city, country } => Self::Other(add::Place {
                city: city.map(convert),
                country: country.map(convert),
            }),
        }
    }
}

impl From<AddView> for add::AddView {
    fn from(view: AddView) -> Self {
        Self {
            request: view.request_id,
            account: view.account,
            device_id: view.device_id,
            name: view.name,
            platform: view.platform.into(),
            far: view.network == ApprovalNetwork::Other,
            same_proved: view.network == ApprovalNetwork::SameProved,
            state: view.state.into(),
            approved_at_ms: view.approved_at_ms,
            works_at_ms: view.works_at_ms,
            approver_device_id: view.approved_by.device_id,
            approver_name: view.approved_by.name,
        }
    }
}

impl From<add::AddView> for AddView {
    fn from(view: add::AddView) -> Self {
        Self {
            request_id: view.request,
            account: view.account,
            device_id: view.device_id,
            name: view.name,
            platform: view.platform.into(),
            network: match view.same_proved {
                true => ApprovalNetwork::SameProved,
                false => classification(view.far),
            },
            state: view.state.into(),
            approved_at_ms: view.approved_at_ms,
            works_at_ms: view.works_at_ms,
            approved_by: ApprovedBy {
                device_id: view.approver_device_id,
                name: view.approver_name,
            },
        }
    }
}

impl From<ListedAdd> for add::ListedAdd {
    fn from(view: ListedAdd) -> Self {
        match view {
            ListedAdd::Readable(view) => Self::Readable(view.into()),
            ListedAdd::Unreadable { request_id } => Self::Unreadable(request_id),
        }
    }
}

macro_rules! variants {
    ($wire:ident => $machine:path; $($variant:ident),+) => {
        impl From<$wire> for $machine {
            fn from(from: $wire) -> Self {
                match from { $($wire::$variant => Self::$variant),+ }
            }
        }
    };
}

variants!(Platform => ComputerPlatform; Macos, Windows, Linux);
variants!(ComputerPlatform => Platform; Macos, Windows, Linux);
variants!(ExchangeState => add::ExchangeState; Open, Taken, Declined, Approved, Ended);
variants!(AddState => add::AddState; Waiting, Ready, Joined, Cancelled, Expired);

impl From<add::AddState> for AddState {
    fn from(state: add::AddState) -> Self {
        match state {
            add::AddState::Waiting => Self::Waiting,
            add::AddState::Ready => Self::Ready,
            add::AddState::Joined => Self::Joined,
            add::AddState::Cancelled => Self::Cancelled,
            add::AddState::Expired => Self::Expired,
        }
    }
}

variants!(NotSent => add::NotSent; InvalidInput, Unavailable, AlreadyReading);
variants!(Unknown => add::Unknown; NoAnswer, InvalidReply);

impl From<CallError> for add::CallError {
    fn from(error: CallError) -> Self {
        match error {
            CallError::NotSent(why) => Self::NotSent(why.into()),
            CallError::Unknown(why) => Self::Unknown(why.into()),
            CallError::TranscriptMismatch => Self::TranscriptMismatch,
            CallError::Refused(why) => refusal(why),
        }
    }
}

fn refusal(from: Refusal) -> add::CallError {
    use Refusal as R;
    use add::Refusal as To;
    let (why, delay) = match from {
        R::ApprovalUnavailable { retry_after_s } => (To::ApprovalUnavailable, retry_after_s),
        R::AddLimit { retry_after_s } => (To::AddLimit, retry_after_s),
        R::ChallengeLimit { retry_after_s } => (To::ChallengeLimit, retry_after_s),
        R::RateLimited { retry_after_s } => (To::RateLimited, retry_after_s),
        R::ActivationPending { retry_after_s } => (To::ActivationPending, retry_after_s),
        R::BadRequest => (To::BadRequest, None),
        R::FeatureUnavailable => (To::FeatureUnavailable, None),
        R::AddNotFound => (To::AddNotFound, None),
        R::AddConflict => (To::AddConflict, None),
        R::EnrollLimit => (To::EnrollLimit, None),
        R::KeyLimit => (To::KeyLimit, None),
        R::AccountDeletionPending => (To::AccountDeletionPending, None),
        R::DeviceApprovalRequired => (To::DeviceApprovalRequired, None),
        R::NetworkDiffers => (To::NetworkDiffers, None),
        R::EnrolledElsewhere => (To::EnrolledElsewhere, None),
        R::EnrollConflict => (To::EnrollConflict, None),
        R::KeyRetired => (To::KeyRetired, None),
        R::AuthFailed => (To::AuthFailed, None),
        R::DeviceTokenExpired => (To::DeviceTokenExpired, None),
        R::AccountNotActive => (To::AccountNotActive, None),
        R::ActionKeyRequired => (To::ActionKeyRequired, None),
        R::ApproverRemoved => (To::ApproverRemoved, None),
        R::ApproverChanged => (To::ApproverChanged, None),
        R::ChallengeExpired => (To::ChallengeExpired, None),
        R::ChallengeSpent => (To::ChallengeSpent, None),
        R::SignatureInvalid => (To::SignatureInvalid, None),
        R::EnrollmentConflict => (To::EnrollmentConflict, None),
        R::EnrollmentNotFound => (To::EnrollmentNotFound, None),
        R::EnrollmentCancelled => (To::EnrollmentCancelled, None),
        R::EnrollmentAlreadyActive => (To::EnrollmentAlreadyActive, None),
        R::SequenceExhausted => (To::SequenceExhausted, None),
        R::ClientTooOld => (To::ClientTooOld, None),
        R::Other { status } => (To::Other(status), None),
    };
    add::CallError::Refused(why, delay.map(|seconds| seconds.saturating_mul(1000)))
}
