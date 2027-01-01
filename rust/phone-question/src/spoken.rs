//! Words that the person has said into a field. They come when a computer has turned the recording into text, and by then the page may
//! be closed, or show another round of the question.
//!
//! Which parts of a field are spoken is kept beside the words. By it nothing is put in twice, and whoever has the recording knows
//! when nobody needs it any more. It follows the words by comparing them with those of the last time, so nobody who changes a field
//! has to know of it.

use phone_voice::{RecordingId, Spoken};
use serde::{Deserialize, Serialize};

use crate::events::{Field, HalfWritten};
use crate::form::Kind;
use crate::half::{Half, Picked};
use crate::machine::Question;
use crate::page::{Answering, FormField, QuestionText, State, TextField};
use crate::record::{Asks, Record};

/// A field that words can be said into. In a form it's one of this round: when the next round asks something else under the same id, that
/// is another field.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SpokenInto {
    /// The field.
    pub field: Field,
    /// The round of the form, or 0.
    pub round: i64,
}

/// The words of a recording.
#[derive(Clone, PartialEq, Eq)]
pub struct Said {
    /// The recording.
    pub recording: RecordingId,
    /// Its words.
    pub words: String,
    /// Where they go, in UTF-16 units. `None` for the end.
    pub cursor: Option<usize>,
}

/// Without the words.
impl std::fmt::Debug for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Said({}, {} bytes)", self.recording, self.words.len())
    }
}

/// The spoken parts of one field.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SpokenIn {
    into: SpokenInto,
    /// The words of the field when this was last looked at.
    text: String,
    spoken: Spoken,
}

impl Half {
    fn text_of(&self, into: &SpokenInto) -> &str {
        let touched = |id: &str| self.touched(into.round, id);
        match &into.field {
            Field::Words => &self.words,
            Field::Reply => &self.reply,
            Field::Back => &self.back,
            Field::Note => &self.note,
            Field::AgainNote => &self.again_note,
            Field::Question(id) => {
                let text = touched(id).and_then(|its| its.text.as_deref());
                text.unwrap_or_default()
            }
            Field::Own(id) => touched(id).map_or("", |its| &its.own),
        }
    }

    /// Brings the spoken parts in line with what the fields have now.
    pub fn follows_the_spoken(&mut self) {
        for mut its in std::mem::take(&mut self.spoken) {
            let now = self.text_of(&its.into).to_owned();
            its.spoken.changed(&its.text, &now);
            its.text = now;
            if its.spoken.is_in(&its.text) {
                self.spoken.push(its);
            }
        }
    }

    /// Puts words into a field that has this text now. Gives back its new text, or `None` when they stand there already.
    pub fn says(&mut self, into: &SpokenInto, said: &Said, text: &str) -> Option<String> {
        self.follows_the_spoken();
        let place = self.spoken.iter().position(|its| its.into == *into);
        let mut spoken = place.map_or_else(Spoken::default, |at| self.spoken[at].spoken.clone());
        let cursor = said.cursor.unwrap_or(usize::MAX);
        let words = spoken.insert(&said.recording, &said.words, text, cursor)?;
        let text = words.put_into(text);
        match &into.field {
            Field::Words => {
                self.words.clone_from(&text);
                self.chosen = None;
            }
            Field::Reply => self.reply.clone_from(&text),
            Field::Back => self.back.clone_from(&text),
            Field::Note => self.note.clone_from(&text),
            Field::AgainNote => self.again_note.clone_from(&text),
            Field::Question(id) => self.touch(into.round, id).text = Some(text.clone()),
            Field::Own(id) => self.touch(into.round, id).own.clone_from(&text),
        }
        self.spoken.retain(|its| its.into != *into);
        self.spoken.push(SpokenIn {
            into: into.clone(),
            text: text.clone(),
            spoken,
        });
        Some(text)
    }

    /// The recordings whose words stand in a field.
    pub fn recordings(&self) -> Vec<RecordingId> {
        let all = self.spoken.iter();
        all.flat_map(|its| its.spoken.recordings(&its.text))
            .collect()
    }
}

impl HalfWritten {
    /// Puts the words of a recording into a field of a question whose page is closed. Gives the new half-written answer, and all
    /// recordings whose words stand anywhere in it. `None` when the words stand there already.
    ///
    /// An open page gets them with [`Event::Spoken`](crate::Event::Spoken).
    pub fn with_words(&self, into: &SpokenInto, said: &Said) -> Option<(Self, Vec<RecordingId>)> {
        let mut half = Half::read(self);
        half.follows_the_spoken();
        let text = half.text_of(into).to_owned();
        half.says(into, said, &text)?;
        if let Field::Own(id) = &into.field {
            // Whoever has chosen an option finds the words beside it.
            let options = &mut half.touch(into.round, id).options;
            options.get_or_insert_with(|| Picked {
                own: true,
                ..Picked::default()
            });
        }
        Some((half.write(), half.recordings()))
    }
}

impl Question {
    /// Text of the open question and the prompts and options for `into`, never its current or earlier answers.
    pub fn spelling_fragments(&self, into: &SpokenInto) -> Option<Vec<&str>> {
        let record = self.record.as_ref()?;
        if record.id.as_deref() != Some(self.id.as_str())
            || !self.is_open()
            || self.is_locked(&into.field)
        {
            return None;
        }
        let mut visible: Vec<_> = [
            QuestionText::Question,
            QuestionText::Context,
            QuestionText::Why,
            QuestionText::Scope,
        ]
        .into_iter()
        .filter_map(|part| record.words_of(part).map(|(text, _)| text))
        .collect();
        match (&into.field, &record.asks) {
            (Field::Words | Field::Back, Asks::Plain(options)) if into.round == 0 => {
                for option in options {
                    visible.push(&option.label);
                    visible.extend(option.description.as_deref());
                    visible.extend(option.tradeoff.as_deref());
                }
            }
            (Field::Question(id) | Field::Own(id), Asks::Form(form))
                if form.round == into.round =>
            {
                let asked = form.find(id)?;
                visible.push(&asked.title);
                visible.extend(asked.subtitle.as_deref());
                match (&into.field, &asked.kind) {
                    (Field::Question(_), Kind::Text { .. }) => {}
                    (Field::Own(_), Kind::One(options) | Kind::Several(options)) => {
                        for option in options {
                            visible.push(&option.label);
                            visible.extend(option.detail.as_deref());
                        }
                    }
                    _ => return None,
                }
            }
            (Field::Reply | Field::Back, Asks::Proposal(_)) | (Field::Back, Asks::Form(_))
                if into.round == 0 => {}
            _ => return None,
        }
        Some(visible)
    }

    /// The fields on the page into which words can be said, as they are now. A number is typed, and what is on its way stays as it
    /// is.
    pub fn takes_words(&self) -> Vec<(SpokenInto, &TextField)> {
        if self.is_for_another() {
            return Vec::new();
        }
        let page = self.page();
        let round = self.record.as_ref().and_then(Record::round);
        let round = round.unwrap_or_default();
        let mut fields = Vec::new();
        let mut add = |field: Field, its| {
            let round = match &field {
                Field::Question(_) | Field::Own(_) => round,
                Field::Words | Field::Reply | Field::Back | Field::Note | Field::AgainNote => 0,
            };
            fields.push((SpokenInto { field, round }, its));
        };
        match &page.answering {
            Some(Answering::Plain { words, .. }) => add(Field::Words, words),
            Some(Answering::Proposal { reply, .. }) => add(Field::Reply, reply),
            Some(Answering::Form { questions, .. }) => {
                for row in questions {
                    match &row.field {
                        FormField::Options { own, .. } => add(Field::Own(row.id.clone()), own),
                        FormField::Text { field, .. } => {
                            add(Field::Question(row.id.clone()), field)
                        }
                        FormField::Number { .. } | FormField::Recommended(_) => {}
                    }
                }
            }
            Some(Answering::Cannot(_)) | None => {}
        }
        add_some(&mut add, Field::Back, page.back.as_ref());
        add_some(&mut add, Field::Note, page.note.as_ref());
        fields
    }

    /// The recordings whose words stand in a field, also in one that the page doesn't show.
    pub fn recordings(&self) -> Vec<RecordingId> {
        // The last letters may have come since the spoken parts were looked at.
        let mut half = self.half.clone();
        half.follows_the_spoken();
        half.recordings()
    }

    /// The question is answered or gone, so nobody can say anything more to it.
    pub fn is_settled(&self) -> bool {
        matches!(self.page().state, State::Settled(_) | State::Gone { .. })
    }

    pub(crate) fn is_said(&mut self, into: &SpokenInto, said: &Said) {
        if into.field == Field::AgainNote {
            return;
        }
        let round = self.record.as_ref().and_then(Record::round);
        let is_here = match &into.field {
            Field::Question(_) | Field::Own(_) => round.unwrap_or_default() == into.round,
            Field::Words | Field::Reply | Field::Back | Field::Note | Field::AgainNote => true,
        };
        let shown = self.screen.get(&into.field).filter(|_| is_here).cloned();
        let text = match &shown {
            // What the Fonso recommends stands there, too, and the person has seen it.
            Some((_, text)) => text.to_string(),
            None => self.half.text_of(into).to_owned(),
        };
        let Some(text) = self.half.says(into, said, &text) else {
            // The words stand there already. Whoever has sent them waits until the storage has the answer, so it's written once more.
            return self.saves_now();
        };
        self.armed = None;
        if let Field::Own(id) = &into.field
            && is_here
        {
            self.picks(id, |asked, picked| {
                picked.own = true;
                if matches!(asked.kind, Kind::One(_)) {
                    picked.ids.clear();
                }
            });
        }
        if let Some((number, _)) = shown {
            self.screen
                .insert(into.field.clone(), (number + 1, text.as_str().into()));
            // Whatever the screen reports with a lower number doesn't have these words.
            self.said.insert(into.field.clone(), number + 1);
        }
        self.saves_now();
    }
}

fn add_some<'a>(
    add: &mut impl FnMut(Field, &'a TextField),
    field: Field,
    its: Option<&'a TextField>,
) {
    if let Some(its) = its {
        add(field, its);
    }
}
