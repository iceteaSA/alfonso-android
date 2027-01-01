//! The Fonsos' pictures: where the pages, the computers, the storage and the drawing thread meet [`phone_pictures`], which
//! decides.
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | pages: who is shown and how | pictures `Wants` | the whole list, before everything else of the same turn | [`follow_the_faces`](Meeting::follow_the_faces) |
//! | driver: a new session | pictures `Answers` | also when a service has come back within a session | [`report`](Meeting::report), [`offers_others`](Meeting::offers_others) |
//! | driver: the end of a session, or the computer is unpaired | pictures `Silent` | | [`forget_session`](Meeting::forget_session), [`pair`](Meeting::pair) |
//! | pages: a computer has sent other names | pictures `NamesChanged` | after the wants that follow from them | [`answered`](Meeting::answered) |
//! | the other half of the loop: a question or approval is open | pictures `Wants` | its Fonso comes first | [`follow_the_faces`](Meeting::follow_the_faces) |
//! | a feature: its page shows these pictures | pictures `Wants` | right behind that one. A creature that no computer knows is `Made` here | [`follow_the_faces`](Meeting::follow_the_faces) |
//! | pictures `Look` | driver | with a number that the other half of the loop never uses | [`does`](Meeting::does) |
//! | driver `Looked` | pictures | a refusal is no answer | [`picture_looked`](Meeting::picture_looked) |
//! | pictures `Show` | pages `Faces` | all of one turn together | [`follow_the_faces`](Meeting::follow_the_faces) |
//! | pictures: genomes, files | the work loop, for its two threads | see [`ToDo`] | [`does`](Meeting::does) |
//! | pictures `Show`, `DeleteFiles` | the file of the alerts | one picture for each Fonso, for an alert that comes while the app doesn't run | [`does`](Meeting::does) |
//! | the app: a file can't be read | drawing thread, pictures `FileGone` | when that has found it so, and the app can hear of it | [`is_gone`](Meeting::is_gone) |
//!
//! Everything waits for the end of the turn. A burst of news makes one list of wants then, and an event never finds one
//! that is out of date.

use std::collections::HashMap;
use std::sync::Arc;

use phone_changes::Answer;
use phone_link::LinkId;
use phone_pictures::{
    Action, Body, Drawn, Effort, Event, FileName, Found, LookId, Pictures, Sizes, Use, Want,
    are_of_the_same_creature,
};
use phone_views::{
    ComputerKey, Face, FaceIn, FonsoId, Input, Millis, Mood, NewFace, Now, Picture, Portrayed,
};

use phone_feature::{Creature, Portrait, PortraitSize, Whose};

use super::Meeting;
use crate::calls::Call;
use crate::driver::{LookNumber, Order};
use crate::pictures::easel;
use crate::pictures::wants::wants;
use crate::storing::GenomeJob;

/// What the work loop has to give to its threads.
#[derive(Default)]
pub(crate) struct ToDo {
    /// For the thread of the storage: what a picture waits for. To be given before everything else that is written.
    pub reads: Vec<GenomeJob>,
    /// For the same thread, in this order. Nobody waits for it.
    pub writes: Vec<GenomeJob>,
    /// For the drawing thread, in this order.
    pub drawing: Vec<easel::Job>,
    /// For the file of the alerts: finished pictures that are there, one for each of these Fonsos.
    pub faces: Vec<(FonsoId, String)>,
    /// The same: files that go.
    pub gone: Vec<String>,
}

impl ToDo {
    pub fn add(&mut self, more: Self) {
        self.reads.extend(more.reads);
        self.writes.extend(more.writes);
        self.drawing.extend(more.drawing);
        self.faces.extend(more.faces);
        self.gone.extend(more.gone);
    }
}

/// How often the pages had changed, the Fonso of the open question or approval, what the pages of the features show, and
/// the large picture wanted on the open page of a call.
type WantedFor = (u64, Option<Portrayed>, Vec<Want>, Option<Want>);

/// What a creature is called here that no computer knows. The sign in front stands in no id of a Fonso.
const NEW: &str = "\u{1}new ";

fn name_of(creature: &Creature) -> FonsoId {
    format!("{NEW}{}", creature.fingerprint()).as_str().into()
}

fn place_of(size: PortraitSize) -> (Use, FaceIn) {
    match size {
        PortraitSize::Row => (Use::List, FaceIn::Bell),
        PortraitSize::Head => (Use::Sheet, FaceIn::Sheet),
        // No row of a Fonso is that large, so one shows its picture from the head of a sheet.
        PortraitSize::Large => (Use::Look, FaceIn::Sheet),
    }
}

/// What is remembered here between two turns.
pub(super) struct Faces {
    pictures: Pictures,
    lasting_offset: Millis,
    /// What was found at the start and has to go.
    left_over: Vec<Action>,
    /// What the last list of wants was made for: how often the pages had changed, the Fonso of the open question or approval, what
    /// the pages of the features show, and the call page's large want. `None` when it has to be made anew.
    wanted_for: Option<WantedFor>,
    /// The creatures that no computer knows, as they look now, by the name that they have here and the place.
    creatures: HashMap<(FonsoId, Use), Face>,
    /// What has happened in this turn.
    events: Vec<Event>,
    /// Files that aren't there any more, and of which the app can't hear yet. See [`Meeting::is_gone`].
    gone: Vec<FileName>,
    looks: HashMap<LookNumber, (LookId, ComputerKey)>,
    /// The file that the dock shows for each Fonso.
    docked: HashMap<FonsoId, Arc<str>>,
    /// What the page of a call shows of its Fonso: the large picture in this size, or a smaller one until it is drawn. Only
    /// a call's Fonso has an entry here, and only while that page is open.
    call: HashMap<FonsoId, Face>,
    /// The one that the alerts know. An alert has no time to draw a picture.
    noted: HashMap<FonsoId, Arc<str>>,
    /// The number of the last look. They count down from the highest one. The other half of the loop counts up from 1, so
    /// the two never meet.
    last_look: u64,
}

impl Faces {
    pub fn new(found: Found, time: crate::clock::Time) -> Self {
        let lasting_offset = time.lasting_offset();
        let (pictures, left_over) = Pictures::start(
            found,
            Now {
                steady: time.steady,
                real: time.lasting,
            },
        );
        Self {
            pictures,
            lasting_offset,
            left_over,
            wanted_for: None,
            creatures: HashMap::new(),
            events: Vec::new(),
            gone: Vec::new(),
            looks: HashMap::new(),
            docked: HashMap::new(),
            call: HashMap::new(),
            noted: HashMap::new(),
            last_look: u64::MAX,
        }
    }

    pub fn hears(&mut self, event: Event) {
        self.events.push(event);
    }

    /// A new number for a look of this half of the loop.
    pub fn next_look(&mut self) -> LookNumber {
        let number = LookNumber(self.last_look);
        self.last_look -= 1;
        number
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.pictures.wake_at()
    }

    /// Says which pictures an alert can use from now on. What the dock shows is there as a file, and every Fonso has a place in the dock.
    ///
    /// A Fonso changes its mood many times in an hour, and that isn't worth a write: the first picture of a creature stays the one for
    /// the alerts for as long as its file is there.
    fn note_for_alerts(&mut self, to_do: &mut ToDo) {
        for (fonso, file) in &self.docked {
            let noted = self.noted.get(fonso);
            if !noted.is_some_and(|noted| are_of_the_same_creature(noted, file)) {
                self.noted.insert(fonso.clone(), file.clone());
                to_do.faces.push((fonso.clone(), file.to_string()));
            }
        }
    }

    /// The person looks at another page, so the order of the wants is another one.
    pub fn look_elsewhere(&mut self) {
        self.wanted_for = None;
    }
}

impl Meeting {
    // What has happened

    /// Something that was given to one of the threads has ended.
    pub fn picture_event(&mut self, event: Event) {
        match event {
            Event::FileGone(file) => self.faces.gone.push(file),
            event => {
                if let Event::Drawn(file, Drawn::Written { .. }) = &event {
                    // The file is there again. A view that couldn't read it tried before this moment, so the rows needn't
                    // hear of that loss any more.
                    self.faces.gone.retain(|gone| gone != file);
                }
                self.faces.hears(event);
            }
        }
    }

    /// The pictures have other sizes from now on.
    pub fn sizes(&mut self, sizes: Sizes) {
        self.faces.hears(Event::Sizes(sizes));
    }

    /// The app couldn't read this file. The drawing thread has to look first, because the app can say it twice: by the
    /// second time the picture may be drawn again, and it would be drawn for nothing once more.
    ///
    /// `None` for a name that isn't one of a picture here, so that nothing from outside becomes a path.
    pub fn cant_be_read(&self, file: FileName) -> Option<easel::Job> {
        (self.faces.pictures.has(&file)).then_some(easel::Job::Check(file))
    }

    /// Whether a file has turned out to be gone, and the rows that name it have to change.
    ///
    /// That can happen only when each page has room for a batch. The same file will be there again a moment later, under
    /// the same name. If the app got both changes in one batch, its row would be as before, and nothing would tell the app
    /// to read the file again.
    pub fn is_gone(&self) -> bool {
        !self.faces.gone.is_empty()
    }

    /// The computer offers other operations than before. For the pictures that's as good as a new session: a service that
    /// was away for an update doesn't end the session, and after three failures it would be asked only in the next one.
    pub(super) fn offers_others(&mut self, link: LinkId) {
        let computer = self.computers.iter().find(|its| its.link == Some(link));
        let Some(computer) = computer.filter(|its| its.session.is_some()) else {
            return;
        };
        // A new session would end the call that is under way, and here it goes on.
        let mut looks = self.faces.looks.values();
        if looks.all(|(_, asked)| *asked != computer.key) {
            self.faces.hears(Event::Answers(computer.key.clone()));
        }
    }

    /// Whether this look was for a picture.
    pub(super) fn looks_for_a_picture(&self, number: LookNumber) -> bool {
        self.faces.looks.contains_key(&number)
    }

    pub(super) fn picture_looked(&mut self, number: LookNumber, answer: Option<Answer>) {
        let Some((look, _)) = self.faces.looks.remove(&number) else {
            return;
        };
        let body = match answer {
            Some(Answer::Body(body)) => Some(Body(body)),
            Some(Answer::Refused { .. }) | None => None,
        };
        self.faces.hears(Event::Looked(look, body));
    }

    // What follows from it

    /// What the wants are made for.
    fn wanted_for(
        &self,
        asker: Option<&FonsoId>,
        portraits: &[Portrait],
        call: Option<&Want>,
    ) -> WantedFor {
        let asker = asker.and_then(|asker| self.views.portrayed(asker, self.ran.real));
        let portraits = portraits.iter().filter_map(|its| self.wants_portrait(its));
        (
            self.views.portraits_revision(),
            asker,
            portraits.collect(),
            call.cloned(),
        )
    }

    fn wants_portrait(&self, portrait: &Portrait) -> Option<Want> {
        let (place, _) = place_of(portrait.size);
        let effort = Effort::Make;
        Some(match &portrait.of {
            Whose::Fonso(fonso) => {
                let its = self.views.portrayed(fonso, self.ran.real)?;
                Want {
                    fonso: its.fonso,
                    place,
                    picture: its.picture?,
                    mood: its.mood,
                    effort,
                }
            }
            Whose::Creature(creature) => Want {
                fonso: name_of(creature),
                place,
                picture: Arc::new(Picture {
                    kind: creature.kind.clone(),
                    version: Some(creature.version.into()),
                    fingerprint: creature.fingerprint(),
                    computers: [].into(),
                }),
                mood: Mood::Neutral,
                effort,
            },
        })
    }

    /// How the pictures look now that the pages of the features show.
    pub fn portraits(&self, portraits: &[Portrait]) -> Vec<(Portrait, Face)> {
        let face = |its: &Portrait| match &its.of {
            Whose::Fonso(fonso) => self.views.face(fonso, place_of(its.size).1),
            Whose::Creature(creature) => {
                let its = (name_of(creature), place_of(its.size).0);
                self.faces.creatures.get(&its).cloned().unwrap_or_default()
            }
        };
        portraits
            .iter()
            .map(|its| (its.clone(), face(its)))
            .collect()
    }

    /// How a Fonso looks in the row of a list.
    pub fn face_in_a_row(&self, fonso: &FonsoId) -> Face {
        self.views.face(fonso, place_of(PortraitSize::Row).1)
    }

    /// The want for the large picture on the open page of a call. Its mood is the one every page gives the Fonso now, so a
    /// change of mood here asks for that mood in this size too.
    pub fn call_want(&self, fonso: &FonsoId) -> Option<Want> {
        let its = self.views.portrayed(fonso, self.ran.real)?;
        Some(Want {
            fonso: its.fonso,
            place: Use::Call,
            picture: its.picture?,
            mood: its.mood,
            effort: Effort::Make,
        })
    }

    /// What the page of a call shows of this Fonso. It's empty until the pictures have worked out what file is there.
    pub fn face_for_call(&self, fonso: &FonsoId) -> Face {
        self.faces.call.get(fonso).cloned().unwrap_or_default()
    }

    /// Whether nothing has happened since the last [`follow_the_faces`](Self::follow_the_faces) that the pictures have to
    /// hear.
    pub fn faces_are_right(
        &self,
        asker: Option<&FonsoId>,
        portraits: &[Portrait],
        call: Option<&Want>,
    ) -> bool {
        self.faces.events.is_empty()
            && self.faces.left_over.is_empty()
            && self.faces.wanted_for == Some(self.wanted_for(asker, portraits, call))
    }

    /// To be called at the end of each turn, before the pages give their batches. `hears_of_losses` says that each page has
    /// room for a batch, see [`is_gone`](Self::is_gone). `asker` is the Fonso of the question or approval that is open, `portraits`
    /// what the pages of the features show, and `call` the large picture of the open call page, if one is open.
    pub fn follow_the_faces(
        &mut self,
        asker: Option<&FonsoId>,
        portraits: &[Portrait],
        call: Option<&Want>,
        hears_of_losses: bool,
    ) -> ToDo {
        let now = self.ran;
        let age = Now {
            steady: now.steady,
            real: now.steady.saturating_add(self.faces.lasting_offset),
        };
        let mut actions = std::mem::take(&mut self.faces.left_over);
        let wanted_for = self.wanted_for(asker, portraits, call);
        if self.faces.wanted_for.as_ref() != Some(&wanted_for) {
            let (_, asker, of_features, call) = &wanted_for;
            let wants = wants(
                self.views.portraits(),
                asker.as_ref(),
                call.clone(),
                of_features,
                &self.view,
                self.is_desk,
                self.board_beside_chat().is_some(),
            );
            self.faces.wanted_for = Some(wanted_for);
            actions.extend(self.faces.pictures.handle(Event::Wants(wants), age));
            actions.extend(self.makes_the_new_ones(portraits, age));
        }
        if hears_of_losses {
            for file in std::mem::take(&mut self.faces.gone) {
                actions.extend(self.faces.pictures.handle(Event::FileGone(file), age));
            }
        }
        for event in std::mem::take(&mut self.faces.events) {
            actions.extend(self.faces.pictures.handle(event, age));
        }

        let mut to_do = ToDo::default();
        let mut shown = Vec::new();
        let is_news = !actions.is_empty();
        for action in actions {
            self.does(action, &mut to_do, &mut shown);
        }
        if is_news {
            self.faces.note_for_alerts(&mut to_do);
        }
        if !shown.is_empty() {
            self.show(Input::Faces(shown), now);
        }
        to_do
    }

    /// Nobody else has what a new creature is drawn from. It's said once, as long as somebody shows it.
    fn makes_the_new_ones(&mut self, portraits: &[Portrait], now: Now) -> Vec<Action> {
        let mut actions = Vec::new();
        let mut before = std::mem::take(&mut self.faces.creatures);
        for portrait in portraits {
            let Whose::Creature(creature) = &portrait.of else {
                continue;
            };
            let its = (name_of(creature), place_of(portrait.size).0);
            let known = before.remove(&its);
            let is_new = known.is_none();
            self.faces.creatures.insert(its, known.unwrap_or_default());
            if is_new {
                let made = Event::Made(creature.fingerprint(), creature.genome());
                actions.extend(self.faces.pictures.handle(made, now));
            }
        }
        actions
    }

    fn does(&mut self, action: Action, to_do: &mut ToDo, shown: &mut Vec<NewFace>) {
        match action {
            Action::Show { fonso, place, face } if fonso.as_str().starts_with(NEW) => {
                // Once no page shows this creature, it has no entry here, and nothing has to change.
                if let Some(its) = self.faces.creatures.get_mut(&(fonso, place)) {
                    *its = face;
                }
            }
            Action::Show { fonso, place, face } => {
                if let Use::Dock = place {
                    match &face.file {
                        Some(file) => self.faces.docked.insert(fonso.clone(), file.clone()),
                        None => self.faces.docked.remove(&fonso),
                    };
                }
                let rows = match place {
                    Use::Dock => FaceIn::Home,
                    Use::List => FaceIn::Bell,
                    Use::Sheet => FaceIn::Sheet,
                    Use::Call => {
                        // The call's page reads it from here, not from a row of `Views`.
                        if face == Face::default() {
                            self.faces.call.remove(&fonso);
                        } else {
                            self.faces.call.insert(fonso, face);
                        }
                        return;
                    }
                    // Only a creature that no computer knows is shown there, and that was told above.
                    Use::Look => return,
                };
                shown.push(NewFace { fonso, rows, face });
            }
            Action::Look {
                look,
                computer,
                call,
                time,
            } => {
                let number = self.faces.next_look();
                self.faces.looks.insert(number, (look, computer.clone()));
                let call = Call {
                    service: call.service,
                    operation: call.operation,
                    params: call.params,
                };
                self.order(Order::Look {
                    look: number,
                    computer,
                    call,
                    time,
                });
            }
            Action::ReadGenome(fingerprint) => {
                to_do.reads.push(GenomeJob::Read(fingerprint.clone()));
                to_do.writes.push(GenomeJob::WasUsed(fingerprint));
            }
            Action::KeepGenome(fingerprint, genome) => {
                to_do.writes.push(GenomeJob::Keep(fingerprint, genome));
            }
            Action::KeepColor(fingerprint, color) => {
                to_do.writes.push(GenomeJob::Color(fingerprint, color));
            }
            Action::DeleteGenome(fingerprint) => {
                to_do.writes.push(GenomeJob::Delete(fingerprint));
            }
            Action::Draw(drawing) => to_do.drawing.push(easel::Job::Draw(drawing)),
            Action::FindColor {
                fingerprint,
                genome,
                kind,
                version,
            } => to_do.drawing.push(easel::Job::FindColor {
                fingerprint,
                genome,
                kind,
                version,
            }),
            Action::DeleteFiles(files) => {
                self.faces.noted.retain(|_, noted| !files.contains(noted));
                (to_do.gone).extend(files.iter().map(|file| file.to_string()));
                to_do.drawing.push(easel::Job::Delete(files));
            }
        }
    }
}
