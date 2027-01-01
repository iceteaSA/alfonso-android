//! Data that crosses the adapter boundary. Only the driver-facing types carry driver handles.

use std::fmt;

use remove_computer::{Decision, Entry, Keyed, Preview, Refusal, Why, offered};
use sentences::Language;

use crate::checklist::{
    CloseSaved, EditSaved, OpenSaved, ReadReply, ReadRequest, SaveRequest, SaveResult, SaveTicket,
};
use crate::{AccountRoster, Private, RemovalPage, RosterDevice, RosterIdentity, RosterPlatform};

macro_rules! number {
    ($($(#[$doc:meta])* $name:ident($value:ty);)+) => {$ (
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct $name(pub $value);
    )+};
}

number! {
    /// A caller-assigned sign-in lifetime, not an account identifier or credential.
    AccountLifetime(u64);
    /// A fresh caller-assigned sheet, even when reopening the same target.
    SheetId(u64);
    /// A driver operation, not the shared library's step number.
    OperationId(u64);
    /// The revision of the actions the person saw, not the shared library's page number.
    ActionRevision(u64);
    /// A new device-record read id within an account lifetime; the first answer consumes it.
    DeviceRecordReadId(u64);
    /// A new local read id within a sheet; the first answer consumes it.
    LocalReadId(u64);
    /// The caller's revision of the interactive approval registration, never the registration itself.
    RegistrationRevision(u64);
    /// The generation of a particular local pairing.
    PairingGeneration(u64);
    /// An opaque generation of the vault's authenticated session, never its credentials.
    VaultSession(u64);
    /// An opaque version of the identity and loss facts; never a count of lost items.
    /// A new version needs fresh consent even with identical visible facts; an unchanged
    /// version does not make different facts equivalent.
    LossRevision(u64);
    /// Elapsed monotonic milliseconds, including time spent asleep, from the caller.
    ElapsedMillis(i64);
}

/// Which sheet a tap, operation or read belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sheet {
    /// The lifetime of the account that opened the sheet.
    pub account: AccountLifetime,
    /// The caller's fresh sheet id.
    pub id: SheetId,
}

/// The full correlation returned on every driver callback, including gate requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Correlation {
    /// The account lifetime and sheet that requested the operation.
    pub sheet: Sheet,
    /// The operation within that sheet.
    pub operation: OperationId,
}

/// The signed-in account, identified without an access token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    /// The current sign-in lifetime.
    pub lifetime: AccountLifetime,
    /// The verified account id, not a token or proof.
    pub id: Private<String>,
}

/// One verified registry reading, before filtering by local pairing.
#[derive(Debug)]
pub struct RegistryReading {
    /// The account whose signed rows the caller verified.
    pub account: Account,
    /// The caller's strictly increasing revision within that account lifetime, across sheets.
    pub revision: u64,
    /// Rows in registry order.
    pub rows: Private<Vec<RosterDevice>>,
}

/// The verified reading did not satisfy the roster's structural constraints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidRegistryReading;

impl TryFrom<RegistryReading> for AccountRoster {
    type Error = InvalidRegistryReading;

    fn try_from(reading: RegistryReading) -> Result<Self, Self::Error> {
        Self::new(&reading.account.id.0, reading.revision, reading.rows.0)
            .ok_or(InvalidRegistryReading)
    }
}

/// The locally reviewed part of a registry row. Last contact and `serves` are not reviewed facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedTarget {
    /// Both public keys and the exact enrollment from the signed roster.
    pub identity: Private<RosterIdentity>,
    /// The exact signed name, not a display-safe or shortened rendering.
    pub signed_name: Private<String>,
    /// The signed platform as supplied by the registry.
    pub platform: Private<RosterPlatform>,
}

impl ReviewedTarget {
    pub(super) fn matches_row(&self, row: &RosterDevice) -> bool {
        self.identity.0 == row.identity
            && self.signed_name.0 == row.name
            && self.platform.0 == row.platform
    }
}

impl From<&RosterDevice> for ReviewedTarget {
    fn from(row: &RosterDevice) -> Self {
        Self {
            identity: Private(row.identity.clone()),
            signed_name: Private(row.name.clone()),
            platform: Private(row.platform.clone()),
        }
    }
}

/// The identity actually checked by the SDK, not a copy of the adapter's expected target.
/// Enrollment is not in this value: the adapter checks it separately against the signed roster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedTarget {
    /// The account that owns the SDK-checked target.
    pub owner: Private<String>,
    /// The X25519 public key, in canonical registry spelling.
    pub x25519_pubkey_hex: Private<String>,
    /// The Ed25519 public key, in canonical registry spelling.
    pub ed25519_pubkey_hex: Private<String>,
    /// The exact platform checked by the SDK.
    pub platform: Private<RosterPlatform>,
}

/// Availability of the interactive approval key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStatus {
    /// There is no registered approval key yet; the removal sheet can set one up.
    Missing,
    /// Android hasn't said whether the interactive approval key is there yet.
    NotLooked,
    /// The current registration can use the interactive key.
    Usable,
    /// The same registration may become usable again.
    TemporarilyUnavailable,
    /// The former registration cannot be used again.
    ReplacedOrGone,
}

/// The caller's view of the interactive approval key, without any key material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApprovalKey {
    /// Account lifetime this key status belongs to.
    pub account: AccountLifetime,
    /// The current registration revision.
    pub registration: RegistrationRevision,
    /// The current usability of the key.
    pub status: KeyStatus,
}

/// The result of seeing whether removing the computer loses locally held work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossRead {
    /// No pending work would be lost.
    NothingToLose,
    /// There is pending work that would be lost.
    WouldLoseWork,
    /// The pending work could not be read; this is not an empty list.
    Unreadable,
}

/// Local association facts for the account and target that were actually read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalPairing {
    /// The caller determined that there is no local pairing.
    None,
    /// The caller could not determine the local association.
    Unreadable,
    /// The caller found a local pairing for this exact target.
    Paired {
        /// The local pairing's generation.
        generation: PairingGeneration,
        /// Names of Fonsos whose home is this exact computer.
        fonsos: Private<Vec<String>>,
        /// Whether pending work for the association would be lost.
        loss: LossRead,
    },
}

/// Local facts bound to the exact account lifetime and signed target, not a matching display name.
/// A different pairing or loss value counts as a change even at the same revision, including
/// when unreadable facts become readable again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalFacts {
    /// Account these checked facts belong to.
    pub account: Account,
    /// The full reviewed registry identity, including enrollment.
    pub target: ReviewedTarget,
    /// A new revision whenever identity or loss information changes.
    pub revision: LossRevision,
    /// The local association that was or could not be read.
    pub pairing: LocalPairing,
}

/// A fresh choice to open a removal question. This is not consent to remove the target.
#[derive(Debug)]
pub struct OpenSheet {
    /// The caller's new sheet in the current account lifetime.
    pub sheet: Sheet,
    /// The selected identity to find in the current signed roster.
    pub target: Private<RosterIdentity>,
    /// Local facts actually read for the selected target.
    pub local: LocalFacts,
    /// The language of the shared removal page.
    pub language: Language,
    /// What brought the person here. The page's first sentence speaks to them.
    pub from: CameFrom,
}

/// What brought the person to the page that removes a computer from the account.
#[derive(Clone, PartialEq, Eq)]
pub enum CameFrom {
    /// They have opened it themselves, for a computer that they don't have any more.
    ThePerson,
    /// They have pressed “That wasn’t me: remove it” about a computer that another device has added.
    TheNotice {
        /// The name of the device on which somebody allowed it.
        by: Option<String>,
    },
}

impl CameFrom {
    pub(super) fn why(&self) -> Why<'_> {
        match self {
            Self::ThePerson => Why::Gone,
            Self::TheNotice { by } => Why::NotMine { by: by.as_deref() },
        }
    }
}

impl fmt::Debug for CameFrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ThePerson => "ThePerson",
            Self::TheNotice { .. } => "TheNotice",
        })
    }
}

/// Where a displayed action was offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayedActions {
    /// The displayed sheet.
    pub sheet: Sheet,
    /// The adapter's revision of that sheet's displayed actions.
    pub revision: ActionRevision,
}

/// An action taken from the displayed page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Read the loss facts again before taking consent to remove.
    Remove,
    /// Try preparation again, retry a retained decision, or close and refresh as appropriate.
    TryAgain,
    /// Close the completed page from its Done control.
    Done,
    /// Leave the completed sheet and open this confirmation's saved checklist.
    OpenChecklist,
    /// Open a new question for a row from Other connections.
    OtherConnection {
        /// The row action emitted by `RemovalVisit`, not a driver handle.
        row_handle: u64,
        /// The caller's fresh sheet id for the next question.
        next_sheet: SheetId,
    },
}

/// A tap on an active sheet. Only dismissal does not require the displayed revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    /// Dismiss the named sheet if it is not busy.
    Dismiss(Sheet),
    /// Act only if the given actions are still current.
    Press(DisplayedActions, Press),
}

/// The correlation of a device-record read from start to its first answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DeviceRecordRead {
    /// Account lifetime in which the caller started the read.
    pub account: AccountLifetime,
    /// The caller's fresh read id within that lifetime.
    pub id: DeviceRecordReadId,
}

/// Whether a device-record answer advertises this account feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceRecordOffer {
    /// The feature header advertised the exact `removals-other` token.
    Advertised,
    /// The device record did not advertise it, including when its feature header is absent.
    Withdrawn,
    /// No device record was received. This is not a service withdrawal.
    Unavailable,
}

impl DeviceRecordOffer {
    /// Interprets an actual device-record answer without retaining the header. Do not use this
    /// for a challenge or receipt: a missing header on either says nothing about the offer.
    pub fn from_features(header: Option<&str>) -> Self {
        if header.is_some_and(offered) {
            Self::Advertised
        } else {
            Self::Withdrawn
        }
    }
}

/// A preparation or retry handle owned by the driver. Its number never appears in diagnostics.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct DriverHandle(u64);

impl DriverHandle {
    /// Carries a driver-supplied number. The adapter checks for zero and prior use on receipt.
    pub const fn new(number: u64) -> Self {
        Self(number)
    }

    /// The number to exchange with the driver or managed library, never with the UI.
    pub const fn number(self) -> u64 {
        self.0
    }
}

impl fmt::Debug for DriverHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DriverHandle(…)")
    }
}

/// Which driver-owned material a handle refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleSlot {
    /// A checked challenge that has not been taken for confirmation.
    Preparation,
    /// Material for an explicit retry of the same decision.
    Retry,
}

/// A new handle that the adapter dropped without consuming it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HandleDiscard {
    /// The operation that returned the handle, even if its sheet has ended.
    pub origin: Correlation,
    /// The kind of driver-owned material to drop.
    pub slot: HandleSlot,
    /// The opaque number to discard exactly once.
    pub handle: DriverHandle,
}

/// The managed challenge plus the target actually checked by the SDK.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedPreview {
    /// The owner, keys and platform checked by the SDK.
    pub target: CheckedTarget,
    /// Scope, all entries in order, warning and the driver-owned preparation handle.
    pub value: Private<Preview<u64>>,
}

/// The managed confirmation plus the target actually checked by the SDK.
/// The SDK is responsible for matching the removal id and approval generation; neither is
/// exposed for local checking. Enrollment remains a separate signed-roster check.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedConfirmation {
    /// The owner, keys and platform checked by the SDK.
    pub target: CheckedTarget,
    value: Private<Decision<u64>>,
}

impl CheckedConfirmation {
    /// Takes the confirmation's completion state, scope and ordered entries. Other decisions
    /// cannot stand in for a checked confirmation.
    pub fn new(target: CheckedTarget, value: Decision<u64>) -> Option<Self> {
        matches!(value, Decision::Confirmed { .. }).then_some(Self {
            target,
            value: Private(value),
        })
    }

    /// Takes the managed value after the adapter has compared the checked target.
    pub fn into_value(self) -> Decision<u64> {
        self.value.0
    }
}

/// The outcome of asking the driver for a checked challenge.
#[derive(Clone, Debug, PartialEq)]
pub enum PrepareResult {
    /// The SDK supplied a checked challenge.
    Preview(CheckedPreview),
    /// No answer was available.
    Unreachable,
    /// A definite refusal; `Refusal::Gone` is target_not_found, not an offer withdrawal.
    Refused(Refusal),
    /// The driver received removal_not_found.
    ServiceWithdrawn,
}

/// A prepare callback attributed to the same operation as its request.
#[derive(Clone, Debug, PartialEq)]
pub struct PrepareEnd {
    /// The original prepare correlation.
    pub correlation: Correlation,
    /// The typed result, without raw response text.
    pub result: PrepareResult,
}

/// The driver's reason for ending a confirmation or retry.
#[derive(Clone, Debug, PartialEq)]
pub enum DecisionResult {
    /// The person cancelled, the call was dropped, or transport was lost.
    CancelledOrLost,
    /// The driver knows this decision was refused; a retry's refusal proves nothing about the original.
    Refused(Refusal),
    /// The driver received removal_not_found, not target_not_found.
    ServiceWithdrawn,
    /// The driver cannot tell whether the decision counted.
    Unknown,
    /// The SDK checked a receipt for the decision.
    Confirmed(CheckedConfirmation),
}

/// A confirmation or retry callback, before the adapter applies handoff and receipt checks.
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionEnd {
    /// The original confirmation or retry correlation.
    pub correlation: Correlation,
    /// The registration under which the outcome and any retry handle were returned.
    pub registration: RegistrationRevision,
    /// The typed outcome.
    pub result: DecisionResult,
    /// Any fresh retry handle the driver returned. The adapter keeps or discards it separately.
    pub retry: Option<DriverHandle>,
}

/// The two one-shot gates of a confirmation, requested in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmGate {
    /// Before opening the identity prompt.
    BeforePrompt,
    /// Before handing the signature to the SDK; this is the handoff.
    BeforeSignature,
}

/// A request to pass one gate on the named confirmation operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GateRequest {
    /// The original confirmation correlation.
    pub correlation: Correlation,
    /// Which gate the driver is at.
    pub gate: ConfirmGate,
}

/// Whether the named gate may proceed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateAnswer {
    /// Let this gate proceed once.
    Allow,
    /// Do not open the prompt or give the SDK a signature.
    Deny,
}

/// A request to the driver; no request transfers a prepared object or signature bytes.
#[derive(Clone, Debug, PartialEq)]
pub enum DriverRequest {
    /// Ask the SDK for a checked challenge for the reviewed target.
    Prepare {
        /// Return this with the prepare result.
        correlation: Correlation,
        /// Registration that may prepare the challenge.
        registration: RegistrationRevision,
        /// The reviewed roster target. The SDK still checks what it receives.
        target: ReviewedTarget,
    },
    /// Take one preparation handle. Request both gates before handing over a signature.
    Confirm {
        /// Use this on both gate requests and at the operation end.
        correlation: Correlation,
        /// Registration that reviewed this challenge.
        registration: RegistrationRevision,
        /// The single-use handle for the prepared material in the driver.
        prepared: DriverHandle,
    },
    /// Take one retry handle. This neither prompts for identity nor signs again.
    Retry {
        /// Return this at the operation end.
        correlation: Correlation,
        /// The original decision's registration.
        registration: RegistrationRevision,
        /// The single-use handle for the retained decision in the driver.
        retry: DriverHandle,
    },
    /// Reply to the specific gate request, not just the current gate by name.
    Gate {
        /// The request whose gate is being answered.
        request: GateRequest,
        /// Whether it may proceed.
        answer: GateAnswer,
    },
    /// Abandon the named SDK call.
    Abandon(Correlation),
    /// Close the named call's identity prompt.
    ClosePrompt(Correlation),
    /// Release driver-owned material that will not be taken.
    Discard(HandleDiscard),
}

/// Correlation for a once-only local read in a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LocalRead {
    /// The account lifetime and sheet that asked.
    pub sheet: Sheet,
    /// A read id distinct from all other local reads in this sheet.
    pub id: LocalReadId,
}

/// Read the loss facts again for a press on Remove.
#[derive(Debug)]
pub struct LossCheck {
    /// Correlation to return once with the result.
    pub read: LocalRead,
    /// The previously reviewed facts for this exact account and target.
    pub reviewed: LocalFacts,
}

/// The exact association reviewed for local cleanup, not a list of receipt entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedAssociation {
    /// The account in which the association was reviewed.
    pub account: Account,
    /// The reviewed identity, including its original enrollment.
    pub target: ReviewedTarget,
    /// The original local pairing generation.
    pub generation: PairingGeneration,
    /// The original loss revision.
    pub revision: LossRevision,
}

/// Check the reviewed association after a matching confirmed receipt.
#[derive(Debug)]
pub struct CleanupCheck {
    /// Return this once with the facts or `Unavailable`, even if the storage task never runs.
    pub read: LocalRead,
    /// Only this local association may be considered for cleanup.
    pub reviewed: ReviewedAssociation,
}

/// A local loss or cleanup read results in facts or in an unreadable result, never implicit emptiness.
#[derive(Debug)]
pub enum LocalReadResult {
    /// Facts bound to the identity that the caller actually read.
    Facts(LocalFacts),
    /// The caller could not complete the read, including a dropped or refused storage task.
    Unavailable,
}

/// A single-use instruction to clean up the reviewed local association after account removal.
/// It does not confirm a separate request to leave a pairing and needs no acknowledgment.
#[derive(Debug)]
pub struct CleanupInstruction {
    /// The cleanup check that produced the instruction, scoped to its original sheet.
    pub read: LocalRead,
    /// Recheck these preconditions atomically with the store transaction.
    pub reviewed: ReviewedAssociation,
}

/// One timed input. No adapter clock or wall time is used for the question's lifetime.
#[derive(Debug)]
pub struct Input {
    /// The caller's elapsed time at this input, including time spent asleep.
    pub now: ElapsedMillis,
    /// What happened at that time.
    pub event: Event,
}

/// Inputs from the app, UI, authenticated registry, local store or SDK driver.
#[derive(Debug)]
pub enum Event {
    /// Account sign-in or change, or loss of the current account (`None`).
    AccountChanged(Option<Account>),
    /// New foreground state. The app's own identity prompt does not count as leaving foreground.
    Foreground(bool),
    /// Whether the app is in demo mode.
    Demo(bool),
    /// Interactive approval key status for an account lifetime.
    ApprovalKey(ApprovalKey),
    /// Invalidate the account's old registry reading on reconnect.
    Reconnect(AccountLifetime),
    /// A signed reading for the named account from the authenticated registry.
    Registry(RegistryReading),
    /// Start a device-record read before dispatch.
    DeviceRecordStarted(DeviceRecordRead),
    /// Settle the named device-record read once.
    DeviceRecordAnswered(DeviceRecordRead, DeviceRecordOffer),
    /// Attempt to open a fresh sheet from the selected target.
    Open(OpenSheet),
    /// The person tapped the displayed sheet.
    Tap(Tap),
    /// A local observation independent of a specific loss or cleanup check.
    LocalFactsChanged(Sheet, LocalFacts),
    /// The first answer to a loss check started by Remove.
    LossChecked(LocalRead, LocalReadResult),
    /// The first answer to the separate post-receipt cleanup check.
    CleanupChecked(LocalRead, LocalReadResult),
    /// The SDK driver finished preparing a challenge.
    Prepared(PrepareEnd),
    /// Approval setup finished for this removal sheet. A successful registration is usable now.
    KeyMade(Correlation, Keyed),
    /// The SDK driver requests permission for one gate on its confirmation.
    Gate(GateRequest),
    /// The SDK driver finished confirming or retrying a decision.
    Decided(DecisionEnd),
    /// Authoritative current vault facts for the original scope, not a delayed cached selection.
    ChecklistHomeChanged {
        /// The preparation from the emitted checklist scope.
        preparation: Correlation,
        /// No eligible current home, or verified facts for the one current home.
        home: Option<ChecklistHome>,
    },
    /// Attempt CHECK now, using current verified facts at the point of handoff.
    ChecklistCheckNow {
        /// The preparation from the emitted checklist scope.
        preparation: Correlation,
        /// The currently verified facts; these must match the installed home and proof exactly.
        home: ChecklistHome,
    },
    /// Complete a CHECK using the ticket supplied at handoff.
    ChecklistChecked(VaultCheckTicket, VaultCheckResult),
    /// Attempt NAMES now, on the same verified vault route, not from an earlier cached selection.
    ChecklistNamesNow {
        /// The readiness returned for this accepted receipt and its preparation.
        scope: VaultNamesScope,
        /// The caller's verified current route to the vault that answered CHECK.
        home: VaultHome,
    },
    /// Report a NAMES reply or transport loss (including a timeout) on its adapter ticket.
    ChecklistNamed(VaultNamesTicket, VaultNamesResult),
    /// Wake the in-memory vault exchange at its elapsed deadline without a user action.
    ChecklistWake,
    /// Request the current account's initial sealed-slot read, or explicitly retry a failed read.
    ReadChecklist(AccountLifetime),
    /// Return the authenticated slot's result and actual owner on its read ticket.
    ChecklistRead(ReadReply),
    /// Return the result of the matching sealed write.
    ChecklistSaved(SaveTicket, SaveResult),
    /// Explicitly resume waiting writes for this account after a failed save.
    RetryChecklistSave(AccountLifetime),
    /// Open a checklist from a current Sign-ins & keys reminder.
    OpenSavedChecklist(OpenSaved),
    /// Edit a row or delete the current saved checklist.
    EditSavedChecklist(EditSaved),
    /// Close the current saved checklist.
    CloseSavedChecklist(CloseSaved),
}

/// The effective primary action, independent of the shared page's `works` flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectiveAction {
    /// No primary action is shown.
    None,
    /// The shared control can be drawn but must not act.
    Disabled,
    /// A new Remove press is accepted at this revision.
    Remove,
    /// A new Try again press is accepted at this revision.
    TryAgain,
}

/// Whether the sheet accepts dismissal, independent of the shared library's busy flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dismissal {
    /// The sheet can close.
    Allowed,
    /// The sheet cannot close. Navigation must not be queued while it is busy.
    Busy,
}

/// What the page knows about the loss facts, separate from the shared backup warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossFactsStatus {
    /// The new target's local facts have not been read yet.
    NotYetRead,
    /// The current loss facts have been read.
    Readable,
    /// The loss facts are unreadable, not empty.
    Unreadable,
}

/// Display-only data. Other connections carry only their row actions from `RemovalVisit`.
#[derive(Clone, PartialEq, Eq)]
pub struct Page {
    /// Sheet and revision to return with displayed actions.
    pub actions: DisplayedActions,
    /// Shared words, cards and Other connections rows rendered by `RemovalVisit`.
    pub rendered: RemovalPage,
    /// What the primary button can do now.
    pub primary: EffectiveAction,
    /// Whether the sheet can be dismissed.
    pub dismissal: Dismissal,
    /// Whether the loss facts were readable.
    pub loss_facts: LossFactsStatus,
    /// Whether the named card's Open the list control works at this revision.
    pub open_checklist: bool,
}

impl fmt::Debug for Page {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Page")
            .field("primary", &self.primary)
            .field("dismissal", &self.dismissal)
            .field("loss_facts", &self.loss_facts)
            .field("open_checklist", &self.open_checklist)
            .finish_non_exhaustive()
    }
}

/// A checked whole-computer preview. Return current vault facts for this exact preparation.
#[derive(Clone)]
pub struct ChecklistScope {
    /// The account lifetime, sheet and preparation operation, independent of the driver handle.
    pub preparation: Correlation,
    /// The exact target reviewed against the signed roster.
    pub target: ReviewedTarget,
    /// Every entry in the accepted preview, in order, with its own roster.
    pub entries: Private<Vec<Entry>>,
    /// Entries already excluded by confirmed removals in the same visit, in first-seen order.
    pub excluded: Private<Vec<Entry>>,
}

impl fmt::Debug for ChecklistScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChecklistScope").finish_non_exhaustive()
    }
}

/// Caller-verified routing facts for the current direct main vault that advertised
/// `secret-copies/v1`. Never substitute an alias or another vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultHome {
    /// The vault's exact canonical device key.
    pub device_key: Private<String>,
    /// The current pairing with this vault.
    pub pairing: PairingGeneration,
    /// The current authenticated session to this vault.
    pub session: VaultSession,
}

/// Facts verified for the target and both sets of entries in one checklist scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChecklistHome {
    /// The one current, trusted vault, verified by the caller.
    pub vault: VaultHome,
    /// The fingerprint bound to the exact reviewed target by the caller, not derived from its id.
    pub target_fingerprint: Private<String>,
    /// The caller verified that the vault is none of the scope's current or excluded Keys entries.
    pub excludes_keys: bool,
}

/// Correlates one CHECK reply with its preparation and attempt; not a vault call identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VaultCheckTicket(pub(super) Correlation, pub(super) u64);

/// A single-use read to hand off immediately to the exact verified vault, never the target.
#[derive(Debug)]
pub struct VaultCheck {
    /// Return only this adapter ticket with the result.
    pub ticket: VaultCheckTicket,
    /// The vault route required for this handoff.
    pub home: VaultHome,
    /// The CHECK arguments produced by the shared library.
    pub arguments: Private<serde_json::Value>,
}

impl VaultCheck {
    /// The shared vault method to call with these arguments.
    pub const METHOD: &'static str = remove_computer::CHECK;
}

/// The first answer to a CHECK already handed off, or a terminal transport loss.
#[derive(Debug)]
pub enum VaultCheckResult {
    /// The vault's full reply, including a refusal if present.
    Reply(Private<serde_json::Value>),
    /// No reply can be used; do not retry.
    Lost,
}

/// A checked receipt and its accepted preparation, bound to the same sheet and account lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VaultNamesScope {
    /// The original accepted preparation whose CHECK answered in time.
    pub preparation: Correlation,
    /// The decision operation that delivered the accepted receipt, including after an SDK retry.
    pub confirmation: Correlation,
}

/// One NAMES attempt within its exact exchange. This is not a vault call identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VaultNamesTicket(pub(super) VaultNamesScope, pub(super) u64);

/// A read to hand off immediately to the exact verified vault on the route that answered CHECK.
#[derive(Debug)]
pub struct VaultNames {
    /// Return this adapter ticket with the result, even if a different attempt has since started.
    pub ticket: VaultNamesTicket,
    /// The vault route required for this handoff.
    pub home: VaultHome,
    /// The arguments produced by the shared library, containing the original check id.
    pub arguments: Private<serde_json::Value>,
}

impl VaultNames {
    /// The shared vault method to call with these arguments.
    pub const METHOD: &'static str = remove_computer::NAMES;
}

/// The answer to a NAMES read. The caller must not retry on its own.
#[derive(Debug)]
pub enum VaultNamesResult {
    /// The vault's full reply, including a refusal if present.
    Reply(Private<serde_json::Value>),
    /// No usable reply was received, including a timeout.
    Lost,
}

/// An instruction or notice to deliver once, separate from the displayed page.
#[derive(Debug)]
pub enum Effect {
    /// An instruction for the SDK driver.
    Driver(DriverRequest),
    /// Make and register the phone's approval key through the common setup flow.
    MakeKey {
        /// Return the outcome only to this operation.
        correlation: Correlation,
        /// Register again if this is still the registration that the service didn't recognize.
        refused_registration: Option<RegistrationRevision>,
    },
    /// Detach the removal sheet from key setup, dropping unsigned work if no other page needs it.
    CancelMakeKey(Correlation),
    /// A valid whole-computer preview was accepted; this does not request any network call.
    ChecklistScope(ChecklistScope),
    /// The current CHECK authorized for immediate handoff; do not queue it for later delivery.
    VaultCheck(VaultCheck),
    /// Ask the existing signer to tell this vault the phone's keys again before the CHECK retry.
    RegisterVaultKeys(VaultHome),
    /// The current NAMES authorized for immediate handoff; do not queue it for later delivery.
    VaultNames(VaultNames),
    /// Read the authenticated account's sealed checklist slot.
    ReadChecklist(ReadRequest),
    /// Write the proposed checklist collection if the ticket is still current.
    SaveChecklist(SaveRequest),
    /// Read the loss facts for the current press on Remove.
    CheckLoss(LossCheck),
    /// Check only the reviewed local association after confirmation.
    CheckCleanup(CleanupCheck),
    /// Apply cleanup subject to the store's atomic precondition check.
    Cleanup(CleanupInstruction),
    /// A service withdrawal ended this sheet.
    ServiceWithdrawn(Sheet),
    /// End this sheet and ask for a fresh registry reading, without another approval.
    CloseAndRefresh(Sheet),
}
