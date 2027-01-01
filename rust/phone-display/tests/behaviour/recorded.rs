//! Every recorded card, made with everything that belongs to its call and with less.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Arc;

use phone_display::*;
use serde_json::json;

use crate::phone::{Phone, chat, want};
use crate::support::{Set, aft, bytes, magic_context, picture, providers, words};

/// The rows of all calls of a set that have a card, as lines of a table: the call, what stands at its left side, and what at
/// its right.
fn rows(set: &Set) -> String {
    let mut phone = Phone::of(set);
    let pins: Vec<&str> = set
        .calls
        .iter()
        .filter_map(|(_, pin, _)| pin.as_deref())
        .collect();
    phone.opens(&pins);
    let wants = set.calls.iter();
    let wants = wants.map(|(key, pin, call)| want(key, pin.as_deref(), call.clone(), true));
    phone.shows_rows(wants.collect());
    phone.comes_to_rest();
    let mut out = String::new();
    for (key, ..) in &set.calls {
        let row = phone.row(key);
        let Some(card) = &row.card else {
            writeln!(out, "{key} | plain").unwrap();
            continue;
        };
        let sign = if card.failed { "!" } else { "" };
        let end = card.end.as_ref();
        let end = end.map_or("(the plain word)".to_owned(), |end| words(&end.parts));
        let RowCard { title, detail, .. } = &**card;
        writeln!(
            out,
            "{key} | {sign}{:?} | {title} | {detail} | {end}",
            card.sign
        )
        .unwrap();
    }
    out
}

fn is_same(rows: &str, expected: &str) {
    let expected: Vec<&str> = expected.trim().lines().map(str::trim).collect();
    let rows: Vec<&str> = rows.trim().lines().map(str::trim).collect();
    assert_eq!(rows, expected, "\n{}\n", rows.join("\n"));
}

#[test]
fn the_samples_are_the_recorded_ones() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
    let mut seen = 0;
    let mut check = |folder: &str| {
        let sums = std::fs::read_to_string(format!("{folder}/SHA256SUMS")).unwrap();
        for line in sums.lines() {
            let (sum, name) = line.split_once("  ").expect("a sum and a name");
            let name = name.trim_start_matches("./");
            let bytes = std::fs::read(format!("{folder}/{name}")).expect(name);
            let digest = occipital_registry::sha256_digest(&bytes);
            assert_eq!(digest, format!("sha256:{sum}"), "{name}");
            seen += 1;
        }
    };
    check(folder);
    for set in std::fs::read_dir(folder).unwrap() {
        let set = set.unwrap().path();
        if set.is_dir() {
            check(set.to_str().unwrap());
        }
    }
    assert_eq!(seen, 392);
}

#[test]
fn the_rows_of_code_tools_say_what_was_found() {
    is_same(
        &rows(&aft()),
        r#"
        bash-kill-already-finished | Terminal | Finish a short synthetic command |  | Already finished
        bash-kill-not-stopped | Terminal | Wait for a task whose outcome is unknown |  | Not stopped
        bash-kill-stopped | Terminal | Wait in the background for the samples |  | Stopped
        bash-status-exit-0 | Terminal | Finish a short synthetic command |  | Exit 0
        bash-status-exit-101 | Terminal | Finish a short synthetic command |  | Exit 101
        bash-status-not-found | !Terminal | bash-0000000000000000 |  | Not found
        bash-status-running | Terminal | Wait in the background for the samples |  | Running
        bash-status-stopped | Terminal | Wait in the background for the samples |  | Stopped
        bash-watch-exit-0 | Terminal | Finish after a short wait |  | Exit 0
        bash-watch-still-running | Terminal | Print a line, then keep running |  | Still running
        bash-watch-timed-out | Terminal | Wait in the background for the samples |  | Timed out
        glob-files | Search | **/*.rs |  | 1 file
        glob-no-files | Search | **/*.zig |  | 0+ files
        grep-matches | Search | fn  | src | 3 matches in 1 file
        grep-no-matches | Search | never_present_needle |  | No matches
        outline-file | File | display.rs | src | 3 symbols
        outline-files | File | src |  | 2 files
        outline-folder | File | src |  | 1+ files
        outline-not-found | !File | missing.rs | src | Not found
        read-failed | !File | display.rs | src | Failed
        read-file | File | display.rs | src | 40 lines
        read-folder | File | src |  | 2 entries
        read-issue | File | Issue #1919 | cortexkit/aft | 12 comments
        read-lines | File | display.rs | src | lines 10–20
        read-not-allowed | !File | notes.txt | srv/shared | Not allowed
        read-not-found | !File | missing.rs | src | Not found
        read-one-line | File | display.rs | src | line 5
        read-picture | File | shot.png | docs | 4×3
        read-pull-request | File | Pull request #1966 | cortexkit/aft | 1 comment
        search-no-results | Search | never_present_needle | src | 0+ results
        search-results | Search | retire | src | 1+ results
        zoom-symbols | File | publish and 2 more | display.rs | 3 symbols
        "#,
    );
}

#[test]
fn the_rows_of_commands_and_changes_say_how_they_ended() {
    is_same(
        &rows(&providers()),
        r#"
        bash-finished | Terminal | Finish a synthetic background command successfully |  | (the plain word)
        bash-failed | !Terminal | Finish a synthetic background command with exit 23 |  | (the plain word)
        bash-running | Terminal | Emit synthetic output and wait for the running sample |  | (the plain word)
        bash-stopped | Terminal | Wait until the person stops this synthetic command |  | (the plain word)
        edit | Edit | example.txt | src | +1 −1
        edit-hashline-move | Edit | after.txt |  | rename
        edit-hashline-put | Edit | before.txt |  | +1 −1
        edit-hashline-patch | Edit | 2 files |  | +0 −2
        write | Edit | new.txt | src | +2 −0
        read-30-lines | plain
        apply-patch | Edit | 2 files |  | +2 −2
        synthetic-runner:browser_use-finished | Globe | Navigate | finished.example.test | Done
        synthetic-runner:browser_use-refused | !Globe | Navigate | refused.example.test | Refused
        synthetic-runner:computer_use-finished | Window | Type | syntheticnotes | Done
        synthetic-runner:computer_use-refused | !Window | Press | syntheticnotes | Refused
        "#,
    );
}

#[test]
fn the_rows_of_what_a_fonso_keeps_in_mind() {
    is_same(
        &rows(&magic_context()),
        r#"
        ctx_expand-0-green | Reader | Opened earlier history · messages 120 to 121 |  | (the plain word)
        ctx_expand-0-red | !Reader | Requested earlier history · messages 120 to 245 |  | (the plain word)
        call_2 | plain
        ctx_keep-0-green | Stamp | Kept 2 items · 2 skipped |  | (the plain word)
        ctx_keep-0-red | !Stamp | Requested context retention |  | (the plain word)
        call_5 | plain
        ctx_memory-0-green | Memory | Merged memories |  | (the plain word)
        ctx_memory-0-red | !Memory | Requested a memory operation |  | (the plain word)
        call_8 | plain
        ctx_note-0-green | Checklist | Read notes |  | (the plain word)
        ctx_note-0-red | !Checklist | Requested a note operation |  | (the plain word)
        call_11 | plain
        ctx_note-1-green | Checklist | Read notes |  | (the plain word)
        ctx_note-1-red | !Checklist | Requested a note operation |  | (the plain word)
        call_14 | plain
        ctx_reduce-0-green | Stamp | Stamped 3 items · 1 from this call · 4 skipped |  | (the plain word)
        ctx_reduce-0-red | !Stamp | Requested stamping |  | (the plain word)
        call_17 | plain
        ctx_search-0-green | Search | Searched the archive · 6 results |  | (the plain word)
        ctx_search-0-red | !Search | Requested an archive search |  | (the plain word)
        call_20 | plain
        "#,
    );
}

/// Views that only have words for a call, and nothing to draw it with.
#[test]
fn a_view_without_a_template_leaves_the_plain_row() {
    let sets = [
        ("basal-tool-views-v4", "01-page", "02-views", "03-records"),
        (
            "search-views-v3",
            "00-page",
            "01-views",
            "02-records-running",
        ),
        (
            "search-views-v3",
            "00-page",
            "01-views",
            "03-records-finished",
        ),
    ];
    for (set, page, views, records) in sets {
        let set = Set::read(set, page, views, records);
        assert!(set.calls.len() > 7);
        let rows = rows(&set);
        assert!(rows.lines().all(|row| row.ends_with("| plain")), "{rows}");
    }
}

/// Everything that a page of this call can know.
fn page_call(set: &Set, key: &str, pin: Option<&str>, call: &Call) -> PageCall {
    let reads = set
        .reads
        .get(key)
        .map(|(name, value)| (name.clone(), Answer::Ready(Arc::new(value.clone()))));
    let output = set.outputs.get(key).map_or("one\ntwo\n", String::as_str);
    PageCall {
        name: key.into(),
        pin: pin.map(Pin::from),
        call: Arc::new(call.clone()),
        output: Some(output.into()),
        detail: set.details.get(key).cloned().map(Arc::new),
        live: None,
        media: vec![picture("p1")],
        reads: reads.into_iter().collect(),
        title: None,
        zone: "Europe/Madrid".into(),
        can_open: Arc::default(),
        words: None,
        rest: Rest::Nothing,
        tool: None,
    }
}

fn page_of(phone: &mut Phone, call: PageCall) -> Page {
    phone.event(Event::Page(chat(), None));
    phone.screens.get_mut(&chat()).unwrap().page = None;
    phone.event(Event::Page(chat(), Some(call.into())));
    phone.comes_to_rest();
    phone.screen().page.clone().expect("a page")
}

/// The kinds of the parts of a page, in one line each.
fn outline(page: &Page) -> String {
    let Page::Card(card) = page else {
        return format!("{page:?}");
    };
    let parts = card.parts.iter().map(|part| {
        let what = match &part.shows {
            Shows::Title { title, detail } => format!("Title {title:?} {detail:?}"),
            Shows::Text(text) => format!("Text {:?} {:?}", text.source.text, text.tone),
            Shows::Source(source) => format!(
                "{:?}{} {:?}",
                source.kind,
                if source.folds { " folded" } else { "" },
                source.text
            ),
            Shows::Hint(text) => format!("Hint {text:?}"),
            Shows::Facts { facts } => {
                let facts = facts.iter().map(|fact| {
                    let Fact {
                        label,
                        text,
                        detail,
                    } = fact;
                    format!("{label}: {text} ({detail})")
                });
                format!("Facts {}", facts.collect::<Vec<_>>().join(", "))
            }
            Shows::Changes(changes) => {
                let files = changes.files.iter().map(|file| {
                    let lines = file.places.iter().flat_map(|place| &place.lines);
                    let lines = lines.map(|line| {
                        let number = line.old.or(line.new).unwrap_or(0);
                        format!("{:?} {number} {:?}", line.kind, line.text)
                    });
                    let FileChange {
                        path,
                        added,
                        removed,
                        ..
                    } = file;
                    let lines: Vec<_> = lines.collect();
                    format!("{path:?} +{added} -{removed}: {}", lines.join(", "))
                });
                format!("Changes {}", files.collect::<Vec<_>>().join("; "))
            }
            Shows::Matches(matches) => {
                let groups = matches.groups.iter().map(|group| {
                    let lines = group
                        .lines
                        .iter()
                        .map(|line| format!("{:?} {:?} {:?}", line.number, line.text, line.marks));
                    let lines: Vec<_> = lines.collect();
                    format!(
                        "{:?} {:?} [{}]",
                        group.title,
                        group.detail,
                        lines.join("; ")
                    )
                });
                let groups: Vec<_> = groups.collect();
                format!(
                    "Matches {:?} of {:?}: {}",
                    matches.shown,
                    matches.total,
                    groups.join("; ")
                )
            }
            Shows::Callout { tone, title, text } => format!("Callout {tone:?} {title:?} {text:?}"),
            other => format!("{other:?}"),
        };
        match part.inside {
            Some(inside) => format!("  in {inside}: {what}"),
            None => what,
        }
    });
    parts.collect::<Vec<_>>().join("\n")
}

fn page(set: &Set, key: &str) -> String {
    let mut phone = Phone::of(set);
    phone.opens(&[]);
    let calls: BTreeMap<_, _> = (set.calls.iter())
        .map(|(key, pin, call)| (key.as_str(), (pin.as_deref(), call)))
        .collect();
    let (pin, call) = calls[key];
    outline(&page_of(&mut phone, page_call(set, key, pin, call)))
}

#[test]
fn the_page_of_a_change_has_its_lines() {
    is_same(
        &page(&providers(), "edit"),
        r#"
        Title "Edit" "Applied · 1 change · +1 −1"
        Changes "" +1 -1: Gone 1 "old synthetic text", New 1 "new synthetic text"
        "#,
    );
}

#[test]
fn the_page_of_a_command_has_what_it_printed() {
    is_same(
        &page(&providers(), "bash-failed"),
        r#"
        Title "Finish a synthetic background command with exit 23" ""
        Text "Command" Plain
        Code { language: None } "printf 'synthetic background failure'; printf 'synthetic failure stderr\\n' >&2; exit 23"
        Text "Exit 23" Bad
        Printing { task: Some("bash-a3a18b70d09fc282") }
        in 4: Text "synthetic background failure" Plain
        in 4: Text "synthetic failure stderr" Bad
        in 4: Text "Output · 2 lines" Plain
        in 4: Code { language: None } "one\ntwo"
        "#,
    );
}

#[test]
fn the_page_of_a_patch_has_all_its_files() {
    is_same(
        &page(&providers(), "apply-patch"),
        r#"
        Title "Patch" "Applied · 2 changes · +2 −2"
        Changes "src/first.txt" +1 -1: Gone 1 "first old", New 1 "first new"
        Changes "src/second.txt" +1 -1: Gone 1 "second old", New 1 "second new"
        "#,
    );
}

#[test]
fn the_page_of_a_refused_step_says_so() {
    is_same(
        &page(&providers(), "synthetic-runner:browser_use-refused"),
        r#"
        Title "Navigate" "refused.example.test"
        Callout Bad "Refused: approval declined" ""
        Facts Did: Navigate (), In: refused.example.test (https://refused.example.test), Ended: Refused (consent_declined), Waited: Not at all ()
        Hint "Cerebellum keeps what was done and how it ended, never what was on the page. What the Alfonso got back is under Raw."
        "#,
    );
}

#[test]
fn the_page_of_a_search_marks_what_was_found() {
    is_same(
        &page(&magic_context(), "ctx_search-0-green"),
        r#"
        Matches Some(6) of Some(8): "Memory 7" "" [None "éclair and notes" [(0, 6)]]; "Note 9" "" [None "A brief menu update" []]; "Primer 17" "" [None "éclair and notes" [(0, 6)]]; "Message 120" "" [None "A brief menu update" []]; "Earlier work" "" [None "A brief menu update" []]; "Draft menu" "" [None "éclair and notes" [(0, 6)]]
        "#,
    );
}

#[test]
fn the_page_of_notes_has_what_was_read_for_it() {
    is_same(
        &page(&magic_context(), "ctx_note-0-green"),
        r#"
        Facts Current text for item: 9 (), Current status: pending ()
        Plain folded "Current note text."
        Hint "Item 10 is not available now."
        Hint "Stored tool reply"
        Plain folded "The stored note reply."
        "#,
    );
}

/// With everything, and without each thing that may be missing. There's a page each time, because a maker has to be ready for
/// that, and it never says more than what is there.
#[test]
fn every_recorded_page_can_do_with_less() {
    let mut pages = 0;
    for set in [aft(), providers(), magic_context()] {
        let mut phone = Phone::of(&set);
        phone.opens(&[]);
        for (key, pin, call) in &set.calls {
            let has_page = (pin.as_ref()).is_some_and(|pin| set.views[pin].get("page").is_some());
            let whole = page_call(&set, key, pin.as_deref(), call);
            let mut without = vec![whole.clone(); 6];
            without[1].output = None;
            without[2].detail = None;
            without[3].reads.clear();
            let less = |change: fn(&mut Call)| {
                let mut call = call.clone();
                change(&mut call);
                Arc::new(call)
            };
            without[4].call = less(|call| call.completion = None);
            without[5].call = less(|call| {
                call.record = None;
                call.completion = None;
            });
            for (nth, call) in without.into_iter().enumerate() {
                let page = page_of(&mut phone, call);
                if has_page {
                    assert!(
                        matches!(page, Page::Card(_)),
                        "{key} without {nth}: {page:?}"
                    );
                    pages += 1;
                } else {
                    assert_eq!(page, Page::Plain, "{key}");
                }
            }
        }
    }
    assert!(pages > 300, "{pages}");
}

/// The same for the rows, with the height that they have before anything is known.
#[test]
fn every_recorded_row_has_its_height_before_its_record() {
    for set in [aft(), providers(), magic_context()] {
        let mut phone = Phone::of(&set);
        phone.opens(&[]);
        let mut cards = 0;
        for (key, pin, call) in &set.calls {
            let mut before = call.clone();
            (before.record, before.completion, before.end) = (None, None, None);
            before.runs = true;
            let mut held = call.clone();
            held.completion = None;
            // It stays on the screen from the first to the last, so the phone looks at its height each time.
            for call in [before, held, call.clone()] {
                phone.shows_rows(vec![want(key, pin.as_deref(), call, true)]);
                phone.comes_to_rest();
            }
            cards += usize::from(phone.row(key).card.is_some());
        }
        assert!(cards >= 14, "{cards}");
    }
}

/// The answers as they were recorded, byte for byte, through every kind of them.
#[test]
fn the_recorded_questions_are_asked_and_answered() {
    let set = "tool-display-v12";
    let request = |file: &str| -> serde_json::Value {
        serde_json::from_slice(&bytes(set, &format!("{file}.request"))).unwrap()
    };
    let asked = request("02-views");
    let pins: Vec<&str> = (asked["params"]["pins"].as_array().unwrap().iter())
        .map(|pin| pin.as_str().unwrap())
        .collect();
    let mut phone = Phone::with(BTreeMap::new(), BTreeMap::new());
    phone.opens(&pins);
    let (question, _, ask) = phone.away.remove(0);
    assert_eq!(ask.operation, asked["method"]);
    let params: serde_json::Value = serde_json::from_str(&ask.params).unwrap();
    assert_eq!(params, asked["params"]);
    phone.event(Event::Answered(
        question,
        Some(Body(bytes(set, "02-views"))),
    ));

    // Two views with two templates each. Only one of the four was recorded.
    assert_eq!(phone.away.len(), 4);
    let asked = request("04-template");
    for (question, _, ask) in std::mem::take(&mut phone.away) {
        let params: serde_json::Value = serde_json::from_str(&ask.params).unwrap();
        let is_it = params == asked["params"];
        let file = if is_it {
            "04-template"
        } else {
            "11-template-not-found"
        };
        phone.event(Event::Answered(question, Some(Body(bytes(set, file)))));
    }
    assert_eq!(phone.store.templates.len(), 1);
    assert_eq!(phone.store.views.len(), 2);
    phone.comes_to_rest();

    let set = Set::read(set, "01-page-with-call-keys", "02-views", "05-records");
    let (_, pin, call) = set.calls[0].clone();
    phone.shows_rows(vec![want("ls", pin.as_deref(), call.clone(), true)]);
    assert_eq!(
        words(&phone.card("ls").end.as_ref().unwrap().parts),
        "Running"
    );
    let completed = Call {
        completion: Some(Arc::new(json!({ "exitCode": 0, "outcome": "success" }))),
        ..call
    };
    phone.shows_rows(vec![want("ls", pin.as_deref(), completed, true)]);
    assert_eq!(words(&phone.card("ls").end.as_ref().unwrap().parts), "Done");

    // The next opening names what the phone has, and what has no card.
    phone.asked.clear();
    phone.opens(&pins);
    let params: serde_json::Value = serde_json::from_str(&phone.asked[0].params).unwrap();
    assert_eq!(params["held"], json!({ pins[0]: 1, pins[1]: 0 }));
    assert_eq!(params["pins"].as_array().unwrap().len(), 5);
}
