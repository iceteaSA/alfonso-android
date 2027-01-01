//! A computer and a Fonso for a test that makes its facts by hand.

use std::sync::Arc;

use phone_approval::{NotHere, SigningHere};
use phone_link::ComputerId;
use phone_views::{ChatOf, ComputerKey, ComputerName, Face, FonsoId, Reach, WhereNow};
use phone_wire::operations::OPERATIONS;

use crate::events::Session;
use crate::facts::{Computer, Fonso, Offers};

/// The key of a computer, as [`run`](super::run) has it for its three, which are 1, 2 and 3.
pub(super) fn key(number: u32) -> ComputerKey {
    format!("{number:064x}").into()
}

/// What its vault and its machine are called. The real name of a vault is a digest, and here both are the end of the key.
pub(super) fn vault(key: &ComputerKey) -> Option<Arc<str>> {
    Some(format!("fed-computer:{}", &key.as_str()[32..]).into())
}

pub(super) fn machine(key: &ComputerKey) -> Option<Arc<str>> {
    Some(key.as_str()[32..].into())
}

/// A computer in this session. It offers everything, and it's silent without one. The phone can't sign for it, and nothing else about it
/// is known but its names: [`vault`](Computer::vault) and [`machine`](Computer::machine) are those of the same computer in the toy world.
///
/// **Take this for every computer that a test makes,** and name only what is another thing there. Then the next fact that computers get
/// doesn't touch the test:
///
/// ```
/// use phone_feature::world::computer;
/// use phone_feature::{Computer, Offers};
///
/// let starts = Computer { offers: Offers::default(), ..computer(1, "studio", Some(5)) };
/// assert_eq!(starts.session, Some(5));
/// ```
pub fn computer(number: u32, name: &str, session: Option<Session>) -> Computer {
    let key = key(number);
    let all = OPERATIONS.iter();
    let all = all.map(|(service, operation, _)| (*service, *operation));
    Computer {
        id: ComputerId(number),
        name: Arc::new(ComputerName {
            name: name.into(),
            mark: None,
        }),
        vault: vault(&key),
        machine: machine(&key),
        session,
        reach: match session {
            Some(_) => Reach::Answering,
            None => Reach::silent(None),
        },
        offers: Offers::new(all, true),
        reviews_presence: false,
        extras: Default::default(),
        marks_presence: false,
        words_presence: false,
        signing: SigningHere::Not(NotHere::Preparing),
        session_proven: false,
        tap_key: None,
        signs_at_vault: SigningHere::Not(NotHere::Preparing),
        vault_held: false,
        clock_ahead: None,
        key,
    }
}

/// A Fonso with this name, on this computer if there is one. Nothing else about it is known. For a test it's what [`computer`] is.
pub fn fonso(id: impl Into<FonsoId>, name: &str, on: Option<ComputerId>) -> Fonso {
    Fonso {
        id: id.into(),
        name: Some(name.into()),
        name_at_home: Some(name.into()),
        face: Face::default(),
        on,
        now: WhereNow::default(),
        chat: ChatOf::Unknown,
        project: None,
        project_id: None,
        leads: false,
        row: None,
        pause: None,
        next_model: None,
        model_change: None,
    }
}
