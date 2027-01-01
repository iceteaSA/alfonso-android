//! Why a chat brings nothing new. The screen has a sentence for each case.

use std::sync::Arc;

use alfonso_chat::list::follow::Failure;
use alfonso_chat::list::shared::Entry;
use alfonso_chat::list::words::{
    Names, held_for_restore, is_forbidden, is_gone, over_rows, trouble, words,
};
use alfonso_chat::module_names::{made_of_id, plain};
use alfonso_chat::refusal::{Refusal, moved_away, not_offered};
use alfonso_chat::transcript::{NOT_BACKED_UP, Restoring, Unlocking, archived_chat_id};
use subc_protocol::ErrorBody;

use phone_causes::{Reasons, Trouble, View};

/// A refusal's reasons before the app puts them into its own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Explanation {
    reasons: Reasons,
    message: Option<String>,
    old_code: bool,
}

impl Explanation {
    pub fn from_failure(failure: &Failure) -> Option<Self> {
        let Failure::Refused {
            code,
            detail,
            message,
        } = failure
        else {
            return None;
        };
        // The chat has a sentence of its own for it.
        if held_for_restore(failure) {
            return None;
        }
        let reasons = detail.as_ref().and_then(Reasons::in_value);
        let old_code = reasons.is_none();
        Some(Self {
            reasons: reasons.or_else(|| Reasons::for_code("occipital", code))?,
            message: Some(message.clone()),
            old_code,
        })
    }

    pub fn show(&self, view: &View<'_>) -> Option<Trouble> {
        self.reasons
            .show(view, self.message.as_deref())
            .filter(|shown| !self.old_code || shown.code.is_none())
    }
}

/// Why a chat can't be read.
///
/// The cases are those in which the shared rules have a sentence of their own (`alfonso_chat::list::words`), so all apps tell the
/// same things apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The computer that has the transcript isn't paired with the phone any more. Only the [transcript of a work](crate::Whose::Work) says
    /// so: a Fonso's chat goes on elsewhere, and its page shows what was kept of it.
    NotPaired,
    /// Its owner lets no app read it.
    Private,
    /// The Fonso is in the archive.
    Archived,
    /// The Fonso lives on another computer now, and the phone's lists don't know it yet.
    LivesElsewhere,
    /// The computer's CortexKit doesn't know how to serve a chat this way. It has to be updated.
    TooOld,
    /// The chat is still locked after a restart. That ends by itself.
    Unlocking,
    /// The chat isn't back from the backup yet on this computer. This is a finished sentence for the person that says what it waits
    /// for, from the rules that all apps share (`alfonso_chat::transcript::Restoring`). The chat comes back by itself, or once the
    /// person did what the sentence names.
    Restoring(Arc<str>),
    /// The chat's messages are missing on this computer, and the backup doesn't hold them. It's asked for again only when it's opened.
    /// What this phone has kept of it stays.
    NotBackedUp,
    /// The chat isn't kept any more.
    NoLongerKept,
    /// The computer doesn't let this app read it.
    NotAllowed,
    /// The program that runs the chat is off, or it isn't ready yet. Chat Views itself is fine, and the chat goes on by itself when the
    /// program is back. It has the program's name for a person, such as "Model Runner".
    ProgramIsOff(Arc<str>),
    /// Chat Views is busy.
    Busy,
    /// Chat Views is starting, or doesn't run.
    NotRunning,
    /// Chat Views can't be reached, or it says nothing.
    Unreachable,
    /// The computer is there and doesn't know this phone any more. Nothing comes until the person has paired the two again.
    RefusesPhone,
    /// Anything else. The code is in the record.
    Failed,
}

impl Why {
    /// `computer` is what the phone calls the computer that has refused. Without a name, the sentence for one that is being brought back
    /// speaks only of the chat.
    pub(crate) fn of(
        failure: &Failure,
        computer: Option<&str>,
        language: sentences::Language,
    ) -> Self {
        let Failure::Refused {
            code,
            message,
            detail,
        } = failure
        else {
            return Self::Unreachable;
        };
        if held_for_restore(failure) {
            let says = match computer {
                // This sentence doesn't name the Fonso.
                Some(computer) => words(
                    failure,
                    Names {
                        fonso: "",
                        computer,
                    },
                    language,
                ),
                None => over_rows(None, Some(failure), language),
            };
            return Self::Restoring(says.into());
        }
        let refusal = ErrorBody {
            code: code.clone(),
            message: message.clone(),
            detail: detail.clone(),
        };
        // An archived chat is refused with the code of one that has moved away.
        if archived_chat_id(&refusal).is_some() {
            return Self::Archived;
        }
        if is_forbidden(failure) {
            return Self::Private;
        }
        if code == NOT_BACKED_UP {
            return Self::NotBackedUp;
        }
        if Unlocking::from_refusal(&refusal).is_some() {
            return Self::Unlocking;
        }
        if let Some(restoring) = Restoring::from_refusal(&refusal) {
            return Self::Restoring(restoring.words(language).into());
        }
        if let Some(program) = program_that_is_off(&refusal, language) {
            return Self::ProgramIsOff(program);
        }
        if moved_away(&Refusal::Module(refusal)) {
            return Self::LivesElsewhere;
        }
        if not_offered(code) {
            return Self::TooOld;
        }
        if is_gone(failure) {
            return Self::NoLongerKept;
        }
        match code.as_str() {
            "module_reloading" | "module_warming" => Self::NotRunning,
            "forbidden" | "not_admitted" | "permission_denied" | "unauthorized" => Self::NotAllowed,
            code if code.ends_with("_required") || code.ends_with("_not_admitted") => {
                Self::NotAllowed
            }
            code if code.starts_with("unknown_")
                || code.ends_with("_unknown")
                || code.ends_with("_not_found") =>
            {
                Self::NoLongerKept
            }
            "busy"
            | "transient"
            | "provider_unavailable"
            | "unavailable"
            | "rate_limited"
            | "store_busy" => Self::Busy,
            _ => Self::Failed,
        }
    }

    /// Why nothing comes from the program that runs an open chat, by the chat's own entry. `None` when the entry says no reason, or one
    /// that this version doesn't know: that nothing comes is then all that is known, and it can be over in a moment.
    pub(crate) fn said_by(chat: &Entry, language: sentences::Language) -> Option<Self> {
        let refusal = trouble(chat)?;
        if Unlocking::from_refusal(&refusal).is_some() {
            return Some(Self::Unlocking);
        }
        if let Some(restoring) = Restoring::from_refusal(&refusal) {
            return Some(Self::Restoring(restoring.words(language).into()));
        }
        program_that_is_off(&refusal, language).map(Self::ProgramIsOff)
    }
}

/// The program that runs the chat, by its name for a person, where Chat Views says that it is off.
fn program_that_is_off(refusal: &ErrorBody, language: sentences::Language) -> Option<Arc<str>> {
    let detail = refusal.detail.as_ref()?;
    if detail.get("cause")?.as_str()? != "runner_away" {
        return None;
    }
    let runner = detail.get("runner")?.as_str()?;
    Some(plain(runner, language).map_or_else(|| made_of_id(runner).into(), Into::into))
}

#[cfg(test)]
mod tests {
    use sentences::Language::English;
    use serde_json::json;

    use super::*;
    use crate::refused;

    #[test]
    fn a_recorded_chat_refusal_keeps_its_notice_with_or_without_causes() {
        let view = View {
            module: "occipital",
            computer: "studio",
            computer_id: Some("computer-1"),
            clock_ahead: None,
            app_version: "1.0",
            language: Default::default(),
            names: &(),
            fonso: None,
            may_unlock: false,
            may_install: false,
            changes: false,
            same_again: false,
        };
        for bytes in [
            include_bytes!("../fixtures/phone-reader-chat-not-readable-v3/02-details.json")
                .as_slice(),
            include_bytes!("../fixtures/phone-reader-chat-not-readable-v3/03-exact-read.json"),
            include_bytes!("../fixtures/phone-reader-chat-not-readable-v3/04-chat-watch.json"),
            include_bytes!("../fixtures/phone-reader-chat-not-readable-v3/05-chat-read.json"),
        ] {
            let body: ErrorBody = serde_json::from_slice(bytes).expect("a recorded refusal");
            let failure = refused(body.code, body.message, body.detail);
            assert_eq!(Why::of(&failure, None, English), Why::Private);
            let trouble = Explanation::from_failure(&failure)
                .unwrap()
                .show(&view)
                .unwrap();
            assert_eq!(
                trouble.says.pieces,
                [phone_causes::Piece::Words(
                    "This chat doesn’t allow the app to read its messages.".into()
                )]
            );
            assert!(!trouble.can_try_again);
        }
        for code in [
            "session_unknown",
            "chat_unavailable",
            "module_stopping",
            "watch_capacity",
        ] {
            assert!(
                Explanation::from_failure(&refused(code, "no", None))
                    .unwrap()
                    .show(&view)
                    .is_some(),
                "{code}"
            );
        }
        assert!(Explanation::from_failure(&refused("future_code", "no", None)).is_none());
    }

    /// Two failures are the same case here if and only if the shared rules have the same sentence for them.
    #[test]
    fn the_cases_are_those_of_the_shared_sentences() {
        let codes = [
            "chat_not_readable",
            "session_held_elsewhere",
            "session_moved",
            "unknown_method",
            "unknown_operation",
            "unknown_op",
            "method_not_found",
            "not_implemented",
            "not_found",
            "unknown_session",
            "session_unknown",
            "session_released",
            "unknown_thing",
            "thing_not_found",
            "forbidden",
            "not_admitted",
            "app_not_admitted",
            "permission_denied",
            "unauthorized",
            "operator_carrier_required",
            "module_reloading",
            "module_warming",
            "busy",
            "transient",
            "provider_unavailable",
            "unavailable",
            "rate_limited",
            "store_busy",
            "store_error",
            "observation_unstable",
            "session_not_backed_up",
        ];
        let mut failures: Vec<Failure> = codes.map(|code| refused(code, "no", None)).into();
        let archive = || Some(json!({"archive": "arc_1"}));
        failures.push(refused("session_held_elsewhere", "no", archive()));
        failures.push(refused("session_moved", "no", archive()));
        let locked = Some(json!({"cause": "key_unavailable"}));
        failures.push(refused("provider_unavailable", "no", locked));
        for detail in [
            json!({"cause": "runner_away", "runner": "broca"}),
            json!({"cause": "runner_away", "runner": "thalamus-harness"}),
            json!({"cause": "runner_away", "runner": "my-own_runner"}),
            // Without the program's name nobody could say what is off.
            json!({"cause": "runner_away"}),
            json!({"cause": "something_new", "runner": "broca"}),
            json!({"runner": "broca"}),
        ] {
            failures.push(refused("provider_unavailable", "no", Some(detail)));
        }
        // These details are written by hand, as the README of `chat-list-restoring-v1` in Chat Views' repository describes them. When
        // the answers that are recorded there are copied to our fixtures, they replace them.
        for detail in [
            json!({"cause": "session_restoring"}),
            json!({"cause": "session_restoring", "reason": "a_later_one"}),
            json!({"cause": "session_restoring", "reason": "needs_folder", "path": "/home/mara/meadow"}),
            json!({"cause": "session_restoring", "reason": "still_used"}),
            json!({"cause": "session_restoring", "reason": "failing"}),
        ] {
            failures.push(refused("provider_unavailable", "no", Some(detail)));
        }
        // A computer that is being brought back from a backup says so itself, or another device passes it on. Everything else with these
        // codes says only that a service isn't there.
        for (code, detail) in [
            ("target_unavailable", json!({"reason": "restoring"})),
            (
                "fed_target_unavailable",
                json!({"host_reason": "restoring", "host_refusal": "target_unavailable"}),
            ),
            ("target_unavailable", json!({"host_reason": "restoring"})),
            ("fed_target_unavailable", json!({"reason": "restoring"})),
            (
                "fed_target_unavailable",
                json!({"host_reason": "a_later_one"}),
            ),
            (
                "fed_target_unavailable",
                json!({"host_refusal": "target_unavailable"}),
            ),
            ("fed_busy", json!({"host_reason": "restoring"})),
        ] {
            failures.push(refused(code, "no", Some(detail)));
        }
        failures.push(refused("target_unavailable", "no", None));
        failures.push(refused("fed_target_unavailable", "no", None));
        failures.push(Failure::RouteDead);
        failures.push(Failure::Other("no answer in time".into()));
        let names = Names {
            fonso: "Ada",
            computer: "studio",
        };
        let of = |failure: &Failure| Why::of(failure, Some(names.computer), English);
        for one in &failures {
            for other in &failures {
                assert_eq!(
                    of(one) == of(other),
                    words(one, names, English) == words(other, names, English),
                    "{one:?} and {other:?}"
                );
            }
        }
        let named = |why: &Why| match why {
            Why::ProgramIsOff(program) => Some(program.to_string()),
            _ => None,
        };
        let off = failures
            .iter()
            .filter_map(|its| Some((named(&of(its))?, its)));
        let off: Vec<_> = off.collect();
        assert_eq!(off.len(), 3);
        for (program, failure) in off {
            // The program is called as the shared sentence calls it.
            let sentence = words(failure, names, English);
            assert!(
                sentence.starts_with(&format!("{program} isn\u{2019}t running right now.")),
                "{sentence}"
            );
        }
        let old = refused("unknown_method", "no", None);
        assert_eq!(of(&old), Why::TooOld);
        let sentence = "Update CortexKit on studio to read this chat.";
        assert_eq!(words(&old, names, English), sentence);
    }

    #[test]
    fn only_the_two_explicit_refusals_say_that_the_computer_is_being_brought_back() {
        let named = "Bringing studio back. You can go on writing when it\u{2019}s done.";
        let unnamed = "This chat is being brought back from the backup.";
        for (code, detail) in [
            ("target_unavailable", json!({"reason": "restoring"})),
            (
                "fed_target_unavailable",
                json!({"host_reason": "restoring"}),
            ),
        ] {
            let failure = refused(code, "Written for the log.", Some(detail));
            let why = Why::of(&failure, Some("studio"), English);
            assert_eq!(why, Why::Restoring(named.into()), "{code}");
            let why = Why::of(&failure, None, English);
            assert_eq!(why, Why::Restoring(unnamed.into()), "{code}");
            assert_eq!(Explanation::from_failure(&failure), None, "{code}");
        }
        for (code, detail) in [
            ("target_unavailable", None),
            ("fed_target_unavailable", None),
            ("target_unavailable", Some(json!({"reason": "stopped"}))),
            (
                "fed_target_unavailable",
                Some(json!({"host_refusal": "target_unavailable"})),
            ),
            ("fed_target_unavailable", Some(json!("restoring"))),
            ("fed_busy", Some(json!({"host_reason": "restoring"}))),
        ] {
            let failure = refused(code, "The computer is being restored.", detail);
            let why = Why::of(&failure, Some("studio"), English);
            assert!(!matches!(why, Why::Restoring(_)), "{failure:?}");
        }
    }
}
