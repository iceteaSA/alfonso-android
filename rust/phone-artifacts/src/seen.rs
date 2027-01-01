//! Up to which answer of a Fonso the person has seen each review on this phone.
//!
//! What is kept is the moment of the newest answer that stood on the page, in the time of the computer that has given it. So nobody
//! compares the clock of the phone with that of a computer, and an answer that hasn't reached the page yet, for example because there
//! was no network, stays new.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis};
use phone_notes::ReviewId;
use phone_views::{ReadDocument, ReviewSeen};

use crate::limits::{ROOM, SEEN};

/// The reviews that were open, the one that was opened last at the end.
///
/// A review belongs to its Fonso and goes along when that moves, so it's kept by the two of them and not by the computer. The same id at
/// another Fonso is another review.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    snapshot: Arc<ReviewSeen>,
    /// What was kept is known. Before that, nothing may be written over it.
    is_known: bool,
    documents_known: bool,
}

impl Seen {
    pub fn is_known(&self) -> bool {
        self.is_known
    }

    pub fn snapshot(&self) -> Option<&Arc<ReviewSeen>> {
        (self.is_known && self.documents_known).then_some(&self.snapshot)
    }

    /// Takes over what was kept. Something that can't be read counts as nothing. What was seen in the meantime comes on top. `true` if
    /// that has to be kept.
    pub fn is_kept(&mut self, kept: Option<&[u8]>) -> bool {
        self.is_known = true;
        let kept: Vec<(String, String, Millis)> =
            (kept.and_then(|kept| serde_json::from_slice(kept).ok())).unwrap_or_default();
        let kept = kept
            .into_iter()
            .map(|(fonso, review, at)| (fonso.into(), review, at));
        let answers = &mut Arc::make_mut(&mut self.snapshot).answers;
        let since = std::mem::replace(answers, kept.collect());
        bound(answers);
        let mut has_more = false;
        for (fonso, review, at) in since {
            has_more |= self.sees(&fonso, &review, at);
        }
        has_more
    }

    /// The review lies on the screen with everything up to this moment. `true` if that has to be kept.
    pub fn sees(&mut self, fonso: &FonsoId, review: &str, at: Millis) -> bool {
        let answers = &self.snapshot.answers;
        let place = answers
            .iter()
            .position(|(who, id, _)| who == fonso && id == review);
        if place == answers.len().checked_sub(1) && place.is_some_and(|i| answers[i].2 >= at) {
            return false;
        }
        let answers = &mut Arc::make_mut(&mut self.snapshot).answers;
        let before = place.map(|place| answers.remove(place).2);
        // The page can have been opened with older notes than the last time.
        let at = before.map_or(at, |before| before.max(at));
        answers.push((fonso.clone(), review.to_owned(), at));
        bound(answers);
        true
    }

    /// `None` if the review was never open.
    pub fn until(&self, fonso: &FonsoId, review: &ReviewId) -> Option<Millis> {
        self.snapshot.until(fonso, review.as_str())
    }

    /// What has to be kept: those that were opened last, as many as there is room for.
    pub fn written(&mut self) -> Vec<u8> {
        write(&mut Arc::make_mut(&mut self.snapshot).answers, |answers| {
            let rows: Vec<_> = answers
                .iter()
                .map(|(fonso, review, at)| (fonso.as_str(), review, at))
                .collect();
            serde_json::to_vec(&rows).unwrap_or_default()
        })
    }

    pub fn documents_kept(&mut self, kept: Option<&[u8]>) -> bool {
        self.documents_known = true;
        let kept: Vec<(String, String, String)> = kept
            .and_then(|kept| serde_json::from_slice(kept).ok())
            .unwrap_or_default();
        let kept = kept
            .into_iter()
            .map(|(fonso, question, artifact)| ReadDocument {
                fonso: fonso.into(),
                question: question.into(),
                artifact,
            });
        let documents = &mut Arc::make_mut(&mut self.snapshot).documents;
        let since = std::mem::replace(documents, kept.collect());
        bound(documents);
        let mut has_more = false;
        for document in since {
            has_more |= self.opens(document);
        }
        has_more
    }

    pub fn opens(&mut self, document: ReadDocument) -> bool {
        let documents = &self.snapshot.documents;
        if documents.last() == Some(&document) {
            return false;
        }
        let documents = &mut Arc::make_mut(&mut self.snapshot).documents;
        if let Some(place) = documents.iter().position(|its| its == &document) {
            documents.remove(place);
        }
        documents.push(document);
        bound(documents);
        self.documents_known
    }

    pub fn documents_written(&mut self) -> Vec<u8> {
        write(
            &mut Arc::make_mut(&mut self.snapshot).documents,
            |documents| {
                let rows: Vec<_> = documents
                    .iter()
                    .map(|doc| (doc.fonso.as_str(), doc.question.as_str(), &doc.artifact))
                    .collect();
                serde_json::to_vec(&rows).unwrap_or_default()
            },
        )
    }
}

fn bound<T>(items: &mut Vec<T>) {
    items.drain(..items.len().saturating_sub(SEEN));
}

fn write<T>(items: &mut Vec<T>, encode: impl Fn(&[T]) -> Vec<u8>) -> Vec<u8> {
    bound(items);
    loop {
        let bytes = encode(items);
        if bytes.len() <= ROOM || items.is_empty() {
            return bytes;
        }
        items.drain(..items.len().div_ceil(8));
    }
}
