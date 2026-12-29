//! The sample calls of the shared crate, one for each tool that it knows, and what our page of each shows. All of it's written into
//! `fixtures/pages-of-the-tools.txt`, so that a person can read it.
//!
//! `PHONE_DISPLAY_WRITES=1 cargo test -p phone-display pages_of_the_tools` writes that file anew.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

use alfonso_chat::Language;
use alfonso_chat::rows::tools::{AskTo, row};
use occipital_call_view::{Shown, Text};
use serde_json::{Value, json};

use crate::card::{Copies, NumberedLine, PageCard, Part, Shows, Source, SourceKind};
use crate::facts::{Call, End, Media, PageCall, Rest, ToolCall};
use crate::limits::{TOOL_LINES, TOOL_PARTS, TOOL_TEXT};
use crate::opens::{CanOpen, Opens, Works};
use crate::tool::{Drawn, is_drawn_here, page, shown};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
const FINCH: &str = "agent_f1f1f1f1f1f1f1f1";
const WREN: &str = "agent_a1a1a1a1a1a1a1a1";

/// A call as the chat would tell it.
fn call(tool: &str, arguments: &str, output: Option<&str>) -> PageCall {
    PageCall {
        name: "call".into(),
        pin: None,
        call: Arc::new(Call {
            input: serde_json::from_str(arguments).ok().map(Arc::new),
            end: Some(End::Answered { failed: false }),
            began: Some(1_796_401_560_000),
            ended: Some(1_796_401_561_200),
            output_bytes: output.map(|output| output.len() as u64),
            ..Call::default()
        }),
        output: output.map(Arc::from),
        detail: None,
        live: None,
        media: Vec::new(),
        reads: BTreeMap::new(),
        title: Some(tool.into()),
        zone: "UTC".into(),
        words: None,
        can_open: Arc::new(CanOpen {
            fonsos: [FINCH.to_owned(), WREN.to_owned()].into(),
            works: Works::new(Arc::new(["wi_1234567890abcdef".to_owned()].into())),
            ..CanOpen::default()
        }),
        rest: Rest::Nothing,
        tool: Some(Arc::new(ToolCall {
            tool: tool.into(),
            arguments: Some(arguments.into()),
            fonso: (FINCH.into(), "FINCH".into()),
            names: Arc::new([(WREN.to_owned(), "WREN".to_owned())].into()),
            ..ToolCall::default()
        })),
    }
}

const NOW: i64 = 1_796_401_800_000;

/// The same of a sample, as our app hears it.
fn call_of(sample: &Value) -> PageCall {
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let object = |name: &str| {
        sample[name]
            .is_object()
            .then(|| Arc::new(sample[name].clone()))
    };
    let arguments = text(&sample["input"]["text"]);
    let tool = sample["tool"].as_str().unwrap();
    let output = sample["output"]["text"].as_str();
    let mut made = call(tool, arguments.as_deref().unwrap_or("{}"), output);
    let status = text(&sample["status"]);
    let runs = sample["runs"] == true;
    let failed = status.as_deref().is_some_and(|word| word != "completed");
    let its = Arc::make_mut(&mut made.call);
    its.runs = runs;
    its.end = (status.is_some()).then_some(End::Answered { failed });
    its.began = sample["startedAtMs"].as_i64();
    its.ended = sample["finishedAtMs"].as_i64();
    its.record = object("record");
    its.completion = object("completion");
    made.detail = object("detail");
    let media = sample["media"].as_array().into_iter().flatten();
    made.media = media
        .map(|file| Media {
            id: text(&file["sha256"]).unwrap(),
            mime: text(&file["mime"]).unwrap(),
            bytes: file["bytes"].as_u64(),
            size: Some((
                file["width"].as_u64().unwrap() as u32,
                file["height"].as_u64().unwrap() as u32,
            )),
        })
        .collect();
    let input = arguments
        .as_deref()
        .and_then(|text| serde_json::from_str(text).ok());
    let row = row(
        tool,
        &input.unwrap_or_default(),
        &AskTo::Person,
        &|_| None,
        Language::English,
    );
    let its = Arc::make_mut(made.tool.as_mut().unwrap());
    its.head = (row.title, row.subtitle);
    its.arguments = arguments.map(Arc::from);
    its.is_cut = sample["input"]["shortened"] == true;
    its.comes = sample["readingWhole"] == true;
    its.status = status;
    its.minutes_east = (60, 60);
    made
}

/// The samples by their names, each with what the crate answers.
fn samples() -> BTreeMap<String, Value> {
    let folder = PathBuf::from(FIXTURES).join("occipital-call-view");
    let mut all = BTreeMap::new();
    for (folder, before) in [(folder.clone(), ""), (folder.join("more"), "more/")] {
        for file in std::fs::read_dir(folder).unwrap() {
            let file = file.unwrap().path();
            if file.extension().is_some_and(|ending| ending == "json") {
                let name = file.file_stem().unwrap().to_str().unwrap();
                let sample = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
                all.insert(format!("{before}{name}"), sample);
            }
        }
    }
    all
}

/* ----------------------------------------------------- written out for a person */

fn indented(text: &str) -> String {
    let lines = text.split('\n').map(|line| format!("    {line}\n"));
    lines.collect()
}

fn numbered(lines: &[NumberedLine]) -> String {
    let lines = lines.iter().map(|line| {
        let units: Vec<u16> = line.text.encode_utf16().collect();
        let marks = line.marks.iter().map(|(from, to)| {
            let marked = String::from_utf16_lossy(&units[*from as usize..*to as usize]);
            format!("   «{marked}»")
        });
        let marks: String = marks.collect();
        let number = line
            .number
            .map_or_else(|| "–".to_owned(), |number| number.to_string());
        format!("    {number:>4} {}{marks}\n", line.text)
    });
    lines.collect()
}

fn more(left_out: u32) -> String {
    match left_out {
        0 => String::new(),
        more => format!("    ({more} more)\n"),
    }
}

fn opens(opens: Option<&Opens>) -> String {
    opens.map_or_else(String::new, |opens| format!("   → {opens:?}"))
}

fn written(part: &Part) -> String {
    assert_eq!(part.inside, None);
    match &part.shows {
        Shows::Caption {
            label,
            facts,
            copies,
        } => {
            let facts: String = facts.iter().map(|fact| format!(" · {fact}")).collect();
            let copies = match copies {
                None => "",
                Some(Copies::Below) => "   [Copy]",
                Some(Copies::Text(text)) => &format!("   [Copy: {text}]"),
            };
            format!("CAPTION {label}{facts}{copies}\n")
        }
        Shows::Source(Source {
            text,
            written,
            kind,
            folds,
            left_out,
        }) => {
            let kind = match kind {
                SourceKind::Code { language: None } => "AS IT STANDS".to_owned(),
                SourceKind::Code {
                    language: Some(language),
                } => format!("CODE ({language})"),
                other => format!("{other:?}").to_uppercase(),
            };
            let folds = if *folds { ", folded" } else { "" };
            let drawn = written.as_ref().map_or_else(String::new, |written| {
                let words = written.blocks.iter().flat_map(|one| one.block.texts());
                let lines = words
                    .map(|words| words.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                format!("    Drawn: {}\n", lines.escape_debug())
            });
            format!(
                "{kind}{folds}\n{}{}{drawn}",
                indented(text),
                more(*left_out)
            )
        }
        Shows::Hint(text) => format!("HINT\n{}", indented(text)),
        Shows::Facts { facts } => {
            let facts = facts.iter().map(|fact| {
                let detail = match &*fact.detail {
                    "" => String::new(),
                    detail => format!("   `{detail}`"),
                };
                format!("    {}: {}{detail}\n", fact.label, fact.text)
            });
            format!("FACTS\n{}", facts.collect::<String>())
        }
        Shows::Callout { tone, title, text } => {
            let words = [title, text].map(|words| words.as_str());
            let words = words.iter().filter(|words| !words.is_empty());
            let words: String = words.map(|words| indented(words)).collect();
            format!("CALLOUT, {tone:?}\n{words}")
        }
        Shows::State(state) => {
            let delivery = if state.delivery { ", a delivery" } else { "" };
            let kind = format!("{:?}", state.kind);
            format!("STATE, {kind}{delivery}\n{}", indented(&state.text))
        }
        Shows::Lines(lines) => {
            let sparse = if lines.sparse { ", with gaps" } else { "" };
            let its = numbered(&lines.lines);
            format!(
                "LINES of {}{sparse}\n{its}{}",
                lines.path,
                more(lines.left_out)
            )
        }
        Shows::Matches(matches) => {
            let groups = matches.groups.iter().map(|group| {
                let detail = match &*group.detail {
                    "" => String::new(),
                    detail => format!(" · {detail}"),
                };
                let opens = opens(group.opens.as_ref());
                format!(
                    "  {}{detail}{opens}\n{}",
                    group.title,
                    numbered(&group.lines)
                )
            });
            format!(
                "MATCHES\n{}{}",
                groups.collect::<String>(),
                more(matches.left_out)
            )
        }
        Shows::Rows { rows, left_out } => {
            let rows = rows.iter().map(|row| {
                let state = row.state.as_ref().map_or_else(String::new, |state| {
                    format!("   [{:?}: {}]", state.kind, state.text)
                });
                let detail = row.detail.lines().map(|line| format!("        {line}\n"));
                let detail: String = detail.collect();
                format!(
                    "    {}{state}{}\n{detail}",
                    row.label,
                    opens(row.opens.as_ref())
                )
            });
            format!("ROWS\n{}{}", rows.collect::<String>(), more(*left_out))
        }
        Shows::Parties {
            from,
            to,
            room,
            note,
        } => {
            let mut words = format!("PARTIES\n    {from} → {}{room}\n", to.join(", "));
            if !note.is_empty() {
                words += &indented(note);
            }
            words
        }
        Shows::Picture { name } => format!("PICTURE {name}\n"),
        Shows::Opens { opens, label } => format!("BUTTON {label}   → {opens:?}\n"),
        other => panic!("no page of a tool has one: {other:?}"),
    }
}

fn written_out(card: &PageCard) -> String {
    card.parts.iter().map(written).collect()
}

/* --------------------------------------------------------------------- the tests */

/// Everything that a part of the crate says, but for what has no place on our pages: icons, the ways of drawing, and the words below a
/// picture.
fn says(value: &Value, name: &str, out: &mut Vec<String>) {
    match value {
        Value::Object(members) => {
            let is_picture = members.get("kind") == Some(&json!("picture"));
            for (name, value) in members
                .iter()
                .filter(|(name, _)| !is_picture || *name == "sha256")
            {
                says(value, name, out);
            }
        }
        Value::Array(list) => list.iter().for_each(|value| says(value, name, out)),
        Value::String(text) => {
            let is_drawn = matches!(
                name,
                "kind"
                    | "icon"
                    | "tone"
                    | "state"
                    | "mark"
                    | "style"
                    | "format"
                    | "file"
                    | "copies"
            );
            if !is_drawn {
                out.push(text.clone());
            }
        }
        _ => {}
    }
}

/// The words of a text without its breaks and capitals: a JSON text is laid out, and a caption isn't in capitals.
fn plain(text: &str) -> String {
    let letters = text.chars().filter(|letter| !letter.is_whitespace());
    letters.flat_map(char::to_lowercase).collect()
}

#[test]
fn pages_of_the_tools() {
    let mut book = String::from(
        "What our page shows for each sample call of the shared crate. Written by the test `pages_of_the_tools`.\n\
         \"Details\" at the foot of each of these pages opens our plain page, with everything that went in and came out.\n",
    );
    let samples = samples();
    assert_eq!(samples.len(), 49 + 19);
    for (name, sample) in &samples {
        let call = call_of(&sample["call"]);
        let tool = call.tool.clone().unwrap();
        write!(book, "\n\n===== {name}\n").unwrap();
        let answer = &sample["shown"];
        let head = &answer["view"]["head"];
        if head.is_object() {
            let words = [&head["title"], &head["beside"], &head["outcome"]["label"]];
            let words: Vec<&str> = words.iter().filter_map(|word| word.as_str()).collect();
            let words = words.join(" | ");
            let (title, detail) = &tool.head;
            writeln!(book, "(Our head: {title} | {detail})").unwrap();
            writeln!(book, "(The crate's, not shown: {words})").unwrap();
        }
        if sample["call"]["page"] == "drawable" {
            writeln!(
                book,
                "(It's told that the maker has a page, and then that one is shown.)"
            )
            .unwrap();
        } else if !is_drawn_here(&call) {
            writeln!(
                book,
                "(OUR OWN OR OUR PLAIN PAGE IS SHOWN. This is what would come of the crate's:)"
            )
            .unwrap();
        }
        match page(&call, &tool, false, NOW, None) {
            Drawn::Page(card, names) | Drawn::Fields(card, names) => {
                let text = written_out(&card);
                assert!(names.get(WREN).is_none_or(|its| its == "WREN"), "{name}");
                // A page that can draw what a command prints is told of it, and we don't tell it.
                if sample["call"]["shell"].is_null() {
                    let mut said = Vec::new();
                    says(&answer["view"]["parts"], "", &mut said);
                    let shown = plain(&(text.clone() + &names_of(&card)));
                    for word in said {
                        assert!(
                            shown.contains(&plain(&word)),
                            "{name} loses {word:?}\n{text}"
                        );
                    }
                }
                book += &text;
            }
            other => writeln!(book, "{other:?}").unwrap(),
        }
    }
    let file = format!("{FIXTURES}/pages-of-the-tools.txt");
    if std::env::var_os("PHONE_DISPLAY_WRITES").is_some() {
        std::fs::write(&file, &book).unwrap();
    }
    let held = std::fs::read_to_string(&file).unwrap_or_default();
    for (held, made) in held.split("\n\n===== ").zip(book.split("\n\n===== ")) {
        assert_eq!(held, made);
    }
    assert_eq!(held.len(), book.len());
}

/// What the screen writes for the ids in the page.
fn names_of(card: &PageCard) -> String {
    let named = crate::fonsos_in(&card.parts).into_iter();
    let names = named.map(|id| if id == WREN { "WREN" } else { "FINCH" });
    names.collect()
}

fn made(call: &PageCall) -> PageCard {
    match page(call, call.tool.as_deref().unwrap(), false, NOW, None) {
        Drawn::Page(card, _) => card,
        other => panic!("{other:?}"),
    }
}

/// How many bytes and lines of text a page hands to the screen.
fn weight(card: &PageCard) -> (usize, usize) {
    let mut weight = (0, 0);
    let mut counts = |text: &str| {
        weight.0 += text.len();
        weight.1 += text.split('\n').count();
    };
    for part in &card.parts {
        match &part.shows {
            Shows::Source(source) => counts(&source.text),
            Shows::Hint(text) => counts(text),
            Shows::Lines(lines) => lines.lines.iter().for_each(|line| counts(&line.text)),
            Shows::Matches(matches) => {
                let lines = matches.groups.iter().flat_map(|group| &group.lines);
                lines.for_each(|line| counts(&line.text));
            }
            Shows::Caption {
                copies: Some(Copies::Text(text)),
                ..
            } => counts(text),
            Shows::Rows { rows, .. } => rows.iter().for_each(|row| counts(&row.detail)),
            _ => {}
        }
    }
    weight
}

#[test]
fn recorded_markdown_has_no_markup_in_the_drawn_words() {
    let cases = [
        ("ask", "1. West", "West"),
        (
            "hire",
            "**each day**",
            "The gauges need somebody each day, and WREN has the forecasts.",
        ),
        (
            "more/work-shows-a-message",
            "`station.rs`",
            "See station.rs.",
        ),
        (
            "peer_send",
            "**northern**",
            "Storm coming. Is the northern gauge dry?",
        ),
        (
            "say",
            "**west gauge**",
            "The west gauge is clean again. Its readings start at noon.",
        ),
        ("sidekick", "## 1. review", "1. review"),
        ("submit_result", "`cargo test`", "cargo test passed."),
    ];
    let samples = samples();
    for (name, mark, expected) in cases {
        let call = call_of(&samples[name]["call"]);
        let card = match page(&call, call.tool.as_deref().unwrap(), false, NOW, None) {
            Drawn::Page(card, _) | Drawn::Fields(card, _) => card,
            other => panic!("{name}: {other:?}"),
        };
        let source = card
            .parts
            .iter()
            .filter_map(crate::written::source_of)
            .find(|source| source.text.contains(mark))
            .expect(name);
        let written = source.written.as_ref().expect(name);
        let texts = written.blocks.iter().flat_map(|one| one.block.texts());
        assert!(
            texts.clone().any(|text| text.text == expected),
            "{name}: {written:?}"
        );
        assert!(
            texts.into_iter().all(|text| !text.text.contains(mark)),
            "{name}: {written:?}"
        );
    }
}

#[test]
#[ignore = "manual release measurement; no timing threshold"]
fn measure_recorded_page() {
    use std::{hint::black_box, time::Instant};

    let mut pages = Vec::new();
    for (name, sample) in samples() {
        let call = call_of(&sample["call"]);
        let tool = call.tool.as_deref().unwrap();
        let (Drawn::Page(card, _) | Drawn::Fields(card, _)) = page(&call, tool, false, NOW, None)
        else {
            continue;
        };
        pages.push((name, call, card));
    }
    let has_words = |card: &PageCard| {
        card.parts
            .iter()
            .filter_map(crate::written::source_of)
            .any(|source| source.written.is_some())
    };
    for markdown in [false, true] {
        let (name, call, card) = pages
            .iter()
            .filter(|(_, _, card)| !markdown || has_words(card))
            .max_by_key(|(_, _, card)| weight(card).0)
            .unwrap();
        let tool = call.tool.as_deref().unwrap();
        println!(
            "{name}: {:?} (text bytes, lines), {} parts",
            weight(card),
            card.parts.len()
        );
        let mut times = [[0f64; 3]; 7];
        const REPS: u32 = 300;
        for batch in &mut times {
            for (mode, time) in batch.iter_mut().enumerate() {
                let start = Instant::now();
                for _ in 0..REPS {
                    let drawn = match mode {
                        0 => crate::tool::raw_page(black_box(call), tool, false, NOW),
                        1 => page(black_box(call), tool, false, NOW, None),
                        _ => page(black_box(call), tool, false, NOW, Some(card)),
                    };
                    black_box(drawn);
                }
                *time = start.elapsed().as_secs_f64() * 1_000_000.0 / f64::from(REPS);
            }
        }
        for (nth, mode) in ["before", "after (cold)", "after (same source)"]
            .into_iter()
            .enumerate()
        {
            let mut samples = times.map(|batch| batch[nth]);
            samples.sort_by(f64::total_cmp);
            println!("{mode}: {:.2} us/page", samples[3]);
        }
    }
}

/// The crate's texts are ranges of the one that we hold, and only what the page shows is copied from there.
#[test]
fn a_text_of_five_megabytes_is_held_once_and_shown_in_part() {
    const LONG: usize = 5 * 1024 * 1024;
    let line = "12: a line of the long answer about rain\n";
    let many = LONG / line.len();
    let lines = line.repeat(many);
    let one_line = "rain ".repeat(LONG / 5);
    let expand = format!("Messages 1-2 (2 messages, ~20 tokens):\n\n[1] U: {one_line}");
    let grep = format!("src/north.rs\n{lines}\nFound {many} matches across 1 files");
    for (tool, arguments, output) in [
        ("web_search", r#"{"query":"rain"}"#, &lines),
        ("web_search", r#"{"query":"rain"}"#, &one_line),
        ("ctx_expand", r#"{"start":1,"end":2}"#, &expand),
        ("athena_view", r#"{"id":"panel"}"#, &lines),
        ("grep", r#"{"pattern":"rain"}"#, &grep),
    ] {
        let mut call = call(tool, arguments, Some(output));
        let whole = Text::from(call.output.clone().unwrap());
        assert!(whole.len() > 5_000_000);
        let Shown::Built { view } = shown(&call, call.tool.as_deref().unwrap(), false, NOW) else {
            panic!("{tool}");
        };
        let shared = std::cell::Cell::new(0);
        let look = |text: &Text| {
            // A short one can be the crate's own words.
            if text.len() > 200 {
                assert!(text.shares_with(&whole), "{tool} has a copy");
                shared.set(shared.get() + 1);
            }
        };
        for part in &view.parts {
            use occipital_call_view::Part;
            match part {
                Part::Caption { copies, .. } => copies.iter().for_each(look),
                Part::Output { text, .. } | Part::Words { text, .. } | Part::Hint { text, .. } => {
                    look(text);
                }
                Part::Matches(files) => {
                    let lines = files.iter().flat_map(|file| &file.lines);
                    lines.for_each(|line| assert!(line.text.shares_with(&whole)));
                    shared.set(shared.get() + 1);
                }
                _ => {}
            }
        }
        assert!(shared.get() > 0, "{tool}: {view:?}");
        drop(view);
        // Nor does anything of the finished page hold on to it.
        let card = made(&call);
        drop(whole);
        assert!(Arc::get_mut(call.output.as_mut().unwrap()).is_some());
        let (bytes, lines) = weight(&card);
        assert!(
            bytes <= TOOL_TEXT + 1_000 && lines <= TOOL_LINES + 10,
            "{tool} {bytes} {lines}"
        );
        assert!(bytes > 1_000, "{tool} shows a good part of it: {bytes}");
        let left_out = card.parts.iter().any(|part| match &part.shows {
            Shows::Source(source) => source.left_out > 0 || source.text.ends_with('…'),
            Shows::Matches(matches) => matches.left_out > 0,
            _ => false,
        });
        assert!(left_out, "{tool} says that there's more");
    }
}

#[test]
fn a_page_of_thousands_of_parts_ends_with_how_many_are_missing() {
    let notes: Vec<String> = (0..5_000).map(|nth| format!("Note {nth}")).collect();
    let arguments = json!({ "status": "completed", "notes": notes }).to_string();
    let card = made(&call("submit_result", &arguments, Some("Recorded.")));
    // Beside them there's only how the work has ended, and at the end the count of what is missing.
    assert_eq!(card.parts.len(), TOOL_PARTS + 2);
    let last = card.parts.last().unwrap();
    let Shows::Rows { rows, left_out } = &last.shows else {
        panic!("{last:?}");
    };
    assert!(rows.is_empty() && *left_out > 4_000, "{left_out}");
}

/// A call that has failed says why with all of its output. The state says how it begins, and nobody takes that for all of it.
#[test]
fn a_long_reason_stands_whole_below_its_state() {
    let why = "The gauge is wet. ".repeat(40);
    let why = why.trim();
    let mut call = call("aft_move", r#"{"path":"a","destination":"b"}"#, Some(why));
    Arc::make_mut(&mut call.call).end = Some(End::Answered { failed: true });
    let card = made(&call);
    let [first, second, ..] = &card.parts[..] else {
        panic!("{card:?}");
    };
    let Shows::State(state) = &first.shows else {
        panic!("{first:?}");
    };
    assert!(state.text.ends_with('…') && state.text.chars().count() <= 301);
    let Shows::Source(source) = &second.shows else {
        panic!("{second:?}");
    };
    assert_eq!((&*source.text, source.folds), (why, true));
}

#[test]
fn a_fonso_has_the_name_of_the_phone_and_then_that_of_the_call() {
    let arguments = json!({ "agent": WREN, "message": "Is it dry?" }).to_string();
    let mut call = call(
        "peer_send",
        &arguments,
        Some("queued pmid=pm_1234567890abcdef"),
    );
    let names = |call: &PageCall| match page(call, call.tool.as_deref().unwrap(), false, NOW, None)
    {
        Drawn::Page(card, names) => (crate::fonsos_in(&card.parts), names),
        other => panic!("{other:?}"),
    };
    let (ids, its) = names(&call);
    assert!(ids.contains(WREN) && ids.contains(FINCH), "{ids:?}");
    assert_eq!(its[WREN], "WREN");
    // Nobody has said its name, so there is none. An id is never one.
    let tool = Arc::make_mut(call.tool.as_mut().unwrap());
    tool.names = Arc::default();
    let (ids, its) = names(&call);
    assert!(ids.contains(WREN));
    assert_eq!(its.get(WREN), None);
}
