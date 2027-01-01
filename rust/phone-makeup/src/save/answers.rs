//! What the three services answer to a change. Each writes a refusal in a form of its own, and this module reads all of those
//! forms.

use std::sync::Arc;

use serde_json::{Value, value::RawValue};

use super::{End, Grant};
use crate::json::{Member, Members};

/// What an answer to a change says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Said {
    /// It's done. `revision` is that of the configuration, for a change to it.
    Done { revision: Option<i64> },
    /// What actually holds for making changes, in request order.
    Granted(Vec<Option<bool>>),
    Refused {
        code: Arc<str>,
        /// What belongs to it, or `null`.
        detail: Value,
    },
    /// It can't be read, or it says something else than expected. The service has taken the change, and nobody knows what came of
    /// it.
    Unclear,
}

const GRANTED: &str = "granted";
const NONE: &str = "none";

/// A refusal of these codes also holds for an earlier send of the same request whose answer was lost. Under its key, a computer
/// repeats its first answer before it looks at anything else. So whoever gets one of these now wasn't served the first time either.
const SETTLES: &[&str] = &[
    "configuration_changed",
    "skill_inventory_stale",
    "skill_source_unavailable",
    "delivery_not_allowed",
    "item_locked",
    "served_by_unknown",
    "tool_name_clash",
    "invalid",
    "invalid_params",
    "invalid_request",
    "flow_change_must_be_alone",
    "flow_change_pending",
    "flow_change_refused",
    "flow_change_unconfirmed",
    "flow_not_installed",
    "flow_unavailable",
];

/// Whether this refusal of `agent.configure` says something about the request itself, and not only about this one send.
pub(super) fn settles(code: &str) -> bool {
    SETTLES.contains(&code)
}

/// The refusal in an end, wherever the service has put it: in place of an answer, as `{"outcome": …}` or as `{"error": {"code": …}}`
/// in one.
pub(super) fn refusal(end: &End<'_>) -> Option<(Arc<str>, Value)> {
    let read = |raw: &RawValue| serde_json::from_str(raw.get()).unwrap_or_default();
    match end {
        End::Refused { code, detail } => {
            let detail = detail.and_then(|detail| serde_json::from_slice(detail).ok());
            Some(((*code).into(), detail.unwrap_or_default()))
        }
        End::Answered(body) => {
            let answer = Members::of_answer(body)?;
            let (code, from) = match (answer.text("outcome"), answer.object("error")) {
                (Some(code), _) => (code, answer),
                (None, Some(error)) => (error.text("code")?, error),
                (None, None) => return None,
            };
            let detail = from.read::<&RawValue>("detail").map(read);
            // Without a detail, the causes stand beside the code.
            let detail = detail.or_else(|| {
                let causes = from.read::<&RawValue>("causes").map(read)?;
                Some(serde_json::json!({ "causes": causes }))
            });
            Some((code, detail.unwrap_or_default()))
        }
        End::NotSent | End::NotKnown => None,
    }
}

/// Reads an end that is an answer. A refusal comes first, and `done` gets everything else.
fn unless_refused(end: &End<'_>, done: impl FnOnce(&Members<'_>) -> Option<Said>) -> Said {
    if let Some((code, detail)) = refusal(end) {
        return Said::Refused { code, detail };
    }
    let answer = match end {
        End::Answered(body) => Members::of_answer(body),
        _ => None,
    };
    answer
        .and_then(|answer| done(&answer))
        .unwrap_or(Said::Unclear)
}

/// The answer to `agent.configure`: the new revision.
pub(super) fn configured(end: &End<'_>) -> Said {
    unless_refused(end, |answer| {
        let revision = answer.read("revision")?;
        Some(Said::Done {
            revision: Some(revision),
        })
    })
}

/// Whether something is on or off now, as the plugins and the abilities say it.
fn is_now(end: &End<'_>, wanted: &str) -> Said {
    unless_refused(end, |answer| {
        // Another state than the wanted one is no "yes", and no refusal either. The page reads how it really stands.
        let is_so = answer.text("state").as_deref() == Some(wanted);
        is_so.then_some(Said::Done { revision: None })
    })
}

/// The answer to `fleet.record_publish` for these records. It names each that it has taken.
pub(super) fn published(end: &End<'_>, ids: &[String]) -> Said {
    // The computer has passed it on, and nobody has answered in time.
    if refusal(end).is_some_and(|(code, _)| &*code == "module_timeout") {
        return Said::Unclear;
    }
    unless_refused(end, |answer| {
        let records = answer.list("records")?;
        let named = records.iter().map(|raw| Members::of(raw)?.text("id"));
        let named: Option<Vec<Arc<str>>> = named.collect();
        let are_ours = named?.iter().map(|id| &**id).eq(ids.iter().map(|id| &**id));
        are_ours.then_some(Said::Done { revision: None })
    })
}

/// The answer to `plugin_access.grant`.
pub(super) fn plugin_on(end: &End<'_>) -> Said {
    is_now(end, GRANTED)
}

/// The answer to `ability_access.grant` for these abilities, in the order of the request.
pub(super) fn abilities_on(end: &End<'_>, asked: &[(Arc<str>, Grant)]) -> Said {
    unless_refused(end, |answer| {
        let saved = |item: &Members<'_>, wanted: &Grant| {
            if item.text("state").as_deref() != Some(GRANTED)
                || !matches!(item.get::<&RawValue>("refusal"), Member::Absent)
            {
                return None;
            }
            let changes = item.get("changes").unless_broken()?;
            // An older reply need not report changes. A reply to a request that names them must say what held.
            (changes.is_some() || wanted.changes.is_none() && !item.has("changes"))
                .then_some(changes)
        };
        if let [(_, wanted)] = asked {
            return Some(Said::Granted(vec![saved(answer, wanted)?]));
        }
        let items = answer.list("items")?;
        if items.len() != asked.len() {
            return None;
        }
        let granted = items.iter().zip(asked).map(|(raw, (id, wanted))| {
            let item = Members::of(raw)?;
            if item.text("ability").as_ref() != Some(id) {
                return None;
            }
            saved(&item, wanted)
        });
        Some(Said::Granted(granted.collect::<Option<_>>()?))
    })
}

/// The answer to `ability_access.revoke`.
pub(super) fn ability_off(end: &End<'_>) -> Said {
    match is_now(end, NONE) {
        // It's off, and something that had begun before may still end. The list says so on its row.
        Said::Refused { code, .. } if &*code == "save_unconfirmed" => Said::Done { revision: None },
        said => said,
    }
}
