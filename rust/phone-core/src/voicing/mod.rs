//! Voice messages: from the held button to the words in the field.
//!
//! `phone_voice` decides everything, and there's one [`Voice`] for the life of a core. This module carries between it and the rest of the
//! loop, as `doing` does for the other machines. A voice message is no page: it stands in a field of a chat, a room, a question or a
//! note, so it has only a word about each field, see [`FieldsFacts`](crate::FieldsFacts).
//!
//! | From | To | Rule |
//! |---|---|---|
//! | the person, the recorder | `phone_voice` | as [`OnVoice`]. What an earlier core has heard counts only as far as it still means something |
//! | `phone_voice`: `Record`, `Stop` | Android's recorder | as [`RecorderOrder`], each once and in their order |
//! | `phone_voice`: `Measure` | a thread of its own | when the recorder has closed the file, see [`OnVoice::IsOff`] |
//! | `phone_voice`: `Write`, `Delete` | the storage | through the same queue as the drafts, in the order given |
//! | `phone_voice`: `Call` | the driver, as a change | all of them for one computer in [`Order::VOICE`](phone_changes::Order::VOICE), beside the files of messages |
//! | `phone_voice`: `Query` | the driver, as a look | only in the session that was already there, with no answer needed |
//! | `phone_voice`: `Insert` | an open page of a question or of notes | the page has the words, and it saves them |
//! | the same | the storage | for a draft of a message, and for every field whose page is closed |
//! | the storage: which recordings still have words in a field | `phone_voice`, as `Holds` | after each write of that field |
//! | the storage: a message was begun | `phone_voice`, as `Sent` | |
//! | sessions, lists | `phone_voice` | each new session, and where each Fonso is that a recording is for |
//! | a field that comes on the screen | `phone_voice`, as `Opened` | after everything that its page wants |
//!
//! `places` are the fields and their names. `measuring` puts a file right and reads it. `storing` is the storage's part, and `carrying`
//! the loop's.

mod carrying;
pub(crate) mod measuring;
mod places;
pub(crate) mod storing;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;

use crate::clock::Time;
use chat_outbox::{ComputerId, FonsoId, Millis, Standing};
use phone_question::QuestionId;
use phone_views::ComputerKey;
use phone_voice::{
    Action, Call, CallId, Event, Field as Name, Found, HintContext, Record, RecordingId, Strip,
    Voice,
};

use crate::calls;
use crate::doing::outcome_for_the_outbox;
use crate::driver::{ChangeEnd, FilePiece, NotRun, SessionId};
use crate::kotlin::{CommandId, End, Refused};

pub(crate) use places::Place;
pub use places::WritingField;
use storing::{FoundVoice, Say, VoiceJob};

/// The recorder has so long to say that it's off. After that the file counts as it is.
const RECORDER: Millis = 5_000;
/// When the phone has no room for a thread, a file is measured later.
const MEASURE_AGAIN: Millis = 1_000;

/// What the person does with a voice message, and what the recorder says about it. Each one gets a reply at once, and what comes of it
/// stands in [`View::Fields`](crate::View::Fields).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnVoice {
    /// The person holds the button, or has chosen its action with TalkBack. The app has the microphone's permission, and no call is on.
    ///
    /// With [`End::Done`], the order to record is on its way. [`Refused::Voice`] says why nothing is recorded, and
    /// [`Refused::NotNow`] that the field has no button now.
    Begin {
        /// The new recording, and the name of its file: a new UUID.
        recording: RecordingId,
        /// The field, one of [`FieldsFacts::fields`](crate::FieldsFacts::fields).
        field: WritingField,
        /// Where the cursor is, in UTF-16 units, for a field of a question or a note. `None` for the end. A message has it from the last
        /// [`Kind::Draft`](crate::Kind::Draft), so save that one first.
        cursor: Option<u32>,
    },
    /// The finger has let go on the button, or the person has tapped "Stop". The same after ten minutes with the finger on the button; with
    /// the finger away from it, those end it as [`CutOff`](Self::CutOff). The recorder counts them by the sound. If it says nothing, the
    /// core ends the recording two seconds later, and offers it.
    LetGo(RecordingId),
    /// Something came in between: a call, a sheet, another app that wants the microphone, a full storage, or the app has left the screen.
    CutOff(RecordingId),
    /// The microphone couldn't begin, and nothing is in the file.
    NoMicrophone(RecordingId),
    /// The recorder is off, and the file is closed with everything in it. **To be said for each recording that has begun,** however it
    /// has ended: before that, nobody reads the file.
    IsOff(RecordingId),
    /// The finger has let go away from the button, or the person has tapped "Cancel" or "Discard".
    Discard(RecordingId),
    /// The person has tapped "Use it" or "Try again".
    Use(RecordingId),
}

/// What Android's recorder has to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecorderOrder {
    /// Record into this new file, as WAV with 16,000 samples a second, 16 bits and one channel. The 44 bytes of the header come first,
    /// whatever is in their numbers, and the sound is written while it runs.
    Record {
        /// The recording.
        recording: RecordingId,
        /// Where the file lies. Nobody but the core deletes it.
        file: PathBuf,
    },
    /// The microphone goes off, if it's still on. The answer is [`OnVoice::IsOff`].
    Stop(RecordingId),
}

/// What `phone_voice` hears from elsewhere in the loop.
pub(crate) enum VoiceNews {
    /// The end of a call.
    Ended(CallId, ChangeEnd),
    /// The bytes of a piece leave just now.
    Leaves(CallId),
    /// So many bytes can go along with one call to this computer.
    Carries(ComputerKey, Option<u64>),
    /// The words of this recording stand in the field of an open page, and are on the storage. Or they couldn't be written.
    Placed(RecordingId, bool),
    /// There's no such field any more.
    FieldIsGone(Place),
    /// What has been written of these fields has words of these recordings, and of no others.
    Holds(Fields, Vec<RecordingId>),
}

/// Fields that are written together.
pub(crate) enum Fields {
    Message(phone_store::Field),
    OfQuestion(QuestionId),
    OfDocument(phone_notes::Document),
}

impl Fields {
    fn have(&self, place: &Place) -> bool {
        match (self, place) {
            (Self::Message(its), Place::Message(field)) => its == field,
            (Self::OfQuestion(its), Place::Question(question, _)) => its == question,
            (Self::OfDocument(its), Place::Note(document, _)) => its == document,
            _ => false,
        }
    }
}

/// Something that somebody else has to do.
enum ToDo {
    Job(VoiceJob),
    /// The bytes that go along are named by their place in a file.
    Call(CallId, ComputerKey, calls::Call, Option<FilePiece>),
    Query(SessionId, ComputerKey, calls::Call),
    Measure(measuring::Measure),
    Say(Box<Say>),
    Recorder(RecorderOrder),
    Reply(CommandId, End),
}

/// A paired computer, its session, and whether it has said it doesn't know this phone.
type Seen = Vec<(ComputerKey, Option<SessionId>, bool)>;

pub(crate) struct Voicing {
    voice: Voice,
    /// Where the files lie.
    folder: PathBuf,
    /// The paired computers with their sessions and refusals, as they were told last.
    computers: BTreeMap<ComputerId, (Option<SessionId>, bool)>,
    /// Those that something here is still about and that aren't paired, as they were told.
    unpaired: BTreeSet<ComputerId>,
    /// The recording of each piece that is out.
    pieces: BTreeMap<CallId, RecordingId>,
    /// The commands that begin a recording, until it's decided whether it begins.
    begins: BTreeMap<RecordingId, CommandId>,
    /// Where the words of a recording go in a field of a question or a note. After a start of the app nobody knows it any more, and they
    /// go to the end.
    cursors: BTreeMap<RecordingId, u32>,
    /// The recordings of this core whose file the recorder still has. With the moment after which nobody waits for it any more, once it
    /// has been told to stop.
    recorder: BTreeMap<RecordingId, Option<Millis>>,
    /// Files that have to be measured, not before these moments. One that the recorder still has waits for that, too.
    to_measure: BTreeMap<RecordingId, Millis>,
    /// Whose word lists were asked for because a field for them is on the screen.
    opened: BTreeSet<(FonsoId, ComputerId)>,
    /// Durable transcripts already handed to a feature in this core. No acknowledgment is made about Android's snapshot.
    delivered: BTreeSet<RecordingId>,
    swept_forms: bool,
    list: VecDeque<ToDo>,
    now: Time,
}

impl Voicing {
    /// Goes on where the last core was. `in_notes` are the recordings whose words stand in notes: first those in drafts, and then those
    /// that were sent.
    pub fn start(
        found: FoundVoice,
        in_notes: (Vec<RecordingId>, Vec<RecordingId>),
        folder: PathBuf,
        now: Time,
    ) -> Self {
        let kept = found.kept;
        let recordings = kept.recordings.into_iter();
        let lists = kept.lists.into_iter().map(|(computer, fonso, record)| {
            let computer = ComputerId::new(computer.as_str());
            let fonso = FonsoId::new(fonso.as_str());
            (computer, fonso, Record::new(record))
        });
        let in_messages = kept.in_messages.into_iter().flat_map(|(_, ids)| ids);
        let found = Found {
            recordings: recordings
                .map(|(id, record)| (id, Record::new(record)))
                .collect(),
            lists: lists.collect(),
            files: found.files,
            in_fields: kept.in_fields.into_iter().chain(in_notes.0).collect(),
            sent: in_messages.chain(in_notes.1).collect(),
        };
        Self {
            voice: Voice::start(found, carrying::now_of(now)),
            folder,
            computers: BTreeMap::new(),
            unpaired: BTreeSet::new(),
            pieces: BTreeMap::new(),
            begins: BTreeMap::new(),
            cursors: BTreeMap::new(),
            recorder: BTreeMap::new(),
            to_measure: BTreeMap::new(),
            opened: BTreeSet::new(),
            delivered: BTreeSet::new(),
            swept_forms: false,
            list: VecDeque::new(),
            now,
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let recorder = self.recorder.values().flatten().copied();
        let measuring = self.to_measure.iter();
        let measuring = measuring.filter(|(id, _)| !self.recorder.contains_key(*id));
        let own = recorder.chain(measuring.map(|(_, at)| *at));
        own.chain(self.voice.wake_at()).min()
    }

    /// Nothing but the time has come.
    pub fn tick(&mut self, now: Time) {
        self.now = now;
        self.recorder
            .retain(|_, until| until.is_none_or(|until| until > now.steady));
        self.measures();
        if self.voice.wake_at().is_some_and(|at| at <= now.steady) {
            self.tell(Event::Tick);
        }
    }

    /// What stands in place of this field.
    pub fn strip(&self, place: &Place) -> Option<Strip> {
        self.voice.strip(&place.name())
    }

    /// The fields for which something was said that isn't text yet, each with the computer of its Fonso.
    pub fn waits(&self) -> impl Iterator<Item = (Place, ComputerKey)> {
        let recordings = self.voice.recordings().filter(|its| !its.is_in_field);
        recordings.filter_map(|its| {
            let home = ComputerKey::from(its.home.as_str());
            Some((Place::read(its.field)?, home))
        })
    }

    // The person and the recorder

    fn begins(
        &mut self,
        command: CommandId,
        (id, place, cursor): (RecordingId, &Place, Option<u32>),
        fonso: FonsoId,
        computer: ComputerId,
        hints: Option<HintContext>,
    ) {
        self.begins.insert(id.clone(), command);
        if let (Some(cursor), Place::Question(..) | Place::Note(..) | Place::Feature { .. }) =
            (cursor, place)
        {
            self.cursors.insert(id.clone(), cursor);
        }
        let field = place.name();
        let event = if matches!(place, Place::Feature { .. }) {
            Event::BeginRetained {
                id,
                field,
                fonso,
                computer,
            }
        } else {
            Event::Begin {
                id,
                field,
                fonso,
                computer,
                hints,
            }
        };
        self.tell(event);
    }

    fn is_off(&mut self, id: RecordingId) {
        self.recorder.remove(&id);
        // A recorder that has gone off by itself was cut off. After every other end this says nothing new.
        self.tell(Event::CutOff(id));
        self.measures();
    }

    // The files

    /// Gives the thread what can be read by now.
    fn measures(&mut self) {
        let now = self.now.steady;
        let recorder = &self.recorder;
        let is_due = |id: &RecordingId, at: &mut Millis| *at <= now && !recorder.contains_key(id);
        let due: Vec<_> = self.to_measure.extract_if(.., is_due).collect();
        for (id, _) in due {
            let path = self.folder.join(id.as_str());
            self.list
                .push_back(ToDo::Measure(measuring::Measure { id, path }));
        }
    }

    /// The phone had no room for the thread.
    fn measures_later(&mut self, id: RecordingId) {
        let at = self.now.steady.saturating_add(MEASURE_AGAIN);
        self.to_measure.insert(id, at);
    }

    fn was_measured(&mut self, measured: measuring::Measured) {
        let id = measured.id;
        self.tell(match measured.sound {
            Some((bytes, sha256)) => Event::Measured { id, bytes, sha256 },
            None => Event::NotReadable(id),
        });
    }

    // The computers

    /// A remote refusal stops delivery without removing the drafts for that computer.
    fn sees(&mut self, seen: Seen) {
        let seen = seen.into_iter();
        let seen: BTreeMap<_, _> = seen
            .map(|(key, session, refuses_phone)| {
                (ComputerId::new(key.as_str()), (session, refuses_phone))
            })
            .collect();
        let mut gone = self.voice.computers();
        gone.extend(self.computers.keys().cloned());
        gone.retain(|its| !seen.contains_key(its));
        let before = std::mem::replace(&mut self.unpaired, gone.clone());
        gone.retain(|its| !before.contains(its));
        let new: Vec<_> = seen
            .iter()
            .filter(|(its, state)| self.computers.get(*its) != Some(*state))
            .map(|(its, (session, refuses_phone))| {
                let standing = match (refuses_phone, session) {
                    (true, _) => Standing::NotPaired,
                    (false, Some(_)) => Standing::Here,
                    (false, None) => Standing::Away,
                };
                (its.clone(), standing)
            })
            .collect();
        self.computers = seen;
        for (computer, standing) in new {
            self.tell(Event::Computer(computer, standing));
        }
        for computer in gone {
            // Its Fonsos have gone with it, and so has what was said to them. The person has read that before.
            let theirs = self.voice.recordings();
            let theirs = theirs.filter(|its| {
                *its.home == computer
                    && !matches!(Place::read(its.field), Some(Place::Feature { .. }))
            });
            let fields: BTreeSet<Name> = theirs.map(|its| its.field.clone()).collect();
            for field in fields {
                self.tell(Event::FieldGone(field));
            }
            self.tell(Event::Computer(computer, Standing::NotPaired));
        }
    }

    /// Asks where each Fonso is that a recording is for.
    fn follows_the_fonsos(&mut self, computer_of: impl Fn(&FonsoId) -> Option<ComputerId>) {
        let moved = self.voice.recordings().filter_map(|its| {
            let computer = computer_of(its.fonso).filter(|on| on != its.home)?;
            Some((its.fonso.clone(), computer))
        });
        let moved: BTreeSet<_> = moved.collect();
        for (fonso, computer) in moved {
            self.tell(Event::Lives { fonso, computer });
        }
    }

    /// Fields with these Fonsos are on the screen now.
    fn are_open(&mut self, open: BTreeSet<(FonsoId, ComputerId)>) {
        let before = std::mem::replace(&mut self.opened, open);
        let new: Vec<_> = self.opened.difference(&before).cloned().collect();
        for (fonso, computer) in new {
            self.tell(Event::Opened { fonso, computer });
        }
    }

    // What the loop has heard

    pub fn hears(&mut self, news: VoiceNews) {
        match news {
            VoiceNews::Ended(call, end) => {
                let recording = self.pieces.remove(&call);
                self.tell(match (end, recording) {
                    (ChangeEnd::DidNotRun(NotRun::NotReadable), Some(id)) => Event::NotReadable(id),
                    (end, _) => Event::Ended(call, outcome_for_the_outbox(end)),
                });
            }
            VoiceNews::Leaves(call) => self.tell(Event::Leaves(call)),
            VoiceNews::Carries(computer, max_bytes) => self.tell(Event::Carries {
                computer: ComputerId::new(computer.as_str()),
                max_bytes,
            }),
            VoiceNews::Placed(id, true) => self.is_placed(id),
            VoiceNews::Placed(id, false) => self.tell(Event::NotPlaced(id)),
            VoiceNews::FieldIsGone(place) => self.tell(Event::FieldGone(place.name())),
            VoiceNews::Holds(fields, recordings) => self.hold(&fields, &recordings),
        }
    }

    fn is_placed(&mut self, id: RecordingId) {
        self.cursors.remove(&id);
        self.tell(Event::Placed(id));
    }

    /// The storage has these fields as they are now. Only a field that has lost words is news.
    fn hold(&mut self, fields: &Fields, recordings: &[RecordingId]) {
        let lost = self.voice.recordings().filter(|its| {
            let is_theirs = || Place::read(its.field).is_some_and(|place| fields.have(&place));
            its.is_in_field && !recordings.contains(its.id) && is_theirs()
        });
        let lost: BTreeSet<Name> = lost.map(|its| its.field.clone()).collect();
        for field in lost {
            self.tell(Event::Holds {
                field,
                recordings: recordings.to_vec(),
            });
        }
    }

    /// A message with the words of this field is on the storage.
    fn was_sent(&mut self, field: phone_store::Field) {
        self.tell(Event::Sent(Place::Message(field).name()));
    }

    // `phone_voice`

    fn tell(&mut self, event: Event) {
        for action in self.voice.handle(event, carrying::now_of(self.now)) {
            match action {
                Action::Record(recording) => {
                    self.recorder.insert(recording.clone(), None);
                    self.answers(&recording, End::Done);
                    let file = self.folder.join(recording.as_str());
                    let order = RecorderOrder::Record { recording, file };
                    self.list.push_back(ToDo::Recorder(order));
                }
                Action::Stop(id) => {
                    if let Some(until) = self.recorder.get_mut(&id) {
                        *until = Some(self.now.steady.saturating_add(RECORDER));
                    }
                    let order = RecorderOrder::Stop(id);
                    self.list.push_back(ToDo::Recorder(order));
                }
                Action::NotBegun { id, why, .. } => {
                    self.cursors.remove(&id);
                    self.answers(&id, End::Refused(Refused::Voice(why)));
                }
                Action::Measure(id) => {
                    self.to_measure.insert(id, self.now.steady);
                    self.measures();
                }
                Action::Delete { id, .. } => {
                    self.cursors.remove(&id);
                    self.delivered.remove(&id);
                    self.to_measure.remove(&id);
                    self.list.push_back(ToDo::Job(VoiceJob::Delete(id)));
                }
                Action::Write(write) => {
                    self.list.push_back(ToDo::Job(VoiceJob::Write(write)));
                }
                Action::Call(call) => self.calls(call),
                Action::Query {
                    computer,
                    service,
                    operation,
                    params,
                } => {
                    if let Some((Some(session), false)) = self.computers.get(&computer) {
                        let computer = ComputerKey::from(computer.as_str());
                        let call = calls::Call {
                            service,
                            operation,
                            params,
                        };
                        self.list.push_back(ToDo::Query(*session, computer, call));
                    }
                }
                Action::Insert { id, field, text } => self.puts(id, &field, text),
                // Each field is looked at after everything that has happened.
                Action::Strip(_) => {}
            }
        }
    }

    fn answers(&mut self, id: &RecordingId, end: End) {
        if let Some(command) = self.begins.remove(id) {
            self.list.push_back(ToDo::Reply(command, end));
        }
    }

    fn calls(&mut self, call: Call) {
        let piece = call.piece.map(|piece| {
            let id = RecordingId::new(piece.stored_as);
            let path = self.folder.join(id.as_str());
            self.pieces.insert(call.number, id);
            FilePiece {
                path,
                offset: piece.offset,
                length: piece.length,
                form: piece.form,
            }
        });
        let what = calls::Call {
            service: call.service,
            operation: call.operation,
            params: call.params,
        };
        let computer = ComputerKey::from(call.computer.as_str());
        self.list
            .push_back(ToDo::Call(call.number, computer, what, piece));
    }

    fn puts(&mut self, id: RecordingId, field: &Name, words: String) {
        let Some(place) = Place::read(field) else {
            // Another version of the app has named it, and nobody will ever show it.
            return self.tell(Event::FieldGone(field.clone()));
        };
        let home = self.voice.recordings().find(|its| *its.id == id);
        let home = home.map(|its| its.home.as_str()).unwrap_or_default();
        let say = Say {
            computer: home.into(),
            cursor: self.cursors.get(&id).map(|its| *its as usize),
            at: self.now.real,
            id,
            place,
            words,
        };
        self.list.push_back(ToDo::Say(Box::new(say)));
    }
}

/// A call that can't go, because there is nobody who could take it.
fn nobody_there() -> ChangeEnd {
    ChangeEnd::DidNotRun(NotRun::NoConnection)
}
