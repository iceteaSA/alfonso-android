//! Anything at all, in pieces of any size.

use phone_words::{Growing, Tags};

use crate::screen::{Dice, Fonsos, Screen, renumbered};

#[test]
fn replies_keep_written_lines_while_growing_and_when_reopened() {
    // Check the actual text runs. Comparing just visible signs would miss a newline changed to a space.
    let mut differences = Vec::new();
    for (source, expected) in [
        ("1\n2\n3\n\n", "1\n2\n3"),
        ("- top\n  bottom\n\n", "top\nbottom"),
        ("> first\n> second\n\n", "first\nsecond"),
        ("```text\na\nb\n```\n", "a\nb"),
        (
            "Before\n<Badge>ready</Badge>\nAfter\n\n",
            "Before\nready\nAfter",
        ),
        (
            "Status:\n\n<Callout tone=\"warning\" title=\"Before you merge\">\nCheck CI first.\nThen tag it.\n</Callout>\n\nDone.",
            "Check CI first.\nThen tag it.",
        ),
    ] {
        let mut screen = Screen::new(Tags::Ours);
        for byte in source.as_bytes().chunks(1) {
            screen.push(byte);
        }
        for stage in ["live", "saved"] {
            if stage == "saved" {
                screen.end(source);
            }
            let runs: Vec<_> = screen
                .has
                .blocks
                .iter()
                .flat_map(|it| it.block.texts())
                .map(|text| text.words())
                .collect();
            if !runs
                .iter()
                .any(|text| text.trim_end_matches('\n') == expected)
            {
                differences.push(format!("{stage} {source:?}: {runs:?}"));
            }
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn wrapped_document_lines_still_form_one_paragraph() {
    let parsed = occipital_blocks::document("one\ntwo\n\n```text\na\nb\n```\n");
    let blocks = phone_words::document(&parsed.blocks);
    let runs: Vec<_> = blocks
        .iter()
        .flat_map(|block| block.texts())
        .map(|text| text.words())
        .collect();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0], "one two");
    assert_eq!(runs[1].trim_end_matches('\n'), "a\nb");
}

const PIECES: &[&str] = &[
    "word",
    "some words of a line",
    " ",
    " ",
    "\n",
    "\n\n",
    "\r\n",
    "**",
    "*",
    "_",
    "~~",
    "`",
    "``",
    "```\n",
    "```rust\n",
    "- ",
    "  ",
    "1. ",
    "> ",
    "# ",
    "### ",
    "---\n",
    "| a | b |\n|--|:-:|\n",
    "| 1 | 2 |\n",
    "|",
    "a | b\n",
    "[",
    "](https://x.y)",
    "](/home/ada/a.md:3)",
    "![",
    "https://a.b/",
    "http",
    "://",
    "(",
    ")",
    ".",
    ",",
    "&amp;",
    "&",
    "\\",
    "<Badge text=\"x\" />",
    "<Badge tone=\"loud\">y</Badge>",
    "<Callout>\n",
    "</Callout>\n",
    "<Callout title=\"t\">\n",
    "<Callout tone=\"loud\" title=\"u\">\n",
    "</Callout>",
    "<Styled>",
    "</Styled>",
    "<Citation source={$$tc(1)} />",
    "<b>",
    "<Foo>\n",
    "</Foo>\n",
    "$$tc(3)",
    "[ ] ",
    "[x] ",
    "ü",
    "日本",
    "🙂",
    "👩🏽‍💻",
    "\u{7}",
    "\t",
    "{",
    "}",
    "export let a = 1\n",
    "@Juniper",
    "@bo",
    "@",
    "PR 12",
    " #3",
    "cortexkit/aft#4",
    "ask_1234abcd4e7a3b05",
    "<LinkCard href=\"https://x.y\" title=\"z\" />\n",
];

fn rounds() -> u64 {
    std::env::var("ROUNDS").map_or(3_000, |rounds| rounds.parse().expect("a number"))
}

/// Whatever stands in a text: the changes lead from each state to the next, pieces give the same as the whole, no number comes back,
/// and at the end stands what the stored text says.
#[test]
fn any_text_in_any_pieces() {
    let first: u64 = std::env::var("SEED").map_or(1, |seed| seed.parse().expect("a number"));
    for seed in first..first + rounds() {
        let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let source: String = (0..dice.roll(40))
            .map(|_| PIECES[dice.roll(PIECES.len())])
            .collect();
        let tags = [Tags::Ours, Tags::Ours, Tags::None, Tags::Others][dice.roll(4)];
        let played = std::panic::catch_unwind(|| {
            let mut dice = Dice(seed | 1);
            let mut screen = Screen::new(tags);
            screen.may_take_back = true;
            for piece in dice.pieces(&source, 9) {
                screen.push(piece);
                if dice.roll(8) == 0 {
                    let changes = screen.text.rests(&Fonsos);
                    screen.is_compared = false;
                    screen.take(&changes);
                }
            }
            screen.end(&source);
        });
        assert!(played.is_ok(), "SEED={seed} {tags:?} {source:?}");
    }
}

/// Real replies hardly ever have marks that open nothing. For texts of whole marks no word vanishes and no foreign sign shows.
#[test]
fn ordinary_text_never_takes_a_word_back() {
    const ORDINARY: &[&str] = &[
        "Some words",
        " and **bold ones**",
        " with `code`",
        " or *slanted*",
        ". A sentence",
        ", more",
        " ~~gone~~",
        " [a link](https://x.y/z_(a))",
        " https://a.b/c.",
        " @Juniper",
        " PR #12",
        " <Badge tone=\"info\">two words</Badge>",
        " <Styled>quiet **words**</Styled>",
        " a &amp; b",
        " 5 \\* 3",
        " a < b",
        " é 日本 🙂",
        " `a | b`",
        " [no link]",
        " $5 and $6",
        "\n\n",
        "\n\n## A heading\n\n",
        "\n\n- one\n- two\n  - deep\n- [x] done\n- [ ] open\n\n",
        "\n\n1. first\n2. second\n\n",
        "\n\n> quoted\n> words\n\n",
        "\n\n| a | b |\n|---|--:|\n| 1 | `2` |\n| 3 | |\n\n",
        "\n\n```rust\nlet a = \"*\";\n\n- b\n```\n\n",
        "\n\n---\n\n",
        "\n\n<Callout tone=\"warning\" title=\"Look\">\nWords on *it*.\n\n- one\n</Callout>\n\n",
        "\n\n<LinkCard href=\"https://x.y\" title=\"A page\" />\n\n",
        "\nthe next line",
    ];
    for seed in 1..=rounds() / 3 {
        let mut dice = Dice(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
        let source: String = (0..dice.roll(25))
            .map(|_| ORDINARY[dice.roll(ORDINARY.len())])
            .collect();
        let source = source.trim_start().to_owned();
        let played = std::panic::catch_unwind(|| {
            let mut dice = Dice(seed | 1);
            let pieces = dice.pieces(&source, 7);
            crate::screen::play(&source, Tags::Ours, false, pieces.into_iter());
        });
        assert!(played.is_ok(), "seed {seed}: {source:?}");
    }
}

/// A person's note on a document names a block and a text by their numbers in the list of `occipital_blocks`. So the finished form has
/// to have the same blocks and texts in the same order.
#[test]
fn a_document_has_as_many_texts_as_the_library_says() {
    for seed in 1..=rounds() {
        let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let source: String = (0..dice.roll(40))
            .map(|_| PIECES[dice.roll(PIECES.len())])
            .collect();
        let library = occipital_blocks::document(&source).blocks;
        let blocks = phone_words::document(&library);
        assert_eq!(blocks.len(), library.len(), "{source:?}");
        for (its, ours) in library.iter().zip(&blocks) {
            // The break after the last line isn't always drawn.
            let its = its.texts().into_iter().map(|text| text.as_str());
            let its: Vec<&str> = its.map(|text| text.trim_end_matches('\n')).collect();
            let ours = ours.texts();
            let ours = ours.iter().map(|text| text.text.trim_end_matches('\n'));
            let ours: Vec<&str> = ours.collect();
            assert_eq!(its.len(), ours.len(), "{source:?}");
            if !source.contains("![") {
                assert_eq!(its, ours, "{source:?}");
            }
        }
    }
}

/// The library gives up a text that is over one of its limits, and then every tag in it would stand there as it was written.
#[test]
fn a_text_that_gets_too_long_keeps_its_look() {
    let one =
        "A paragraph with <Badge tone=\"info\">a badge</Badge> and **some** more words in it.\n\n";
    for count in [1_100, 3_300] {
        let whole = one.repeat(count) + "The last words.";
        let mut screen = Screen::new(Tags::Ours);
        screen.is_compared = false;
        for piece in whole.as_bytes().chunks(20_000) {
            screen.push(piece);
            assert!(!crate::screen::signs(&screen.has).contains("<Badge"));
        }
        let changes = screen.end(&whole);
        assert!(!crate::screen::signs(&screen.has).contains("<Badge"));
        assert!(changes.len() <= 2, "{changes:?}");
    }
    // One block that is too long for the library goes on as plain words.
    let whole = format!("Words. {}", "and more **words** ".repeat(20_000));
    let mut screen = Screen::new(Tags::Ours);
    screen.is_compared = false;
    for piece in whole.as_bytes().chunks(50_000) {
        screen.push(piece);
    }
    screen.end(&whole);
    assert_eq!(screen.has.blocks.len(), 2);
    let stored = Growing::stored(&whole, Tags::Ours, &Fonsos);
    assert_eq!(renumbered(&screen.has), renumbered(stored.written()));
}
