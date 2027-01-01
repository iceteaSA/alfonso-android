//! The fields into which words can be said, and the names that `phone_voice` knows them by.

use phone_notes::{Document, DraftId, Field as NoteField, NoteKey};
use phone_question::{Field as QuestionField, SpokenInto};
use phone_store::Field;
use phone_views::QuestionId;
use serde_json::{Value, json};

/// A field in which a person writes something that isn't sent yet, as a screen names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum WritingField {
    /// A message to a Fonso or a room.
    Message(Field),
    /// A field on the page of a question.
    Question(QuestionId, QuestionField),
    /// A field of a note or an answer on a document.
    Note(Document, NoteField),
    /// A named field on a form whose identity survives an Android restart.
    Feature {
        /// The feature that owns the form.
        feature: String,
        /// The identity of this form in its restored state.
        form: String,
        /// The field's name within the form.
        name: String,
    },
}

/// The same for the core, which also has to find it when no page is open.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    Message(Field),
    Question(QuestionId, SpokenInto),
    Note(Document, NoteField),
    Feature {
        feature: String,
        form: String,
        name: String,
    },
}

impl From<&Place> for WritingField {
    fn from(place: &Place) -> Self {
        match place {
            Place::Message(field) => Self::Message(field.clone()),
            Place::Question(question, into) => Self::Question(question.clone(), into.field.clone()),
            Place::Note(document, field) => Self::Note(document.clone(), field.clone()),
            Place::Feature {
                feature,
                form,
                name,
            } => Self::Feature {
                feature: feature.clone(),
                form: form.clone(),
                name: name.clone(),
            },
        }
    }
}

impl Place {
    /// The name is written down with a recording, so it has to stay readable for every later version of the app.
    pub fn name(&self) -> phone_voice::Field {
        let name = match self {
            Self::Message(Field::Fonso(fonso)) => json!(["fonso", fonso.as_str()]),
            Self::Message(Field::Room(room)) => json!(["room", room.as_str()]),
            Self::Question(question, into) => json!(["question", question.as_str(), into]),
            Self::Note(document, field) => {
                let (kind, id) = match field {
                    NoteField::Words(note) => ("words", note.as_str()),
                    NoteField::Wording(note) => ("wording", note.as_str()),
                    NoteField::Answer(draft) => ("answer", draft.as_str()),
                };
                json!(["note", document.key(), kind, id])
            }
            Self::Feature {
                feature,
                form,
                name,
            } => json!(["feature", feature, form, name]),
        };
        phone_voice::Field::new(name.to_string())
    }

    /// `None` for a name that this version doesn't know.
    pub fn read(name: &phone_voice::Field) -> Option<Self> {
        let parts: Vec<Value> = serde_json::from_str(name.as_str()).ok()?;
        let text = |at: usize| parts.get(at).and_then(Value::as_str);
        let id = text(1)?;
        Some(match text(0)? {
            "fonso" => Self::Message(Field::Fonso(id.into())),
            "room" => Self::Message(Field::Room(id.into())),
            "question" => {
                let into = serde_json::from_value(parts.get(2)?.clone()).ok()?;
                Self::Question(id.into(), into)
            }
            "note" => {
                let its = text(3)?;
                let field = match text(2)? {
                    "words" => NoteField::Words(NoteKey::from(its)),
                    "wording" => NoteField::Wording(NoteKey::from(its)),
                    "answer" => NoteField::Answer(DraftId::from(its)),
                    _ => return None,
                };
                Self::Note(Document::from_key(id)?, field)
            }
            "feature" if parts.len() == 4 => Self::Feature {
                feature: id.into(),
                form: text(2)?.into(),
                name: text(3)?.into(),
            },
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_leads_back_to_its_field() {
        let document = Document::File {
            fonso: "mila".into(),
            path: "plans/a \"b\": c.md".into(),
        };
        let into = |field, round| SpokenInto { field, round };
        let places = [
            Place::Message(Field::Fonso("fonso:mila".into())),
            Place::Message(Field::Room("[\"kitchen\"]".into())),
            Place::Question("q-1".into(), into(QuestionField::Words, 0)),
            Place::Question("q-1".into(), into(QuestionField::Own("place".into()), 2)),
            Place::Note(document.clone(), NoteField::Words("n".into())),
            Place::Note(document.clone(), NoteField::Wording("n".into())),
            Place::Note(document, NoteField::Answer("d".into())),
            Place::Feature {
                feature: "hiring".into(),
                form: "f-1".into(),
                name: "purpose".into(),
            },
        ];
        for place in places {
            assert_eq!(Place::read(&place.name()), Some(place));
        }
        for unknown in ["", "[]", "[\"call\",\"mila\"]", "{\"fonso\":1}"] {
            let name = phone_voice::Field::new(unknown);
            assert_eq!(Place::read(&name), None, "{unknown}");
        }
    }
}
