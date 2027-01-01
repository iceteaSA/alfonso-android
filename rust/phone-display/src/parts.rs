//! From the library's tree to the flat list that a screen draws.
//!
//! A part that isn't here, or a value that can't be read, makes the whole card [`Strange`]: half a card would say that nothing
//! is missing.

use occipital_lang::{DisplayText, MarkdownKind, TreeNode, TreeValue};
use phone_merge::Millis;

use crate::card::{
    Column, Font, Gap, Group, Header, Holds, Look, Part, Piece, Place, Shows, Size, Source,
    SourceKind, Table, Text, Tone, ToolSign, Width, Words,
};
use crate::limits::{CELL, COLUMNS, DETAIL, LABEL, LINE, LINES, ROWS, TITLE};
use crate::opens::{CallOrigin, CanOpen};
use crate::seen;
use crate::template::Side;

/// Something in a card isn't known here, or is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Strange;

pub(crate) type Made<T> = Result<T, Strange>;

/// The members of a component or a record.
#[derive(Clone, Copy)]
pub(crate) struct Members<'a>(pub &'a [(DisplayText, TreeValue)]);

impl<'a> Members<'a> {
    pub fn get(self, name: &str) -> Option<&'a TreeValue> {
        let mut all = self.0.iter();
        let found = all.find(|(its, _)| its.as_str() == name);
        found
            .map(|(_, value)| value)
            .filter(|value| **value != TreeValue::Null)
    }

    /// A text, or a number as one.
    pub fn text(self, name: &str) -> Made<Option<String>> {
        match self.get(name) {
            None => Ok(None),
            Some(TreeValue::String(text)) => Ok(Some(text.as_str().to_owned())),
            Some(TreeValue::Number(number)) => Ok(Some(number.to_string())),
            Some(_) => Err(Strange),
        }
    }

    /// A text on one line, cut to so many signs. Empty if there is none.
    pub fn line(self, name: &str, most: usize) -> Made<String> {
        let text = self.text(name)?;
        Ok(text.map_or_else(String::new, |text| seen::line(&text, most)))
    }

    /// A word that stands for a choice, such as the name of a tone. Whoever asks for it knows which ones there are.
    pub fn word(self, name: &str) -> Made<Option<&'a str>> {
        match self.get(name) {
            None => Ok(None),
            Some(TreeValue::String(text)) => Ok(Some(text.as_str())),
            Some(_) => Err(Strange),
        }
    }

    pub fn is(self, name: &str) -> Made<bool> {
        match self.get(name) {
            None => Ok(false),
            Some(TreeValue::Boolean(is)) => Ok(*is),
            Some(_) => Err(Strange),
        }
    }

    /// A whole number. One that no counter can hold is as good as none.
    pub fn number(self, name: &str) -> Made<Option<i64>> {
        match self.get(name) {
            None => Ok(None),
            Some(TreeValue::Number(number)) => Ok(number.to_string().parse().ok()),
            Some(_) => Err(Strange),
        }
    }

    pub fn count(self, name: &str) -> Made<Option<u64>> {
        Ok(self.number(name)?.and_then(|number| number.try_into().ok()))
    }

    pub fn list(self, name: &str) -> Made<&'a [TreeValue]> {
        match self.get(name) {
            None => Ok(&[]),
            Some(TreeValue::List(list)) => Ok(list),
            Some(_) => Err(Strange),
        }
    }

    pub fn tone(self, or: Tone) -> Made<Tone> {
        self.word("tone")?.map_or(Ok(or), tone)
    }
}

/// The members of an entry of a list.
pub(crate) fn record(value: &TreeValue) -> Made<Members<'_>> {
    match value {
        TreeValue::Record(members) => Ok(Members(members)),
        _ => Err(Strange),
    }
}

fn tone(name: &str) -> Made<Tone> {
    Ok(match name {
        "neutral" => Tone::Plain,
        "muted" => Tone::Quiet,
        "info" => Tone::Info,
        "success" => Tone::Good,
        "warning" => Tone::Careful,
        "danger" => Tone::Bad,
        _ => return Err(Strange),
    })
}

/// The width of a slot by its name. `None` stands for what the others leave.
pub(crate) fn slot_width(members: Members) -> Made<Option<Width>> {
    Ok(Some(Width::Digits {
        count: match members.word("width")? {
            Some("narrow") => 8,
            Some("short") => 12,
            Some("medium") => 24,
            Some("long") => 40,
            Some("fill") => return Ok(None),
            _ => return Err(Strange),
        },
    }))
}

/// How many lines a slot has, whether it's a box for code, and whether it waits.
pub(crate) fn slot_box(members: Members) -> Made<(u8, bool, bool)> {
    let lines = members.number("lines")?.unwrap_or(1).clamp(1, 3);
    let code = match members.word("box")? {
        None => false,
        Some("code") => true,
        Some(_) => return Err(Strange),
    };
    let lines = u8::try_from(lines).map_err(|_| Strange)?;
    Ok((lines, code, members.is("waiting")?))
}

/// The line of a tool.
pub(crate) fn header(members: Members) -> Made<Header> {
    let name = members.word("icon")?.ok_or(Strange)?;
    let mut signs = ToolSign::ALL.iter();
    let sign = signs.find(|(its, _)| *its == name).ok_or(Strange)?.1;
    let cut_middle = match members.word("truncate")? {
        None | Some("end") => false,
        Some("middle") => true,
        Some(_) => return Err(Strange),
    };
    let title = members.text("title")?.ok_or(Strange)?;
    let title = if cut_middle {
        seen::line_cut_in_the_middle(&title, TITLE)
    } else {
        seen::line(&title, TITLE)
    };
    Ok(Header {
        sign,
        title,
        detail: members.line("subtitle", TITLE)?,
        cut_middle,
        failed: members.is("failed")?,
    })
}

/// How many lines of a text of the maker are shown at most.
pub(crate) fn most_lines(members: Members) -> Made<u8> {
    let most = members.number("maxLines")?.unwrap_or(24).clamp(1, 100);
    u8::try_from(most).map_err(|_| Strange)
}

/// A card while its list is made.
pub(crate) struct Maker<'a> {
    pub side: Side,
    pub can_open: &'a CanOpen,
    /// Where the files are that the page names.
    pub origin: CallOrigin<'a>,
    /// The lines that the call has found are whole lines of their files, so they can be compared with them.
    pub finds_whole_lines: bool,
    /// What the head of the page is called.
    pub title: Option<&'a str>,
    /// What a box says whose content isn't here.
    pub empty: Holds,
    pub parts: Vec<Part>,
}

impl<'a> Maker<'a> {
    pub fn new(side: Side, can_open: &'a CanOpen, title: Option<&'a str>) -> Self {
        Self {
            side,
            can_open,
            origin: CallOrigin::default(),
            finds_whole_lines: false,
            title,
            empty: Holds::NotKept,
            parts: Vec::new(),
        }
    }

    pub fn put(&mut self, inside: Option<u32>, width: Width, shows: Shows) {
        self.parts.push(Part {
            inside,
            width,
            shows,
        });
    }

    /// Parts one below the other.
    pub fn blocks(&mut self, nodes: &[TreeNode], inside: Option<u32>) -> Made<()> {
        for node in nodes {
            self.block(node, inside, Width::Whole)?;
        }
        Ok(())
    }

    /// Puts a part with others in it. When none of them is left, it goes again: an empty frame says nothing.
    fn around(
        &mut self,
        inside: Option<u32>,
        width: Width,
        shows: Shows,
        content: impl FnOnce(&mut Self, Option<u32>) -> Made<()>,
    ) -> Made<()> {
        let place = self.parts.len();
        self.put(inside, width, shows);
        content(self, Some(u32::try_from(place).map_err(|_| Strange)?))?;
        if self.parts.len() == place + 1 {
            self.parts.pop();
        }
        Ok(())
    }

    pub fn block(&mut self, node: &TreeNode, inside: Option<u32>, width: Width) -> Made<()> {
        match node {
            TreeNode::Component {
                name,
                props,
                children,
                ..
            } => self.component(name.as_str(), Members(props), children, inside, width),
            TreeNode::Markdown { kind, children } => self.markdown(kind, children, inside, width),
            TreeNode::Text(_) => self.words(None, std::slice::from_ref(node), inside, width),
            TreeNode::Reference(_) | TreeNode::ErrorMarker(_) | TreeNode::ErrorCell { .. } => {
                Err(Strange)
            }
        }
    }

    fn component(
        &mut self,
        name: &str,
        members: Members,
        children: &[TreeNode],
        inside: Option<u32>,
        width: Width,
    ) -> Made<()> {
        let shows = match name {
            "Slot" => return self.slot(members, children, inside, width),
            "Card" => {
                let group = group(members)?;
                return self.around(inside, width, Shows::Group(group), |maker, inside| {
                    for child in children {
                        let width = if group.beside {
                            beside(child)?
                        } else {
                            Width::Whole
                        };
                        maker.block(child, inside, width)?;
                    }
                    Ok(())
                });
            }
            "TextContent" => {
                return self.text(
                    members,
                    Font::Body,
                    SourceKind::Plain,
                    Tone::Plain,
                    inside,
                    width,
                );
            }
            "ToolText" => {
                let font = match members.word("font")? {
                    None | Some("body") => Font::Body,
                    Some("mono") => Font::Mono,
                    Some("serif") => Font::Serif,
                    Some(_) => return Err(Strange),
                };
                let kind = if members.is("markdown")? {
                    SourceKind::Inline
                } else {
                    SourceKind::Plain
                };
                let tone = members.tone(Tone::Plain)?;
                return self.text(members, font, kind, tone, inside, width);
            }
            "Badge" | "Styled" | "InlineCode" | "Agent" | "Model" | "Elapsed" | "OpenItem" => {
                return self.small(name, members, children, inside, width);
            }
            "Stat" => Shows::Stat {
                label: members.line("label", LABEL)?,
                value: members.line("value", TITLE)?,
                caption: members.line("caption", TITLE)?,
                tone: members.tone(Tone::Plain)?,
            },
            "Progress" => Shows::Progress {
                value: match members.get("value") {
                    None => None,
                    Some(TreeValue::Number(number)) => {
                        let number: f64 = number.to_string().parse().map_err(|_| Strange)?;
                        Some(number.clamp(0.0, 100.0).round() as u8)
                    }
                    Some(_) => return Err(Strange),
                },
                label: members.line("label", TITLE)?,
                tone: members.tone(Tone::Info)?,
            },
            "Divider" => Shows::Divider,
            _ if self.side == Side::Row => return Err(Strange),
            _ => return self.of_a_page(name, members, children, inside, width),
        };
        self.put(inside, width, shows);
        Ok(())
    }

    fn slot(
        &mut self,
        members: Members,
        children: &[TreeNode],
        inside: Option<u32>,
        width: Width,
    ) -> Made<()> {
        let (lines, code, waits) = slot_box(members)?;
        let width = slot_width(members)?.unwrap_or(width);
        let holds = if waits { self.empty } else { Holds::Parts };
        if self.side == Side::Page && !waits {
            // Nothing is cut off on a page, so there a slot is only a box while it waits.
            let group = Group {
                card: false,
                beside: false,
                gap: Gap::None,
                align: Place::Spread,
                justify: Place::Start,
                wraps: false,
            };
            return self.around(inside, width, Shows::Group(group), |maker, inside| {
                maker.blocks(children, inside)
            });
        }
        let place = u32::try_from(self.parts.len()).map_err(|_| Strange)?;
        self.put(inside, width, Shows::Slot { lines, code, holds });
        self.blocks(children, Some(place))
    }

    fn text(
        &mut self,
        members: Members,
        font: Font,
        kind: SourceKind,
        tone: Tone,
        inside: Option<u32>,
        width: Width,
    ) -> Made<()> {
        let size = match members.word("size")? {
            Some("small") => Size::Small,
            None | Some("default") => Size::Usual,
            Some("large") => Size::Large,
            Some(_) => return Err(Strange),
        };
        let text = members.text("text")?.ok_or(Strange)?;
        if text.trim().is_empty() {
            return Ok(());
        }
        let most_lines = most_lines(members)?;
        let is_row = self.side == Side::Row;
        let source = if is_row {
            Source {
                text: seen::lines(&text, crate::limits::BELOW),
                written: None,
                kind,
                folds: false,
                left_out: 0,
            }
        } else {
            source(&text, kind, LINES)
        };
        let text = Text {
            source,
            font,
            size,
            tone,
            // A page shows all of a text.
            most_lines: is_row.then_some(most_lines),
        };
        self.put(inside, width, Shows::Text(text));
        Ok(())
    }

    /// Something that can stand in a paragraph, and stands alone here.
    fn small(
        &mut self,
        name: &str,
        members: Members,
        children: &[TreeNode],
        inside: Option<u32>,
        width: Width,
    ) -> Made<()> {
        let mut pieces = Vec::new();
        self.piece(name, members, children, Look::default(), &mut pieces)?;
        if name == "Styled" {
            if !pieces.is_empty() {
                let words = Words {
                    heading: None,
                    pieces,
                };
                self.put(inside, width, Shows::Words(words));
            }
            return Ok(());
        }
        for piece in pieces {
            self.put(inside, width, alone(piece));
        }
        Ok(())
    }

    fn markdown(
        &mut self,
        kind: &MarkdownKind,
        children: &[TreeNode],
        inside: Option<u32>,
        width: Width,
    ) -> Made<()> {
        match kind {
            MarkdownKind::Paragraph => return self.words(None, children, inside, width),
            _ if is_inline(kind) => {
                let node = TreeNode::Markdown {
                    kind: kind.clone(),
                    children: children.to_vec(),
                };
                return self.words(None, &[node], inside, width);
            }
            // A row has one line and a small box. Nothing else of written words fits into it.
            _ if self.side == Side::Row => return Err(Strange),
            _ => {}
        }
        match kind {
            MarkdownKind::Heading(level) => self.words(Some(*level), children, inside, width),
            MarkdownKind::ThematicBreak => {
                self.put(inside, width, Shows::Divider);
                Ok(())
            }
            MarkdownKind::CodeBlock { language, text } => {
                self.put(inside, width, code(text.as_str(), Some(language.as_str())));
                Ok(())
            }
            MarkdownKind::Quote => self.around(inside, width, Shows::Quote, |maker, inside| {
                maker.blocks(children, inside)
            }),
            MarkdownKind::List { start } => {
                self.around(inside, width, Shows::Bullets, |maker, inside| {
                    for (nth, item) in (0..).zip(children) {
                        let number = start.map(|start| start.saturating_add(nth));
                        maker.bullet(item, number, inside)?;
                    }
                    Ok(())
                })
            }
            MarkdownKind::Table => {
                let table = self.written_table(children)?;
                self.put(inside, width, Shows::Table(table));
                Ok(())
            }
            _ => Err(Strange),
        }
    }

    fn bullet(&mut self, item: &TreeNode, number: Option<u64>, inside: Option<u32>) -> Made<()> {
        let TreeNode::Markdown { kind, children } = item else {
            return Err(Strange);
        };
        let done = match kind {
            MarkdownKind::Item => None,
            MarkdownKind::Task(done) => Some(*done),
            _ => return Err(Strange),
        };
        // An item without content keeps its place: the numbers would be wrong otherwise.
        let place = u32::try_from(self.parts.len()).map_err(|_| Strange)?;
        self.put(inside, Width::Whole, Shows::Bullet { number, done });
        // The words of a short item come without a paragraph around them.
        let mut inline = Vec::new();
        for child in children {
            let is_small = match child {
                TreeNode::Text(_) => true,
                TreeNode::Markdown { kind, .. } => is_inline(kind),
                TreeNode::Component { name, .. } => is_small(name.as_str()),
                _ => false,
            };
            if is_small {
                inline.push(child.clone());
            } else {
                self.words(
                    None,
                    &std::mem::take(&mut inline),
                    Some(place),
                    Width::Whole,
                )?;
                self.block(child, Some(place), Width::Whole)?;
            }
        }
        self.words(None, &inline, Some(place), Width::Whole)
    }

    fn written_table(&mut self, groups: &[TreeNode]) -> Made<Table> {
        let mut table = Table {
            columns: Vec::new(),
            rows: Vec::new(),
            left_out: 0,
        };
        let cells = |maker: &mut Self, cells: &[TreeNode]| -> Made<Vec<Vec<Piece>>> {
            let cells = cells.iter().map(|cell| match cell {
                TreeNode::Markdown {
                    kind: MarkdownKind::TableCell,
                    children,
                } => maker.pieces(children),
                _ => Err(Strange),
            });
            cells.collect()
        };
        for group in groups {
            match group {
                TreeNode::Markdown {
                    kind: MarkdownKind::TableHead,
                    children,
                } => {
                    // The cells of the head stand in it, or in one row of it.
                    let head = match children.as_slice() {
                        [
                            TreeNode::Markdown {
                                kind: MarkdownKind::TableRow,
                                children,
                            },
                        ] => children,
                        _ => children,
                    };
                    let head = cells(self, head)?;
                    table.columns = head
                        .iter()
                        .map(|cell| Column {
                            label: seen::line(&words_of(cell), CELL),
                            numbers: false,
                        })
                        .collect();
                }
                TreeNode::Markdown {
                    kind: MarkdownKind::TableRow,
                    children,
                } => {
                    let row = cells(self, children)?;
                    table.rows.push(row);
                }
                _ => return Err(Strange),
            }
        }
        let columns = table.columns.len();
        if columns == 0 || columns > COLUMNS {
            return Err(Strange);
        }
        for row in &mut table.rows {
            row.resize(columns, Vec::new());
        }
        table.left_out = cut_off(&mut table.rows, ROWS);
        Ok(table)
    }

    fn words(
        &mut self,
        heading: Option<u8>,
        nodes: &[TreeNode],
        inside: Option<u32>,
        width: Width,
    ) -> Made<()> {
        let mut pieces = self.pieces(nodes)?;
        // A label or a link that is a paragraph of its own is the same part as one without a paragraph.
        if let (None, [one]) = (heading, pieces.as_slice())
            && !matches!(one, Piece::Words { .. })
        {
            let part = alone(pieces.remove(0));
            self.put(inside, width, part);
            return Ok(());
        }
        // Between two components stand spaces and breaks, and nothing else is left where a link leads nowhere.
        let is_seen =
            |piece: &Piece| !matches!(piece, Piece::Words { text, .. } if text.trim().is_empty());
        if pieces.iter().any(is_seen) {
            self.put(inside, width, Shows::Words(Words { heading, pieces }));
        }
        Ok(())
    }

    fn pieces(&self, nodes: &[TreeNode]) -> Made<Vec<Piece>> {
        let mut pieces = Vec::new();
        self.pieces_in(nodes, Look::default(), &mut pieces)?;
        Ok(pieces)
    }

    fn pieces_in(&self, nodes: &[TreeNode], look: Look, out: &mut Vec<Piece>) -> Made<()> {
        for node in nodes {
            match node {
                TreeNode::Text(text) => add(out, seen::lines(text.as_str(), LINE), look),
                TreeNode::Component {
                    name,
                    props,
                    children,
                    ..
                } => self.piece(name.as_str(), Members(props), children, look, out)?,
                TreeNode::Markdown { kind, children } => {
                    let look = match kind {
                        MarkdownKind::Code(code) => {
                            let look = Look { code: true, ..look };
                            add(out, seen::line(code.as_str(), LINE), look);
                            continue;
                        }
                        MarkdownKind::SoftBreak => {
                            add(out, " ".into(), look);
                            continue;
                        }
                        MarkdownKind::HardBreak => {
                            add(out, "\n".into(), look);
                            continue;
                        }
                        MarkdownKind::Strong => Look { bold: true, ..look },
                        MarkdownKind::Emphasis => Look {
                            slanted: true,
                            ..look
                        },
                        MarkdownKind::Strikethrough => Look {
                            struck: true,
                            ..look
                        },
                        // A link of a stranger's card leads nowhere. Its words stay.
                        MarkdownKind::Link { .. } | MarkdownKind::Paragraph => look,
                        _ => return Err(Strange),
                    };
                    self.pieces_in(children, look, out)?;
                }
                TreeNode::Reference(_) | TreeNode::ErrorMarker(_) | TreeNode::ErrorCell { .. } => {
                    return Err(Strange);
                }
            }
        }
        Ok(())
    }

    /// Something small in a paragraph. An empty one isn't there, and neither is a link to what the app can't open.
    fn piece(
        &self,
        name: &str,
        members: Members,
        children: &[TreeNode],
        look: Look,
        out: &mut Vec<Piece>,
    ) -> Made<()> {
        match name {
            "Styled" => {
                let tone = members.tone(Tone::Quiet)?;
                return self.pieces_in(children, Look { tone, ..look }, out);
            }
            "Badge" => {
                let text = match members.text("text")? {
                    Some(text) => text,
                    None => words_of(&self.pieces(children)?),
                };
                let text = seen::line(text.trim(), LABEL);
                if !text.is_empty() {
                    let tone = members.tone(Tone::Plain)?;
                    out.push(Piece::Badge { text, tone });
                }
            }
            "InlineCode" => {
                let code = members.line("code", CELL)?;
                if !code.is_empty() {
                    add(out, code, Look { code: true, ..look });
                }
            }
            "Agent" | "Model" => {
                let id = members.line("id", LABEL)?;
                if !id.is_empty() {
                    let is_fonso = name == "Agent";
                    out.push(if is_fonso {
                        Piece::Fonso { id }
                    } else {
                        Piece::Model { id }
                    });
                }
            }
            "Elapsed" => {
                let began: Option<Millis> = members.number("start")?;
                out.push(Piece::Elapsed {
                    began: began.ok_or(Strange)?,
                    ended: members.number("end")?,
                });
            }
            "OpenItem" if self.side == Side::Page => {
                let opens = members.word("id")?.and_then(|id| self.can_open.of(id));
                let label = members.line("label", TITLE)?;
                if let Some(opens) = opens.filter(|_| !label.is_empty()) {
                    out.push(Piece::Opens { opens, label });
                }
            }
            _ => return Err(Strange),
        }
        Ok(())
    }
}

/// A piece that stands alone, as a part. Words that do are a short piece of code: everything else comes in a paragraph.
fn alone(piece: Piece) -> Shows {
    match piece {
        Piece::Words { text, .. } => Shows::Code(text),
        Piece::Badge { text, tone } => Shows::Badge { text, tone },
        Piece::Fonso { id } => Shows::Fonso { id },
        Piece::Model { id } => Shows::Model { id },
        Piece::Elapsed { began, ended } => Shows::Elapsed { began, ended },
        Piece::Opens { opens, label } => Shows::Opens { opens, label },
    }
}

/// Words that follow others with the same look belong to them.
fn add(out: &mut Vec<Piece>, more: String, how: Look) {
    match out.last_mut() {
        Some(Piece::Words { text, look }) if *look == how => text.push_str(&more),
        _ => out.push(Piece::Words {
            text: more,
            look: how,
        }),
    }
}

/// The words of a few pieces, without anything else.
pub(crate) fn words_of(pieces: &[Piece]) -> String {
    let words = pieces.iter().map(|piece| match piece {
        Piece::Words { text, .. } | Piece::Badge { text, .. } => text.as_str(),
        Piece::Fonso { id } | Piece::Model { id } => id,
        Piece::Opens { label, .. } => label,
        Piece::Elapsed { .. } => "",
    });
    words.collect()
}

fn is_inline(kind: &MarkdownKind) -> bool {
    matches!(
        kind,
        MarkdownKind::Code(_)
            | MarkdownKind::Emphasis
            | MarkdownKind::Strong
            | MarkdownKind::Strikethrough
            | MarkdownKind::Link { .. }
            | MarkdownKind::SoftBreak
            | MarkdownKind::HardBreak
    )
}

fn is_small(name: &str) -> bool {
    matches!(
        name,
        "Badge" | "Styled" | "InlineCode" | "Agent" | "Model" | "Elapsed" | "OpenItem"
    )
}

/// The width of a part among others beside it.
fn beside(node: &TreeNode) -> Made<Width> {
    let TreeNode::Component { name, props, .. } = node else {
        return Ok(Width::Share);
    };
    Ok(match name.as_str() {
        "Slot" => slot_width(Members(props))?.unwrap_or(Width::Share),
        "ToolText" if Members(props).word("width")? == Some("natural") => Width::Own,
        name if is_small(name) && name != "Styled" => Width::Own,
        _ => Width::Share,
    })
}

fn group(members: Members) -> Made<Group> {
    let place = |name: &str, or: Place| -> Made<Place> {
        Ok(match members.word(name)? {
            None => or,
            Some("start") => Place::Start,
            Some("center") => Place::Center,
            Some("end") => Place::End,
            Some("stretch" | "between") => Place::Spread,
            Some(_) => return Err(Strange),
        })
    };
    Ok(Group {
        card: match members.word("appearance")? {
            None | Some("card") => true,
            Some("clear") => false,
            Some(_) => return Err(Strange),
        },
        beside: match members.word("direction")? {
            None | Some("column") => false,
            Some("row") => true,
            Some(_) => return Err(Strange),
        },
        gap: match members.word("gap")? {
            Some("none") => Gap::None,
            Some("xs") => Gap::Tiny,
            Some("s") => Gap::Small,
            None | Some("m") => Gap::Usual,
            Some("l") => Gap::Large,
            Some(_) => return Err(Strange),
        },
        align: place("align", Place::Spread)?,
        justify: place("justify", Place::Start)?,
        wraps: members.is("wrap")?,
    })
}

/// Code in a language, if the maker names one.
pub(crate) fn code(text: &str, language: Option<&str>) -> Shows {
    let language = language.map(|language| seen::line(language.trim(), LABEL));
    let kind = SourceKind::Code {
        language: language.filter(|language| !language.is_empty()),
    };
    Shows::Source(source(text, kind, LINES))
}

/// A text as it was written, with at most so many lines.
pub(crate) fn source(text: &str, kind: SourceKind, most: usize) -> Source {
    // A paragraph of written words is one long line, and a page shows all of it.
    let has_short_lines = matches!(kind, SourceKind::Code { .. } | SourceKind::File { .. });
    let all: Vec<&str> = split(text).collect();
    let shown: Vec<String> = (all.iter().take(most))
        .map(|line| seen::lines(line, if has_short_lines { LINE } else { usize::MAX }))
        .collect();
    Source {
        left_out: u32::try_from(all.len() - shown.len()).unwrap_or(u32::MAX),
        text: shown.join("\n"),
        written: None,
        kind,
        folds: false,
    }
}

/// The lines of a text. A break at its end doesn't begin another one, and an empty text has none.
pub(crate) fn split(text: &str) -> impl Iterator<Item = &str> {
    let most = if text.is_empty() { 0 } else { usize::MAX };
    let text = text.strip_suffix('\n').unwrap_or(text);
    (text.split('\n').take(most)).map(|line| line.strip_suffix('\r').unwrap_or(line))
}

/// Leaves the first ones, and says how many went.
pub(crate) fn cut_off<T>(list: &mut Vec<T>, most: usize) -> u32 {
    let gone = list.len().saturating_sub(most);
    list.truncate(most);
    u32::try_from(gone).unwrap_or(u32::MAX)
}

/// A line below a title.
pub(crate) fn detail(members: Members, name: &str) -> Made<String> {
    members.line(name, DETAIL)
}
