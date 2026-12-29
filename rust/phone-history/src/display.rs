//! The readable words of a history entry, separate from the data that identifies the answer.

use phone_causes::{Language, filed};
use serde_json::Value;

/// A language's complete reading of an entry. Without it, the entry is shown as filed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryWording {
    /// What language a screen reader should use for the app's paragraphs.
    pub language: &'static str,
    /// The paths shown by the reader. A present path without paragraphs stands as written.
    pub texts: Vec<(String, Option<filed::Paragraphs>)>,
}

impl EntryWording {
    pub(crate) fn read(
        value: &Value,
        computer: &phone_permissions::ComputerName,
        machine: Option<&str>,
        language: Language,
        for_list: bool,
    ) -> Option<Self> {
        let name = match &computer.mark {
            Some(mark) => format!("{} ({mark})", computer.name),
            None => computer.name.to_string(),
        };
        let read = filed::entry(value, "cingulate", &name, machine, language)?;
        let paths = read.all().filter(|(path, _)| {
            !for_list || matches!(*path, "summary" | "choice/answer" | "subject/label")
        });
        Some(Self {
            language: read.language.tag(),
            texts: paths
                .map(|(path, text)| (path.to_owned(), filed::paragraphs(text)))
                .collect(),
        })
    }
}
