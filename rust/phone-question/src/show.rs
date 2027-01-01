//! Builds the page out of everything that is known.

use std::sync::Arc;

use phone_merge::{ComputerKey, QuestionId};
use phone_views::{ComputerName, Reach};

use crate::{
    events::Field,
    form::{Asked, Form, Kind, Stands},
    half::Fields,
    limits::{MOVES_IN_SILENCE, NOTE},
    machine::{InList, Question},
    page::{
        Along, AnsweredBy, Answering, Armed, Attachment, AttachmentKind, Can, Entry, FormField,
        FormOption, FormRow, Leaves, NotYet, Notice, OptionRow, Page, Recipient, ReviewedDocument,
        Says, Sending, Settled, Silence, Speaker, State, TextField, WaitingNotes, Way, What, Who,
    },
    photos::{Photo, PhotosOf},
    record::{Asks, Closed, Record},
};

impl Page {
    /// Before anything is known.
    pub(crate) fn empty(question: QuestionId) -> Self {
        let not_open = Err(NotYet::NotOpen);
        Self {
            number: 0,
            question,
            who: None,
            recipient: None,
            computer: None,
            about: None,
            kept: None,
            closed_actions: None,
            previous: None,
            silence: None,
            document: None,
            review_news: None,
            waiting: WaitingNotes::default(),
            proposal: None,
            answering: None,
            answer_photos: None,
            thread: Vec::new(),
            back: None,
            back_photos: None,
            note: None,
            can: Can {
                send: not_open,
                send_words: not_open,
                ask_back: not_open,
                keep: not_open,
                dismiss: not_open,
            },
            state: State::Looking,
            sending: None,
            moving: false,
            armed: None,
            notice: None,
            own_words: Vec::new(),
        }
    }
}

impl Question {
    pub(crate) fn shows(&mut self) -> Page {
        let silence = self.silence();
        let sending = self.sending();
        let record = self.record.as_ref();
        let state = self.state();
        let titles = |round: i64, id: &str| record.and_then(|record| record.title(round, id));
        let fields = self.fields(record, &titles);
        let (back, note) = (fields.back, fields.note);
        // While a reading is under way that may bring the fields back in a moment, nothing is said about the words.
        let own_words = match state {
            State::Looking => Vec::new(),
            _ => self.half.without_field(fields),
        };
        let is_open = self.is_open();
        let is_gone = self.gone;
        let document = record
            .filter(|its| is_open && its.recipient.is_none())
            .and_then(|its| self.document(its));
        let can = self.can();
        let is_armed = can.send.is_ok() && self.armed.is_some_and(|arm| arm.what == Armed::Answer);
        let answering = record
            .filter(|_| is_open)
            .map(|record| self.answering(record, is_armed, document.as_ref()));
        Page {
            number: 0,
            question: self.id.clone(),
            who: record.map(|record| Who {
                fonso: self.around.fonso.clone(),
                is_worker: record.asked_by.is_worker,
            }),
            recipient: record
                .and_then(|its| its.recipient.as_ref())
                .map(|its| Recipient {
                    fonso: self.around.recipient.clone(),
                    name: (self.around.recipient.as_ref())
                        .and_then(|asker| asker.name.clone())
                        .or_else(|| its.name.clone()),
                }),
            computer: (self.place.as_ref())
                .filter(|_| record.is_some() && self.around.computers.len() > 1)
                .and_then(|place| self.name(place)),
            about: record.map(|record| record.about.clone()),
            kept: record.and_then(|record| record.kept.clone()),
            closed_actions: self.closed_actions(),
            previous: record
                .filter(|_| is_open)
                .and_then(|record| record.previous.clone()),
            silence,
            document,
            review_news: None,
            waiting: record.map_or_else(WaitingNotes::default, |its| self.waiting_notes(its)),
            proposal: self.proposes(record),
            answering,
            answer_photos: (self.shows_photos(PhotosOf::Answer)).filter(|_| is_open || is_gone),
            thread: self.thread(),
            back: back.then(|| self.field(&Field::Back)),
            back_photos: self
                .shows_photos(PhotosOf::Back)
                .filter(|_| back || is_gone),
            note: note.then(|| self.field(&Field::Note)),
            can,
            state,
            sending,
            moving: is_open && self.listed == InList::Yes { moving: true },
            armed: self.armed.map(|armed| armed.what),
            notice: self.notice.clone().or_else(|| {
                self.half
                    .pending_again
                    .filter(|_| self.tap.as_ref().is_none_or(|tap| tap.in_doubt))
                    .map(|pending| Notice::Settling(pending.action.what()))
            }),
            own_words,
        }
    }

    fn sending(&mut self) -> Option<Sending> {
        let tap = self.tap.as_ref().filter(|tap| !tap.in_doubt)?;
        let moving_since = tap.moving_since.filter(|_| tap.progress.is_moving);
        Some(Sending {
            what: tap.what,
            brings_photos: (tap.progress.brings_photos).then(|| tap.how_far.unwrap_or_default()),
            can_be_taken_back: tap.progress.can_be_taken_back,
            waits_for_a_move: moving_since
                .is_some_and(|since| self.turn.has_come(since.saturating_add(MOVES_IN_SILENCE))),
        })
    }

    fn state(&self) -> State {
        let name = |key: Option<&ComputerKey>| key.and_then(|key| self.name(key));
        if self.gone {
            let only =
                || (self.around.computers.first()).filter(|_| self.around.computers.len() == 1);
            let had_it = self.place.as_ref().or(self.sender());
            return State::Gone {
                computer: name(had_it.or_else(|| only().map(|computer| &computer.key))),
            };
        }
        let Some(record) = &self.record else {
            return match &self.away {
                Some(computer) => State::Away {
                    computer: name(computer.as_ref()),
                },
                None => State::Looking,
            };
        };
        let Some(closed) = &record.closed else {
            return match self.is_on_its_way(What::Answer) {
                true if self.is_in_doubt() => State::Unsure,
                true => State::Sending,
                false => State::Open,
            };
        };
        State::Settled(match closed {
            Closed::Answered {
                whole,
                is_delivered,
            } => {
                let is_ours = self.ours.is_some_and(|(revision, round)| {
                    round == record.round()
                        && (round.is_some() || record.revision == Some(revision))
                });
                let by = if record.recipient.is_some() {
                    Some(AnsweredBy::AnotherFonso)
                } else if is_ours {
                    Some(AnsweredBy::Here)
                } else {
                    (self.has_been_open()).then_some(AnsweredBy::Elsewhere)
                };
                Settled::Answered {
                    by,
                    answer: whole.clone(),
                    is_delivered: *is_delivered,
                }
            }
            Closed::WentAhead { whole } => Settled::WentAhead {
                answer: whole.clone(),
            },
            Closed::Dismissed { note } => Settled::Dismissed { note: note.clone() },
            Closed::Canceled(why) => Settled::Canceled(why.clone()),
        })
    }

    fn name(&self, key: &ComputerKey) -> Option<Arc<ComputerName>> {
        let mut computers = self.around.computers.iter();
        computers
            .find(|computer| computer.key == *key)
            .map(|computer| computer.name.clone())
    }

    fn silence(&mut self) -> Option<Silence> {
        let record = self.record.as_ref().filter(|_| self.is_open())?;
        // Whether that Fonso answers in time is nothing that the person has to know.
        if record.recipient.is_some() {
            return None;
        }
        if record.about.damage {
            return Some(Silence::NeverAhead);
        }
        let Some(at) = record.proceeds_at else {
            return Some(Silence::Waits);
        };
        Some(if self.turn.has_come_by_day(at) {
            Silence::AheadAnyTime
        } else {
            Silence::AheadAt(at)
        })
    }

    fn thread(&self) -> Vec<Entry> {
        let Some(record) = &self.record else {
            return Vec::new();
        };
        let entries = record.thread.iter().map(|said| Entry {
            who: said.who.clone(),
            says: said.says.clone(),
            at: said.at,
            attachments: said.attachments.clone(),
            way: (said.who == Speaker::Person)
                .then(|| said.reached_at.map_or(Way::Sent, Way::Reached)),
        });
        let asked = self.half.asked_back.last();
        let on_its_way = asked.filter(|_| self.is_on_its_way(What::AskBack));
        let on_its_way = on_its_way.map(|asked| Entry {
            who: Speaker::Person,
            says: Says::Typed(asked.text.as_str().into()),
            at: Some(asked.at),
            attachments: asked.photos.iter().map(on_its_way_too).collect(),
            way: Some(Way::OnItsWay),
        });
        entries.chain(on_its_way).collect()
    }

    fn answering(
        &self,
        record: &Record,
        is_armed: bool,
        document: Option<&ReviewedDocument>,
    ) -> Answering {
        match &record.asks {
            Asks::Cannot(why) => Answering::Cannot(why.clone()),
            Asks::Proposal(_) => Answering::Proposal {
                reply: self.field(&Field::Reply),
                reply_limit: phone_hiring::REPLY,
                reply_is_too_long: !self.reply_fits(),
            },
            Asks::Plain(options) => {
                let chosen = self.half.chosen(options).map(|option| &option.label);
                let notes = match document.map(|document| &document.along) {
                    Some(Along::Go(count)) => *count,
                    _ => Default::default(),
                };
                let leaves = Leaves {
                    text: !self.half.words.trim().is_empty(),
                    notes,
                };
                let options = options.iter().map(|option| OptionRow {
                    label: option.label.clone(),
                    description: option.description.clone(),
                    tradeoff: option.tradeoff.clone(),
                    is_recommended: option.is_recommended,
                    is_chosen: chosen == Some(&option.label),
                    leaves: (is_armed && chosen == Some(&option.label)).then_some(leaves),
                });
                Answering::Plain {
                    options: options.collect(),
                    words: self.field(&Field::Words),
                }
            }
            Asks::Form(form) => {
                let rounds = record.rounds.iter();
                let shown_above = record
                    .previous
                    .as_ref()
                    .and_then(crate::Previous::earlier_round);
                let earlier = rounds
                    .filter(|round| round.round < form.round && Some(round.round) != shown_above);
                let rows = form.questions.iter();
                Answering::Form {
                    questions: rows.map(|asked| self.row(form, asked)).collect(),
                    earlier: earlier.cloned().collect(),
                }
            }
        }
    }

    fn row(&self, form: &Form, asked: &Asked) -> FormRow {
        let stands = self.half.stands(form.round, asked, self.mark);
        let problem = asked.judge(&stands).err();
        let text = Field::Question(asked.id.clone());
        let field = match &asked.kind {
            Kind::One(options) | Kind::Several(options) => {
                let (chosen, own) = match &stands {
                    Stands::Options { chosen, own } => (chosen.as_slice(), own.is_some()),
                    _ => (&[][..], false),
                };
                let options = options.iter().map(|option| FormOption {
                    id: option.id.clone(),
                    label: option.label.clone(),
                    detail: option.detail.clone(),
                    is_chosen: chosen.contains(&option.id),
                });
                FormField::Options {
                    options: options.collect(),
                    several: matches!(asked.kind, Kind::Several(_)),
                    own_is_on: own,
                    own: self.field(&Field::Own(asked.id.clone())),
                }
            }
            Kind::Text { limit } => FormField::Text {
                field: self.field(&text),
                limit: *limit,
            },
            Kind::Number(numbers) => {
                let typed = match &stands {
                    Stands::Text(typed) => typed.as_str(),
                    _ => "",
                };
                FormField::Number {
                    field: self.field(&text),
                    unit: numbers.unit.clone(),
                    can_go_up: asked.stepped(typed, true).is_some(),
                    can_go_down: asked.stepped(typed, false).is_some(),
                }
            }
            Kind::Unknown => FormField::Recommended(asked.as_text()),
        };
        FormRow {
            id: asked.id.clone(),
            title: asked.title.clone(),
            subtitle: asked.subtitle.clone(),
            field,
            problem: problem.or_else(|| self.refused.get(&asked.id).cloned()),
        }
    }

    pub(crate) fn field(&self, field: &Field) -> TextField {
        let (number, text) = self.screen.get(field).cloned().unwrap_or_default();
        TextField {
            number,
            text,
            locked: self.is_locked(field),
        }
    }

    /// Gives each field that has to show another text a new number, so that the screen writes it.
    pub(crate) fn follows_the_fields(&mut self) {
        let mut fields = vec![
            (Field::Back, self.half.back.clone()),
            (Field::Note, self.half.note.clone()),
            (Field::AgainNote, self.half.again_note.clone()),
            (Field::Words, self.half.words.clone()),
            (Field::Reply, self.half.reply.clone()),
        ];
        if let Some(form) = self.record.as_ref().and_then(Record::form) {
            for asked in &form.questions {
                match self.half.stands(form.round, asked, self.mark) {
                    Stands::Options { .. } => {
                        let touched = self.half.touched(form.round, &asked.id);
                        let own = touched.map(|touched| touched.own.clone());
                        fields.push((Field::Own(asked.id.clone()), own.unwrap_or_default()));
                    }
                    Stands::Text(text) => fields.push((Field::Question(asked.id.clone()), text)),
                    Stands::Nothing => {}
                }
            }
        }
        for (field, text) in fields {
            let (number, shown) = self.screen.entry(field).or_default();
            if *number == 0 || **shown != *text {
                *number += 1;
                *shown = text.into();
            }
        }
    }

    pub(crate) fn can(&self) -> Can {
        let Some(record) = self.record.as_ref().filter(|_| self.is_open()) else {
            let not_open = Err(NotYet::NotOpen);
            return Can {
                send: not_open,
                send_words: not_open,
                ask_back: not_open,
                keep: not_open,
                dismiss: not_open,
            };
        };
        if record.recipient.is_some() {
            let for_another = Err(NotYet::ForAnotherFonso);
            return Can {
                send: for_another,
                send_words: for_another,
                ask_back: for_another,
                keep: for_another,
                dismiss: for_another,
            };
        }
        let offers = self.offers();
        let now = self.nothing_is_in_the_way();
        let if_offered = |is_offered: bool| {
            if is_offered {
                now
            } else {
                Err(NotYet::NotOffered)
            }
        };
        let has_words = || {
            let is_empty = self.half.back.trim().is_empty();
            if is_empty {
                Err(NotYet::Nothing)
            } else {
                Ok(())
            }
        };
        let note_fits = || {
            let is_new = record.kept.is_none();
            let is_too_long = is_new && self.half.note.trim().chars().count() > NOTE;
            if is_too_long {
                Err(NotYet::HasProblems)
            } else {
                Ok(())
            }
        };
        let has_answer = || match (self.half.answer(record, self.mark), &record.asks) {
            (Some(_), _) => Ok(()),
            (None, Asks::Form(_)) => Err(NotYet::HasProblems),
            (None, _) => Err(NotYet::Nothing),
        };
        let has_revision = if record.revision.is_some() {
            Ok(())
        } else {
            Err(NotYet::CannotAnswer)
        };
        Can {
            send: match record.asks {
                Asks::Cannot(_) => Err(NotYet::CannotAnswer),
                Asks::Proposal(_) => has_revision.and(now),
                _ => (has_revision.and(now))
                    .and_then(|()| has_answer())
                    .and_then(|()| self.photos_may_go(PhotosOf::Answer)),
            },
            send_words: match record.asks {
                Asks::Plain(_) if self.half.words.trim().is_empty() => {
                    (has_revision.and(now)).and(Err(NotYet::Nothing))
                }
                Asks::Plain(_) => {
                    (has_revision.and(now)).and_then(|()| self.photos_may_go(PhotosOf::Answer))
                }
                Asks::Cannot(_) => Err(NotYet::CannotAnswer),
                Asks::Form(_) | Asks::Proposal(_) => Err(NotYet::NotOffered),
            },
            ask_back: (if_offered(offers.ask_back).and_then(|()| has_words()))
                .and_then(|()| self.photos_may_go(PhotosOf::Back)),
            keep: if_offered(offers.keep).and_then(|()| note_fits()),
            dismiss: has_revision.and(if_offered(offers.dismiss)),
        }
    }

    pub(crate) fn nothing_is_in_the_way(&self) -> Result<(), NotYet> {
        if self.tap.is_some() {
            return Err(NotYet::Busy);
        }
        if self.listed == (InList::Yes { moving: true }) {
            return Err(NotYet::Moving);
        }
        let mut computers = self.around.computers.iter();
        let computer = computers.find(|computer| self.place.as_ref() == Some(&computer.key));
        match computer.map(|computer| computer.reach) {
            Some(Reach::NotPaired { .. }) => return Err(NotYet::NotPaired),
            None | Some(Reach::Silent { .. } | Reach::Refused { .. } | Reach::TooOld { .. }) => {
                return Err(NotYet::Unreachable);
            }
            // It's there in a moment, and what is sent waits for it.
            Some(Reach::Answering | Reach::Connecting { .. } | Reach::Updating) => {}
        }
        if self.checking {
            return Err(NotYet::Checking);
        }
        Ok(())
    }

    /// Which fields the page has for what is half written.
    pub(crate) fn fields<'a>(
        &self,
        record: Option<&'a Record>,
        titles: &'a dyn Fn(i64, &str) -> Option<Arc<str>>,
    ) -> Fields<'a> {
        // What was typed before the question went to another Fonso has no field any more, and stands below the page.
        let open =
            record.filter(|record| !self.gone && record.is_open() && record.recipient.is_none());
        let offers = self.offers();
        Fields {
            asks: open.map(|record| &record.asks),
            back: open.is_some() && offers.ask_back,
            note: open.is_some_and(|record| record.kept.is_none()) && offers.keep,
            titles,
        }
    }
}

/// A photo of a question back that isn't there yet. The computer's own word for it comes with the thread.
fn on_its_way_too(photo: &Photo) -> Attachment {
    Attachment {
        review_news: None,
        title: Some(photo.name.as_str().into()),
        kind: AttachmentKind::File,
        mime: Some(photo.mime.as_str().into()),
        bytes: Some(photo.size),
        pixels: None,
        opens: None,
    }
}
