//! The refusals on the page for which the screen can say only that something wasn't saved.

use phone_causes::Reasons;
use phone_wire::services::{CEREBELLUM, PLEXUS, PREFRONTAL};

use super::rows::{AbilityNote, Bar, Key, NotSaved, Page, PluginNote, Row, Said};

/// Where on the page a refusal stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusedAt {
    /// At the bottom, as [`Said::Refused`].
    Bar,
    /// On this row: [`Key::Flow`], [`Key::Plugin`] or [`Key::Ability`].
    Row(Key),
}

/// A refusal for which the screen has only a general sentence, and what the service says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownRefusal<'a> {
    /// Where it stands.
    pub at: RefusedAt,
    /// The service that has refused.
    pub service: &'static str,
    /// What it says.
    pub reasons: &'a Reasons,
}

/// All of them that are on the screen.
pub fn unknown_refusals<'a>(
    bar: Option<&'a Bar>,
    page: Option<&'a Page>,
) -> Vec<UnknownRefusal<'a>> {
    let below = bar.iter().flat_map(|bar| &bar.said);
    let below = below.filter_map(|said| match said {
        Said::Refused { code, reasons, .. } if !CONFIGURATION.contains(&&**code) => {
            Some(UnknownRefusal {
                at: RefusedAt::Bar,
                service: PREFRONTAL,
                reasons: reasons.as_ref()?,
            })
        }
        _ => None,
    });
    let on_rows = page.iter().flat_map(|page| &page.lines);
    let on_rows = on_rows.filter_map(|line| {
        let (why, service, known): (&NotSaved, _, _) = match &line.row {
            Row::Flow(row) => (row.not_saved.as_ref()?, PREFRONTAL, CONFIGURATION),
            Row::Plugin(row) => match &row.note {
                Some(PluginNote::NotSaved(why)) => (why, PLEXUS, PLUGINS),
                _ => return None,
            },
            Row::Ability(row) => match &row.note {
                Some(AbilityNote::NotSaved(why)) => (why, CEREBELLUM, ABILITIES),
                _ => return None,
            },
            _ => return None,
        };
        let is_unknown = !known.contains(&&**why.code.as_ref()?);
        Some(UnknownRefusal {
            at: RefusedAt::Row(line.key.clone()),
            service,
            reasons: why.reasons.as_ref().filter(|_| is_unknown)?,
        })
    });
    below.chain(on_rows).collect()
}

/// The codes for which the screen has a sentence of its own: of a refused change of tools, flows and skills. The sentences are in
/// `MakeupWords.kt`, so a code that gets one there belongs here, too.
const CONFIGURATION: &[&str] = &[
    "configuration_changed",
    "skill_inventory_stale",
    "skill_source_unavailable",
    "agent_moving",
    "agent_held_elsewhere",
    "delivery_not_allowed",
    "invalid",
    "item_locked",
    "hire_in_progress",
    "served_by_unknown",
    "tool_name_clash",
    "operator_carrier_required",
    "flow_change_pending",
    "flow_change_must_be_alone",
    "flow_not_installed",
    "flow_unavailable",
    "flow_change_refused",
    "store_busy",
];

/// Of a plugin.
const PLUGINS: &[&str] = &[
    "operator_confirmation_declined",
    "operator_confirmation_unavailable",
    "plugin_not_installed",
    "plugin_install_changed",
    "unknown_agent",
    "fleet_unavailable",
    "store_failure",
    "store_busy",
    "operator_authority_required",
    "plugin_access_service_required",
    "not_exposed",
];

/// Of an ability.
const ABILITIES: &[&str] = &[
    "operator_confirmation_declined",
    "operator_confirmation_unavailable",
    "ability_changed",
    "ability_store_unavailable",
    "ability_setup_declined",
    "ability_nothing_to_pick",
    "ability_changes_required",
    "ability_not_installed",
    "ability_unknown",
    "ability_grants_unavailable",
    "store_busy",
    "operator_authority_required",
    "not_exposed",
    "invalid_request",
    "cancelled",
    "unknown_method",
];
