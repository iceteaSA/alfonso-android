//! The words with which a computer ends a watch or refuses something, and what each of them means here.
//!
//! They are two sets. One has the reasons for which an open watch ends. The other one has the codes with which a watch or a
//! call is refused, and those begin with `fed_` when the computer itself says them. A service of the computer can answer
//! with a code of its own in both cases.

/// How a watch ended, or why it wasn't opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchEnd {
    /// The session is gone, and every other watch and reading in it, too.
    SessionGone,
    /// The service behind it has started anew, after an update or a crash. It can be opened again at once.
    Restarted,
    /// The computer tidies up. It can be opened again at once.
    Moved,
    /// Not now. That is also the meaning of a word that this version doesn't know, and of an end without any word.
    NotNow,
    /// What it would bring is too large. Opening it again doesn't help.
    TooLarge,
    /// The computer doesn't offer it, or not to this phone.
    NotAllowed,
    /// It couldn't be asked for, for example because the connection took nothing in. The computer has said nothing.
    NotSent,
}

impl WatchEnd {
    /// The meaning of the reason for which an open watch has ended. For `module_error`, which only says that the service
    /// has answered with an error, it's the code of that error in the body of the end.
    pub fn from_word(word: &str) -> Self {
        match word {
            "module_restarted" => Self::Restarted,
            "rotating" | "draining" => Self::Moved,
            "reply_too_large" => Self::TooLarge,
            "not_exposed" | "revoked" => Self::NotAllowed,
            _ => Self::NotNow,
        }
    }

    /// The meaning of the code with which a watch was refused before it was open. It's one of the codes with which a call
    /// is refused, but a refused watch never comes with details.
    pub fn from_refusal(code: &str) -> Self {
        match Refusal::from_word(code, RefusalDetail::default()) {
            Refusal::TooLarge => Self::TooLarge,
            Refusal::NotAllowed => Self::NotAllowed,
            Refusal::Updating | Refusal::Restoring | Refusal::NotUnderstood | Refusal::NotNow => {
                Self::NotNow
            }
        }
    }

    /// Whether the computer itself has said this, so that it's clearly there.
    pub(crate) fn is_a_sign_of_life(self) -> bool {
        !matches!(self, Self::SessionGone | Self::NotSent)
    }
}

/// Why the computer refused a reading. A reading that got no answer at all has failed and wasn't refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The service is being updated and isn't there for the moment. The person reads that. It's tried again just as after
    /// [`NotNow`](Self::NotNow).
    Updating,
    /// The computer is being brought back from a backup, and its services take nothing until that's done. It takes hours, so it's tried
    /// again with the longest pause. Only when the computer says so itself: no other refusal means it.
    Restoring,
    /// The answer would be larger than the phone takes.
    TooLarge,
    /// The computer doesn't offer it, or not to this phone, or not in the way in which it was asked for.
    NotAllowed,
    /// The computer can't make sense of the question: it's older than something in it, or it doesn't know any more what the
    /// question goes on from. The caller may have another question instead. Without one it's like [`NotNow`](Self::NotNow).
    NotUnderstood,
    /// Anything else. It's tried again.
    NotNow,
}

/// What the details of a refused call say about a service that the computer couldn't reach. Each field has the name that it
/// has there, and most refusals have neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefusalDetail<'a> {
    /// What stood in the way, for example `module_warming`: the service is about to start.
    pub host_refusal: Option<&'a str>,
    /// More about it: why a service that is about to start isn't ready, or `restoring` for a computer that is being brought back from a
    /// backup.
    pub host_reason: Option<&'a str>,
}

impl RefusalDetail<'_> {
    /// Whether the computer is being brought back from a backup. It has one word for that. The other facts about a service that isn't
    /// there, such as whether it's expected back, are the same for every other reason.
    fn is_restoring(self) -> bool {
        self.host_reason == Some("restoring")
    }

    /// Whether the service will be there in a moment.
    fn is_updating(self) -> bool {
        match self.host_refusal {
            Some("module_reloading") => true,
            // One that lacks something that no other service provides doesn't start by itself.
            Some("module_warming") => self.host_reason != Some("required_capability_unprovided"),
            _ => false,
        }
    }
}

impl Refusal {
    /// The meaning of the code with which a call was refused, and of the details that came with it.
    pub fn from_word(code: &str, detail: RefusalDetail<'_>) -> Self {
        match code {
            "fed_target_unavailable" if detail.is_restoring() => Self::Restoring,
            "fed_target_unavailable" if detail.is_updating() => Self::Updating,
            "fed_body_too_large" | "reply_too_large" => Self::TooLarge,
            "fed_not_exposed"
            | "fed_unknown_module"
            | "fed_subscription_unsupported"
            // The request itself is wrong for this computer, and stays so until it offers other operations.
            | "fed_bad_call"
            | "fed_mutability_stale" => Self::NotAllowed,
            "invalid_request" => Self::NotUnderstood,
            _ => Self::NotNow,
        }
    }
}
