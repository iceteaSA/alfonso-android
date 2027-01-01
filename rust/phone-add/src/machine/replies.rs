use add_computer_page as page;

use super::{Adder, keeping::Commit};
use crate::record::Row;
use crate::{Answer, CallError, Challenge, Destination, Facts, Now, Phase, Refusal};

pub(super) enum Wait {
    Take {
        page: u64,
        declined: Option<u64>,
    },
    Begin {
        page: u64,
        digest: [u8; 32],
    },
    First {
        page: u64,
    },
    Poll {
        page: u64,
        after: u8,
    },
    Prepare {
        page: u64,
        facts: Box<Facts>,
    },
    Proof {
        page: u64,
    },
    Check {
        page: u64,
    },
    Write {
        value: Option<Box<(Phase, Row)>>,
        goal: Commit,
    },
    ReadRecord,
    Send {
        page: u64,
    },
    Approve {
        page: u64,
        request: String,
    },
    Leave {
        page: u64,
        request: String,
    },
    CancelChallenge {
        page: u64,
        request: String,
    },
    CancelSign {
        page: u64,
        request: String,
        challenge: Challenge,
    },
    Cancel {
        page: u64,
        request: String,
    },
    List {
        page: u64,
        request: String,
    },
    Decline {
        page: u64,
    },
    Deliver(Destination),
    Pairing,
}

impl Wait {
    fn matches(&self, answer: &Answer) -> bool {
        matches!(
            (self, answer),
            (Self::Take { .. }, Answer::Taken(_))
                | (Self::Begin { .. }, Answer::RunStarted(_))
                | (Self::Poll { .. }, Answer::Messages(_))
                | (
                    Self::First { .. }
                        | Self::Send { .. }
                        | Self::Leave { .. }
                        | Self::Decline { .. },
                    Answer::Sent(_)
                )
                | (
                    Self::Prepare { .. } | Self::CancelChallenge { .. },
                    Answer::Challenge(_)
                )
                | (Self::Proof { .. }, Answer::Proof(_))
                | (
                    Self::Check { .. } | Self::CancelSign { .. },
                    Answer::Checked(_)
                )
                | (Self::Write { .. }, Answer::Written(_))
                | (Self::ReadRecord, Answer::ReadRecord(_))
                | (
                    Self::Approve { .. } | Self::Cancel { .. },
                    Answer::AddView(_)
                )
                | (Self::List { .. }, Answer::Listed(_))
                | (Self::Deliver(_), Answer::Delivered(_))
                | (Self::Pairing, Answer::PairingStored(_))
        )
    }
}

impl Adder {
    pub(super) fn answer(&mut self, number: u64, answer: Answer) {
        if !self
            .pending
            .get(&number)
            .is_some_and(|wait| wait.matches(&answer))
        {
            return;
        }
        let Some(wait) = self.pending.remove(&number) else {
            return;
        };
        match (wait, answer) {
            (Wait::Take { page, declined }, Answer::Taken(result)) => {
                self.taken(number, page, declined, result)
            }
            (Wait::Begin { page, digest }, Answer::RunStarted(result)) => {
                self.run_started(page, digest, result)
            }
            (Wait::First { page }, Answer::Sent(result)) => self.first_sent(page, result),
            (Wait::Poll { page, after }, Answer::Messages(result)) => {
                self.messages(page, after, result)
            }
            (Wait::Prepare { page, facts }, Answer::Challenge(result)) => {
                self.prepared(page, *facts, result)
            }
            (Wait::Proof { page }, Answer::Proof(result)) => self.made_proof(page, result),
            (Wait::Check { page }, Answer::Checked(result)) => self.checked(page, result),
            (Wait::Write { value, goal }, Answer::Written(result)) => {
                self.written(value.map(|value| *value), goal, result)
            }
            (Wait::Send { page }, Answer::Sent(result)) => {
                self.page_event(page::Event::Sent(page, sent(result, self.now)))
            }
            (Wait::Approve { page, request }, Answer::AddView(result)) => {
                self.approved(page, &request, result)
            }
            (Wait::Leave { page, request }, Answer::Sent(result)) => {
                self.left(page, &request, sent(result, self.now));
            }
            (Wait::CancelChallenge { page, request }, Answer::Challenge(result)) => {
                self.cancel_challenge(page, request, result)
            }
            (
                Wait::CancelSign {
                    page,
                    request,
                    challenge,
                },
                Answer::Checked(result),
            ) => self.cancel_checked(page, &request, challenge, result),
            (Wait::Cancel { page, request }, Answer::AddView(result)) => {
                self.cancelled(page, &request, result)
            }
            (Wait::List { page, request }, Answer::Listed(result)) => {
                self.listed(page, &request, result)
            }
            (Wait::Decline { page }, Answer::Sent(result)) => {
                self.page_event(page::Event::Declined(page, sent(result, self.now)))
            }
            (Wait::Deliver(destination), Answer::Delivered(result)) => {
                self.delivered(number, destination, result)
            }
            (Wait::Pairing, Answer::PairingStored(stored)) => {
                self.pairing_wait = false;
                if !stored {
                    self.stop()
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn wall(ms: u64) -> Option<i64> {
    i64::try_from(ms).ok()
}

fn sent(result: Result<(), CallError>, now: Now) -> page::Sent {
    match result {
        Ok(()) => page::Sent::Arrived,
        Err(error) => refused(error, now).map_or(page::Sent::NoAnswer, page::Sent::Refused),
    }
}

pub(crate) fn cancel_error(error: CallError, now: Now) -> page::TakenBack {
    match error {
        CallError::Refused(Refusal::EnrollmentCancelled, _) => page::TakenBack::Done,
        CallError::Refused(Refusal::EnrollmentAlreadyActive, _) => page::TakenBack::Joined,
        _ => refused(error, now).map_or(page::TakenBack::NoAnswer, page::TakenBack::Refused),
    }
}

pub(crate) fn refused(error: CallError, now: Now) -> Option<page::Refusal> {
    use page::Refusal as P;
    let (why, wait) = match error {
        CallError::NotSent(_) | CallError::Unknown(_) => return None,
        CallError::TranscriptMismatch => return Some(P::Mistake),
        CallError::Refused(why, wait) => (why, wait),
    };
    let until = wait.and_then(|ms| wall(now.wall.saturating_add(ms)));
    Some(match why {
        Refusal::FeatureUnavailable => P::SwitchedOff,
        Refusal::AddNotFound | Refusal::EnrollmentNotFound => P::NoRequest,
        Refusal::EnrollLimit | Refusal::KeyLimit => P::Full,
        Refusal::AccountDeletionPending => P::Deleting,
        Refusal::DeviceApprovalRequired | Refusal::ActionKeyRequired => P::NoKey,
        Refusal::ApprovalUnavailable | Refusal::ActivationPending | Refusal::SequenceExhausted => {
            P::Busy
        }
        Refusal::NetworkDiffers => P::NetworkDiffers,
        Refusal::EnrolledElsewhere => P::Elsewhere,
        Refusal::EnrollConflict | Refusal::EnrollmentAlreadyActive => P::Here,
        Refusal::KeyRetired => P::KeyRetired,
        Refusal::AddLimit => P::ThreeFar { until },
        Refusal::ChallengeLimit | Refusal::RateLimited => P::TooOften { until },
        Refusal::AuthFailed | Refusal::DeviceTokenExpired | Refusal::AccountNotActive => {
            P::SignedOut
        }
        Refusal::ChallengeExpired => P::ChallengeOver,
        Refusal::BadRequest
        | Refusal::AddConflict
        | Refusal::SignatureInvalid
        | Refusal::ChallengeSpent
        | Refusal::ApproverRemoved
        | Refusal::ApproverChanged
        | Refusal::EnrollmentConflict
        | Refusal::EnrollmentCancelled => P::Mistake,
        Refusal::ClientTooOld | Refusal::Other(_) => P::Unknown,
    })
}
