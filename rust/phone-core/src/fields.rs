//! The fields on the screen, which words each of them has, and what stands in the place of one.
//!
//! The screen has the words of an open field, and the storage has its draft. Mostly the person types, and the screen saves. But
//! the core puts words into a field, too: those of a waiting message that the person takes back, and those that they have said. If
//! neither knew of the other, whichever came later would delete the words of the other one.
//!
//! So each draft has an edition. It goes up when the core changes the words, in the same write. The screen names the edition that
//! its words were written over, and with an older one the storage takes nothing. Here the screen hears of a new one.
//!
//! What follows from the words stands here, too: whom they address in a room, and how many more fit into a message. The words are known
//! from the moments at which the screen reads or saves them, so nothing is asked for with a letter that is typed.

use std::collections::HashMap;
use std::sync::Arc;

use chat_outbox::ComputerId;
use phone_feature::causes::Trouble;
use phone_rooms::{Addresses, RoomKind};
use phone_store::{Draft, Field};
use phone_views::{ComputerKey, ComputerName, FonsoId, Input, RoomId};
use phone_voice::{Offers, Strip};

use crate::clock::Time;
use crate::kotlin::{Batch, Content, View};
use crate::meeting::Meeting;
use crate::voicing::{Place, WritingField};
use crate::work::Work;

/// The content of [`View::Fields`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldsFacts {
    /// The fields that are on the screen, also under a page that only covers them.
    pub fields: Vec<FieldFacts>,
}

/// What a screen has to know of a field that it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldFacts {
    /// The field.
    pub field: WritingField,
    /// The edition of its words. **When it's higher than the one that the screen has got last, the screen reads the field anew:** the
    /// field of a message with [`Kind::ReadDraft`](crate::Kind::ReadDraft), and every other one from its page, which has the same
    /// number beside the words. A lower one says nothing: the draft was sent or deleted.
    pub edition: u32,
    /// What stands in place of the field while something was said for it that isn't text yet. Meanwhile nobody types there. Its
    /// moments are those of the clock that also runs while the phone sleeps.
    pub strip: Option<Strip>,
    /// For a strip that has failed: what the person can do beside "Discard".
    pub offers: Option<Offers>,
    /// The current words for a known cause in a failed strip, in place of its general explanation.
    pub trouble: Option<Trouble>,
    /// There's a button to say something into this field. Without one there's no Fonso whose computer could turn it into text, that
    /// computer doesn't do it, or the words of the field are just on their way. There's none while a call with a Fonso is there,
    /// because it has the microphone.
    pub has_button: bool,
    /// For the field of a room.
    pub in_room: Option<FieldInRoom>,
    /// How many bytes are left in a room post, shown for the final 1,024 bytes and beyond the limit.
    ///
    /// **It's below zero when the words are too many.** That can be, because words that come back into a field are never cut. They can't be
    /// [sent](crate::Refused::TooLong) then.
    pub left: Option<i32>,
    /// How many bytes a chat request exceeds its computer's limit by, if it is too long.
    pub too_many_bytes: Option<usize>,
    /// The computer for an existing recording, even when a new one would use another computer.
    pub recording_on: Option<ComputerKey>,
    /// The name for sentences about that recording, if the phone still knows it.
    pub recording_computer: Option<Arc<ComputerName>>,
}

/// What follows from the words in the field of a room. It's as new as the last [`Kind::Draft`](crate::Kind::Draft) or
/// [`Kind::ReadDraft`](crate::Kind::ReadDraft).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldInRoom {
    /// Whom they address, by the rule of the computer that delivers the post.
    pub addresses: Addresses,
    /// The switch "Urgent" stands above the field: the room is a channel, and somebody is addressed. In a meeting it would change nothing.
    pub may_be_urgent: bool,
}

impl FieldInRoom {
    /// What follows from these words in this room.
    pub(crate) fn of(meeting: &Meeting, room: &RoomId, text: &str) -> Self {
        let (addresses, kind) = meeting.addresses_in(room, text);
        Self {
            addresses,
            may_be_urgent: kind == RoomKind::Channel && addresses != Addresses::Nobody,
        }
    }
}

/// The most bytes of a post in a room, a limit of the computers.
pub(crate) const LONGEST_POST: usize = 16 * 1024;

/// The same for a post.
const POST_COUNTED_FROM: usize = 15 * 1024;

/// What stands in the field of a message by the last word of the screen or the storage.
#[derive(Clone, Default)]
pub(crate) struct StandsThere {
    text: Arc<str>,
    /// The contents of the JSON string, counted when the draft changes and not when a page is shown.
    json_bytes: usize,
    /// For a room: the post that it answers.
    answers: Option<u64>,
}

impl StandsThere {
    pub fn of(draft: &Draft) -> Self {
        Self {
            text: draft.text.as_str().into(),
            json_bytes: chat_outbox::json_text_bytes(&draft.text),
            answers: draft.answers,
        }
    }

    fn left_in_a_post(&self) -> Option<i32> {
        let its = self.text.len();
        let left = i64::try_from(LONGEST_POST).ok()? - i64::try_from(its).ok()?;
        (its >= POST_COUNTED_FROM).then(|| i32::try_from(left).unwrap_or(i32::MIN))
    }
}

/// A field on the screen.
pub(crate) struct OpenField {
    pub place: Place,
    /// `None` for a message, whose edition the storage gives.
    pub edition: Option<u32>,
    /// The Fonso whose words help to understand what is said, and whose setting says where speech may go.
    pub fonso: Option<FonsoId>,
    /// The paired computer that has this Fonso.
    pub computer: Option<ComputerKey>,
    /// The person can write there now.
    pub is_free: bool,
}

impl OpenField {
    pub fn of(field: Field, fonso: Option<FonsoId>) -> Self {
        Self {
            place: Place::Message(field),
            edition: None,
            fonso,
            computer: None,
            is_free: true,
        }
    }

    /// The Fonso and its computer, in the words of `phone_voice`.
    pub fn speaker(&self) -> Option<(chat_outbox::FonsoId, ComputerId)> {
        let fonso = chat_outbox::FonsoId::new(self.fonso.as_ref()?.as_str());
        Some((fonso, ComputerId::new(self.computer.as_ref()?.as_str())))
    }
}

/// What the loop knows of the fields.
#[derive(Default)]
pub(crate) struct Fields {
    /// The highest edition of each draft. It stays when the draft goes.
    editions: HashMap<Field, u32>,
    /// What stands in each of them, as far as the screen has read or saved it. A field without words has no line.
    stands: HashMap<Field, StandsThere>,
    /// What the screen has to have.
    pub now: FieldsFacts,
    /// What it has.
    told: Option<FieldsFacts>,
    revision: u64,
}

impl Fields {
    /// The storage says which editions these drafts have.
    pub fn are(&mut self, editions: impl IntoIterator<Item = (Field, u32)>) {
        for (field, edition) in editions {
            let its = self.editions.entry(field).or_default();
            *its = edition.max(*its);
        }
    }

    pub fn edition(&self, place: &Place) -> u32 {
        match place {
            Place::Message(field) => self.editions.get(field).copied().unwrap_or_default(),
            Place::Question(..) | Place::Note(..) | Place::Feature { .. } => 0,
        }
    }

    pub fn start_over(&mut self) {
        self.told = None;
    }
}

impl Work {
    /// These words stand in a field now.
    pub(crate) fn stands_in_a_field(&mut self, field: Field, stands: StandsThere, now: Time) {
        if let Field::Room(room) = &field {
            let answers = Input::Answers {
                room: room.clone(),
                seq: stands.answers,
            };
            self.input(answers, now);
        }
        if stands.text.is_empty() {
            self.fields.stands.remove(&field);
        } else {
            self.fields.stands.insert(field, stands);
        }
    }

    /// What follows from the words in this field.
    pub(crate) fn facts_of_words(
        &self,
        field: &Field,
    ) -> (Option<FieldInRoom>, Option<i32>, Option<usize>) {
        let stands = self.fields.stands.get(field);
        let in_room = match (field, &self.meeting) {
            (Field::Room(room), Some(meeting)) => {
                let text = stands.map_or("", |stands| &stands.text);
                Some(FieldInRoom::of(meeting, room, text))
            }
            _ => None,
        };
        match field {
            Field::Room(_) => (in_room, stands.and_then(StandsThere::left_in_a_post), None),
            Field::Fonso(fonso) => {
                let too_many = stands.and_then(|stands| {
                    let chat = self.meeting.as_ref()?.chat_of(fonso);
                    let size = self
                        .doing
                        .as_ref()?
                        .message_size(0, &chat, stands.json_bytes);
                    size.bytes
                        .checked_sub(size.max_bytes)
                        .filter(|bytes| *bytes != 0)
                });
                (None, None, too_many)
            }
        }
    }

    /// The screen hears of a field that it opens, and of everything about one that it doesn't know.
    pub(crate) fn tells_of_fields(&mut self) {
        let is_news = match &self.fields.told {
            Some(told) => *told != self.fields.now,
            None => !self.fields.now.fields.is_empty(),
        };
        if is_news && self.shared.has_room(&View::Fields) {
            let facts = self.fields.now.clone();
            self.fields.told = Some(facts.clone());
            self.fields.revision += 1;
            self.shared.tell(Batch {
                view: View::Fields,
                revision: self.fields.revision,
                content: Content::Fields(Box::new(facts)),
            });
        }
    }
}
