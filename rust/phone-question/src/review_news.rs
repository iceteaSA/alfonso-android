//! Presentation of review news, separate from the page state that guards taps and answers.

use std::sync::Arc;

use phone_views::{ReadReview, ReviewSeen};
use review_news::{News, Review, on_none};
use sentences::Language;

use crate::{AttachmentNews, FonsoId, Opens, Page, Question, QuestionReviewNews, ReviewId};

impl Question {
    /// The asking Fonso as resolved for this question, including a worker's head.
    pub fn asking_fonso(&self) -> Option<&FonsoId> {
        self.around
            .fonso
            .as_ref()
            .map(|asker| &asker.fonso)
            .or_else(|| self.record.as_ref()?.asked_by.fonso.as_ref())
    }

    /// Adds the presentation-only lines to the page. A reply with no document can be marked read when this page goes out.
    /// Keep that same reply visible on this page even after the history has caught up with it.
    pub fn page_with_review_news(
        &self,
        seen: Option<&ReviewSeen>,
        language: Language,
        displayed: Option<&ReadReview>,
    ) -> (Page, Option<ReadReview>) {
        let mut page = self.page().clone();
        let (Some(seen), Some(record)) = (seen, self.record.as_ref()) else {
            return (page, None);
        };
        let Some(facts) = &record.review_facts else {
            return (page, None);
        };
        let fonso = self.asking_fonso();
        let name = self
            .around
            .fonso
            .as_ref()
            .and_then(|asker| asker.name.as_deref())
            .unwrap_or_default();
        let shown = seen.with_question(fonso, &self.id, facts, |files, reviews, until| {
            if let Some(about) = page.about.as_mut() {
                for (index, attachment) in record.about.attachments.iter().enumerate() {
                    let Some(Opens::Artifact(id)) = attachment.opens.as_ref() else {
                        continue;
                    };
                    let Some(file) = files.iter().find(|file| file.artifact == id) else {
                        continue;
                    };
                    let news = News::of_file(file, reviews, until);
                    if let Some(sentence) = news.on_file(id, name, language) {
                        let news = AttachmentNews {
                            sentence,
                            opens: news.on.unwrap_or(id).to_owned(),
                        };
                        // The source attachments stay shared on the machine, including the ones without news.
                        Arc::make_mut(about).attachments[index].review_news = Some(news);
                    }
                }
            }
            let shown = |review: &Review<'_>| {
                Some(ReadReview {
                    fonso: fonso?.clone(),
                    review: review.id.to_owned(),
                    answered_at: review.answered_at?,
                })
            };
            let review = on_none(files, reviews, until).or_else(|| {
                let displayed = displayed?;
                reviews.iter().find(|review| {
                    review.file.is_none() && shown(review).as_ref() == Some(displayed)
                })
            })?;
            let sentence = News {
                answered: true,
                ..News::default()
            }
            .on_card(name, language)?;
            let openable = review.file.is_some()
                || record
                    .review
                    .as_ref()
                    .is_some_and(|id| id.as_str() == review.id);
            page.review_news = Some(QuestionReviewNews {
                sentence,
                review: openable.then(|| ReviewId::from(review.id)),
            });
            review.file.is_none().then(|| shown(review)).flatten()
        });
        (page, shown)
    }
}
