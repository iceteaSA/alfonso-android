//! Chats on a [`FakeComputer`]: it takes messages with files, and lists what waits or wasn't taken.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use chat_files_fakes::{ChatViews, OPERATIONS};
use serde_json::Value;

use super::computer::{Asked, FakeComputer, Offer, Reply};

/// What a computer offers that has chats. The largest piece of a file is 1 MiB.
pub const CHATS: [Offer; 8] = [
    Offer::Changes("occipital", "session.enqueue_user_message"),
    Offer::Reads("occipital", "session.details"),
    Offer::Changes("occipital", "upload.begin"),
    Offer::Takes("occipital", "upload.chunk", 1024 * 1024),
    Offer::Reads("occipital", "upload.status"),
    Offer::Changes("occipital", "upload.finish"),
    Offer::Changes("occipital", "upload.place"),
    Offer::Changes("occipital", "upload.abort"),
];

impl FakeComputer {
    /// The calls of [`CHATS`] are answered by these chats, by the rules of the real service. An address in there names this
    /// computer by its key as text. Several computers can have the same `views`, and then a chat can move between them.
    ///
    /// `breaks` says for each call whether the connection dies before the service gets it.
    pub fn has_chats(
        &self,
        views: &Arc<Mutex<ChatViews>>,
        breaks: impl FnMut(&Asked) -> bool + Send + 'static,
    ) {
        let name = self.key().to_hex();
        let breaks = Arc::new(Mutex::new(breaks));
        for operation in OPERATIONS {
            let (name, views, breaks) = (name.clone(), views.clone(), breaks.clone());
            self.answers(operation, move |asked| {
                let mut breaks = breaks.lock().unwrap_or_else(PoisonError::into_inner);
                if (*breaks)(asked) {
                    return Reply::Lost;
                }
                let body: Value = serde_json::from_slice(&asked.body).expect("it's JSON");
                let bytes = asked.bytes.as_deref().unwrap_or_default();
                let now = SystemTime::now().duration_since(UNIX_EPOCH);
                let now = now.map_or(0, |since| since.as_millis() as i64);
                let mut views = views.lock().unwrap_or_else(PoisonError::into_inner);
                match views.answer(&name, operation, &body["params"], bytes, now) {
                    chat_outbox::Outcome::Answered(body) => Reply::Body(body.into_bytes()),
                    chat_outbox::Outcome::Refused { code, detail } => {
                        let detail = detail.and_then(|text| serde_json::from_str(&text).ok());
                        // A few letters for each refusal of a test, and every other reply names its code in the source.
                        Reply::Refused(code.leak(), detail.unwrap_or_default())
                    }
                    other => panic!("a computer never says {other:?}"),
                }
            });
        }
    }
}
