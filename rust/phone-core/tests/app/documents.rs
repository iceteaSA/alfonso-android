//! Files, artifacts and pictures: from a link in a chat to the page, the folder on the storage, a video that plays while it
//! comes, and what another app gets.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::Mutex;

use phone_core::phone_documents::{
    Kind as Is, Opens, Picture, PictureKey, Row, Shows, Source, State, Stored, Trouble,
};
use phone_core::phone_notes::Document;
use phone_core::phone_question::{Attachment, AttachmentKind, Opens as Leads};
use phone_core::phone_words::Target;
use phone_core::{
    CopyIs, End, Filled, Kind, NotRun, OnDocument, OnLeaving, OpenDocument, OpenNotes, OpenPage,
    OpenedNotes, Refused, RowsFrom, TextIs, TextStands, VideoIsOver, View,
};

use crate::changing::Manner;
use crate::library::{
    KIB, MIB, artifact_at, chat_at, file_at, film, named, package, photo, png, row, sum_of, text,
};
use crate::sites::Site;
use crate::support::{DAY, HOUR, MINUTE, Random, SECOND, cases};
use crate::truth::key_of;
use crate::world::{World, member_of};
use crate::writing::{everybody_reads, writing};

/// A world with files. The app is open, and its computers answer.
pub fn world(computers: usize) -> World {
    let mut world = World::new(computers, 7);
    world.library.is_open = true;
    world.open();
    world.run(10 * SECOND);
    world
}

/// The notes that `cache.db` has, each with its file. The app must have ended.
pub fn notes_on_the_disk(world: &World) -> BTreeSet<String> {
    let opening = phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    };
    let opened = phone_store::open(opening).expect("nobody else has it");
    let notes = opened.cache.document_notes().expect("it can be read");
    notes.into_iter().map(|(file, _)| file).collect()
}

/// **The folder holds what its notes say and not one file more.**
pub fn the_folder_is_as_its_notes_say(world: &World) {
    assert!(!world.has_a_core());
    let files: BTreeSet<String> = world.document_files().into_keys().collect();
    let notes = notes_on_the_disk(world);
    assert_eq!(files, notes, "deleted by Android: {:?}", world.library.lost);
}

fn sent(artifact: &str) -> Picture {
    Picture {
        key: PictureKey::Sent {
            artifact: artifact.into(),
            message: "msg_1".into(),
        },
        size: None,
        bytes: None,
        is_video: false,
    }
}

// From the text to the page

#[test]
fn a_link_becomes_a_chip_and_a_tap_shows_the_file() {
    let mut world = world(1);
    let words = "Look at [the plan](/w/plan.rs:12), [nothing](/w/nothing.rs) and [the web](https://example.com).";
    world.library.has(0, "/w/plan.rs", text(1, 100 * KIB));
    world.library.counts_anew();
    world.rows_are_near(chat_at(0), vec![row("m1", words, vec![])]);
    world.settle();
    let links = |world: &World| {
        let row = &world.library.rows[&(chat_at(0), "m1".to_owned())];
        row.links
            .iter()
            .map(|(_, opens)| opens.clone())
            .collect::<Vec<_>>()
    };
    let [Opens::Not, Opens::Not, Opens::Web { .. }] = &links(&world)[..] else {
        panic!(
            "nobody has said yet that a file is there: {:?}",
            links(&world)
        );
    };
    world.run(SECOND);
    let [Opens::Document { source, line, .. }, Opens::Not, _] = &links(&world)[..] else {
        panic!("{:?}", links(&world));
    };
    assert_eq!(
        world.library.calls,
        [("operator.file_status".to_owned(), 1)].into()
    );

    world.open_document(named(source.clone(), *line));
    world.run(5 * SECOND);
    let page = world.document();
    let State::Ready {
        kind: Is::Text,
        line: Some(12),
        ..
    } = page.state()
    else {
        panic!("{:?}", page.news);
    };
    assert_eq!(
        page.lines[&12].text,
        "line 13 of 1 and more and more and more"
    );
    assert!(
        page.lines.contains_key(&1),
        "what stands above the line is there, too"
    );
    assert_eq!(world.shown_bytes(), text(1, 100 * KIB));
    // The first piece says how long it is, and the rest comes in one.
    assert_eq!(world.library.calls["operator.file_read"], 1);
    assert_eq!(world.library.calls["operator.file_read_range"], 1);
    world.end_core();
    the_folder_is_as_its_notes_say(&world);
}

#[test]
fn a_text_crosses_only_in_windows_that_the_screen_asks_for() {
    let mut world = world(1);
    let whole = text(3, 2 * MIB);
    let count = whole.iter().filter(|byte| **byte == b'\n').count() as u64 + 1;
    world.library.has(0, "/w/long.txt", whole);
    world.open_document(file_at(0, "/w/long.txt", Some(20_000)));
    world.run(30 * SECOND);
    let page = world.document();
    let number = page.text.expect("it's a text");
    let is = TextStands::Lines {
        count,
        section: 19_000..23_000,
        line: Some(20_000),
        has_changed: false,
    };
    assert_eq!(page.news.text.as_ref().map(|text| &text.is), Some(&is));
    assert_eq!(page.lines.keys().next(), Some(&19_800));
    assert_eq!(page.lines.len(), 400, "the line, and what's around it");

    let ask = |world: &mut World, from| {
        world.on_document(OnDocument::Rows { text: number, from });
        world.settle();
    };
    ask(&mut world, RowsFrom::At(20_200));
    ask(&mut world, RowsFrom::Before(19_800));
    assert_eq!(world.document().lines.len(), 800);
    // Beyond the section there's nothing until the person wants to see more.
    ask(&mut world, RowsFrom::Before(19_000));
    assert_eq!(world.document().lines.len(), 800);
    world.on_document(OnDocument::MoreAbove { number });
    world.settle();
    ask(&mut world, RowsFrom::Before(19_000));
    assert!(world.document().lines.contains_key(&18_999));
    // What was asked for about another text does nothing.
    world.on_document(OnDocument::Rows {
        text: number + 1,
        from: RowsFrom::At(22_000),
    });
    world.settle();
    assert!(!world.document().lines.contains_key(&22_000));
    // A screen that has lost the page begins anew.
    let given = world.core().next(Some(View::Document));
    assert_eq!(given, None);
    world.settle();
    assert_ne!(world.document().text, Some(number));
    assert_eq!(world.document().lines.len(), 400);
}

#[test]
fn markdown_comes_as_blocks_and_one_that_is_too_long_line_by_line() {
    let mut world = world(1);
    let words = "Some words of it. ".repeat(20);
    let paragraphs: String = (0..500)
        .map(|n| format!("## Part {n}\n\n{words}\n\n"))
        .collect();
    world.library.has(0, "/w/plan.md", paragraphs.into_bytes());
    let code = format!("# Code\n\n```\n{}```\n", "a line of it\n".repeat(10_000));
    world.library.has(0, "/w/code.md", code.into_bytes());
    world.open_document(file_at(0, "/w/plan.md", None));
    world.run(10 * SECOND);
    let page = world.document();
    let text = page.news.text.as_ref().expect("it's a text");
    assert_eq!(text.is, TextStands::Blocks { count: 1_000 });
    let first = page.blocks.len() as u64;
    assert!((1..=200).contains(&first));
    let text = text.number;
    world.on_document(OnDocument::Rows {
        text,
        from: RowsFrom::At(first),
    });
    world.on_document(OnDocument::Rows {
        text,
        from: RowsFrom::Before(1_000),
    });
    world.settle();
    let blocks = &world.document().blocks;
    assert!(blocks.contains_key(&first) && blocks.contains_key(&999));

    world.open_document(file_at(0, "/w/code.md", None));
    world.run(10 * SECOND);
    let page = world.document();
    assert!(matches!(
        page.state(),
        State::Ready {
            kind: Is::Markdown,
            ..
        }
    ));
    let text = page.news.text.as_ref().expect("it's a text");
    assert!(
        matches!(text.is, TextStands::Lines { count: 10_004, .. }),
        "{:?}",
        text.is
    );
    assert!(page.lines.len() <= 200 && page.blocks.is_empty());
}

// Closing, and what comes too late

#[test]
fn nothing_is_loaded_for_a_page_that_is_closed_at_any_moment() {
    for steps in 0..30 {
        let mut world = world(1);
        world
            .library
            .has_artifact(0, "art_00000001", None, text(1, 5 * MIB));
        world.open_document(artifact_at(0, "art_00000001"));
        world.run(steps * 120);
        world.show(View::Home);
        world.settle();
        // `check_documents` looks for calls that nobody needs after each step.
        let calls = world.library.calls.clone();
        world.run(MINUTE);
        assert_eq!(world.library.calls, calls, "it went on after {steps} steps");
        assert!(
            world
                .document_files()
                .keys()
                .all(|name| !name.ends_with(".part"))
        );
        world.end_core();
        the_folder_is_as_its_notes_say(&world);
    }
}

/// A call that was on its way when its session ended is over, too, and doesn't outlive the page.
#[test]
fn a_page_that_closes_after_a_new_session_leaves_no_call_of_the_old_one() {
    let mut world = world(1);
    world
        .library
        .has_artifact(0, "art_00000001", None, text(1, 5 * MIB));
    world.open_document(artifact_at(0, "art_00000001"));
    world.settle();
    let old: Vec<_> = world.library.flying.keys().copied().collect();
    assert_eq!(old.len(), 1, "it's asked for");
    world.break_session(0, 0);
    while world.library.calls["artifact.stat"] < 2 {
        world.run(100);
    }
    assert!(!world.library.flying.contains_key(&old[0]));
    // `check_documents` looks for calls that nobody needs.
    world.show(View::Home);
    world.settle();
}

/// One thing at a time, in the same order every time: so a test can end the app after each of them.
pub fn does_one_thing(world: &mut World) {
    if world.core().turn() {
        return world.carry_orders();
    }
    let did = world.core().store()
        || world.core().works_in_the_folder()
        || world.core().reads_a_document()
        || world.core().draw();
    if did {
        return;
    }
    if let Some(given) = world.core().next(None) {
        if let Some(answer) = world.screens.take(given) {
            world.core().command(answer);
        }
        return;
    }
    world.run(20);
}

#[test]
fn an_end_of_the_app_at_any_step_leaves_no_file_that_nobody_knows() {
    let mut were_whole = 0;
    for steps in 0..260 {
        let mut world = world(1);
        world.library.has(0, "/w/one.txt", text(1, 70 * KIB));
        let photo_of = world.library.has_media(png(5, 300 * KIB));
        world.rows_are_near(chat_at(0), vec![row("m1", "", vec![photo(&photo_of)])]);
        world.open_document(file_at(0, "/w/one.txt", None));
        // The page hears of the file only when it's on the storage, with its name and its note.
        for _ in 0..steps {
            does_one_thing(&mut world);
            if let Some(page) = &world.screens.document
                && let State::Ready {
                    file: Stored::Folder(name),
                    ..
                } = page.state()
            {
                let path = world.documents_folder().join(&**name);
                assert_eq!(sum_of(&fs::read(path).expect("it's there")), **name);
            }
        }
        world.end_core();
        let notes = notes_on_the_disk(&world);
        let shown = world.screens.document.take().is_some_and(|page| {
            matches!(page.state(), State::Ready { file: Stored::Folder(name), .. } if notes.contains(&**name))
        });
        were_whole += u32::from(shown);
        world.view = View::Home;
        world.person.open = None;
        world.open();
        world.settle();
        world.end_core();
        the_folder_is_as_its_notes_say(&world);
    }
    assert!(were_whole > 20, "it never got that far: {were_whole}");
}

// Questions and notes

#[test]
fn review_news_a_replacement_clears_only_after_its_own_document_is_shown() {
    let mut world = World::new(1, 7);
    world.features = std::sync::Arc::new(|| {
        phone_all::all()
            .into_iter()
            .filter(|feature| feature.name == "artifacts")
            .collect()
    });
    world.library.is_open = true;
    let mut ask = String::new();
    let old = "art_00000001";
    let current = "art_00000002";
    world.change_truth(|truth| {
        let fonso = truth.hire(0);
        ask = truth.ask(&fonso);
        truth.asked.attachments.insert(ask.clone(), serde_json::json!([{
            "kind": "file", "artifactId": current, "title": "Plan.txt", "earlier": [{"artifactId": old}],
        }]));
        truth.asked.review_facts.insert(ask.clone(), serde_json::json!([{"id": "rv_plan", "artifact": old}]));
    });
    world
        .library
        .has_artifact(0, old, Some("text/plain"), text(1, 900));
    world
        .library
        .has_artifact(0, current, Some("text/plain"), text(2, 900));
    world.open();
    world.run(MINUTE);
    for (artifact, changed) in [(old, true), (current, false)] {
        world.open_question(&ask);
        world.run(SECOND);
        let mut attachment = world.question().about.as_ref().unwrap().attachments[0].clone();
        assert_eq!(attachment.review_news.as_ref().unwrap().opens, current);
        attachment.opens = Some(Leads::Artifact(artifact.into()));
        world.open_document(OpenDocument::Attached {
            question: ask.as_str().into(),
            attachment: Box::new(attachment),
        });
        world.run(5 * SECOND);
        assert_eq!(
            world.shown_bytes(),
            text(if artifact == old { 1 } else { 2 }, 900)
        );
        world.open_question(&ask);
        world.run(SECOND);
        assert_eq!(
            world.question().about.as_ref().unwrap().attachments[0]
                .review_news
                .is_some(),
            changed
        );
    }
}

#[test]
fn what_hangs_on_a_question_opens_from_its_page() {
    let mut world = World::new(2, 7);
    world.library.is_open = true;
    let (mut ask, mut fonso) = (String::new(), String::new());
    world.change_truth(|truth| {
        fonso = truth.hire(1);
        ask = truth.ask(&fonso);
    });
    world.open();
    world.run(MINUTE);
    world
        .library
        .has_artifact(1, "art_00000001", Some("text/plain"), text(1, 900));
    world
        .library
        .has_artifact(1, "art_00000002", None, text(2, 900));
    let inline = world.library.artifacts.get_mut(&(1, "art_00000002".into()));
    inline.expect("it's there").hangs_on = Some((ask.clone(), 3));
    let hangs = |opens| Attachment {
        title: Some("Its title".into()),
        kind: AttachmentKind::Artifact,
        mime: None,
        bytes: None,
        pixels: None,
        opens: Some(opens),
        review_news: None,
    };
    let attached = |opens| OpenDocument::Attached {
        question: ask.as_str().into(),
        attachment: Box::new(hangs(opens)),
    };
    world.open_page(OpenPage::Question {
        question: ask.as_str().into(),
        sender: None,
    });
    world.run(SECOND);
    for (opens, seed) in [
        (Leads::Artifact("art_00000001".into()), 1),
        (Leads::Inline(3), 2),
    ] {
        world.open_document(attached(opens));
        world.run(5 * SECOND);
        assert_eq!(world.shown_bytes(), text(seed, 900));
        assert_eq!(world.document().news.page.computer.as_str(), key_of(1));
    }
    // An address on the web is for the browser.
    let refused = world.command(Kind::Open(OpenPage::Document(attached(Leads::Web(
        "https://example.com".into(),
    )))));
    world.settle();
    assert!(matches!(
        world.screens.ends[&refused],
        phone_core::End::Refused(phone_core::Refused::Malformed)
    ));
}

/// The board says only where a link leads, and the Fonso can have moved since then.
#[test]
fn a_link_on_a_board_opens_at_the_computer_that_has_the_fonso_now() {
    let mut world = World::new(2, 7);
    world.library.is_open = true;
    let mut fonso = String::new();
    world.change_truth(|truth| fonso = truth.hire(0));
    world.open();
    world.run(MINUTE);
    // The same path on both, and another file on each.
    world.library.has(0, "/w/plan.rs", text(1, 9 * KIB));
    world.library.has(1, "/w/plan.rs", text(2, 9 * KIB));
    (world.library).has_artifact(1, "art_00000001", Some("text/plain"), text(3, 900));
    let on_board = |target| OpenDocument::OnBoard {
        fonso: fonso.as_str().into(),
        target,
    };
    let file = |path: &str| Target::File {
        path: path.into(),
        line: Some(12),
    };
    let opens = |world: &mut World, target| {
        world.open_document(on_board(target));
        world.run(5 * SECOND);
    };
    let refused = |world: &mut World, target| {
        let id = world.command(Kind::Open(OpenPage::Document(on_board(target))));
        world.settle();
        world.screens.ends[&id].clone()
    };

    opens(&mut world, file("/w/plan.rs"));
    let page = world.document();
    let is_at_the_line = matches!(page.state(), State::Ready { line: Some(12), .. });
    assert!(is_at_the_line, "{:?}", page.state());
    assert_eq!(page.news.page.computer.as_str(), key_of(0));
    assert_eq!(world.shown_bytes(), text(1, 9 * KIB));
    // Only the other computer has it, and it's looked for there.
    opens(&mut world, Target::of("art_00000001"));
    assert_eq!(world.shown_bytes(), text(3, 900));
    opens(&mut world, file("/w/gone.rs"));
    assert_eq!(world.document().state(), &State::failed(Trouble::Gone));

    let move_to = |world: &mut World, at| {
        world.change_truth(|truth| {
            let its = truth.fonsos.get_mut(&fonso).expect("it's there");
            its.at = at;
            its.epoch += 1;
        });
        world.run(MINUTE);
    };
    move_to(&mut world, 1);
    opens(&mut world, file("/w/plan.rs"));
    assert_eq!(world.document().news.page.computer.as_str(), key_of(1));
    assert_eq!(world.shown_bytes(), text(2, 9 * KIB));

    // Now it's on a computer that this phone isn't paired with.
    move_to(&mut world, 7);
    let end = refused(&mut world, file("/w/plan.rs"));
    assert_eq!(end, End::Refused(Refused::Gone));
    for target in [
        Target::Web {
            address: "https://example.com".into(),
            misled: None,
        },
        Target::Question("ask_00000001".into()),
        Target::Nothing,
    ] {
        let end = refused(&mut world, target);
        assert_eq!(end, End::Refused(Refused::Malformed));
    }
}

pub fn text_of_the_notes(world: &World) -> TextIs {
    let page = world.screens.notes.as_ref().expect("the notes are open");
    page.about.text.clone()
}

/// The core itself says which version is on the screen, whichever of the two pages is opened first, and also when a newer one
/// takes its place.
#[test]
fn the_notes_hear_from_inside_which_version_is_shown() {
    for notes_first in [true, false] {
        let mut world = World::new(2, 7);
        world.library.is_open = true;
        let mut fonso = String::new();
        world.change_truth(|truth| {
            truth.notes = true;
            fonso = truth.hire(1);
        });
        world.open();
        world.run(MINUTE);
        let path = crate::noting::path_of(&fonso);
        world.library.has(1, &path, b"# One\n\nWords.\n".to_vec());
        // The same path on another computer is another file.
        world.library.has(0, &path, b"# Another\n".to_vec());
        let noted = Document::File {
            fonso: fonso.as_str().into(),
            path: path.clone(),
        };
        let notes = OpenPage::Notes(OpenNotes::On(noted.clone()));
        if notes_first {
            world.open_page(notes.clone());
            world.run(SECOND);
            assert_eq!(text_of_the_notes(&world), TextIs::None);
            world.open_document(OpenDocument::Noted(noted.clone()));
        } else {
            world.open_document(file_at(1, &path, None));
            world.run(5 * SECOND);
            world.open_page(notes.clone());
        }
        world.run(5 * SECOND);
        let one = sum_of(b"# One\n\nWords.\n");
        assert_eq!(
            text_of_the_notes(&world),
            TextIs::Shown(one.as_str().into())
        );
        let opened = &world.screens.notes.as_ref().expect("they're open").opened;
        assert!(matches!(opened, OpenedNotes::On { document, .. } if *document == noted));

        world.library.has(1, &path, b"# Two\n\nWords.\n".to_vec());
        world.run(2 * MINUTE);
        assert!(
            world.document().news.page.newer,
            "the open one stays until the person wants it"
        );
        assert_eq!(
            text_of_the_notes(&world),
            TextIs::Shown(one.as_str().into())
        );
        world.on_document(OnDocument::ShowNewer);
        world.run(5 * SECOND);
        let two = sum_of(b"# Two\n\nWords.\n");
        assert_eq!(
            text_of_the_notes(&world),
            TextIs::Shown(two.as_str().into())
        );

        // The document of another computer isn't that of these notes, and closes them.
        world.open_document(file_at(0, &path, None));
        world.run(5 * SECOND);
        world.screens.notes = None;
        world.run(5 * SECOND);
        assert!(world.screens.notes.is_none());
    }
}

// The person's own photos, and the end

/// A photo that is still on its way is shown from the phone. When the message has arrived, its file goes, and the photo comes
/// from the computer like every other one.
#[test]
fn a_photo_of_the_person_costs_nothing_while_the_phone_has_it() {
    let mut world = writing(1, 1, 4);
    world.library.is_open = true;
    let bytes = png(8, 300 * KIB);
    world.vanish(0, 0);
    let file = world.copies_these(bytes.clone(), true);
    // The toy computers that take files know them by a checksum of their own.
    let sum = file.sha256.clone();
    world.library.media.insert(sum.clone(), bytes.clone());
    let path = world.outgoing.path().join(&file.stored_as);
    let id = world.attaches_this(0, file);
    world.run(SECOND);
    world.sends(0, "Look".into(), vec![id]);
    world.run(SECOND);

    let shows = |world: &World| {
        let row = &world.library.rows[&(chat_at(0), "m1".to_owned())];
        row.pictures[0].small.shows.clone()
    };
    world.rows_are_near(chat_at(0), vec![row("m1", "", vec![photo(&sum)])]);
    world.open_document(named(
        Source::Media {
            chat: chat_at(0),
            sha256: sum.as_str().into(),
        },
        None,
    ));
    world.settle();
    let own = Stored::Own(path.to_str().expect("a text").into());
    assert_eq!(shows(&world), Shows::Picture(own));
    assert_eq!(world.shown_bytes(), bytes);
    assert!(world.library.calls.is_empty());
    assert!(world.document_files().is_empty());

    world.show(View::Home);
    world.come_back(0);
    world.run(MINUTE);
    everybody_reads(&mut world);
    world.run(MINUTE);
    // The row lets go of the file before the outbox deletes it.
    assert!(path.exists());
    assert!(matches!(shows(&world), Shows::Picture(Stored::Folder(_))));
    world.run(10 * MINUTE);
    assert!(!path.exists());
}

/// Nothing of any document stays when the phone leaves its account, also not what other apps were given.
#[test]
fn everything_goes_when_the_phone_signs_out() {
    let mut world = world(1);
    let photo_of = world.library.has_media(png(5, 300 * KIB));
    world.library.has(0, "/w/one.txt", text(1, 90 * KIB));
    world
        .library
        .has_artifact(0, "art_00000001", None, text(2, 30 * MIB));
    world.rows_are_near(chat_at(0), vec![row("m1", "", vec![photo(&photo_of)])]);
    world.open_document(file_at(0, "/w/one.txt", None));
    world.run(5 * SECOND);
    world.on_document(OnDocument::Copy);
    world.settle();
    let copies = world.cache.path().join("handed");
    assert_eq!(fs::read_dir(&copies).expect("it's there").count(), 1);
    assert_eq!(world.document_files().len(), 2);
    // Another one is just coming.
    world.open_document(artifact_at(0, "art_00000001"));
    world.run(SECOND);
    world.command(Kind::Leave(OnLeaving::Ask));
    world.run(SECOND);
    world.remove_phone();
    world.run(5 * MINUTE);
    assert_eq!(world.started_over, 1);
    assert!(
        world.document_files().is_empty(),
        "{:?}",
        world.document_files()
    );
    let left = fs::read_dir(&copies).map_or(0, Iterator::count);
    assert_eq!(left, 0);
    world.end_core();
    assert!(notes_on_the_disk(&world).is_empty());
}

// The folder

#[test]
fn a_kept_document_opens_without_a_byte_and_goes_with_its_computer() {
    let mut world = world(2);
    world
        .library
        .has_artifact(0, "art_00000001", None, text(1, 90 * KIB));
    world
        .library
        .has_artifact(1, "art_00000002", None, text(2, 90 * KIB));
    for (at, id) in [(0, "art_00000001"), (1, "art_00000002")] {
        world.open_document(artifact_at(at, id));
        world.run(5 * SECOND);
    }
    // Also after another start, and without any computer.
    world.show(View::Home);
    world.end_core();
    world.vanish(0, 0);
    world.vanish(1, 0);
    world.library.counts_anew();
    world.open();
    world.run(5 * SECOND);
    world.open_document(artifact_at(0, "art_00000001"));
    world.settle();
    assert_eq!(world.shown_bytes(), text(1, 90 * KIB));
    assert!(world.library.calls.is_empty());

    world.join(member_of([1]));
    world.run(SECOND);
    assert_eq!(world.document().state(), &State::failed(Trouble::Unpaired));
    let left = sum_of(&text(2, 90 * KIB));
    assert_eq!(
        world.document_files().into_keys().collect::<Vec<_>>(),
        [left]
    );
    world.end_core();
    the_folder_is_as_its_notes_say(&world);
}

#[test]
fn a_full_phone_says_so_and_keeps_nothing_half() {
    for takes_notes in [true, false] {
        let mut world = world(1);
        world.library.has(0, "/w/one.txt", text(1, 90 * KIB));
        world
            .core()
            .documents_have_room(Some(0), !takes_notes, takes_notes);
        world.open_document(file_at(0, "/w/one.txt", None));
        world.run(5 * SECOND);
        assert_eq!(world.document().state(), &State::failed(Trouble::NotStored));
        assert!(
            world.document_files().is_empty(),
            "{:?}",
            world.document_files()
        );
        world.core().documents_have_room(None, true, true);
        world.on_document(OnDocument::TryAgain);
        world.run(5 * SECOND);
        assert_eq!(world.shown_bytes(), text(1, 90 * KIB));
        world.end_core();
        the_folder_is_as_its_notes_say(&world);
    }
}

#[test]
fn a_file_that_android_has_deleted_is_loaded_again_once_somebody_misses_it() {
    let mut world = world(1);
    let photo_of = world.library.has_media(png(5, 300 * KIB));
    world.library.has(0, "/w/one.txt", text(1, 90 * KIB));
    world.rows_are_near(chat_at(0), vec![row("m1", "", vec![photo(&photo_of)])]);
    world.open_document(file_at(0, "/w/one.txt", None));
    world.run(5 * SECOND);
    let files = world.document_files();
    assert_eq!(files.len(), 2);
    for name in files.keys() {
        fs::remove_file(world.documents_folder().join(name)).expect("it was there");
        world.library.lost.insert(name.clone());
    }
    // The world says for each thing that it shows that its file is missing.
    world.looks_at_the_files();
    world.run(5 * SECOND);
    assert_eq!(world.document_files(), files);
    assert_eq!(world.shown_bytes(), text(1, 90 * KIB));
    // Whoever says it late, when it's there again, does no harm.
    world.library.counts_anew();
    for name in files.keys() {
        let gone = phone_core::Signal::DocumentGone(name.as_str().into());
        world.core().signal(gone);
    }
    let elsewhere = phone_core::Signal::DocumentGone("../../secret".into());
    world.core().signal(elsewhere);
    world.settle();
    assert!(world.library.calls.is_empty());
    assert_eq!(world.document_files(), files);
}

// A video

fn film_at(world: &mut World, bytes: usize) -> Vec<u8> {
    let film = film(3, bytes);
    world
        .library
        .has_artifact(0, "art_00000009", Some("video/mp4"), film.clone());
    film
}

#[test]
fn a_video_plays_while_it_comes_and_gets_first_what_the_player_waits_for() {
    let mut world = world(1);
    let film = film_at(&mut world, 9 * MIB);
    world.core().documents_have_room(Some(1 << 30), true, true);
    world.open_document(artifact_at(0, "art_00000009"));
    world.run(500);
    let page = world.document();
    assert!(
        matches!(page.state(), State::Playing { .. }),
        "{:?}",
        page.state()
    );
    let number = page.number;
    let mut into = [0; 5_000];
    // The table of a film often stands at its end.
    let end = film.len() - 5_000;
    assert_eq!(
        world.plays(number, end as u64, &mut into),
        Some(Filled::NotYet)
    );
    world.run(500);
    let came = world.plays(number, end as u64, &mut into);
    assert_eq!(came, Some(Filled::Bytes(5_000)));
    assert_eq!(into, film[end..]);
    assert_eq!(
        world.plays(number, film.len() as u64, &mut into),
        Some(Filled::End)
    );
    // It was asked for before most of the others.
    assert!(world.library.calls["artifact.read_range"] <= 5);
    let video = world.core().video(number).expect("it's open");
    world.run(10 * SECOND);
    let State::Ready {
        kind: Is::Video,
        file: Stored::Folder(name),
        ..
    } = world.document().state()
    else {
        panic!("{:?}", world.document().state());
    };
    assert_eq!(**name, *sum_of(&film));
    // The same one goes on under the new name of its file.
    assert_eq!(video.fill(&mut into, 1_000, 0), Ok(Filled::Bytes(5_000)));
    assert_eq!(into, film[1_000..6_000]);
    world.show(View::Home);
    world.settle();
    assert_eq!(video.fill(&mut into, 1_000, 0), Err(VideoIsOver));
    assert!(world.core().video(number).is_none());
}

#[test]
fn a_damaged_video_ends_and_its_file_goes() {
    let mut world = world(1);
    film_at(&mut world, 3 * MIB);
    world.library.damages = Some(1);
    world.core().documents_have_room(Some(1 << 30), true, true);
    world.open_document(artifact_at(0, "art_00000009"));
    world.run(500);
    let number = world.document().number;
    let video = world.core().video(number).expect("it plays");
    world.run(10 * SECOND);
    assert_eq!(world.document().state(), &State::failed(Trouble::Damaged));
    assert_eq!(video.fill(&mut [0; 9], 0, 0), Err(VideoIsOver));
    assert!(world.document_files().is_empty());
}

/// The room of the phone is known before the size of the video comes, also when the folder's thread is slow.
#[test]
fn a_large_video_needs_twice_its_size() {
    for (free, plays) in [(300 * MIB as u64, true), (100 * MIB as u64, false)] {
        let mut world = world(1);
        film_at(&mut world, 100 * MIB);
        world.core().documents_have_room(Some(free), true, true);
        world.open_document(artifact_at(0, "art_00000009"));
        world.run(400);
        let state = world.document().state();
        match plays {
            true => assert!(matches!(state, State::Playing { .. }), "{state:?}"),
            false => assert_eq!(state, &State::failed(Trouble::NotStored)),
        }
    }
}

/// The player waits on a thread of its own, and is let go when there is something, and when the page closes.
#[test]
fn a_waiting_player_is_woken() {
    let mut world = world(1);
    let whole = film_at(&mut world, 4 * MIB);
    world.core().documents_have_room(Some(1 << 30), true, true);
    world.delay = 50;
    world.open_document(artifact_at(0, "art_00000009"));
    world.run(250);
    let number = world.document().number;
    let video = world.core().video(number).expect("it plays");
    let waits = |at: usize| {
        let video = video.clone();
        std::thread::spawn(move || {
            let mut into = vec![0; 100];
            let filled = video.fill(&mut into, at as u64, HOUR);
            (filled, into)
        })
    };
    let reads = waits(4 * MIB - 100);
    // The message of that thread comes when it comes.
    while !reads.is_finished() {
        world.run(10);
    }
    let (filled, into) = reads.join().expect("no panic");
    assert_eq!(filled, Ok(Filled::Bytes(100)));
    assert_eq!(into, whole[4 * MIB - 100..]);
    world.vanish(0, 0);
    world
        .library
        .has_artifact(0, "art_00000010", Some("video/mp4"), film(4, 5 * MIB));
    world.come_back(0);
    world.run(10 * SECOND);
    world.open_document(artifact_at(0, "art_00000010"));
    world.run(250);
    let number = world.document().number;
    let video = world.core().video(number).expect("it plays");
    let waits = std::thread::spawn(move || video.fill(&mut [0; 9], 5 * MIB as u64 - 9, HOUR));
    world.end_core();
    assert_eq!(waits.join().expect("no panic"), Err(VideoIsOver));
}

// Other apps

#[test]
fn another_app_gets_a_copy_with_a_harmless_name_for_a_day() {
    let mut world = world(1);
    let copies = world.cache.path().join("handed");
    world.library.has(
        0,
        "/w/a\nb\u{202E}.xls",
        b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1table".to_vec(),
    );
    world.open_document(file_at(0, "/w/a\nb\u{202E}.xls", None));
    world.run(5 * SECOND);
    let offers = world.document().news.offers.clone().expect("it's there");
    assert!(offers.may_be_opened);
    world.on_document(OnDocument::Copy);
    world.settle();
    let CopyIs::There(path) = world.document().news.copy.clone() else {
        panic!("{:?}", world.document().news.copy);
    };
    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some(&*offers.name)
    );
    assert_eq!(fs::read(&path).expect("it's there"), world.shown_bytes());
    // The copy stays when the page closes: the other app may only read it now.
    world.show(View::Home);
    world.run(DAY - HOUR);
    assert!(path.exists());
    world.run(2 * HOUR);
    assert!(!path.exists());
    assert_eq!(fs::read_dir(&copies).expect("it's there").count(), 0);

    // An app package is never offered to be opened, whatever it's called.
    world.library.has(0, "/w/photo.png", package());
    world.open_document(file_at(0, "/w/photo.png", None));
    world.run(5 * SECOND);
    assert!(matches!(
        world.document().state(),
        State::Ready {
            kind: Is::AppPackage,
            ..
        }
    ));
    let offers = world.document().news.offers.clone().expect("it's there");
    assert!(!offers.may_be_opened);
    assert_ne!(offers.mime, "application/vnd.android.package-archive");
    // A copy that an ended app has left goes at the next start.
    world.on_document(OnDocument::Copy);
    world.settle();
    world.end_core();
    world.clock.sleep_through(2 * DAY);
    world.view = View::Home;
    world.person.open = None;
    world.open();
    world.run(5 * SECOND);
    assert_eq!(fs::read_dir(&copies).expect("it's there").count(), 0);
}

// What it costs

/// A chat of 200 links and 30 pictures is scrolled through once, a screen at a time.
fn scrolls_through(world: &mut World, all: &[Row]) {
    for first in (0..all.len()).step_by(5) {
        let near = &all[first.saturating_sub(5)..(first + 10).min(all.len())];
        let near = near.iter().enumerate().map(|(place, row)| Row {
            on_screen: (5..10).contains(&place),
            ..row.clone()
        });
        world.rows_are_near(chat_at(0), near.collect());
        world.run(700);
    }
    world.run(5 * SECOND);
}

#[test]
fn what_a_chat_with_200_links_and_30_pictures_costs() {
    let mut world = world(1);
    let mut all = Vec::new();
    for message in 0..50 {
        let mut words = String::new();
        for link in 0..4 {
            let path = format!("/w/{message}/{link}.rs");
            if link > 0 {
                world.library.has(0, &path, text(link, 3_000));
            }
            words += &format!("[file {link}]({path}) ");
        }
        let photos =
            (message < 30).then(|| world.library.has_media(png(message as u32 + 1, 700 * KIB)));
        let pictures = photos.iter().map(|sum| photo(sum)).collect();
        all.push(row(&format!("m{message}"), &words, pictures));
    }
    let writes = |world: &mut World| {
        let work = world.core().work_of_the_documents();
        (work.writes, work.notes)
    };
    world.library.counts_anew();
    scrolls_through(&mut world, &all);
    let first = (world.library.calls.clone(), world.library.bytes);
    assert_eq!(world.document_files().len(), 30);
    let written = writes(&mut world);
    assert_eq!(written.0.0, 30, "one write for each picture");
    println!("writes: {written:?}");
    assert!(first.0["operator.file_status"] <= 12, "{first:?}");
    assert_eq!(first.0["session.media"], 30);
    assert_eq!(first.0.len(), 2);
    println!("first: {first:?}, rows {}", world.library.rows_given);

    // A document over the chat doesn't close it, so a minute later nothing is asked again but what isn't there.
    world.run(MINUTE);
    world.library.counts_anew();
    scrolls_through(&mut world, &all);
    println!(
        "again: {:?} {:?}, rows {}",
        world.library.calls, world.library.bytes, world.library.rows_given
    );
    assert!(world.library.calls.is_empty(), "{:?}", world.library.calls);
    assert_eq!(
        writes(&mut world),
        written,
        "nothing is written for what is there"
    );

    // Left and opened anew: the links are asked for again, the pictures are on the phone.
    world.chat_is_closed(&chat_at(0));
    world.run(MINUTE);
    world.library.counts_anew();
    scrolls_through(&mut world, &all);
    println!("anew: {:?} {:?}", world.library.calls, world.library.bytes);
    assert_eq!(
        world.library.calls.keys().collect::<Vec<_>>(),
        ["operator.file_status"]
    );
    world.chat_is_closed(&chat_at(0));
    world.end_core();
    the_folder_is_as_its_notes_say(&world);
}

#[test]
fn a_video_of_200_megabytes_is_never_in_memory() {
    let mut world = world(1);
    let film = film_at(&mut world, 200 * MIB);
    world.library.is_open = false;
    world.core().documents_have_room(Some(1 << 30), true, true);
    world.delay = 20;
    world.library.counts_anew();
    world.open_document(artifact_at(0, "art_00000009"));
    let mut batches = 0;
    while !matches!(
        world.screens.document.as_ref().map(|page| page.state()),
        Some(State::Ready { .. })
    ) {
        does_one_thing(&mut world);
        batches += 1;
        assert!(batches < 200_000, "{:?}", world.document().news.page);
    }
    let most = world.core().work_of_the_documents().most_held;
    println!(
        "held {most}, calls {:?}, bytes {:?}",
        world.library.calls, world.library.bytes
    );
    // A piece has a megabyte, and the next one can come while the last one is being written.
    assert!(
        (MIB as u64..=2 * MIB as u64).contains(&most),
        "{most} bytes"
    );
    assert_eq!(world.library.calls["artifact.stat"], 1);
    assert_eq!(world.library.calls["artifact.read_range"], 200);
    let number = world.document().number;
    let mut into = [0; 1_000];
    for at in [0, 77 * MIB + 5, 200 * MIB - 1_000] {
        assert_eq!(
            world.plays(number, at as u64, &mut into),
            Some(Filled::Bytes(1_000))
        );
        assert_eq!(into, film[at..at + 1_000]);
    }
    // Above 50 MB it goes from the phone when the page closes.
    world.show(View::Home);
    world.settle();
    assert!(world.document_files().is_empty());
}

/// An open file is looked at once a minute for a newer version, without a byte of it. Nothing else happens.
#[test]
fn at_rest_nothing_is_asked_for() {
    let mut world = world(1);
    let photo_of = world.library.has_media(png(5, 300 * KIB));
    world.library.has(0, "/w/one.txt", text(1, 90 * KIB));
    let words = "[one](/w/one.txt)";
    world.rows_are_near(chat_at(0), vec![row("m1", words, vec![photo(&photo_of)])]);
    world.open_document(file_at(0, "/w/one.txt", None));
    world.run(MINUTE);
    world.library.counts_anew();
    world.run(HOUR);
    assert_eq!(
        world.library.calls,
        [("operator.file_read".to_owned(), 60)].into()
    );
    world.show(View::Home);
    world.settle();
    world.library.counts_anew();
    world.forget_the_past();
    world.run(DAY / 2);
    assert!(world.library.calls.is_empty());
}

// Everything at once

const PATHS: usize = 8;
const ARTIFACTS: usize = 6;

fn path(n: usize) -> String {
    format!("/w/{n}.{}", ["rs", "md", "txt", "html"][n % 4])
}

fn art(n: usize) -> String {
    format!("art_{n:08}")
}

fn anything(random: &mut Random) -> Vec<u8> {
    let seed = random.below(1_000_000);
    let bytes = match random.below(20) {
        0 => 0,
        1..8 => random.below(500),
        8..18 => random.below(150 * KIB),
        18 => random.below(3 * MIB),
        _ => 8 * MIB + random.below(2 * MIB),
    };
    match random.below(8) {
        0 => package(),
        1 => png(1 + seed as u32, bytes),
        _ => text(seed, bytes),
    }
}

/// Files that lie beside a page. Some have the same bytes, and some are the ones of other pages.
fn any_site(random: &mut Random) -> Site {
    let files = (0..random.below(7)).map(|n| {
        let (seed, bytes) = (random.below(9), random.below(200 * KIB));
        (format!("files/{n} a.js"), text(seed, bytes))
    });
    let beside = files.collect();
    Site {
        beside,
        network: random.one_of(&["yes", "no", "unknown"]),
        omitted: (random.once_in(3).then_some(("gone.css", "missing")))
            .into_iter()
            .collect(),
        refusal: random.once_in(6).then_some("busy"),
        is_broken: random.once_in(9),
    }
}

/// What the person and whoever draws the page do with one of the web.
fn something_happens_to_a_page(world: &mut World) {
    let page = world.document().number;
    let numbers: Vec<u64> = match world.web() {
        Some(web) => web.files.all().iter().map(|file| file.number).collect(),
        None => Vec::new(),
    };
    match world.random.below(8) {
        0..3 => world.on_document(OnDocument::ShowWeb),
        3 => world.on_document(OnDocument::RunFully),
        4 => {
            let number = world.random.below(500) as u64;
            world.asks_for(page, number);
        }
        // One of a page that was closed long ago.
        5 => world.asks_for(1, 1),
        _ => {
            for number in numbers {
                if world.random.once_in(2) {
                    world.asks_for(page, number);
                }
            }
        }
    }
}

fn furnish(world: &mut World) -> Vec<String> {
    let mut media = Vec::new();
    for at in 0..world.computers.len() {
        for n in 0..PATHS {
            if !world.random.once_in(4) {
                let bytes = anything(&mut world.random);
                world.library.has(at, &path(n), bytes);
            }
        }
        for n in 0..ARTIFACTS {
            if world.random.once_in(2) {
                let (mime, bytes) = if world.random.once_in(2) {
                    let bytes = 1 + world.random.below(4 * MIB);
                    (Some("video/mp4"), film(n, bytes.max(100)))
                } else {
                    (None, anything(&mut world.random))
                };
                world.library.has_artifact(at, &art(n), mime, bytes);
                if n % 3 == 2 {
                    let page = text(n, 500);
                    let library = &mut world.library;
                    library.has_artifact(at, &art(n), Some("text/html"), page);
                }
                let one = world.library.artifacts.get_mut(&(at, art(n)));
                one.expect("it's there").is_sealed = !world.random.once_in(6);
            }
        }
        if world.random.once_in(3) {
            world.library.older.insert(at);
        }
        for named in [path(3), path(7), art(2), art(5)] {
            let site = any_site(&mut world.random);
            world.library.sites.insert((at, named), site);
        }
        for _ in 0..2 {
            let bytes = anything(&mut world.random);
            media.push(world.library.has_media(bytes));
        }
    }
    media
}

fn some_rows(random: &mut Random, media: &[String]) -> Vec<Row> {
    let mut rows = BTreeMap::new();
    for _ in 0..random.below(8) {
        let n = random.below(12);
        let words = match n % 4 {
            0 => format!("[x]({}:3) [y]({})", path(n % PATHS), path((n + 1) % PATHS)),
            1 => format!("[x]({}) [w](https://example.com)", art(n % ARTIFACTS)),
            _ => String::new(),
        };
        let pictures = match n % 4 {
            2 => vec![photo(&media[n % media.len()])],
            3 => vec![sent(&art(n % ARTIFACTS))],
            _ => vec![],
        };
        let row = Row {
            on_screen: random.once_in(2),
            ..row(&format!("m{n}"), &words, pictures)
        };
        rows.insert(n, row);
    }
    rows.into_values().collect()
}

fn something_happens(world: &mut World, media: &[String], happened: &mut BTreeSet<&'static str>) {
    let at = world.random.below(world.computers.len());
    let is_open = world.view == View::Document && world.screens.document.is_some();
    match world.random.below(56) {
        40..52 if is_open => something_happens_to_a_page(world),
        52 | 53 => {
            let slow = Manner::Slow(world.random.between(0, 20 * SECOND));
            world.library.seals = world.random.one_of(&[
                None,
                None,
                Some(slow),
                Some(Manner::LosesTheAnswer),
                Some(Manner::Vanishes),
                Some(Manner::FindsOut),
                Some(Manner::DoesNotRun(NotRun::NotReady)),
                Some(Manner::DoesNotRun(NotRun::NotOffered)),
            ]);
            // The Fonso works on its page.
            let named = world.random.one_of(&[path(3), path(7), art(2), art(5)]);
            let site = any_site(&mut world.random);
            world.library.sites.insert((at, named), site);
        }
        0..10 => {
            let computer = key_of(at).as_str().into();
            let source = match world.random.below(6) {
                0..3 => Source::File {
                    computer,
                    path: path(world.random.below(PATHS)).as_str().into(),
                },
                3 | 4 => Source::Artifact {
                    computer,
                    id: art(world.random.below(ARTIFACTS)).as_str().into(),
                },
                _ => Source::Media {
                    chat: chat_at(at),
                    sha256: world.random.one_of(media).as_str().into(),
                },
            };
            let line = world.random.once_in(3).then_some(3);
            // One of a computer that isn't paired just now has no page.
            if world.is_paired(at) {
                world.screens.document = None;
                world.open_document(named(source, line));
            }
        }
        10..13 => world.show(View::Home),
        13..18 if is_open => {
            let page = world.document();
            let (number, text) = (page.number, page.text.unwrap_or(1));
            let from = RowsFrom::At(world.random.below(3_000) as u64);
            let input = match world.random.below(6) {
                0 => OnDocument::LoadAll,
                1 => OnDocument::TryAgain,
                2 => OnDocument::ShowNewer,
                3 => OnDocument::Copy,
                4 => OnDocument::MoreBelow { number: text },
                _ => OnDocument::Rows { text, from },
            };
            world.on_document(input);
            let place = world.random.below(3 * MIB) as u64;
            world.plays(number, place, &mut [0; 5_000]);
        }
        18..25 if world.is_paired(at) => {
            let rows = some_rows(&mut world.random, media);
            world.rows_are_near(chat_at(at), rows);
        }
        25 => world.chat_is_closed(&chat_at(at)),
        26 | 27 => {
            let known_after = world.random.between(0, 20 * SECOND);
            world.break_session(at, known_after);
        }
        28 => {
            let known_after = world.random.between(0, 20 * SECOND);
            world.vanish(at, known_after);
        }
        29 => world.come_back(at),
        30..33 => {
            let bytes = anything(&mut world.random);
            let path = path(world.random.below(PATHS));
            world.library.has(at, &path, bytes);
        }
        33 => {
            let path = path(world.random.below(PATHS));
            world.library.files.remove(&(at, path));
        }
        34 => {
            happened.insert("full");
            let (takes, takes_notes) = (world.random.once_in(2), world.random.once_in(2));
            let free = world.random.one_of(&[0, 1 << 30]);
            world
                .core()
                .documents_have_room(Some(free), takes, takes_notes);
        }
        35 => {
            happened.insert("lost");
            world.loses_documents();
        }
        36 if world.random.once_in(2) => {
            happened.insert("unpaired");
            let stays = (0..world.computers.len()).filter(|its| *its != at);
            let stays: Vec<_> = stays.filter(|its| world.is_paired(*its)).collect();
            world.chat_is_closed(&chat_at(at));
            world.join(member_of(stays));
        }
        37 => {
            let all: Vec<_> = (0..world.computers.len()).collect();
            world.join(member_of(all));
        }
        38 => {
            happened.insert("ended");
            let steps = world.random.below(60);
            world.half_settle_with_documents(steps);
            world.end_core();
            world.view = View::Home;
            world.person.open = None;
            world.screens.document = None;
            world.open();
        }
        _ => {
            world.go_back();
            let away = world.random.between(0, MINUTE);
            world.run(away);
            world.go_front();
        }
    }
}

#[test]
fn whatever_happens_to_files_the_promises_hold() {
    let all = Mutex::new(BTreeSet::new());
    cases("whatever_happens_to_files", 120, |case| {
        let mut world = World::new(1 + case as usize % 3, case);
        world.library.is_open = true;
        // In some worlds almost everything goes wrong, and in some almost nothing.
        world.library.loses = world.random.one_of(&[Some(2), Some(20), None]);
        world.library.damages = world.random.once_in(3).then_some(8);
        let media = furnish(&mut world);
        world.open();
        world.run(10 * SECOND);
        let mut happened = BTreeSet::new();
        for _ in 0..60 {
            something_happens(&mut world, &media, &mut happened);
            // The world looks after each step whether what is shown is true, see `check_documents`.
            let span = world
                .random
                .one_of(&[0, 100, 300, SECOND, 5 * SECOND, 40 * SECOND]);
            world.run(span);
        }
        // Everything works again, and then nobody waits for anything.
        world.library.loses = None;
        world.library.damages = None;
        world.library.seals = None;
        world.core().documents_have_room(Some(1 << 30), true, true);
        world.join(member_of(0..world.computers.len()));
        world.is_well();
        world.run(MINUTE);
        for at in 0..world.computers.len() {
            let rows = some_rows(&mut world.random, &media);
            world.rows_are_near(chat_at(at), rows);
        }
        let last = path(case as usize % PATHS);
        world.screens.document = None;
        world.open_document(file_at(0, &last, None));
        world.run(12 * MINUTE);
        match world.library.files.get(&(0, last)) {
            Some(bytes) if bytes.len() <= 8 * MIB => assert_eq!(world.shown_bytes(), *bytes),
            Some(_) => {}
            None => assert_eq!(world.document().state(), &State::failed(Trouble::Gone)),
        }
        for ((chat, id), shown) in &world.library.rows {
            // One that has failed is asked for again only when its row is on the screen.
            let mut near = world.library.near[chat].iter();
            if near.any(|row| *row.id == **id && row.on_screen) {
                for picture in &shown.pictures {
                    assert_ne!(
                        picture.small.shows,
                        Shows::Nothing,
                        "{picture:?} is still open"
                    );
                }
            }
        }
        // A page has each file of its list then.
        let page = path(3);
        world.library.has(0, &page, text(case as usize, 900));
        let mut its_site = any_site(&mut world.random);
        (its_site.refusal, its_site.is_broken) = (None, false);
        its_site
            .beside
            .push(("files/known.js".into(), b"/* A page resource. */".to_vec()));
        world.library.sites.insert((0, page.clone()), its_site);
        world.screens.document = None;
        world.open_document(file_at(0, &page, None));
        world.run(SECOND);
        world.on_document(OnDocument::ShowWeb);
        world.run(MINUTE);
        let (number, had) = (world.document().number, world.library.ended);
        let files: Vec<u64> = {
            let web = world.web().expect("it's there");
            web.files.all().iter().map(|file| file.number).collect()
        };
        assert!(!files.is_empty());
        for file in &files {
            world.asks_for(number, *file);
        }
        world.asks_for(number, u64::MAX);
        world.settle();
        assert_eq!(world.library.ended, (had.0 + files.len() as u32, had.1 + 1));
        happened.insert("a page got a file");
        // With everything closed, nothing is on its way, and nothing half is left.
        for at in 0..world.computers.len() {
            world.chat_is_closed(&chat_at(at));
        }
        world.show(View::Home);
        world.settle();
        world.library.counts_anew();
        world.run(HOUR);
        assert!(world.library.calls.is_empty());
        let files = world.document_files();
        assert!(files.keys().all(|name| !name.ends_with(".part")));
        assert!(files.values().sum::<u64>() <= 50 * MIB as u64);
        world.end_core();
        // Android has deleted some files that nobody has wanted since. Only their notes may be left over, and the next start
        // throws them away.
        let files: BTreeSet<String> = world.document_files().into_keys().collect();
        let notes = notes_on_the_disk(&world);
        assert!(
            files.is_subset(&notes),
            "a file without a note: {files:?} {notes:?}"
        );
        let mut left_over = notes.difference(&files);
        assert!(left_over.all(|name| world.library.lost.contains(name)));
        world.open();
        world.run(10 * SECOND);
        world.end_core();
        the_folder_is_as_its_notes_say(&world);
        happened.append(&mut world.library.seen_states);
        all.lock()
            .expect("no other thread panicked")
            .extend(happened);
    });
    if std::env::var("PHONE_CORE_CASE").is_err() {
        let seen = all.into_inner().expect("no thread panicked");
        for what in [
            "a page that nobody wants",
            "a page that is prepared",
            "a page",
            "a refused page",
            "a failed page",
            "a page got a file",
            "loading",
            "ready",
            "playing",
            "video",
            "being written",
            "large",
            "package",
            "failed",
            "growing",
            "full",
            "lost",
            "unpaired",
            "ended",
        ] {
            assert!(seen.contains(what), "never {what}: {seen:?}");
        }
    }
}
