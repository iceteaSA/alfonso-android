//! What a stranger's template can't do.

use std::sync::Arc;

use phone_display::*;
use serde_json::{Value, json};

use crate::iphone::{PIN, ROW, phone_with};
use crate::phone::{Phone, chat, makers, want};
use crate::support::{aft, command, magic_context, providers, recorded, template, view, words};

pub fn page_call(input: Value) -> PageCall {
    PageCall {
        name: "call".into(),
        pin: Some(PIN.into()),
        call: Arc::new(command(input)),
        output: None,
        detail: None,
        live: None,
        media: Vec::new(),
        reads: std::collections::BTreeMap::new(),
        title: None,
        zone: "Europe/Madrid".into(),
        can_open: Arc::new(CanOpen {
            fonsos: ["agent_1".to_owned()].into(),
            shells: ["bash-1".to_owned()].into(),
            works: Works::new(Arc::new(["wi_1".to_owned(), "wi_7".to_owned()].into())),
            files: Default::default(),
        }),
        words: None,
        rest: Rest::Nothing,
        tool: None,
    }
}

/// The page that this template makes of a call.
pub fn page(source: &str, call: PageCall) -> Page {
    let page = template("tool_page", source);
    let views = [(PIN.to_owned(), view(1, None, Some(&page.0)))].into();
    let mut phone = Phone::with(views, [page].into());
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    phone.event(Event::Page(chat(), Some(call.into())));
    phone.comes_to_rest();
    phone.screen().page.clone().expect("a page")
}

pub fn parts(source: &str, input: Value) -> Vec<Shows> {
    match page(source, page_call(input)) {
        Page::Card(card) => card.parts.iter().map(|part| part.shows.clone()).collect(),
        other => panic!("{other:?} for {source}"),
    }
}

/// The row that this template makes of a call.
pub fn row(source: &str, call: Call) -> Row {
    let mut phone = phone_with(template("tool_row", source));
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), call, true)]);
    phone.row("call").clone()
}

#[test]
fn a_link_in_words_is_only_its_words() {
    let source = "Read [the news](https://example.com/news) now.";
    let shows = parts(source, json!({}));
    let [Shows::Words(all)] = &shows[..] else {
        panic!("{shows:?}");
    };
    let text = "Read the news now.".to_owned();
    let look = Look::default();
    assert_eq!(all.pieces, [Piece::Words { text, look }]);
}

#[test]
fn a_tap_opens_only_the_apps_own_pages() {
    let cases = [
        ("ask_1", Some(Opens::Question("ask_1".into()))),
        ("https://example.com", None),
        ("peer:agent_1", Some(Opens::Fonso("agent_1".into()))),
        ("peer:agent_2", None),
        ("shell:bash-1", Some(Opens::Shell("bash-1".into()))),
        ("shell:bash-2", None),
        ("wi_7", Some(Opens::Work("wi_7".into()))),
        ("wi_8", None),
        ("tel:123", None),
    ];
    for (id, expected) in cases {
        let source = "<Hint text=\"Here\" />\n\n<OpenItem id={input.id} label=\"Open\" />";
        let shows = parts(source, json!({ "id": id }));
        let label = "Open".to_owned();
        let expected = expected.map(|opens| Shows::Opens { opens, label });
        // What can't be opened isn't there at all.
        assert_eq!(shows.get(1), expected.as_ref(), "{id}");
    }
}

#[test]
fn a_page_that_is_the_apps_own_is_opened_only_if_it_can_be() {
    let source = "<AppPage id={input.id} />";
    let opened = |id: &str| page(source, page_call(json!({ "id": id })));
    assert_eq!(opened("art_1"), Page::Goes(Opens::Artifact("art_1".into())));
    for id in ["", "peer:agent_2", "https://example.com"] {
        assert_eq!(opened(id), Page::Plain, "{id}");
    }
}

#[test]
fn what_nobody_sees_is_shown_as_a_code() {
    let input = json!({ "command": "rm\u{202E}txt.exe\u{200B}" });
    let row = row(ROW, command(input.clone()));
    assert_eq!(makers(&row).title, "rm⟨U+202E⟩txt.exe⟨U+200B⟩");
    let shows = parts("<Hint text={input.command} />", input);
    assert_eq!(shows, [Shows::Hint("rm⟨U+202E⟩txt.exe⟨U+200B⟩".into())]);
}

#[test]
fn long_texts_are_cut() {
    let long = "word ".repeat(10_000);
    let input = json!({ "command": long });
    let row = row(ROW, command(input.clone()));
    let title = &makers(&row).title;
    assert_eq!(title.chars().count(), 201);
    assert!(title.ends_with('…'));
    assert_eq!(row.form.below, Below::Code { lines: 2 });

    let shows = parts(r#"<CodeBlock codeString={input.command} />"#, input);
    let [Shows::Source(source)] = &shows[..] else {
        panic!("{shows:?}");
    };
    assert_eq!(source.text.chars().count(), 2_001);
}

/// Half a second of work for every row would stop the whole chat.
#[test]
fn a_template_that_never_ends_makes_the_plain_row() {
    let source = r#"export const many = Map(Range(0, 9999), a => Map(Range(0, 9999), b => a * b))

<ToolHeader icon="tool" title={Text(Len(many))} />"#;
    assert_eq!(row(source, command(json!({}))).card, None);
}

#[test]
fn a_call_that_failed_is_red_whatever_its_maker_thinks() {
    let mut call = recorded(
        command(json!({ "command": "ls" })),
        json!({ "exitCode": 0 }),
    );
    call.end = Some(End::Answered { failed: true });
    let source = r#"<ToolHeader icon="tool" title={input.command} failed={false} />"#;
    let card = makers(&row(source, call));
    assert!(card.failed);
}

/// The question that a call asked stands in its plain row. A maker's preview never takes its place.
#[test]
fn the_plain_rows_own_text_below_stays() {
    let mut call = recorded(
        command(json!({ "command": "ls" })),
        json!({ "exitCode": 0 }),
    );
    call.plain_below = 2;
    let row = row(ROW, call);
    assert_eq!(row.form.below, Below::Lines { count: 2 });
    assert_eq!(makers(&row).below, None);
}

/// A record can be here before the result. Then the card doesn't say yet how it ended, and shows what the start says.
#[test]
fn a_record_before_the_result_says_nothing_yet() {
    let mut call = recorded(
        command(json!({ "command": "ls" })),
        json!({ "exitCode": 0 }),
    );
    (call.end, call.runs) = (None, true);
    let made = row(ROW, call.clone());
    let card = makers(&made);
    assert_eq!((&card.end, &card.below), (&None, &Some(Vec::new())));
    // Nobody says that it runs, and it has no result.
    call.runs = false;
    assert_eq!(row(ROW, call.clone()).card, None);
    // Its turn is over, and it never got one.
    call.end = Some(End::Unanswered("stopped".into()));
    assert_eq!(makers(&row(ROW, call.clone())).end, None);
    call.end = Some(End::Answered { failed: false });
    let card = makers(&row(ROW, call));
    assert_eq!(words(&card.end.as_ref().unwrap().parts), "Done");
}

/// Every template that was recorded, with each of its parts in turn as one that isn't known here.
#[test]
fn a_template_with_one_unknown_part_is_the_plain_one() {
    let mut made = 0;
    for set in [aft(), providers(), magic_context()] {
        for (key, pin, call) in &set.calls {
            let Some(pin) = pin else { continue };
            let digest = &set.views[pin]["row"];
            let Some(body) = digest.as_str().and_then(|digest| set.templates.get(digest)) else {
                continue;
            };
            let body: Value = serde_json::from_slice(body).unwrap();
            let source = body["result"]["template"]["source"].as_str().unwrap();
            let is_part = |at: &usize| {
                let next = source.as_bytes().get(at + 1);
                source.as_bytes()[*at] == b'<' && next.is_some_and(u8::is_ascii_uppercase)
            };
            for at in (0..source.len()).filter(is_part) {
                let strange = format!("{}<New{}", &source[..at], &source[at + 1..]);
                assert_eq!(row(&strange, call.clone()).card, None, "{key}: {strange}");
                made += 1;
            }
        }
    }
    assert!(made > 80, "{made}");
}
