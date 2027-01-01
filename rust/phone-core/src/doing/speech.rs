//! What the person has said into a field of a question or of a note, while a page or something of it is still there. Such a page has the
//! words of its fields itself, so spoken words go through it. When there's none, [`voicing`](crate::voicing) puts them into the storage.

use std::collections::BTreeMap;

use phone_notes::{Document, Field as NoteField};
use phone_question::SpokenInto;
use phone_views::{ComputerKey, Now, QuestionId};
use phone_voice::{CallId, RecordingId};

use super::taps::Out;
use super::{Do, Doing};
use crate::calls::Call;
use crate::driver::{FilePiece, Order};
use crate::fields::OpenField;
use crate::voicing::storing::Say;
use crate::voicing::{Fields, Place, VoiceNews};

/// The library gives a call up after this time.
const CALL: phone_views::Millis = 30_000;

/// Recordings whose words an open page has got, and that the storage doesn't have yet.
#[derive(Default)]
pub(super) struct Speech {
    in_questions: BTreeMap<QuestionId, Vec<RecordingId>>,
    in_notes: BTreeMap<Document, Vec<RecordingId>>,
}

impl Doing {
    // What is said

    /// Puts words into a field, if something of its page is there. Whether they stand there comes later, as
    /// [`VoiceNews::Placed`].
    pub fn says(&mut self, say: &Say, now: Now) -> bool {
        match &say.place {
            Place::Message(_) | Place::Feature { .. } => false,
            Place::Question(question, into) => {
                if self.questions.is_opening(question) {
                    // What it reads from the storage just now doesn't have these words.
                    self.act(Do::TellVoice(VoiceNews::Placed(say.id.clone(), false)));
                    return true;
                }
                if self.questions.machine_of(question).is_none() {
                    return false;
                }
                let waiting = self.speech.in_questions.entry(question.clone());
                waiting.or_default().push(say.id.clone());
                let said = phone_question::Said {
                    recording: say.id.clone(),
                    words: say.words.clone(),
                    cursor: say.cursor,
                };
                let into = into.clone();
                let event = phone_question::Event::Spoken { into, said };
                self.tell_question(question, event, now);
                self.question_was_saved(question);
                true
            }
            Place::Note(document, field) => {
                let Some(fields) = self.fields_of_a_paper(document) else {
                    return false;
                };
                let there = fields.map(|fields| fields.iter().any(|(its, ..)| its == field));
                let news = match there {
                    None => VoiceNews::Placed(say.id.clone(), false),
                    Some(false) => VoiceNews::FieldIsGone(say.place.clone()),
                    Some(true) => {
                        let waiting = self.speech.in_notes.entry(document.clone());
                        waiting.or_default().push(say.id.clone());
                        let said = phone_notes::Said {
                            recording: say.id.clone(),
                            words: say.words.clone(),
                            cursor: say.cursor,
                        };
                        let field = field.clone();
                        let event = phone_notes::Event::Spoken { field, said };
                        self.tell_paper(document, event, now);
                        self.notes_were_saved(document);
                        return true;
                    }
                };
                self.act(Do::TellVoice(news));
                true
            }
        }
    }

    /// If everything of this question is on the storage, `phone_voice` hears which recordings it has.
    pub(super) fn question_was_saved(&mut self, question: &QuestionId) {
        if !self.questions.is_kept(question) {
            return;
        }
        for id in (self.speech.in_questions.remove(question)).unwrap_or_default() {
            self.act(Do::TellVoice(VoiceNews::Placed(id, true)));
        }
        let machine = self.questions.machine_of(question);
        if let Some(recordings) = machine.map(phone_question::Question::recordings) {
            let fields = Fields::OfQuestion(question.clone());
            self.act(Do::TellVoice(VoiceNews::Holds(fields, recordings)));
        }
    }

    /// The storage couldn't keep what is half written of this question.
    pub(super) fn question_was_not_saved(&mut self, question: &QuestionId) {
        for id in (self.speech.in_questions.remove(question)).unwrap_or_default() {
            self.act(Do::TellVoice(VoiceNews::Placed(id, false)));
        }
    }

    /// The same as [`question_was_saved`](Self::question_was_saved) for the notes on a document.
    pub(super) fn notes_were_saved(&mut self, document: &Document) {
        let is_there = self.fields_of_a_paper(document).is_some();
        let recordings = self.recordings_in_a_paper(document);
        if is_there && recordings.is_none() {
            return;
        }
        // One that is gone has gone because everything of it was on the storage.
        for id in (self.speech.in_notes.remove(document)).unwrap_or_default() {
            self.act(Do::TellVoice(VoiceNews::Placed(id, true)));
        }
        if let Some(recordings) = recordings {
            let fields = Fields::OfDocument(document.clone());
            self.act(Do::TellVoice(VoiceNews::Holds(fields, recordings)));
        }
    }

    pub(super) fn notes_were_not_saved(&mut self, document: &Document) {
        for id in (self.speech.in_notes.remove(document)).unwrap_or_default() {
            self.act(Do::TellVoice(VoiceNews::Placed(id, false)));
        }
    }

    /// For these fields something was said that isn't text yet. A draft of a note stays for its words, and a field that is gone has
    /// nothing to wait for.
    pub fn waits_for_words(&mut self, waits: &[Place], now: Now) {
        for place in waits {
            let is_gone = match place {
                Place::Message(_) | Place::Feature { .. } => false,
                Place::Question(question, _) => (self.questions.machine_of(question))
                    .is_some_and(phone_question::Question::is_settled),
                Place::Note(document, field) => {
                    let fields = self.fields_of_a_paper(document).flatten();
                    fields.is_some_and(|fields| fields.iter().all(|(its, ..)| its != field))
                }
            };
            if is_gone {
                self.act(Do::TellVoice(VoiceNews::FieldIsGone(place.clone())));
            }
        }
        for (document, field, waited_for) in self.drafts_of_notes() {
            let is_it = |place: &Place| matches!(place, Place::Note(its, one) if *its == document && *one == field);
            let waits = waits.iter().any(is_it);
            if waits != waited_for {
                self.tell_paper(&document, phone_notes::Event::Waits { field, waits }, now);
            }
        }
    }

    // The fields of the open pages

    /// A tap can reach the core before the screen sees the recording. Never
    /// queue it for later: the person must see and send the completed text.
    pub fn waits_for_dictation(
        &self,
        action: &crate::pages::OnQuestion,
        voice: &crate::voicing::Voicing,
    ) -> bool {
        use crate::pages::OnQuestion;
        use phone_question::{Answering, Field, FormField};

        let asking_back = match action {
            OnQuestion::AskBack { .. } => true,
            OnQuestion::Send { .. } | OnQuestion::SendWords { .. } => false,
            _ => return false,
        };
        let Some((id, question)) = self.questions.open_machine() else {
            return false;
        };
        voice.waits().any(|(place, _)| {
            let Place::Question(owner, into) = &place else {
                return false;
            };
            if owner != id
                || !question
                    .takes_words()
                    .iter()
                    .any(|(field, _)| field == into)
            {
                return false;
            }
            match &into.field {
                Field::Back => asking_back,
                Field::Words | Field::Question(_) => !asking_back,
                Field::Own(key) if !asking_back => {
                    let Some(Answering::Form { questions, .. }) = &question.page().answering else {
                        return false;
                    };
                    questions.iter().any(|row| {
                        row.id == *key
                            && matches!(
                                row.field,
                                FormField::Options {
                                    own_is_on: true,
                                    ..
                                }
                            )
                    })
                }
                _ => false,
            }
        })
    }

    pub fn question_spelling_fragments(
        &self,
        id: &QuestionId,
        into: &SpokenInto,
    ) -> Option<Vec<&str>> {
        let (shown, machine) = self.questions.open_machine()?;
        if shown != id {
            return None;
        }
        machine.spelling_fragments(into)
    }

    pub fn fields_of_the_question(&self) -> Vec<OpenField> {
        let Some((id, machine)) = self.questions.open_machine() else {
            return Vec::new();
        };
        let fonso = self.questions.asker();
        let fields = machine.takes_words().into_iter();
        fields
            .map(|(into, field)| OpenField {
                place: Place::Question(id.clone(), into),
                edition: Some(field.number),
                fonso: fonso.clone(),
                computer: None,
                is_free: !field.locked,
            })
            .collect()
    }

    pub fn fields_of_the_notes(&self) -> Vec<OpenField> {
        let Some((document, fonso)) = self.open_paper() else {
            return Vec::new();
        };
        let fields = self.fields_of_a_paper(&document).flatten();
        let fields = fields.unwrap_or_default().into_iter();
        fields
            .map(|(field, edition, _): (NoteField, u32, bool)| OpenField {
                place: Place::Note(document.clone(), field),
                edition: Some(edition),
                fonso: fonso.clone(),
                computer: None,
                is_free: true,
            })
            .collect()
    }

    // The way to the computer

    /// A call about a recording. All of them for one computer go one after the other, and hold up nothing else.
    pub fn calls_for_voicing(
        &mut self,
        number: CallId,
        computer: ComputerKey,
        call: Call,
        piece: Option<FilePiece>,
    ) {
        let change = self.next_change();
        self.taps.out.insert(change, Out::Voice(number));
        self.act(Do::Order(Order::Change {
            report_handoff: false,
            session: None,
            change,
            computer,
            sequence: phone_changes::Order::VOICE,
            call,
            piece,
            time: CALL,
        }));
    }
}
