//! Everything at once: two computers, a Fonso that moves and edits its question, another device that answers first, a
//! network that loses answers, and an app that may end after every step.
//!
//! The world does what the machine asks for, late, wrongly or never, and knows what really happened. After every single
//! event the rules of [`World::check`] are looked at. In the end the world is well, and the page shows what is true.

use std::collections::{BTreeMap, BTreeSet};

use phone_question::{
    Action, Along, Answer, AnsweredBy, Answering, Armed, Around, Command, Count, Event, Field,
    FormField, Given, HowFar, Listed, Millis, NotSent, NotYet, NotesAre, NotesNow, Notice, Page,
    PhotoProblem, Photos, PhotosOf, Progress, Reach, ReadEnd, ReadingId, RecordedWhole, Settled,
    State, TapEnd, TapId, VerdictEnd, Way, What, Why,
};
use serde_json::{Value, json};

use crate::support::{
    HOME, MINUTE, Phone, Random, SECOND, SILENT, STUDIO, answer, around, find_field, form, listed,
    plain, raw, with,
};

/// An answer that was really recorded.
#[derive(Debug)]
struct Entry {
    revision: u64,
    round: Option<i64>,
    is_ours: bool,
    text: String,
    photos: Vec<String>,
}

/// Something that happens later.
#[derive(Debug)]
enum Coming {
    /// It gets to the phone.
    Arrives(Event),
    /// It's only for the process of the app that was there when it was sent.
    Ends(u32, Event),
    /// The computer answers a reading, and the answer needs this long.
    Serves(u32, ReadingId, String, Millis),
    /// The computer gets a command. The reply needs this long, or it's lost.
    Does(u32, TapId, String, Command, Option<Millis>),
}

struct World {
    phone: Phone,
    random: Random,
    /// The app is another process after each end.
    process: u32,
    coming: Vec<(Millis, Coming)>,
    /// The row and its changes come in their order.
    last_row: Millis,

    /// The question as it really is.
    truth: Value,
    /// Where it is. Between two computers it's nowhere.
    place: Option<&'static str>,
    up: BTreeSet<&'static str>,
    answers: Vec<Entry>,
    notes: Vec<String>,
    /// For how many versions this phone has sent more than one answer.
    sent: BTreeMap<(u64, Option<i64>), BTreeSet<String>>,

    /// What the screen has in its fields, as Kotlin would keep it.
    screen: BTreeMap<Field, (u32, String)>,
    /// The words that the person has typed and not taken back, with the moment.
    typed: BTreeMap<Field, (String, Millis)>,
    /// The photos that the person has put beside each field and not taken out.
    photos: BTreeMap<PhotosOf, Vec<String>>,
    /// The photos of each question back that the computer has got.
    asked_with: Vec<Vec<String>>,
    /// Which version each page showed, by the page's number.
    pages: BTreeMap<u64, u64>,
    /// The photos of every question back that was given out, whatever has become of it.
    went_out: BTreeSet<String>,
    /// How often a computer was asked for the question.
    readings: usize,
    /// The field for the question back that each page showed, by its number, and its photos.
    asked_from: BTreeMap<u64, (Option<u32>, Vec<String>)>,
    /// The words that stood in each of these fields last. Whoever types there sees every letter at once, whatever page it is.
    typed_back: BTreeMap<u32, String>,
    /// The unsent notes on its document, and the answers for which they were asked and that have no end yet.
    unsent: NotesNow,
    asked_notes: BTreeMap<TapId, bool>,
    words: u32,
    is_closed: bool,
    is_well: bool,
    log: Vec<String>,
    seen: BTreeSet<String>,
}

fn version(record: &Value) -> u64 {
    record["revision"].as_u64().expect("a revision")
}

/// The question says which version it is, so the page shows it.
fn named(mut record: Value) -> Value {
    record["question"] = format!("v{}", version(&record)).into();
    record
}

fn is_open(record: &Value) -> bool {
    ["answeredAt", "canceledAt", "autoProceededAt"]
        .iter()
        .all(|name| record.get(name).is_none())
}

fn round(record: &Value) -> Option<i64> {
    record["round"].as_i64()
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random::new(case);
        let first = if random.once_in(2) {
            plain(1)
        } else {
            form(1, 1)
        };
        let mut truth = named(first);
        if random.once_in(2) {
            truth["review"] = "rv_1".into();
        }
        truth["answerPhotos"] = (!random.once_in(3)).into();
        let up = BTreeSet::from([STUDIO, HOME]);
        let is_listed = random.once_in(2);
        let phone = Phone::opens(phone_question::Opening {
            around: Self::around(&up),
            sender: Some(STUDIO.into()),
            ..crate::support::opening(is_listed.then(|| listed(STUDIO, &truth)))
        });
        let mut world = Self {
            phone,
            random,
            process: 0,
            coming: Vec::new(),
            last_row: 0,
            truth,
            place: Some(STUDIO),
            up,
            answers: Vec::new(),
            notes: Vec::new(),
            sent: BTreeMap::new(),
            screen: BTreeMap::new(),
            typed: BTreeMap::new(),
            photos: BTreeMap::from([(PhotosOf::Answer, vec![]), (PhotosOf::Back, vec![])]),
            asked_with: Vec::new(),
            pages: BTreeMap::new(),
            asked_from: BTreeMap::new(),
            went_out: BTreeSet::new(),
            readings: 0,
            typed_back: BTreeMap::new(),
            unsent: NotesNow::default(),
            asked_notes: BTreeMap::new(),
            words: 0,
            is_closed: false,
            is_well: false,
            log: Vec::new(),
            seen: BTreeSet::new(),
        };
        world.is_shown();
        world.acts();
        world
    }

    fn around(up: &BTreeSet<&str>) -> Around {
        let reach = |key: &str| {
            if up.contains(key) {
                Reach::Answering
            } else {
                SILENT
            }
        };
        around(&[(STUDIO, reach(STUDIO)), (HOME, reach(HOME))])
    }

    fn page(&self) -> &Page {
        self.phone.page()
    }

    fn now(&self) -> Millis {
        self.phone.now.steady
    }

    fn story(&self) -> String {
        // One case that runs alone tells everything.
        let is_alone = std::env::var("PHONE_QUESTION_CASE").is_ok();
        let lines = if is_alone { usize::MAX } else { 60 };
        let last = &self.log[self.log.len().saturating_sub(lines)..];
        let short = |line: &String| line.chars().take(250).collect::<String>();
        last.iter().map(short).collect::<Vec<_>>().join("\n")
    }

    /// Something happens on the phone now.
    fn happens(&mut self, event: Event) {
        let before = self.page().clone();
        self.log.push(match &event {
            Event::Read(number, ReadEnd::Answered(body)) => {
                format!(
                    "{} {number:?} {}",
                    self.now(),
                    String::from_utf8_lossy(body)
                )
            }
            Event::Around(_) => format!("{} up: {:?}", self.now(), self.up),
            _ => format!("{} {event:?}", self.now()),
        });
        self.phone.does(event.clone());
        let page = self.page();
        self.log.push(format!(
            "    {:?}, {:?}, {:?}, own {:?}",
            page.state, page.notice, page.armed, page.own_words
        ));
        self.is_shown();
        self.checks_what_is_sent(&before, &event);
        self.checks_the_photos(&before);
        self.check();
        self.acts();
    }

    /// The screen draws the page, and writes only into the fields that say so.
    fn is_shown(&mut self) {
        let page = self.phone.page().clone();
        for field in all_fields(&page) {
            let shown = find_field(&page, &field).expect("a field");
            let known = self.screen.get(&field).map(|(number, _)| *number);
            if known.is_none_or(|number| shown.number > number) {
                let content = (shown.number, shown.text.to_string());
                self.screen.insert(field, content);
            } else {
                let (_, text) = &self.screen[&field];
                assert_eq!(
                    **text,
                    *shown.text,
                    "{field:?} was written secretly\n{}",
                    self.story()
                );
            }
        }
        if let Some(about) = &page.about {
            let question = about.question.as_ref().expect("a question").plain();
            let version = question[1..].parse().expect("a version");
            let shown = *self.pages.entry(page.number).or_insert(version);
            assert_eq!(
                shown,
                version,
                "one number for two versions\n{}",
                self.story()
            );
        }
        if let Some(back) = &page.back {
            self.typed_back.insert(back.number, back.text.to_string());
        }
        let field = page.back.as_ref().map(|back| back.number);
        let photos = ids(&page.back_photos);
        let photos = photos.into_iter().map(Into::into).collect();
        self.asked_from.insert(page.number, (field, photos));
        self.seen.insert(name(&page));
    }

    /// Nothing goes out without a tap of the person, and nothing for a version that wasn't tapped.
    fn checks_what_is_sent(&mut self, before: &Page, event: &Event) {
        for action in &self.phone.actions {
            let Action::Send { command, .. } = action else {
                continue;
            };
            if let Command::Answer { notes: None, .. } = command {
                let along = before.document.as_ref().map(|its| &its.along);
                let is_said = matches!(
                    along,
                    None | Some(Along::Nothing | Along::Stay(_)) | Some(Along::Sent)
                );
                let has_none = self.unsent.with.goes.is_empty();
                assert!(is_said || has_none, "in silence\n{}", self.story());
            }
            let (sent, stood) = match command {
                Command::Answer { photos, .. } => (Some(photos), &before.answer_photos),
                Command::AskBack { photos, .. } => (Some(photos), &before.back_photos),
                _ => (None, &None),
            };
            if let Some(sent) = sent {
                let sent: Vec<&str> = sent.iter().map(|photo| &photo.id[..]).collect();
                assert_eq!(
                    sent,
                    ids(stood),
                    "others than the page showed\n{}",
                    self.story()
                );
            }
            let tapped = |page: &u64| self.pages[page];
            match (command, event) {
                // The notes had to go first. They were asked for by the same tap.
                (Command::Answer { .. }, Event::NotesAre(..) | Event::Notes(_)) => {
                    assert_eq!(before.state, State::Sending, "{}", self.story());
                }
                (Command::Answer { revision, .. }, Event::Send { page }) => {
                    assert_eq!(tapped(page), *revision, "{}", self.story());
                    assert_eq!(before.armed, Some(Armed::Answer), "{}", self.story());
                }
                (
                    Command::Answer {
                        revision, answer, ..
                    },
                    Event::SendWords { page },
                ) => {
                    assert_eq!(tapped(page), *revision, "{}", self.story());
                    assert_eq!(before.armed, Some(Armed::Answer), "{}", self.story());
                    let Some(Answering::Plain { words, .. }) = &before.answering else {
                        panic!("only a plain question has this button\n{}", self.story());
                    };
                    let typed = Answer::Words(words.text.trim().to_owned());
                    assert_eq!(*answer, typed, "{}", self.story());
                }
                (Command::Dismiss { revision, .. }, Event::Dismiss { page }) => {
                    assert_eq!(tapped(page), *revision, "{}", self.story());
                    assert_eq!(before.armed, Some(Armed::Dismiss), "{}", self.story());
                }
                (Command::AskBack { text, photos, .. }, Event::AskBack { page }) => {
                    let (field, stood) = &self.asked_from[page];
                    let words = &self.typed_back[&field.expect("there was a field")];
                    assert_eq!(text, words.trim(), "{}", self.story());
                    let sent = photos.iter().map(|photo| photo.id.clone());
                    assert_eq!(&sent.collect::<Vec<_>>(), stood, "{}", self.story());
                }
                (Command::Keep { .. }, Event::Keep)
                | (Command::TakeBack { .. }, Event::TakeBack) => {}
                _ => panic!("{command:?} because of {event:?}\n{}", self.story()),
            }
        }
    }

    /// A photo stays beside its field until it has gone with what it was for, or the question is over. And the storage always has
    /// exactly those that are still needed.
    fn checks_the_photos(&mut self, before: &Page) {
        let page = self.phone.page().clone();
        let is_over = |page: &Page| matches!(page.state, State::Settled(_));
        let lines = &self.phone.photos;
        let of_answer: Vec<&str> = lines.answer.iter().map(|photo| &photo.id[..]).collect();
        let of_back: Vec<&str> = lines.back.iter().map(|photo| &photo.id[..]).collect();
        if is_over(&page) {
            assert_eq!(of_answer, [""; 0], "nobody needs them\n{}", self.story());
            // Those of a question back that has gone out are needed until it's known what became of it.
            let has_gone_out = |photo: &&str| self.went_out.contains(*photo);
            assert!(
                of_back.iter().all(has_gone_out),
                "{of_back:?}\n{}",
                self.story()
            );
        } else if page.state != State::Looking && !matches!(page.state, State::Away { .. }) {
            assert_eq!(of_answer, ids(&page.answer_photos), "{}", self.story());
        }
        for (of, now) in [(PhotosOf::Answer, of_answer), (PhotosOf::Back, of_back)] {
            let now: Vec<String> = now.into_iter().map(Into::into).collect();
            let expected = &self.photos[&of];
            if now == *expected {
                continue;
            }
            let has_gone = |photo: &String| match of {
                PhotosOf::Answer => (self.answers.iter()).any(|entry| entry.photos.contains(photo)),
                PhotosOf::Back => self.asked_with.iter().any(|photos| photos.contains(photo)),
            };
            let was_over = is_over(&page) || is_over(before) || before.state == State::Looking;
            let missing = expected.iter().filter(|photo| !now.contains(photo));
            for photo in missing {
                assert!(
                    was_over || has_gone(photo),
                    "{photo} is lost\n{}",
                    self.story()
                );
            }
            let is_known = now.iter().all(|photo| expected.contains(photo));
            assert!(is_known, "{now:?} beside {expected:?}\n{}", self.story());
            self.log.push(format!("    {of:?} has the photos {now:?}"));
            self.photos.insert(of, now);
        }
    }

    /// The rules that hold at every moment.
    fn check(&self) {
        let page = self.page();

        // It never says "sent" when it isn't.
        if page.notice == Some(Notice::AnswerSent) {
            let is_recorded = self.answers.iter().any(|entry| entry.is_ours);
            assert!(is_recorded, "it wasn't sent\n{}", self.story());
        }
        if let State::Settled(Settled::Answered { by, answer, .. }) = &page.state {
            let version = self.pages[&page.number];
            let round = match answer {
                Some(RecordedWhole::Rounds(rounds)) => rounds.last().map(|round| round.round),
                _ => None,
            };
            let is_it = |entry: &&Entry| entry.revision == version && entry.round == round;
            let really = self.answers.iter().find(is_it).expect("it was answered");
            if *by == Some(AnsweredBy::Here) {
                assert!(really.is_ours, "it wasn't answered here\n{}", self.story());
            }
            let sent = self.sent.get(&(version, round)).map_or(0, BTreeSet::len);
            if really.is_ours && sent == 1 {
                assert_ne!(*by, Some(AnsweredBy::Elsewhere), "it was\n{}", self.story());
            }
        }

        // What was typed is there, and only once.
        let on_its_way: Vec<String> = (page.thread.iter())
            .filter(|entry| entry.way == Some(Way::OnItsWay))
            .map(|entry| entry.says.plain())
            .collect();
        let mut places: Vec<&str> = page.own_words.iter().map(|own| &*own.text).collect();
        let fields = all_fields(page);
        places.extend((fields.iter()).filter_map(|field| Some(&*find_field(page, field)?.text)));
        places.extend(on_its_way.iter().map(|text| &**text));
        for (words, _) in self.typed.values() {
            let times = places
                .iter()
                .filter(|place| place.contains(words.as_str()))
                .count();
            assert!(
                times <= 1,
                "{words} is there {times} times\n{}",
                self.story()
            );
            let has_no_place = matches!(page.state, State::Looking) && self.is_stored(words);
            assert!(
                times == 1 || has_no_place || self.has_arrived(words),
                "{words} is lost\n{page:#?}\n{}",
                self.story()
            );
        }

        // They have an end when nothing is on its way any more.
        let has_ended = !matches!(
            page.state,
            State::Sending | State::Unsure | State::Gone { .. }
        );
        let is_told = || {
            self.phone
                .actions
                .iter()
                .any(|it| matches!(it, Action::NotesEnded { .. }))
        };
        assert!(
            !has_ended || self.asked_notes.is_empty() || is_told(),
            "nobody says what became of the notes\n{}",
            self.story()
        );

        // Whatever is on its way has a moment at which the wait ends.
        if page.state == State::Sending {
            assert!(self.phone.question.wake_at().is_some(), "{}", self.story());
        }
    }

    fn is_stored(&self, words: &str) -> bool {
        let stored = self.phone.stored.as_ref();
        stored.is_some_and(|kept| String::from_utf8_lossy(kept.bytes()).contains(words))
    }

    /// The computer really has these words from this phone.
    fn has_arrived(&self, words: &str) -> bool {
        let mut ours = self.answers.iter().filter(|entry| entry.is_ours);
        ours.any(|entry| entry.text.contains(words))
            || self.notes.iter().any(|note| note.contains(words))
            || self.truth["thread"].to_string().contains(words)
    }

    // The world.

    fn delay(&mut self) -> Millis {
        if self.is_well {
            return 50;
        }
        let end = match self.random.below(10) {
            0..6 => 300,
            6..9 => 8_000,
            _ => 90_000,
        };
        self.random.below(end) as Millis
    }

    fn fails(&mut self, once_in: usize) -> bool {
        !self.is_well && self.random.once_in(once_in)
    }

    fn comes(&mut self, after: Millis, what: Coming) {
        self.coming.push((self.now() + after, what));
    }

    /// The world does what the machine wants.
    fn acts(&mut self) {
        for action in std::mem::take(&mut self.phone.actions) {
            self.log.push(format!("    -> {action:?}"));
            let (there, back) = (self.delay(), self.delay());
            match action {
                Action::Read { reading, computer } => {
                    self.readings += 1;
                    if self.fails(30) {
                        continue;
                    }
                    let computer = computer.as_str().to_owned();
                    self.comes(there, Coming::Serves(self.process, reading, computer, back));
                }
                Action::Send {
                    tap,
                    computer,
                    command,
                } => {
                    if let Command::AskBack { photos, .. } = &command {
                        self.went_out
                            .extend(photos.iter().map(|photo| photo.id.clone()));
                    }
                    if let Command::Answer {
                        revision,
                        answer,
                        photos,
                        ..
                    } = &command
                    {
                        let key = (*revision, round(&self.truth).filter(|_| is_form(answer)));
                        self.sent
                            .entry(key)
                            .or_default()
                            .insert(format!("{answer:?} {photos:?}"));
                    }
                    if self.fails(6) {
                        let why = [
                            NotSent::Unreachable,
                            NotSent::Updating,
                            NotSent::Restoring,
                            NotSent::NotStored,
                        ];
                        let end = TapEnd::NotSent(self.random.one_of(&why));
                        let event = Event::Ended(tap, end);
                        self.comes(back, Coming::Ends(self.process, event));
                        continue;
                    }
                    let is_lost = self.fails(4);
                    if is_lost {
                        // Whoever sends has looked once more, and either saw the question or didn't.
                        let record = self.random.once_in(2).then(|| raw(&self.truth));
                        let event = Event::Ended(tap, TapEnd::Unknown { record });
                        self.comes(back, Coming::Ends(self.process, event));
                    }
                    if is_lost && self.random.once_in(2) {
                        continue;
                    }
                    let count = match &command {
                        Command::Answer { photos, .. } | Command::AskBack { photos, .. } => {
                            photos.len()
                        }
                        _ => 0,
                    };
                    let mut there = there;
                    if count > 0 && !is_lost {
                        self.seen.insert("photos".to_owned());
                        let progress = |brings_photos| Progress {
                            brings_photos,
                            can_be_taken_back: brings_photos,
                            ..Progress::default()
                        };
                        let begins = Event::Progress(tap, progress(true));
                        self.comes(0, Coming::Ends(self.process, begins));
                        there += self.random.below(60_000) as Millis;
                        let how_far = HowFar {
                            number: 1,
                            of: count,
                            percent: 40,
                        };
                        let half = Event::PhotosAre(tap, how_far);
                        self.comes(there / 2, Coming::Ends(self.process, half));
                        if self.fails(4) {
                            self.seen.insert("photos stopped".to_owned());
                            let photo = match &command {
                                Command::Answer { photos, .. }
                                | Command::AskBack { photos, .. } => photos[0].id.clone(),
                                _ => unreachable!(),
                            };
                            let why = PhotoProblem::Damaged;
                            let stopped = Event::PhotoStopped { tap, photo, why };
                            self.comes(there, Coming::Ends(self.process, stopped));
                            let end = TapEnd::NotSent(NotSent::WithoutPhotos);
                            let end = Event::Ended(tap, end);
                            self.comes(there, Coming::Ends(self.process, end));
                            continue;
                        }
                        let ends = Event::Progress(tap, progress(false));
                        self.comes(there, Coming::Ends(self.process, ends));
                    }
                    if !is_lost && self.fails(3) {
                        // Its Fonso moves, and whoever sends waits for that.
                        let progress = |is_moving| {
                            let can_be_taken_back = is_moving;
                            let progress = Progress {
                                is_moving,
                                brings_photos: false,
                                can_be_taken_back,
                            };
                            Event::Progress(tap, progress)
                        };
                        self.comes(there, Coming::Ends(self.process, progress(true)));
                        there += self.random.below(20_000) as Millis;
                        self.comes(there, Coming::Ends(self.process, progress(false)));
                    }
                    let computer = computer.as_str().to_owned();
                    let reply = (!is_lost).then_some(back);
                    let does = Coming::Does(self.process, tap, computer, command, reply);
                    self.comes(there, does);
                }
                Action::Recall(tap) => {
                    let waits = |what: &Coming| {
                        match what {
                            Coming::Does(process, its, ..) => {
                                *its == tap && *process == self.process
                            }
                            // Its photos would have been refused in a moment.
                            Coming::Ends(_, Event::Ended(its, TapEnd::NotSent(why))) => {
                                *its == tap && *why == NotSent::WithoutPhotos
                            }
                            _ => false,
                        }
                    };
                    let is_progress = |what: &Coming| matches!(what, Coming::Ends(_, Event::Progress(its, _) | Event::PhotosAre(its, _) | Event::PhotoStopped { tap: its, .. }) if *its == tap);
                    let is_back = Event::Ended(tap, TapEnd::NotSent(NotSent::TakenBack));
                    let is_taken =
                        |what: &Coming| matches!(what, Coming::Ends(_, event) if *event == is_back);
                    if self.coming.iter().any(|(_, what)| is_taken(what)) {
                        // The person has tapped twice.
                        continue;
                    }
                    let before = self.coming.len();
                    self.coming.retain(|(_, what)| !waits(what));
                    assert!(self.coming.len() < before, "it's out\n{}", self.story());
                    self.coming.retain(|(_, what)| !is_progress(what));
                    let end = Event::Ended(tap, TapEnd::NotSent(NotSent::TakenBack));
                    self.comes(back, Coming::Ends(self.process, end));
                }
                Action::TakeNotes { tap, .. } => {
                    self.asked_notes.insert(tap, false);
                    let count = self.unsent.with.goes.notes;
                    let notes = if self.fails(4) {
                        NotesAre::Staying(None)
                    } else {
                        NotesAre::Ready((count > 0).then(|| r#"{"notes":[]}"#.to_owned()))
                    };
                    self.comes(
                        back,
                        Coming::Ends(self.process, Event::NotesAre(tap, notes)),
                    );
                }
                Action::NotesEnded { tap, end } => {
                    let has_doubt = end == VerdictEnd::Unknown;
                    let said = self.asked_notes.remove(&tap);
                    let said = said.unwrap_or_else(|| panic!("two ends\n{}", self.story()));
                    assert!(!(said && has_doubt), "twice in doubt\n{}", self.story());
                    if has_doubt {
                        self.asked_notes.insert(tap, true);
                    }
                    if end == VerdictEnd::Taken {
                        let is_ours = self.answers.iter().any(|entry| entry.is_ours);
                        assert!(is_ours, "they weren't taken\n{}", self.story());
                        self.unsent.with.goes = Count::default();
                        self.notes_are_said();
                    }
                }
                Action::Keep { .. } | Action::Forget => unreachable!("the phone has done it"),
            }
        }
    }

    fn arrives(&mut self, what: Coming) {
        match what {
            Coming::Arrives(event) => {
                if !self.is_closed || !self.phone.question.is_over() {
                    self.happens(event);
                }
            }
            Coming::Ends(process, event) => {
                if process == self.process {
                    self.happens(event);
                }
            }
            Coming::Serves(process, reading, computer, back) => {
                let end = if !self.up.contains(computer.as_str()) {
                    ReadEnd::Failed
                } else {
                    let is_there = self.place == Some(&computer);
                    answer(is_there.then_some(&self.truth))
                };
                self.comes(back, Coming::Ends(process, Event::Read(reading, end)));
            }
            Coming::Does(process, tap, computer, command, back) => {
                let end = if !self.up.contains(computer.as_str()) {
                    TapEnd::NotSent(NotSent::Unreachable)
                } else if self.place != Some(&computer) {
                    crate::support::refused("not_found", None)
                } else {
                    self.serves(&command)
                };
                self.log
                    .push(format!("{} the computer: {end:?}", self.now()));
                if let Some(back) = back {
                    self.comes(back, Coming::Ends(process, Event::Ended(tap, end)));
                }
            }
        }
    }

    /// What the service does with a command.
    fn serves(&mut self, command: &Command) -> TapEnd {
        let refused = |code: &str, truth: &Value| crate::support::refused(code, Some(truth));
        let recorded = |truth: &Value| crate::support::recorded(truth);
        match command {
            Command::Answer {
                revision,
                answer,
                photos,
                ..
            } => {
                if !is_open(&self.truth) {
                    return refused("conflict", &self.truth);
                }
                if version(&self.truth) != *revision {
                    return refused("ask_revised", &self.truth);
                }
                if !photos.is_empty() && self.truth["answerPhotos"] != true {
                    return refused("attachments_not_supported_for_ask", &self.truth);
                }
                let photos = photos.iter().map(|photo| photo.id.clone()).collect();
                self.is_answered(answer, photos, true);
                recorded(&self.truth)
            }
            Command::Dismiss { revision, .. } => {
                if !is_open(&self.truth) {
                    return refused("already_resolved", &self.truth);
                }
                if version(&self.truth) != *revision {
                    return refused("ask_revised", &self.truth);
                }
                self.changes(&json!({ "canceledAt": 9, "resolution": "dismissed" }));
                recorded(&self.truth)
            }
            Command::AskBack {
                text, at, photos, ..
            } => {
                if !is_open(&self.truth) {
                    return crate::support::refused("ask_not_open", None);
                }
                let photos = photos.iter().map(|photo| photo.id.clone()).collect();
                self.asked_with.push(photos);
                let mut thread = self.truth["thread"].as_array().cloned().unwrap_or_default();
                thread.push(json!({ "who": "user", "text": text, "atMs": at }));
                self.changes(&json!({ "thread": thread }));
                let thread = raw(&self.truth["thread"]);
                TapEnd::Recorded(phone_question::Recorded::Thread(thread))
            }
            Command::Keep { .. } | Command::TakeBack { .. } if !is_open(&self.truth) => {
                crate::support::refused("ask_not_open", None)
            }
            Command::Keep { note, .. } => {
                self.notes.extend(note.clone());
                let mark = json!({ "at_ms": 7, "note": note });
                self.changes(&json!({ "kept_for_later": mark }));
                let kept = Some(raw(&self.truth["kept_for_later"]));
                TapEnd::Recorded(phone_question::Recorded::Kept(kept))
            }
            Command::TakeBack { .. } => {
                self.changes(&json!({ "kept_for_later": null }));
                TapEnd::Recorded(phone_question::Recorded::Kept(None))
            }
            Command::Again { .. } => unreachable!("these questions don't offer reopening"),
        }
    }

    fn is_answered(&mut self, answer: &Answer, photos: Vec<String>, is_ours: bool) {
        let attached = vec![json!({ "kind": "file", "title": "x.jpg" }); photos.len()];
        self.truth["answerAttachments"] = attached.into();
        self.answers.push(Entry {
            revision: version(&self.truth),
            round: round(&self.truth),
            is_ours,
            text: format!("{answer:?}"),
            photos,
        });
        match answer {
            Answer::Words(words) => self.changes(&json!({ "answer": words, "answeredAt": 5 })),
            Answer::Proposal { .. } => unreachable!("nobody proposes anything in this world"),
            Answer::Form(answers) => {
                let round = round(&self.truth).expect("a round");
                let values = answers.iter().map(|(id, given)| (id.clone(), value(given)));
                let values = Value::Object(values.collect());
                let mut next = with(
                    self.truth.clone(),
                    &json!({ "answer": "-", "answeredAt": 5 }),
                );
                crate::support::gives_answers(&mut next, round, &values);
                self.is_now(next);
            }
        }
    }

    fn changes(&mut self, members: &Value) {
        self.is_now(with(self.truth.clone(), members));
    }

    /// The question is this now, and the list will say so.
    fn is_now(&mut self, truth: Value) {
        self.truth = truth;
        self.row_comes(false);
    }

    fn row_comes(&mut self, moving: bool) {
        // While it moves, the list keeps the row of the old computer.
        let place = self.place.unwrap_or(STUDIO);
        if !self.up.contains(place) && !moving {
            return;
        }
        let event = if is_open(&self.truth) || moving {
            Event::Listed(Listed {
                moving,
                ..listed(place, &self.truth)
            })
        } else {
            Event::NotListed
        };
        let at = (self.now() + self.delay()).max(self.last_row);
        self.last_row = at;
        self.coming.push((at, Coming::Arrives(event)));
    }

    /// Lets the time pass with everything that arrives in it.
    fn runs(&mut self, span: Millis) {
        let end = self.now() + span;
        loop {
            // What comes at the same moment comes in the order in which it was sent.
            self.coming.sort_by_key(|(at, _)| *at);
            let arrives = self.coming.first().map(|(at, _)| *at);
            let wakes = self.phone.question.wake_at();
            let next = arrives.into_iter().chain(wakes).min();
            let Some(at) = next.filter(|at| *at <= end) else {
                break;
            };
            self.phone.passes(at - self.now());
            if arrives.is_some_and(|arrives| arrives <= self.now()) {
                let (_, what) = self.coming.remove(0);
                self.arrives(what);
            } else {
                self.happens(Event::Tick);
                let wakes = self.phone.question.wake_at();
                assert!(
                    wakes.is_none_or(|at| at > self.now()),
                    "it spins\n{}",
                    self.story()
                );
            }
        }
        self.phone.passes(end - self.now());
    }

    /// Android ends the app, and the person opens the page again, from the list or from an alert.
    fn starts_again(&mut self) {
        let now = self.now();
        let stored: Vec<Field> = (self.typed.iter())
            .filter(|(_, (words, at))| {
                let is_kept = self.is_stored(words) || self.has_arrived(words);
                assert!(
                    is_kept || now - at <= 5 * SECOND,
                    "{words} isn't kept\n{}",
                    self.story()
                );
                is_kept
            })
            .map(|(field, _)| field.clone())
            .collect();
        self.typed.retain(|field, _| stored.contains(field));
        self.process += 1;
        self.opens_anew();
    }

    fn opens_anew(&mut self) {
        self.screen.clear();
        self.pages.clear();
        self.asked_from.clear();
        self.typed_back.clear();
        self.is_closed = false;
        let place = self.place.filter(|place| self.up.contains(place));
        let row = place.filter(|_| is_open(&self.truth) && !self.random.once_in(3));
        let row = row.map(|place| listed(place, &self.truth));
        self.log.push(format!(
            "{} it opens anew, in the list: {}",
            self.now(),
            row.is_some()
        ));
        // The lists are read anew, so what was on its way from them is in the row already.
        let is_row = |what: &Coming| matches!(what, Coming::Arrives(_));
        self.coming.retain(|(_, what)| !is_row(what));
        let opening = phone_question::Opening {
            around: Self::around(&self.up),
            sender: Some(STUDIO.into()),
            kept: self.phone.stored.clone(),
            ..crate::support::opening(row)
        };
        let now = self.phone.now;
        let lines = self.phone.photos.clone();
        let stored = self.phone.stored.clone();
        self.phone = Phone::opens_at(opening, now);
        if self.phone.stored == stored {
            self.phone.photos = lines;
        }
        self.asked_notes.clear();
        self.is_shown();
        let before = self.page().clone();
        self.checks_the_photos(&before);
        self.check();
        self.acts();
        self.notes_are_said();
        if self.place.is_some() {
            self.row_comes(false);
        } else {
            self.row_comes(true);
        }
    }

    /// Somebody tells the page how it stands with the notes.
    fn notes_are_said(&mut self) {
        let event = Event::Notes(self.unsent.clone());
        self.comes(0, Coming::Ends(self.process, event));
    }

    fn new_word(&mut self) -> String {
        self.words += 1;
        format!("word{}.", self.words)
    }

    /// The Fonso, another device, or the network does something.
    fn world_goes_on(&mut self) {
        let what = self.random.below(9);
        // Between two computers nobody can do anything with it.
        if what < 5 && self.place.is_none() {
            return;
        }
        match what {
            0 => {
                // It edits its question.
                if !is_open(&self.truth) {
                    return;
                }
                let revision = version(&self.truth) + 1;
                let mut next = with(self.truth.clone(), &json!({ "revision": revision }));
                if let Some(round) = round(&next) {
                    let rounds = next["rounds"].as_array_mut().expect("rounds");
                    let its = rounds.iter_mut().find(|one| one["round"] == round);
                    let mut questions = crate::support::questions();
                    questions[2]["recommended"] = format!("name {revision}").into();
                    let asked = questions.as_array_mut().expect("questions");
                    asked.remove(self.random.below(asked.len()));
                    its.expect("the round")["questions"] = questions;
                } else if self.random.once_in(2) {
                    next["options"] =
                        json!([{ "label": "Staging" }, { "label": format!("Option {revision}") }]);
                }
                if self.random.once_in(4) {
                    let takes = next["answerPhotos"] != true;
                    next["answerPhotos"] = takes.into();
                }
                self.is_now(named(next));
            }
            1 => {
                // It says something.
                let mut thread = self.truth["thread"].as_array().cloned().unwrap_or_default();
                let at = self.phone.now.real;
                thread.push(json!({ "who": "agent", "text": "Because.", "atMs": at }));
                self.changes(&json!({ "thread": thread }));
            }
            2 => {
                // Another device answers first.
                if !is_open(&self.truth) || self.random.once_in(2) {
                    return;
                }
                let words = format!("other {}", self.new_word());
                let answer = match round(&self.truth) {
                    None => Answer::Words(words),
                    Some(_) => {
                        let answers = [("codeName".to_owned(), Given::Text(words))];
                        Answer::Form(answers.into_iter().collect())
                    }
                };
                self.is_answered(&answer, Vec::new(), false);
            }
            3 => {
                // A settled question opens again: a further round, or it's asked anew.
                if is_open(&self.truth) {
                    return;
                }
                let revision = version(&self.truth) + 1;
                let mut next = self.truth.clone();
                let members = next.as_object_mut().expect("a record");
                for name in [
                    "answer",
                    "answerAttachments",
                    "answeredAt",
                    "canceledAt",
                    "resolution",
                    "autoProceededAt",
                ] {
                    members.remove(name);
                }
                next["revision"] = revision.into();
                if let Some(round) = round(&next) {
                    let last = self
                        .answers
                        .last()
                        .is_some_and(|entry| entry.round == Some(round));
                    if last {
                        next["round"] = (round + 1).into();
                        let questions = crate::support::questions();
                        let rounds = next["rounds"].as_array_mut().expect("rounds");
                        rounds.push(json!({ "round": round + 1, "questions": questions }));
                    }
                }
                self.is_now(named(next));
            }
            4 => {
                // It goes ahead without an answer.
                if is_open(&self.truth) && self.random.once_in(3) {
                    self.changes(&json!({ "autoProceededAt": 5 }));
                }
            }
            5 | 6 => {
                // It moves, or arrives. Only open questions move along with a Fonso.
                if self.place.is_none() {
                    self.arrives_at(None);
                } else if is_open(&self.truth) {
                    self.place = None;
                    self.row_comes(true);
                }
            }
            _ => {
                let computer = self.random.one_of(&[STUDIO, HOME]);
                if !self.up.remove(computer) {
                    self.up.insert(computer);
                }
                let around = Self::around(&self.up);
                self.coming
                    .push((self.now(), Coming::Arrives(Event::Around(around))));
                if self.place == Some(computer) {
                    self.row_comes(false);
                }
            }
        }
    }

    fn arrives_at(&mut self, place: Option<&'static str>) {
        let place = place.unwrap_or_else(|| self.random.one_of(&[STUDIO, HOME]));
        self.place = Some(place);
        self.row_comes(false);
    }

    /// The person does something on the page.
    fn person_goes_on(&mut self) {
        if self.is_closed {
            self.is_closed = false;
            if self.phone.question.is_over() {
                self.process += 1;
                return self.opens_anew();
            }
            return self.happens(Event::Open);
        }
        let page = self.page().clone();
        // Now and then the finger was on an older page.
        let old = self.random.below(3) as u64 * u64::from(self.random.once_in(4));
        let number = page.number.saturating_sub(old);
        let number = if self.pages.contains_key(&number) {
            number
        } else {
            page.number
        };
        match self.random.below(24) {
            19..22 => {
                let of = self.random.one_of(&[PhotosOf::Answer, PhotosOf::Back]);
                self.words += 1;
                let photo = crate::support::photo(&format!("photo{}", self.words));
                if self.phone.question.may_add(of, &photo).is_ok() {
                    let photos = self.photos.get_mut(&of).expect("a field");
                    photos.push(photo.id.clone());
                }
                self.happens(Event::AddPhoto { of, photo });
            }
            22 | 23 => {
                let of = self.random.one_of(&[PhotosOf::Answer, PhotosOf::Back]);
                let shown = match of {
                    PhotosOf::Answer => ids(&page.answer_photos),
                    PhotosOf::Back => ids(&page.back_photos),
                };
                if !shown.is_empty() {
                    let photo = self.random.one_of(&shown).to_owned();
                    if self.phone.question.may_remove(of) {
                        let photos = self.photos.get_mut(&of).expect("a field");
                        photos.retain(|its| *its != photo);
                    }
                    self.happens(Event::RemovePhoto { of, photo });
                }
            }
            16 => {
                if page
                    .sending
                    .is_some_and(|sending| sending.can_be_taken_back)
                {
                    self.happens(Event::Recall);
                }
            }
            17 => {
                self.unsent.with.goes.notes = self.random.below(3);
                self.unsent.with.edition += 1;
                self.notes_are_said();
            }
            18 => self.happens(Event::WithoutNotes),
            0..5 => {
                let fields: Vec<Field> = (all_fields(&page).into_iter())
                    .filter(|field| !find_field(&page, field).expect("a field").locked)
                    .filter(|_| page.can.dismiss != Err(phone_question::NotYet::NotOpen))
                    .collect();
                if fields.is_empty() {
                    return;
                }
                let field = self.random.one_of(&fields);
                let words = self.new_word();
                let now = self.now();
                self.typed.insert(field.clone(), (words.clone(), now));
                let (number, _) = self.screen[&field];
                self.screen.insert(field.clone(), (number, words.clone()));
                self.happens(Event::Typed {
                    field,
                    number,
                    text: words,
                });
            }
            5 => {
                let option = match &page.answering {
                    Some(Answering::Plain { options, .. }) if !options.is_empty() => {
                        self.random.one_of(options).label.to_string()
                    }
                    _ => "a".to_owned(),
                };
                let question = round(&self.truth).map(|_| "the_route".to_owned());
                self.happens(Event::Chose { question, option });
            }
            6 => {
                let on = self.random.once_in(2);
                self.happens(Event::Ticked {
                    question: "platforms".to_owned(),
                    option: "y".to_owned(),
                    on,
                });
            }
            7..10 => {
                let sends_words = self.random.once_in(3);
                let send = |page| match sends_words {
                    true => Event::SendWords { page },
                    false => Event::Send { page },
                };
                self.happens(send(number));
                let pause = self.random.below(1_500) as Millis;
                self.runs(pause);
                let page = self.page().number;
                self.happens(send(page));
            }
            10 => {
                // Now and then the tap was on a page from before.
                let earlier = self.random.below(4) as u64;
                let page = number.saturating_sub(earlier);
                let page = if self.asked_from.contains_key(&page) {
                    page
                } else {
                    number
                };
                self.happens(Event::AskBack { page });
            }
            11 => {
                let is_kept = page.kept.is_some();
                self.happens(if is_kept {
                    Event::TakeBack
                } else {
                    Event::Keep
                });
            }
            12 => {
                self.happens(Event::Dismiss { page: number });
                self.runs(SECOND);
                if self.random.once_in(4) {
                    let page = self.page().number;
                    self.happens(Event::Dismiss { page });
                }
            }
            13 => {
                // Only what stands there is deleted.
                let is_shown =
                    |words: &str| page.own_words.iter().any(|own| own.text.contains(words));
                self.typed.retain(|_, (words, _)| !is_shown(words));
                if !page.own_words.is_empty() {
                    // With the words it may forget which answer was its own.
                    for answers in self.sent.values_mut() {
                        answers.insert("forgotten".to_owned());
                    }
                }
                self.happens(Event::DeleteWords { page: page.number });
            }
            14 => {
                self.happens(Event::Close);
                self.is_closed = true;
            }
            _ if self.now() % 2 == 0 => self.is_in_the_back(),
            _ => self.happens(Event::TryNow),
        }
    }

    /// The app is in the back for a while, now and then for a day. **Nobody is asked for the question meanwhile.**
    fn is_in_the_back(&mut self) {
        self.happens(Event::Back);
        let readings = self.readings;
        let span = match self.random.below(4) {
            0 => 0,
            1 | 2 => self.random.below(120_000) as Millis,
            _ => 24 * 60 * MINUTE,
        };
        self.runs(span);
        assert_eq!(self.readings, readings, "in the back\n{}", self.story());
        self.happens(Event::Front);
    }

    /// Nothing happens any more, and the page stays in front. Whatever it waits for, the pauses are 50 seconds by then. When the
    /// question is between two computers, each time both are asked, and the first one once more.
    fn has_a_quiet_hour(&mut self) {
        self.runs(10 * MINUTE);
        let readings = self.readings;
        self.runs(60 * MINUTE);
        let asked = self.readings - readings;
        assert!(asked <= 3 * 72, "{asked} readings\n{}", self.story());
        if asked > 0 {
            self.seen.insert("asked in a quiet hour".to_owned());
        }
    }
}

/// The ids of the photos beside a field.
fn ids(photos: &Option<Photos>) -> Vec<&str> {
    let photos = photos.as_ref().map_or(&[][..], |photos| &photos.photos);
    photos.iter().map(|photo| &photo.id[..]).collect()
}

fn is_form(answer: &Answer) -> bool {
    matches!(answer, Answer::Form(_))
}

fn value(given: &Given) -> Value {
    match given {
        Given::Option(text) | Given::Text(text) => text.as_str().into(),
        // As the service writes numbers.
        Given::Number(number) => json!(number),
        Given::Own(words) => json!({ "own": words }),
        Given::Several { options, own } => {
            let mut all: Vec<Value> = options.iter().map(|id| id.as_str().into()).collect();
            all.extend(own.iter().map(|words| json!({ "own": words })));
            all.into()
        }
    }
}

fn all_fields(page: &Page) -> Vec<Field> {
    let mut fields = Vec::new();
    match &page.answering {
        Some(Answering::Plain { .. }) => fields.push(Field::Words),
        Some(Answering::Form { questions, .. }) => {
            for row in questions {
                fields.push(match row.field {
                    FormField::Options { .. } => Field::Own(row.id.clone()),
                    // Numbers and words that aren't numbers would keep the form from being sent for ever.
                    FormField::Number { .. } | FormField::Recommended(_) => continue,
                    FormField::Text { .. } => Field::Question(row.id.clone()),
                });
            }
        }
        _ => {}
    }
    fields.extend(page.back.is_some().then_some(Field::Back));
    fields.extend(page.note.is_some().then_some(Field::Note));
    fields
}

/// The states and lines that the random runs have seen, so that a rule that never applied is found.
fn name(page: &Page) -> String {
    let first = |text: String| {
        let end = text.find([' ', '{']).unwrap_or(text.len());
        text[..end].to_owned()
    };
    let state = first(format!("{:?}", page.state));
    let notice = page.notice.as_ref().map(|notice| match notice {
        Notice::NotDone(What::Answer, Why::Notes | Why::NewNotes) => format!("{notice:?}"),
        _ => first(format!("{notice:?}")),
    });
    if page.sending.is_some_and(|sending| sending.waits_for_a_move) {
        return format!("{state} waits for a move");
    }
    format!("{state} {}", notice.unwrap_or_default())
}

#[test]
fn whatever_happens_nothing_is_lost_and_nothing_is_claimed() {
    let chosen = std::env::var("PHONE_QUESTION_CASE").ok();
    let cases = match &chosen {
        Some(case) => {
            let case: u64 = case.parse().expect("a number");
            case..case + 1
        }
        None => {
            let many = std::env::var("PHONE_QUESTION_CASES").ok();
            0..many.map_or(2_500, |many| many.parse().expect("a number"))
        }
    };
    let seen = std::sync::Mutex::new(BTreeSet::new());
    let next = std::sync::Mutex::new(cases);
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                while let Some(case) = next.lock().map_or(None, |mut cases| cases.next()) {
                    // In every fourth one the app ends after each single step.
                    let run = std::panic::AssertUnwindSafe(|| one_case(case, case % 4 == 3));
                    match std::panic::catch_unwind(run) {
                        Ok(more) => seen.lock().expect("no other has failed").extend(more),
                        Err(why) => {
                            eprintln!("PHONE_QUESTION_CASE={case}");
                            std::panic::resume_unwind(why);
                        }
                    }
                }
            });
        }
    });
    let seen = seen.into_inner().expect("no case has failed");
    if chosen.is_none() {
        for expected in [
            "Looking ",
            "Away ",
            "Gone ",
            "Open ",
            "Sending ",
            "Sending waits for a move",
            "Open waits for a move",
            "Unsure Settling(Answer)",
            "Settled(Answered ",
            "Settled(Answered AnswerSent",
            "Settled(Answered AlreadyAnswered",
            "Open Updated",
            "Open NotDone(Answer,",
            "Open NotDone(AskBack,",
            "Open NotDone(Answer, Notes)",
            "Open NotDone(Answer, NewNotes)",
            "Open Settling(AskBack)",
            "Settled(Dismissed ",
            "Settled(WentAhead ",
            "photos",
            "photos stopped",
            "photos not taken",
            "asked in a quiet hour",
        ] {
            assert!(
                seen.contains(expected),
                "nobody has seen {expected:?}: {seen:#?}"
            );
        }
    }
}

fn one_case(case: u64, always_ends: bool) -> BTreeSet<String> {
    let mut world = World::new(case);
    for _ in 0..80 {
        match world.random.below(20) {
            0..6 => world.world_goes_on(),
            6..19 => world.person_goes_on(),
            _ => world.starts_again(),
        }
        let time = match world.random.below(10) {
            0..5 => 0,
            5..8 => world.random.below(1_000),
            8 => world.random.below(20_000),
            _ => world.random.below(120_000),
        };
        world.runs(time as Millis);
        if always_ends {
            world.starts_again();
        }
    }

    if case.is_multiple_of(4) {
        world.has_a_quiet_hour();
    }

    // Now everything works, and the question is somewhere.
    world.is_well = true;
    world.up = BTreeSet::from([STUDIO, HOME]);
    let around = World::around(&world.up);
    if world.is_closed {
        world.person_goes_on();
    }
    world.happens(Event::Around(around));
    // The app always tells the page how many notes are unsent. Until it has, an answer to a question with a document waits.
    world.notes_are_said();
    let place = world.place;
    world.arrives_at(place);
    world.runs(10 * MINUTE);
    if !is_open(&world.truth) {
        let nothing = phone_question::KeptPhotos::default();
        assert_eq!(world.phone.photos, nothing, "{}", world.story());
    }
    let page = world.page().clone();
    if is_open(&world.truth) {
        assert_eq!(
            page.state,
            State::Open,
            "{}\n{:?}",
            world.story(),
            world.truth
        );
        assert_eq!(world.pages[&page.number], version(&world.truth));
        // The person makes it right and sends it.
        let question = round(&world.truth).map(|_| "the_route".to_owned());
        let option = question.as_ref().map_or("Staging", |_| "a").to_owned();
        world.happens(Event::Chose { question, option });
        if round(&world.truth).is_some() {
            world.happens(Event::OwnWords {
                question: Some("platforms".to_owned()),
                on: false,
            });
        }
        if world.page().can.send == Err(NotYet::PhotosNotTaken) {
            world.seen.insert("photos not taken".to_owned());
            let of = PhotosOf::Answer;
            for photo in world.photos[&of].clone() {
                let photos = world.photos.get_mut(&of).expect("a field");
                photos.retain(|its| *its != photo);
                world.happens(Event::RemovePhoto { of, photo });
            }
        }
        for _ in 0..2 {
            let page = world.page().number;
            world.happens(Event::Send { page });
            world.runs(SECOND);
        }
        world.runs(3 * MINUTE);
        let page = world.page();
        let State::Settled(Settled::Answered { by, .. }) = &page.state else {
            panic!("it isn't sent: {page:#?}\n{}", world.story());
        };
        assert_eq!(*by, Some(AnsweredBy::Here));
        assert_eq!(page.notice, Some(Notice::AnswerSent));
    } else {
        assert!(
            matches!(page.state, State::Settled(_)),
            "{page:#?}\n{}",
            world.story()
        );
    }
    // Then nothing is left to do.
    world.runs(5 * SECOND);
    assert_eq!(world.phone.question.wake_at(), None);
    world.seen
}
