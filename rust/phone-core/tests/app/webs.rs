//! A page of the web that a Fonso made: from the document to the files that whoever draws it asks for.

use std::fs;
use std::sync::mpsc::{TryRecvError, channel};
use std::thread;
use std::time::Duration;

use phone_core::phone_documents::{
    Form, NoPage, OmissionReason, Opens, PageTrouble, Source, State, Stored, WebState,
};
use phone_core::phone_notes::Document;
use phone_core::phone_question::{Attachment, AttachmentKind, Opens as Leads};
use phone_core::{
    Kind, LinkIn, NotRun, OnDocument, OnLeaving, OpenDocument, OpenNotes, OpenPage, PageInput,
    TextIs, View,
};
use serde_json::{Value, json};

use crate::bridge::{OnBoard, Test};
use crate::changing::Manner;
use crate::documents::{
    does_one_thing, notes_on_the_disk, text_of_the_notes, the_folder_is_as_its_notes_say, world,
};
use crate::library::{KIB, MIB, artifact_at, chat_at, file_at, sum_of, text};
use crate::sites::site;
use crate::support::{MINUTE, SECOND};
use crate::truth::key_of;
use crate::world::{World, member_of};
use crate::writing::writing;

const HOME: &str = "/w/index.html";
const PAGE: &[u8] = b"<p>Numbers</p><script src=app.js></script>";

/// A computer with a page and two files beside it, and the document open.
fn opened() -> World {
    let mut world = world(1);
    world.library.has(0, HOME, PAGE.to_vec());
    let files: [(&str, &[u8]); 2] = [("app.js", b"draw()"), ("css/my style.css", b"p {}")];
    world.library.sites.insert((0, HOME.into()), site(&files));
    world.open_document(file_at(0, HOME, None));
    world.run(2 * SECOND);
    world
}

/// The same with the page on the screen.
fn drawn() -> World {
    let mut world = opened();
    world.on_document(OnDocument::ShowWeb);
    world.run(5 * SECOND);
    assert!(world.web().is_some(), "{:?}", world.web_state());
    world
}

fn asks_for(world: &mut World, request: &str) {
    let (page, file) = (world.document().number, world.number_of(request));
    world.asks_for(page, file);
    world.settle();
}

fn the_site(world: &mut World) -> &mut crate::sites::Site {
    let site = world.library.sites.get_mut(&(0, HOME.into()));
    site.expect("it's there")
}

#[test]
fn a_page_is_made_only_when_somebody_wants_to_see_it_and_gets_its_own_files() {
    let mut world = opened();
    the_site(&mut world).omitted = vec![("gone.css", "missing")];
    let web = world
        .document()
        .news
        .page
        .web
        .as_ref()
        .expect("it can be a page");
    assert_eq!((web.opens, &web.state), (Form::Page, &WebState::NotAsked));
    // Its text is there as that of any other document.
    assert!(world.document().lines[&1].text.starts_with("<p>Numbers"));
    world.run(MINUTE);
    assert!(!world.library.calls.contains_key("page.bundle"));

    world.on_document(OnDocument::ShowWeb);
    world.run(5 * SECOND);
    let web = world.web().expect("it's there");
    assert_eq!(&*web.address, "/index.html");
    assert!(web.network && !web.runs_fully);
    assert_eq!(web.left_out[0].reason, OmissionReason::Missing);
    let paths: Vec<_> = web.files.all().iter().map(|file| &*file.path).collect();
    assert_eq!(paths.len(), 3);
    for request in ["/index.html", "/app.js?v=2", "/css/my%20style.css"] {
        asks_for(&mut world, request);
    }
    assert_eq!(world.library.ended, (3, 0));
    // A number that isn't in the list has its end, too.
    let page = world.document().number;
    world.asks_for(page, 999_999);
    world.settle();
    assert_eq!(world.library.ended, (3, 1));

    // A link that names a line means the text.
    world.open_document(file_at(0, HOME, Some(1)));
    world.run(5 * SECOND);
    let web = world
        .document()
        .news
        .page
        .web
        .as_ref()
        .expect("it can be a page");
    assert_eq!((web.opens, &web.state), (Form::Source, &WebState::NotAsked));
}

/// Each place that opens a document says with whose rights its computer may read it.
#[test]
fn a_page_is_read_with_the_rights_of_the_place_where_it_was_opened() {
    let mut world = World::new(2, 7);
    world.library.is_open = true;
    let (mut ask, mut fonso) = (String::new(), String::new());
    world.change_truth(|truth| {
        fonso = truth.hire(1);
        ask = truth.ask(&fonso);
    });
    world.open();
    world.run(MINUTE);
    world.library.has(1, HOME, PAGE.to_vec());
    for (id, place) in [("art_00000001", 3), ("art_00000002", 4)] {
        let library = &mut world.library;
        library.has_artifact(1, id, Some("text/html"), PAGE.to_vec());
        let artifact = library.artifacts.get_mut(&(1, id.into()));
        artifact.expect("it's there").hangs_on = Some((ask.clone(), place));
    }
    let computer = || key_of(1).as_str().into();
    let link = |from, source| OpenDocument::Linked {
        from,
        link: Box::new(Opens::Document {
            source,
            line: None,
            size: None,
            name: None,
        }),
    };
    let file = || Source::File {
        computer: computer(),
        path: HOME.into(),
    };
    let artifact = || Source::Artifact {
        computer: computer(),
        id: "art_00000001".into(),
    };
    let attached = |opens| OpenDocument::Attached {
        question: ask.as_str().into(),
        attachment: Box::new(Attachment {
            title: Some("Numbers".into()),
            kind: AttachmentKind::Artifact,
            mime: Some("text/html".into()),
            bytes: None,
            pixels: None,
            opens: Some(opens),
            review_news: None,
        }),
    };
    let board = || LinkIn::Board(fonso.as_str().into());
    let in_its_session = json!({
        "harness": "opencode", "session": format!("ses-{fonso}"), "path": HOME,
    });
    let on_the_question = json!({ "ask": ask, "artifact": "art_00000001" });
    let places: Vec<(&str, OpenDocument, Option<Value>)> = vec![
        (
            "a link in a chat",
            link(LinkIn::Chat(chat_at(1)), file()),
            Some(json!({ "harness": "opencode", "session": "ses_1", "path": HOME })),
        ),
        (
            "a link on a board",
            link(board(), file()),
            Some(in_its_session.clone()),
        ),
        (
            "a link on a board that nobody has asked about",
            OpenDocument::OnBoard {
                fonso: fonso.as_str().into(),
                target: phone_core::phone_words::Target::File {
                    path: HOME.into(),
                    line: None,
                },
            },
            Some(in_its_session.clone()),
        ),
        (
            "a file from elsewhere",
            link(LinkIn::Elsewhere, file()),
            None,
        ),
        (
            "an artifact from elsewhere",
            link(LinkIn::Elsewhere, artifact()),
            Some(json!({ "artifact": "art_00000001" })),
        ),
        (
            "an artifact on a question",
            attached(Leads::Artifact("art_00000001".into())),
            Some(on_the_question.clone()),
        ),
        (
            "what hangs on a question without an id",
            attached(Leads::Inline(4)),
            Some(json!({ "ask": ask, "artifact": "4" })),
        ),
        (
            "the file that notes are on",
            OpenDocument::Noted(Document::File {
                fonso: fonso.as_str().into(),
                path: HOME.into(),
            }),
            Some(in_its_session),
        ),
        (
            "what hangs on a question and has notes",
            OpenDocument::Noted(Document::Attachment {
                question: ask.as_str().into(),
                artifact: "art_00000001".into(),
            }),
            Some(on_the_question),
        ),
    ];
    for (place, open, params) in places {
        world.open_document(open);
        world.run(5 * SECOND);
        assert!(
            matches!(world.document().state(), State::Ready { .. }),
            "{place}"
        );
        world.on_document(OnDocument::ShowWeb);
        world.run(5 * SECOND);
        let Some(params) = params else {
            assert!(world.document().news.page.web.is_none(), "{place}");
            continue;
        };
        let WebState::There(web) = world.web_state() else {
            panic!("{place}: {:?}", world.web_state());
        };
        assert_eq!(world.library.bundle_of(web).params, params, "{place}");
    }
    // What isn't a document can't be opened as one.
    let from = LinkIn::Elsewhere;
    let link = Box::new(Opens::Web {
        address: "https://example.com".into(),
        misled: None,
    });
    let web = OpenPage::Document(OpenDocument::Linked { from, link });
    let refused = world.command(Kind::Open(web));
    world.settle();
    assert!(matches!(
        world.screens.ends[&refused],
        phone_core::End::Refused(phone_core::Refused::Malformed)
    ));
}

/// An HTML file is a text like any other for the notes, also while it's shown as a page.
#[test]
fn notes_can_be_on_the_text_of_a_page_that_hangs_on_a_question() {
    let mut world = World::new(1, 7);
    world.library.is_open = true;
    let mut ask = String::new();
    world.change_truth(|truth| {
        truth.notes = true;
        let fonso = truth.hire(0);
        ask = truth.ask(&fonso);
    });
    world.open();
    world.run(MINUTE);
    let id = "art_00000001";
    world
        .library
        .has_artifact(0, id, Some("text/html"), PAGE.to_vec());
    let artifact = world.library.artifacts.get_mut(&(0, id.into()));
    artifact.expect("it's there").hangs_on = Some((ask.clone(), 0));
    let noted = Document::Attachment {
        question: ask.as_str().into(),
        artifact: id.into(),
    };
    world.open_document(OpenDocument::Noted(noted.clone()));
    world.run(5 * SECOND);
    world.on_document(OnDocument::ShowWeb);
    world.run(5 * SECOND);
    assert!(world.web().is_some());
    world.open_page(OpenPage::Notes(OpenNotes::On(noted)));
    world.run(5 * SECOND);
    let shown = TextIs::Shown(sum_of(PAGE).as_str().into());
    assert_eq!(text_of_the_notes(&world), shown);
}

#[test]
fn a_refusal_that_can_pass_is_tried_again_by_the_person_only() {
    let mut world = opened();
    the_site(&mut world).refusal = Some("busy");
    world.on_document(OnDocument::ShowWeb);
    world.run(MINUTE);
    assert_eq!(world.web_state(), &WebState::Failed(PageTrouble::Busy));
    assert_eq!(world.library.calls["page.bundle"], 1);
    the_site(&mut world).refusal = Some("session_not_bound");
    world.on_document(OnDocument::ShowWeb);
    world.run(MINUTE);
    assert_eq!(world.web_state(), &WebState::Refused(NoPage::NotConnected));
    the_site(&mut world).refusal = None;
    world.on_document(OnDocument::ShowWeb);
    world.run(MINUTE);
    assert_eq!(world.library.calls["page.bundle"], 2, "this one is final");
}

/// A computer stores something when it seals a page, so that's a change, and its answer can get lost like that of any other. It has to
/// be asked for again then, and an unchanged page is the same one.
#[test]
fn a_page_whose_answer_was_lost_is_asked_for_again() {
    for manner in [Manner::LosesTheAnswer, Manner::DoesNotRun(NotRun::NotReady)] {
        let mut world = opened();
        world.library.seals = Some(manner);
        world.on_document(OnDocument::ShowWeb);
        world.run(SECOND);
        assert_eq!(world.library.calls["page.bundle"], 1);
        world.library.seals = None;
        world.run(35 * SECOND);
        assert!(world.web().is_some(), "{:?}", world.web_state());
        assert_eq!(world.library.calls["page.bundle"], 2);
        assert_eq!(world.library.served.len(), 1);
    }
}

/// An older computer has answered, too: it doesn't do that. So nobody reads that it doesn't answer.
#[test]
fn a_computer_that_makes_no_pages_says_so_at_once() {
    let mut world = opened();
    world.library.seals = Some(Manner::DoesNotRun(NotRun::NotOffered));
    world.on_document(OnDocument::ShowWeb);
    world.run(MINUTE);
    let not_offered = NoPage::Other("unknown_method".into());
    assert_eq!(world.web_state(), &WebState::Refused(not_offered));
    assert_eq!(world.library.calls["page.bundle"], 1);
}

/// A change can't be given up. So the answer for a page that was closed is dropped, and the next page waits for its turn.
#[test]
fn a_page_that_is_closed_while_it_is_sealed_holds_up_only_the_next_page() {
    let mut world = opened();
    world
        .library
        .has(0, "/w/other.html", b"<p>Others</p>".to_vec());
    world.library.seals = Some(Manner::Slow(10 * SECOND));
    world.on_document(OnDocument::ShowWeb);
    world.run(SECOND);
    world.show(View::Home);
    world.settle();
    assert_eq!(world.core().work_of_the_documents().open_calls, 0);
    world.open_document(file_at(0, "/w/other.html", None));
    world.run(2 * SECOND);
    world.library.seals = None;
    world.on_document(OnDocument::ShowWeb);
    world.run(3 * SECOND);
    assert_eq!(world.library.behind.len(), 1, "it waits for its turn");
    assert_eq!(world.web_state(), &WebState::Preparing);
    world.run(10 * SECOND);
    let web = world.web().expect("it's there");
    assert_eq!(world.library.bundle_of(web).named, "/w/other.html");
    asks_for(&mut world, "/index.html");
    assert_eq!(world.library.ended, (1, 0));
}

#[test]
fn a_message_doesnt_wait_for_a_page() {
    let mut world = writing(1, 1, 4);
    world.library.is_open = true;
    world.library.has(0, HOME, PAGE.to_vec());
    world.library.seals = Some(Manner::Slow(20 * SECOND));
    world.open_document(file_at(0, HOME, None));
    world.run(2 * SECOND);
    world.on_document(OnDocument::ShowWeb);
    world.run(SECOND);
    world.sends(0, "Look".into(), Vec::new());
    world.run(2 * SECOND);
    assert_eq!(world.writer.views.arrived.len(), 1);
    assert_eq!(world.web_state(), &WebState::Preparing);
    world.run(20 * SECOND);
    assert!(world.web().is_some());
}

/// Whoever waits always gets an end: when the time is over, when the page is closed, when another one is opened, and when the app
/// ends.
#[test]
fn a_file_that_never_comes_lets_everybody_go() {
    let waits = || {
        let mut world = opened();
        world.library.withheld.insert("app.js".into());
        world.on_document(OnDocument::ShowWeb);
        world.run(SECOND);
        asks_for(&mut world, "/app.js");
        asks_for(&mut world, "/app.js");
        assert_eq!(
            (world.library.asked.len(), world.library.ended),
            (2, (0, 0))
        );
        world
    };
    let mut world = waits();
    world.run(29 * SECOND);
    assert_eq!(world.library.asked.len(), 2);
    world.run(2 * SECOND);
    assert_eq!(
        (world.library.asked.len(), world.library.ended),
        (0, (0, 2))
    );

    let mut world = waits();
    world.show(View::Home);
    world.settle();
    assert_eq!(
        (world.library.asked.len(), world.library.ended),
        (0, (0, 2))
    );

    // The same bundle once more, by another number: nothing of the first opening reaches it.
    let mut world = waits();
    let (page, file) = (world.document().number, world.number_of("/index.html"));
    let artifact = "art_00000001";
    world
        .library
        .has_artifact(0, artifact, Some("text/html"), PAGE.to_vec());
    world.open_document(file_at(0, HOME, None));
    world.settle();
    assert_eq!(
        (world.library.asked.len(), world.library.ended),
        (0, (0, 2))
    );
    world.on_document(OnDocument::ShowWeb);
    world.run(5 * SECOND);
    assert_ne!(world.number_of("/index.html"), file);
    world.asks_for(page, file);
    world.settle();
    let now = world.document().number;
    world.asks_for(now, file);
    world.settle();
    assert_eq!(world.library.ended, (0, 4), "an old number means nothing");
    asks_for(&mut world, "/index.html");
    assert_eq!(world.library.ended, (1, 4));

    // `end_core` looks whether anybody still waits.
    let mut world = waits();
    world.end_core();
    assert_eq!(world.library.ended, (0, 2));
}

#[test]
fn a_file_that_android_has_deleted_comes_again_when_somebody_asks_once_more() {
    let mut world = drawn();
    let files = world.document_files();
    for name in files.keys() {
        fs::remove_file(world.documents_folder().join(name)).expect("it was there");
        world.library.lost.insert(name.clone());
    }
    world.library.counts_anew();
    asks_for(&mut world, "/app.js");
    // The world says that the file is gone and asks again at once, and that call waits for the look at the folder.
    world.run(5 * SECOND);
    assert_eq!(world.library.ended, (1, 1));
    assert!(world.library.calls["artifact.read_range"] >= 1);
    assert!(world.document_files().contains_key(&sum_of(b"draw()")));
}

#[test]
fn a_changed_page_is_another_one_with_other_numbers() {
    let mut world = drawn();
    let (page, before) = (world.document().number, world.web().cloned());
    let before = before.expect("it's there");
    world.library.has(0, HOME, b"<p>Other numbers</p>".to_vec());
    world.run(2 * MINUTE);
    assert!(world.document().news.page.newer);
    let still = world
        .web()
        .expect("it stays until the person wants the newer one");
    assert_eq!(still.entry, before.entry);
    world.on_document(OnDocument::ShowNewer);
    world.run(5 * SECOND);
    let after = world.web().expect("it's there").entry;
    assert_ne!(after, before.entry);
    world.asks_for(page, before.entry);
    world.settle();
    assert_eq!(world.library.ended, (0, 1));
    asks_for(&mut world, "/index.html");
    assert_eq!(world.library.ended, (1, 1));
}

#[test]
fn a_page_runs_fully_until_its_computer_is_gone_or_the_phone_has_signed_out() {
    let runs_fully = |world: &mut World| {
        world.open_document(file_at(0, HOME, None));
        world.run(2 * SECOND);
        world.on_document(OnDocument::ShowWeb);
        world.run(5 * SECOND);
        world.web().expect("it's there").runs_fully
    };
    let confirmed = || {
        let mut world = drawn();
        world.on_document(OnDocument::RunFully);
        world.settle();
        assert!(world.web().expect("it's there").runs_fully);
        world
    };
    let on_the_disk = |world: &World| {
        let opening = phone_store::Opening {
            folder: world.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        };
        let opened = phone_store::open(opening).expect("nobody else has it");
        String::from_utf8(opened.cache.run_fully().expect("it can be read")).expect("a text")
    };
    let mut world = confirmed();
    world.show(View::Home);
    world.end_core();
    assert!(on_the_disk(&world).contains(&key_of(0)));
    world.open();
    world.run(5 * SECOND);
    assert!(runs_fully(&mut world), "also after another start");
    // A page that has changed asks again.
    the_site(&mut world).beside.pop();
    assert!(!runs_fully(&mut world));

    let mut world = confirmed();
    world.show(View::Home);
    world.join(member_of([]));
    world.run(SECOND);
    world.end_core();
    assert!(!on_the_disk(&world).contains(&key_of(0)));

    let mut world = confirmed();
    world.command(Kind::Leave(OnLeaving::Ask));
    world.run(SECOND);
    world.remove_phone();
    world.run(5 * MINUTE);
    assert_eq!(world.started_over, 1);
    world.end_core();
    assert!(!on_the_disk(&world).contains(&key_of(0)));
}

/// The list of a page is read in its order among the writes, so it's there when its turn comes. Wherever the app ends, the next one
/// finds no half file and can show the page.
#[test]
fn an_end_of_the_app_at_any_step_costs_no_page() {
    let mut were_there = 0;
    for steps in (0..240).step_by(3) {
        let mut world = opened();
        world.on_document(OnDocument::ShowWeb);
        for _ in 0..steps {
            does_one_thing(&mut world);
        }
        if let Some(web) = world.web() {
            were_there += 1;
            let (page, entry) = (world.document().number, web.entry);
            world.asks_for(page, entry);
        }
        world.end_core();
        world.view = View::Home;
        world.person.open = None;
        world.screens.document = None;
        world.open();
        world.settle();
        world.end_core();
        the_folder_is_as_its_notes_say(&world);
        world.open();
        world.run(5 * SECOND);
        world.open_document(file_at(0, HOME, None));
        world.run(2 * SECOND);
        world.on_document(OnDocument::ShowWeb);
        world.run(5 * SECOND);
        asks_for(&mut world, "/css/my%20style.css");
        assert_eq!(
            world.library.ended.0,
            1 + u32::from(world.library.ended.0 > 1)
        );
    }
    assert!(
        (10..80).contains(&were_there),
        "it never got that far: {were_there}"
    );
}

/// A computer that is older gives a file only in pieces of 32 KB, and says so with the code of its refusal.
#[test]
fn an_older_computer_gives_its_files_in_small_pieces() {
    for is_older in [false, true] {
        let mut world = world(1);
        if is_older {
            world.library.older.insert(0);
        }
        // Bytes that are no JSON and no text.
        let bytes: Vec<u8> = (0..100 * KIB).map(|at| (at % 251) as u8 | 0x80).collect();
        world.library.has(0, "/w/table.bin", bytes.clone());
        world.open_document(file_at(0, "/w/table.bin", None));
        world.run(10 * SECOND);
        assert_eq!(world.shown_bytes(), bytes);
        assert_eq!(world.library.calls["operator.file_read_range"], 1);
        let small = if is_older { 4 } else { 1 };
        assert_eq!(world.library.calls["operator.file_read"], small);
    }
}

#[test]
fn what_a_page_with_40_files_costs() {
    let mut world = world(1);
    let files: Vec<_> = (0..39)
        .map(|n| (format!("files/{n}.js"), text(n, 2 * MIB / 40)))
        .collect();
    let page = text(99, 2 * MIB / 40);
    let whole: usize = page.len() + files.iter().map(|(_, bytes)| bytes.len()).sum::<usize>();
    let id = "art_00000001";
    world.library.has_artifact(0, id, Some("text/html"), page);
    let mut its_site = site(&[]);
    its_site.beside = files;
    world.library.sites.insert((0, id.into()), its_site);
    let costs = |world: &mut World| {
        world.library.counts_anew();
        let before = world.core().work_of_the_documents();
        world.open_document(artifact_at(0, id));
        world.run(2 * SECOND);
        world.on_document(OnDocument::ShowWeb);
        world.run(20 * SECOND);
        let page = world.document().number;
        let web = world.web().expect("it's there");
        let numbers: Vec<_> = web.files.all().iter().map(|file| file.number).collect();
        assert_eq!(numbers.len(), 40);
        let had = world.library.ended.0;
        for number in numbers {
            world.asks_for(page, number);
        }
        world.settle();
        assert_eq!(world.library.ended.0, had + 40);
        let after = world.core().work_of_the_documents();
        let writes = (
            after.writes.0 - before.writes.0,
            after.writes.1 - before.writes.1,
        );
        println!(
            "calls {:?}, bytes {:?}, writes {writes:?}, notes {}, batches {}, most held {}",
            world.library.calls,
            world.library.bytes,
            after.notes - before.notes,
            world.document().batches,
            after.most_held
        );
        assert!(after.most_held <= MIB as u64);
        // The list with its 40 files crosses to the screen once, and not again with each file that arrives.
        assert!(
            world.document().batches <= 8,
            "{}",
            world.document().batches
        );
        world.show(View::Home);
        world.settle();
        let notes = after.notes - before.notes;
        (world.library.calls.clone(), writes, notes)
    };
    let (calls, writes, _) = costs(&mut world);
    assert_eq!(calls["page.bundle"], 1);
    // One for the document, one for the list, and one for each of the other files.
    assert_eq!(calls["artifact.read_range"], 41);
    assert_eq!(writes.0, 41);
    assert!(writes.1 as usize >= whole);
    // Nothing of an unchanged page comes a second time.
    let (calls, writes, notes) = costs(&mut world);
    assert_eq!(calls["page.bundle"], 1);
    assert!(!calls.contains_key("artifact.read_range"), "{calls:?}");
    assert_eq!(writes, (0, 0));
    // The document and the list of its page. Each one is a transaction on the thread of the storage.
    assert_eq!(notes, 2);
    world.end_core();
    assert_eq!(notes_on_the_disk(&world).len(), 41);
}

/// The call of whoever draws the page, with the real threads of a core.
#[test]
fn a_call_for_a_file_waits_on_its_own_thread_and_ends_with_the_core() {
    let mut test = Test::new();
    {
        let mut library = test.library.lock().expect("nobody panics with it");
        library.has(0, HOME, PAGE.to_vec());
        let files: [(&str, &[u8]); 2] = [("app.js", b"draw()"), ("late.js", b"never")];
        library.sites.insert((0, HOME.into()), site(&files));
        library.withheld.insert("late.js".into());
    }
    let handle = test.open(OnBoard::Serves);
    test.comes_to_rest(handle);
    test.command(
        handle,
        Kind::Open(OpenPage::Document(file_at(0, HOME, None))),
    );
    while test.screens.document.is_none() {
        test.take_later(handle);
    }
    let page = test.screens.document.as_ref().expect("it's there").number;
    let shows = PageInput::Document(OnDocument::ShowWeb);
    test.command(handle, Kind::OnPage(page, shows));
    let web = loop {
        let document = test.screens.document.as_ref().expect("it's there");
        if let Some(WebState::There(web)) = document.news.page.web.as_ref().map(|web| &web.state) {
            break web.clone();
        }
        test.take_later(handle);
    };
    let number = |request: &str| web.files.number_of(request).expect("it's in the list");
    let stored = test.cores.page_file(handle, page, number("/app.js"));
    let Some(Stored::Folder(name)) = stored else {
        panic!("{stored:?}");
    };
    let path = test.cache.path().join("documents").join(&*name);
    assert_eq!(fs::read(path).expect("it's there"), b"draw()");
    assert_eq!(test.cores.page_file(handle, page, 999_999), None);
    assert_eq!(
        test.cores.page_file(handle, page + 1, number("/app.js")),
        None
    );

    let (tells, end) = channel();
    let (cores, late) = (test.cores.clone(), number("/late.js"));
    thread::spawn(move || {
        let _ = tells.send(None);
        let _ = tells.send(Some(cores.page_file(handle, page, late)));
    });
    assert_eq!(end.recv(), Ok(None), "it has begun");
    test.takes_turns(handle);
    assert_eq!(end.try_recv(), Err(TryRecvError::Empty), "it waits");
    test.cores.close(handle);
    // Long before the 30 seconds of the call are over.
    assert_eq!(end.recv_timeout(Duration::from_secs(20)), Ok(Some(None)));
    assert_eq!(test.cores.page_file(handle, page, late), None);
}
