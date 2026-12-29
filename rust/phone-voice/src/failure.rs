//! Why a recording couldn't be turned into text, and what the person can do about it.

use chat_outbox::ComputerId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire::Refusal;

/// Why a recording couldn't be turned into text. The recording is still there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    /// What the page says.
    pub why: Why,
    /// The computer's code for it, for the details. Never its sentence.
    pub code: Option<String>,
    /// The original typed causes, without the words drawn for the person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub causes: Option<Box<Value>>,
    /// The computer that sent the causes, which may have done the job for another computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_on: Option<ComputerId>,
}

/// See [`Failure`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The engine has heard no words.
    NothingSaid,
    /// A spending limit is reached.
    SpendingLimit {
        /// The approval that would lift it, if there is one.
        card: Option<String>,
    },
    /// Spending limits couldn't be checked; no limit was known to have been reached.
    SpendingNotChecked {
        /// Spending Tracker is still adding up earlier spending, rather than not answering.
        unsettled: bool,
    },
    /// CortexKit, which makes the list of models that the computers use, doesn't trust it any more.
    ModelListWithdrawn,
    /// It can't be checked just now whether the list of models is still good.
    ModelListUnchecked,
    /// There is no list of models just now.
    ModelListMissing,
    /// A setting keeps speech on the person's own devices, and none of their computers has offered an engine of its own.
    StaysOnDevices,
    /// The computer has said that it doesn't give the word list, so nobody knows where the speech may go.
    WordListRefused,
    /// No engine can be used.
    NoEngine,
    /// There are engines, and none of them takes this recording.
    NoEngineForThis,
    /// The speech model doesn't know the language that was spoken.
    LanguageNotSupported {
        /// A language tag, if the computer has given one the app can use.
        language: Option<String>,
    },
    /// The computer isn't there, or it doesn't answer.
    NotAnswering,
    /// The computer isn't paired any more, and nobody can ask it what became of the recording.
    NotPaired,
    /// The computer doesn't offer this to this phone.
    NotOffered,
    /// It's still being turned into text, and it takes long.
    TakesLong,
    /// The recording is larger than what the engine takes.
    TooLarge,
    /// The recording has arrived with other bytes, again and again.
    Damaged,
    /// The file is gone. Nothing can be done about it.
    FileGone,
    /// Somebody has ended the job.
    Ended,
    /// The computer has answered something that this version can't read.
    Unreadable,
    /// Something else. The code says what.
    Refused,
}

/// What stands beside "Discard".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offers {
    /// "Try again".
    pub try_again: bool,
    /// The way to this approval.
    pub card: Option<String>,
}

impl Failure {
    /// What the person can do, beside throwing the recording away.
    pub fn offers(&self) -> Offers {
        Offers {
            try_again: self.why != Why::FileGone,
            card: match &self.why {
                Why::SpendingLimit { card } => card.clone(),
                _ => None,
            },
        }
    }

    /// Replaces only the general explanations, without changing the things the recording offers.
    pub fn trouble(&self, view: &phone_causes::View<'_>) -> Option<phone_causes::Trouble> {
        if !matches!(
            self.why,
            Why::Refused | Why::NoEngine | Why::NoEngineForThis | Why::SpendingLimit { .. }
        ) {
            return None;
        }
        let view = phone_causes::View {
            module: phone_wire::services::COLLICULUS,
            ..*view
        };
        phone_causes::Reasons::in_list(self.causes.as_deref()?)?.show_known(&view)
    }

    pub(crate) fn of(refusal: &Refusal, computer: &ComputerId) -> Self {
        let reason = refusal.reason.as_deref();
        let why = match (&refusal.code[..], reason) {
            ("spend_limit_reached", _) => Why::SpendingLimit {
                card: refusal.card.clone(),
            },
            ("spend_check_unavailable" | "spending_unsettled", _) => Why::SpendingNotChecked {
                unsettled: refusal.code == "spending_unsettled",
            },
            ("engine_unavailable", Some("catalog_withdrawn")) => Why::ModelListWithdrawn,
            ("engine_unavailable", Some("catalog_unchecked")) => Why::ModelListUnchecked,
            ("engine_unavailable", Some("catalog_unavailable")) => Why::ModelListMissing,
            ("engine_unavailable", Some("model_not_installed")) | ("model_not_installed", _) => {
                Why::NoEngine
            }
            ("engine_empty_result", _) => Why::NothingSaid,
            ("language_not_supported", _) => Why::LanguageNotSupported {
                language: refusal.language.clone(),
            },
            ("job_cancelled" | "job_canceled", _) => Why::Ended,
            ("privacy_local_only", _) => Why::StaysOnDevices,
            ("no_route", Some("missing_capability")) => Why::NoEngineForThis,
            ("no_route", _) => Why::NoEngine,
            ("input_too_large", _) => Why::TooLarge,
            (code, _) if is_not_offered(code) => Why::NotOffered,
            _ => Why::Refused,
        };
        // When one service refuses because another one has refused it, the other one's code is nearer to the reason.
        let code = refusal.routing_code.as_ref().unwrap_or(&refusal.code);
        Self {
            why,
            code: Some(code.clone()),
            causes: refusal.causes.clone(),
            answered_on: refusal.causes.as_ref().map(|_| computer.clone()),
        }
    }

    /// Another engine could still do it.
    pub(crate) fn is_engine_fault(&self) -> bool {
        let code = self.code.as_deref().unwrap_or_default();
        match self.why {
            Why::LanguageNotSupported { .. } | Why::NoEngine | Why::NoEngineForThis => true,
            Why::Refused => {
                !is_about_the_file(code)
                    && !matches!(
                        code,
                        // A choice that has run out, an account that may not, and requests that every engine would refuse.
                        "unknown_decision"
                            | "account_not_authorized"
                            | "invalid_params"
                            | "client_job_id_reuse"
                    )
            }
            _ => false,
        }
    }

    pub(crate) fn is_no_choice(&self) -> bool {
        matches!(
            self.why,
            Why::NoEngine | Why::NoEngineForThis | Why::StaysOnDevices
        )
    }
}

impl From<Why> for Failure {
    fn from(why: Why) -> Self {
        Self {
            why,
            code: None,
            causes: None,
            answered_on: None,
        }
    }
}

/// The computer or its settings don't let this phone call this.
pub(crate) fn is_not_offered(code: &str) -> bool {
    matches!(
        code,
        "unknown_module"
            | "target_unavailable"
            | "unauthorized"
            | "forbidden"
            | "consumer_not_owned"
            | "unknown_consumer"
    )
}

/// The computer hasn't got the file, or not all of it. It gives up old ones when it's short of space.
pub(crate) fn is_about_the_file(code: &str) -> bool {
    matches!(
        code,
        "unknown_object"
            | "object_mismatch"
            | "upload_not_committed"
            | "upload_gone"
            | "unknown_upload"
    )
}
