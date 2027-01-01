//! The parts that only a page has, and the whole page.

use occipital_call_view::tool_name::unqualified;
use occipital_lang::{PageFact, Tree, TreeNode, TreeValue, format_page_fact};
use serde_json::{Value, json};

use crate::card::{
    ChangedLine, ChangedPlace, Changes, Column, Fact, FileChange, Holds, How, InFile, Item,
    LineKind, Lines, MatchGroup, Matches, NumberedLine, Output, Page, PageCard, Piece, Shows,
    SourceKind, State, StateKind, StateRow, Stream, Table, Tone, Width,
};
use crate::facts::{PageCall, Rest};
use crate::limits::{CELL, COLUMNS, DETAIL, LABEL, LINE, LINES, ROWS, TITLE};
use crate::opens::{CallOrigin, Opens, Spot, file_to_open, name_and_folder, path_in};
use crate::parts::{
    Made, Maker, Members, Strange, code, cut_off, detail, header, record, source, split,
};
use crate::seen;
use crate::template::Side;

/// The page that the maker's tree says. Whatever is strange in it makes it the plain one.
pub(crate) fn page(tree: &Tree, call: &PageCall, before: Option<&PageCard>) -> Page {
    if let [TreeNode::Component { name, props, .. }] = tree.blocks.as_slice()
        && name.as_str() == "AppPage"
    {
        let id = Members(props).word("id").ok().flatten();
        let opens = id.and_then(|id| call.can_open.of(id));
        return opens.map_or(Page::Plain, Page::Goes);
    }
    let mut maker = Maker::new(Side::Page, &call.can_open, call.title.as_deref());
    maker.origin = origin(call);
    // Other tools give back a piece of a file, or only a name.
    maker.finds_whole_lines =
        (call.tool.as_ref()).is_some_and(|tool| unqualified(&tool.tool) == "grep");
    maker.empty = match call.rest {
        Rest::Comes => Holds::Comes,
        // The call goes on, and what it's for can still be written.
        _ if !call.call.is_over() => Holds::Comes,
        Rest::Unread => Holds::Parts,
        Rest::Nothing => Holds::NotKept,
    };
    match maker.blocks(&tree.blocks, None) {
        Ok(()) if !maker.parts.is_empty() => {
            let mut parts = maker.parts;
            crate::written::finish(&mut parts, call.words.as_ref(), before);
            Page::Card(PageCard { parts }.into())
        }
        _ => Page::Plain,
    }
}

/// Where the files of this call are. What was kept for its page says it first, and the record only what that leaves out.
fn origin(call: &PageCall) -> CallOrigin<'_> {
    let kept = [call.detail.as_deref(), call.call.record.as_deref()];
    let word = |name: &str| {
        let mut words = (kept.iter().flatten()).filter_map(|kept| kept.get(name)?.as_str());
        words.find(|word| !word.is_empty())
    };
    CallOrigin {
        root: word("root"),
        computer: word("root_computer"),
    }
}

/// A line of a file with so many letters may have been cut by a service that doesn't say so yet.
const MAY_BE_CUT: usize = 450;

/// The line as it stands in its file, if the page has all of it.
fn whole_line(members: Members) -> Made<Option<String>> {
    let text = members.text("text")?.ok_or(Strange)?;
    let is_long = text.chars().nth(MAY_BE_CUT - 1).is_some();
    let may_be_cut = is_long && (text.starts_with('…') || text.ends_with('…'));
    Ok((!members.is("cut")? && !may_be_cut).then_some(text))
}

impl Maker<'_> {
    /// What this value leads to. A file opens at the place that is named with it.
    fn opens(&self, open: Option<&str>, spot: Option<Spot>) -> Option<Opens> {
        let open = open?;
        match file_to_open(open, self.origin, &self.can_open.files) {
            Some(file) => Some(Opens::File { file, spot }),
            None => self.can_open.of(open),
        }
    }

    pub(crate) fn of_a_page(
        &mut self,
        name: &str,
        members: Members,
        children: &[TreeNode],
        inside: Option<u32>,
        width: Width,
    ) -> Made<()> {
        let shows = match name {
            "ToolHeader" => {
                let place = u32::try_from(self.parts.len()).map_err(|_| Strange)?;
                self.put(inside, width, Shows::Header(header(members)?));
                return self.blocks(children, Some(place));
            }
            "Callout" => {
                let place = u32::try_from(self.parts.len()).map_err(|_| Strange)?;
                let text = members.text("description")?.unwrap_or_default();
                let callout = Shows::Callout {
                    tone: members.tone(Tone::Info)?,
                    title: members.line("title", TITLE)?,
                    text: seen::lines(&text, 10 * DETAIL),
                };
                self.put(inside, width, callout);
                return self.blocks(children, Some(place));
            }
            "ShellOutput" => {
                let task = members.line("task", TITLE)?;
                let task = Some(task).filter(|task| !task.is_empty());
                let place = u32::try_from(self.parts.len()).map_err(|_| Strange)?;
                self.put(inside, width, Shows::Printing { task });
                return self.blocks(children, Some(place));
            }
            "CardHeader" => Shows::Title {
                title: members.line("title", TITLE)?,
                detail: detail(members, "subtitle")?,
            },
            "CodeBlock" => {
                let text = members.text("codeString")?.ok_or(Strange)?;
                code(&text, members.word("language")?)
            }
            "FileContent" => {
                let path = members.line("path", TITLE)?;
                let text = members.text("text")?.ok_or(Strange)?;
                let most = members.count("maxLines")?;
                let most = most.and_then(|most| usize::try_from(most).ok());
                let most = most.unwrap_or(LINES).clamp(1, LINES);
                Shows::Source(source(&text, SourceKind::File { path }, most))
            }
            "Fold" => {
                let text = members.text("text")?.ok_or(Strange)?;
                let kind = if members.is("markdown")? {
                    SourceKind::Markdown
                } else {
                    SourceKind::Plain
                };
                let mut source = source(&text, kind, LINES);
                source.folds = true;
                Shows::Source(source)
            }
            "Hint" => {
                let text = members.text("text")?.unwrap_or_default();
                Shows::Hint(seen::lines(&text, 10 * DETAIL))
            }
            "State" => match state(members)? {
                Some(state) => Shows::State(state),
                None => return Ok(()),
            },
            "Facts" => Shows::Facts {
                facts: self.facts(children)?,
            },
            "Rows" => {
                let mut rows = Vec::new();
                for row in members.list("rows")? {
                    rows.push(self.state_row(record(row)?)?);
                }
                let left_out = cut_off(&mut rows, ROWS);
                Shows::Rows { rows, left_out }
            }
            "Parties" => {
                let to = members.list("to")?.iter().map(|to| match to {
                    TreeValue::String(id) => Ok(seen::line(id.as_str(), LABEL)),
                    _ => Err(Strange),
                });
                Shows::Parties {
                    from: members.line("from", LABEL)?,
                    to: to.collect::<Made<_>>()?,
                    room: members.line("room", TITLE)?,
                    note: detail(members, "note")?,
                }
            }
            "Table" => Shows::Table(table(members)?),
            "List" => {
                if members.get("more").is_some() {
                    return Err(Strange);
                }
                let mut items = Vec::new();
                for child in children {
                    items.push(item(child)?);
                }
                let empty = members.line("empty", TITLE)?;
                let left_out = cut_off(&mut items, ROWS);
                Shows::Items {
                    items,
                    left_out,
                    empty: if empty.is_empty() {
                        "Nothing to show".into()
                    } else {
                        empty
                    },
                }
            }
            "Output" => Shows::Output(output(members)?),
            "FileLines" => Shows::Lines(file_lines(members)?),
            "SparseLines" => {
                let mut lines = Vec::new();
                for line in members.list("lines")? {
                    lines.push(found_line(record(line)?)?);
                }
                Shows::Lines(Lines {
                    path: members.line("path", TITLE)?,
                    left_out: cut_off(&mut lines, LINES),
                    lines,
                    sparse: true,
                    total: None,
                })
            }
            "Matches" => Shows::Matches(self.matches(members)?),
            "Diff" => {
                let file = FileChange {
                    path: members.line("path", TITLE)?,
                    was: String::new(),
                    how: How::Changed,
                    added: 0,
                    removed: 0,
                    places: places(members)?,
                };
                Shows::Changes(changes(vec![file]))
            }
            "FileChanges" => {
                let mut files = Vec::new();
                for file in members.list("files")? {
                    files.push(changed_file(record(file)?)?);
                }
                Shows::Changes(changes(files))
            }
            "Picture" => Shows::Picture {
                name: members.line("media", TITLE)?,
            },
            _ => return Err(Strange),
        };
        // A part that has nothing to say would only be a gap.
        if !says_nothing(&shows) {
            self.put(inside, width, shows);
        }
        Ok(())
    }

    fn facts(&self, children: &[TreeNode]) -> Made<Vec<Fact>> {
        let mut facts = Vec::new();
        for child in children {
            let TreeNode::Component { name, props, .. } = child else {
                return Err(Strange);
            };
            if name.as_str() != "Fact" {
                return Err(Strange);
            }
            let members = Members(props);
            let label = members.line("label", LABEL)?;
            let detail = members.line("detail", CELL)?;
            // The library decides which facts are left out and how a number is written, so that all apps say the same.
            let fact = PageFact {
                value: value(members.get("value"))?,
                unit: members.word("unit")?.map(str::to_owned),
                detail: Some(detail.clone()).filter(|detail| !detail.is_empty()),
            };
            let text = format_page_fact(&fact, self.title);
            if let Some(text) = text.filter(|_| !label.is_empty()) {
                let text = seen::lines(&text, 10 * DETAIL);
                facts.push(Fact {
                    label,
                    text,
                    detail,
                });
            }
        }
        Ok(facts)
    }

    fn state_row(&self, members: Members) -> Made<StateRow> {
        let state = match members.get("state") {
            Some(its) => state(record(its)?)?,
            None => None,
        };
        let open = members.word("open")?;
        let line = members.count("line")?.filter(|line| *line > 0);
        let mut label = members.line("label", TITLE)?;
        let mut detail = detail(members, "detail")?;
        // The row of a file is called by the path. That of something in the file has a name of its own.
        let path = path_in(open).filter(|_| line.is_none() && detail.is_empty());
        let is_file = path.is_some() && path == members.text("label")?.as_deref();
        if let Some(path) = path.filter(|_| is_file) {
            (label, detail) = name_and_folder(path, self.origin.root);
        }
        Ok(StateRow {
            label,
            detail,
            state,
            // Words that lead to what the app can't open stay, and lead nowhere.
            opens: self.opens(open, line.map(|line| Spot { line, found: None })),
            is_file,
        })
    }

    fn matches(&self, members: Members) -> Made<Matches> {
        let mut groups = Vec::new();
        let (mut held, mut left_out) = (0, 0);
        for group in members.list("groups")? {
            let group = record(group)?;
            let open = group.word("open")?;
            let title = group.text("title")?.ok_or(Strange)?;
            let opens = self.opens(open, None);
            let is_a_file = matches!(opens, Some(Opens::File { .. }));
            let mut lines = Vec::new();
            for line in group.list("lines")? {
                let members = record(line)?;
                let mut line = found_line(members)?;
                if let Some(number) = line.number.filter(|number| is_a_file && *number > 0) {
                    let found = if self.finds_whole_lines {
                        whole_line(members)?
                    } else {
                        None
                    };
                    line.spot = Some(Spot {
                        line: number,
                        found,
                    });
                }
                lines.push(line);
            }
            let found = u32::try_from(lines.len()).unwrap_or(u32::MAX);
            let first = lines.iter().find_map(|line| line.spot.clone());
            left_out += cut_off(&mut lines, LINES - held);
            held += lines.len();
            let mut group = MatchGroup {
                title: seen::line_cut_in_the_middle(&title, TITLE),
                detail: detail(group, "subtitle")?,
                opens: match opens {
                    Some(Opens::File { file, .. }) => Some(Opens::File { file, spot: first }),
                    opens => opens,
                },
                file: None,
                lines,
            };
            if let Some(path) = path_in(open).filter(|path| *path == title) {
                let (name, folder) = name_and_folder(path, self.origin.root);
                group.title = name;
                group.file = Some(InFile {
                    folder,
                    lines: found,
                });
            }
            groups.push(group);
        }
        Ok(Matches {
            groups,
            shown: members.count("shown")?,
            total: members.count("total")?,
            left_out,
        })
    }
}

fn says_nothing(shows: &Shows) -> bool {
    match shows {
        Shows::Title { title, detail } => title.is_empty() && detail.is_empty(),
        Shows::Hint(text) => text.trim().is_empty(),
        Shows::Facts { facts } => facts.is_empty(),
        Shows::Rows { rows, .. } => rows.is_empty(),
        Shows::Matches(matches) => matches.groups.is_empty(),
        Shows::Changes(changes) => changes
            .files
            .iter()
            .all(|file| file.places.is_empty() && file.path.is_empty()),
        Shows::Source(source) => {
            source.text.is_empty() && !matches!(source.kind, SourceKind::File { .. })
        }
        Shows::Picture { name } => name.is_empty(),
        _ => false,
    }
}

/// A value of the tree as JSON, for the library's own words about facts.
fn value(value: Option<&TreeValue>) -> Made<Value> {
    Ok(match value {
        None | Some(TreeValue::Null) => Value::Null,
        Some(TreeValue::Boolean(is)) => json!(is),
        Some(TreeValue::Number(number)) => json!({ "number": number.to_string() }),
        Some(TreeValue::String(text)) => json!(text.as_str()),
        Some(TreeValue::List(list)) => {
            let list = list.iter().map(|one| match one {
                TreeValue::String(text) => Ok(json!(text.as_str())),
                _ => Err(Strange),
            });
            list.collect::<Made<_>>()?
        }
        Some(_) => return Err(Strange),
    })
}

/// A number as a person reads it, with its thousands apart.
fn number_words(number: &TreeValue) -> Made<String> {
    let fact = PageFact {
        value: value(Some(number))?,
        ..PageFact::default()
    };
    format_page_fact(&fact, None).ok_or(Strange)
}

fn state(members: Members) -> Made<Option<State>> {
    let text = members.text("text")?.unwrap_or_default();
    let text = seen::lines(text.trim(), DETAIL);
    let kind = match members.word("kind")? {
        Some("running") => StateKind::Runs,
        Some("ended") => StateKind::Ended,
        Some("accepted") => StateKind::Accepted,
        Some("failed") => StateKind::Failed,
        // The library's catalog wants a kind that an app doesn't know drawn without a mark: its words say it all.
        _ => StateKind::Info,
    };
    let delivery = members.is("delivery")?;
    Ok((!text.is_empty()).then_some(State {
        kind,
        text,
        delivery,
    }))
}

fn item(node: &TreeNode) -> Made<Item> {
    let TreeNode::Component { name, props, .. } = node else {
        return Err(Strange);
    };
    if name.as_str() != "ListItem" {
        return Err(Strange);
    }
    let members = Members(props);
    let tone = members.word("tone")?;
    Ok(Item {
        title: members.line("title", TITLE)?,
        detail: members.line("subtitle", TITLE)?,
        end: members.line("trailing", LABEL)?,
        tone: tone.map(|_| members.tone(Tone::Plain)).transpose()?,
    })
}

fn table(members: Members) -> Made<Table> {
    if members.get("more").is_some() {
        return Err(Strange);
    }
    let columns = members.list("columns")?;
    if let Some(TreeValue::Node(_)) = columns.first() {
        return table_of_columns(columns);
    }
    let rows = members.list("data")?;
    // The keys of the records, and what stands above them.
    let mut names: Vec<(String, String)> = Vec::new();
    for column in columns {
        names.push(match column {
            TreeValue::String(key) => (key.as_str().into(), key.as_str().into()),
            column => {
                let column = record(column)?;
                let key = column.text("key")?.ok_or(Strange)?;
                (key.clone(), column.text("label")?.unwrap_or(key))
            }
        });
    }
    if let (true, Some(first)) = (names.is_empty(), rows.first()) {
        let first = record(first)?.0.iter().take(COLUMNS);
        names = first
            .map(|(key, _)| (key.as_str().into(), key.as_str().into()))
            .collect();
    }
    let mut made = Table {
        columns: Vec::new(),
        rows: Vec::new(),
        left_out: u32::try_from(rows.len().saturating_sub(ROWS)).unwrap_or(u32::MAX),
    };
    for row in rows.iter().take(ROWS) {
        let row = record(row)?;
        let cells = names.iter().map(|(key, _)| cell(row.get(key)));
        made.rows.push(cells.collect::<Made<_>>()?);
    }
    made.columns = (names.iter())
        .map(|(key, label)| {
            let mut values = (rows.iter()).filter_map(|row| record(row).ok()?.get(key));
            let first = values.next();
            Column {
                label: seen::line(label, CELL),
                numbers: matches!(first, Some(TreeValue::Number(_))),
            }
        })
        .collect();
    is_a_table(made)
}

fn is_a_table(table: Table) -> Made<Table> {
    let columns = table.columns.len();
    if (1..=COLUMNS).contains(&columns) {
        Ok(table)
    } else {
        Err(Strange)
    }
}

fn table_of_columns(columns: &[TreeValue]) -> Made<Table> {
    let mut made = Vec::new();
    let mut data = Vec::new();
    for column in columns {
        let TreeValue::Node(node) = column else {
            return Err(Strange);
        };
        let TreeNode::Component { name, props, .. } = &**node else {
            return Err(Strange);
        };
        if name.as_str() != "Col" {
            return Err(Strange);
        }
        let members = Members(props);
        made.push(Column {
            label: members.line("label", CELL)?,
            numbers: members.word("type")? == Some("number"),
        });
        data.push(members.list("data")?);
    }
    let rows = data.iter().map(|column| column.len()).max().unwrap_or(0);
    let mut cells = Vec::new();
    for nth in 0..rows.min(ROWS) {
        let row = data.iter().map(|column| cell(column.get(nth)));
        cells.push(row.collect::<Made<_>>()?);
    }
    is_a_table(Table {
        columns: made,
        rows: cells,
        left_out: u32::try_from(rows.saturating_sub(ROWS)).unwrap_or(u32::MAX),
    })
}

fn cell(value: Option<&TreeValue>) -> Made<Vec<Piece>> {
    let text = match value {
        None | Some(TreeValue::Null) => return Ok(Vec::new()),
        Some(TreeValue::String(text)) => seen::line(text.as_str(), CELL),
        Some(number @ TreeValue::Number(_)) => number_words(number)?,
        Some(TreeValue::Boolean(is)) => is.to_string(),
        Some(TreeValue::List(_) | TreeValue::Record(_)) => "…".into(),
        Some(_) => return Err(Strange),
    };
    let look = crate::card::Look::default();
    Ok(vec![Piece::Words { text, look }])
}

fn output(members: Members) -> Made<Output> {
    let mut streams = Vec::new();
    for stream in members.list("streams")? {
        let stream = record(stream)?;
        let text = |name: &str| -> Made<Option<String>> {
            let text = stream.text(name)?;
            Ok(text.map(|text| source(&text, SourceKind::Code { language: None }, LINES).text))
        };
        streams.push(Stream {
            errors: match stream.word("name")? {
                Some("out") => false,
                Some("err") => true,
                _ => return Err(Strange),
            },
            start: text("start")?.unwrap_or_default(),
            end: text("end")?,
            missing_lines: stream.count("omittedLines")?,
            missing_bytes: stream.count("omittedBytes")?,
        });
    }
    Ok(Output {
        streams,
        lines: members.count("lines")?,
        bytes: members.count("bytes")?,
        exit: members.number("exitCode")?,
        runs: members.is("running")?,
    })
}

fn file_lines(members: Members) -> Made<Lines> {
    let first = members.count("start")?.ok_or(Strange)?;
    let text = members.text("text")?.ok_or(Strange)?;
    let all = split(&text).count();
    let lines = (0..).zip(split(&text).take(LINES)).map(|(nth, line)| {
        let (text, marks) = seen::marked(line, &[]);
        NumberedLine {
            number: first.checked_add(nth),
            text,
            marks,
            spot: None,
        }
    });
    Ok(Lines {
        path: members.line("path", TITLE)?,
        lines: lines.collect(),
        sparse: false,
        total: members.count("total")?,
        left_out: u32::try_from(all.saturating_sub(LINES)).unwrap_or(u32::MAX),
    })
}

/// A line that a search or an outline has found. What is marked is told in bytes.
fn found_line(members: Members) -> Made<NumberedLine> {
    let text = members.text("text")?.ok_or(Strange)?;
    let mut marks = Vec::new();
    // What was found by its meaning alone has no words that match.
    if members.word("how")? != Some("meaning") {
        for span in members.list("spans")? {
            marks.extend(range(record(span)?)?);
        }
    }
    let (text, marks) = seen::marked(&text, &marks);
    Ok(NumberedLine {
        number: members.count("n")?,
        text,
        marks,
        spot: None,
    })
}

fn range(members: Members) -> Made<Option<(usize, usize)>> {
    let end = |name: &str| -> Made<Option<usize>> {
        Ok(members
            .count(name)?
            .and_then(|end| usize::try_from(end).ok()))
    };
    Ok(end("start")?.zip(end("end")?))
}

fn changed_file(members: Members) -> Made<FileChange> {
    Ok(FileChange {
        path: seen::line_cut_in_the_middle(&members.text("path")?.ok_or(Strange)?, TITLE),
        was: members.line("from", TITLE)?,
        how: match members.word("change")? {
            None | Some("edit") => How::Changed,
            Some("new") => How::New,
            Some("delete") => How::Deleted,
            Some("move") => How::Moved,
            Some(_) => return Err(Strange),
        },
        added: 0,
        removed: 0,
        places: places(members)?,
    })
}

fn places(members: Members) -> Made<Vec<ChangedPlace>> {
    let mut places = Vec::new();
    for hunk in members.list("hunks")? {
        let hunk = record(hunk)?;
        let start = |name: &str| -> Made<Option<u32>> {
            Ok(hunk.count(name)?.and_then(|line| u32::try_from(line).ok()))
        };
        // One number alone would stand beside the wrong lines after the first change.
        let mut numbers = start("oldStart")?.zip(start("newStart")?);
        let mut lines = Vec::new();
        for line in hunk.list("lines")? {
            lines.push(changed_line(record(line)?, &mut numbers)?);
        }
        places.push(ChangedPlace {
            title: hunk.line("title", TITLE)?,
            lines,
        });
    }
    Ok(places)
}

fn changed_line(members: Members, numbers: &mut Option<(u32, u32)>) -> Made<ChangedLine> {
    let kind = match members.word("kind")? {
        Some("context") => LineKind::Same,
        Some("add") => LineKind::New,
        Some("delete") => LineKind::Gone,
        // The library's catalog wants a line of an unknown kind drawn as a plain one.
        _ => LineKind::Plain,
    };
    let (is_old, is_new) = match kind {
        LineKind::Same => (true, true),
        LineKind::New => (false, true),
        LineKind::Gone => (true, false),
        LineKind::Plain => (false, false),
    };
    let old = numbers.map(|(old, _)| old).filter(|_| is_old);
    let new = numbers.map(|(_, new)| new).filter(|_| is_new);
    *numbers = numbers.and_then(|(old, new)| {
        let old = old.checked_add(is_old.into())?;
        Some((old, new.checked_add(is_new.into())?))
    });
    let text = members.text("text")?.unwrap_or_default();
    // What is marked is told in whole signs here.
    let byte = |sign: usize| -> Option<usize> {
        let mut places = text.char_indices().map(|(at, _)| at).chain([text.len()]);
        places.nth(sign)
    };
    let mut marks = Vec::new();
    for mark in members.list("marks")? {
        let mark = range(record(mark)?)?;
        marks.extend(mark.and_then(|(from, to)| byte(from).zip(byte(to))));
    }
    let (text, marks) = seen::marked(&text, &marks);
    debug_assert!(text.chars().count() <= 10 * LINE);
    Ok(ChangedLine {
        kind,
        old,
        new,
        text,
        marks,
    })
}

/// Counts the lines of each file, and leaves the first ones of all files together.
fn changes(mut files: Vec<FileChange>) -> Changes {
    let (mut held, mut left_out) = (0, 0);
    for file in &mut files {
        let lines = file.places.iter().flat_map(|place| &place.lines);
        for line in lines {
            file.added += u32::from(line.kind == LineKind::New);
            file.removed += u32::from(line.kind == LineKind::Gone);
        }
        for place in &mut file.places {
            left_out += cut_off(&mut place.lines, LINES - held);
            held += place.lines.len();
        }
        file.places.retain(|place| !place.lines.is_empty());
    }
    Changes { files, left_out }
}
