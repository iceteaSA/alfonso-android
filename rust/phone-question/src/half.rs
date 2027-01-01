//! What the person has chosen and typed and not sent. It outlives a new version of the question and the end of the app.
//!
//! Only what the person has touched is here. What they never touched is always the recommendation of the version that the
//! page shows, so it follows a new one by itself.

use std::collections::{BTreeMap, BTreeSet};

use phone_merge::Millis;
use phone_notes::Problem;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::{
    again::{AgainAction, PendingAgain, Reopening},
    answer::{Answer, Given},
    events::{DecimalMark, HalfWritten},
    form::{Asked, Form, Kind, Stands},
    page::{OwnWords, OwnWordsFor},
    photos::{KeptPhotos, Photo},
    record::{Asks, PlainOption, Record},
    spoken::SpokenIn,
};

/// The form in which it's kept.
const VERSION: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Half {
    version: u32,
    /// The version of the question that it was written for.
    pub revision: Option<u64>,
    /// Which reopening it was written in, if any.
    pub reopening: Option<Reopening>,
    /// The chosen option of a plain question. An option has no id, and its label is the question's own word, so only a
    /// print of it is kept.
    pub chosen: Option<u64>,
    /// The own answer to a plain question.
    pub words: String,
    /// What the person says about a no to a proposal.
    pub reply: String,
    /// What was touched in a form.
    pub touched: Vec<Touched>,
    /// The question back.
    pub back: String,
    /// The note for later.
    pub note: String,
    /// The person started editing a note for the closed question.
    pub again_editing: Option<AgainAction>,
    pub again_note: String,
    /// A closed-question action may have gone out, so only a read can settle it after restart.
    pub pending_again: Option<PendingAgain>,
    /// The photos beside the answer.
    pub answer_photos: Vec<Photo>,
    /// The photos beside the question back.
    pub back_photos: Vec<Photo>,
    /// The answers that were sent, until it's certain what became of them. The last one can be on its way. Each earlier
    /// one is in doubt, and could still be the one that arrives.
    pub sent: Vec<Sent>,
    /// The same for the questions back.
    pub asked_back: Vec<AskedBack>,
    /// The notes on the document couldn't be sent, and so the last answer wasn't either. The page has to say it, also when it
    /// was closed meanwhile.
    pub notes_failed: Option<NotesFailed>,
    /// Which parts of the fields came from recordings.
    pub spoken: Vec<SpokenIn>,
}

/// See [`Half::notes_failed`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct NotesFailed {
    /// What the computer has said about them.
    pub problem: Option<Problem>,
}

/// One question of a form that the person has touched.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Touched {
    /// Each round has its own answers, also when a question of the next one has the same id.
    pub round: i64,
    pub id: String,
    /// The options, if the person has chosen.
    pub options: Option<Picked>,
    /// The text or the number, if the person has typed one.
    pub text: Option<String>,
    /// The own words beside options. They stay when the person goes back to an option.
    pub own: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Picked {
    pub ids: BTreeSet<String>,
    /// The own words count.
    pub own: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Sent {
    pub revision: u64,
    pub round: Option<i64>,
    pub answer: SentAnswer,
    /// The ids of the photos that went along.
    pub photos: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum SentAnswer {
    /// The print of the option's label.
    Option(u64),
    Words(String),
    Form(BTreeMap<String, Given>),
    Proposal {
        yes: bool,
        reply: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AskedBack {
    pub text: String,
    pub at: Millis,
    /// The photos that went along.
    pub photos: Vec<Photo>,
    /// Nobody waits for it any more, and its words are the person's again.
    pub is_given_up: bool,
}

impl Half {
    pub fn read(kept: &HalfWritten) -> Self {
        let read: Option<Self> = serde_json::from_slice(kept.bytes()).ok();
        let mut half = read
            .filter(|half| half.version == VERSION)
            .unwrap_or_default();
        // The app ended while it was on its way. If it has arrived, the talk will say so.
        if let Some(asked) = half.asked_back.last_mut()
            && !asked.is_given_up
        {
            asked.is_given_up = true;
            half.back.clone_from(&asked.text);
            half.back_photos.clone_from(&asked.photos);
        }
        half
    }

    pub fn write(&self) -> HalfWritten {
        // The content is made of texts and numbers, for which writing can't fail.
        let bytes = Zeroizing::new(
            serde_json::to_vec(&Self {
                version: VERSION,
                ..self.clone()
            })
            .unwrap_or_default(),
        );
        HalfWritten::new(bytes.as_slice())
    }

    /// Every photo whose bytes are still needed. Those of a question back that is on its way stand beside no field.
    pub fn photos(&self) -> KeptPhotos {
        let on_its_way = self.asked_back.iter().filter(|asked| !asked.is_given_up);
        let on_its_way = on_its_way.flat_map(|asked| &asked.photos);
        KeptPhotos {
            answer: self.answer_photos.clone(),
            back: self.back_photos.iter().chain(on_its_way).cloned().collect(),
        }
    }

    /// Whether there is nothing to keep.
    pub fn is_empty(&self) -> bool {
        let nothing = Self {
            version: self.version,
            revision: self.revision,
            reopening: self.reopening,
            ..Self::default()
        };
        *self == nothing
    }

    /// What was touched of this question, made now if there's nothing yet.
    pub fn touch(&mut self, round: i64, id: &str) -> &mut Touched {
        let is_it = |touched: &Touched| touched.round == round && touched.id == id;
        let place = self.touched.iter().position(is_it).unwrap_or_else(|| {
            self.touched.push(Touched {
                round,
                id: id.to_owned(),
                ..Touched::default()
            });
            self.touched.len() - 1
        });
        &mut self.touched[place]
    }

    pub fn touched(&self, round: i64, id: &str) -> Option<&Touched> {
        let is_it = |touched: &&Touched| touched.round == round && touched.id == id;
        self.touched.iter().find(is_it)
    }

    /// What stands in the fields of a form's question.
    pub fn stands(&self, round: i64, asked: &Asked, mark: DecimalMark) -> Stands {
        let recommended = asked.recommendation(mark);
        let Some(touched) = self.touched(round, &asked.id) else {
            return recommended;
        };
        match recommended {
            Stands::Options { .. } => {
                let Some(picked) = &touched.options else {
                    return recommended;
                };
                // An option that isn't there any more has to be chosen anew: another one in its place would be a guess.
                let ids = asked.options().iter().map(|option| &option.id);
                Stands::Options {
                    chosen: ids.filter(|id| picked.ids.contains(*id)).cloned().collect(),
                    own: picked.own.then(|| touched.own.clone()),
                }
            }
            Stands::Text(recommended) => Stands::Text(touched.text.clone().unwrap_or(recommended)),
            Stands::Nothing => Stands::Nothing,
        }
    }

    /// The option of a plain question that is chosen, if the question still has it.
    pub fn chosen<'a>(&self, options: &'a [PlainOption]) -> Option<&'a PlainOption> {
        let chosen = self.chosen?;
        options.iter().find(|option| print(&option.label) == chosen)
    }

    /// The answer as it would go out now. `None` if something is missing.
    pub fn answer(&self, record: &Record, mark: DecimalMark) -> Option<Answer> {
        match &record.asks {
            // A yes and a no have buttons of their own.
            Asks::Cannot(_) | Asks::Proposal(_) => None,
            Asks::Plain(options) => {
                let words = match self.chosen(options) {
                    Some(option) => option.label.trim(),
                    None => self.words.trim(),
                };
                (!words.is_empty()).then(|| Answer::Words(words.to_owned()))
            }
            Asks::Form(form) => {
                let mut answers = BTreeMap::new();
                for asked in &form.questions {
                    let stands = self.stands(form.round, asked, mark);
                    if let Some(given) = asked.judge(&stands).ok()? {
                        answers.insert(asked.id.clone(), given);
                    }
                }
                Some(Answer::Form(answers))
            }
        }
    }

    /// What is remembered of an answer that goes out.
    pub fn sends(&mut self, answer: &Answer, record: &Record, revision: u64) {
        let is_option = |options: &[PlainOption]| self.chosen(options).is_some();
        let answer = match (answer, &record.asks) {
            (Answer::Words(words), Asks::Plain(options)) if is_option(options) => {
                SentAnswer::Option(print(words))
            }
            (Answer::Words(words), _) => SentAnswer::Words(words.clone()),
            (Answer::Proposal { yes, reply }, _) => SentAnswer::Proposal {
                yes: *yes,
                reply: reply.clone(),
            },
            (Answer::Form(answers), _) => SentAnswer::Form(answers.clone()),
        };
        self.sent.push(Sent {
            revision,
            round: record.round(),
            answer,
            photos: (self.answer_photos.iter())
                .filter(|_| record.proposal().is_none())
                .map(|photo| photo.id.clone())
                .collect(),
        });
    }

    /// The answer was recorded, so it isn't half written any more. Whatever else was typed stays, and so does everything
    /// that belongs to another round.
    pub fn was_recorded(&mut self, sent: &Sent) {
        (self.answer_photos).retain(|photo| !sent.photos.contains(&photo.id));
        match &sent.answer {
            SentAnswer::Option(chosen) => self.chosen = self.chosen.filter(|own| own != chosen),
            SentAnswer::Words(words) => {
                if self.words.trim() == words {
                    self.words.clear();
                }
            }
            SentAnswer::Proposal { reply, .. } => {
                if Some(self.reply.trim()) == reply.as_deref() {
                    self.reply.clear();
                }
            }
            SentAnswer::Form(answers) => {
                for (id, given) in answers {
                    let touched = self.touch(sent.round.unwrap_or_default(), id);
                    touched.options = None;
                    let is_sent = |typed: &str| match given {
                        Given::Text(sent)
                        | Given::Own(sent)
                        | Given::Several {
                            own: Some(sent), ..
                        } => typed.trim() == sent,
                        Given::Number(sent) => crate::form::read(typed) == Some(*sent),
                        Given::Option(_) | Given::Several { own: None, .. } => false,
                    };
                    if touched.text.as_deref().is_some_and(is_sent) {
                        touched.text = None;
                    }
                    if is_sent(&touched.own) {
                        touched.own.clear();
                    }
                }
                self.tidy();
            }
        }
    }

    /// Leaves out what says nothing.
    pub fn tidy(&mut self) {
        self.touched.retain(|touched| {
            touched.options.is_some() || touched.text.is_some() || !touched.own.is_empty()
        });
    }

    /// The typed words that no field of the page shows, so that the page can show them as the person's own.
    pub fn without_field(&self, page: Fields<'_>) -> Vec<OwnWords> {
        let mut found = Vec::new();
        let mut add = |what: OwnWordsFor, text: &str| {
            if !text.trim().is_empty() {
                let text = text.into();
                found.push(OwnWords { what, text });
            }
        };
        if !matches!(page.asks, Some(Asks::Plain(_))) {
            add(OwnWordsFor::Answer, &self.words);
        }
        if !matches!(page.asks, Some(Asks::Proposal(_))) {
            add(OwnWordsFor::Reply, &self.reply);
        }
        for touched in &self.touched {
            let form = page.form().filter(|form| form.round == touched.round);
            let asked = form.and_then(|form| form.find(&touched.id));
            let what = || OwnWordsFor::Question {
                title: (page.titles)(touched.round, &touched.id),
            };
            let (has_text, has_own) = match asked.map(|asked| &asked.kind) {
                Some(Kind::Text { .. } | Kind::Number(_)) => (true, false),
                Some(Kind::One(_) | Kind::Several(_)) => (false, true),
                Some(Kind::Unknown) | None => (false, false),
            };
            if !has_text {
                add(what(), touched.text.as_deref().unwrap_or_default());
            }
            if !has_own {
                add(what(), &touched.own);
            }
        }
        if !page.back {
            add(OwnWordsFor::Back, &self.back);
        }
        if !page.note {
            add(OwnWordsFor::Note, &self.note);
        }
        found
    }

    /// Deletes what [`without_field`](Self::without_field) lists, and the choices that went with it.
    pub fn delete_without_field(&mut self, page: Fields<'_>) {
        if !matches!(page.asks, Some(Asks::Plain(_))) {
            self.words.clear();
            self.chosen = None;
        }
        if !matches!(page.asks, Some(Asks::Proposal(_))) {
            self.reply.clear();
        }
        let form = page.form();
        self.touched.retain_mut(|touched| {
            let form = form.filter(|form| form.round == touched.round);
            match form
                .and_then(|form| form.find(&touched.id))
                .map(|asked| &asked.kind)
            {
                Some(Kind::Text { .. } | Kind::Number(_)) => touched.own.clear(),
                Some(Kind::One(_) | Kind::Several(_)) => touched.text = None,
                Some(Kind::Unknown) | None => return false,
            }
            true
        });
        self.tidy();
        if !page.back {
            self.back.clear();
        }
        if !page.note {
            self.note.clear();
        }
    }
}

impl HalfWritten {
    /// Whether there is still a draft besides the last answer, when its request has gone out.
    /// Unreadable records are counted because they might still hold the person's only copy.
    pub fn has_draft_after_dispatch(&self) -> bool {
        let Ok(mut half) = serde_json::from_slice::<Half>(self.bytes()) else {
            return true;
        };
        if half.version != VERSION {
            return true;
        }
        let Some(sent) = half.sent.pop() else {
            return true;
        };
        half.was_recorded(&sent);
        half.chosen.is_some()
            || !half.words.trim().is_empty()
            || !half.reply.trim().is_empty()
            || !half.touched.is_empty()
            || !half.back.trim().is_empty()
            || !half.note.trim().is_empty()
            || !half.answer_photos.is_empty()
            || !half.back_photos.is_empty()
    }
}

/// Which fields the page has.
#[derive(Clone, Copy)]
pub(crate) struct Fields<'a> {
    /// How the question is answered, if it can be answered now.
    pub asks: Option<&'a Asks>,
    pub back: bool,
    pub note: bool,
    /// The title of a form's question, if any version that is known has it.
    pub titles: &'a dyn Fn(i64, &str) -> Option<std::sync::Arc<str>>,
}

impl<'a> Fields<'a> {
    fn form(self) -> Option<&'a Form> {
        match self.asks {
            Some(Asks::Form(form)) => Some(form),
            _ => None,
        }
    }
}

/// A number made from a text, by which the same text is recognized again. It's written to the disk, so it has to come out
/// the same in every version of the app, which Rust's own hasher doesn't promise. This is the hash FNV-1a. It protects
/// nothing.
pub(crate) fn print(text: &str) -> u64 {
    text.trim()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |print, byte| {
            (print ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}
