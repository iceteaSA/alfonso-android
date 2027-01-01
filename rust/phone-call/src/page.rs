//! What the page of a call shows. The words for the codes are the page's own.

use phone_causes::{Reasons, Trouble, View};

use crate::events::{CallNumber, CameraTrouble, ComputerId, Lens, Millis};
use crate::words::Said;

/// The whole page. It's the same for the bar on top of the other pages and for Android's notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The call.
    pub call: CallNumber,
    /// The computer that it goes over.
    pub computer: ComputerId,
    /// The Fonso.
    pub fonso: String,
    /// How far it is.
    pub state: State,
    /// The person has switched the microphone off.
    pub is_muted: bool,
    /// Android has put it on hold. The page offers to go on with it.
    pub is_on_hold: bool,
    /// The camera.
    pub camera: CameraPage,
    /// What was said last.
    pub said: Option<Said>,
    /// What the computer does, or has done last.
    pub doing: Option<Doing>,
    /// The connection to Google was lost, and it's being made again. Nobody hears the person meanwhile.
    pub is_connecting_again: bool,
    /// The call is over, and this page goes away by itself in a moment. Any other page of a call that is over stays until
    /// [`Event::Close`](crate::Event::Close) or the next call.
    pub closes_by_itself: bool,
    /// The call is over, and "Try again" helps. It's a new call with a new number.
    pub can_try_again: bool,
    /// What Voice and Media said about the failure, to be put into words when shown.
    pub causes: Option<Reasons>,
}

impl Page {
    /// The words for the causes, if they take the place of the page's own.
    pub fn trouble(&self, view: &View<'_>) -> Option<Trouble> {
        let view = View {
            module: phone_wire::services::COLLICULUS,
            ..*view
        };
        self.shown_causes()?.show_known(&view)
    }

    /// Only a general explanation can be replaced. The end of a call keeps its own rules for actions.
    fn shown_causes(&self) -> Option<&Reasons> {
        let State::Over {
            why: Why::CouldNotStart | Why::NotNow | Why::ComputerEnded | Why::SpendLimit { .. },
            ..
        } = self.state
        else {
            return None;
        };
        self.causes.as_ref()
    }

    /// Whether the page of a call that is over goes away by itself. It stays if it says why the call has ended, because nobody can read
    /// that in the moment before it closes.
    pub(crate) fn goes_by_itself(&self) -> bool {
        let State::Over { why, was_running } = &self.state else {
            return false;
        };
        let explains = (self.shown_causes())
            .is_some_and(|causes| causes.has_words(phone_wire::services::COLLICULUS));
        why.closes_by_itself(*was_running) && !explains
    }
}

/// A reason to end the call, and the causes from the same answer when there are any.
pub(crate) struct Failure {
    pub why: Why,
    pub causes: Option<Reasons>,
}

impl From<Why> for Failure {
    fn from(why: Why) -> Self {
        Self { why, causes: None }
    }
}

/// How far a call is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It's being made. Nobody can hear the person yet.
    Connecting,
    /// It runs.
    Running {
        /// Since this moment of the steady clock, so that the page can count the seconds itself.
        since: Millis,
    },
    /// It's over. [`Page::closes_by_itself`] says whether the page stays.
    Over {
        /// Why.
        why: Why,
        /// Whether it had begun. "The call ended: …" and "Couldn't start the call: …" are two sentences.
        was_running: bool,
    },
}

/// The camera, as the page shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraPage {
    /// There's no button: the provider takes no picture on this call, or it hasn't answered yet.
    NotOffered,
    /// It's off, and perhaps the last try has failed.
    Off(Option<CameraTrouble>),
    /// It starts. It doesn't look "on" yet.
    Starting(Lens),
    /// It's on.
    On(Lens),
}

/// What the Fonso's computer does for the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    /// It looks something up for the voice.
    LookingUp,
    /// It has passed something on to the Fonso.
    PassedOn,
}

/// Why a call is over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The person has ended it.
    HungUp,
    /// The computer has ended it and names no reason.
    ComputerEnded,
    /// The computer doesn't know the call any more or doesn't take what is said on it, so nobody there would end or count it.
    ComputerForgot,
    /// The connection to the provider is lost, or the provider has hung up. There's no way back into the same call, or none that
    /// has worked in time.
    ProviderLost,
    /// The microphone or the loudspeaker can't be used, perhaps because another app has it. It's said in every step of a call.
    SoundFailed,
    /// Nobody has said a word for a minute.
    Silence,
    /// It was on hold for a minute.
    OnHoldTooLong,
    /// It has lasted an hour.
    TooLong,
    /// The computer's permission couldn't be renewed.
    PermissionOver,
    /// The computer isn't paired any more.
    Unpaired,

    /// A spending limit is reached.
    SpendLimit {
        /// The approval card about it that the person can approve, if the service named a usable one. A card is asked for at
        /// the computer of the call. Without a usable card the end asks the person for nothing they could open here.
        card: Option<String>,
    },
    /// Spending limits couldn't be checked; no limit was known to have been reached.
    SpendingNotChecked {
        /// Spending Tracker is still adding up earlier spending, rather than not answering.
        unsettled: bool,
    },
    /// CortexKit doesn't trust its list of models any more.
    ModelsWithdrawn,
    /// CortexKit can't check its list of models at the moment.
    ModelsUnchecked,
    /// A setting keeps the person's voice on their own devices.
    VoiceStaysHome,

    /// The person hasn't allowed the microphone.
    MicrophoneDenied,
    /// Android has refused the call.
    AndroidRefused,
    /// The computer isn't connected.
    NoConnection,
    /// This Fonso's voice needs something that the computer doesn't offer yet. CortexKit has to be updated there.
    ComputerTooOld,
    /// The Fonso can't take calls, and trying again changes nothing.
    CannotYet,
    /// The Fonso can't take calls at the moment.
    NotNow,
    /// The Fonso can't take the call in this moment. Another try may work at once.
    NotThisMoment,
    /// The Fonso is moving to another computer.
    Moving,
    /// The phone's storage has failed. A call without a line in it could stay open for ever, so there's none.
    NotStored,
    /// Something else has gone wrong.
    CouldNotStart,
}

impl Why {
    /// Whether "Try again" helps. Each try is a new call with a new number.
    pub fn can_try_again(&self) -> bool {
        !matches!(
            self,
            Self::HungUp
                | Self::Unpaired
                | Self::ModelsWithdrawn
                | Self::VoiceStaysHome
                | Self::MicrophoneDenied
                | Self::ComputerTooOld
                | Self::CannotYet
        )
    }

    /// Whether the page goes away by itself after this end. One that says why a call couldn't start stays, one that gives a reason, and
    /// one that asks for something: to look for the other app that has the microphone. One that only tells what has become of a call
    /// doesn't.
    fn closes_by_itself(&self, was_running: bool) -> bool {
        matches!(self, Self::HungUp)
            || (was_running && self.is_vague() && !matches!(self, Self::SoundFailed))
    }

    /// Whether the computer's answer to the end may still put a better reason in its place.
    pub(crate) fn is_vague(&self) -> bool {
        !matches!(
            self,
            Self::SpendLimit { .. }
                | Self::SpendingNotChecked { .. }
                | Self::ModelsWithdrawn
                | Self::ModelsUnchecked
                | Self::VoiceStaysHome
        )
    }
}
