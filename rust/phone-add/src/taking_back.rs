//! Taking an approval back at the service: the question, the person's check and the answer. An addition of this phone and one that
//! another device has allowed go the same way.

use add_computer_page as page;

use crate::machine::replies;
use crate::{
    AddState, AddView, Bytes, CallError, Challenge, Checked, Identity, Now, Refusal, SignFor, Work,
    signing,
};

/// What the person has to sign, if the service's question is about exactly this addition. `m0` is the first message of the
/// exchange with the new computer, which only the phone that has allowed it can know.
pub(crate) fn asks(
    result: Result<Challenge, CallError>,
    (view, m0): (&AddView, Option<&Bytes>),
    identity: &Identity,
    now: Now,
) -> Result<(Work, Challenge), page::TakenBack> {
    let challenge = match result {
        Ok(challenge)
            if signing::checked_cancel(&challenge, view, m0, identity)
                && challenge.expires_at_ms > now.wall =>
        {
            challenge
        }
        Ok(_)
        | Err(CallError::NotSent(_) | CallError::Unknown(_) | CallError::TranscriptMismatch) => {
            return Err(page::TakenBack::NotSent);
        }
        Err(error) => return Err(replies::cancel_error(error, now)),
    };
    let work = Work::Sign {
        key_id: identity.key_id.clone(),
        text: challenge.text.clone(),
        prompt: SignFor::Cancel,
    };
    Ok((work, challenge))
}

/// The finished request, to be stored before it's sent.
pub(crate) fn signed(
    challenge: &Challenge,
    answer: Checked,
    identity: Option<&Identity>,
    now: Now,
) -> Result<Bytes, page::TakenBack> {
    let der = match answer {
        Checked::Passed(Some(der)) => der,
        Checked::Passed(None) | Checked::Interrupted => return Err(page::TakenBack::NotSent),
        Checked::Cancelled => return Err(page::TakenBack::Stopped),
        Checked::NoScreenLock => return Err(page::TakenBack::NoScreenLock),
    };
    identity
        .filter(|_| challenge.expires_at_ms > now.wall)
        .and_then(|identity| signing::verify(&identity.public_key, &challenge.text, &der))
        .and_then(|signature| signing::signature_body(challenge, &signature, None))
        .ok_or(page::TakenBack::NotSent)
}

/// The service's answer to that request. `is_it` says whether the addition in the answer is the one that was asked about.
pub(crate) fn answered(
    result: Result<AddView, CallError>,
    is_it: impl FnOnce(&AddView) -> bool,
    now: Now,
) -> page::TakenBack {
    match result {
        Ok(view) if is_it(&view) => match view.state {
            AddState::Cancelled => page::TakenBack::Done,
            AddState::Joined => page::TakenBack::Joined,
            AddState::Expired => page::TakenBack::Refused(page::Refusal::NoRequest),
            AddState::Waiting | AddState::Ready => page::TakenBack::NoAnswer,
        },
        Ok(_) => page::TakenBack::NoAnswer,
        Err(CallError::NotSent(_)) => page::TakenBack::NotSent,
        Err(error) if needs_another_question(&error) => {
            page::TakenBack::Refused(page::Refusal::ChallengeOver)
        }
        Err(error) => replies::cancel_error(error, now),
    }
}

/// The service takes no signature for this question any more, so the same bytes never help again.
pub(crate) fn needs_another_question(error: &CallError) -> bool {
    matches!(
        error,
        CallError::Refused(Refusal::ChallengeExpired | Refusal::ChallengeSpent, _)
    )
}
