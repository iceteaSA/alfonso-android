//! Texts from outside, for the screen. The rule for characters that nobody sees is that of the page of an approval.

use phone_approval::{CardText, Paragraph, line, paragraphs};

/// A text for one line. `None` if there's nothing to read. A cut one says so with its last character.
pub(crate) fn one_line(text: &str, most: usize) -> Option<CardText> {
    let mut signs = text.trim().chars();
    let start: String = signs.by_ref().take(most).collect();
    let mut shown = line(&start);
    if signs.next().is_some() {
        shown.push('…');
    }
    (!shown.trim().is_empty()).then_some(CardText {
        text: shown,
        at: phone_approval::At::AsWritten,
    })
}

/// A text of any length, whole. Empty if there's nothing to read.
pub(crate) fn whole(text: &str) -> Vec<Paragraph> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    paragraphs(text)
}

/// Only something that surely is no private text may go to a record.
pub(crate) fn is_code(code: &str) -> bool {
    (1..=64).contains(&code.len())
        && (code.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
