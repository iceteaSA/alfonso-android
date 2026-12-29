//! The loop's part: what the commands, the storage and the driver say goes to [`Voicing`], and what it wants done goes out.

use std::collections::BTreeSet;

use chat_outbox::{ComputerId, FonsoId, Now};
use phone_feature::Offer;
use phone_feature::causes::KnownNames;
use phone_notes::Record as NotesRecord;
use phone_store::{Draft, Error, Field, KeptNotes};
use phone_views::ComputerKey;
use phone_voice::{RecordingId, Strip};

use super::storing::{Became, FoundVoice, VoiceJob, VoiceStored};
use super::{Fields, OnVoice, Place, ToDo, VoiceNews, Voicing, measuring, nobody_there};
use crate::clock::Time;
use crate::fields::{FieldFacts, FieldsFacts, OpenField, StandsThere};
use crate::kotlin::{CommandId, End, Refused, View};
use crate::storing::Job;
use crate::work::Work;

pub(super) fn now_of(time: Time) -> Now {
    Now {
        steady: time.steady,
        real: time.lasting,
    }
}

/// Whether this can be the name of a file in the folder and nothing else.
fn is_a_name(id: &RecordingId) -> bool {
    let is_good = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    let name = id.as_str();
    !name.is_empty() && name.len() <= 64 && name.bytes().all(is_good)
}

impl Work {
    fn voicing(&mut self, now: Time, tell: impl FnOnce(&mut Voicing)) {
        if let Some(voicing) = &mut self.voicing {
            voicing.now = now;
            tell(voicing);
        }
    }

    /// Goes on with what the last core has left.
    pub(crate) fn begins_to_listen(&mut self, found: FoundVoice, notes: &[KeptNotes], now: Time) {
        let in_notes = notes.iter();
        let in_notes = in_notes.map(|kept| NotesRecord::new(kept.record.clone()).recordings());
        let (mut in_drafts, mut gone) = (Vec::new(), Vec::new());
        for (drafts, sets) in in_notes {
            in_drafts.extend(drafts);
            gone.extend(sets);
        }
        let folder = self.voice_folder.clone();
        let voicing = Voicing::start(found, (in_drafts, gone), folder, now);
        self.voicing = Some(voicing);
    }

    // What comes in

    /// The person does something with a voice message, or the recorder says something.
    pub(crate) fn on_voice(&mut self, id: CommandId, input: OnVoice, again: bool, now: Time) {
        if self.voicing.is_none() {
            return self.reply(id, End::NotSent);
        }
        match input {
            // An earlier core has heard the finger, and it has long gone.
            OnVoice::Begin { .. } if again => return self.reply(id, End::NotSent),
            OnVoice::Begin { recording, .. } if !is_a_name(&recording) => {
                return self.reply(id, End::Refused(Refused::Malformed));
            }
            OnVoice::Begin {
                recording,
                field,
                cursor,
            } => {
                if self.has_a_call() {
                    // There's one microphone.
                    return self.reply(id, End::Refused(Refused::NotNow));
                }
                let open = self.open_fields();
                let open = open.iter().filter(|open| open.is_free);
                let mut open = open.filter_map(|open| Some((&open.place, open.speaker()?)));
                let Some((place, (fonso, computer))) =
                    open.find(|(place, _)| super::WritingField::from(*place) == field)
                else {
                    return self.reply(id, End::Refused(Refused::NotNow));
                };
                // It's answered as soon as it's known whether something is recorded.
                return self.voicing(now, |voicing| {
                    voicing.begins(id, (recording, place, cursor), fonso, computer);
                });
            }
            OnVoice::LetGo(recording) => self.voicing(now, |voicing| {
                voicing.tell(phone_voice::Event::LetGo(recording.clone()));
                if again {
                    // The app has ended before the finger's word was written down, so the recording counts as one that was cut off.
                    // But the person has asked for the words.
                    voicing.tell(phone_voice::Event::Use(recording));
                }
            }),
            OnVoice::CutOff(recording) => self.voicing(now, |voicing| {
                voicing.tell(phone_voice::Event::CutOff(recording));
            }),
            OnVoice::NoMicrophone(recording) => self.voicing(now, |voicing| {
                voicing.recorder.remove(&recording);
                voicing.tell(phone_voice::Event::NoMicrophone(recording));
            }),
            OnVoice::IsOff(recording) => self.voicing(now, |voicing| voicing.is_off(recording)),
            OnVoice::Discard(recording) => self.voicing(now, |voicing| {
                voicing.tell(phone_voice::Event::Discard(recording));
            }),
            OnVoice::Use(recording) => self.voicing(now, |voicing| {
                voicing.tell(phone_voice::Event::Use(recording));
            }),
        }
        self.reply(id, End::Done);
    }

    /// Nothing but the time has come.
    pub(crate) fn voice_tick(&mut self, now: Time) {
        let is_due = |voicing: &Voicing| voicing.wake_at().is_some_and(|at| at <= now.steady);
        if self.voicing.as_ref().is_some_and(is_due) {
            self.voicing(now, |voicing| voicing.tick(now));
        }
    }

    /// A call begins, and there's one microphone. What was said until now is offered.
    pub(crate) fn cuts_the_recording_off(&mut self, now: Time) {
        self.voicing(now, |voicing| {
            let running = voicing.recorder.iter().filter(|(_, until)| until.is_none());
            let running: Vec<_> = running.map(|(id, _)| id.clone()).collect();
            for id in running {
                voicing.tell(phone_voice::Event::CutOff(id));
            }
        });
    }

    /// No recording has the microphone, as far as the recorder has said so. After five seconds nobody waits for its word any more.
    pub(crate) fn microphone_is_free(&self) -> bool {
        (self.voicing.as_ref()).is_none_or(|voicing| voicing.recorder.is_empty())
    }

    pub(crate) fn voice_hears(&mut self, news: VoiceNews, now: Time) {
        self.voicing(now, |voicing| voicing.hears(news));
    }

    pub(crate) fn was_measured(&mut self, measured: measuring::Measured, now: Time) {
        self.measuring.is_done();
        self.voicing(now, |voicing| voicing.was_measured(measured));
    }

    pub(crate) fn voice_was_stored(&mut self, stored: VoiceStored, now: Time) {
        match stored {
            VoiceStored::Written(number, stored) => {
                self.has_written(&stored);
                let event = match stored {
                    Ok(()) => phone_voice::Event::Stored(number),
                    Err(_) => phone_voice::Event::NotStored(number),
                };
                self.voicing(now, |voicing| voicing.tell(event));
            }
            VoiceStored::Said(id, place, became) => {
                // Only one that is sealed has to wait for the key, and that's no fault of the storage.
                if !matches!(became, Err(Error::Locked)) {
                    self.has_written(&became);
                }
                if let Ok(Became::Stands(edition)) = &became {
                    self.fields.are(edition.clone());
                }
                self.voicing(now, |voicing| match became {
                    Ok(Became::Stands(_)) => voicing.is_placed(id),
                    Ok(Became::FieldIsGone) => voicing.hears(VoiceNews::FieldIsGone(place)),
                    Err(_) => voicing.hears(VoiceNews::Placed(id, false)),
                });
            }
        }
    }

    /// The storage has kept the words that the person has typed for a message, or couldn't.
    pub(crate) fn draft_was_kept(
        &mut self,
        id: CommandId,
        field: Field,
        draft: &Draft,
        kept: Result<Vec<RecordingId>, Error>,
        now: Time,
    ) {
        self.has_written(&kept);
        // Also when the storage is full: the words stand in the field all the same. Only over an older edition they aren't those that count.
        if kept != Err(Error::OldEdition) {
            self.stands_in_a_field(field.clone(), StandsThere::of(draft), now);
        }
        let end = match kept {
            Ok(recordings) => {
                let holds = VoiceNews::Holds(Fields::Message(field), recordings);
                self.voice_hears(holds, now);
                End::Done
            }
            Err(Error::OldEdition) => End::Refused(Refused::Changed),
            Err(Error::Full) => End::Refused(Refused::StorageFull),
            Err(_) => End::Refused(Refused::Storage),
        };
        self.reply(id, end);
    }

    /// Messages with the words of these fields are on the storage.
    pub(crate) fn were_sent(&mut self, fields: Vec<Field>, now: Time) {
        for field in &fields {
            self.stands_in_a_field(field.clone(), StandsThere::default(), now);
        }
        self.voicing(now, |voicing| {
            for field in fields {
                voicing.was_sent(field);
            }
        });
    }

    // What goes out

    /// Brings the voice messages in line with everything else, and the fields on the screen with them.
    pub(crate) fn look_at_voice(&mut self, now: Time) {
        let Some(meeting) = &self.meeting else {
            return;
        };
        let computers = meeting.computers_for_chats().into_iter();
        let computers = computers
            .map(|its| {
                let refuses_phone = meeting.refuses_phone(&its.key);
                (its.key, its.session, refuses_phone)
            })
            .collect();
        let computer_of = |fonso: &FonsoId| {
            let on = meeting.chat_of(&fonso.as_str().into()).on?;
            Some(ComputerId::new(on.as_str()))
        };
        if let Some(voicing) = &mut self.voicing {
            voicing.now = now;
            voicing.sees(computers);
            voicing.follows_the_fonsos(computer_of);
        }
        let open = self.open_fields();
        let whose: BTreeSet<_> = open.iter().filter_map(OpenField::speaker).collect();
        self.voicing(now, |voicing| voicing.are_open(whose));
        self.does_what_voicing_wants(now);
        let fields = open.into_iter().map(|its| self.facts_of(its));
        self.fields.now = FieldsFacts {
            fields: fields.collect(),
        };
    }

    /// Does what [`Voicing`] has on its list. That can lead to more of it, so it goes on until the list stays empty.
    pub(crate) fn does_what_voicing_wants(&mut self, now: Time) {
        loop {
            let waits: Vec<_> = (self.voicing.iter())
                .flat_map(|voicing| voicing.waits().map(|(place, _)| place))
                .collect();
            if let Some(doing) = &mut self.doing {
                doing.waits_for_words(&waits, now.now());
            }
            self.carry(now);
            let Some(voicing) = &mut self.voicing else {
                return;
            };
            let list = std::mem::take(&mut voicing.list);
            if list.is_empty() {
                return;
            }
            for what in list {
                self.does_for_voicing(what, now);
            }
        }
    }

    fn does_for_voicing(&mut self, what: ToDo, now: Time) {
        match what {
            ToDo::Job(job) => self.job(Job::Voice(job)),
            ToDo::Reply(id, end) => self.reply(id, end),
            ToDo::Recorder(order) => self.shared.record(order),
            ToDo::Measure(job) => {
                if let Err(job) = self.measuring.give(job) {
                    self.voicing(now, |voicing| voicing.measures_later(job.id));
                }
            }
            ToDo::Call(number, computer, call, piece) => match &mut self.doing {
                Some(doing) => doing.calls_for_voicing(number, computer, call, piece),
                None => self.voice_hears(VoiceNews::Ended(number, nobody_there()), now),
            },
            ToDo::Say(say) => {
                let is_taken =
                    (self.doing.as_mut()).is_some_and(|doing| doing.says(&say, now.now()));
                if !is_taken {
                    self.job(Job::Voice(VoiceJob::Say(say)));
                }
            }
        }
    }

    // The fields on the screen

    /// The fields on the screen into which the person can write, also under a page that only covers them.
    fn open_fields(&self) -> Vec<OpenField> {
        let (Some(meeting), Some(doing)) = (&self.meeting, &self.doing) else {
            return Vec::new();
        };
        let fields = match &self.view {
            View::Question => doing.fields_of_the_question(),
            View::Notes | View::Version => doing.fields_of_the_notes(),
            View::Room(room) => {
                let fonso = meeting.listener_in(room);
                vec![OpenField::of(Field::Room(room.clone()), fonso)]
            }
            _ => {
                let chatting = self.chats.chatting.as_ref();
                let fonso = chatting.and_then(|chatting| chatting.whose_is_open()?.fonso());
                let field =
                    fonso.map(|its| OpenField::of(Field::Fonso(its.clone()), Some(its.clone())));
                field.into_iter().collect()
            }
        };
        let on_its_computer = |mut its: OpenField| {
            its.computer = (its.fonso.as_ref()).and_then(|fonso| meeting.chat_of(fonso).on);
            its
        };
        fields.into_iter().map(on_its_computer).collect()
    }

    fn facts_of(&self, open: OpenField) -> FieldFacts {
        let strip: Option<Strip> = (self.voicing.as_ref()).and_then(|its| its.strip(&open.place));
        let (offers, trouble) = match &strip {
            Some(Strip::Failed { failure, .. }) => {
                let trouble = failure.answered_on.as_ref().and_then(|computer| {
                    let computer = ComputerKey::from(computer.as_str());
                    let names = KnownNames::new(self.features.facts(), &computer);
                    let mut view = names.view(phone_wire::services::COLLICULUS);
                    view.language = self.app_language;
                    view.fonso = open.fonso.as_ref().map(|fonso| fonso.as_str());
                    failure.trouble(&view)
                });
                (Some(failure.offers()), trouble)
            }
            _ => (None, None),
        };
        let (in_room, left, too_many_bytes) = match &open.place {
            Place::Message(field) => self.facts_of_words(field),
            Place::Question(..) | Place::Note(..) => (None, None, None),
        };
        FieldFacts {
            in_room,
            left,
            too_many_bytes,
            offers,
            trouble,
            field: (&open.place).into(),
            edition: open
                .edition
                .unwrap_or_else(|| self.fields.edition(&open.place)),
            has_button: open.is_free
                && open.speaker().is_some()
                && !self.has_a_call()
                && self.takes_speech(open.computer.as_ref()),
            strip,
        }
    }

    /// Whether what's said for a Fonso on this computer can become text, as far as anybody can say. Otherwise a button to speak would ask
    /// Android for the microphone for nothing.
    fn takes_speech(&self, computer: Option<&ComputerKey>) -> bool {
        let offers = computer.and_then(|its| self.settled_offers.get(its));
        offers.is_none_or(|its| its.all_of(&phone_voice::NEEDED) != Offer::No)
    }

    /// The recordings that aren't text yet and that go with this computer, or all of them.
    pub(crate) fn unheard(&self, computer: Option<&ComputerKey>) -> usize {
        let waits = self.voicing.iter().flat_map(Voicing::waits);
        waits
            .filter(|(_, home)| computer.is_none_or(|its| its == home))
            .count()
    }
}
