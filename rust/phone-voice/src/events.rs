//! What goes in and what comes out.

use std::fmt;

use chat_outbox::{ComputerId, FonsoId, Outcome, Standing};
use serde::{Deserialize, Serialize};
use speech_hints::Context;
use upload_pieces::Piece;

use crate::failure::Failure;

macro_rules! name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Takes the name as it is.
            pub fn new(name: impl Into<String>) -> Self {
                Self(name.into())
            }

            /// The name as text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

name! {
    /// A recording, and the name of its file in the app's folder. A new UUID for each one fits.
    RecordingId
}

name! {
    /// A field that spoken words can go into, as the app names it: the message field of a Fonso or a room, the answer to a
    /// question, a note. It stays the same when the Fonso moves to another computer.
    Field
}

/// A call to a computer, from [`Action::Call`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// A write, from [`Action::Write`] to [`Event::Stored`] or [`Event::NotStored`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WriteId(pub(crate) u64);

/// Something that has happened.
///
/// An event about something that is over changes nothing. Nothing else than the events for it ends a recording: a page that
/// is drawn anew or a message that is just being sent doesn't.
#[derive(Debug)]
pub enum Event {
    /// The person holds the button, or has chosen its action with TalkBack. The microphone may be used, and no call is on.
    Begin {
        /// The new recording.
        id: RecordingId,
        /// Where its words go.
        field: Field,
        /// The Fonso whose words help to understand it and whose setting says where speech may go. In a room, the caller
        /// names one of its Fonsos.
        fonso: FonsoId,
        /// The computer where this Fonso is.
        computer: ComputerId,
        /// Spelling clues for the exact field being recorded into, used only in this process.
        hints: Option<Context>,
    },
    /// Begin on a form whose snapshot can be older than the recording. Keep the finished text for replay and keep the original home.
    BeginRetained {
        /// The new recording.
        id: RecordingId,
        /// The field that owns it until the form ends.
        field: Field,
        /// The Fonso whose word list helps to understand it.
        fonso: FonsoId,
        /// Where the recording began and whose settings it follows.
        computer: ComputerId,
    },
    /// The microphone couldn't begin, and there is nothing in the file.
    NoMicrophone(RecordingId),
    /// The finger has let go on the button, or the person has tapped "Stop". Also after ten minutes, while the finger is on the button.
    LetGo(RecordingId),
    /// Something came in between: a call, a sheet, another app that wants the microphone, a full storage, or the app has left
    /// the screen.
    CutOff(RecordingId),
    /// The person doesn't want it: the finger has let go away from the button, or they have tapped "Cancel" or "Discard".
    Discard(RecordingId),
    /// The person has tapped "Use it" or "Try again".
    Use(RecordingId),

    /// The answer to [`Action::Measure`].
    Measured {
        /// The recording.
        id: RecordingId,
        /// All bytes of its file, with the header.
        bytes: u64,
        /// The SHA-256 of these bytes: 64 hex digits.
        sha256: String,
    },
    /// The recording's file can't be read, or it's shorter than it was.
    NotReadable(RecordingId),

    /// The answer to [`Action::Insert`]: the words stand in the field's draft, and the draft is on the storage.
    Placed(RecordingId),
    /// The draft couldn't be stored, so the words don't stand there.
    NotPlaced(RecordingId),
    /// The words of these recordings still stand in this field, and of no others. See [`Spoken::recordings`](crate::Spoken::recordings).
    /// To be said when they have become fewer.
    Holds {
        /// The field.
        field: Field,
        /// The recordings.
        recordings: Vec<RecordingId>,
    },
    /// The outbox has taken the message, the answer or the note that stood in this field.
    Sent(Field),
    /// There is no such field any more, for example because the question was answered on another device.
    FieldGone(Field),
    /// Delete all recordings of these fields together when their form ends.
    FieldsGone(Vec<Field>),
    /// Limit a form's replay history after the feature has been given these transcripts.
    ForgetRetained(Vec<RecordingId>),

    /// A chat was opened, or another page with such a field. Its Fonso's word list is read then.
    Opened {
        /// The Fonso.
        fonso: FonsoId,
        /// The computer where it is.
        computer: ComputerId,
    },
    /// The Fonso is on this computer now. To be said when it has moved.
    Lives {
        /// The Fonso.
        fonso: FonsoId,
        /// Its computer.
        computer: ComputerId,
    },
    /// Whether a computer can be reached. [`Standing::Here`] is to be said for each new session, also when there was one
    /// before. A computer that was never mentioned counts as [`Standing::Away`].
    Computer(ComputerId, Standing),
    /// How the pieces of a recording go in the session with this computer. It counts until the next
    /// [`Computer`](Self::Computer). Without it they go as they are.
    Carries {
        /// The computer.
        computer: ComputerId,
        /// The most bytes of a piece that goes as it is. `None` when the computer takes them only as a text in the JSON.
        max_bytes: Option<u64>,
    },

    /// This call leaves just now. The time that a piece needs is counted from here. Without this it's counted from
    /// [`Action::Call`], and a piece that has waited behind other calls would look slow.
    Leaves(CallId),
    /// A call has ended.
    Ended(CallId, Outcome),
    /// The write is on the storage, whole.
    Stored(WriteId),
    /// The write has failed, and nothing of it is on the storage.
    NotStored(WriteId),
    /// Nothing but the time. To be sent when [`Voice::wake_at`](crate::Voice::wake_at) has come, and only when no other
    /// event waits.
    Tick,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Begin to record into the file of this name. The app writes the first line about it at the same time and not before:
    /// if it ends before the line is there, less was said than what counts as a recording.
    Record(RecordingId),
    /// The microphone goes off, if it's still on. Nothing more comes into this file.
    Stop(RecordingId),
    /// Nothing is recorded, and nothing has changed. If the recorder has begun already, it has to end and to delete its file.
    NotBegun {
        /// The recording that the person wanted.
        id: RecordingId,
        /// Its field.
        field: Field,
        /// Why.
        why: NotBegun,
    },
    /// Put the header of this file right, read the file once, and answer with [`Event::Measured`] or [`Event::NotReadable`].
    Measure(RecordingId),
    /// Delete this file. One that is gone already is fine.
    Delete {
        /// The recording.
        id: RecordingId,
        /// Why nobody needs it any more.
        why: Gone,
    },
    /// Store this, whole or not at all, and answer with [`Event::Stored`] or [`Event::NotStored`].
    Write(Write),
    /// Send this to the computer, once, with a deadline of 30 seconds, and answer with [`Event::Ended`].
    Call(Call),
    /// Ask once in the current session if the computer may offer it. Nothing waits for the answer, so don't report it back.
    Query {
        /// The computer.
        computer: ComputerId,
        /// The service to ask.
        service: &'static str,
        /// The operation to call.
        operation: &'static str,
        /// The JSON parameters.
        params: String,
    },
    /// Put these words into the draft of this field, with [`Spoken::insert`](crate::Spoken::insert): where the cursor is when
    /// the field is on the screen, and otherwise at the end. Store the draft together with its [`Spoken`](crate::Spoken), and
    /// answer with [`Event::Placed`]. **If its [`Spoken`](crate::Spoken) names the recording already, the words are there,**
    /// and only the answer was missing.
    Insert {
        /// The recording.
        id: RecordingId,
        /// The field.
        field: Field,
        /// The words, without the blanks around them.
        text: String,
    },
    /// [`Voice::strip`](crate::Voice::strip) has something else to say about this field, or nothing any more.
    Strip(Field),
}

/// Why nothing is recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotBegun {
    /// The microphone is used by this recording, in another field.
    Records(RecordingId),
    /// A strip stands in this field for this recording. What was said there isn't thrown away for a new one, so the person
    /// decides about it first.
    StripStands(RecordingId),
    /// There is a recording with this id already.
    IdInUse,
}

/// Why nobody needs a file any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gone {
    /// Its words were sent.
    Sent,
    /// Its words were deleted from the field.
    Deleted,
    /// The person has thrown it away.
    Discarded,
    /// It has less than half a second.
    TooShort,
    /// The microphone hasn't begun.
    NothingRecorded,
    /// It's 24 hours old.
    TooOld,
    /// The field that its words were for is gone.
    FieldGone,
    /// Nobody knows it: there is a file and no line for it.
    Unknown,
}

/// What stands in place of a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Strip {
    /// It's being recorded. The line that moves and the time belong to this recording alone, so with another id both begin with
    /// nothing.
    Recording {
        /// The recording.
        id: RecordingId,
        /// Since this moment of the steady clock.
        since: chat_outbox::Millis,
    },
    /// It's being turned into text, with "Cancel".
    Working(RecordingId),
    /// The recording has stopped before anybody let go, with "Discard" and "Use it".
    Stopped {
        /// The recording.
        id: RecordingId,
        /// Why.
        why: Stopped,
    },
    /// It couldn't be turned into text, with "Discard" and what [`Failure::offers`] says.
    Failed {
        /// The recording.
        id: RecordingId,
        /// Why.
        failure: Failure,
    },
}

/// Why a recording waits for the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stopped {
    /// Something came in between.
    CutOff,
    /// The app has ended.
    AppEnded,
}

/// One write: all its changes together, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    /// Its number, for [`Event::Stored`] or [`Event::NotStored`].
    pub number: WriteId,
    /// What it changes. Nothing is in it twice.
    pub changes: Vec<Change>,
}

/// One change of a [`Write`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// What is known of a recording, in the place of what was there.
    Keep {
        /// The recording.
        id: RecordingId,
        /// What is kept of it.
        record: Record,
    },
    /// Nothing is kept of this recording any more. Its file goes after this write.
    Forget(RecordingId),
    /// The word list of a Fonso on a computer, in the place of what was there.
    KeepList {
        /// The computer that has said it.
        computer: ComputerId,
        /// The Fonso.
        fonso: FonsoId,
        /// The list.
        record: Record,
    },
    /// This word list isn't needed any more.
    ForgetList {
        /// The computer.
        computer: ComputerId,
        /// The Fonso.
        fonso: FonsoId,
    },
}

/// What is kept of something, in this crate's own form.
#[derive(Clone, PartialEq, Eq)]
pub struct Record(pub(crate) Vec<u8>);

/// Without the bytes, because they can hold what somebody has said.
impl fmt::Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Record")
    }
}

impl Record {
    /// Takes over what was kept, whatever it is.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// What has to be stored.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// A call to a computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// Its number, for [`Event::Ended`].
    pub number: CallId,
    /// The computer it goes to.
    pub computer: ComputerId,
    /// The service on that computer.
    pub service: &'static str,
    /// The service's operation.
    pub operation: &'static str,
    /// The parameters as JSON.
    pub params: String,
    /// The bytes that go along with it.
    pub piece: Option<Piece>,
}

/// Without the parameters, because they can hold the names of a person's projects.
impl fmt::Debug for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Call({:?}, {}", self.number, self.operation)?;
        if let Some(piece) = &self.piece {
            write!(f, ", {} bytes from {}", piece.length, piece.offset)?;
        }
        f.write_str(")")
    }
}

/// What the app finds when it starts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// What was kept of recordings.
    pub recordings: Vec<(RecordingId, Record)>,
    /// What was kept of word lists.
    pub lists: Vec<(ComputerId, FonsoId, Record)>,
    /// Every file in the folder for recordings, with its bytes.
    pub files: Vec<(RecordingId, u64)>,
    /// The recordings whose words stand in a draft, by the [`Spoken`](crate::Spoken) that is stored with it.
    pub in_fields: Vec<RecordingId>,
    /// The recordings whose words have gone with a message, an answer or a note that the storage still knows.
    pub sent: Vec<RecordingId>,
}
