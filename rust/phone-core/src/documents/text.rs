//! The text of a document as the screen gets it: line by line, as the blocks of Markdown, or as the rows of a table.
//!
//! What "Show all" opens has no file. It's made here from a copy of what the row of the chat had, and lies in memory.

use std::fs::File;
use std::io::{self, Cursor, ErrorKind, Read, Seek as _, SeekFrom};
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;

use phone_chat::{RowCopy, WholeText};
use phone_documents::{Bytes as _, Lines, Markdown};
use phone_words::{Align, Block, StyledText, TableRow};

use super::reading::Bytes;
use super::{Begins, RowsFrom, TextRows, TextStands};

/// So many blocks or rows go to the screen at a time, as with lines,
const BLOCKS: usize = 200;
/// and so many bytes of them.
const BYTES: usize = 64 * 1024;

/// Where the lines of a text are read.
#[derive(Clone, Debug)]
pub(crate) enum Place {
    File(PathBuf),
    Memory(Arc<str>),
}

impl Place {
    /// The bytes from this one on.
    pub fn read_from(&self, at: u64) -> io::Result<Box<dyn Read>> {
        Ok(match self {
            Self::File(path) => {
                let mut file = File::open(path)?;
                file.seek(SeekFrom::Start(at))?;
                Box::new(file)
            }
            Self::Memory(text) => {
                let mut text = Cursor::new(Arc::<[u8]>::from(Arc::clone(text)));
                text.set_position(at);
                Box::new(text)
            }
        })
    }
}

/// A text that was read once.
#[derive(Clone)]
pub(crate) enum Laid {
    /// Only where its lines begin. The lines themselves are read again from the storage.
    Lines(Lines),
    /// The whole document. The rules call only a small one Markdown.
    Blocks(Arc<Markdown>),
    /// Everything that a Fonso has written in a row.
    Reply(Arc<[Block]>),
    Table(Arc<Table>),
}

pub(crate) struct Table {
    columns: Vec<Align>,
    head: Vec<StyledText>,
    rows: Vec<TableRow>,
}

/// What a text is after the first look.
pub(crate) struct Opened {
    pub laid: Laid,
    pub rows: Vec<TextRows>,
    /// The words for another app, for a text that lies in memory. The lines of code are read there, too.
    pub plain: Option<Arc<str>>,
}

/// The same as [`open`] for what "Show all" opens. `None` when it can't be found in the copy, which would be a mistake in the libraries.
pub(crate) fn open_copy(copy: &RowCopy) -> io::Result<Opened> {
    let whole = copy.read().ok_or(ErrorKind::InvalidData)?;
    let plain: Arc<str> = whole.plain().into();
    let mut bytes = Bytes::of(&Place::Memory(Arc::clone(&plain)))?;
    let laid = match whole {
        WholeText::Code(_) => Laid::Lines(Lines::open(&mut bytes, None)?),
        WholeText::Table {
            columns,
            head,
            rows,
        } => Laid::Table(Arc::new(Table {
            columns,
            head,
            rows,
        })),
        WholeText::Reply(blocks) => Laid::Reply(blocks.into()),
    };
    let first = match &laid {
        Laid::Lines(_) => 1,
        _ => 0,
    };
    let rows = vec![laid.rows(&mut bytes, RowsFrom::At(first))?];
    Ok(Opened {
        laid,
        rows,
        plain: Some(plain),
    })
}

/// Reads a text and gives its first rows.
///
/// Markdown in which one block is longer than what goes to the screen at a time is shown line by line: a program of half a
/// megabyte would cross to the screen as a whole otherwise. The same holds for a file with bytes that are no text, and for one
/// that the library can't lay out.
pub(crate) fn open(bytes: &mut Bytes, is_markdown: bool, at: &Begins) -> io::Result<Opened> {
    let markdown = match is_markdown {
        true => markdown(bytes)?,
        false => None,
    };
    let laid = match markdown {
        Some(markdown) => Laid::Blocks(Arc::new(markdown)),
        None => Laid::Lines(match at.line {
            Some(line) if at.is_of_a_call => Lines::open_found(bytes, line, at.found.as_deref())?,
            line => Lines::open(bytes, line)?,
        }),
    };
    let begins = match &laid {
        Laid::Lines(lines) => lines.line().unwrap_or(1),
        _ => 0,
    };
    let mut rows = vec![laid.rows(bytes, RowsFrom::At(begins))?];
    if let TextRows::Lines(window) = &rows[0]
        && window.more_before
    {
        // The line that the link points at can stand in the middle of the screen.
        rows.push(laid.rows(bytes, RowsFrom::Before(begins))?);
    }
    Ok(Opened {
        laid,
        rows,
        plain: None,
    })
}

fn markdown(bytes: &mut Bytes) -> io::Result<Option<Markdown>> {
    let length = usize::try_from(bytes.len()).map_err(|_| ErrorKind::OutOfMemory)?;
    let mut text = vec![0; length];
    bytes.read(0, &mut text)?;
    let Ok(text) = String::from_utf8(text) else {
        return Ok(None);
    };
    // A mistake in the library costs the look of this one document, and not its text.
    let Ok(markdown) = catch_unwind(AssertUnwindSafe(|| Markdown::new(text.into()))) else {
        return Ok(None);
    };
    let is_short = |its: &phone_documents::occipital_blocks::Block| its.source.len() <= BYTES;
    let can_go = markdown.blocks().iter().all(is_short);
    Ok(can_go.then_some(markdown))
}

impl Laid {
    pub fn is_markdown(&self) -> bool {
        matches!(self, Self::Blocks(_))
    }

    pub fn stands(&self) -> TextStands {
        match self {
            Self::Lines(lines) => TextStands::Lines {
                count: lines.count(),
                section: lines.section(),
                line: lines.line(),
                has_changed: lines.has_changed(),
            },
            Self::Blocks(markdown) => TextStands::Blocks {
                count: markdown.blocks().len() as u64,
            },
            Self::Reply(blocks) => TextStands::Blocks {
                count: blocks.len() as u64,
            },
            Self::Table(table) => TextStands::Table {
                columns: table.columns.clone(),
                head: table.head.clone(),
                count: table.rows.len() as u64,
            },
        }
    }

    /// These blocks, by their numbers.
    pub fn blocks(&self, range: Range<u64>) -> Vec<Block> {
        let place = |number: u64| usize::try_from(number).unwrap_or(usize::MAX);
        let range = place(range.start)..place(range.end);
        match self {
            Self::Blocks(markdown) => {
                phone_words::document(markdown.blocks().get(range).unwrap_or_default())
            }
            Self::Reply(blocks) => blocks.get(range).unwrap_or_default().to_vec(),
            Self::Lines(_) | Self::Table(_) => Vec::new(),
        }
    }

    pub fn rows(&self, bytes: &mut Bytes, from: RowsFrom) -> io::Result<TextRows> {
        Ok(match (self, from) {
            (Self::Lines(lines), RowsFrom::At(first)) => TextRows::Lines(lines.from(bytes, first)?),
            (Self::Lines(lines), RowsFrom::Before(end)) => {
                TextRows::Lines(lines.before(bytes, end)?)
            }
            (Self::Blocks(markdown), from) => {
                let all = markdown.blocks();
                let range = some(all.len(), from, |place| all[place].source.len());
                TextRows::Blocks {
                    first: range.start,
                    blocks: self.blocks(range),
                }
            }
            (Self::Reply(all), from) => {
                let range = some(all.len(), from, |place| all[place].weight());
                TextRows::Blocks {
                    first: range.start,
                    blocks: self.blocks(range),
                }
            }
            (Self::Table(table), from) => {
                let all = &table.rows;
                let weight = |cell: &StyledText| cell.text.len() + 32 * (1 + cell.styles.len());
                let weight = |place: usize| all[place].cells.iter().map(weight).sum();
                let range = some(all.len(), from, weight);
                TextRows::Table {
                    first: range.start,
                    rows: all[range.start as usize..range.end as usize].to_vec(),
                }
            }
        })
    }
}

/// Which of `count` go to the screen at a time.
fn some(count: usize, from: RowsFrom, weight: impl Fn(usize) -> usize) -> Range<u64> {
    let place = |number: u64| usize::try_from(number).unwrap_or(usize::MAX).min(count);
    let mut bytes = 0;
    let mut is_first = true;
    let mut fits = |place: usize| {
        bytes += weight(place);
        std::mem::take(&mut is_first) || bytes <= BYTES
    };
    let range = match from {
        RowsFrom::At(first) => {
            let first = place(first);
            let some = (first..count).take(BLOCKS);
            first..first + some.take_while(|place| fits(*place)).count()
        }
        RowsFrom::Before(end) => {
            let end = place(end);
            let some = (0..end).rev().take(BLOCKS);
            end - some.take_while(|place| fits(*place)).count()..end
        }
    };
    range.start as u64..range.end as u64
}
