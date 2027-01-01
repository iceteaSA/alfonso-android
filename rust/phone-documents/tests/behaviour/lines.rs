//! The text of a document in windows.

use std::convert::Infallible;

use phone_documents::{Bytes, Lines, Window};

use crate::support::{KIB, MIB, Random};

/// A file that counts what is read of it.
struct Counted<'a> {
    bytes: &'a [u8],
    read: usize,
    largest: usize,
}

impl<'a> Counted<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            read: 0,
            largest: 0,
        }
    }
}

impl Bytes for Counted<'_> {
    type Error = Infallible;

    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read(&mut self, at: u64, into: &mut [u8]) -> Result<(), Infallible> {
        self.read += into.len();
        self.largest = self.largest.max(into.len());
        self.bytes.read(at, into)
    }
}

fn open(file: &mut Counted<'_>, line: Option<u64>) -> Lines {
    let Ok(lines) = Lines::open(file, line);
    lines
}

fn from(lines: &Lines, file: &mut Counted<'_>, first: u64) -> Window {
    let Ok(window) = lines.from(file, first);
    window
}

fn before(lines: &Lines, file: &mut Counted<'_>, end: u64) -> Window {
    let Ok(window) = lines.before(file, end);
    window
}

fn texts(window: &Window) -> Vec<&str> {
    window.lines.iter().map(|line| &*line.text).collect()
}

#[test]
fn lines_are_what_stands_between_their_ends() {
    for (text, expected) in [
        ("", vec![]),
        ("one", vec!["one"]),
        ("one\n", vec!["one"]),
        ("one\ntwo", vec!["one", "two"]),
        ("one\r\ntwo\r\n", vec!["one", "two"]),
        ("\n\n", vec!["", ""]),
        ("one\n\ntwo", vec!["one", "", "two"]),
        ("\u{FEFF}one\ntwo", vec!["one", "two"]),
        ("\r\n", vec![""]),
    ] {
        let mut file = Counted::new(text);
        let lines = open(&mut file, None);
        let window = from(&lines, &mut file, 1);
        assert_eq!(texts(&window), expected, "{text:?}");
        assert_eq!(lines.count(), expected.len() as u64);
        assert!(window.lines.iter().all(|line| line.missing == 0));
        for line in &window.lines {
            let bytes = line.bytes.start as usize..line.bytes.end as usize;
            assert_eq!(text[bytes], line.text, "{text:?}");
        }
        assert!(!window.more_before && !window.more_behind);
        assert_eq!((lines.above(), lines.below()), (0, 0));
    }
}

#[test]
fn a_line_of_the_link_that_isnt_there_is_none() {
    let mut file = Counted::new("one\ntwo\n");
    assert_eq!(open(&mut file, Some(2)).line(), Some(2));
    assert_eq!(open(&mut file, Some(3)).line(), None);
    assert_eq!(open(&mut file, Some(0)).line(), None);
}

#[test]
fn four_thousand_lines_are_there_around_the_wanted_one() {
    let text: String = (1..=10_000).map(|n| format!("line {n}\n")).collect();
    let mut file = Counted::new(&text);
    for (line, section) in [
        (None, 1..4_001),
        (Some(1), 1..4_001),
        (Some(1_000), 1..4_001),
        (Some(1_002), 2..4_002),
        (Some(5_000), 4_000..8_000),
        (Some(9_990), 6_001..10_001),
    ] {
        let mut lines = open(&mut file, line);
        assert_eq!(lines.section(), section);
        assert_eq!(
            (lines.above(), lines.below()),
            (section.start - 1, 10_001 - section.end)
        );
        // Nothing outside of it is given out before the person has asked for it.
        assert_eq!(from(&lines, &mut file, 1).lines[0].number, section.start);
        assert_eq!(texts(&from(&lines, &mut file, 20_000)), [""; 0]);
        lines.show_above();
        lines.show_above();
        lines.show_below();
        lines.show_below();
        assert_eq!(
            (lines.section(), lines.above(), lines.below()),
            (1..10_001, 0, 0)
        );
    }
}

#[test]
fn a_window_has_200_lines_or_64_kilobytes() {
    let short = "x\n".repeat(1_000);
    let mut file = Counted::new(&short);
    let lines = open(&mut file, None);
    let window = from(&lines, &mut file, 301);
    assert_eq!((window.lines.len(), window.lines[199].number), (200, 500));
    assert!(window.more_before && window.more_behind);
    let window = before(&lines, &mut file, 301);
    assert_eq!((window.lines[0].number, window.lines.len()), (101, 200));

    let wide = format!("{}\n", "y".repeat(1_500)).repeat(1_000);
    let mut file = Counted::new(&wide);
    let lines = open(&mut file, None);
    let window = from(&lines, &mut file, 301);
    assert_eq!(window.lines.len(), 64 * KIB / 1_500);
    let above = before(&lines, &mut file, 301);
    assert_eq!(above.lines.len(), 64 * KIB / 1_500);
    assert_eq!(above.lines.last().map(|line| line.number), Some(300));
}

#[test]
fn a_long_line_is_cut_at_a_letter_and_says_how_much_is_missing() {
    let line = |text: &str| {
        let text = format!("{text}\nnext");
        let mut file = Counted::new(&text);
        let lines = open(&mut file, None);
        let window = from(&lines, &mut file, 1);
        assert_eq!(window.lines[1].text, "next");
        (window.lines[0].text.clone(), window.lines[0].missing)
    };
    assert_eq!(line(&"a".repeat(2_000)), ("a".repeat(2_000), 0));
    assert_eq!(line(&"a".repeat(2_001)), ("a".repeat(2_000), 1));
    assert_eq!(line(&"漢".repeat(1_000)), ("漢".repeat(666), 3 * 334));
    // A letter with its accent, a thumb with its color, and a family stay together.
    let accents = "e\u{301}".repeat(1_000);
    assert_eq!(line(&accents), ("e\u{301}".repeat(666), 3 * 334));
    let thumbs = "👍🏽".repeat(500);
    assert_eq!(line(&thumbs), ("👍🏽".repeat(250), 8 * 250));
    let family = "👨‍👩‍👧";
    let (shown, missing) = line(&format!("{}{family}", "a".repeat(1_995)));
    assert_eq!((shown, missing), ("a".repeat(1_995), family.len() as u64));
    // A row of accents that never ends is no letter.
    let (shown, _) = line(&format!("e{}", "\u{301}".repeat(5_000)));
    assert!(shown.len() > 1_900);
}

#[test]
fn four_megabytes_on_one_line_are_never_held() {
    let long = "z".repeat(4 * MIB);
    let text = format!("one\n{long}\r\nthree\n{long}");
    let mut file = Counted::new(&text);
    let lines = open(&mut file, Some(3));
    assert_eq!((lines.count(), file.read), (4, text.len()));
    file.read = 0;
    let window = from(&lines, &mut file, 1);
    let missing = 4 * MIB as u64 - 2_000;
    let shown: Vec<_> = (window.lines.iter())
        .map(|line| (line.text.len(), line.missing))
        .collect();
    assert_eq!(shown, [(3, 0), (2_000, missing), (5, 0), (2_000, missing)]);
    // Its beginning is read, and then where it ends. The rest isn't.
    assert!(file.read <= 5 * 64 * KIB, "{} bytes", file.read);
    assert!(file.largest <= 64 * KIB);
}

#[test]
fn a_window_reads_little_of_a_large_text() {
    let text: String = (0..100_000).map(|n| format!("{n:060}\n")).collect();
    let mut file = Counted::new(&text);
    let mut lines = open(&mut file, Some(50_000));
    for _ in 0..20 {
        lines.show_below();
    }
    for first in [49_000, 60_123, 99_999] {
        file.read = 0;
        assert_eq!(from(&lines, &mut file, first).lines[0].number, first);
        assert!(file.read <= 3 * 64 * KIB, "{} bytes for {first}", file.read);
    }
}

/// The windows one after the other are the text, whatever it is, in both directions.
#[test]
fn all_windows_together_are_the_text() {
    let mut random = Random::new(9);
    for _ in 0..150 {
        let mut text = String::new();
        for _ in 0..random.below(700) {
            let length = match random.below(30) {
                0 => random.below(200_000),
                1..4 => random.below(3_000),
                _ => random.below(80),
            };
            text += &random.one_of(&["a", "é", "漢", "👍"]).repeat(length / 2);
            text += random.one_of(&["\n", "\n", "\r\n", "\n\n"]);
        }
        let expected: Vec<&str> = text.lines().collect();
        let mut file = Counted::new(&text);
        let lines = open(&mut file, Some(random.below(700) as u64));
        assert_eq!(lines.count(), expected.len() as u64);

        let mut down = Vec::new();
        loop {
            let window = from(&lines, &mut file, down.len() as u64 + 1);
            assert_eq!(
                window.more_behind,
                down.len() + window.lines.len() < expected.len()
            );
            if window.lines.is_empty() {
                break;
            }
            down.extend(window.lines);
        }
        let mut up = Vec::new();
        loop {
            let mut window = before(&lines, &mut file, (expected.len() - up.len()) as u64 + 1);
            if window.lines.is_empty() {
                break;
            }
            window.lines.extend(up);
            up = window.lines;
        }
        assert_eq!(down, up);
        assert_eq!(down.len(), expected.len());
        for (line, expected) in down.iter().zip(&expected) {
            let (start, end) = (line.bytes.start as usize, line.bytes.end as usize);
            assert_eq!(&text[start..end], *expected);
            assert_eq!(lines.at(&mut file, line.bytes.start), Ok(line.number));
            assert_eq!(
                lines.at(&mut file, line.bytes.end.min(text.len() as u64 - 1)),
                Ok(line.number)
            );
            assert!(expected.starts_with(&line.text));
            assert_eq!(line.text.len() as u64 + line.missing, expected.len() as u64);
            assert_eq!(line.missing > 0, expected.len() > 2_000);
        }
    }
}

/// Where a text begins to be shown for somebody who has found these words in this line, and whether they are nowhere there.
fn found(text: &str, line: u64, words: Option<&str>) -> (Option<u64>, bool) {
    let mut file = Counted::new(text);
    let Ok(lines) = Lines::open_found(&mut file, line, words);
    if let Some(line) = lines.line() {
        assert!(lines.section().contains(&line));
    }
    (lines.line(), lines.has_changed())
}

#[test]
fn what_was_found_is_looked_for_near_its_line() {
    let text: String = (1..=1_000).map(|n| format!("line {n}\n")).collect();
    let is =
        |line, words, expected| assert_eq!(found(&text, line, Some(words)), expected, "{words}");
    is(500, "line 500", (Some(500), false));
    // Up to two hundred lines away, and not one more.
    is(500, "line 300", (Some(300), false));
    is(500, "line 700", (Some(700), false));
    is(500, "line 299", (Some(500), true));
    is(500, "line 701", (Some(500), true));
    is(500, "line", (Some(500), true));
    // The text is shorter now.
    is(1_150, "line 990", (Some(990), false));
    is(1_150, "line 5", (Some(1_000), true));
    is(9_000, "line 1000", (Some(1_000), true));
    // Nobody knows what stood there.
    assert_eq!(found(&text, 500, None), (Some(500), false));
    assert_eq!(found(&text, 9_000, None), (Some(1_000), false));
    assert_eq!(found("", 3, Some("a")), (None, true));
    assert_eq!(found("", 3, None), (None, false));
}

#[test]
fn of_the_same_words_the_nearest_ones_count_and_then_those_above() {
    let with = |places: &[u64]| -> String {
        (1..=60)
            .map(|n| if places.contains(&n) { "end\n" } else { "\n" })
            .collect()
    };
    for (places, expected) in [
        (&[30, 31][..], 30),
        (&[10, 27, 50], 27),
        (&[10, 34], 34),
        (&[25, 35], 25),
        (&[24, 35], 35),
        (&[1, 60], 1),
    ] {
        let line = found(&with(places), 30, Some("end"));
        assert_eq!(line, (Some(expected), false), "{places:?}");
    }
}

#[test]
fn the_end_of_a_line_and_bytes_that_are_no_text_make_no_difference() {
    let opens = |bytes: &[u8], words: &str| {
        let mut bytes = bytes;
        let Ok(lines) = Lines::open_found(&mut bytes, 1, Some(words));
        !lines.has_changed()
    };
    assert!(opens(b"one\r\ntwo\r\n", "one"));
    assert!(opens(b"one\ntwo\n", "one\r"));
    assert!(opens(b"one", "one"));
    assert!(opens(b"\xEF\xBB\xBFone\n", "one"));
    assert!(opens(b"\xEF\xBB\xBFone\n", "\u{FEFF}one"));
    assert!(opens(b"a\xFFb\n", "a\u{FFFD}b"));
    // Whoever counts each byte and whoever counts each broken letter have found the same.
    assert!(opens(b"a\xE2\x82b\n", "a\u{FFFD}b") && opens(b"a\xE2\x82b\n", "a\u{FFFD}\u{FFFD}b"));
    assert!(!opens(b"a\xFFb\n", "ab"));
    assert!(!opens(b" one\n", "one"));
    // Of a very long line only the beginning is read, and it still has to be the same one.
    let long = "word ".repeat(1_000);
    assert!(opens(format!("{long}\n").as_bytes(), &long));
    assert!(!opens(format!("{long}and more\n").as_bytes(), &long));
    assert!(!opens(format!("{long}\n").as_bytes(), &long[..1_990]));
}
