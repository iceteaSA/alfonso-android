//! Reading an answer. What isn't of the expected shape is refused as a whole, so that nothing on the page is half true.

use std::fmt;

use serde::Deserialize;
use serde_json::value::RawValue;

/// Why an answer can't be read. Its text names what is wrong and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(String);

impl Unexpected {
    pub(crate) fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }

    /// What is wrong, in one line.
    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not the expected answer: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

impl From<serde_json::Error> for Unexpected {
    /// The library's own text can quote a value, so only its place is taken over.
    fn from(error: serde_json::Error) -> Self {
        Self(format!(
            "{:?} error at line {}, column {}",
            error.classify(),
            error.line(),
            error.column()
        ))
    }
}

/// Reads an object. A derived reader would also take a list and fill the members by their places.
pub(crate) fn object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Result<T, Unexpected> {
    if !raw.get().starts_with('{') {
        return Err(Unexpected::new("not an object"));
    }
    Ok(serde_json::from_str(raw.get())?)
}

/// Reads a whole answer, bare or in its `{"result": ...}`.
pub(crate) fn answer<'a, T: Deserialize<'a>>(body: &'a [u8]) -> Result<T, Unexpected> {
    object(answer_value(body)?)
}

pub(crate) fn answer_value(body: &[u8]) -> Result<&RawValue, Unexpected> {
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        result: Option<&'a RawValue>,
    }
    let whole: &RawValue = serde_json::from_slice(body)?;
    let envelope: Envelope<'_> = object(whole)?;
    Ok(envelope.result.unwrap_or(whole))
}

/// A text with something in it, without the space around it.
pub(crate) fn filled(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}
