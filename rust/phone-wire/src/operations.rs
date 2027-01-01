//! What each call of this app is to the service that it's for: a question, a change or a watch.
//!
//! A computer lists its operations with their kind, and a call of another kind never arrives, however right its words are: the
//! client library sends a change only through its record of changes, and a question never. **The name doesn't say it.**
//! `notice.read` changes something, and so does `page.bundle`, which only asks for a page: the computer stores a copy for it.
//!
//! A toy computer in a test offers whatever the test says, so it can't find such a mistake. That's why the kinds stand here, as
//! the real services list them. Every order of the work loop is held against this list in the tests, and the driver notes
//! what a real computer offers differently. Before a release, the list is compared with the programs of the services.

use std::collections::HashMap;

use crate::services::{
    AFT, ASTROCYTE, BASAL, CALLOSUM, CEREBELLUM, CINGULATE, CLAUSTRUM, COLLICULUS, ENTORHINAL,
    FUSIFORM, INSULA, MAGIC_CONTEXT, MCP_STDIO_ADAPTER, OCCIPITAL, PLEXUS, PREFRONTAL, STRIATUM,
    THALAMUS,
};

/// What an operation is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// It answers once and changes nothing. It can be asked again at any time.
    Question,
    /// It changes something, or the service stores something for it.
    Change,
    /// It goes on telling until it's closed.
    Watch,
}

use Kind::{Change, Question, Watch};

/// A catalog entry for an operation this app knows, with the kind the computer offers, if any.
pub struct ComparedOperation {
    /// The service the app calls.
    pub service: &'static str,
    /// The operation the app calls.
    pub name: &'static str,
    /// What the catalog says the operation is, or `None` when it isn't listed.
    pub offered: Option<Kind>,
    expected: Kind,
}

impl ComparedOperation {
    /// An operation of a different kind cannot be called the way this app uses it.
    pub fn matches(&self) -> bool {
        self.offered == Some(self.expected)
    }
}

/// Compare the advertised catalog to the calls the app actually knows how to make.
pub fn compare_operations<'a>(
    offered: impl IntoIterator<Item = (&'a str, &'a str, Kind)>,
) -> impl Iterator<Item = ComparedOperation> {
    let offered: HashMap<_, _> = offered
        .into_iter()
        .map(|(service, name, kind)| ((service, name), kind))
        .collect();
    OPERATIONS
        .iter()
        .map(move |&(service, name, expected)| ComparedOperation {
            service,
            name,
            offered: offered.get(&(service, name)).copied(),
            expected,
        })
}

/// Every operation that this app calls, by its service.
pub const OPERATIONS: &[(&str, &str, Kind)] = &[
    (AFT, "shells.list", Question),
    (AFT, "shells.output", Watch),
    (AFT, "shells.stop", Change),
    (AFT, "shells.watch", Watch),
    (ASTROCYTE, "spend.limits.events", Question),
    (ASTROCYTE, "spend.limits.media_check", Question),
    (ASTROCYTE, "spend.limits.status", Question),
    (ASTROCYTE, "spend.limits.subscribe", Watch),
    (ASTROCYTE, "usage.cache.steps", Question),
    (ASTROCYTE, "usage.steps.context", Question),
    (ASTROCYTE, "usage.steps.read", Question),
    (ASTROCYTE, "usage.steps.subscribe", Watch),
    (BASAL, "flow.details", Question),
    (BASAL, "flow.disable", Change),
    (BASAL, "flow.enable", Change),
    (BASAL, "flow.overview", Question),
    (BASAL, "flow.overview_watch", Watch),
    (BASAL, "flow.restore_resume", Change),
    (BASAL, "flow.restore_status", Question),
    (BASAL, "flow.templates", Question),
    (BASAL, "flow.uninstall", Change),
    (CALLOSUM, "callosum.approval_key_standing", Question),
    (CALLOSUM, "callosum.computer_notes", Question),
    (CALLOSUM, crate::COMPUTER_PAGE_READ, Question),
    (CALLOSUM, "callosum.computer_page_watch", Watch),
    (CALLOSUM, "callosum.computer_read", Question),
    (CALLOSUM, "callosum.consent_key_register", Change),
    (CALLOSUM, "callosum.consent_key_status", Question),
    (CALLOSUM, "callosum.own_declared_operations_read", Question),
    (CALLOSUM, "callosum.own_declared_operations_watch", Watch),
    (CALLOSUM, "callosum.own_proof_read", Question),
    (CALLOSUM, "callosum.phone_introduce", Change),
    (CALLOSUM, "callosum.phone_rename", Change),
    (CALLOSUM, "callosum.phone_unpair", Change),
    // It ends a request, and yet it's a question. The call that waits for this very answer is a change of the same phone, and
    // changes wait for each other.
    (CALLOSUM, "callosum.presence_answer", Question),
    (CALLOSUM, "callosum.presence_request_status", Question),
    (CALLOSUM, "callosum.presence_watch", Watch),
    (CALLOSUM, "callosum.restore_read", Question),
    (CALLOSUM, "callosum.restore_todo_set", Change),
    (CALLOSUM, "callosum.restore_watch", Watch),
    (CALLOSUM, "callosum.tap_key_register", Change),
    (CALLOSUM, "callosum.tap_key_status", Question),
    (CEREBELLUM, "ability_access.choices", Question),
    (CEREBELLUM, "ability_access.grant", Change),
    (CEREBELLUM, "ability_access.list", Question),
    (CEREBELLUM, "ability_access.revoke", Change),
    (CEREBELLUM, "mail.gap_seen", Change),
    (CEREBELLUM, "mail.source_addresses", Question),
    (CEREBELLUM, "mail.source_state", Question),
    (CEREBELLUM, "mail.source_state_watch", Watch),
    (CINGULATE, "consent.answer", Change),
    (CINGULATE, "consent.get", Question),
    (CINGULATE, "consent.history", Question),
    (CINGULATE, "consent.history_delete", Change),
    (CINGULATE, "consent.list_pending", Question),
    (CINGULATE, "consent.picked_grants", Question),
    (CINGULATE, "consent.preview_open", Question),
    (CINGULATE, "consent.watch_pending", Watch),
    // The same bytes twice do no harm, and that's how it's found out what became of the first ones.
    (CINGULATE, "fleet.record_publish", Change),
    (CINGULATE, "permissions.list_all", Question),
    // It stores nothing. Only what the person signs then changes something.
    (CINGULATE, "permissions.prepare", Question),
    (CINGULATE, "permissions.revoke", Change),
    (CINGULATE, "permissions.went_back_seen", Change),
    (CINGULATE, "presence.report", Change),
    (CLAUSTRUM, "access.approve", Change),
    (CLAUSTRUM, "connect.describe", Question),
    (CLAUSTRUM, "connectors.list", Question),
    (CLAUSTRUM, "key.deposit", Change),
    (CLAUSTRUM, "manage.clear_condition", Change),
    (CLAUSTRUM, "manage.logout", Change),
    (CLAUSTRUM, "manage.reactivate", Change),
    (CLAUSTRUM, "manage.remove", Change),
    (CLAUSTRUM, "manage.revoke_grant", Change),
    (CLAUSTRUM, "manage.secret_edit", Change),
    (CLAUSTRUM, "manage.secret_set_this_computer_only", Change),
    (CLAUSTRUM, "manage.set_charge_basis", Change),
    (CLAUSTRUM, "manage.set_plan", Change),
    (CLAUSTRUM, "manage.set_this_computer_only", Change),
    (CLAUSTRUM, "manage.sync_resolve", Change),
    (CLAUSTRUM, "push.secrets_read", Question),
    // It makes one file for each request. The same bytes bring the same file again, and nothing is made a second time.
    (CLAUSTRUM, "recovery.passkey_seal_phone", Change),
    (CLAUSTRUM, "secret.approve", Change),
    (CLAUSTRUM, "secret.copies", Question),
    (CLAUSTRUM, "secret.copies_check", Question),
    // Also its first step, which only asks for the statement: the vault files a request for it.
    (CLAUSTRUM, "secret.delete", Change),
    (CLAUSTRUM, "secret.deposit", Change),
    (CLAUSTRUM, "secret.deposit_keys", Question),
    (CLAUSTRUM, "secret.home", Question),
    (CLAUSTRUM, "secret.list", Question),
    (CLAUSTRUM, "secret.phone_keys_register", Change),
    (CLAUSTRUM, "secret.revoke_grant", Change),
    (COLLICULUS, "context.for_agent", Question),
    (COLLICULUS, "media.cancel", Change),
    (COLLICULUS, "media.prepare", Question),
    (COLLICULUS, "media.result", Question),
    (COLLICULUS, "media.status", Question),
    (COLLICULUS, "media.submit", Change),
    (COLLICULUS, "media.upload_append", Change),
    (COLLICULUS, "media.upload_begin", Change),
    (COLLICULUS, "media.upload_commit", Change),
    (COLLICULUS, "media.upload_status", Question),
    (COLLICULUS, "realtime.call_ended", Change),
    (COLLICULUS, "realtime.call_report", Change),
    (COLLICULUS, "realtime.call_started", Change),
    // Voice and Media lists it as a question, but its first answer can begin a call, and that costs money until somebody ends it.
    // The library keeps no record of a question. So when an answer is lost, nobody finds out later what became of it, and:
    // - It mustn't be repeated by the driver or as "just a reading". Only `phone-call` repeats it, with the same call and the same
    //   offer, and then the computer gives its first answer again. With another offer it would end the call.
    // - The end of the call is written down before it's asked, and reported whatever comes back.
    (COLLICULUS, "realtime.token", Question),
    (COLLICULUS, "realtime.tool_call", Change),
    (COLLICULUS, "realtime.watch", Watch),
    (ENTORHINAL, "agent.archive_targets", Question),
    (ENTORHINAL, "agent.avatar_read", Question),
    (ENTORHINAL, "agent.fleet_identity", Question),
    (ENTORHINAL, "agent.fleet_identity_watch", Watch),
    // These two ask the person whether it's them before they answer.
    (ENTORHINAL, "agent.move", Change),
    (ENTORHINAL, "agent.move_abort", Change),
    (ENTORHINAL, "agent.move_status", Question),
    (ENTORHINAL, "agent.moves", Question),
    (ENTORHINAL, "agent.session_for_harness", Question),
    (ENTORHINAL, "agent.where_many", Question),
    (ENTORHINAL, "agent.where_watch", Watch),
    (ENTORHINAL, "approve_root_confirmed", Change),
    (ENTORHINAL, "approve_workspace_root_confirmed", Change),
    (ENTORHINAL, "catalog.auto_updates_set", Change),
    (ENTORHINAL, "catalog.installed", Question),
    (ENTORHINAL, "catalog.installed_watch", Watch),
    (ENTORHINAL, "catalog.review_apply_checked", Change),
    (ENTORHINAL, "catalog.review_compare", Question),
    (ENTORHINAL, "catalog.review_get", Question),
    (ENTORHINAL, "catalog.review_picked_grants", Question),
    // The computer keeps the review for ten minutes, and yet its program lists the call as one that only reads.
    (ENTORHINAL, "catalog.review_prepare", Question),
    (ENTORHINAL, "catalog.review_source", Question),
    (ENTORHINAL, "catalog.review_status", Question),
    (ENTORHINAL, "enumerate", Question),
    (ENTORHINAL, "mail.assignments_read", Question),
    (ENTORHINAL, "mail.assignments_watch", Watch),
    (ENTORHINAL, "mail.commit", Change),
    (ENTORHINAL, "mail.prepare", Question),
    (ENTORHINAL, "mail.result", Question),
    (ENTORHINAL, "project.clear_pack", Change),
    (ENTORHINAL, "project.computers", Question),
    (ENTORHINAL, "project.get_domain", Question),
    (ENTORHINAL, "project.get_pack", Question),
    (ENTORHINAL, "project.kinds", Question),
    (ENTORHINAL, "project.pack_change_preview", Question),
    (ENTORHINAL, "project.set_domain", Change),
    (ENTORHINAL, "project.set_pack", Change),
    (ENTORHINAL, "register", Change),
    (ENTORHINAL, "user.get", Question),
    (ENTORHINAL, "user.set", Change),
    (FUSIFORM, "plan.prices", Question),
    (INSULA, "usage.get", Question),
    (INSULA, "usage.use_saved_reset", Change),
    (INSULA, "usage.watch", Watch),
    (MAGIC_CONTEXT, "context.cache_why", Question),
    (MAGIC_CONTEXT, "context.search", Question),
    (MAGIC_CONTEXT, "context.watch", Watch),
    (MAGIC_CONTEXT, "session_data.read", Question),
    // The Credential Vault has a call of the same name, about something else.
    (MCP_STDIO_ADAPTER, "connectors.list", Question),
    (OCCIPITAL, "commands.list", Question),
    (OCCIPITAL, "commands.preview", Question),
    (OCCIPITAL, "commands.run", Change),
    (OCCIPITAL, "display.model_names", Question),
    (OCCIPITAL, "display.template", Question),
    (OCCIPITAL, "display.views", Question),
    (OCCIPITAL, "session.chat_read", Question),
    (OCCIPITAL, "session.chat_take_back", Change),
    (OCCIPITAL, "session.chat_watch", Watch),
    (OCCIPITAL, "session.details", Question),
    (OCCIPITAL, "session.enqueue_user_message", Change),
    (OCCIPITAL, "session.media", Question),
    (OCCIPITAL, "session.retry_unsent", Change),
    (OCCIPITAL, "session.stop", Change),
    (OCCIPITAL, "session.tool_detail", Question),
    (OCCIPITAL, "session.transcript_page", Question),
    (OCCIPITAL, "session.view_read", Question),
    (OCCIPITAL, "upload.abort", Change),
    (OCCIPITAL, "upload.begin", Change),
    (OCCIPITAL, "upload.chunk", Change),
    (OCCIPITAL, "upload.finish", Change),
    (OCCIPITAL, "upload.place", Change),
    (OCCIPITAL, "upload.status", Question),
    (PLEXUS, "audit.list", Question),
    (PLEXUS, "connections.ask_for_access.set", Change),
    (PLEXUS, "connections.overview", Question),
    (PLEXUS, "connections.tools", Question),
    (PLEXUS, "connections.tools.approve", Change),
    (PLEXUS, "connections.tools.set", Change),
    (PLEXUS, "connections.watch", Watch),
    (PLEXUS, "mail.gap_seen", Change),
    (PLEXUS, "mail.source_addresses", Question),
    (PLEXUS, "mail.source_state", Question),
    (PLEXUS, "mail.source_state_watch", Watch),
    (PLEXUS, "plugin_access.grant", Change),
    (PLEXUS, "plugin_access.list", Question),
    (PLEXUS, "plugin_access.prepare", Question),
    (PLEXUS, "policies.list", Question),
    (PLEXUS, "policies.set", Change),
    (PLEXUS, "rules.add", Change),
    (PLEXUS, "rules.prepare", Question),
    (PREFRONTAL, "agent.configuration", Question),
    (PREFRONTAL, "agent.configuration_watch", Watch),
    (PREFRONTAL, "agent.configure", Change),
    (PREFRONTAL, "agent.details", Question),
    (PREFRONTAL, "agent.hire", Change),
    (PREFRONTAL, "agent.persona_choices", Question),
    (PREFRONTAL, "agent.switch_harness", Change),
    (PREFRONTAL, "agent.switch_harness_cancel", Change),
    (PREFRONTAL, "agent.switch_status", Question),
    (PREFRONTAL, "agent.switch_status_watch", Watch),
    (PREFRONTAL, "agent.switch_targets", Question),
    (PREFRONTAL, "artifact.get", Question),
    (PREFRONTAL, "artifact.list_for_user", Question),
    (PREFRONTAL, "artifact.read_range", Question),
    (PREFRONTAL, "artifact.stat", Question),
    (PREFRONTAL, "ask.get", Question),
    (PREFRONTAL, "ask.keep_for_later", Change),
    (PREFRONTAL, "ask.list_pending_for_user", Question),
    (PREFRONTAL, "ask.persist_answer", Change),
    (PREFRONTAL, "ask.reopen", Change),
    (PREFRONTAL, "ask.request_clarification", Change),
    (PREFRONTAL, "ask.resolve_user_ask_checked", Change),
    (PREFRONTAL, "ask.watch_pending_for_user", Watch),
    (PREFRONTAL, "attachment.append", Change),
    (PREFRONTAL, "attachment.begin", Change),
    (PREFRONTAL, "attachment.commit", Change),
    (PREFRONTAL, "attachment.status", Question),
    (PREFRONTAL, "board.state", Question),
    (PREFRONTAL, "board.versions_watch", Watch),
    (PREFRONTAL, "dnd.clear", Change),
    (PREFRONTAL, "dnd.set", Change),
    (PREFRONTAL, "fleet.status", Question),
    (PREFRONTAL, "fleet.status_watch", Watch),
    (PREFRONTAL, "head_reader.end", Change),
    (PREFRONTAL, "head_reader.grant", Change),
    (PREFRONTAL, "notice.dismiss", Change),
    (PREFRONTAL, "notice.list", Question),
    (PREFRONTAL, "notice.mute", Change),
    (PREFRONTAL, "notice.read", Change),
    (PREFRONTAL, "notice.unmute", Change),
    (PREFRONTAL, "notice.watch", Watch),
    (PREFRONTAL, "operator.file_read", Question),
    (PREFRONTAL, "operator.file_read_range", Question),
    (PREFRONTAL, "operator.file_status", Question),
    (PREFRONTAL, "page.bundle", Change),
    (PREFRONTAL, "peer.thread", Question),
    (PREFRONTAL, "push.sender_key_ack", Change),
    (PREFRONTAL, "push.sender_keys", Question),
    (PREFRONTAL, "review.create", Change),
    (PREFRONTAL, "review.get", Question),
    (PREFRONTAL, "review.list", Question),
    (PREFRONTAL, "review.round", Change),
    // It answers once, with what has changed since the cursor.
    (PREFRONTAL, "review.watch", Question),
    (PREFRONTAL, "rooms.adjourn", Change),
    (PREFRONTAL, "rooms.create", Change),
    (PREFRONTAL, "rooms.dismiss_rejected", Change),
    (PREFRONTAL, "rooms.invite", Change),
    (PREFRONTAL, "rooms.leave", Change),
    (PREFRONTAL, "rooms.list_for_user", Question),
    (PREFRONTAL, "rooms.mark_read", Change),
    (PREFRONTAL, "rooms.post", Change),
    (PREFRONTAL, "rooms.posts_watch", Watch),
    (PREFRONTAL, "rooms.read_for_user", Question),
    (PREFRONTAL, "rooms.remove", Change),
    // It has no id. So a second one is a second repair, and one of its ends can't be taken back.
    (PREFRONTAL, "rooms.repair", Change),
    (PREFRONTAL, "rooms.signal", Change),
    (PREFRONTAL, "rooms.watch_for_user", Watch),
    (PREFRONTAL, "runner_head.flush", Change),
    (PREFRONTAL, "runner_head.model_change_costs", Question),
    (PREFRONTAL, "runner_head.pending_changes", Question),
    (PREFRONTAL, "runner_head.set_model", Change),
    (PREFRONTAL, "work.graph", Question),
    (PREFRONTAL, "work.graph_watch", Watch),
    (PREFRONTAL, "work.row", Question),
    (PREFRONTAL, "worker.control", Change),
    (PREFRONTAL, "worker.control_state", Question),
    (PREFRONTAL, "worker.roles", Question),
    (STRIATUM, "route.head_choices", Question),
    // It writes the choice down, so that the service that does the job can name it.
    (STRIATUM, "route.select", Change),
    (THALAMUS, "harness.install", Change),
    (THALAMUS, "harness.status", Question),
];

/// What this operation is, or `None` for one that the app doesn't know.
pub fn kind_of(service: &str, operation: &str) -> Option<Kind> {
    let mut all = OPERATIONS.iter();
    let its = all.find(|(its, name, _)| (*its, *name) == (service, operation))?;
    Some(its.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_operation_stands_there_once_and_in_order() {
        let names: Vec<_> = (OPERATIONS.iter())
            .map(|(service, name, _)| (*service, *name))
            .collect();
        assert!(names.is_sorted_by(|one, next| one < next), "{names:?}");
        assert_eq!(kind_of(PREFRONTAL, "page.bundle"), Some(Change));
        assert_eq!(kind_of(OCCIPITAL, "page.bundle"), None);
    }

    #[test]
    fn a_guarded_retry_is_a_change() {
        assert_eq!(kind_of(OCCIPITAL, "session.retry_unsent"), Some(Change));
    }

    #[test]
    fn restore_catalog_kinds_are_as_recorded() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../fixtures/restore-status-v1/cases.json")).unwrap();
        let operations: Vec<_> = cases
            .iter()
            .filter_map(|case| case.get("operation"))
            .collect();
        assert_eq!(operations.len(), 3);
        for operation in operations {
            let kind = match (operation["kind"].as_str(), operation["delivery"].as_str()) {
                (Some("query"), None) => Kind::Question,
                (Some("query"), Some("watch")) => Kind::Watch,
                (Some("mutate"), None) => Kind::Change,
                _ => panic!("unknown recorded operation {operation}"),
            };
            assert_eq!(
                kind_of(CALLOSUM, operation["name"].as_str().unwrap()),
                Some(kind)
            );
        }
    }

    #[test]
    fn checking_a_restore_receipt_is_not_another_decision() {
        assert_eq!(kind_of(BASAL, "flow.restore_status"), Some(Question));
        assert_eq!(kind_of(BASAL, "flow.restore_resume"), Some(Change));
    }

    #[test]
    fn computer_devices_operation_kinds() {
        assert_eq!(
            kind_of(CALLOSUM, "callosum.computer_page_read"),
            Some(Question)
        );
        assert_eq!(
            kind_of(CALLOSUM, "callosum.computer_page_watch"),
            Some(Watch)
        );
        for operation in [
            "callosum.phone_rename",
            "callosum.phone_unpair",
            "callosum.phone_introduce",
        ] {
            assert_eq!(kind_of(CALLOSUM, operation), Some(Change));
        }
        assert_eq!(kind_of(CALLOSUM, "callosum.phone_leave"), None);
    }
}
