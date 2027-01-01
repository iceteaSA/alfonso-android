//! The person answers questions with photos and asks back with photos. **No two photos have the same bytes unless the person
//! has chosen one twice,** so what a computer has recorded can be compared with what stood on the screen at the tap.

use std::collections::{BTreeMap, BTreeSet};

use phone_core::chat_outbox::FileId;
use phone_core::phone_question::{Photos, PhotosOf};
use phone_core::{CommandId, End, FileField, Kind, Millis, OnQuestion, PageInput, View};

use crate::support::SECOND;
use crate::world::World;

/// A photo that the person has added.
struct Added {
    question: String,
    of: PhotosOf,
    with: CommandId,
}

/// A tap that sends, with the photos that stood on the screen just then.
#[derive(Debug)]
struct Tapped {
    question: String,
    is_answer: bool,
    at: Millis,
    photos: Vec<String>,
}

#[derive(Default)]
pub struct Photographer {
    added: BTreeMap<FileId, Added>,
    removed: BTreeSet<FileId>,
    /// The digest of each photo. A test build takes long to compute one.
    digests: BTreeMap<FileId, String>,
    taps: Vec<Tapped>,
    /// What has happened to photos and what the page of a question showed of them, for a test that fails.
    log: Vec<String>,
}

impl World {
    /// The photos beside this field, as they were drawn last.
    pub fn photos_on_the_page(&self, of: PhotosOf) -> Option<&Photos> {
        let page = self.question();
        match of {
            PhotosOf::Answer => page.answer_photos.as_ref(),
            PhotosOf::Back => page.back_photos.as_ref(),
        }
    }

    pub fn ids_on_the_page(&self, of: PhotosOf) -> Vec<FileId> {
        let photos = self.photos_on_the_page(of);
        let photos = photos.into_iter().flat_map(|photos| &photos.photos);
        photos.map(|photo| FileId::new(&photo.id[..])).collect()
    }

    /// The person chooses a photo of this size for the open question.
    pub fn adds_a_photo(&mut self, of: PhotosOf, size: u64) -> FileId {
        let file = self.copies(size, true);
        self.adds(of, file)
    }

    /// The person chooses a photo that they have chosen before.
    pub fn adds_the_same_photo(&mut self, of: PhotosOf, photo: &FileId) -> FileId {
        let file = self.copies_again(photo);
        self.adds(of, file)
    }

    fn adds(&mut self, of: PhotosOf, file: phone_core::chat_files::File) -> FileId {
        let id = file.id.clone();
        (self.photographer.digests).insert(id.clone(), file.sha256.clone());
        let question = self.question().question.clone();
        let field = FileField::Question(question.clone(), of);
        let with = self.command(Kind::AddFile { field, file });
        let question = question.to_string();
        self.notes_about_photos(format!("adds {id} to {question} {of:?} with {with}"));
        let added = Added { question, of, with };
        self.photographer.added.insert(id.clone(), added);
        id
    }

    pub fn takes_the_photo_out(&mut self, of: PhotosOf, file: &FileId) -> CommandId {
        let field = FileField::Question(self.question().question.clone(), of);
        self.photographer.removed.insert(file.clone());
        self.command(Kind::RemoveFile {
            field,
            file: file.clone(),
        })
    }

    /// How often a page has asked a computer for its question.
    pub fn asked_for_questions(&self) -> u32 {
        self.tally.looks.get("ask.get").copied().unwrap_or_default()
    }

    pub fn digest_of_photo(&self, photo: &FileId) -> String {
        self.photographer.digests[photo].clone()
    }

    /// The reply to the command with which this photo was added.
    pub fn end_of_photo(&self, photo: &FileId) -> Option<&End> {
        self.screens.ends.get(&self.photographer.added[photo].with)
    }

    /// Any photo that was chosen before, for whatever question.
    pub fn any_earlier_photo(&mut self) -> Option<FileId> {
        let count = self.photographer.added.len();
        if count == 0 {
            return None;
        }
        let place = self.random.below(count);
        self.photographer.added.keys().nth(place).cloned()
    }

    fn story_of(&self, question: &str) -> String {
        let lines = self.photographer.log.iter();
        let its: Vec<&str> = (lines.map(String::as_str))
            .filter(|line| line.contains(question) || line.contains("the app"))
            .collect();
        its.join("\n")
    }

    /// Keeps what a failed test needs to know.
    pub fn notes_about_photos(&mut self, what: String) {
        let line = format!("{} {what}", self.now());
        self.photographer.log.push(line);
    }

    /// Notes what the page shows of them.
    pub fn follows_the_photos(&mut self, what: &str) {
        let Some((_, page)) = &self.screens.question else {
            return;
        };
        let photos = [PhotosOf::Answer, PhotosOf::Back].map(|of| self.ids_on_the_page(of));
        let line = format!(
            "{what}: {} {:?} {:?} {photos:?}",
            page.question, page.state, page.notice
        );
        self.notes_about_photos(line);
    }

    /// What stands on the screen when the person taps something that sends.
    pub fn remembers_the_photos(&mut self, input: &OnQuestion) {
        let of = match input {
            OnQuestion::Send { .. } => PhotosOf::Answer,
            OnQuestion::AskBack { .. } => PhotosOf::Back,
            _ => return,
        };
        let Some((_, page)) = &self.screens.question else {
            return;
        };
        let question = page.question.to_string();
        let photos = self.ids_on_the_page(of);
        self.remembers_a_tap(question, of, &photos);
    }

    fn remembers_a_tap(&mut self, question: String, of: PhotosOf, photos: &[FileId]) {
        let photos = photos.iter().map(|id| self.digest_of_photo(id)).collect();
        self.photographer.taps.push(Tapped {
            question,
            is_answer: of == PhotosOf::Answer,
            at: self.real(),
            photos,
        });
    }

    /// The person taps "Ask" just when another photo has come. The tap is still about the page without it.
    pub fn asks_from_the_page_before(&mut self, size: u64) {
        let page = self.question();
        let (number, question) = (page.number, page.question.to_string());
        let seen = self.ids_on_the_page(PhotosOf::Back);
        self.adds_a_photo(PhotosOf::Back, size);
        self.settle();
        self.remembers_a_tap(question, PhotosOf::Back, &seen);
        if let Some((opened, _)) = &self.screens.question {
            let input = PageInput::Question(OnQuestion::AskBack { page: number });
            self.command(Kind::OnPage(*opened, input));
        }
    }

    /// **Each answer that is recorded has exactly the photos that the person saw when they tapped, in their order.**
    pub fn check_the_recorded_photos(&self) {
        for said in &self.truth.asked.said {
            let mut taps = self.photographer.taps.iter().rev();
            let tap = taps.find(|tap| {
                tap.question == said.question
                    && tap.is_answer == said.is_answer
                    && tap.at <= said.tapped_at
            });
            let tap = tap.unwrap_or_else(|| panic!("nobody has tapped {said:?}"));
            assert_eq!(tap.photos, said.photos, "{said:?}");
        }
    }

    /// The world is well, and nothing is on its way. Opens every question once and looks for every photo.
    pub fn check_all_photos(&mut self) {
        self.check_the_recorded_photos();
        let open: BTreeSet<String> = (self.truth.open_questions())
            .map(|(id, ..)| id.clone())
            .collect();
        let ended: BTreeSet<String> = self.truth.asked.ended.keys().cloned().collect();
        let mut shown = BTreeMap::new();
        for question in open.iter().chain(&ended) {
            self.open_question(question);
            self.run(5 * SECOND);
            for of in [PhotosOf::Answer, PhotosOf::Back] {
                let photos = self.photos_on_the_page(of);
                for photo in photos.into_iter().flat_map(|photos| &photos.photos) {
                    let place = (question.clone(), of, photo.stored_as.to_string());
                    let twice = shown.insert(FileId::new(&photo.id[..]), place);
                    assert!(twice.is_none(), "{} stands at two places", photo.id);
                }
            }
        }
        for (question, ..) in shown.values() {
            assert!(open.contains(question), "{question} has ended");
        }
        for (id, added) in &self.photographer.added {
            let mut said = self.truth.asked.said.iter();
            let digest = self.digest_of_photo(id);
            let is_recorded = said.any(|said| {
                said.question == added.question
                    && said.is_answer == (added.of == PhotosOf::Answer)
                    && said.photos.contains(&digest)
            });
            let stands = shown.get(id);
            if let Some((question, of, _)) = stands {
                assert_eq!((question, *of), (&added.question, added.of), "{id}");
            }
            let was_added = self.screens.ends.get(&added.with) == Some(&End::Done);
            let may_be_gone = is_recorded
                || self.photographer.removed.contains(id)
                || ended.contains(&added.question);
            let is_there = stands.is_some() || may_be_gone || !was_added;
            assert!(is_there, "{id} is lost\n{}", self.story_of(&added.question));
        }
        self.show(View::Home);
        self.run(5 * SECOND);
        let named: BTreeSet<String> = shown.into_values().map(|(.., name)| name).collect();
        // **The folder has exactly the files that stand beside an answer.**
        assert_eq!(self.outgoing_files(), named);
    }
}
