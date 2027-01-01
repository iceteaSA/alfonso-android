//! All recordings: takes an event, applies it, and then looks at what is due.

use std::collections::{BTreeMap, BTreeSet};

use chat_outbox::{ComputerId, FonsoId, Millis, NotRun, Now, Outcome, Standing};
use phone_wire::OnAMove;
use phone_wire::services::{COLLICULUS, STRIATUM};
use speech_hints::Context;
use upload_pieces::UploadRefusal;
use upload_pieces::{ANSWER, LEAST_PIECE, NEXT_TRY, NextPiece, Piece, PieceForm, Speed, There};

use crate::clock::Clock;
use crate::events::{
    Action, Call, CallId, Change, Event, Field, Found, Gone, NotBegun, RecordingId, Stopped, Strip,
    Write, WriteId,
};
use crate::failure::{Failure, Why, is_about_the_file, is_not_offered};
use crate::limits::{
    GOES_ON, JOB, KEPT, LARGEST_PIECE, LONGEST, LOOK_AGAIN, PATIENCE, PIECE_AS_TEXT, SHORTEST,
    length_of,
};
use crate::lists::{Key, Lists};
use crate::recording::{Alternatives, Choice, Job, JobEngine, Kept, Recording, Step, Upload, read};
use crate::wire::{self, JobIs, Order, Privacy, Refusal, Sound};

const OTHER_COMPUTERS: Millis = 5_000;

/// The voice messages of the app. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Voice {
    recordings: BTreeMap<RecordingId, Recording>,
    lists: Lists,
    computers: BTreeMap<ComputerId, Computer>,
    flights: BTreeMap<CallId, Flight>,
    /// What each field was told last.
    shown: BTreeMap<Field, Strip>,
    /// After a write that failed, the next one isn't before this.
    storage_at: Option<Millis>,
    clock: Clock,
    actions: Vec<Action>,
    last_number: u64,
}

/// What a caller has to know of a recording that somebody still needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recorded<'a> {
    /// Its id.
    pub id: &'a RecordingId,
    /// Where its words go, or where they stand.
    pub field: &'a Field,
    /// The Fonso whose words help to understand it.
    pub fonso: &'a FonsoId,
    /// The computer where this Fonso is.
    pub home: &'a ComputerId,
    /// Its words stand in the field. Until then nothing but the recording has them.
    pub is_in_field: bool,
}

#[derive(Debug)]
struct Computer {
    standing: Standing,
    speed: Speed,
    /// See [`Event::Carries`]. `None` until it was said in this session.
    carries: Option<Option<u64>>,
}

impl Default for Computer {
    fn default() -> Self {
        Self {
            standing: Standing::Away,
            speed: Speed::new(LARGEST_PIECE),
            carries: None,
        }
    }
}

impl Computer {
    /// How the next piece goes, and how large it may be.
    fn piece(&self) -> (PieceForm, u64) {
        let speed = self.speed.piece();
        match self.carries {
            None => (PieceForm::Raw, speed),
            Some(Some(most)) if most > 0 => (PieceForm::Raw, speed.min(most)),
            Some(_) => {
                let form = PieceForm::Base64(wire::PIECE_MEMBER);
                (form, speed.min(PIECE_AS_TEXT))
            }
        }
    }
}

/// A call that has no answer yet.
#[derive(Debug)]
struct Flight {
    computer: ComputerId,
    /// It counts as lost after this.
    until: Millis,
    /// When it has left.
    since: Millis,
    about: About,
}

#[derive(Clone, Debug)]
enum About {
    List(Key),
    Recording(RecordingId, What),
}

/// A call about a recording.
#[derive(Clone, Debug)]
enum What {
    Select {
        under: Privacy,
    },
    SelectElsewhere,
    Begin,
    Piece {
        upload: String,
        offset: u64,
        length: u64,
    },
    UploadStatus {
        upload: String,
    },
    Commit {
        upload: String,
    },
    Submit,
    Status,
    Result,
    Cancel,
}

impl What {
    fn is_about_the_upload(&self) -> bool {
        matches!(
            self,
            Self::Begin | Self::Piece { .. } | Self::UploadStatus { .. } | Self::Commit { .. }
        )
    }
}

/// How a call has ended, as far as it matters to every one of them.
enum Heard<'a> {
    Answer(&'a str),
    Refused(Refusal),
    /// It surely didn't run, and it can go once more.
    DidNotRun,
    /// It surely didn't run, and never will like this.
    NotOffered,
    TooLarge,
    /// Nobody knows.
    Lost,
    /// It has run, and its answer can't come.
    LeftOut,
}

fn heard(outcome: &Outcome) -> Heard<'_> {
    match outcome {
        Outcome::Answered(body) => Heard::Answer(body),
        Outcome::Refused { code, detail } => {
            // Nothing of the service has seen these, or it has saved nothing of them because the Fonso is moving.
            let is_moving = matches!(
                OnAMove::of(code),
                Some(OnAMove::Frozen | OnAMove::NoSettings | OnAMove::Released)
            );
            let code = &code[..];
            if is_moving
                || matches!(
                    code,
                    "fed_target_unavailable" | "provider_unavailable" | "not_sent"
                )
            {
                Heard::DidNotRun
            } else if code == UploadRefusal::PayloadTooLarge.as_str() {
                Heard::TooLarge
            } else {
                Heard::Refused(Refusal::read(code, detail.as_deref()))
            }
        }
        Outcome::DidNotRun(NotRun::NoConnection | NotRun::NotReady | NotRun::Restoring) => {
            Heard::DidNotRun
        }
        Outcome::DidNotRun(NotRun::TooLarge) => Heard::TooLarge,
        Outcome::DidNotRun(NotRun::NotOffered) => Heard::NotOffered,
        Outcome::Unknown => Heard::Lost,
        Outcome::LeftOut => Heard::LeftOut,
    }
}

impl Voice {
    /// Goes on where the app was when it ended. What has to be done at once comes with the first [`handle`](Self::handle),
    /// and [`wake_at`](Self::wake_at) asks for it.
    ///
    /// Every computer that isn't paired any more has to be mentioned with [`Standing::NotPaired`].
    pub fn start(found: Found, now: Now) -> Self {
        let mut its = Self {
            recordings: BTreeMap::new(),
            lists: Lists::default(),
            computers: BTreeMap::new(),
            flights: BTreeMap::new(),
            shown: BTreeMap::new(),
            storage_at: None,
            clock: Clock::new(now),
            actions: Vec::new(),
            last_number: 0,
        };
        for (computer, fonso, record) in &found.lists {
            its.lists.found((computer.clone(), fonso.clone()), record);
        }
        for (id, record) in &found.recordings {
            let recording = match read::<Kept>(record) {
                Some(kept) => its.found(id, kept, &found),
                None => {
                    let mut unreadable = Recording::new(nothing(), now.steady);
                    unreadable.is_over = true;
                    unreadable.gone = Some(Gone::Unknown);
                    unreadable.is_changed = true;
                    unreadable
                }
            };
            its.recordings.insert(id.clone(), recording);
        }
        for (id, _) in &found.files {
            if !its.recordings.contains_key(id) {
                let (id, why) = (id.clone(), Gone::Unknown);
                its.actions.push(Action::Delete { id, why });
            }
        }
        its
    }

    /// What has become of a recording while the app wasn't running.
    fn found(&self, id: &RecordingId, mut kept: Kept, found: &Found) -> Recording {
        let now = self.clock.now;
        let mut is_changed = false;
        if kept.began > now.real {
            // The clock was put back. Its age counts from now on, because nobody knows it any more.
            kept.began = now.real;
            is_changed = true;
        }
        let age = now.real - kept.began;
        let mut its = Recording::new(kept, now.steady.saturating_sub(age));
        its.is_changed = is_changed;
        if matches!(its.kept.step, Step::Retained(_)) {
            return its;
        }
        let file = found.files.iter().find(|(file, _)| file == id);
        let Some((_, bytes)) = file else {
            // Its file goes only when nobody needs the recording any more. So the app has ended between that and the last write.
            drop_it(&mut its, Gone::Discarded, false);
            return its;
        };
        match &its.kept.step {
            Step::Recording if length_of(*bytes) < SHORTEST => {
                drop_it(&mut its, Gone::TooShort, false);
            }
            Step::Recording => {
                its.kept.step = Step::Stopped(Stopped::AppEnded);
                its.is_changed = true;
                self.takes_the_policy(&mut its);
            }
            Step::Working if age > GOES_ON => {
                its.kept.step = Step::Stopped(Stopped::AppEnded);
                its.is_changed = true;
            }
            Step::Text(_) | Step::InField if found.in_fields.contains(id) => {
                its.is_changed |= its.kept.step != Step::InField;
                its.kept.step = Step::InField;
            }
            Step::Text(_) | Step::InField if found.sent.contains(id) => {
                drop_it(&mut its, Gone::Sent, false);
            }
            Step::InField => drop_it(&mut its, Gone::Deleted, false),
            Step::Dropped(why) => {
                let why = *why;
                drop_it(&mut its, why, false);
            }
            Step::Working
            | Step::Text(_)
            | Step::Retained(_)
            | Step::Stopped(_)
            | Step::Failed(_) => {}
        }
        its
    }

    /// Takes one event and says what to do now, in this order.
    ///
    /// `now` is the time at which the event is handled. A steady time earlier than the last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.clock = Clock {
            now: Now {
                steady: self.clock.now.steady.max(now.steady),
                real: now.real,
            },
            wake: None,
            is_tick: matches!(event, Event::Tick),
        };
        match event {
            Event::Begin {
                id,
                field,
                fonso,
                computer,
                hints,
            } => self.begin(id, field, fonso, computer, hints, false),
            Event::BeginRetained {
                id,
                field,
                fonso,
                computer,
            } => {
                self.begin(id, field, fonso, computer, None, true);
            }
            Event::NoMicrophone(id) => {
                if self.step(&id) == Some(&Step::Recording) {
                    self.drop(&id, Gone::NothingRecorded);
                }
            }
            Event::LetGo(id) => self.has_ended(&id, Step::Working),
            Event::CutOff(id) => self.has_ended(&id, Step::Stopped(Stopped::CutOff)),
            Event::Discard(id) => {
                // Words that stand in the field, or are just put there, are the person's own by now. A tap that comes too late says
                // nothing about them.
                let its = self.recordings.get(&id);
                if its.is_some_and(|its| {
                    !matches!(its.kept.step, Step::InField | Step::Retained(_)) && !its.is_inserting
                }) {
                    self.drop(&id, Gone::Discarded);
                }
            }
            Event::Use(id) => self.goes_on(&id),
            Event::Measured { id, bytes, sha256 } => self.measured(&id, Sound { bytes, sha256 }),
            Event::NotReadable(id) => self.not_readable(&id),
            Event::Placed(id) => {
                if let Some(its) = self.recordings.get_mut(&id)
                    && matches!(its.kept.step, Step::Text(_))
                {
                    its.kept.step = Step::InField;
                    its.is_inserting = false;
                    its.is_changed = true;
                }
            }
            Event::NotPlaced(id) => {
                let now = self.clock.now.steady;
                if let Some(its) = self.recordings.get_mut(&id)
                    && its.is_inserting
                {
                    its.is_inserting = false;
                    its.pause.pauses(now);
                }
            }
            Event::Holds { field, recordings } => {
                self.words_go(&field, Gone::Deleted, |id| !recordings.contains(id));
            }
            Event::Sent(field) => self.words_go(&field, Gone::Sent, |_| true),
            Event::FieldGone(field) => {
                let its = self.recordings.iter();
                let its = its.filter(|(_, its)| its.kept.field == field);
                let ids: Vec<_> = its.map(|(id, _)| id.clone()).collect();
                for id in ids {
                    self.drop(&id, Gone::FieldGone);
                }
            }
            Event::FieldsGone(fields) => {
                let ids: Vec<_> = self
                    .recordings
                    .iter()
                    .filter(|(_, its)| fields.contains(&its.kept.field))
                    .map(|(id, _)| id.clone())
                    .collect();
                for id in ids {
                    self.drop(&id, Gone::FieldGone);
                }
            }
            Event::ForgetRetained(ids) => {
                for id in ids {
                    if self.recordings.get(&id).and_then(retained).is_some() {
                        self.drop(&id, Gone::Deleted);
                    }
                }
            }
            Event::Opened { fonso, computer } => self.lists.read_again((computer, fonso)),
            Event::Lives { fonso, computer } => self.lives(&fonso, &computer),
            Event::Computer(computer, standing) => self.computer(computer, standing),
            Event::Carries {
                computer,
                max_bytes,
            } => {
                self.computers.entry(computer).or_default().carries = Some(max_bytes);
            }
            Event::Leaves(number) => {
                if let Some(flight) = self.flights.get_mut(&number) {
                    flight.since = self.clock.now.steady;
                }
            }
            Event::Ended(number, outcome) => self.ended(number, &outcome),
            Event::Stored(number) => self.stored(number, true),
            Event::NotStored(number) => self.stored(number, false),
            Event::Tick => {}
        }
        self.finish()
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait for.
    /// Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.clock.wake
    }

    /// What stands in place of this field. `None` when it's just a field.
    pub fn strip(&self, field: &Field) -> Option<Strip> {
        self.shown.get(field).cloned()
    }

    /// The home of the recording shown in this field, not the home of its next recording.
    pub fn home_of(&self, strip: &Strip) -> Option<&ComputerId> {
        let id = match strip {
            Strip::Recording { id, .. }
            | Strip::Working(id)
            | Strip::Stopped { id, .. }
            | Strip::Failed { id, .. } => id,
        };
        self.recordings.get(id).map(|its| &its.kept.home)
    }

    /// Every recording that somebody still needs.
    pub fn recordings(&self) -> impl Iterator<Item = Recorded<'_>> {
        let needed = self.recordings.iter().filter(|(_, its)| its.gone.is_none());
        needed.map(|(id, its)| Recorded {
            id,
            field: &its.kept.field,
            fonso: &its.kept.fonso,
            home: &its.kept.home,
            is_in_field: its.kept.step == Step::InField || retained(its).is_some(),
        })
    }

    /// Finished words that are already durable. A form can get them again without first writing another copy to storage.
    pub fn retained_words(&self) -> impl Iterator<Item = (u64, &RecordingId, &Field, &str)> {
        self.recordings.iter().filter_map(|(id, its)| {
            let words = retained(its)?;
            Some((its.kept.replay?, id, &its.kept.field, words))
        })
    }

    /// Every computer that something here is about: each has to be mentioned with [`Event::Computer`].
    pub fn computers(&self) -> BTreeSet<ComputerId> {
        let recordings = self.recordings.values().map(|its| &its.kept);
        let homes = recordings.flat_map(|its| {
            let job = its.job.as_ref().map(Job::computer);
            let upload = its.upload.as_ref().map(|upload| &upload.computer);
            job.into_iter().chain(upload).chain([&its.home])
        });
        homes.chain(self.lists.computers()).cloned().collect()
    }

    fn step(&self, id: &RecordingId) -> Option<&Step> {
        let its = self.recordings.get(id)?;
        its.gone.is_none().then_some(&its.kept.step)
    }

    fn standing(&self, computer: &ComputerId) -> Standing {
        let its = self.computers.get(computer);
        its.map_or(Standing::Away, |its| its.standing)
    }

    // The person

    fn begin(
        &mut self,
        id: RecordingId,
        field: Field,
        fonso: FonsoId,
        computer: ComputerId,
        hints: Option<Context>,
        retains_text: bool,
    ) {
        let is_there = |its: &&Recording| its.gone.is_none();
        let mut all = self.recordings.iter().filter(|(_, its)| is_there(its));
        let records = all.find(|(_, its)| its.kept.step == Step::Recording);
        let mut all = self.recordings.iter().filter(|(_, its)| is_there(its));
        let stands = all.find(|(id, its)| its.kept.field == field && its.strip(id).is_some());
        let why = if self.recordings.contains_key(&id) {
            Some(NotBegun::IdInUse)
        } else if let Some((its, _)) = records {
            Some(NotBegun::Records(its.clone()))
        } else {
            stands.map(|(its, _)| NotBegun::StripStands(its.clone()))
        };
        if let Some(why) = why {
            self.actions.push(Action::NotBegun { id, field, why });
            return;
        }
        // The list isn't waited for here, but it may be needed as soon as the finger lets go.
        let key = (computer.clone(), fonso.clone());
        if self.lists.list(&key).is_none() {
            self.lists.read_again(key);
        }
        let kept = Kept {
            field,
            fonso,
            home: computer,
            began: self.clock.now.real,
            replay: retains_text.then(|| {
                let last = self
                    .recordings
                    .values()
                    .filter_map(|its| its.kept.replay)
                    .max();
                last.map_or(0, |last| last.saturating_add(1))
            }),
            step: Step::Recording,
            sound: None,
            policy: None,
            upload: None,
            job: None,
            ended_jobs: 0,
            retries: Default::default(),
        };
        let mut its = Recording::new(kept, self.clock.now.steady);
        its.hints = hints;
        its.is_changed = true;
        let home = &its.kept.home;
        self.actions.push(Action::Record(id.clone()));
        if self.standing(home) == Standing::Here {
            self.actions.push(Action::Query {
                computer: home.clone(),
                service: COLLICULUS,
                operation: wire::PREPARE,
                params: wire::prepare(),
            });
        }
        self.recordings.insert(id, its);
    }

    /// The microphone goes off, and this comes next.
    fn has_ended(&mut self, id: &RecordingId, next: Step) {
        let now = self.clock.now.steady;
        if self.step(id) != Some(&Step::Recording) {
            return;
        }
        let Some(mut its) = self.recordings.remove(id) else {
            return;
        };
        if now - its.began < SHORTEST {
            self.recordings.insert(id.clone(), its);
            return self.drop(id, Gone::TooShort);
        }
        self.actions.push(Action::Stop(id.clone()));
        its.kept.step = next;
        its.is_changed = true;
        its.begins_a_try();
        self.takes_the_policy(&mut its);
        self.recordings.insert(id.clone(), its);
    }

    /// What the person has set when it was recorded counts for it, also when it's loosened later.
    fn takes_the_policy(&self, its: &mut Recording) {
        let key = (its.kept.home.clone(), its.kept.fonso.clone());
        its.kept.policy = self.lists.list(&key).map(|list| list.privacy);
    }

    /// "Use it" and "Try again".
    fn goes_on(&mut self, id: &RecordingId) {
        if !matches!(self.step(id), Some(Step::Stopped(_) | Step::Failed(_))) {
            return;
        }
        let Some(job) = self.recordings.get(id).map(|its| its.kept.job.clone()) else {
            return;
        };
        let is_unpaired = job.as_ref().is_some_and(|job| {
            let standing = self.standing(job.computer());
            standing == Standing::NotPaired
        });
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if is_unpaired {
            // Nobody can ever say what became of the job there. The person has asked for the text once more and knows it, so
            // another job may begin.
            let may_run = its.kept.job.take().is_some_and(|job| job.may_run());
            its.kept.ended_jobs += u32::from(may_run);
        }
        its.kept.step = Step::Working;
        its.is_changed = true;
        its.taps_to_go_on();
        if !its.kept.job.as_ref().is_some_and(Job::may_run) {
            let key = (its.kept.home.clone(), its.kept.fonso.clone());
            self.lists.read_again(key);
        }
    }

    /// Nobody needs this recording any more.
    fn drop(&mut self, id: &RecordingId, why: Gone) {
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if its.gone.is_some() {
            return;
        }
        if its.kept.step == Step::Recording {
            self.actions.push(Action::Stop(id.clone()));
        }
        // When the job was just asked for, its answer may still say how to end it.
        let is_asked = its.other_call.is_some() && matches!(its.kept.job, Some(Job::Asked { .. }));
        drop_it(its, why, is_asked);
    }

    /// The words of these recordings don't stand in this field any more.
    fn words_go(&mut self, field: &Field, why: Gone, are_gone: impl Fn(&RecordingId) -> bool) {
        for (id, its) in &mut self.recordings {
            let is_in_it = its.kept.step == Step::InField && its.kept.field == *field;
            if is_in_it && its.gone.is_none() && are_gone(id) {
                drop_it(its, why, false);
            }
        }
    }

    fn measured(&mut self, id: &RecordingId, sound: Sound) {
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if !std::mem::take(&mut its.is_measuring) || its.gone.is_some() {
            return;
        }
        if length_of(sound.bytes) < SHORTEST {
            return self.drop(id, Gone::TooShort);
        }
        its.kept.sound = Some(sound);
        its.is_changed = true;
    }

    fn not_readable(&mut self, id: &RecordingId) {
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if let Some(call) = its.upload_call.take() {
            self.flights.remove(&call);
        }
        its.is_measuring = false;
        its.kept.sound = None;
        its.is_changed = true;
        its.fails(Why::FileGone);
    }

    // The computers

    fn computer(&mut self, computer: ComputerId, standing: Standing) {
        let its = self.computers.entry(computer.clone()).or_default();
        its.standing = standing;
        its.carries = None;
        match standing {
            Standing::Here => {
                its.speed.new_session();
                self.lists.new_session(&computer);
                for its in self.recordings.values_mut() {
                    let job = its.kept.job.as_ref();
                    let chosen = its.choice.as_ref().map(|choice| &choice.computer);
                    if *job.map_or(chosen.unwrap_or(&its.kept.home), Job::computer) == computer {
                        its.goes_well();
                    }
                }
            }
            Standing::Away => {}
            Standing::NotPaired => self.lists.is_unpaired(&computer),
        }
        if standing != Standing::Here {
            for its in self.recordings.values_mut() {
                if its.kept.home != computer && its.is_working() {
                    if let Some(alternatives) = &mut its.alternatives {
                        alternatives
                            .calls
                            .retain(|_, candidate| *candidate != computer);
                    }
                    leaves_before_the_job(its, &computer);
                }
            }
        }
    }

    fn lives(&mut self, fonso: &FonsoId, computer: &ComputerId) {
        for its in self.recordings.values_mut() {
            let kept = &mut its.kept;
            if kept.fonso == *fonso
                && kept.home != *computer
                && kept.replay.is_none()
                && its.gone.is_none()
            {
                kept.home = computer.clone();
                // A job stays where it is. Everything before it begins on the new computer.
                its.is_changed = true;
                if its.kept.job.is_none() {
                    its.chooses_anew();
                    its.goes_well();
                }
            }
        }
    }

    // The answers

    fn ended(&mut self, number: CallId, outcome: &Outcome) {
        let Some(flight) = self.flights.remove(&number) else {
            return;
        };
        let now = self.clock.now.steady;
        if let About::Recording(_, What::Piece { length, .. }) = &flight.about
            && let Some(computer) = self.computers.get_mut(&flight.computer)
        {
            let took = now.saturating_sub(flight.since);
            computer.speed.learn((*length, None), took, outcome);
        }
        match flight.about {
            About::List(key) => self.list_has_answered(&key, outcome),
            About::Recording(id, what) => {
                let Some(its) = self.recordings.get_mut(&id) else {
                    return;
                };
                if matches!(what, What::SelectElsewhere) {
                    let standing = self.computers.get(&flight.computer).map(|its| its.standing);
                    has_answered_elsewhere(its, number, flight.computer, standing, outcome, now);
                    return;
                }
                let is_about_the_upload = what.is_about_the_upload();
                let awaited = if is_about_the_upload {
                    &mut its.upload_call
                } else {
                    &mut its.other_call
                };
                if awaited.take_if(|awaited| *awaited == number).is_none() {
                    // Nobody waits for it any more.
                    return;
                }
                if is_about_the_upload {
                    if its.gone.is_none() {
                        about_the_upload(its, what, &flight.computer, outcome, now);
                    }
                    return;
                }
                match what {
                    What::Submit => {
                        let is_refused = has_submitted(its, &flight.computer, outcome, now);
                        if is_refused == Some(Why::StaysOnDevices) {
                            // The setting has changed since the list was read.
                            let key = (its.kept.home.clone(), its.kept.fonso.clone());
                            self.lists.read_again(key);
                        }
                    }
                    What::Cancel => match heard(outcome) {
                        Heard::DidNotRun => its.pause.pauses(now),
                        // It's said once. Whatever became of it, nobody waits for the job.
                        _ => {
                            its.is_over = true;
                            its.is_changed = true;
                        }
                    },
                    _ if its.gone.is_some() => {}
                    What::Select { .. } if its.kept.home != flight.computer => {
                        // The Fonso has moved, and what its last computer chooses is worth nothing.
                    }
                    What::Select { under } => {
                        let key = (its.kept.home.clone(), its.kept.fonso.clone());
                        if let Some(list) = self.lists.list(&key)
                            && its.privacy(list.privacy) == under
                        {
                            let others_may_be_asked =
                                under == Privacy::LocalOnly || list.order == Order::LocalFirst;
                            has_chosen(its, under, others_may_be_asked, outcome, now);
                        }
                    }
                    What::Status | What::Result => {
                        let is_result = matches!(what, What::Result);
                        about_the_job(its, &flight.computer, is_result, outcome, now);
                    }
                    What::Begin
                    | What::SelectElsewhere
                    | What::Piece { .. }
                    | What::UploadStatus { .. }
                    | What::Commit { .. } => {}
                }
            }
        }
    }

    fn list_has_answered(&mut self, key: &Key, outcome: &Outcome) {
        let now = self.clock.now.steady;
        let Some(held) = self.lists.get(key) else {
            return;
        };
        held.call = None;
        let trouble = match heard(outcome) {
            Heard::Answer(body) => match wire::read_words(body) {
                Ok(list) => {
                    let is_there = self.lists.has_come(key, list);
                    // Nothing has changed since a version that nobody has named.
                    (!is_there).then(|| Why::Unreadable.into())
                }
                Err(_) => Some(Why::Unreadable.into()),
            },
            Heard::Refused(refusal) => Some(Failure {
                why: Why::WordListRefused,
                code: Some(refusal.code.clone()),
                ..Failure::of(&refusal, &key.0)
            }),
            Heard::NotOffered => Some(Why::WordListRefused.into()),
            Heard::LeftOut | Heard::TooLarge => Some(Why::Unreadable.into()),
            Heard::DidNotRun | Heard::Lost => {
                self.lists.pauses(key, now);
                for its in self.recordings.values_mut() {
                    let waits = its.is_working() && its.kept.job.is_none();
                    let is_its = (&its.kept.home, &its.kept.fonso) == (&key.0, &key.1);
                    if waits && is_its {
                        its.is_silent(now);
                    }
                }
                return;
            }
        };
        if let Some(trouble) = trouble
            && let Some(held) = self.lists.get(key)
        {
            // The one that is there stays good.
            held.is_wanted = false;
            held.trouble = Some(trouble);
        }
    }

    // The storage

    fn stored(&mut self, number: WriteId, is_stored: bool) {
        let mut is_ours = self.lists.stored(number, is_stored);
        for (id, its) in &mut self.recordings {
            if its.writing.take_if(|its| *its == number).is_none() {
                continue;
            }
            is_ours = true;
            its.is_changed |= !is_stored;
            // The line says first that nobody needs it, so an end of the app in between leaves a file without a use and never a
            // use without a file. When that can't be written, the file goes all the same.
            if let Some(why) = its.gone.filter(|_| !its.is_changed || !is_stored)
                && !its.is_deleted
            {
                its.is_deleted = true;
                let id = id.clone();
                self.actions.push(Action::Delete { id, why });
            }
        }
        let is_left = |its: &Recording| !its.is_over || its.is_changed || its.writing.is_some();
        self.recordings.retain(|_, its| is_left(its));
        if is_ours {
            let next = self.clock.now.steady.saturating_add(NEXT_TRY);
            self.storage_at = (!is_stored).then_some(next);
        }
    }

    fn store(&mut self) {
        let is_due = |its: &Recording| its.is_changed && its.writing.is_none();
        if !self.recordings.values().any(is_due) && !self.lists.has_to_be_stored() {
            return;
        }
        if let Some(at) = self.storage_at {
            // A file that nobody needs goes together with the next write, so that one is tried at once.
            let mut all = self.recordings.values();
            let is_urgent = all.any(|its| is_due(its) && its.gone.is_some() && !its.is_deleted);
            if !is_urgent && !self.clock.has_come(at) {
                return;
            }
            self.storage_at = None;
        }
        self.last_number += 1;
        let number = WriteId(self.last_number);
        let mut changes = Vec::new();
        for (id, its) in &mut self.recordings {
            if !is_due(its) {
                continue;
            }
            its.is_changed = false;
            its.writing = Some(number);
            changes.push(if its.is_over {
                Change::Forget(id.clone())
            } else {
                let record = its.record();
                Change::Keep {
                    id: id.clone(),
                    record,
                }
            });
        }
        self.lists.store(number, &mut changes);
        self.actions
            .insert(0, Action::Write(Write { number, changes }));
    }

    // What is due

    fn finish(&mut self) -> Vec<Action> {
        self.end_what_is_over();
        let ids: Vec<_> = self.recordings.keys().cloned().collect();
        for id in &ids {
            self.work_on(id);
        }
        self.read_the_lists();
        self.store();
        self.show();
        std::mem::take(&mut self.actions)
    }

    fn end_what_is_over(&mut self) {
        let calls = self.flights.iter();
        let calls: Vec<_> = calls.map(|(number, its)| (*number, its.until)).collect();
        for (number, until) in calls {
            if self.clock.is_overdue(until) {
                self.ended(number, &Outcome::Unknown);
            }
        }
        let ids: Vec<_> = self.recordings.keys().cloned().collect();
        for id in ids {
            let Some(its) = self.recordings.get_mut(&id) else {
                continue;
            };
            let is_recording = its.gone.is_none() && its.kept.step == Step::Recording;
            if its.gone.is_some() {
                // Only its job has still to be ended. A computer that hasn't heard that for so long has finished it.
                let is_too_late = self.clock.has_come(its.began.saturating_add(2 * KEPT));
                if is_too_late && !its.is_over {
                    its.is_over = true;
                    its.is_changed = true;
                }
            } else if !matches!(its.kept.step, Step::Retained(_))
                && self.clock.has_come(its.began.saturating_add(KEPT))
            {
                self.drop(&id, Gone::TooOld);
            } else if is_recording && self.clock.has_come(its.began.saturating_add(LONGEST)) {
                self.has_ended(&id, Step::Stopped(Stopped::CutOff));
            }
        }
    }

    /// Does what is next with one recording.
    fn work_on(&mut self, id: &RecordingId) {
        let Some(its) = self.recordings.get(id) else {
            return;
        };
        // Each step builds on what was known before it, so that is on the storage first. Otherwise an end of the app could leave a
        // job that nobody knows.
        if its.is_changed || its.writing.is_some() || its.is_over {
            return;
        }
        match its.kept.step {
            Step::Recording
            | Step::Stopped(_)
            | Step::Failed(_)
            | Step::InField
            | Step::Retained(_) => {}
            Step::Dropped(_) => self.ends_the_job(id),
            Step::Text(_) => self.inserts(id),
            Step::Working => self.gets_the_text(id),
        }
    }

    fn ends_the_job(&mut self, id: &RecordingId) {
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        let Some(Job::Taken {
            computer, id: job, ..
        }) = its.kept.job.clone()
        else {
            // The answer that names the job is still on its way.
            if its.other_call.is_none() {
                its.is_over = true;
                its.is_changed = true;
            }
            return;
        };
        let is_free = its.other_call.is_none() && self.clock.is_free(its.pause);
        match self.standing(&computer) {
            Standing::Here if is_free => {
                self.call(id, computer, What::Cancel, wire::job(&job), None);
            }
            Standing::Here | Standing::Away => {}
            Standing::NotPaired => {
                if let Some(its) = self.recordings.get_mut(id) {
                    its.is_over = true;
                    its.is_changed = true;
                }
            }
        }
    }

    fn inserts(&mut self, id: &RecordingId) {
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        let Step::Text(text) = &its.kept.step else {
            return;
        };
        if !its.is_inserting && self.clock.is_free(its.pause) {
            its.is_inserting = true;
            self.actions.push(Action::Insert {
                id: id.clone(),
                field: its.kept.field.clone(),
                text: text.clone(),
            });
        }
    }

    fn gets_the_text(&mut self, id: &RecordingId) {
        let now = self.clock.now.steady;
        let Some(its) = self.recordings.get(id) else {
            return;
        };
        let job = its.kept.job.as_ref();
        let old_home = match job {
            Some(Job::Asked { home, computer, .. }) => {
                home.as_ref().unwrap_or(computer) != &its.kept.home
            }
            _ => false,
        };
        let unasked_elsewhere = job.is_some_and(|job| {
            *job.computer() != its.kept.home
                && self
                    .computers
                    .get(job.computer())
                    .is_some_and(|computer| computer.standing != Standing::Here)
        });
        if (old_home || unasked_elsewhere) && has_not_asked(its) {
            // The Fonso has moved before the computer could take the job, so it's made for the next one.
            if let Some(its) = self.recordings.get_mut(id) {
                its.kept.job = None;
                its.is_changed = true;
                its.chooses_anew();
            }
            return;
        }
        let computer = job.map_or(&its.kept.home, Job::computer).clone();
        let standing = self.standing(&computer);
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if standing == Standing::NotPaired {
            return its.fails(Why::NotPaired);
        }
        // Without a job, the file is needed first. That takes a moment for a long one.
        if its.kept.sound.is_none() && its.kept.job.is_none() {
            if !its.is_measuring {
                its.is_measuring = true;
                self.actions.push(Action::Measure(id.clone()));
            }
            return;
        }
        if standing != Standing::Here {
            its.is_silent(now);
        }
        if let Some(since) = its.silent_since
            && self.clock.is_overdue(since.saturating_add(PATIENCE))
        {
            let why = its.why_silent();
            return its.fails(why);
        }
        if standing != Standing::Here {
            return;
        }
        match its.kept.job.clone() {
            Some(Job::Taken { id: job, .. }) => self.looks_at_the_job(id, computer, &job),
            Some(Job::Asked {
                params,
                under,
                may_run,
                ..
            }) => self.asks_for_the_job(id, computer, params, under, may_run),
            None => self.prepares_a_job(id, computer),
        }
    }

    fn looks_at_the_job(&mut self, id: &RecordingId, computer: ComputerId, job: &str) {
        let now = self.clock.now.steady;
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        let since = *its.waits_since.get_or_insert(now);
        if self.clock.is_overdue(since.saturating_add(JOB)) {
            // The job stays, and "Try again" goes on waiting for the same one.
            return its.fails(Why::TakesLong);
        }
        if its.other_call.is_none()
            && self.clock.is_free(its.pause)
            && self.clock.has_come(its.look_at)
        {
            let what = if its.is_done {
                What::Result
            } else {
                What::Status
            };
            self.call(id, computer, what, wire::job(job), None);
        }
    }

    fn asks_for_the_job(
        &mut self,
        id: &RecordingId,
        computer: ComputerId,
        params: String,
        under: Privacy,
        may_run: bool,
    ) {
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if its.other_call.is_some() || !self.clock.is_free(its.pause) {
            return;
        }
        if has_not_asked(its) {
            // Before the first call, a stricter setting can still make it another job. After a lost answer it can't.
            let key = (its.kept.home.clone(), its.kept.fonso.clone());
            let has_remote_bias = matches!(
                its.kept.job,
                Some(Job::Asked {
                    remote_bias: true,
                    ..
                })
            );
            if self.lists.list(&key).is_some_and(|list| {
                its.privacy(list.privacy) < under || (has_remote_bias && !list.terms_may_leave)
            }) {
                its.kept.job = None;
                its.is_changed = true;
                return;
            }
        }
        if !may_run && let Some(Job::Asked { may_run, .. }) = &mut its.kept.job {
            // That it may run from now on is written down before it goes.
            *may_run = true;
            its.is_changed = true;
            return;
        }
        self.call(id, computer, What::Submit, params, None);
    }

    fn prepares_a_job(&mut self, id: &RecordingId, computer: ComputerId) {
        let now = self.clock.now.steady;
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        let Some(sound) = its.kept.sound.clone() else {
            return;
        };
        let key = (computer.clone(), its.kept.fonso.clone());
        let Some(list) = self.lists.list(&key).cloned() else {
            // Nobody knows where the speech may go before the computer has said it, and it's the same computer that is needed for
            // everything after.
            if let Some(trouble) = self.lists.is_needed(key) {
                its.fails(trouble);
            }
            return;
        };
        let privacy = its.privacy(list.privacy);
        if its.kept.policy.is_none() {
            its.kept.policy = Some(list.privacy);
            its.is_changed = true;
            return;
        }
        let others_may_be_asked = privacy == Privacy::LocalOnly || list.order == Order::LocalFirst;
        if its
            .choice
            .as_ref()
            .is_some_and(|choice| choice.under != privacy)
            || its
                .alternatives
                .as_ref()
                .is_some_and(|others| others.under != privacy)
        {
            its.chooses_anew();
        }
        let has_terms =
            !list.terms.is_empty() && (list.terms_may_leave || privacy == Privacy::LocalOnly);
        self.chooses(
            id,
            &computer,
            privacy,
            others_may_be_asked,
            length_of(sound.bytes),
            has_terms,
        );
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if !its.is_working() || its.is_changed || (others_may_be_asked && its.choice.is_none()) {
            return;
        }
        let computer = its
            .choice
            .as_ref()
            .map_or(computer, |choice| choice.computer.clone());
        if its
            .kept
            .upload
            .as_ref()
            .is_some_and(|its| its.computer != computer)
        {
            its.kept.upload = None;
            its.upload_call = None;
            its.way.is_let_go();
            its.is_committed = false;
            its.is_changed = true;
            return;
        }
        if !its.is_committed {
            if its.upload_call.is_none() && self.clock.is_free(its.way.pause) {
                self.uploads(id, computer, &sound);
            }
            return;
        }
        let (Some(choice), Some(upload)) = (&its.choice, &its.kept.upload) else {
            return;
        };
        // The chosen engine's permission applies to both the list and the public names added to it.
        let terms = if list.terms_may_leave || choice.engine.is_local {
            match &its.hints {
                Some(hints) => hints.rank(&list.terms),
                None => list.terms,
            }
        } else {
            Vec::new()
        };
        let job = wire::NewJob {
            client_job: &its.client_job(id),
            fonso: its.kept.fonso.as_str(),
            engine: &choice.engine,
            upload: &upload.id,
            sound: &sound,
            terms: &terms,
        };
        its.kept.job = Some(Job::Asked {
            computer,
            home: Some(its.kept.home.clone()),
            params: job.params(),
            under: privacy,
            remote_bias: !choice.engine.is_local && !terms.is_empty(),
            may_run: true,
            engine: choice.engine.name().map(|name| JobEngine {
                name,
                is_local: choice.engine.is_local,
                under: privacy,
            }),
        });
        its.waits_since = Some(now);
        its.is_changed = true;
    }

    fn chooses(
        &mut self,
        id: &RecordingId,
        home: &ComputerId,
        under: Privacy,
        others_may_be_asked: bool,
        length: Millis,
        has_terms: bool,
    ) {
        let Some(its) = self.recordings.get_mut(id) else {
            return;
        };
        if its.choice.is_some() {
            return;
        }
        if let Some(others) = &its.alternatives {
            if !others_may_be_asked
                || match others.until {
                    Some(until) => others.calls.is_empty() || self.clock.has_come(until),
                    None => false,
                }
            {
                if let Some(others) = its.alternatives.take() {
                    match others.home {
                        Ok(choice) => its.choice = Some(choice),
                        Err(failure) => its.no_choice(failure),
                    }
                }
                return;
            }
            if others.until.is_some() {
                return;
            }
            let calls: Vec<_> = self
                .computers
                .iter()
                .filter(|(computer, there)| *computer != home && there.standing == Standing::Here)
                .map(|(computer, _)| {
                    let params =
                        wire::select(under, length, has_terms, its.kept.retries.exclude(computer));
                    (computer.clone(), params)
                })
                .collect();
            if calls.is_empty() {
                if let Some(others) = its.alternatives.take() {
                    match others.home {
                        Ok(choice) => its.choice = Some(choice),
                        Err(failure) => its.no_choice(failure),
                    }
                }
                return;
            }
            let mut numbers = BTreeMap::new();
            for (computer, params) in calls {
                let about = About::Recording(id.clone(), What::SelectElsewhere);
                let number = self.send(
                    computer.clone(),
                    (STRIATUM, wire::SELECT),
                    params,
                    None,
                    about,
                );
                numbers.insert(number, computer);
            }
            if let Some(others) = self
                .recordings
                .get_mut(id)
                .and_then(|its| its.alternatives.as_mut())
            {
                others.until = Some(self.clock.now.steady.saturating_add(OTHER_COMPUTERS));
                others.calls = numbers;
            }
        } else if its.other_call.is_none()
            && its.select_at.is_none_or(|at| self.clock.has_come(at))
            && self.clock.is_free(its.pause)
        {
            its.select_at = None;
            let params = wire::select(under, length, has_terms, its.kept.retries.exclude(home));
            let what = What::Select { under };
            self.call(id, home.clone(), what, params, None);
        }
    }

    fn uploads(&mut self, id: &RecordingId, computer: ComputerId, sound: &Sound) {
        let Some(its) = self.recordings.get(id) else {
            return;
        };
        let Some(Upload { id: upload, .. }) = its.kept.upload.clone() else {
            return self.call(id, computer, What::Begin, wire::begin(sound), None);
        };
        let lane = self.computers.entry(computer.clone()).or_default();
        let (form, largest) = lane.piece();
        match its.way.next(sound.bytes, largest) {
            NextPiece::Ask => {
                let params = wire::upload(&upload);
                self.call(id, computer, What::UploadStatus { upload }, params, None);
            }
            NextPiece::Send { offset, length } => {
                let params = wire::piece(&upload, offset);
                let piece = Piece {
                    stored_as: id.as_str().to_owned(),
                    offset,
                    length,
                    form,
                };
                let what = What::Piece {
                    upload,
                    offset,
                    length,
                };
                self.call(id, computer, what, params, Some(piece));
            }
            NextPiece::AllThere => {
                let params = wire::upload(&upload);
                self.call(id, computer, What::Commit { upload }, params, None);
            }
        }
    }

    fn read_the_lists(&mut self) {
        for (key, pause) in self.lists.wanted() {
            let computer = key.0.clone();
            if self.standing(&computer) != Standing::Here || !self.clock.is_free(pause) {
                continue;
            }
            let version = self.lists.list(&key).map(|list| &list.version[..]);
            let params = wire::words(key.1.as_str(), version);
            let what = (COLLICULUS, wire::WORDS);
            let number = self.send(computer, what, params, None, About::List(key.clone()));
            if let Some(held) = self.lists.get(&key) {
                held.call = Some(number);
            }
        }
    }

    fn call(
        &mut self,
        id: &RecordingId,
        computer: ComputerId,
        what: What,
        params: String,
        piece: Option<Piece>,
    ) {
        let is_about_the_upload = what.is_about_the_upload();
        let operation = match what {
            What::Select { .. } | What::SelectElsewhere => (STRIATUM, wire::SELECT),
            What::Begin => (COLLICULUS, wire::BEGIN),
            What::Piece { .. } => (COLLICULUS, wire::APPEND),
            What::UploadStatus { .. } => (COLLICULUS, wire::UPLOAD_STATUS),
            What::Commit { .. } => (COLLICULUS, wire::COMMIT),
            What::Submit => (COLLICULUS, wire::SUBMIT),
            What::Status => (COLLICULUS, wire::STATUS),
            What::Result => (COLLICULUS, wire::RESULT),
            What::Cancel => (COLLICULUS, wire::CANCEL),
        };
        let about = About::Recording(id.clone(), what);
        let number = self.send(computer, operation, params, piece, about);
        if let Some(its) = self.recordings.get_mut(id) {
            if is_about_the_upload {
                its.upload_call = Some(number);
            } else {
                its.other_call = Some(number);
            }
        }
    }

    fn send(
        &mut self,
        computer: ComputerId,
        (service, operation): (&'static str, &'static str),
        params: String,
        piece: Option<Piece>,
        about: About,
    ) -> CallId {
        self.last_number += 1;
        let number = CallId(self.last_number);
        let now = self.clock.now.steady;
        let wait = if matches!(about, About::Recording(_, What::SelectElsewhere)) {
            OTHER_COMPUTERS
        } else {
            ANSWER
        };
        let flight = Flight {
            computer: computer.clone(),
            until: now.saturating_add(wait),
            since: now,
            about,
        };
        self.clock.has_come(flight.until);
        self.flights.insert(number, flight);
        self.actions.push(Action::Call(Call {
            number,
            computer,
            service,
            operation,
            params,
            piece,
        }));
        number
    }

    /// Tells which fields have something else in their place by now.
    fn show(&mut self) {
        let mut now = BTreeMap::new();
        // Two of them can wait in one field when the storage has failed and the app has ended before it could be told that the older
        // one was thrown away. Then they are offered one after the other, the older one first.
        let mut all: Vec<_> = self.recordings.iter().collect();
        all.sort_by_key(|(_, its)| its.began);
        for (id, its) in all {
            if let Some(strip) = its.strip(id) {
                now.entry(its.kept.field.clone()).or_insert(strip);
            }
        }
        let fields = self.shown.keys().chain(now.keys());
        let mut changed: Vec<_> = fields
            .filter(|field| self.shown.get(*field) != now.get(*field))
            .cloned()
            .collect();
        changed.sort();
        changed.dedup();
        self.shown = now;
        self.actions.extend(changed.into_iter().map(Action::Strip));
    }
}

fn retained(its: &Recording) -> Option<&str> {
    if its.gone.is_none()
        && !its.is_changed
        && its.writing.is_none()
        && let Step::Retained(words) = &its.kept.step
    {
        Some(words)
    } else {
        None
    }
}

/// What stands in for a line that can't be read, until it's gone.
fn nothing() -> Kept {
    Kept {
        field: Field::new(""),
        fonso: FonsoId::new(""),
        home: ComputerId::new(""),
        began: 0,
        replay: None,
        step: Step::Dropped(Gone::Unknown),
        sound: None,
        policy: None,
        upload: None,
        job: None,
        ended_jobs: 0,
        retries: Default::default(),
    }
}

#[cfg(test)]
#[test]
fn spelling_index_is_neither_logged_nor_restored_from_a_recording() {
    let mut recording = Recording::new(nothing(), 0);
    let private = "secret-phrase";
    let hints = Context::new(Default::default(), [private, "Fonso"]);
    recording.hints = Some(hints);
    assert!(!format!("{recording:?}").contains(private));
    let saved = recording.record();
    let kept: Kept = read(&saved).unwrap();
    assert_eq!(kept, recording.kept);
    assert!(Recording::new(kept, 0).hints.is_none());
    drop_it(&mut recording, Gone::Discarded, false);
    assert!(recording.hints.is_none());
}

/// Nobody needs this recording any more. If a job runs for it, or its answer is still on its way, the line stays until the job
/// has heard that it's over.
fn drop_it(its: &mut Recording, why: Gone, is_asked: bool) {
    its.gone = Some(why);
    its.hints = None;
    its.kept.step = Step::Dropped(why);
    its.kept.upload = None;
    its.kept.sound = None;
    its.choice = None;
    its.alternatives = None;
    its.pause.goes_well();
    let is_taken = matches!(its.kept.job, Some(Job::Taken { .. }));
    // A job whose answer was lost isn't asked for once more only to be ended: that could begin it.
    its.is_over = !is_taken && !is_asked;
    if !is_asked {
        // Whatever else is still out, nobody waits for it, and the job hears at once that it's over.
        its.other_call = None;
    }
    its.is_changed = true;
}

fn has_not_asked(its: &Recording) -> bool {
    matches!(its.kept.job, Some(Job::Asked { .. })) && its.other_call.is_none() && !its.is_unsure
}

fn leaves_before_the_job(its: &mut Recording, computer: &ComputerId) {
    if has_not_asked(its)
        && its
            .kept
            .job
            .as_ref()
            .is_some_and(|job| job.computer() == computer)
    {
        its.kept.job = None;
        its.is_changed = true;
        its.chooses_anew();
        its.goes_well();
    } else if its.kept.job.is_none()
        && its
            .choice
            .as_ref()
            .is_some_and(|choice| &choice.computer == computer)
    {
        its.chooses_anew();
        its.goes_well();
    }
}

fn has_chosen(
    its: &mut Recording,
    under: Privacy,
    others_may_be_asked: bool,
    outcome: &Outcome,
    now: Millis,
) {
    let no_engine = if under == Privacy::LocalOnly {
        Why::StaysOnDevices
    } else {
        Why::NoEngine
    };
    let computer = its.kept.home.clone();
    let home = match heard(outcome) {
        Heard::Answer(body) => match wire::read_engine(body) {
            Ok(Some(engine))
                if !engine.is_of_the_phone
                    && (under != Privacy::LocalOnly || engine.is_local)
                    && !engine.name().is_some_and(|name| {
                        its.kept
                            .retries
                            .exclude(&computer)
                            .is_some_and(|names| names.contains(&name))
                    }) =>
            {
                Ok(Choice {
                    computer,
                    engine,
                    under,
                })
            }
            Ok(_) => Err(no_engine.into()),
            Err(_) => Err(Why::Unreadable.into()),
        },
        Heard::Refused(refusal) => {
            if let Some(delay) = refusal.route_retry_delay
                && its.route_retries < phone_wire::ROUTE_RETRIES
            {
                its.route_retries += 1;
                its.select_at = Some(now.saturating_add(delay));
                its.silent_since = None;
                return;
            }
            let mut failure = Failure::of(&refusal, &computer);
            if failure.why == Why::NoEngine {
                failure.why = no_engine;
            }
            Err(failure)
        }
        Heard::NotOffered => Err(Why::NotOffered.into()),
        // Another choice does no harm: it's only a decision that nobody uses.
        Heard::DidNotRun | Heard::Lost => {
            its.pause.pauses(now);
            return its.is_silent(now);
        }
        Heard::TooLarge | Heard::LeftOut => Err(Why::Unreadable.into()),
    };
    match home {
        Ok(choice) if choice.engine.is_local || !others_may_be_asked => {
            its.goes_well();
            its.choice = Some(choice);
        }
        home if others_may_be_asked => {
            its.goes_well();
            its.alternatives = Some(Alternatives {
                home,
                under,
                until: None,
                calls: BTreeMap::new(),
            });
        }
        Err(failure) => its.no_choice(failure),
        Ok(choice) => its.choice = Some(choice),
    }
}

fn has_answered_elsewhere(
    its: &mut Recording,
    number: CallId,
    computer: ComputerId,
    standing: Option<Standing>,
    outcome: &Outcome,
    now: Millis,
) {
    let Some(others) = &mut its.alternatives else {
        return;
    };
    if others.calls.remove(&number).is_none()
        || others.until.is_none_or(|until| now >= until)
        || standing != Some(Standing::Here)
    {
        return;
    }
    if let Heard::Answer(body) = heard(outcome)
        && let Ok(Some(engine)) = wire::read_engine(body)
        && engine.is_local
        && !engine.is_of_the_phone
        && !engine.name().is_some_and(|name| {
            its.kept
                .retries
                .exclude(&computer)
                .is_some_and(|names| names.contains(&name))
        })
    {
        its.choice = Some(Choice {
            computer,
            engine,
            under: others.under,
        });
        its.alternatives = None;
        its.goes_well();
    }
}

/// Takes the answer to a call about the upload.
fn about_the_upload(
    its: &mut Recording,
    what: What,
    computer: &ComputerId,
    outcome: &Outcome,
    now: Millis,
) {
    let known = its.kept.upload.as_ref();
    let known = known.filter(|known| known.computer == *computer);
    let known = known.map(|known| &known.id[..]);
    let (named, offset) = match &what {
        What::Piece { upload, offset, .. } => (Some(&upload[..]), Some(*offset)),
        What::UploadStatus { upload } | What::Commit { upload } => (Some(&upload[..]), None),
        _ => (None, None),
    };
    let target = its
        .choice
        .as_ref()
        .map_or(&its.kept.home, |choice| &choice.computer);
    if known != named || target != computer {
        // It belongs to an upload that nobody uses any more.
        return;
    }
    match heard(outcome) {
        Heard::Answer(body) => {
            its.goes_well();
            if upload_has_answered(its, &what, computer, body, now).is_err() {
                // The computer is asked how it stands, unless that is what can't be read.
                its.way.is_lost(Some(offset.unwrap_or_default()), now);
                if matches!(what, What::Begin | What::UploadStatus { .. }) {
                    its.fails(Why::Unreadable);
                }
            }
        }
        Heard::DidNotRun => {
            its.way.pause.pauses(now);
            its.is_silent(now);
        }
        Heard::Lost | Heard::LeftOut => {
            its.way.is_lost(offset, now);
            its.is_silent(now);
            // A lost commit has worked or not, and only the computer knows it.
            if let What::Commit { .. } = what {
                its.way.there = None;
            }
        }
        Heard::NotOffered => its.fails(Why::NotOffered),
        Heard::TooLarge => {
            // The next piece is smaller, as long as it can be.
            if !matches!(what, What::Piece { length, .. } if length > LEAST_PIECE) {
                its.fails(Why::TooLarge);
            }
        }
        Heard::Refused(refusal) => {
            let failure = Failure::of(&refusal, computer);
            if is_not_offered(&refusal.code) || matches!(what, What::Begin) {
                its.fails(failure);
            } else if refusal.is_transient {
                its.way.pause.pauses(now);
                its.is_silent(now);
                its.trouble = Some(failure);
            } else if offset.is_none() || !its.way.is_refused(None, false) {
                // The first time a piece is refused, the computer is asked how much it has. If it doesn't know the upload, or
                // that doesn't help, the recording begins anew. That's normal after a while: an upload ends by itself.
                its.uploads_anew(failure, now);
            }
        }
    }
}

fn upload_has_answered(
    its: &mut Recording,
    what: &What,
    computer: &ComputerId,
    body: &str,
    now: Millis,
) -> Result<(), wire::Unreadable> {
    let Some(sound) = its.kept.sound.clone() else {
        return Ok(());
    };
    let received = match what {
        What::Begin => {
            let id = wire::read_begun(body)?;
            let computer = computer.clone();
            its.kept.upload = Some(Upload { computer, id });
            its.way.has_begun(Some(There::UpTo(0)));
            its.is_changed = true;
            return Ok(());
        }
        What::Commit { .. } => {
            if wire::read_committed(body)? == sound {
                its.is_committed = true;
            } else {
                its.uploads_anew(Why::Damaged.into(), now);
            }
            return Ok(());
        }
        What::UploadStatus { .. } => match wire::read_upload(body)? {
            wire::Standing::Committed => {
                its.is_committed = true;
                return Ok(());
            }
            wire::Standing::Open { received } => received,
        },
        _ => wire::read_received(body)?,
    };
    let from = match what {
        What::Piece { offset, .. } => Some(*offset),
        _ => None,
    };
    let gets_further = its.way.is_at(received, from);
    if !gets_further || received > sound.bytes {
        its.uploads_anew(Why::Damaged.into(), now);
    }
    Ok(())
}

/// Takes the answer to the call that asks for a job. Gives back why the computer has refused it, if the recording waits for the
/// person because of that.
fn has_submitted(
    its: &mut Recording,
    computer: &ComputerId,
    outcome: &Outcome,
    now: Millis,
) -> Option<Why> {
    if !matches!(its.kept.job, Some(Job::Asked { .. })) {
        return None;
    }
    let refusal = match heard(outcome) {
        Heard::Answer(body) => {
            its.goes_well();
            match wire::read_job(body) {
                Ok(id) => {
                    let computer = computer.clone();
                    let engine = its.kept.job.as_ref().and_then(Job::engine).cloned();
                    its.kept.job = Some(Job::Taken {
                        computer,
                        id,
                        engine,
                    });
                    its.waits_since = Some(now);
                    its.look_at = now.saturating_add(LOOK_AGAIN);
                    its.is_changed = true;
                }
                // It may run, so the next try asks for the same one.
                Err(_) => {
                    its.is_unsure = true;
                    its.fails(Why::Unreadable);
                }
            }
            return None;
        }
        Heard::Lost | Heard::LeftOut => {
            its.is_unsure = true;
            its.pause.pauses(now);
            its.is_silent(now);
            return None;
        }
        Heard::DidNotRun => {
            if !its.is_unsure {
                its.surely_has_no_job();
            }
            its.pause.pauses(now);
            its.is_silent(now);
            return None;
        }
        Heard::NotOffered => Err(Why::NotOffered),
        Heard::TooLarge => Err(Why::TooLarge),
        Heard::Refused(refusal) => Ok(refusal),
    };
    let refusal = match refusal {
        Ok(refusal) => refusal,
        Err(why) => {
            // This call hasn't run. An earlier one may have.
            if !its.is_unsure {
                its.kept.job = None;
                its.is_changed = true;
            }
            its.fails(why.clone());
            return Some(why);
        }
    };
    // Whatever was refused was not taken: under an id that it knows, the computer would have named the job. So the id stays the
    // recording's own.
    its.is_changed = true;
    let failure = Failure::of(&refusal, computer);
    let has_expired = refusal.routing_code.as_deref() == Some("unknown_decision");
    if its.is_working() && has_expired && !its.is_remade {
        its.is_remade = true;
        its.is_repeat = false;
        its.is_unsure = false;
        its.kept.job = None;
        its.choice = None;
        return None;
    }
    let job = its.kept.job.clone();
    if its.is_working() && its.is_repeat && is_about_the_file(&refusal.code) {
        // It was made in an earlier try, and what it names may be gone by now. So everything is looked at once more.
        its.is_repeat = false;
        its.is_unsure = false;
        its.kept.job = None;
        its.choice = None;
        its.is_committed = false;
        its.way.there = None;
        return None;
    }
    if !has_expired && its.engine_failed(job.as_ref(), &failure) {
        return None;
    }
    if refusal.is_transient && its.kept.job.is_some() {
        // The same request can go once more, for example when its approval was given.
        its.surely_has_no_job();
        its.is_unsure = false;
    } else {
        its.kept.job = None;
    }
    let why = failure.why.clone();
    its.fails(failure);
    Some(why)
}

/// Takes the answer to a question about the job that runs.
fn about_the_job(
    its: &mut Recording,
    computer: &ComputerId,
    is_result: bool,
    outcome: &Outcome,
    now: Millis,
) {
    // When the recording waits for the person, the job is asked again only after a tap.
    if !its.is_working() || !matches!(its.kept.job, Some(Job::Taken { .. })) {
        return;
    }
    let refusal = match heard(outcome) {
        Heard::Answer(body) => {
            its.goes_well();
            if is_result {
                match wire::read_result(body) {
                    Ok(Some(words)) => {
                        its.kept.step = if its.kept.replay.is_some() {
                            Step::Retained(words)
                        } else {
                            Step::Text(words)
                        };
                        its.kept.job = None;
                        its.hints = None;
                        its.is_changed = true;
                    }
                    Ok(None) => its.job_has_ended(Why::NothingSaid, true),
                    Err(_) => its.fails(Why::Unreadable),
                }
                return;
            }
            match wire::read_job_status(body) {
                Ok(JobIs::Running) => its.look_at = now.saturating_add(LOOK_AGAIN),
                Ok(JobIs::Done) => its.is_done = true,
                Ok(JobIs::Failed(refusal)) => {
                    its.job_has_ended(Failure::of(&refusal, computer), true)
                }
                Ok(JobIs::Cancelled) => its.job_has_ended(Why::Ended, false),
                Err(_) => its.fails(Why::Unreadable),
            }
            return;
        }
        Heard::Refused(refusal) => refusal,
        Heard::DidNotRun | Heard::Lost => {
            its.pause.pauses(now);
            return its.is_silent(now);
        }
        Heard::NotOffered => return its.fails(Why::NotOffered),
        Heard::TooLarge | Heard::LeftOut => return its.fails(Why::Unreadable),
    };
    if refusal.code == "job_not_done" {
        its.goes_well();
        its.is_done = false;
        its.look_at = now.saturating_add(LOOK_AGAIN);
        return;
    }
    let failure = Failure::of(&refusal, computer);
    if refusal.is_transient {
        its.pause.pauses(now);
        its.is_silent(now);
        its.trouble = Some(failure);
    } else if refusal.is_permanent && !is_not_offered(&refusal.code) {
        // The computer doesn't know the job any more, and there will never be a text of it.
        let is_job_failure = refusal.code != "unknown_job";
        its.job_has_ended(failure, is_job_failure);
    } else {
        its.fails(failure);
    }
}
