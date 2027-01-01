//! Connects the shared review-news reader to one question's facts and the phone's read history.

use phone_merge::{FonsoId, Millis, QuestionId};
use phone_wire::AskReviewFacts;
use review_news::{File, Review};

/// A version of a question attachment that the phone has shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadDocument {
    /// Whose question it is, independently of where the Fonso runs now.
    pub fonso: FonsoId,
    /// The question it hangs on.
    pub question: QuestionId,
    /// The exact version shown.
    pub artifact: String,
}

/// A review reply that the phone has shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadReview {
    /// Whose reply it is, independently of where the Fonso runs now.
    pub fonso: FonsoId,
    /// The review with the reply.
    pub review: String,
    /// The computer's timestamp of that reply.
    pub answered_at: Millis,
}

/// The immutable read history shared by the artifacts feature and the question pages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewSeen {
    /// Answer timestamps keyed by Fonso and review, least recently opened first.
    pub answers: Vec<(FonsoId, String, Millis)>,
    /// Opened document identities, least recently opened first.
    pub documents: Vec<ReadDocument>,
}

impl ReviewSeen {
    /// The highest timestamp actually shown for this Fonso's review.
    pub fn until(&self, fonso: &FonsoId, review: &str) -> Option<Millis> {
        self.answers
            .iter()
            .rev()
            .find_map(|(who, id, at)| (who == fonso && id == review).then_some(*at))
    }

    /// Supplies the shared reader with borrowed review and version identities for a question.
    pub fn with_question<T>(
        &self,
        fonso: Option<&FonsoId>,
        question: &QuestionId,
        facts: &AskReviewFacts,
        read: impl FnOnce(&[File<'_>], &[Review<'_>], &dyn Fn(&str) -> Option<Millis>) -> T,
    ) -> T {
        let earlier: Vec<Vec<_>> = facts
            .files
            .iter()
            .map(|file| file.earlier.iter().map(String::as_str).collect())
            .collect();
        let reviews: Vec<_> = facts
            .reviews
            .iter()
            .map(|review| Review {
                id: &review.id,
                file: review.artifact.as_deref(),
                answered_at: review.answered_at,
            })
            .collect();
        let files: Vec<_> = facts
            .files
            .iter()
            .zip(&earlier)
            .map(|(file, earlier)| {
                let opened = |artifact: &str| {
                    fonso.is_some_and(|fonso| {
                        self.documents.iter().rev().any(|opened| {
                            opened.fonso == *fonso
                                && opened.question == *question
                                && opened.artifact == artifact
                        })
                    })
                };
                // Going back to read old notes must not make a version already seen look new again.
                let last_opened = if opened(&file.artifact) {
                    Some(file.artifact.as_str())
                } else {
                    earlier
                        .iter()
                        .rev()
                        .copied()
                        .find(|artifact| opened(artifact))
                };
                File {
                    artifact: &file.artifact,
                    earlier,
                    last_opened,
                }
            })
            .collect();
        read(&files, &reviews, &|id| self.until(fonso?, id))
    }
}
