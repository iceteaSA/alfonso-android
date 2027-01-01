//! What each kind of writing becomes.

use phone_words::{Alone, Growing, Tags};

use crate::screen::{Fonsos, drawn};

fn ours(source: &str) -> String {
    drawn(Growing::stored(source, Tags::Ours, &Fonsos).written())
}

fn without_tags(source: &str) -> String {
    drawn(Growing::stored(source, Tags::None, &Fonsos).written())
}

#[test]
fn markdown() {
    for (source, expected) in [
        (
            "Hello **bold *and* more** `co de` ~~gone~~ [a link](https://x.y/z) end.",
            "P Hello [b:bold [i:and] more] [c:co de] [s:gone] [a=https://x.y/z:a link] end.",
        ),
        (
            "# One\n\nTwo lines\nof text  \nand a break\n\n---\n\n## Three `x`",
            "H1 One · P Two lines↵of text↵and a break · --- · H2 Three [c:x]",
        ),
        (
            "- one\n- two **b**\n  - deep\n\n3. [ ] open\n4. [x] done",
            "LIST{P one ; P two [b:b] · LIST{P deep}} · LIST3{o P open ; x P done}",
        ),
        (
            "> quoted\n> more\n>\n> - in\n\nafter",
            "QUOTE{P quoted↵more · LIST{P in}} · P after",
        ),
        (
            "```rust\nfn main() {\n    a();\n}\n```\n\nafter",
            "CODE(rust) fn main() {↵    a();↵} · P after",
        ),
        (
            "| a | b |\n|:--|:-:|\n| 1 | **2** |\n| 3 \\| x | |\n",
            "TABLE{a|b // 1|[b:2] / 3 | x|}",
        ),
        // What leads nowhere is only words, and a picture is a link to itself.
        (
            "[there](docs/a.md) and [this](/home/ada/a.md:3)",
            "P there and [a=File { path: \"/home/ada/a.md\", line: Some(3) }:this]",
        ),
        (
            "![a plan](https://x.y/plan.png), ![](https://x.y/no.png)",
            "P [a=https://x.y/plan.png:a plan], [a=https://x.y/no.png:https://x.y/no.png]",
        ),
        (
            "See https://a.b/c_(d), and (https://g.h).",
            "P See [a!=https://a.b/c_(d):https://a.b/c_(d)], and ([a!=https://g.h:https://g.h]).",
        ),
    ] {
        assert_eq!(ours(source), expected, "{source:?}");
        assert_eq!(without_tags(source), expected, "{source:?}");
    }
}

#[test]
fn tags() {
    for (source, expected) in [
        (
            "Done. <Badge tone=\"success\">17 passed</Badge> <Badge text=\"x\" />",
            "P Done. [badge Success 17 passed:#] [badge Neutral x:#]",
        ),
        (
            "It's <Styled>only **a** scan</Styled>, <Styled tone=\"danger\">no</Styled>.",
            "P It's [Muted:only [b:a] scan], [Danger:no].",
        ),
        (
            "<Badge text=\"alone\" tone=\"info\" />\n\nafter",
            "P [badge Info alone:#] · P after",
        ),
        (
            "<Callout tone=\"warning\" title=\"It failed\">\nThe **fix** is <Badge text=\"in\" />.\n\n- one\n</Callout>\n\nafter",
            "CARD(Warning, It failed){P The [b:fix] is [badge Neutral in:#]. · LIST{P one}} · P after",
        ),
        (
            "<Callout title=\"Time\" description=\"Monday *morning*\" />",
            "CARD(Info, Time){P Monday *morning*}",
        ),
        (
            "<LinkCard href=\"https://limankahvesi.example/menu\" title=\"The menu\" description=\"Of today\" />",
            "LINKCARD(https://limankahvesi.example/menu, limankahvesi.example) The menu / Of today",
        ),
        // What nobody is taught becomes its words, and what it was.
        (
            "It opens at 7.<Citation source={$$tc(12)} /> See $$tc(7).",
            "P It opens at 7.[source:#] See [tool:#].",
        ),
        (
            "<Image image={Artifact(\"art_1\")} alt=\"The new screen\" />",
            "NOT(Picture) The new screen",
        ),
        (
            "<ImageGroup images={[Artifact(\"art_1\")]} caption=\"Inside and out\" />",
            "NOT(Pictures) Inside and out",
        ),
        (
            "<Map places={Parse($$tc(14), \"json\")} caption=\"Where\" />",
            "NOT(Map) Where",
        ),
        (
            "<Chart kind=\"bar\" data={Parse($$tc(7), \"csv\")} x=\"a\" y=\"b\" />",
            "NOT(Chart) ",
        ),
    ] {
        assert_eq!(ours(source), expected, "{source:?}");
    }
}

/// A tag that isn't right stays the text that it is, with all of its words.
#[test]
fn tags_that_are_not_right() {
    for (source, expected) in [
        (
            "A <Gauge value={0.4} /> here",
            "P A <Gauge value={0.4} /> here",
        ),
        (
            "A <Badge tone=\"loud\">x</Badge> here",
            "P A <Badge tone=\"loud\">x</Badge> here",
        ),
        ("A <Image alt=\"x\" /> here", "P A <Image alt=\"x\" /> here"),
        (
            "<Details>\nwith **words**\n</Details>\n\nafter",
            "P <Details>↵with **words**↵</Details> · P after",
        ),
        ("<Badge>never closed", "P <Badge>never closed"),
    ] {
        assert_eq!(ours(source), expected, "{source:?}");
    }
}

/// Only the look of a card goes when it isn't allowed. Its words stay where they stood on it.
#[test]
fn a_card_that_is_not_allowed_keeps_its_words() {
    assert_eq!(
        ours(
            "<Callout tone=\"loud\" title=\"A title\">\nIts **words**.\n\n- one\n</Callout>\n\nafter"
        ),
        "P A title · P Its [b:words]. · LIST{P one} · P after"
    );
}

/// A text without a stamp knows no tags, and one that was written by other rules shows only their words.
#[test]
fn tags_without_our_catalog() {
    let source = "Done <Badge tone=\"success\">17 passed</Badge>, <Styled>quiet</Styled>.<Citation source={$$tc(1)} />\n\n\
         <Callout title=\"A title\">\nIts words.\n</Callout>\n\n<LinkCard href=\"https://x.y/z\" title=\"A page\" />";
    assert_eq!(
        drawn(Growing::stored(source, Tags::Others, &Alone).written()),
        "P Done 17 passed, quiet. · P A title · P Its words. · P A page (https://x.y/z)"
    );
    assert_eq!(
        without_tags("Done <Badge tone=\"success\">17 passed</Badge>, see $$tc(7)."),
        "P Done <Badge tone=\"success\">17 passed</Badge>, see $$tc(7)."
    );
    let stamp = |catalog: &str| Tags::of("1.0", catalog);
    assert_eq!(stamp("0000"), Tags::Others);
    assert_eq!(Tags::of("2.0", "0000"), Tags::None);
}

#[test]
fn long_code_long_tables_and_many_blocks_are_cut() {
    let code = |lines: usize| format!("```sh\n{}```\n", "a line\n".repeat(lines));
    let shown = |source: &str| Growing::stored(source, Tags::None, &Alone);
    let two_hundred = shown(&code(200));
    let phone_words::Block::Code { text, of, .. } = &two_hundred.written().blocks[0].block else {
        panic!("code");
    };
    assert_eq!((text.text.lines().count(), *of), (200, None));
    let source = code(1_240);
    let long = shown(&source);
    let phone_words::Block::Code { text, of, .. } = &long.written().blocks[0].block else {
        panic!("code");
    };
    assert_eq!((text.text.lines().count(), *of), (200, Some(1_240)));
    let whole = phone_words::whole(&source, Tags::None, &Alone, 0, &[]);
    let Some(phone_words::Block::Code { text, of, language }) = whole else {
        panic!("code");
    };
    assert_eq!(
        (text.text.lines().count(), of, &*language),
        (1_240, None, "sh")
    );

    let source = format!("| a |\n|---|\n{}", "| 1 |\n".repeat(512));
    let table = shown(&source);
    let phone_words::Block::Table { rows, of, .. } = &table.written().blocks[0].block else {
        panic!("a table");
    };
    assert_eq!((rows.len(), *of), (100, Some(512)));

    let many = shown(&"A paragraph.\n\n".repeat(450));
    assert_eq!(
        (many.written().blocks.len(), many.written().of),
        (400, Some(450))
    );
}

/// A document has no tags and no limits, and each of its blocks stands at its place.
#[test]
fn a_document_has_the_same_form() {
    let source = format!(
        "# Title\n\nA <Badge /> and [a](https://x.y).\n\n```\n{}```\n",
        "line\n".repeat(300)
    );
    let library = occipital_blocks::document(&source).blocks;
    let blocks = phone_words::document(&library);
    assert_eq!(blocks.len(), library.len());
    let phone_words::Block::Code { text, of, .. } = &blocks[2] else {
        panic!("code");
    };
    assert_eq!((text.text.lines().count(), *of), (300, None));
    assert_eq!(blocks[1].texts()[0].text, "A <Badge /> and a.");
}

/// The same form as on the iPhone: filled up with blanks by how each column is set, and a line below the head. What a person takes for
/// one letter takes one place.
#[test]
fn a_table_for_the_clipboard() {
    let source = "| Name | n | mid |\n|---|--:|:-:|\n| **e\u{301}a** | 12 | x |\n| 👩‍👩‍👧 | 5 |\n";
    let blocks = phone_words::whole_reply(source, Tags::None, &Alone);
    let phone_words::Block::Table {
        columns,
        head,
        rows,
        ..
    } = &blocks[0]
    else {
        panic!("{blocks:?}");
    };
    let copied = phone_words::table(columns, head, rows);
    let lines: Vec<&str> = copied.split('\n').collect();
    assert_eq!(
        lines,
        [
            "Name   n  mid",
            "────  ──  ───",
            "e\u{301}a    12   x ",
            "👩‍👩‍👧      5     ",
        ]
    );
}

/// A page of its own has every block, and every line of each.
#[test]
fn nothing_is_left_out_of_a_whole_reply() {
    let long = "a line\n".repeat(300);
    let source = format!("{}```sh\n{long}```\n", "One.\n\n".repeat(450));
    let blocks = phone_words::whole_reply(&source, Tags::Ours, &Alone);
    assert_eq!(blocks.len(), 451);
    let phone_words::Block::Code { text, of, .. } = &blocks[450] else {
        panic!("code");
    };
    assert_eq!((text.text.lines().count(), *of), (300, None));
}
