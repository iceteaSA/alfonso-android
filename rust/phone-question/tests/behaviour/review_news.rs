use phone_question::{Asker, Opens};
use phone_views::{ReadDocument, ReviewSeen};
use sentences::{Language, Piece, Sentence};

use crate::support::{Phone, opening};

#[path = "../fixtures/review-news/recordings.rs"]
mod recordings;

use recordings::{ANSWERED_AT, ORIGINAL, QUESTION, RECORDINGS, REVISED, recording};

fn get(reply: &serde_json::Value) -> Phone {
    let mut opening = opening(None);
    opening.question = QUESTION.into();
    opening.around.fonso = Some(Asker {
        fonso: "ada".into(),
        name: Some("Ada".into()),
        face: Default::default(),
    });
    let mut phone = Phone::opens(opening);
    phone.reads(Some(reply));
    phone
}

fn words(sentence: &Sentence) -> String {
    sentence
        .pieces
        .iter()
        .map(|piece| match piece {
            Piece::Words(words) | Piece::Name { text: words, .. } => words.as_str(),
            _ => panic!("the review line contains only words and a name"),
        })
        .collect()
}

#[test]
fn review_news_uses_get_lineage_and_never_uses_the_notice_to_infer_it() {
    let empty = ReviewSeen::default();
    for (index, recorded) in RECORDINGS.iter().enumerate() {
        let recording = recording(recorded);
        let phone = get(&recording["get"]["reply"]);
        let (page, acknowledge) =
            phone
                .question
                .page_with_review_news(Some(&empty), Language::English, None);
        assert!(
            acknowledge.is_none(),
            "opening a question doesn't show the notes on an artifact"
        );
        let file = &page.about.unwrap().attachments[0];
        if index < 6 {
            assert!(page.review_news.is_none());
        }
        match index {
            0 | 1 => assert!(file.review_news.is_none()),
            2 | 3 => {
                let news = file.review_news.as_ref().unwrap();
                assert_eq!(news.opens, ORIGINAL);
                assert_eq!(words(&news.sentence), "Ada answered your notes");
            }
            4 | 5 => {
                let news = file.review_news.as_ref().unwrap();
                assert_eq!(file.opens, Some(Opens::Artifact(REVISED.into())));
                assert_eq!(news.opens, ORIGINAL);
                assert_eq!(
                    words(&news.sentence),
                    "Ada answered your notes on the earlier version"
                );
            }
            _ => {
                assert!(file.review_news.is_none());
                let news = page.review_news.unwrap();
                assert_eq!(news.review.unwrap().as_str(), "<review-id>");
                assert_eq!(words(&news.sentence), "Ada answered your notes");
            }
        }
    }
}

#[test]
fn review_news_seen_answers_and_opened_versions_clear_independently() {
    let recording = recording(RECORDINGS[4]);
    let mut reply = recording["get"]["reply"].clone();
    reply["thread"] =
        serde_json::json!([{"who": "agent", "text": "Here", "attachments": reply["attachments"]}]);
    let mut seen = ReviewSeen {
        answers: vec![("ada".into(), "<review-id>".into(), ANSWERED_AT)],
        ..ReviewSeen::default()
    };
    let mut phone = get(&reply);
    let project = |phone: &Phone, seen: &ReviewSeen| {
        phone
            .question
            .page_with_review_news(Some(seen), Language::English, None)
            .0
    };
    let opens = |artifact: &str| ReadDocument {
        fonso: "ada".into(),
        question: QUESTION.into(),
        artifact: artifact.into(),
    };
    for artifact in [None, Some(ORIGINAL)] {
        seen.documents.extend(artifact.map(opens));
        let page = project(&phone, &seen);
        let news = page.about.as_ref().unwrap().attachments[0]
            .review_news
            .as_ref()
            .unwrap();
        assert_eq!(news.opens, REVISED);
        assert_eq!(words(&news.sentence), "Ada changed the document");
        assert!(page.thread[0].attachments[0].review_news.is_none());
    }
    seen.documents.extend([opens(REVISED), opens(ORIGINAL)]);
    assert!(
        project(&phone, &seen).about.unwrap().attachments[0]
            .review_news
            .is_none()
    );
    let version = phone.page().number;
    reply["reviews"][0]["lastAgentReplyAtMs"] = (ANSWERED_AT + 1).into();
    phone.is_listed(&reply);
    assert!(
        phone.has_changed,
        "the same revision with a new response must redraw"
    );
    assert_eq!(
        phone.page().number,
        version,
        "review news does not alter the tap guard"
    );
    let page = project(&phone, &seen);
    let news = page.about.as_ref().unwrap().attachments[0]
        .review_news
        .as_ref()
        .unwrap();
    assert_eq!(news.opens, ORIGINAL);
}

#[test]
fn review_news_without_a_document_stays_visible_on_the_page_that_showed_it() {
    let mut reply = recording(RECORDINGS[2])["get"]["reply"].clone();
    reply["reviews"][0]
        .as_object_mut()
        .unwrap()
        .remove("artifact");
    let phone = get(&reply);
    let mut seen = ReviewSeen::default();
    let (page, shown) = phone
        .question
        .page_with_review_news(Some(&seen), Language::English, None);
    let shown = shown.expect("a foreground hand-out can record this exact answer");
    assert_eq!(shown.answered_at, ANSWERED_AT);
    assert!(page.review_news.unwrap().review.is_none());
    seen.answers
        .push((shown.fonso.clone(), shown.review.clone(), shown.answered_at));
    for marker in [Some(&shown), None] {
        let (page, _) =
            phone
                .question
                .page_with_review_news(Some(&seen), Language::English, marker);
        assert_eq!(page.review_news.is_some(), marker.is_some());
    }
}

#[test]
fn review_news_ignores_malformed_optional_members_without_losing_the_question() {
    let mut reply = recording(RECORDINGS[4])["get"]["reply"].clone();
    reply["attachments"][0]["earlier"] = serde_json::json!([false, {}, {"artifactId": 42}]);
    reply["reviews"] = serde_json::json!([
        false, {"id": 71, "lastAgentReplyAtMs": 99},
        {"id": "bad-file", "artifact": {}, "lastAgentReplyAtMs": 100},
        {"id": "bad-time", "lastAgentReplyAtMs": "invalid", "agentReplies": 5},
    ]);
    let phone = get(&reply);
    let (page, shown) =
        phone
            .question
            .page_with_review_news(Some(&ReviewSeen::default()), Language::English, None);
    let about = page.about.unwrap();
    assert!(about.question.is_some());
    assert_eq!(
        about.attachments[0].opens,
        Some(Opens::Artifact(REVISED.into()))
    );
    assert!(
        page.review_news.is_none() && about.attachments[0].review_news.is_none() && shown.is_none()
    );
}
