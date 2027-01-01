//! What a new version brings, as blocks for the screen. It's somebody else's text, so nothing in it can be touched, and nothing is fetched for
//! it.

use std::sync::Arc;

use all_computers::{Notes, Served as TheirWords};
use phone_words::{Alone, Block, Growing, Style, StyledText, Tags, Written};

use crate::page::{Served, VersionNotes};

/// So much of the text of one version is shown, in bytes. The notes of a version have some hundred bytes, and a phone with little memory
/// measures this much without a pause that somebody would see.
const TEXT: usize = 8 * 1_024;
/// A sentence of a computer in a row, in bytes.
const SENTENCE: usize = 1_024;
const ELLIPSIS: &str = "…";

pub(crate) fn versions(notes: &Notes) -> Vec<VersionNotes> {
    let versions = notes.versions().iter();
    versions
        .map(|one| VersionNotes {
            version: one.version.clone(),
            words: Arc::new(written(one.text.text())),
        })
        .collect()
}

pub(crate) fn served(words: &TheirWords) -> Served {
    Served {
        text: cut(words.text(), SENTENCE, " ", " "),
    }
}

fn written(text: &str) -> Written {
    let text = cut(text, TEXT, "\n", "\n\n");
    let mut written = Growing::stored(&text, Tags::None, &Alone).into_written();
    for one in &mut written.blocks {
        quiet(&mut one.block);
    }
    written
}

/// The beginning of a text that is too long, up to a place where it can be cut, with the sign for that.
fn cut(text: &str, most: usize, place: &str, before_the_sign: &str) -> String {
    if text.len() <= most {
        return text.to_owned();
    }
    let end = (0..=most).rev().find(|at| text.is_char_boundary(*at));
    let begin = &text[..end.unwrap_or(0)];
    // Only if most of it stays. One word without an end is cut anywhere.
    let begin = match begin.rfind(place) {
        Some(at) if at > most / 2 => &begin[..at],
        _ => begin,
    };
    format!("{}{before_the_sign}{ELLIPSIS}", begin.trim_end())
}

/// Takes away what would lead somewhere or would be a picture. The words stay.
fn quiet(block: &mut Block) {
    match block {
        Block::Paragraph(text) | Block::Heading { text, .. } => without_links(text),
        // By its language a diagram would be drawn. Here it's the text that somebody has written.
        Block::Code { language, text, .. } => {
            language.clear();
            without_links(text);
        }
        Block::List { items, .. } => {
            let blocks = items.iter_mut().flat_map(|item| &mut item.blocks);
            blocks.for_each(quiet);
        }
        Block::Quote(blocks) => blocks.iter_mut().for_each(quiet),
        Block::Callout { title, blocks, .. } => {
            title.iter_mut().for_each(without_links);
            blocks.iter_mut().for_each(quiet);
        }
        Block::Table { head, rows, .. } => {
            head.iter_mut().for_each(without_links);
            let cells = rows.iter_mut().flat_map(|row| &mut row.cells);
            cells.for_each(without_links);
        }
        Block::LinkCard { title, about, .. } => {
            let texts = std::iter::once(std::mem::take(title)).chain(about.take());
            *block = Block::Other(texts.map(quieted).collect());
        }
        Block::NotDrawn { words, .. } => {
            *block = Block::Other(words.take().into_iter().map(quieted).collect());
        }
        Block::Other(texts) => texts.iter_mut().for_each(without_links),
        Block::Rule => {}
    }
}

fn quieted(mut text: StyledText) -> StyledText {
    without_links(&mut text);
    text
}

fn without_links(text: &mut StyledText) {
    text.styles
        .retain(|one| !matches!(one.style, Style::Link { .. }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> String {
        format!("{:?}", written(text))
    }

    #[test]
    fn nothing_leads_anywhere_and_no_picture_is_named() {
        let text = "### New\n\nRead [the **guide**](https://example.com/a) or https://example.com/b.\n\n\
            - [x](https://example.com/c)\n  > [y](file:///etc/passwd)\n\n![A cat](https://example.com/cat.png)\n\n\
            | a |\n|---|\n| [z](https://example.com/d) |\n\n```mermaid\ngraph TD; a-->b\n```\n";
        let made = written(text);
        assert!(made.targets().is_empty());
        let shown = all(text);
        for gone in [
            "Link",
            "NotDrawn",
            "cat.png",
            "example.com/a",
            "passwd",
            "mermaid",
        ] {
            assert!(!shown.contains(gone), "{gone} in {shown}");
        }
        for stays in ["guide", "A cat", "a-->b", "Strong"] {
            assert!(shown.contains(stays), "no {stays} in {shown}");
        }
    }

    #[test]
    fn a_long_text_is_cut_where_a_line_ends() {
        let text = "Ein Wort für alle.\n".repeat(2_000);
        let short = cut(&text, TEXT, "\n", "\n\n");
        assert!(short.len() <= TEXT + 8, "{}", short.len());
        assert!(short.ends_with("alle.\n\n…"));
        // One without an end, in which each letter has several bytes.
        let short = cut(&"ş".repeat(TEXT), TEXT, "\n", "\n\n");
        assert!(short.ends_with("ş\n\n…") && short.len() <= TEXT + 8);
        assert_eq!(cut("short", TEXT, "\n", "\n\n"), "short");
    }
}
