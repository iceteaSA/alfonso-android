//! What the thread of the storage does for recordings.

use std::fs;
use std::path::Path;

use chat_outbox::Millis;
use phone_notes::Record as NotesRecord;
use phone_question::HalfWritten;
use phone_store::{Error, Field, KeptNotes, KeptSpeech, Sent, SpeechChange, ToSay};
use phone_views::ComputerKey;
use phone_voice::{Change, RecordingId, Write, WriteId};

use super::places::Place;

/// Something for the storage.
pub(crate) enum VoiceJob {
    /// What `phone_voice` wants written, whole or not at all.
    Write(Write),
    /// Nobody needs this file any more.
    Delete(RecordingId),
    /// Put the words of a recording into a field that no page has open.
    Say(Box<Say>),
}

/// The words of a recording, and where they go.
#[derive(Clone)]
pub(crate) struct Say {
    pub id: RecordingId,
    pub place: Place,
    pub words: String,
    /// For a field whose words aren't saved together with the place of the cursor.
    pub cursor: Option<usize>,
    /// For a draft that begins with these words.
    pub computer: ComputerKey,
    pub at: Millis,
}

/// What became of it.
pub(crate) enum VoiceStored {
    Written(WriteId, Result<(), Error>),
    Said(RecordingId, Place, Result<Became, Error>),
}

/// What became of words for a field.
pub(crate) enum Became {
    /// They stand there. With the edition of the draft, if it's one of a message.
    Stands(Option<(Field, u32)>),
    /// There's no such field any more.
    FieldIsGone,
}

/// Everything about recordings that is there at the start.
#[derive(Default)]
pub(crate) struct FoundVoice {
    pub kept: KeptSpeech,
    /// The files in the folder for them, each with its bytes.
    pub files: Vec<(RecordingId, u64)>,
}

pub(crate) fn found(sent: &Sent, folder: &Path) -> Result<FoundVoice, Error> {
    // Without it the recorder has nowhere to write, and it's only there once somebody has made it.
    let _ = fs::create_dir_all(folder);
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let files = files.filter_map(|file| {
        let name = file.file_name().into_string().ok()?;
        Some((RecordingId::new(name), file.metadata().ok()?.len()))
    });
    Ok(FoundVoice {
        kept: sent.speech()?,
        files: files.collect(),
    })
}

pub(crate) fn work(
    job: VoiceJob,
    sent: Result<&Sent, Error>,
    folder: &Path,
) -> Option<VoiceStored> {
    Some(match job {
        VoiceJob::Write(write) => {
            let changes: Vec<_> = write.changes.iter().map(line_of).collect();
            let stored = sent.and_then(|sent| sent.write_speech(&changes));
            VoiceStored::Written(write.number, stored)
        }
        VoiceJob::Delete(id) => {
            // One that can't be deleted now is found at the next start, and nobody knows it then.
            let _ = fs::remove_file(folder.join(id.as_str()));
            return None;
        }
        VoiceJob::Say(say) => {
            let became = sent.and_then(|sent| puts(sent, &say));
            VoiceStored::Said(say.id, say.place, became)
        }
    })
}

fn line_of(change: &Change) -> SpeechChange<'_> {
    match change {
        Change::Keep { id, record } => SpeechChange::Recording {
            id: id.as_str(),
            record: Some(record.bytes()),
        },
        Change::Forget(id) => SpeechChange::Recording {
            id: id.as_str(),
            record: None,
        },
        Change::KeepList {
            computer,
            fonso,
            record,
        } => SpeechChange::Words {
            computer: computer.as_str(),
            fonso: fonso.as_str(),
            record: Some(record.bytes()),
        },
        Change::ForgetList { computer, fonso } => SpeechChange::Words {
            computer: computer.as_str(),
            fonso: fonso.as_str(),
            record: None,
        },
    }
}

fn puts(sent: &Sent, say: &Say) -> Result<Became, Error> {
    match &say.place {
        Place::Message(field) => {
            let words = ToSay {
                recording: &say.id,
                words: &say.words,
                computer: &say.computer,
                at: say.at,
            };
            let draft = sent.say_into_draft(field, words)?;
            Ok(Became::Stands(Some((field.clone(), draft.edition))))
        }
        Place::Question(question, into) => {
            let half = match sent.answer(question) {
                // Nobody can open what was half written any more, so the answer begins anew, as when its page is opened.
                Err(Error::SealBroken) => None,
                half => half?,
            };
            let half = half.map_or_else(Vec::new, |half| half.content.to_vec());
            let said = phone_question::Said {
                recording: say.id.clone(),
                words: say.words.clone(),
                cursor: say.cursor,
            };
            if let Some((half, recordings)) = HalfWritten::new(half).with_words(into, &said) {
                let content = half.bytes();
                sent.change_answer(question, &say.computer, content, say.at, &recordings)?;
            }
            Ok(Became::Stands(None))
        }
        Place::Note(document, field) => {
            let Some(kept) = sent.notes_on(&document.key())? else {
                return Ok(Became::FieldIsGone);
            };
            let record = NotesRecord::new(kept.record.clone());
            if record.unsent().is_none() {
                return Err(Error::System("the notes can't be read".into()));
            }
            let said = phone_notes::Said {
                recording: say.id.clone(),
                words: say.words.clone(),
                cursor: say.cursor,
            };
            let Some(record) = record.with_words(field, &said) else {
                return Ok(Became::FieldIsGone);
            };
            sent.save_notes(&KeptNotes {
                record: record.bytes().to_vec(),
                ..kept
            })?;
            Ok(Became::Stands(None))
        }
        Place::Feature { .. } => Ok(Became::FieldIsGone),
    }
}
