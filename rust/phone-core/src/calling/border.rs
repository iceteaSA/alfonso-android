//! What goes between the core and Kotlin for a call.

use std::fmt;

use phone_call::{
    CameraId, CameraPage, CameraTrouble, CloseId, Doing, Hindrance, Kind, Lens, Message, Said,
    SayId, Sdp, Side, State,
};
use phone_feature::causes::Trouble;
use phone_views::{ApprovalKey, ComputerKey, Face, FonsoId, Millis};

/// The number of a call: 128 random bits in two halves. **The app draws it anew for each tap on the phone,** "Try again" included, from a
/// source that nobody can guess. A computer refuses a second call under an old number for ever.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallNumber {
    /// The higher half.
    pub high: u64,
    /// The lower half.
    pub low: u64,
}

impl From<CallNumber> for phone_call::CallNumber {
    fn from(number: CallNumber) -> Self {
        Self(u128::from(number.high) << 64 | u128::from(number.low))
    }
}

impl From<phone_call::CallNumber> for CallNumber {
    fn from(number: phone_call::CallNumber) -> Self {
        let half = |bits: u128| u64::try_from(bits & u128::from(u64::MAX)).expect("64 bits");
        Self {
            high: half(number.0 >> 64),
            low: half(number.0),
        }
    }
}

/// What the person does about a call. Each one gets a reply at once, and what comes of it stands in [`View::Calls`](crate::View::Calls).
#[derive(Clone, PartialEq, Eq)]
pub enum OnCall {
    /// The person has tapped the phone beside this Fonso's name, or "Try again". The number is a new one.
    ///
    /// A recording stops only when Android is to prepare the call. The recorded part is still available in the chat's input area.
    /// [`Refused::NotNow`](crate::Refused::NotNow) while another call is there or the phone is leaving its account.
    ///
    /// Only the route is looked up first. If it goes to a provider that the person hasn't agreed to yet, [`CallsFacts::asks`] has the
    /// question, and only [`Agree`](Self::Agree) with the same number and provider lets the call go on.
    Begin {
        /// Whom the person calls.
        fonso: FonsoId,
        /// The current locale from Android, kept out of logs.
        language: Option<String>,
    },
    /// "Agree and call", in the answer to [`CallsFacts::asks`], with [`CallConsent::provider`] as the person has read it. A second one, and
    /// one to a question that is over or about another provider, does nothing. The computer's setting is looked at once more then: if it
    /// leads to yet another provider, the next question comes under the same number.
    Agree(String),
    /// "Not now", with [`CallConsent::provider`] as the person has read it. Like [`Agree`](Self::Agree) it only answers this very question.
    Decline(String),
    /// Leaving the page while only the provider is being checked. This does not end a call that goes on, but no question comes up for it.
    NotNow,
    /// "End call".
    HangUp,
    /// The person has switched the microphone off or on. It counts from the first sound on when the call is still connecting.
    Mute(bool),
    /// The person wants to go on with a call that is on hold.
    Resume,
    /// The person has switched the camera on or off. **Ask Android for the permission before this:** a camera has ten seconds to start.
    Camera(bool),
    /// Turn to the other camera.
    TurnCamera,
    /// The person has closed the page of a call that is over.
    Close,
}

impl fmt::Debug for OnCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Begin { .. } => f.write_str("Begin(..)"),
            Self::Agree(who) => f.debug_tuple("Agree").field(who).finish(),
            Self::Decline(who) => f.debug_tuple("Decline").field(who).finish(),
            Self::NotNow => f.write_str("NotNow"),
            Self::HangUp => f.write_str("HangUp"),
            Self::Mute(muted) => f.debug_tuple("Mute").field(muted).finish(),
            Self::Resume => f.write_str("Resume"),
            Self::Camera(on) => f.debug_tuple("Camera").field(on).finish(),
            Self::TurnCamera => f.write_str("TurnCamera"),
            Self::Close => f.write_str("Close"),
        }
    }
}

/// What Android says about a call, with the names of `phone_call`'s events. It gets no reply, and **what one core hasn't heard is never
/// given to the next one:** the call has ended with its core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallReport {
    /// Whether the page of the call is on the screen, and not only the app. The camera ends when it isn't. Until it's said, it isn't.
    Shown(bool),
    /// Android has the call, the service in the foreground runs, and the microphone is allowed. It answers [`CallOrder::Prepare`].
    Ready(CallNumber),
    /// Android doesn't let the call begin. It answers [`CallOrder::Prepare`].
    NotReady(CallNumber, Hindrance),
    /// The phone's offer, whole, or `None` when it couldn't be made. It answers [`CallOrder::MakeOffer`].
    Offer(CallNumber, Option<Sdp>),
    /// Android has given the sound to this call.
    Active(CallNumber),
    /// Android has put the call on hold.
    OnHold(CallNumber),
    /// The connection to the provider has failed for good.
    Lost(CallNumber),
    /// The microphone or the loudspeaker can't be opened, or has failed for good.
    SoundFailed(CallNumber),
    /// A message of the provider. **Each one exactly once and in its order,** from the first one on: Google's say what a call costs.
    Provider(CallNumber, Message),
    /// The connection is closed, or there was none. It answers [`CallOrder::Close`]. Nothing of the old one may come any more.
    Closed(CloseId),
    /// The channel to Google has taken this message. It answers [`CallOrder::Say`].
    Told(SayId),
    /// This side was heard. Once a second for each side is enough.
    Heard(CallNumber, Side),
    /// The camera runs and gives pictures.
    CameraOn(CameraId),
    /// The camera didn't start, or it has stopped by itself.
    CameraOff(CameraId, CameraTrouble),
    /// The person has silenced the call outside of the app, as in a car, or has taken that back.
    Mute(CallNumber, bool),
    /// The person has hung up in the notification, in a car or on a headset, or Android has ended the call.
    HangUp(CallNumber),
}

/// What Android has to do for a call, with the names of `phone_call`'s actions. Each one comes once, in its order. An order about a call
/// that is over does nothing.
#[derive(Clone, PartialEq, Eq)]
pub enum CallOrder {
    /// Hang up whatever runs, also a call whose number nobody knows any more. **It's the first word of each core,** because the last one
    /// may have ended in the middle of a call: nobody would end that one, and it costs money.
    HangUpAll,
    /// What may leave the phone from now on. Nothing else can let sound or a picture out, and it ends by itself.
    Gate {
        /// For this call and no other one.
        call: Option<CallNumber>,
        /// Sound of the microphone may go out.
        sound: bool,
        /// Pictures of the camera may go out.
        picture: bool,
        /// Not from this moment on, on the clock that runs while the phone sleeps (`elapsedRealtime`).
        until: Millis,
    },
    /// Get Android ready for this call.
    Prepare {
        /// The call.
        call: CallNumber,
        /// Whom the person calls. Its picture is that of its row.
        fonso: FonsoId,
        /// Its name, for the notification, a car and a watch. `None` as long as no computer has named it.
        name: Option<String>,
    },
    /// Make a connection to a provider of this kind, and answer with the phone's offer.
    MakeOffer(CallNumber, Kind),
    /// Close the connection and keep Android's call.
    Close(CallNumber, CloseId),
    /// Say this over Google's channel, behind everything that was given before.
    Say {
        /// The call.
        call: CallNumber,
        /// Its number.
        say: SayId,
        /// The message, as text.
        message: Message,
    },
    /// The provider's answer to the offer.
    Connect(CallNumber, Sdp),
    /// Ask Android for the sound.
    Activate(CallNumber),
    /// Start this camera, in place of the one that runs.
    StartCamera {
        /// The call.
        call: CallNumber,
        /// The number of this start.
        camera: CameraId,
        /// Which one.
        lens: Lens,
    },
    /// Stop the camera and let go of it.
    StopCamera(CallNumber),
    /// The call is over. End everything but the channel for messages, over which Google still says what it has cost.
    Farewell(CallNumber),
    /// The call is over. End everything.
    HangUp(CallNumber),
}

/// Without the name of the Fonso.
impl fmt::Debug for CallOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HangUpAll => f.write_str("HangUpAll"),
            Self::Gate {
                call,
                sound,
                picture,
                until,
            } => write!(f, "Gate({call:?}, {sound}, {picture}, until {until})"),
            Self::Prepare { call, .. } => write!(f, "Prepare({call:?})"),
            Self::MakeOffer(call, kind) => write!(f, "MakeOffer({call:?}, {kind:?})"),
            Self::Close(call, close) => write!(f, "Close({call:?}, {close:?})"),
            Self::Say { call, say, message } => write!(f, "Say({call:?}, {say:?}, {message:?})"),
            Self::Connect(call, answer) => write!(f, "Connect({call:?}, {answer:?})"),
            Self::Activate(call) => write!(f, "Activate({call:?})"),
            Self::StartCamera { call, camera, lens } => {
                write!(f, "StartCamera({call:?}, {camera:?}, {lens:?})")
            }
            Self::StopCamera(call) => write!(f, "StopCamera({call:?})"),
            Self::Farewell(call) => write!(f, "Farewell({call:?})"),
            Self::HangUp(call) => write!(f, "HangUp({call:?})"),
        }
    }
}

/// The content of [`View::Calls`](crate::View::Calls).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CallsFacts {
    /// The call that is being made or runs, or the last one as long as its page stays. Every page can show the way back to it.
    pub call: Option<CallPage>,
    /// The question after the computer has chosen a supported provider, but before any media or chat preparation. It goes away by itself
    /// when the call couldn't begin any more or the app isn't in front.
    pub asks: Option<CallConsent>,
    /// The phone stands beside the names of these Fonsos. There's none while a call is there.
    pub can_be_called: Vec<FonsoId>,
}

/// The privacy notice before the first call with a provider. Its agreement is kept for the current text, provider, phone and account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallConsent {
    /// The call that it's about, with the number of its [`OnCall::Begin`]. The answer needs the same.
    pub call: CallNumber,
    /// Whom the person calls.
    pub fonso: FonsoId,
    /// The company that would hear the call, by its name. The answer needs the same.
    pub provider: String,
    /// This provider can also receive what is new in the chat and on the board during the call. The notice has a sentence about it.
    pub gets_updates: bool,
}

/// The page of a call, which is also what a bar over the other pages and Android's notification show.
#[derive(Clone, PartialEq)]
pub struct CallPage {
    /// The call.
    pub call: CallNumber,
    /// With whom it is.
    pub fonso: FonsoId,
    /// The name that the Fonso had when the call began, if it had one.
    pub name: Option<String>,
    /// The computer that it goes over. `None` when that one isn't paired any more.
    pub computer: Option<ComputerKey>,
    /// The approval that lifts a spending limit the call ended at, in the form that opens its page (`Kind::Open` with
    /// `OpenPage::Approval`). It is `Some` only when the service named a usable card for it and the call's computer is still
    /// paired, because a card is asked for at the computer of the call and only that computer can take its answer.
    pub card: Option<ApprovalKey>,
    /// What Voice and Media says about the failure in the app's current language.
    pub trouble: Option<Trouble>,
    /// How far it is.
    pub state: State,
    /// The Fonso's creature as the page shows it: in the large size for this page once it is drawn, and a smaller finished
    /// picture of the same creature until then, so nothing is empty meanwhile. It has the Fonso's own mood, and `file` is
    /// `None` only when there is no picture of it on the phone yet. It is a plain file to draw or animate like the smaller
    /// ones; how the page moves the creature stays the page's own.
    pub face: Face,
    /// The person has switched the microphone off.
    pub is_muted: bool,
    /// Android has put it on hold. The page offers to go on with it.
    pub is_on_hold: bool,
    /// The camera.
    pub camera: CameraPage,
    /// What was said last. **It stays in memory:** no file, no record and no state that Android saves may have it.
    pub said: Option<Said>,
    /// What the computer does for the call, or has done last.
    pub doing: Option<Doing>,
    /// The connection to the provider is being made again, and nobody hears the person meanwhile.
    pub is_connecting_again: bool,
    /// The call is over, and this page goes away by itself in a moment.
    pub closes_by_itself: bool,
    /// The call is over, and "Try again" helps. It's a new call with a new number.
    pub can_try_again: bool,
}

/// Without the name and the words.
impl fmt::Debug for CallPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CallPage({:?}, {:?})", self.call, self.state)
    }
}
