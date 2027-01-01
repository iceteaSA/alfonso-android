//! Pages that name files: what a tap opens, and what it says of the line.

use std::sync::Arc;

use phone_display::*;
use serde_json::{Value, json};

use crate::iphone::PIN;
use crate::phone::{Phone, chat};
use crate::stranger::page_call;
use crate::support::{command, recorded, template, view};

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
/// The computer of all samples that name one.
const HERE: &str = "0123456789abcdef0123456789abcdef";

fn sample(name: &str) -> Value {
    let text = std::fs::read(format!("{FOLDER}/{name}.json")).expect(name);
    serde_json::from_slice(&text).unwrap()
}

/// The template of the page of this tool, as its makers have exported it.
fn template_of(tool: &str) -> String {
    let folder = format!("{FOLDER}/file-pages-v1/tool-views-check");
    let mut all = Vec::new();
    for file in std::fs::read_dir(folder).unwrap() {
        let made: Value =
            serde_json::from_slice(&std::fs::read(file.unwrap().path()).unwrap()).unwrap();
        let its = &made["view"];
        if its["tool"]["name"] == tool {
            all.push(
                its["template"]["page"]["source"]
                    .as_str()
                    .unwrap()
                    .to_owned(),
            );
        }
    }
    // Several versions of a tool can be there. What they do with files is the same.
    all.sort();
    all.pop().expect(tool)
}

fn reader(computer: &str) -> FileReader {
    FileReader {
        computer: Some(computer.into()),
        answers: true,
        offers: true,
    }
}

/// The page that this template makes of a recorded call.
fn page_of(source: &str, sample: &Value, reader: FileReader) -> Page {
    let page = template("tool_page", source);
    let views = [(PIN.to_owned(), view(1, None, Some(&page.0)))].into();
    let mut phone = Phone::with(views, [page].into());
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    let mut call = page_call(json!({}));
    call.call = Arc::new(recorded(
        command(sample["input"].clone()),
        sample["record"].clone(),
    ));
    call.detail = Some(Arc::new(sample["detail"].clone()));
    call.output = sample["output"].as_str().map(Into::into);
    call.can_open = Arc::new(CanOpen {
        files: reader,
        ..CanOpen::default()
    });
    call.tool = Some(Arc::new(ToolCall {
        tool: sample["tool"].as_str().unwrap().to_owned(),
        ..ToolCall::default()
    }));
    phone.event(Event::Page(chat(), Some(call.into())));
    phone.comes_to_rest();
    phone.screen().page.clone().expect("a page")
}

fn page(name: &str, reader: FileReader) -> Vec<Shows> {
    let sample = sample(name);
    let source = template_of(sample["tool"].as_str().unwrap());
    match page_of(&source, &sample, reader) {
        Page::Card(card) => card.parts.iter().map(|part| part.shows.clone()).collect(),
        other => panic!("{other:?} for {name}"),
    }
}

fn spot(spot: Option<&Spot>) -> String {
    match spot {
        None => String::new(),
        Some(Spot { line, found: None }) => format!(" at {line}"),
        Some(Spot {
            line,
            found: Some(found),
        }) => format!(" at {line}, where {found:?} was"),
    }
}

/// Everything on the page that is about a file, and what a tap on it opens.
fn files_on(name: &str, reader: FileReader) -> String {
    let opens = |opens: Option<&Opens>| match opens {
        None => "-".to_owned(),
        Some(Opens::File { file, spot: at }) => {
            assert_eq!(file.computer, HERE);
            format!("{}{}", file.path, spot(at.as_ref()))
        }
        Some(other) => panic!("{other:?}"),
    };
    let mut out = Vec::new();
    for shows in page(name, reader) {
        match shows {
            Shows::Rows { rows, .. } => {
                for row in rows {
                    let sort = if row.is_file { "file" } else { "row" };
                    out.push(format!(
                        "{sort} {:?} in {:?} > {}",
                        row.label,
                        row.detail,
                        opens(row.opens.as_ref())
                    ));
                }
            }
            Shows::Matches(matches) => {
                for group in matches.groups {
                    let file = group.file.expect("a file");
                    out.push(format!(
                        "found {:?} in {:?}, {} > {}",
                        group.title,
                        file.folder,
                        file.lines,
                        opens(group.opens.as_ref())
                    ));
                    for line in group.lines {
                        let number = line.number.unwrap();
                        out.push(format!("  {number} >{}", spot(line.spot.as_ref())));
                    }
                }
            }
            _ => {}
        }
    }
    out.join("\n")
}

fn is_same(name: &str, expected: &str) {
    let made = files_on(name, reader(HERE));
    let expected: Vec<&str> = expected.trim().lines().map(str::trim).collect();
    let lines: Vec<&str> = made.lines().map(str::trim).collect();
    assert_eq!(lines, expected, "{name}\n{made}\n");
}

#[test]
fn each_found_line_opens_its_file_at_that_line() {
    is_same(
        "file-pages-v1/grep",
        r#"
        found "display.rs" in "src", 3 > /sample/marsh-survey/src/display.rs at 1, where "fn publish() {}" was
        1 > at 1, where "fn publish() {}" was
        2 > at 2, where "fn emit() {}" was
        3 > at 3, where "fn retire() {}" was
        "#,
    );
    is_same(
        "file-pages-v1/grep-three-files",
        r#"
        found "cypress.txt" in "field-notes", 1 > /sample/marsh-survey/field-notes/cypress.txt at 1, where "waterline near the footpath" was
        1 > at 1, where "waterline near the footpath" was
        found "alder.txt" in "field-notes", 1 > /sample/marsh-survey/field-notes/alder.txt at 1, where "waterline near the footpath" was
        1 > at 1, where "waterline near the footpath" was
        found "birch.txt" in "field-notes", 1 > /sample/marsh-survey/field-notes/birch.txt at 1, where "waterline near the footpath" was
        1 > at 1, where "waterline near the footpath" was
        "#,
    );
    is_same(
        "file-pages-v1/grep-cut-detail",
        r#"
        found "alder.txt" in "flood-log", 1 > /sample/marsh-survey/flood-log/alder.txt at 1, where "waterline near the footpath" was
        1 > at 1, where "waterline near the footpath" was
        "#,
    );
    // What a search gives back is a piece of the file and not the line.
    is_same(
        "file-pages-v1/search",
        r#"
        found "display.rs" in "src", 1 > /sample/marsh-survey/src/display.rs at 3
        3 > at 3
        "#,
    );
}

/// The template that the service has today doesn't hand the member on, so this one does.
#[test]
fn a_line_that_is_cut_is_opened_and_not_compared() {
    let sample = sample("file-pages-invented/grep-cut-line");
    let made = page_of(
        "<Matches groups={Each(view.detail.files, \"file\", {title: file.path, open: \"file:\" + file.path, \
         lines: Each(file.hits, \"hit\", {n: hit.line, text: hit.text, cut: hit.cut})})} />",
        &sample,
        reader(HERE),
    );
    let Page::Card(card) = made else {
        panic!("{made:?}");
    };
    let [
        Part {
            shows: Shows::Matches(matches),
            ..
        },
    ] = &card.parts[..]
    else {
        panic!("{card:?}");
    };
    let lines = matches.groups[0].lines.iter();
    let compared: Vec<_> = lines
        .map(|line| {
            let spot = line.spot.as_ref().expect("each line opens the file");
            (spot.line, spot.found.as_deref())
        })
        .collect();
    assert_eq!(
        compared,
        [
            (3, Some("let tide = 4;")),
            (9, None),
            (12, None),
            (20, None),
            (21, Some("tide.wait…")),
        ]
    );
}

#[test]
fn a_file_has_a_button_and_a_symbol_opens_its_line() {
    is_same(
        "file-pages-v1/outline",
        r#"
        row "  fn publish() {}" in "1" > /sample/marsh-survey/src/display.rs at 1
        row "  fn emit() {}" in "2" > /sample/marsh-survey/src/display.rs at 2
        row "  fn retire() {}" in "3" > /sample/marsh-survey/src/display.rs at 3
        "#,
    );
    is_same(
        "file-pages-v1/zoom",
        r#"
        file "display.rs" in "src" > /sample/marsh-survey/src/display.rs
        row "retire" in "" > /sample/marsh-survey/src/display.rs at 3
        "#,
    );
    is_same(
        "file-pages-v1/outline-folder",
        r#"
        file "display.rs" in "src" > /sample/marsh-survey/src/display.rs
        file "notes.txt" in "src" > /sample/marsh-survey/src/notes.txt
        "#,
    );
    for (name, file) in [
        ("glob", "display.rs"),
        ("edit", "sample.txt"),
        ("write", "new.txt"),
        ("apply_patch", "sample.txt"),
    ] {
        is_same(
            &format!("file-pages-v1/{name}"),
            &format!("file {file:?} in \"src\" > /sample/marsh-survey/src/{file}"),
        );
    }
    is_same(
        "file-pages-v1/read-outside-project",
        r#"file "field note # %:copy.txt" in "/sample/shared" > /sample/shared/field note # %:copy.txt"#,
    );
    // Nobody knows on which computer it was read.
    is_same("file-pages-v1/read", r#"file "display.rs" in "src" > -"#);
}

/// The names stay as they are, so nothing on the page moves when a computer goes away and comes back.
#[test]
fn a_file_that_cant_be_read_now_is_only_named() {
    let others = [
        reader("fedcba9876543210fedcba9876543210"),
        FileReader {
            answers: false,
            ..reader(HERE)
        },
        FileReader {
            offers: false,
            ..reader(HERE)
        },
        FileReader::default(),
    ];
    let mut files = 0;
    for entry in std::fs::read_dir(format!("{FOLDER}/file-pages-v1")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let Some(name) = name.strip_suffix(".json") else {
            continue;
        };
        let name = format!("file-pages-v1/{name}");
        let named = |page: String| -> Vec<String> {
            let lines = page
                .lines()
                .map(|line| line.split(" >").next().unwrap().to_owned());
            lines.collect()
        };
        let whole = named(files_on(&name, reader(HERE)));
        for other in &others {
            let page = files_on(&name, other.clone());
            assert!(!page.contains("/sample/marsh-survey"), "{name}: {page}");
            assert!(!page.contains(" at "), "{name}: {page}");
            assert_eq!(named(page), whole, "{name}");
        }
        files += 1;
    }
    assert_eq!(files, 13);
}
