//! What the caller has to do, and what it brings back.

use std::{fmt, sync::Arc};

use phone_merge::ComputerKey;
use phone_signed::DeleteStatement;

use crate::{
    rows::{SavingId, SheetId},
    seal::ToSeal,
};

/// Which call an end belongs to. A later call has a higher number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// The parameters of a call, as JSON. They go out as they are.
///
/// `Debug` only says how long they are: they can hold a signature, or something sealed.
#[derive(Clone, PartialEq, Eq)]
pub struct Params(pub(crate) Arc<str>);

impl Params {
    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Params {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Params({} bytes)", self.0.len())
    }
}

/// A call of a computer's vault. It's made once and comes back in [`Secrets::ended`](crate::Secrets::ended), once, whatever
/// has become of it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "somebody waits for its end"]
pub struct Call {
    /// For [`Secrets::ended`](crate::Secrets::ended).
    pub id: CallId,
    /// The computer whose vault it is.
    pub computer: ComputerKey,
    /// The operation of the service `claustrum`.
    pub operation: &'static str,
    /// Its parameters.
    pub params: Params,
    /// The vault asks its owner before it answers, and that can take minutes.
    pub asks_person: bool,
}

/// Something to be done, in the order in which it comes out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask this. It changes nothing.
    Ask(Call),
    /// Make this change, **once, and never again by itself.** What has to be sent again comes as another order.
    Change(Call),
    /// Tell this computer's vault the phone's keys once more, and bring the end to
    /// [`Secrets::registered`](crate::Secrets::registered).
    Register(ComputerKey),
    /// Seal what stands in the fields with [`seal`](crate::seal::seal), once, and bring it to
    /// [`Secrets::sealed`](crate::Secrets::sealed).
    Seal(SavingId, Box<ToSeal>),
    /// Overwrite what was typed into the sealed fields, wherever it is.
    Wipe,
    /// Stop a deposit if it hasn't left yet. The call still ends normally if it already left.
    Withdraw(CallId),
    /// Write this down in the place of what was there. It has no secret and no name of one.
    Remember(Vec<u8>),
    /// Ask the person who they are, sign this with [`DeleteStatement::prepare`], and bring the parameters to
    /// [`Secrets::signed`](crate::Secrets::signed).
    Sign(SheetId, Box<DeleteStatement>),
}

/// How a call has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it in place of an answer, with this code.
    Refused(&'a str),
    /// Surely nothing was sent.
    NotSent,
    /// This phone's storage couldn't write down that it goes out, for example because it's full. So nothing was sent.
    NotStored,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// Why there's no signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSigned {
    /// The check of the person didn't complete.
    NotVerified,
    /// This phone can't sign for that vault at the moment, or it's too late.
    CantSign,
}
