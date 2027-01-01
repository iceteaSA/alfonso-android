//! Account-side removal of a different desktop, between the checked SDK and the shared removal page.
//!
//! Keep one [`AccountRemoval`] for the app process, not one per sheet. The driver owns the SDK
//! client, authenticated registration, prepared decisions, retry decisions and signature bytes.
//!
//! The Rust replays start at this typed boundary. They do not test SDK conversion or verification
//! (including receipt correlation in the SDK), live transport or the authenticated registry feed,
//! the real identity prompt, Android event wiring or rendering, real store reads or cleanup,
//! the store's atomic precondition check, or mutual exclusion with the local leave flow.

mod checklist;
mod cleanup;
mod connections;
mod consent;
mod contract;
mod handles;
mod inputs;
mod outcome;
mod saved;

use std::{collections::HashSet, fmt};

use remove_computer::Managed;
use sentences::Language;

use crate::{AccountRoster, RemovalVisit, RosterDevice, checklist::ChecklistCollection};
use checklist::ChecklistExchange;
use cleanup::LocalCleanup;
use handles::{HandleRecord, HeldHandle};
use inputs::DeviceRecordReads;

pub use contract::*;

/// Process-lifetime state for account removal. Starts without an account or a sheet.
#[derive(Default)]
pub struct AccountRemoval {
    handles: HandleRecord,
    account: Option<Account>,
    foreground: bool,
    demo: bool,
    key: Option<ApprovalKey>,
    roster: Option<AccountRoster>,
    // Revisions are scoped to an account lifetime, not a sheet.
    registry_floor: Option<u64>,
    record_reads: DeviceRecordReads,
    used_sheets: HashSet<SheetId>,
    active: Option<ActiveSheet>,
    checklists: ChecklistCollection,
}

struct ActiveSheet {
    actions: DisplayedActions,
    target: ReviewedTarget,
    local: Option<LocalFacts>,
    known_pairing: Option<KnownPairing>,
    language: Language,
    from: CameFrom,
    visit: RemovalVisit,
    managed: Managed<u64, u64>,
    registration: RegistrationRevision,
    registration_lost: bool,
    target_current: bool,
    enrollment_replaced: bool,
    last_operation: u64,
    needs_key: bool,
    refused_registration: Option<RegistrationRevision>,
    pending_key: Option<PendingPrepare>,
    /// Local facts shown before the key was requested. Changed facts need a new press.
    key_consent: Option<LocalFacts>,
    pending_prepare: Option<PendingPrepare>,
    prepared: Option<HeldHandle>,
    checklist: Option<ChecklistExchange>,
    vault_key_registration_requested: bool,
    confirmed_checklist: Option<Correlation>,
    question_since: ElapsedMillis,
    last_read: u64,
    loss_check: Option<PendingLoss>,
    loss_unavailable: bool,
    pending_decision: Option<PendingDecision>,
    post_handoff_result: bool,
    retry: Option<RetryMaterial>,
    cleanup: Option<LocalCleanup>,
}

struct PendingPrepare {
    correlation: Correlation,
    number: u64,
}

struct PendingLoss {
    read: LocalRead,
    revision: ActionRevision,
    number: u64,
    /// The rules already accepted the press when asking the account after registering a key.
    auto_confirm: Option<u64>,
}

struct PendingDecision {
    correlation: Correlation,
    number: u64,
    reviewed: LocalFacts,
    local_changed: bool,
    phase: DecisionPhase,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DecisionPhase {
    WaitingForPrompt,
    WaitingForSignature,
    HandedOff,
    Retrying,
}

impl DecisionPhase {
    fn has_handed_off(self) -> bool {
        matches!(self, Self::HandedOff | Self::Retrying)
    }
}

struct RetryMaterial {
    handle: HeldHandle,
    reviewed: LocalFacts,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum KnownPairing {
    Unpaired,
    Paired(PairingGeneration),
}

fn next_number(previous: u64) -> u64 {
    previous
        .checked_add(1)
        .expect("account removal counter exhausted")
}

impl AccountRemoval {
    /// Creates an empty adapter for the app process, with nothing eligible to remove yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies a caller input and returns the instructions or notices to deliver once.
    pub fn apply(&mut self, input: Input) -> Vec<Effect> {
        self.apply_input(input)
    }

    /// The rows for which a removal question could be opened now, in registry order: none while anything is missing for it, such as a
    /// current reading or the service's offer. An open sheet changes nothing here, although no second one opens.
    pub fn offers(&self) -> Vec<&RosterDevice> {
        let roster = self.roster.as_ref().filter(|_| self.eligible());
        roster
            .into_iter()
            .flat_map(AccountRoster::desktops)
            .collect()
    }

    /// Draws the active sheet and returns the action revision to use for its taps.
    pub fn page(&mut self) -> Option<Page> {
        let eligible = self.actions_eligible(self.active.as_ref()?);
        let active = self.active.as_mut()?;
        let card = active
            .confirmed_checklist
            .and_then(|confirmation| self.checklists.confirmed_card(confirmation));
        Some(active.page(self.roster.as_ref(), eligible, card))
    }
}

impl fmt::Debug for AccountRemoval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccountRemoval")
            .field("seen_handle_count", &self.handles.len())
            .field("registry_floor", &self.registry_floor)
            .field("service_offered", &self.record_reads.offered)
            .finish_non_exhaustive()
    }
}
