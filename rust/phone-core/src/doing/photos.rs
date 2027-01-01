//! The photos of answers and of questions back: from the page of the question to the storage, and from there to the computer.
//!
//! | From | To | Rule |
//! |---|---|---|
//! | "Add photos", "take it out" | the page of the question | the page says whether it may be. While its page is still being opened, the command waits. The reply comes when the storage has it |
//! | the page's `Keep` | the storage | the words and the lines of the photos in one transaction, so no photo is ever without its answer |
//! | `phone_changes`' `Bring` | `chat_files` | with exactly the photos of the tap, in their order |
//! | `chat_files`: what has become of them | `phone_changes` | the ids, or that they can't be brought. Then nothing goes |
//! | the same, about one photo | the page | which one it was, and why |
//! | how far they are | the page | twice a second at most |
//! | the end of a tap | `chat_files` | nobody waits for its photos any more. What is there of them stays good for the next tap |
//! | an answer without photos on the storage | `chat_files` | it forgets what it knows of their uploads |

use std::collections::{BTreeMap, BTreeSet};

use chat_files::{Event as Files, File, OwnerId, PhotosSay};
use chat_outbox::{FileId, FileTrouble, Outcome};
use phone_changes::{CommandId as TapNumber, Event as Changes, NotBrought};
use phone_question::{Event, HowFar, KeptPhotos, Photo, PhotoProblem, PhotosOf};
use phone_store::{Error, QuestionField, SentFile};
use phone_views::{Millis, Now, QuestionId};

use super::taps::Owner;
use super::{Do, Doing, Number};
use crate::kotlin::{CommandId, End, Refused};

/// The page hears no sooner than this again how far they are.
const BETWEEN_NEWS: Millis = 500;

/// What `Doing` knows of the photos that have to come to a computer just now.
#[derive(Default)]
pub(super) struct Photos {
    /// The taps that wait for them.
    waits: BTreeMap<OwnerId, CommandId>,
    /// Those that have got further since their page has heard of it.
    further: BTreeSet<OwnerId>,
    told_at: Option<Millis>,
    /// What the person has done on a page that is still being opened.
    early: Vec<OnPhoto>,
}

/// The person has added a photo or taken one out.
pub(crate) struct OnPhoto {
    pub id: CommandId,
    pub question: QuestionId,
    pub of: PhotosOf,
    pub what: PhotoIs,
}

pub(crate) enum PhotoIs {
    /// It lies whole in the app's folder.
    Added(Photo),
    TakenOut(FileId),
}

/// A command about a photo that waits for the storage.
pub(super) struct WaitingPhoto {
    id: CommandId,
    of: PhotosOf,
    /// The photo, if it was added. When the storage can't take it, it goes from the page again.
    added: Option<String>,
}

impl Photos {
    pub fn wake_at(&self) -> Option<Millis> {
        let told_at = self.told_at.filter(|_| !self.further.is_empty());
        told_at.map(|at| at.saturating_add(BETWEEN_NEWS))
    }
}

/// The owner of the photos beside this field, for `chat_files`. No message has such an id.
fn owner_of(question: &QuestionId, of: PhotosOf) -> OwnerId {
    OwnerId::new(match of {
        PhotosOf::Answer => format!("answer to {question}"),
        PhotosOf::Back => format!("question back about {question}"),
    })
}

/// The same for what the storage has found.
pub(super) fn owner_of_kept(question: &QuestionId, field: QuestionField) -> OwnerId {
    owner_of(
        question,
        match field {
            QuestionField::Answer => PhotosOf::Answer,
            QuestionField::Back => PhotosOf::Back,
        },
    )
}

/// A photo as the page has it.
pub(crate) fn photo_of(file: File) -> Photo {
    Photo {
        id: file.id.as_str().to_owned(),
        stored_as: file.stored_as,
        name: file.name,
        mime: file.mime,
        size: file.size,
        sha256: file.sha256,
        long_side: file.long_side,
    }
}

/// The same in the words of the storage.
fn line_of(photo: &Photo) -> SentFile {
    SentFile {
        id: photo.id.clone(),
        stored_as: photo.stored_as.clone(),
        name: photo.name.clone(),
        mime: photo.mime.clone(),
        size: photo.size,
        sha256: photo.sha256.clone(),
        long_side: photo.long_side,
    }
}

/// All lines beside the answer, and all beside the question back.
pub(super) fn lines_of(photos: &KeptPhotos) -> (Vec<SentFile>, Vec<SentFile>) {
    let lines = |photos: &[Photo]| photos.iter().map(line_of).collect();
    (lines(&photos.answer), lines(&photos.back))
}

fn problem_of(why: &FileTrouble, code: Option<&str>) -> PhotoProblem {
    match why {
        FileTrouble::NotOnThisDevice => PhotoProblem::NotOnThePhone,
        FileTrouble::Damaged | FileTrouble::Lost => PhotoProblem::Damaged,
        FileTrouble::TooLarge { .. } => PhotoProblem::TooLarge,
        FileTrouble::NotTaken => PhotoProblem::NotTaken,
        // The others are about a chat and its project.
        _ => PhotoProblem::Refused(code.unwrap_or_default().to_owned()),
    }
}

impl Doing {
    // What the person does with them

    /// The person has added a photo beside an answer or a question back, or has taken one out.
    pub fn on_photo(&mut self, does: OnPhoto, now: Now) {
        let Some(question) = self.questions.machine_of(&does.question) else {
            if self.questions.is_opening(&does.question) {
                return self.photos.early.push(does);
            }
            // The page was closed meanwhile. A photo that nobody was told of is deleted an hour later.
            return self.act(Do::Reply(does.id, End::Refused(Refused::NotNow)));
        };
        let may = match &does.what {
            PhotoIs::Added(photo) => question.may_add(does.of, photo).map_err(Refused::Photo),
            PhotoIs::TakenOut(_) => match question.may_remove(does.of) {
                true => Ok(()),
                false => Err(Refused::NotNow),
            },
        };
        if let Err(why) = may {
            return self.act(Do::Reply(does.id, End::Refused(why)));
        }
        let (id, of) = (does.id, does.of);
        let (event, added) = match does.what {
            PhotoIs::Added(photo) => {
                self.files.know(File {
                    id: FileId::new(photo.id.as_str()),
                    stored_as: photo.stored_as.clone(),
                    name: photo.name.clone(),
                    mime: photo.mime.clone(),
                    size: photo.size,
                    sha256: photo.sha256.clone(),
                    long_side: photo.long_side,
                });
                let added = Some(photo.id.clone());
                (Event::AddPhoto { of, photo }, added)
            }
            PhotoIs::TakenOut(photo) => {
                let photo = photo.as_str().to_owned();
                (Event::RemovePhoto { of, photo }, None)
            }
        };
        let waiting = WaitingPhoto { id, of, added };
        self.questions.photo_waits(&does.question, waiting);
        self.tell_question(&does.question, event, now);
        self.photos_are_kept(&does.question);
    }

    /// The page of this question is open now, or it never will be.
    pub(super) fn early_photos_go_on(&mut self, now: Now) {
        for does in std::mem::take(&mut self.photos.early) {
            self.on_photo(does, now);
        }
    }

    /// Replies to the commands about photos of this question, once nothing of it waits for the storage any more.
    pub(super) fn photos_are_kept(&mut self, question: &QuestionId) {
        for waiting in self.questions.kept_photos(question) {
            self.act(Do::Reply(waiting.id, End::Done));
        }
    }

    /// The storage couldn't take what these commands wanted. A photo that was added goes from the page again, and one that was
    /// taken out stays out: the page tries to write that once more by itself.
    pub(super) fn photos_are_not_kept(&mut self, question: &QuestionId, error: &Error, now: Now) {
        for waiting in self.questions.take_waiting_photos(question) {
            if let Some(photo) = waiting.added {
                let of = waiting.of;
                self.tell_question(question, Event::RemovePhoto { of, photo }, now);
            }
            let why = match error {
                Error::Full => Refused::StorageFull,
                _ => Refused::Storage,
            };
            self.act(Do::Reply(waiting.id, End::Refused(why)));
        }
    }

    /// The storage has these photos beside a question now, and no others.
    pub(super) fn photos_are_now(&mut self, question: &QuestionId, photos: &KeptPhotos, now: Now) {
        for (of, photos) in [
            (PhotosOf::Answer, &photos.answer),
            (PhotosOf::Back, &photos.back),
        ] {
            if photos.is_empty() {
                let free = Files::Free {
                    owner: owner_of(question, of),
                    may_be_used: true,
                };
                self.tell_files(free, now);
            }
        }
    }

    // The way to the computer

    /// This tap goes nowhere before its photos are at this computer.
    pub(super) fn brings_photos(
        &mut self,
        id: CommandId,
        computer: Number,
        photos: &[phone_changes::Photo],
        now: Now,
    ) {
        let place = self.photos_of(id).zip(self.key_of(computer));
        let Some((owner, computer)) = place else {
            let no = Err(NotBrought::NotPossible);
            return self.tell_changes(Changes::Brought(TapNumber(id), no), None, now);
        };
        let photos: Vec<FileId> = (photos.iter())
            .map(|photo| FileId::new(photo.file.as_str()))
            .collect();
        self.photos.waits.insert(owner.clone(), id);
        let has = Files::Has {
            owner: owner.clone(),
            files: self.files.named(&photos),
        };
        self.tell_files(has, now);
        let brings = Files::BringPhotos {
            owner,
            computer: chat_outbox::ComputerId::new(computer.as_str()),
            photos,
        };
        self.tell_files(brings, now);
    }

    /// Whose photos those of this tap are.
    fn photos_of(&self, id: CommandId) -> Option<OwnerId> {
        let tap = self.taps.open.get(&id)?;
        match &tap.owner {
            Owner::Question(question, _) => Some(owner_of(question, tap.photos?)),
            _ => None,
        }
    }

    /// What has become of the photos of an answer or a question back.
    pub(super) fn photos_say(&mut self, owner: &OwnerId, says: PhotosSay, now: Now) {
        self.photos.further.remove(owner);
        let Some(id) = self.photos.waits.remove(owner) else {
            return;
        };
        let brought = match says {
            PhotosSay::There(ids) => Ok(ids),
            PhotosSay::Stopped { photo, why, code } => {
                let why = problem_of(&why, code.as_deref());
                if let Some(tap) = self.taps.open.get(&id)
                    && let Owner::Question(question, tap) = tap.owner.clone()
                {
                    let photo = photo.as_str().to_owned();
                    let stopped = Event::PhotoStopped { tap, photo, why };
                    self.tell_question(&question, stopped, now);
                }
                Err(code.map_or(NotBrought::NotPossible, NotBrought::Code))
            }
            PhotosSay::Refused { outcome, .. } => Err(match outcome {
                Outcome::Refused { code, .. } => NotBrought::Code(code),
                _ => NotBrought::NotPossible,
            }),
        };
        self.tell_changes(Changes::Brought(TapNumber(id), brought), None, now);
    }

    /// This tap has its reply, so nobody waits for its photos any more.
    pub(super) fn needs_no_photos(&mut self, id: CommandId, now: Now) {
        let mut waits = self.photos.waits.iter();
        let owner = waits.find(|(_, its)| **its == id);
        if let Some(owner) = owner.map(|(owner, _)| owner.clone()) {
            self.photos.waits.remove(&owner);
            self.photos.further.remove(&owner);
            self.tell_files(Files::Rest(owner), now);
        }
    }

    /// Says whether these files are photos of a question.
    pub(super) fn photos_got_further(&mut self, owner: &OwnerId, now: Now) -> bool {
        let is_one = self.photos.waits.contains_key(owner);
        if is_one {
            self.photos.further.insert(owner.clone());
            self.tell_how_far_the_photos_are(now);
        }
        is_one
    }

    pub(super) fn tell_how_far_the_photos_are(&mut self, now: Now) {
        let next = self.photos.told_at;
        let next = next.map(|at| at.saturating_add(BETWEEN_NEWS));
        if self.photos.further.is_empty() || next.is_some_and(|at| at > now.steady) {
            return;
        }
        self.photos.told_at = Some(now.steady);
        for owner in std::mem::take(&mut self.photos.further) {
            let Some(how_far) = self.files.how_far(&owner) else {
                continue;
            };
            let id = self.photos.waits.get(&owner);
            let tap = id.and_then(|id| self.taps.open.get(id));
            let Some(Owner::Question(question, tap)) = tap.map(|tap| tap.owner.clone()) else {
                continue;
            };
            let how_far = HowFar {
                number: how_far.number,
                of: how_far.of,
                percent: how_far.percent,
            };
            self.tell_question(&question, Event::PhotosAre(tap, how_far), now);
        }
    }
}
