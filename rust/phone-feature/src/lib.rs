//! What a page of its own is to the core of the app: the trait [`Feature`], its events and orders, and the facts that everybody
//! shares.
//!
//! The core knows no feature by its name. It holds a box of them, hands each one what is for it, and does what it orders. **Whoever
//! writes a feature begins with the `README.md` of this crate.** It says what to write and in which files, with a small feature as
//! the example.
//!
//! | In | Is |
//! |---|---|
//! | `feature` | the trait, and what a feature may rely on |
//! | `android` | Android's own pages: a passkey, a new file, a chosen file |
//! | `waits` | the rows of a feature in the bell |
//! | `events` | what it hears, and what it can order |
//! | `facts` | the computers and the Fonsos, as the core knows them |
//! | `owed` | small things that a computer only has to hear some time |
//! | `told` | the few things that one feature knows and the whole app needs |
//! | `numbers` | a helper for crates with ids of their own |
//! | `random` | numbers that nobody can guess and that never come twice |
//! | `boxed` | how the core holds features without their types |
//! | [`world`] | a toy world that tries a feature out, for tests |

mod android;
mod boxed;
pub mod causes;
mod events;
mod facts;
mod feature;
mod hires;
mod numbers;
mod owed;
mod random;
mod told;
mod typed;
mod waits;
#[cfg(feature = "world")]
pub mod world;

#[doc(hidden)]
pub use android::AndroidKind;
pub use android::{AndroidEnd, AskAndroid, PasskeyGave, WipedBytes};
pub use boxed::{Boxed, Parcel};
pub use events::{
    Call, Change, CheckFor, Checked, DepositSecret, Event, ExpectedQuestions, Failure, Fetched,
    Found, GoTo, Key, LONGEST_CHECK, Lane, NoCheck, Number, Order, PageNumber, Place, Said,
    Sentence, Session, SignEnd, SpokenField, Tap, TapEnd, TapGrant,
};
pub use facts::{
    Computer, Creature, Facts, Fonso, KeyLabels, ModelChangeState, NextModel, NotHere, Offer,
    Offered, Offers, OpenReview, OpenWork, Portrait, PortraitSize, Removable, SavedLabels,
    ServiceRules, SigningHere, StandIn, Whose,
};
pub use feature::{Dispatch, Feature, MessageWords};
pub use hires::OpenHire;
#[doc(hidden)]
pub use hires::OpenHires;
pub use numbers::Numbers;
pub use owed::{NotOwed, OwedThere, REFUSALS_KEPT, SawNotices, is_about_a_notice, may_be_ordered};
pub use phone_changes::{
    AllRead, HowRead, MayUse, MuteScope, MuteTime, OpenReset, OpenResets, Owed, ResetState,
    SavedReset,
};
/// What a hire is made of, and how it stands.
pub use phone_hiring::{Heard, HireFacts, HireNow, HireRequest, Stage, Standing};
pub use phone_link::{ComputerId, Patience};
/// The question for a passkey.
pub use phone_recovery::{AskPasskey, Which};
/// The open room, and what it's made of.
pub use phone_rooms::{OpenRoom, PendingChange, RoomMember, RoomPending, Rsvp};
/// The types that the facts and the orders are made of.
pub use phone_views::{
    BoardTrouble, ChatOf, ComputerKey, ComputerName, Doing, Face, FonsoId, Millis, Now, Older,
    OnTheWay, QuestionId, Reach, RoomId, WhereNow, WorkKey,
};
pub use phone_wire::FleetRow;
pub use random::Random;
pub use told::{AllTold, PersonaDetails, Technical, Told, ToldKind};
pub use typed::Typed;
pub use waits::Waits;
