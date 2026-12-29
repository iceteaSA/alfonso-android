//! A service's display text, made again from its phrases for the current language.

use card_words::Text;
pub use card_words::Words as RowWords;
use cause_words::{Reader, on_computer};
use serde_json::Value;

use crate::{Language, Sentence};

/// Paragraphs and their lines in order. A missing replacement leaves the service's original text as written.
pub type Paragraphs = Vec<Paragraph>;

/// A paragraph made of lines that the reader keeps together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paragraph {
    /// Lines, in reading order.
    pub lines: Vec<Sentence>,
}

/// Bound what is kept before parsing it. The shared reader also checks its depth and node count.
pub fn phrases(raw: &str) -> Option<Value> {
    const LONGEST: usize = 262_144;
    (raw.len() <= LONGEST)
        .then(|| serde_json::from_str::<Value>(raw).ok())
        .flatten()
        .filter(Value::is_object)
}

/// The words in reading order, for matching text searches.
pub fn plain(paragraphs: &Paragraphs) -> String {
    paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.lines)
        .map(sentences::text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// What a service wrote in a notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeText {
    /// The replacement for the original title, if the reader wrote one.
    pub title: Option<Paragraphs>,
    /// The replacement for the original body, if the reader wrote one.
    pub body: Option<Paragraphs>,
}

/// The service responsible for the sender identity. The name is for display, not for looking up phrases.
pub fn notice_module<'a>(
    kind: &str,
    id: Option<&'a str>,
    notice_service: &'a str,
) -> Option<&'a str> {
    match kind {
        "system" => Some(notice_service),
        "module" => id,
        _ => None,
    }
}

/// Read a notice's phrases, naming its sending computer in place of “this computer”.
pub fn notice(
    value: &Value,
    filed_by: Option<&str>,
    name: &str,
    id: &str,
    language: Language,
) -> Option<NoticeText> {
    let reader = Reader {
        language,
        names: &(),
    };
    let on = on_computer(name, Some(id), language);
    let words = card_words::read_notice(value, filed_by.unwrap_or_default(), &on, &reader)?;
    Some(NoticeText {
        title: paragraphs(words.title()),
        body: words.body().and_then(paragraphs),
    })
}

/// Read one module's permission row for display; the caller keeps the original for matching permissions.
pub fn row(
    value: &Value,
    kept_by: &str,
    name: &str,
    id: &str,
    language: Language,
) -> Option<RowWords> {
    let reader = Reader {
        language,
        names: &(),
    };
    let on = on_computer(name, Some(id), language);
    card_words::read_row(value, kept_by, &on, &reader)
}

/// Read a history entry for display, using the phone's name for the computer that keeps it.
pub fn entry(
    value: &Value,
    kept_by: &str,
    name: &str,
    id: Option<&str>,
    language: Language,
) -> Option<RowWords> {
    struct Keeper<'a> {
        id: Option<&'a str>,
        name: &'a str,
    }
    impl cause_words::Names for Keeper<'_> {
        fn name(&self, of: crate::Of, id: &str) -> Option<String> {
            (of == crate::Of::Computer && self.id == Some(id)).then(|| self.name.to_owned())
        }
    }
    let reader = Reader {
        language,
        names: &Keeper { id, name },
    };
    let on = on_computer(name, id, language);
    card_words::read_entry(value, kept_by, &on, &reader)
}

/// A replacement for the service's original text, or `None` when it should stand as written.
pub fn paragraphs(text: &Text) -> Option<Paragraphs> {
    match text {
        Text::AsWritten => None,
        Text::Ours(paragraphs) => Some(
            paragraphs
                .iter()
                .map(|one| Paragraph {
                    lines: one.lines.clone(),
                })
                .collect(),
        ),
    }
}
