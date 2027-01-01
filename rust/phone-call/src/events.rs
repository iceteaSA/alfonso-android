//! What goes in and what comes out.

use std::fmt;

use crate::gate::Gate;

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// The time on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that never jumps and goes on while the phone sleeps; on Android that is `CLOCK_BOOTTIME`. All waits count on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It only says after a start how old an owed end is.
    pub real: Millis,
}

/// A paired computer. The caller gives out the numbers and never uses one again for another computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComputerId(pub u32);

/// The random number of a call. The caller draws it anew for each tap on the phone, "Try again" included, and **never gives
/// one twice:** a computer refuses a second call under an old number for ever.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallNumber(pub u128);

impl CallNumber {
    /// The `call_id`, as the computer gets it.
    pub fn id(self) -> String {
        format!("phone-call-{:032x}", self.0)
    }
}

/// A question or a change to a computer, from [`Action::Ask`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// A watch, from [`Action::OpenWatch`] to its end. Each opening has a number of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchId(pub(crate) u64);

/// One start of a camera, from [`Action::StartCamera`] to its end. Turning to the other camera is a start of its own. Only this crate gives
/// out numbers; whoever does the action keeps the number and says it in the answer. The same holds for [`CloseId`] and [`SayId`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CameraId(pub u64);

/// One [`Action::Close`], from there to [`Event::Closed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CloseId(pub u64);

/// One [`Action::Post`], from there to [`Event::Posted`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PostId(pub(crate) u64);

/// One [`Action::Say`], from there to [`Event::Told`]. A message that goes again over a new connection has a new number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SayId(pub u64);

/// Whose voices speak. Both kinds of calls are the same for the person, and very different for the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// OpenAI's (`openai_live`). The computer listens in, so the phone carries sound and pictures and nothing else.
    OpenAi,
    /// Google's (`gemini_live`). The phone alone is connected, so it also carries what the voice asks, what it's told, what was
    /// said and what it costs.
    Google,
}

impl Kind {
    /// Whether the computer talks to the provider while the call lasts, so that this one can hear what is new in the chat and on the board.
    /// With Google's voices only the phone is connected.
    pub(crate) fn gets_updates(self) -> bool {
        match self {
            Self::OpenAi => true,
            Self::Google => false,
        }
    }
}

/// What the person has to know and agree to before a call sends their voice away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The call.
    pub call: CallNumber,
    /// The company to which the voice would go, by its name.
    pub provider: String,
    /// It can also receive what is new in the chat and on the board during the call.
    pub gets_updates: bool,
}

/// Where the phone's offer for Google goes: a whole address, which holds the pass to the call. **Whoever has it can take the call
/// over,** so [`Debug`](fmt::Debug) only says how long it is, and it belongs into no log, no file and no text of an error.
#[derive(Clone, PartialEq, Eq)]
pub struct Address(pub String);

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Address({} bytes)", self.0.len())
    }
}

/// Something odd that doesn't end a call. For a log: it holds nothing of what was said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// A message of Google that can't be read at all. It counts as if it had held words of the person.
    Unreadable,
    /// A message of Google about another call than this one. Nothing in it counts.
    AnotherInteraction,
    /// Google has said an error. Its text isn't kept.
    GoogleError,
    /// What Google has said about the cost isn't an object, or is too large for a report. It can't be passed on.
    CostLeftOut,
    /// Google's voice has asked something without a readable id or name, so there's nowhere to send an answer.
    NoWayToAnswer,
    /// The computer wants something said and doesn't number it as agreed, so nobody could tell whether it was said already.
    SayWithoutId,
}

/// WebRTC's description of one side: an offer or an answer. It holds network addresses, so [`Debug`](fmt::Debug) only says how
/// long it is.
#[derive(Clone, PartialEq, Eq)]
pub struct Sdp(pub String);

impl fmt::Debug for Sdp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sdp({} bytes)", self.0.len())
    }
}

/// Something that the provider or a watch has said, or that the phone says to the provider, as it is on the line. It can hold words of the call, so [`Debug`](fmt::Debug) only says
/// how long it is.
#[derive(Clone, PartialEq, Eq)]
pub struct Message(pub Vec<u8>);

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Message({} bytes)", self.0.len())
    }
}

/// The two who talk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The person.
    Person,
    /// The voice that speaks for the Fonso.
    Fonso,
}

/// One of the phone's two cameras.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lens {
    /// The one at the back. A call begins with it.
    Back,
    /// The one beside the screen.
    Front,
}

impl Lens {
    pub(crate) fn other(self) -> Self {
        match self {
            Self::Back => Self::Front,
            Self::Front => Self::Back,
        }
    }
}

/// Why Android doesn't let a call begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hindrance {
    /// The person hasn't allowed the microphone.
    Microphone,
    /// Android itself has refused the call or its service in the foreground.
    System,
}

/// Why there's no picture although the person has tapped the camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraTrouble {
    /// The person hasn't allowed the camera.
    Denied,
    /// It couldn't start, or it has stopped by itself.
    Failed,
}

/// One call to a computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Request {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
    pub(crate) without_language: Option<String>,
}

impl Request {
    /// Only a token that carries a language needs a session that advertised support for it.
    pub fn has_language(&self) -> bool {
        self.without_language.is_some()
    }

    /// Keeps the old request shape when the target session's catalog does not support a language.
    pub fn omit_language(&mut self) {
        if let Some(params) = self.without_language.take() {
            self.params = params;
        }
    }
}

/// Without the parameters, which can hold network addresses.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            service, operation, ..
        } = self;
        write!(
            f,
            "Request({service} {operation}, {} bytes)",
            self.params.len()
        )
    }
}

/// A checked language that can be sent with a token, without the phone's region.
#[derive(Clone, PartialEq, Eq)]
pub struct Language(pub(crate) String);

impl Language {
    /// Reads the single locale that Android selected for the call.
    pub fn from_locale(tag: &str) -> Option<Self> {
        crate::wire::language(tag).map(Self)
    }
}

impl fmt::Debug for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Language(..)")
    }
}

/// How an [`Action::Ask`] goes to the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum How {
    /// As a question. It can be given up with [`Action::Forget`].
    Question,
    /// As a change, beside everything else.
    Change,
    /// As a change that goes only after every earlier one with this name has really ended.
    ///
    /// The name is that of the permission of one Fonso. The computer has only one for each, and the newest call takes it. If an
    /// old request arrived after a newer one, the old call would take it back, and the new one would die at its next renewal.
    ChangeInTurn(String),
}

/// How an [`Action::Ask`] has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The service has answered.
    Ran(Answer),
    /// Surely nothing has left the phone, or the service surely hasn't got it. **To be said only when that is certain:** the end
    /// of a call depends on it.
    DidNotRun,
    /// Nobody knows whether it ran. That's also the end of a question whose session has ended.
    Unknown,
    /// It has run, and its answer isn't there: it's longer than the phone takes, or it's one that the phone never writes down and that was
    /// lost with the connection. The second is only so for `realtime.tool_call`. Its service gives the same answer again to the same
    /// question under the same `tool_call_id`, so nobody has to be told to try again.
    LeftOut,
}

/// What a service has answered.
#[derive(Clone, PartialEq, Eq)]
pub enum Answer {
    /// The body of the answer, bare or inside `{"result": ...}`.
    Body(Vec<u8>),
    /// A refusal.
    Refused {
        /// The code.
        code: String,
        /// Its `detail` as JSON, if there is one.
        detail: Option<Vec<u8>>,
    },
}

impl fmt::Debug for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ran(answer) => write!(f, "Ran({answer:?})"),
            Self::DidNotRun => f.write_str("DidNotRun"),
            Self::Unknown => f.write_str("Unknown"),
            Self::LeftOut => f.write_str("LeftOut"),
        }
    }
}

/// Without the body, which can hold network addresses.
impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Body(body) => write!(f, "Body({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
        }
    }
}

/// The line of an owed end in the store. Nothing of what was said is in it, and nothing about whom the call was with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndLine {
    /// The call. There's one line for each.
    pub call: CallNumber,
    /// The computer that has to hear of the end.
    pub computer: ComputerId,
    /// What goes along with the end, as JSON. A line whose content can't be read is an owed end all the same.
    pub content: String,
    /// When the line was first written, in Unix milliseconds.
    pub since: Millis,
}

/// Something that has happened.
///
/// An event about a call, a question, a watch or a camera that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// There is a session with this computer, and it's a new one.
    SessionUp(ComputerId),
    /// The session is gone. Its watches are over without a word for each, and what is out still gets its end.
    SessionDown(ComputerId),
    /// The computer isn't paired any more.
    Unpaired(ComputerId),
    /// How far this computer's time of day is ahead of the phone's steady clock, in milliseconds. To be said when it's known and
    /// when it has changed. Without it a pass for Google counts as shorter than it may be.
    Clock(ComputerId, Millis),
    /// Whether this computer offers everything in [`NEEDED_FOR_GOOGLE`](crate::NEEDED_FOR_GOOGLE). To be said as soon as its list
    /// of operations is known, and when that has changed. Until then no call with Google's voices begins.
    CarriesGoogle(ComputerId, bool),

    /// The person has tapped the phone beside a Fonso's name, or "Try again". While another call runs, nothing happens.
    ///
    /// First only the route is asked for, without the Fonso's id. When it goes to a provider that the person has agreed to, everything
    /// else follows. Otherwise [`Calls::needs_consent`](crate::Calls::needs_consent) has the notice.
    Call {
        /// The number of the new call.
        call: CallNumber,
        /// The computer that the Fonso lives on.
        computer: ComputerId,
        /// The Fonso.
        fonso: String,
        /// The person's language, if known.
        language: Option<Language>,
    },
    /// The person has agreed for good that their voice goes to this provider, by the name that the notice has shown. To be said for each
    /// one after the start, and when a new yes is on the storage. It counts from the next call on.
    Agreed(String),
    /// The person agrees to the notice about this provider, for this call. It does nothing when another notice stands there by now.
    AgreeToProvider(CallNumber, String),
    /// Discard this attempt if the person hasn't agreed to anything about it yet. One that goes on doesn't bring up a notice any more.
    DiscardSelection(CallNumber),
    /// The person has tapped "End call", in the app, in the notification or in a car.
    HangUp(CallNumber),
    /// The person has switched the microphone off or on. It counts from the first sound on when the call is still connecting.
    Mute(CallNumber, bool),
    /// The person wants to go on with a call that is on hold.
    Resume(CallNumber),
    /// The person has switched the camera on or off.
    Camera(CallNumber, bool),
    /// The person has tapped the button that turns to the other camera.
    TurnCamera(CallNumber),
    /// Whether the call's page is on the screen. It isn't when the phone is locked, when another app is in front, and when the
    /// person has gone to another page of this app. Until it's said, it isn't.
    Seen(bool),
    /// The person has closed the page of a call that is over or still retrying its route.
    Close(CallNumber),

    /// Android has the call, the service in the foreground runs, and the microphone is allowed. It answers [`Action::Prepare`].
    Ready(CallNumber),
    /// Android doesn't let the call begin. It answers [`Action::Prepare`].
    NotReady(CallNumber, Hindrance),
    /// The phone's offer, whole, with every address in it, or `None` when it couldn't be made. It answers
    /// [`Action::MakeOffer`]. Without the first one of a call there's no call.
    Offer(CallNumber, Option<Sdp>),
    /// Android has given the sound to this call. It answers [`Action::Activate`], and it also comes by itself, as from a button in a
    /// car.
    Active(CallNumber),
    /// Android has put this call on hold, as for an ordinary phone call.
    OnHold(CallNumber),
    /// The connection to the provider has failed for good, or couldn't be made with its answer, or its channel for messages has
    /// closed. One that is only interrupted isn't lost yet. A call with Google's voices then gets a new connection.
    Lost(CallNumber),
    /// The microphone or the loudspeaker can't be opened, or has failed for good. The connection may be there, but a call in
    /// which one side is never heard still costs money.
    SoundFailed(CallNumber),
    /// A message of the provider, in their order, from the first one on. **Each one exactly once:** Google's say what a call costs.
    Provider(CallNumber, Message),
    /// The connection is closed, or there was none. It answers [`Action::Close`]. **What is said about this call before counts for
    /// the old connection, and everything after it for the next one.** So nothing of the old one may come any more.
    Closed(CloseId),
    /// What Google has answered to an offer: the body of an answer with a status from 200 to 299, or `None` for everything else, a
    /// redirect and an answer above 64 KB included.
    Posted(PostId, Option<Message>),
    /// The channel to Google has taken this message. A message that it hasn't taken gets no answer.
    Told(SayId),
    /// This side was heard: the level of its sound was above [`HEARD`](crate::HEARD). Once a second for each side is enough.
    Heard(CallNumber, Side),
    /// The camera runs and gives pictures.
    CameraOn(CameraId),
    /// The camera didn't start, or it has stopped by itself.
    CameraOff(CameraId, CameraTrouble),

    /// A question or a change has ended. **Each [`Action::Ask`] gets exactly one,** unless it was forgotten.
    Ended(AskId, Outcome),
    /// A watch has said something.
    Watched(WatchId, Message),
    /// A watch has ended or wasn't opened, with the code if it was refused.
    WatchEnded(WatchId, Option<String>),

    /// The line of this call is on the storage.
    LineStored(CallNumber),
    /// The line of this call couldn't be written.
    LineNotStored(CallNumber),

    /// Nothing but the time. To be sent when [`Calls::wake_at`](crate::Calls::wake_at) has come, after everything else that waits.
    Tick,
}

impl Event {
    /// The call whose part of Android or whose connection says this.
    pub(crate) fn comes_from(&self) -> Option<CallNumber> {
        match self {
            Self::Ready(call)
            | Self::NotReady(call, _)
            | Self::Offer(call, _)
            | Self::Active(call)
            | Self::OnHold(call)
            | Self::Lost(call)
            | Self::SoundFailed(call)
            | Self::Provider(call, _)
            | Self::Heard(call, _) => Some(*call),
            _ => None,
        }
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// What may leave the phone from now on. One that takes something back stands before everything else, and one that allows
    /// something behind it. Nothing else decides about it, see [`Gate`].
    Gate(Gate),
    /// Get Android ready for this call: the microphone's permission, the service in the foreground, the call itself. Answered
    /// with [`Event::Ready`] or [`Event::NotReady`].
    Prepare(CallNumber),
    /// Make a new connection to a provider of this kind, with a track for the microphone, an empty place for a picture and a
    /// channel for messages, and answer with its [`Event::Offer`]. Nothing leaves the phone by that.
    ///
    /// For Google the place for a picture is send only, with every format in it and VP8 first. The channel that the phone makes is
    /// only there for the offer: **what Google says comes over the first channel with the name `events` that Google itself opens,**
    /// and what the phone says goes there, too.
    MakeOffer(CallNumber, Kind),
    /// Close the connection of this call and keep everything else: Android's call, the service and the sound's way. Answered with
    /// [`Event::Closed`] when it really is closed. A second connection beside it would make Google end the call.
    Close(CallNumber, CloseId),
    /// Send the phone's offer to Google, **once and only to this address:** a POST over HTTPS with `{"offer_sdp": …}` as its JSON,
    /// without following a redirect, without cookies and without any header that names the app or the person. Answered with
    /// [`Event::Posted`].
    Post {
        /// The call.
        call: CallNumber,
        /// Its number.
        post: PostId,
        /// Where it goes.
        address: Address,
        /// The offer.
        offer: Sdp,
    },
    /// Say this over Google's channel, behind everything that was given before. When the channel has no room, it waits there in
    /// its order. Answered with [`Event::Told`] as soon as the channel has taken it.
    Say {
        /// The call.
        call: CallNumber,
        /// Its number.
        say: SayId,
        /// The message, as text.
        message: Message,
    },
    /// The provider's answer to the offer. The connection goes up with it.
    Connect(CallNumber, Sdp),
    /// The call has begun, or the person wants it back from hold: ask Android for the sound. [`Event::Active`] says that it's there,
    /// and nothing goes out before that.
    Activate(CallNumber),
    /// Start this camera, in place of the one that runs. Answered with [`Event::CameraOn`] or [`Event::CameraOff`].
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
    /// The call is over, and only Google's last count is still awaited: end the microphone, the loudspeaker, the camera, the call at
    /// Android and its service, at once. Only the connection stays with its channel for messages, without any sound in either
    /// direction. [`Action::HangUp`] follows after three seconds at most.
    Farewell(CallNumber),
    /// The call is over: close the connection to the provider, the microphone and the camera, and end the call at Android and its
    /// service. **It never waits for a computer.** At a start it also comes for calls of an earlier life of this machine, whose
    /// connection may still be open.
    HangUp(CallNumber),

    /// Ask a computer something, or change something there. Answered with exactly one [`Event::Ended`].
    Ask {
        /// Its number.
        ask: AskId,
        /// The computer.
        computer: ComputerId,
        /// What to call.
        request: Request,
        /// As what it goes.
        how: How,
        /// After this time nobody waits for the answer any more.
        time: Millis,
    },
    /// The answer to this isn't needed any more. Only for a [`How::Question`] and for the choice of a route, which the computer forgets by
    /// itself when no call uses it.
    Forget(AskId),
    /// Open a watch.
    OpenWatch {
        /// Its number.
        watch: WatchId,
        /// The computer.
        computer: ComputerId,
        /// What to call.
        request: Request,
    },
    /// Close a watch.
    CloseWatch(WatchId),

    /// Write this line in place of an older one of the same call, and answer with [`Event::LineStored`] or
    /// [`Event::LineNotStored`]. The token isn't asked for before that.
    StoreLine(EndLine),
    /// Delete the line of this call, after every write that was asked for before.
    DeleteLine(CallNumber),
    /// Something for the log.
    Note(Note),
}
