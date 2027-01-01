//! The shared Devices formatter's output, with local control handles instead of machine keys.

use super::{ComputerDevicesPage, Kind, Opened, Orders, Recorded, Sequence, Visible, fingerprint};
use ::computer_devices::{self as rules, Action, ActionKey};
use phone_feature::{Facts, Order};
use sentences::Sentence;
use std::sync::Arc;

/// Whether the Devices section may use its current reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicesStatus {
    /// There is no current reading, though a previous reading may still be shown.
    Waiting(DevicesBlocked),
    /// This computer does not offer a Devices section.
    Unsupported,
    /// The displayed reading is current.
    Current,
}

/// Why an action or a reading is currently unavailable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicesBlocked {
    /// There is no answering connection.
    Offline,
    /// The active connection doesn't have the required proof.
    NoPhoneProof,
    /// The authenticated identity or pairing doesn't match.
    Identity,
    /// There isn't a current reading.
    NoReading,
    /// The required operation isn't offered.
    MissingOperation,
    /// What the service offered for this action.
    Offer(DevicesOffer),
    /// There is no current interactive approval key.
    NoApprovalKey,
    /// Another change is in progress.
    Busy,
    /// An unchecked request was refused and a new reading must offer a check.
    RefreshNeedsCheck,
    /// The result of an earlier request is unknown.
    Unsettled,
}

/// The service's typed offer or refusal to offer an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicesOffer {
    /// Offered without local signing.
    Yes,
    /// Offered with interactive signing.
    Check,
    /// This phone cannot unpair itself here.
    ThisPhone,
    /// The computer isn't signed in.
    NotSignedIn,
    /// The computer cannot do it now.
    Unavailable,
    /// The service didn't give a recognized offer.
    Unknown,
}

/// The displayed Devices section, including the account name if read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesSection {
    /// The section heading.
    pub title: Sentence,
    /// The account name, once the computer has answered.
    pub rename: Option<DevicesRename>,
    /// The device rows, in the service's order.
    pub rows: Vec<DevicesRow>,
    /// The missing computer pairings.
    pub links: Vec<DevicesLink>,
    /// Explanations that apply to the whole section.
    pub lines: Vec<Sentence>,
}

/// The account name and its editor's words. The name is never a phone-local nickname.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesRename {
    /// The label beside the account name.
    pub label: Sentence,
    /// Marks the computer whose page is open when it is the main computer.
    pub main: Option<Sentence>,
    /// The account name as read from the computer; also the initial edit value.
    pub name: Option<String>,
    /// The placeholder for an absent name.
    pub no_name: Sentence,
    /// Opens the name editor.
    pub button: Option<DevicesButton>,
    /// An explanation particular to renaming.
    pub why: Option<Sentence>,
    /// Why the control cannot be pressed.
    pub blocked: Option<DevicesBlocked>,
    /// The editor's heading.
    pub ask: Sentence,
    /// The explanation in the editor.
    pub text: Sentence,
    /// The label to save the edit.
    pub save: Sentence,
    /// The label to abandon the edit.
    pub cancel: Sentence,
}

/// A rendered device and its optional unpair control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesRow {
    /// The row's stable device fingerprint, not its action handle.
    pub fingerprint: String,
    /// Whether another device shares the name.
    pub duplicate_name: bool,
    /// The picture that goes with the row.
    pub icon: DevicesIcon,
    /// The device's displayed name, including any disambiguating mark.
    pub name: Sentence,
    /// The row's badges and presence or age.
    pub details: Vec<Sentence>,
    /// Opens the unpairing question.
    pub button: Option<DevicesButton>,
    /// An explanation particular to this row.
    pub why: Option<Sentence>,
    /// Why the control cannot be pressed.
    pub blocked: Option<DevicesBlocked>,
}

/// The kind of picture beside a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicesIcon {
    /// A computer.
    Computer,
    /// A phone, tablet, or simulator.
    Phone,
    /// An unrecognized kind.
    Unknown,
}

/// Two computers the connected computer can offer to pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesLink {
    /// The first computer's fingerprint, in the service's order.
    pub left: String,
    /// The second computer's fingerprint.
    pub right: String,
    /// Describes the computers that could be paired.
    pub text: Sentence,
    /// Asks the computer to start pairing them.
    pub button: Option<DevicesButton>,
    /// An explanation particular to this link.
    pub why: Option<Sentence>,
    /// Why the control cannot be pressed.
    pub blocked: Option<DevicesBlocked>,
}

/// A button is disabled if it has no handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesButton {
    /// What the button says.
    pub label: Sentence,
    /// What to return for this exact button, if enabled.
    pub handle: Option<u64>,
}

/// The displayed identity of an action's original computer or device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesPeer {
    /// The displayed device's verified pairing fingerprint.
    pub fingerprint: String,
    /// The name from the computer, if supplied.
    pub name: Option<String>,
    /// Whether another displayed peer shares the name.
    pub duplicate_name: bool,
}

/// What the person is being asked to confirm before unpairing a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesConfirmation {
    /// What to return in the answer to this question.
    pub handle: u64,
    /// The computer whose pairing would be removed.
    pub computer: DevicesPeer,
    /// The device that would be unpaired.
    pub target: DevicesPeer,
    /// Whether unpairing is offered only with an interactive approval check.
    pub check: bool,
    /// The question's title.
    pub title: Sentence,
    /// The paragraphs under the title.
    pub texts: Vec<Sentence>,
    /// The label for accepting.
    pub yes: Sentence,
    /// The label for declining.
    pub no: Sentence,
}

/// What came of the original action, not what a later page reading happened to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicesOutcome {
    /// The computer as displayed when the person acted.
    pub computer: DevicesPeer,
    /// The action as requested, with its original targets.
    pub action: DevicesAction,
    /// The validated proposed name for a rename, whether or not it took effect.
    pub name: Option<String>,
    /// What is known about the result.
    pub result: DevicesResult,
    /// The explanation to show, if any.
    pub text: Option<Sentence>,
}

/// The original action and its displayed targets, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DevicesAction {
    /// Save a new account name on this computer.
    Rename,
    /// Remove a device's pairing with this computer.
    Unpair {
        /// The device selected for removal.
        target: DevicesPeer,
        /// Whether the offer required an interactive approval check.
        check: bool,
    },
    /// Pair two computers.
    Introduce {
        /// The first computer in the offer.
        left: DevicesPeer,
        /// The second computer in the offer.
        right: DevicesPeer,
    },
}

/// The typed result, including where nobody can say if an issued request took effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicesResult {
    /// The service confirmed completion.
    Confirmed,
    /// The person took the action back.
    Cancelled,
    /// The phone did not issue the request.
    NotSent(DevicesNotSent),
    /// The service explicitly refused it.
    Refused(DevicesRefusal),
    /// There is no reliable answer about the issued request.
    Unknown,
}

/// Why a mutation did not go out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicesNotSent {
    /// The binding changed before the request went out.
    Superseded,
    /// The name does not meet the service's rules.
    InvalidName,
    /// There was no current time sample or approval expired.
    Clock,
    /// The signature did not match the current key and statement.
    Signature,
    /// The interactive key was unable to sign.
    SigningFailed,
    /// The phone established that the request did not go out.
    Transport,
    /// The result of an earlier identical change is unknown.
    Unsettled,
}

/// A typed service refusal, with no arbitrary service text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicesRefusal {
    /// The service requires an approval.
    ApprovalRequired,
    /// The service rejected the supplied approval.
    InvalidApproval,
    /// The service cannot do it now.
    Unavailable,
    /// The service did not expose the operation.
    NotExposed,
    /// The service rejected the request format.
    BadRequest,
    /// The pairing did not match.
    PairingChanged,
}

impl From<rules::PageStatus> for DevicesStatus {
    fn from(status: rules::PageStatus) -> Self {
        match status {
            rules::PageStatus::Waiting(reason) => Self::Waiting(reason.into()),
            rules::PageStatus::Unsupported => Self::Unsupported,
            rules::PageStatus::Current => Self::Current,
        }
    }
}

impl From<rules::Blocked> for DevicesBlocked {
    fn from(reason: rules::Blocked) -> Self {
        match reason {
            rules::Blocked::Offline => Self::Offline,
            rules::Blocked::NoPhoneProof => Self::NoPhoneProof,
            rules::Blocked::Identity => Self::Identity,
            rules::Blocked::NoReading => Self::NoReading,
            rules::Blocked::MissingOperation => Self::MissingOperation,
            rules::Blocked::Offer(offer) => Self::Offer(match offer {
                rules::Offer::Yes => DevicesOffer::Yes,
                rules::Offer::Check => DevicesOffer::Check,
                rules::Offer::ThisPhone => DevicesOffer::ThisPhone,
                rules::Offer::NotSignedIn => DevicesOffer::NotSignedIn,
                rules::Offer::Unavailable => DevicesOffer::Unavailable,
                rules::Offer::Unknown => DevicesOffer::Unknown,
            }),
            rules::Blocked::NoApprovalKey => Self::NoApprovalKey,
            rules::Blocked::Busy => Self::Busy,
            rules::Blocked::RefreshNeedsCheck => Self::RefreshNeedsCheck,
            rules::Blocked::Unsettled => Self::Unsettled,
        }
    }
}

impl From<&rules::Peer> for DevicesPeer {
    fn from(peer: &rules::Peer) -> Self {
        Self {
            fingerprint: peer.fingerprint.as_str().to_owned(),
            name: peer.name.clone(),
            duplicate_name: peer.duplicate_name,
        }
    }
}

impl From<rules::Outcome> for DevicesResult {
    fn from(outcome: rules::Outcome) -> Self {
        match outcome {
            rules::Outcome::Confirmed => Self::Confirmed,
            rules::Outcome::Cancelled => Self::Cancelled,
            rules::Outcome::Unknown => Self::Unknown,
            rules::Outcome::NotSent(reason) => Self::NotSent(match reason {
                rules::NotSent::Superseded => DevicesNotSent::Superseded,
                rules::NotSent::InvalidName => DevicesNotSent::InvalidName,
                rules::NotSent::Clock => DevicesNotSent::Clock,
                rules::NotSent::Signature => DevicesNotSent::Signature,
                rules::NotSent::SigningFailed => DevicesNotSent::SigningFailed,
                rules::NotSent::Transport => DevicesNotSent::Transport,
                rules::NotSent::Unsettled => DevicesNotSent::Unsettled,
            }),
            rules::Outcome::Refused(reason) => Self::Refused(match reason {
                rules::Refusal::ApprovalRequired => DevicesRefusal::ApprovalRequired,
                rules::Refusal::InvalidApproval => DevicesRefusal::InvalidApproval,
                rules::Refusal::Unavailable => DevicesRefusal::Unavailable,
                rules::Refusal::NotExposed => DevicesRefusal::NotExposed,
                rules::Refusal::BadRequest => DevicesRefusal::BadRequest,
                rules::Refusal::PairingChanged => DevicesRefusal::PairingChanged,
            }),
        }
    }
}

fn outcome(result: &Recorded, naming: &devices_page::Naming<'_>) -> DevicesOutcome {
    let action = match &result.action {
        Action::Rename => DevicesAction::Rename,
        Action::Unpair { target, check } => DevicesAction::Unpair {
            target: (&target.peer).into(),
            check: *check,
        },
        Action::Introduce { left, right } => DevicesAction::Introduce {
            left: (&left.peer).into(),
            right: (&right.peer).into(),
        },
    };
    DevicesOutcome {
        computer: (&result.computer).into(),
        action,
        name: result.name.clone(),
        result: result.outcome.into(),
        text: devices_page::outcome(
            &result.action,
            result.name.as_deref(),
            result.outcome,
            naming,
        ),
    }
}

fn blocked(view: &rules::View<'_>, matches: impl Fn(&Action) -> bool) -> Option<DevicesBlocked> {
    view.controls
        .iter()
        .find(|control| matches(&control.action))?
        .key
        .err()
        .map(Into::into)
}

fn section(
    shared: devices_page::Section,
    view: &rules::View<'_>,
    mut handle: impl FnMut(ActionKey) -> Option<u64>,
) -> DevicesSection {
    let mut button = |button: Option<devices_page::Button>| {
        button.map(|button| DevicesButton {
            label: button.label,
            handle: button.key.and_then(&mut handle),
        })
    };
    let rename = shared.rename.map(|rename| DevicesRename {
        label: rename.label,
        main: rename.main,
        name: rename.name,
        no_name: rename.no_name,
        button: button(rename.button),
        why: rename.why,
        blocked: blocked(view, |action| *action == Action::Rename),
        ask: rename.ask,
        text: rename.text,
        save: rename.save,
        cancel: rename.cancel,
    });
    let rows = shared.rows.into_iter().zip(view.page.into_iter().flat_map(|page| &page.devices)).map(|(row, device)| {
        let blocked = blocked(view, |action| {
            matches!(action, Action::Unpair { target, .. } if target.peer.fingerprint.as_str() == row.id)
        });
        DevicesRow {
            fingerprint: row.id, duplicate_name: device.paired.peer.duplicate_name,
            icon: match row.icon {
                devices_page::Icon::Computer => DevicesIcon::Computer,
                devices_page::Icon::Phone => DevicesIcon::Phone,
                devices_page::Icon::Unknown => DevicesIcon::Unknown,
            },
            name: row.name, details: row.details, button: button(row.button), why: row.why, blocked,
        }
    }).collect();
    let links = shared.links.into_iter().map(|link| {
        let blocked = blocked(view, |action| {
            matches!(action, Action::Introduce { left, right }
                if left.peer.fingerprint.as_str() == link.id.0 && right.peer.fingerprint.as_str() == link.id.1)
        });
        DevicesLink { left: link.id.0, right: link.id.1, text: link.text, button: button(link.button), why: link.why, blocked }
    }).collect();
    DevicesSection {
        title: shared.title,
        rename,
        rows,
        links,
        lines: shared.lines,
    }
}

pub(super) fn show(
    page: &mut Opened,
    slot_busy: bool,
    sequence: &mut Sequence,
    facts: &Facts,
    out: &mut Orders,
) {
    let busy = slot_busy || page.confirmation.is_some() || page.sign.is_some();
    let mut view = page.engine.as_ref().map_or_else(
        || rules::View {
            reading: false,
            status: rules::PageStatus::Waiting(page.waiting),
            page: None,
            controls: Vec::new(),
        },
        |engine| engine.machine.view(),
    );
    if view.status == rules::PageStatus::Unsupported
        && page.waiting != rules::Blocked::MissingOperation
    {
        view.status = rules::PageStatus::Waiting(page.waiting);
    }
    if slot_busy {
        for control in &mut view.controls {
            if control.key.is_ok() {
                control.key = Err(rules::Blocked::Busy);
            }
        }
    }
    let known = |id: &str| {
        let mut matches = facts
            .computers
            .iter()
            .filter(|computer| fingerprint(computer) == Some(id));
        let computer = matches.next()?;
        matches
            .next()
            .is_none()
            .then(|| computer.name.name.to_string())
    };
    let naming = devices_page::Naming {
        language: facts.language,
        computer: facts
            .computer_with_key(&page.computer)
            .map_or("", |computer| &computer.name.name),
        known: &known,
    };
    let mut old = std::mem::take(&mut page.actions);
    let handle = |key| {
        let control = view
            .controls
            .iter()
            .find(|control| control.key == Ok(key))?;
        let action = old
            .iter()
            .position(|action| action.key == key)
            .map(|index| old.swap_remove(index))
            .unwrap_or_else(|| Visible {
                handle: sequence.next(),
                key,
                kind: Kind::of(&control.action),
            });
        let handle = action.handle;
        page.actions.push(action);
        Some(handle)
    };
    let section = devices_page::section(&view, &naming)
        .map(|shared| Arc::new(section(shared, &view, handle)));
    let confirmation = page.confirmation.as_ref().and_then(|current| {
        let Action::Unpair { target, check } = &current.action else {
            return None;
        };
        let question = devices_page::question(&current.action, &naming)?;
        Some(DevicesConfirmation {
            handle: current.handle,
            computer: (&current.computer).into(),
            target: (&target.peer).into(),
            check: *check,
            title: question.title,
            texts: question.texts,
            yes: question.yes,
            no: question.no,
        })
    });
    let shown = ComputerDevicesPage {
        computer: page.computer.clone(),
        status: view.status.into(),
        section,
        approval_key: facts
            .approval_keys
            .get(&page.computer)
            .and_then(|view| view.ask_again)
            .map(|ask| {
                Arc::new(super::ApprovalKeyCard {
                    can_press: ask.can_press,
                    is_under_way: ask.is_under_way,
                    words: approval_words::standing::on_its_page(
                        &ask,
                        naming.computer,
                        approval_words::Device::AndroidPhone,
                        facts.language,
                    ),
                })
            }),
        busy,
        confirmation,
        outcome: page
            .engine
            .as_ref()
            .and_then(|engine| engine.outcome.as_ref())
            .map(|result| outcome(result, &naming)),
    };
    if page.shown.as_ref() != Some(&shown) {
        page.shown = Some(shown.clone());
        out.push(Order::Shows(page.number, shown));
    }
}
