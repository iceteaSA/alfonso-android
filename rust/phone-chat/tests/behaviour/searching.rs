//! Finding a message of the chat by its words.

use phone_chat::{
    Aim, Event, Failure, Finding, Goal, Looking, Number, Search, SearchAct, Speaker, refused,
};
use serde_json::{Value, json};

use crate::desk::{Desk, page_with};
use crate::phone::{PAGE, STUDIO};
use crate::world::World;
use phone_chat::fakes::{Chat, Computer};

const SEARCH: &str = "context.search";

fn desk() -> Desk {
    let mut desk = Desk::open("ses", "s", &page_with(&[]));
    desk.give(Event::Search(SearchAct::Open(PAGE.into())));
    assert_eq!(shown(&desk).state, Finding::Nothing);
    desk
}

fn shown(desk: &Desk) -> &Search {
    desk.over.search.as_ref().expect("an open search")
}

fn types(desk: &mut Desk, words: &str) {
    desk.give(Event::Search(SearchAct::Types(words.into())));
}

fn hit(message: &str, snippet: &str, ranges: Value) -> Value {
    json!({
        "session": {"runner": "thalamus-harness", "harness": "ses", "session": "s"}, "source": "message",
        "message_id": message, "role": "assistant", "at_ms": 1_800_000_000_000_i64, "snippet": snippet, "match_ranges": ranges,
    })
}

fn asked(desk: &mut Desk, words: &str) -> Number {
    types(desk, words);
    desk.wait(300);
    desk.take(SEARCH).0
}

#[test]
fn recorded_causes_do_not_change_a_search_refusal() {
    let sample: Value = serde_json::from_slice(include_bytes!(
        "fixtures/mc-causes-v1/search_unreadable.json"
    ))
    .unwrap();
    assert_eq!(sample["request"]["method"], SEARCH);
    let response = &sample["response"]["error"];
    let code = response["code"].as_str().unwrap();
    let message = response["message"].as_str().unwrap();
    let detail = response["detail"].clone();
    let mut before = detail.clone();
    assert!(before.as_object_mut().unwrap().remove("causes").is_some());
    let run = |detail| {
        let mut desk = desk();
        let number = asked(&mut desk, "hello");
        desk.answer(number, Err(refused(code, message, Some(detail))));
        assert_eq!(shown(&desk).state, Finding::Failed);
        shown(&desk).clone()
    };
    assert_eq!(run(before), run(detail));
}

#[test]
fn the_question_goes_out_after_the_last_letter_and_a_newer_one_ends_it() {
    let mut desk = desk();
    for words in ["r", "ra", "ram"] {
        types(&mut desk, words);
        desk.wait(299);
        assert!(
            desk.asked
                .iter()
                .all(|(_, operation, _)| *operation != SEARCH)
        );
    }
    types(&mut desk, " ramp ");
    desk.wait(300);
    assert_eq!(shown(&desk).state, Finding::Looking);
    let (number, params) = desk.take(SEARCH);
    let session = json!({"runner": "thalamus-harness", "harness": "ses", "session": "s"});
    assert_eq!(
        params,
        json!({"query": "ramp", "scope": {"session": session}, "sources": ["message"]})
    );
    // Without the blanks around it, it's still the same question.
    types(&mut desk, "ramp");
    assert!(desk.given_up.is_empty());
    types(&mut desk, "ramps");
    assert_eq!(desk.given_up, [number]);
    types(&mut desk, "  ");
    desk.wait(10_000);
    assert_eq!(shown(&desk).state, Finding::Nothing);
    assert!(
        desk.asked
            .iter()
            .all(|(_, operation, _)| *operation != SEARCH),
        "nobody looks for nothing"
    );
}

#[test]
fn only_messages_of_this_chat_count_and_each_once() {
    let mut desk = desk();
    let number = asked(&mut desk, "ramp");
    let foreign = |key: &str, value: &str| {
        let mut hit = hit("m9", "a ramp", json!([]));
        hit["session"][key] = value.into();
        hit
    };
    let mut fact = hit("m9", "a ramp", json!([]));
    fact["source"] = "memory".into();
    let mut nameless = hit("", "a ramp", json!([]));
    nameless.as_object_mut().unwrap().remove("message_id");
    let mut mine = hit("m2", "Is the ramp steep?", json!([[7, 11]]));
    mine["role"] = "user".into();
    let hits = json!([
        hit("m1", "a ramp of 8 m", json!([[2, 6]])),
        foreign("session", "other"),
        foreign("harness", "pi"),
        foreign("runner", "broca"),
        fact,
        nameless,
        5,
        mine,
        hit("m1", "again the ramp", json!([])),
    ]);
    desk.answer(
        number,
        Ok(&json!({"result": {"hits": hits, "next_cursor": "c1"}})),
    );
    let search = shown(&desk).clone();
    let names: Vec<&str> = search.hits.iter().map(|hit| &*hit.message).collect();
    assert_eq!(
        (search.state, names, search.has_more),
        (Finding::Found, vec!["m1", "m2"], true)
    );
    assert_eq!(
        (search.hits[0].from, search.hits[1].from),
        (Speaker::Fonso, Speaker::You)
    );
    assert_eq!(
        (&*search.hits[0].words, &search.hits[0].marks[..]),
        ("a ramp of 8 m", &[(2, 6)][..])
    );
    assert_eq!(search.hits[0].at, Some(1_800_000_000_000));

    // The next page repeats one, and leads to itself.
    desk.give(Event::Search(SearchAct::More));
    let (number, params) = desk.take(SEARCH);
    assert_eq!(
        (&params["cursor"], &params["query"]),
        (&json!("c1"), &json!("ramp"))
    );
    let hits = json!([
        hit("m2", "Is the ramp steep?", json!([])),
        hit("m3", "the ramp", json!([]))
    ]);
    desk.answer(
        number,
        Ok(&json!({"result": {"hits": hits, "next_cursor": "c1"}})),
    );
    assert_eq!((shown(&desk).hits.len(), shown(&desk).has_more), (3, false));

    // Nothing found is an answer, too.
    let number = asked(&mut desk, "nothing");
    desk.answer(number, Ok(&json!({"result": {"hits": []}})));
    assert_eq!(
        *shown(&desk),
        Search {
            state: Finding::Found,
            hits: Vec::new(),
            has_more: false,
            gap: None,
        }
    );
}

#[test]
fn an_old_page_of_hits_is_read_from_the_start_once() {
    let mut desk = desk();
    let number = asked(&mut desk, "ramp");
    let first = json!({"result": {"hits": [hit("m1", "a", json!([]))], "next_cursor": "c1"}});
    desk.answer(number, Ok(&first));
    desk.give(Event::Search(SearchAct::More));
    let (number, _) = desk.take(SEARCH);
    let old = || refused("cursor_invalid", "the cursor is old", None);
    desk.answer(number, Err(old()));
    assert_eq!(
        shown(&desk).state,
        Finding::Looking,
        "the person hears nothing of it"
    );
    let (number, params) = desk.take(SEARCH);
    assert!(params.get("cursor").is_none());
    let hits = json!([hit("m1", "a", json!([])), hit("m2", "b", json!([]))]);
    desk.answer(
        number,
        Ok(&json!({"result": {"hits": hits, "next_cursor": "c2"}})),
    );
    assert_eq!(shown(&desk).hits.len(), 2);
    desk.give(Event::Search(SearchAct::More));
    let (number, _) = desk.take(SEARCH);
    desk.answer(number, Err(old()));
    assert_eq!(
        (shown(&desk).state, shown(&desk).hits.len()),
        (Finding::Failed, 2)
    );
    desk.wait(60_000);
    assert!(
        desk.asked
            .iter()
            .all(|(_, operation, _)| *operation != SEARCH)
    );
    desk.give(Event::Search(SearchAct::Again));
    desk.take(SEARCH);
}

#[test]
fn a_refusal_that_passes_can_be_tried_again_and_any_other_says_that_there_is_no_search() {
    let class = |class: &str| Some(json!({ "class": class }));
    let refusals = [
        (refused("store_unavailable", "", None), Finding::Failed),
        (refused("deadline_exceeded", "", None), Finding::Failed),
        (
            refused("something_new", "", class("transient")),
            Finding::Failed,
        ),
        (Failure::RouteDead, Finding::Failed),
        // The computer is being brought back from a backup, and the search is there again after that.
        (
            refused(
                "fed_target_unavailable",
                "",
                Some(json!({"host_reason": "restoring"})),
            ),
            Finding::Failed,
        ),
        (
            refused(
                "target_unavailable",
                "",
                Some(json!({"reason": "restoring"})),
            ),
            Finding::Failed,
        ),
        (
            refused("app_op_unavailable", "", None),
            Finding::NotAvailable,
        ),
        (refused("unknown_method", "", None), Finding::NotAvailable),
        (
            refused("session_not_found", "", None),
            Finding::NotAvailable,
        ),
        (refused("something_new", "", None), Finding::NotAvailable),
    ];
    for (refusal, state) in refusals {
        let mut desk = desk();
        let number = asked(&mut desk, "ramp");
        let what = format!("{refusal:?}");
        desk.answer(number, Err(refusal));
        assert_eq!(shown(&desk).state, state, "{what}");
        desk.give(Event::Search(SearchAct::Again));
        let (number, _) = desk.take(SEARCH);
        desk.answer(number, Ok(&json!({"result": {"hits": []}})));
        assert_eq!(shown(&desk).state, Finding::Found);
    }
    let mut desk = desk();
    let number = asked(&mut desk, "ramp");
    desk.give(Event::TooSlow { number });
    assert_eq!(shown(&desk).state, Finding::Failed);
}

#[test]
fn without_a_connection_it_says_so_and_asks_when_the_computer_is_back() {
    let mut desk = desk();
    let number = asked(&mut desk, "ramp");
    let hits = json!([hit("m1", "a", json!([]))]);
    desk.answer(
        number,
        Ok(&json!({"result": {"hits": hits, "next_cursor": "c1"}})),
    );
    desk.give(Event::Search(SearchAct::More));
    desk.take(SEARCH);
    desk.give(Event::Session {
        computer: STUDIO,
        session: None,
    });
    assert_eq!(
        (shown(&desk).state, shown(&desk).hits.len()),
        (Finding::Failed, 1)
    );
    desk.give(Event::Session {
        computer: STUDIO,
        session: Some(2),
    });
    let (_, params) = desk.take(SEARCH);
    assert_eq!(params["cursor"], "c1", "the page that was asked for");
    assert_eq!(shown(&desk).state, Finding::Looking);
}

#[test]
fn it_waits_until_somebody_knows_who_runs_the_chat() {
    let mut chat = Chat::new("ses", "one");
    chat.fill(4, || "the ramp".into());
    let key = chat.key.clone();
    let mut computer = Computer::with(chat);
    computer.runners.clear();
    let mut world = World::new(computer);
    world.open(Aim::Usual);
    world.give(Event::Search(SearchAct::Open(PAGE.into())));
    world.give(Event::Search(SearchAct::Types("ramp".into())));
    world.run(5_000);
    assert!(!world.asked.iter().any(|(operation, _)| operation == SEARCH));
    assert_eq!(
        world.phone.over.search.as_ref().unwrap().state,
        Finding::Looking
    );
    world.studio().runners.insert(key, "thalamus-pi".into());
    world.run(120_000);
    let (_, params) = world
        .asked
        .iter()
        .find(|(operation, _)| operation == SEARCH)
        .expect("a question");
    assert_eq!(
        params["scope"]["session"]["runner"], "thalamus-pi",
        "as Entorhinal has named it"
    );
    assert_eq!(world.phone.over.search.as_ref().unwrap().hits.len(), 3);
}

/// What the row of a hit shows, with the marked words in brackets.
fn marked(snippet: &str, words: &[&str]) -> String {
    let ranges: Vec<Value> = words
        .iter()
        .map(|word| {
            let at = snippet.find(word).expect("the word");
            json!([at, at + word.len()])
        })
        .collect();
    marked_at(snippet, ranges.into())
}

fn marked_at(snippet: &str, ranges: Value) -> String {
    let mut desk = desk();
    let number = asked(&mut desk, "x");
    desk.answer(
        number,
        Ok(&json!({"result": {"hits": [hit("m1", snippet, ranges)]}})),
    );
    let hit = shown(&desk).hits[0].clone();
    // The screen counts in UTF-16.
    let units: Vec<u16> = hit.words.encode_utf16().collect();
    let (mut out, mut at) = (String::new(), 0);
    for (from, to) in &hit.marks {
        let text =
            |from: usize, to: usize| String::from_utf16(&units[from..to]).expect("whole signs");
        out += &format!(
            "{}[{}]",
            text(at, *from as usize),
            text(*from as usize, *to as usize)
        );
        at = *to as usize;
    }
    out + &String::from_utf16(&units[at..]).unwrap()
}

#[test]
fn the_marks_stand_on_the_words_as_they_are_shown() {
    assert_eq!(
        marked("The lookout has a ramp of 8 m.", &["ramp"]),
        "The lookout has a [ramp] of 8 m."
    );
    assert_eq!(
        marked("## The **ramp** is `steep`", &["ramp", "steep"]),
        "The [ramp] is [steep]"
    );
    assert_eq!(
        marked("see [the ramp](https://a.example/ramp) there", &["ramp"]),
        "see the [ramp] there"
    );
    // One half of the word is bold, and the hit has the signs in it.
    assert_eq!(
        marked("the **ra**mp there", &["ra**mp"]),
        "the [ramp] there"
    );
    assert_eq!(marked("a&amp;b ramp", &["&amp;", "ramp"]), "a[&]b [ramp]");
    assert_eq!(
        marked("- one ramp\n- two\n\nthree", &["two\n\nthree"]),
        "one ramp [two three]"
    );
    assert_eq!(
        marked("👩\u{200D}🚀 ñandú 漢字 ramp", &["ramp"]),
        "👩\u{200D}🚀 ñandú 漢字 [ramp]"
    );
    assert_eq!(marked("a<b> ramp", &["ramp"]), "a<b> [ramp]");
    assert_eq!(
        marked("| a | ramp |\n|---|---|\n| b | c |", &["ramp"]),
        "a [ramp] b c"
    );
    // Two that touch are one, and nothing is marked in the address that nobody sees.
    assert_eq!(marked("ramps", &["ram", "mps"]), "[ramps]");
    assert_eq!(marked("[here](https://a.example/ramp)", &["ramp"]), "here");
}

#[test]
fn a_mark_never_runs_on_into_what_follows() {
    // Each of them ends a block, and the next one has nothing of it.
    assert_eq!(marked("ramp\n\nand on", &["ramp"]), "[ramp] and on");
    assert_eq!(marked("one ramp\nand on", &["ramp"]), "one [ramp] and on");
    assert_eq!(
        marked("```\nramp\non\n```\nand", &["ramp"]),
        "[ramp] on and"
    );
}

#[test]
fn a_place_that_makes_no_sense_marks_nothing_and_a_letter_is_marked_whole() {
    assert_eq!(
        marked_at(
            "ñandú",
            json!([[1, 3], [4, 99], [3, 3], [5, 4], ["a", 1], [2]])
        ),
        "ñandú"
    );
    // The accent is a sign of its own here and belongs to its letter.
    assert_eq!(marked_at("cafe\u{301}s", json!([[0, 4]])), "[cafe\u{301}]s");
    assert_eq!(marked_at("cafe\u{301}s", json!([[4, 7]])), "caf[e\u{301}s]");
}

/// One search of Magic Context, as it was recorded.
fn recorded(name: &str) -> Value {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/mc-app-read-samples-v42"
    );
    let file = std::fs::read(format!("{folder}/{name}.json")).expect("a recording");
    serde_json::from_slice(&file).expect("JSON")
}

/// Asks what the recording has asked, and gets its answer. `desk` has the answer before, if there was one.
fn plays(desk: Option<Desk>, name: &str) -> Desk {
    let recorded = recorded(name);
    play_recording(desk, &recorded, name)
}

fn play_recording(desk: Option<Desk>, recorded: &Value, name: &str) -> Desk {
    assert_eq!(recorded["request"]["method"], SEARCH);
    let asked = &recorded["request"]["params"];
    let is_first = desk.is_none();
    let mut desk = desk.unwrap_or_else(|| {
        let session = asked["scope"]["session"]["session"].as_str().unwrap();
        let mut desk = Desk::open("opencode2", session, &page_with(&[]));
        desk.give(Event::Search(SearchAct::Open(PAGE.into())));
        desk
    });
    if is_first {
        types(&mut desk, asked["query"].as_str().unwrap());
        desk.wait(300);
    } else {
        desk.give(Event::Search(SearchAct::More));
    }
    let (number, params) = desk.take(SEARCH);
    assert_eq!(params, *asked, "{name}");
    let answer = &recorded["response"];
    if let Some(error) = answer.get("error") {
        let code = error["code"].as_str().unwrap();
        let detail = error.get("detail").cloned();
        desk.answer(number, Err(refused(code, "", detail)));
    } else {
        desk.answer(number, Ok(answer));
    }
    desk
}

fn with_gap(name: &str) -> Value {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/mc-app-read-search-messages-lost-v1"
    );
    let file = std::fs::read(format!("{folder}/{name}.json")).expect("a recording");
    serde_json::from_slice(&file).expect("JSON")
}

const GAP_MESSAGE: &str =
    "Some older messages in this chat can't be searched because their saved copy can't be read.";

#[test]
fn a_recorded_search_gap_is_not_a_failure_with_or_without_hits() {
    for (name, count) in [("hits", 1), ("no-hits", 0)] {
        let mut desk = play_recording(None, &with_gap(name), name);
        let search = shown(&desk);
        assert_eq!(
            (search.state, search.hits.len(), search.has_more),
            (Finding::Found, count, false)
        );
        let gap = search.gap.as_ref().expect("the service reported a gap");
        assert!(
            gap.reasons.is_some(),
            "the shared reader kept the cause code"
        );
        assert_eq!(gap.message.as_deref(), Some(GAP_MESSAGE));
        if let Some(hit) = search.hits.first() {
            assert_eq!(hit.message, "hit-user-2");
            assert_eq!(hit.marks, [(6, 13)]);
        }
        desk.give(Event::Search(SearchAct::Again));
        assert!(
            desk.asked
                .iter()
                .all(|(_, operation, _)| *operation != SEARCH)
        );
    }
}

#[test]
fn a_recorded_search_gap_survives_paging_and_a_retryable_failure_but_not_new_words() {
    let first = with_gap("page-1");
    let second = with_gap("page-2");
    let mut without_cause = second.clone();
    let response = without_cause["response"].as_object_mut().unwrap();
    response.remove("complete");
    response.remove("cause");
    for second in [&second, &without_cause] {
        let mut desk = play_recording(None, &first, "page-1");
        assert_eq!((shown(&desk).hits.len(), shown(&desk).has_more), (50, true));
        let gap = shown(&desk).gap.clone().expect("the first page's gap");
        desk.give(Event::Search(SearchAct::More));
        let (number, params) = desk.take(SEARCH);
        assert_eq!(params, second["request"]["params"]);
        assert_eq!(shown(&desk).gap.as_deref(), Some(gap.as_ref()));
        desk.answer(number, Err(Failure::RouteDead));
        assert_eq!(
            (shown(&desk).state, shown(&desk).hits.len()),
            (Finding::Failed, 50)
        );
        assert_eq!(shown(&desk).gap.as_deref(), Some(gap.as_ref()));
        desk.give(Event::Search(SearchAct::Again));
        let (number, retried) = desk.take(SEARCH);
        assert_eq!(params, retried);
        desk.answer(number, Ok(&second["response"]));
        let search = shown(&desk);
        assert_eq!((search.hits.len(), search.has_more), (57, false));
        assert_eq!(search.hits.last().unwrap().message, "page-57");
        assert_eq!(search.gap.as_deref(), Some(gap.as_ref()));

        types(&mut desk, "a different query");
        assert_eq!(
            (shown(&desk).state, shown(&desk).hits.len()),
            (Finding::Looking, 57)
        );
        assert!(
            shown(&desk).gap.is_none(),
            "only the old hits stay while looking"
        );
        desk.wait(300);
        let (number, _) = desk.take(SEARCH);
        desk.answer(number, Ok(&json!({"result": {"hits": []}})));
        assert_eq!(shown(&desk).state, Finding::Found);
        assert!(shown(&desk).gap.is_none());
    }
}

#[test]
fn a_search_only_expects_a_gap_when_the_answer_says_it_is_incomplete() {
    let cause = &with_gap("no-hits")["response"]["cause"];
    for body in [
        json!({"hits": []}),
        json!({"hits": [], "cause": cause}),
        json!({"hits": [], "complete": true, "cause": cause}),
        json!({"hits": [], "complete": false}),
        json!({"hits": [], "complete": false, "cause": 12}),
        json!({"hits": [], "complete": false, "cause": {"message": 8, "causes": [null]}}),
        json!({"hits": [], "complete": false, "cause": {"message": " \n "}}),
    ] {
        let incomplete = body["complete"] == false;
        let mut desk = desk();
        let number = asked(&mut desk, "nothing");
        desk.answer(number, Ok(&json!({"result": body})));
        assert_eq!(shown(&desk).state, Finding::Found);
        assert!(shown(&desk).hits.is_empty());
        assert_eq!(shown(&desk).gap.is_some(), incomplete);
        if let Some(gap) = &shown(&desk).gap {
            assert_eq!(gap.as_ref(), &phone_chat::SearchGap::default());
        }
    }
}

#[test]
fn the_recorded_searches_are_asked_like_this_and_read_like_this() {
    let desk = plays(None, "search-hits");
    let hits: Vec<_> = (shown(&desk).hits.iter())
        .map(|hit| (&*hit.message, hit.from, &*hit.words, hit.marks.clone()))
        .collect();
    let (you, fonso) = (Speaker::You, Speaker::Fonso);
    let mark = || vec![(6, 13)];
    assert_eq!(
        hits,
        [
            (
                "hit-user-1",
                you,
                "Amber compass sits on the quiet desk.",
                mark()
            ),
            (
                "hit-assistant-1",
                fonso,
                "Amber compass rests on the wooden shelf.",
                mark()
            ),
            (
                "hit-user-2",
                you,
                "Amber compass lies beside the paper map.",
                mark()
            ),
        ]
    );

    // Greek letters and a wave stand before the word: Magic Context counts bytes, and the screen UTF-16.
    let desk = plays(None, "search-markdown");
    let hit = &shown(&desk).hits[0];
    let units: Vec<u16> = hit.words.encode_utf16().collect();
    let [(from, to)] = hit.marks[..] else {
        panic!("{:?}", hit.marks)
    };
    assert_eq!(
        String::from_utf16(&units[from as usize..to as usize]).unwrap(),
        "compass"
    );
    assert!(
        hit.words.contains("κύμα 🌊") && !hit.words.contains("**"),
        "{}",
        hit.words
    );

    let desk = plays(None, "search-page-1");
    assert_eq!((shown(&desk).hits.len(), shown(&desk).has_more), (50, true));
    let desk = plays(Some(desk), "search-page-2");
    assert_eq!(
        (shown(&desk).hits.len(), shown(&desk).has_more),
        (57, false)
    );

    let states = [
        ("search-empty", Finding::Found),
        // Its next version says so while it can't read its messages for a moment.
        ("search-store-unavailable", Finding::Failed),
        ("search-session-not-found", Finding::NotAvailable),
    ];
    for (name, state) in states {
        let desk = plays(None, name);
        assert_eq!((shown(&desk).state, shown(&desk).hits.len()), (state, 0));
    }
}

#[test]
fn a_hit_leads_to_its_place_in_the_chat() {
    let mut chat = Chat::new("ses", "one");
    let mut nth = 0;
    chat.fill(300, || {
        nth += 1;
        if nth % 100 == 50 {
            format!("w{nth} ramp")
        } else {
            format!("w{nth}")
        }
    });
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(2_000);
    world.give(Event::Search(SearchAct::Open(PAGE.into())));
    world.give(Event::Search(SearchAct::Types("ramp".into())));
    world.run(1_000);
    let hits = world.phone.over.search.clone().unwrap().hits;
    let names: Vec<&str> = hits.iter().map(|hit| &*hit.message).collect();
    assert_eq!(names, ["m250", "m150", "m50"]);
    for hit in &hits {
        world.give(Event::LookFor {
            page: PAGE.into(),
            goal: Goal::Message {
                message: hit.message.clone(),
            },
            sent: None,
        });
        world.run(1_000);
        assert_eq!(world.phone.screen.facts.looking, Looking::No);
        let opened = world.phone.screen.opened.last().expect("a place");
        let phone_chat::Place::Row { key, .. } = &opened.at else {
            panic!("{opened:?}");
        };
        assert_eq!(world.phone.chats.message_of(key), Some(&*hit.message));
        let rows = world.phone.screen.rows.iter();
        let mut rows = rows.filter(|row| row.key == *key);
        assert!(crate::phone::text(rows.next().expect("its row")).contains("ramp"));
    }
}

/// The marks of a hit rely on it. It lives in `phone-documents`, beside what else knows where a letter ends.
#[test]
fn a_part_of_a_text_begins_and_ends_with_whole_letters() {
    let whole = |text: &str, from: usize, to: usize| {
        text[phone_documents::whole_letters(text, from..to)].to_owned()
    };
    // The accent is a sign of its own, and the letter before it has one byte.
    assert_eq!(whole("cafe\u{301}s", 0, 4), "cafe\u{301}");
    assert_eq!(whole("cafe\u{301}s", 4, 7), "e\u{301}s");
    assert_eq!(whole("cafes", 1, 3), "af");
    // Two that are joined to one: a woman, what joins, and a rocket.
    assert_eq!(whole("a👩\u{200D}🚀b", 1, 5), "👩\u{200D}🚀");
    assert_eq!(whole("a👩\u{200D}🚀b", 8, 13), "👩\u{200D}🚀b");
    assert_eq!(whole("", 0, 0), "");
}

/// The person taps a hit, looks at the chat there, and comes back to the list of hits. Meanwhile, and in the back of the app, nobody waits for an answer.
#[test]
fn a_covered_search_keeps_what_it_has_and_asks_for_nothing() {
    for (goes, comes) in [
        (
            Event::Search(SearchAct::Covered(true)),
            Event::Search(SearchAct::Covered(false)),
        ),
        (Event::Back, Event::Front),
    ] {
        let mut desk = desk();
        let number = asked(&mut desk, "harbour");
        let hits = json!({"hits": [hit("m1", "the harbour", json!([]))], "next_cursor": "more"});
        desk.answer(number, Ok(&hits));
        desk.give(Event::Search(SearchAct::More));
        let (more, _) = desk.take(SEARCH);
        desk.give(goes);
        assert!(desk.given_up.contains(&more));
        desk.wait(3_600_000);
        assert!(desk.asked.is_empty(), "{:?}", desk.asked);
        assert_eq!(shown(&desk).hits.len(), 1, "what was found stays");
        desk.give(comes);
        let (_, params) = desk.take(SEARCH);
        assert_eq!(params["cursor"], "more", "what was under way is asked anew");
    }
}
