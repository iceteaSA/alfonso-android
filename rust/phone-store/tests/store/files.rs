//! The files of messages and drafts: whose they are after each write, and which of them belong to nobody.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use phone_store::{
    AnswerPhotos, Draft, Error, Field, FileChange, FileOwner, KeptFile, OutboxChange,
    QuestionField, Sent, SentFile, Words, sort,
};
use phone_views::StoreAction;

use crate::support::*;

fn photo(id: &str) -> SentFile {
    SentFile {
        id: id.into(),
        stored_as: format!("{id}.jpg"),
        name: format!("Holiday {id}.jpg"),
        mime: "image/jpeg".into(),
        size: 300_000,
        sha256: "c3".repeat(32),
        long_side: Some(2560),
    }
}

/// Adds photos to Ada's draft.
fn attach(sent: &Sent, ids: &[&str]) {
    for id in ids {
        sent.add_file(&field("ada"), &"studio".into(), &photo(id), 1_000)
            .unwrap();
    }
}

fn begin<'a>(id: &'a str, field: Option<&'a Field>, files: &'a [&'a str]) -> OutboxChange<'a> {
    OutboxChange::Begin {
        id,
        record: b"one",
        field,
        // Which words the draft has is told by the tests of the outbox.
        edition: u32::MAX,
        text: "",
        files,
        from: None,
        written: None,
    }
}

/// The ids of the files, by their owners in the order of the store.
fn whose(sent: &Sent) -> Vec<(FileOwner, String)> {
    let files = sent.files().unwrap().into_iter();
    files.map(|kept| (kept.owner, kept.file.id)).collect()
}

fn of(message: &str, files: &[&str]) -> Vec<(FileOwner, String)> {
    let owner = FileOwner::Message(message.into());
    (files.iter())
        .map(|file| (owner.clone(), (*file).into()))
        .collect()
}

fn of_ada(files: &[&str]) -> Vec<(FileOwner, String)> {
    let owner = FileOwner::Draft(field("ada"));
    (files.iter())
        .map(|file| (owner.clone(), (*file).into()))
        .collect()
}

#[test]
fn taking_in_a_message_keeps_its_record_and_files_together_without_ending_a_draft() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    let words = draft("Keep writing");
    sent.save_draft(&ada, &"studio".into(), &words).unwrap();
    attach(&sent, &["draft-photo"]);
    for id in ["first", "second"] {
        sent.stage("import", &photo(id), 1_000).unwrap();
    }
    sent.stage("other", &photo("unrelated"), 1_000).unwrap();
    let take_in = |files| OutboxChange::TakeIn {
        id: "m",
        brought: "import",
        record: b"imported",
        files,
    };

    assert!(
        sent.write_outbox(&[take_in(&["first", "missing"])])
            .is_err()
    );
    assert!(
        sent.write_outbox(&[take_in(&["first", "unrelated"])])
            .is_err()
    );
    assert!(sent.outbox().unwrap().is_empty());
    assert_eq!(
        sent.staged("import").unwrap(),
        vec![photo("first"), photo("second")]
    );

    sent.write_outbox(&[take_in(&["second", "first"])]).unwrap();
    assert_eq!(sent.staged("other").unwrap(), vec![photo("unrelated")]);
    let expected = [
        of_ada(&["draft-photo"]),
        of("m", &["second", "first"]),
        vec![(FileOwner::Staged("other".into()), "unrelated".into())],
    ]
    .concat();
    assert_eq!(whose(&sent), expected);
    assert_eq!(sent.outbox().unwrap()[0].record, b"imported");
    assert_eq!(sent.draft(&ada), Ok(Some(words)));
}

#[test]
fn a_draft_can_have_files_and_no_words() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (ada, studio) = (field("ada"), "studio".into());
    attach(&sent, &["b", "a"]);
    let empty = draft("");
    assert_eq!(sent.draft(&ada), Ok(Some(empty.clone())));
    sent.save_draft(&ada, &studio, &draft("Look")).unwrap();
    drop(sent);

    let sent = folder.open().sent;
    assert_eq!(sent.draft_files(&ada), Ok(vec![photo("b"), photo("a")]));
    // Without its words it's still there, and without its files, too.
    sent.save_draft(&ada, &studio, &empty).unwrap();
    assert_eq!(sent.draft(&ada), Ok(Some(empty)));
    sent.remove_file(&ada, "b").unwrap();
    assert_eq!(whose(&sent), of_ada(&["a"]));
    sent.remove_file(&ada, "a").unwrap();
    assert_eq!(sent.draft(&ada), Ok(None));
    assert_eq!(sent.freed_files(), ["b.jpg", "a.jpg"]);
    assert_eq!(sent.freed_files(), [""; 0], "each is named once");

    attach(&sent, &["c"]);
    sent.delete_draft(&ada).unwrap();
    assert_eq!((whose(&sent), sent.draft(&ada)), (vec![], Ok(None)));
    assert_eq!(sent.freed_files(), ["c.jpg"]);
}

#[test]
fn a_message_takes_exactly_its_files_or_does_not_begin() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    attach(&sent, &["a", "b", "c"]);
    sent.save_draft(&ada, &"studio".into(), &draft("Look"))
        .unwrap();
    for (field, files) in [
        (Some(&ada), &["a", "gone"][..]),
        (None, &["a"][..]),
        (Some(&field("bo")), &["a"][..]),
    ] {
        let written = sent.write_outbox(&[begin("m-1", field, files)]);
        assert!(matches!(written, Err(Error::System(_))), "{written:?}");
    }
    assert_eq!(sent.outbox(), Ok(vec![]));
    assert_eq!(whose(&sent), of_ada(&["a", "b", "c"]));
    assert_eq!(sent.draft(&ada), Ok(Some(draft("Look"))));

    // The order is the message's. What the person has added meanwhile stays in the field.
    sent.write_outbox(&[begin("m-1", Some(&ada), &["b", "a"])])
        .unwrap();
    let expected = [of_ada(&["c"]), of("m-1", &["b", "a"])].concat();
    assert_eq!(whose(&sent), expected);
    assert_eq!(sent.draft(&ada), Ok(Some(draft(""))));
    // It isn't the draft's any more.
    sent.remove_file(&ada, "a").unwrap();
    assert_eq!(whose(&sent), expected);
    assert_eq!(sent.freed_files(), [""; 0]);
}

#[test]
fn a_message_under_a_new_id_has_the_same_files() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    attach(&sent, &["a", "b"]);
    let ada = field("ada");
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a", "b"])])
        .unwrap();
    let upload = FileChange::Upload {
        file: "a",
        upload: b"known",
    };
    sent.write_files(&[upload]).unwrap();
    // The end of the old one is in the same write, whichever comes first.
    let (old, new) = (
        OutboxChange::Keep {
            id: "m-1",
            record: b"gone",
        },
        OutboxChange::Begin {
            id: "m-1-p1",
            record: b"two",
            field: None,
            edition: 0,
            text: "",
            files: &["a", "b"],
            from: Some("m-1"),
            written: None,
        },
    );
    sent.write_outbox(&[old, new]).unwrap();
    assert_eq!(whose(&sent), of("m-1-p1", &["a", "b"]));
    assert_eq!(sent.files().unwrap()[0].upload, Some(b"known".into()));
    let missing = OutboxChange::Begin {
        id: "m-2",
        record: b"three",
        field: None,
        edition: 0,
        text: "",
        files: &["a", "b", "c"],
        from: Some("m-1-p1"),
        written: None,
    };
    assert!(sent.write_outbox(&[missing]).is_err());
    assert_eq!(whose(&sent), of("m-1-p1", &["a", "b"]));
}

#[test]
fn editing_a_file_only_message_refreshes_the_open_draft() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (ada, studio) = (field("ada"), "studio".into());
    attach(&sent, &["a"]);
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a"])])
        .unwrap();
    sent.save_draft(&ada, &studio, &draft("And this")).unwrap();
    let before = sent.draft(&ada).unwrap().unwrap();

    sent.write_outbox(&[OutboxChange::HandBack {
        id: "m-1",
        record: b"gone",
        field: &ada,
        computer: &studio,
        text: "",
        answers: None,
        urgent: false,
        at: 1_000,
    }])
    .unwrap();

    let after = sent.draft(&ada).unwrap().unwrap();
    assert_eq!(sent.draft_files(&ada), Ok(vec![photo("a")]));
    assert_eq!(after.text, before.text);
    assert!(
        after.edition > before.edition,
        "the open composer does not reload the returned attachment"
    );
}

#[test]
fn words_and_files_come_back_together_in_front_of_what_is_there() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (ada, studio) = (field("ada"), "studio".into());
    attach(&sent, &["a", "b"]);
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a", "b"])])
        .unwrap();
    let upload = FileChange::Upload {
        file: "a",
        upload: b"known",
    };
    sent.write_files(&[upload]).unwrap();
    // Meanwhile the person has begun something else.
    attach(&sent, &["c", "d"]);
    sent.save_draft(&ada, &studio, &draft("And this")).unwrap();
    let hand_back = |text| OutboxChange::HandBack {
        id: "m-1",
        record: b"gone",
        field: &ada,
        computer: &studio,
        text,
        answers: None,
        urgent: false,
        at: 1_000,
    };
    sent.write_outbox(&[hand_back("Look")]).unwrap();
    let back = Draft {
        edition: 1,
        cursor: Some(4),
        ..draft("Look\n\nAnd this")
    };
    assert_eq!(sent.draft(&ada), Ok(Some(back)));
    assert_eq!(whose(&sent), of_ada(&["a", "b", "c", "d"]));
    let files = sent.files().unwrap();
    assert!(files.iter().all(|kept| kept.upload.is_none()));
    // An upload that is told of only now belongs to nothing any more.
    sent.write_files(&[upload]).unwrap();
    assert_eq!(sent.files(), Ok(files));

    // Files alone make no empty lines.
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a"])])
        .unwrap();
    let here = Draft {
        edition: 1,
        ..draft("Here")
    };
    sent.save_draft(&ada, &studio, &here).unwrap();
    sent.write_outbox(&[hand_back("")]).unwrap();
    assert_eq!(sent.draft(&ada), Ok(Some(Draft { edition: 2, ..here })));
    assert_eq!(whose(&sent), of_ada(&["a", "b", "c", "d"]));
}

/// A command that a core has carried out without having answered it is given to the next one.
#[test]
fn a_file_that_is_added_twice_is_there_once() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    attach(&sent, &["a", "b"]);
    attach(&sent, &["a"]);
    assert_eq!(whose(&sent), of_ada(&["a", "b"]));
    // It has gone with a message since, and doesn't come back to the field.
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a", "b"])])
        .unwrap();
    attach(&sent, &["a"]);
    assert_eq!(sent.draft(&ada), Ok(None));
    assert_eq!(sent.draft_files(&ada), Ok(Vec::new()));
}

#[test]
fn the_files_of_a_message_go_with_its_words() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    attach(&sent, &["a", "b", "c"]);
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a"])])
        .unwrap();
    sent.write_outbox(&[begin("m-2", Some(&ada), &["b"])])
        .unwrap();
    let taken = OutboxChange::Keep {
        id: "m-1",
        record: b"taken",
    };
    sent.write_outbox(&[taken]).unwrap();
    assert_eq!(sent.freed_files(), [""; 0]);
    let bare = OutboxChange::Bare {
        id: "m-1",
        record: b"only the id",
    };
    sent.write_outbox(&[bare]).unwrap();
    assert_eq!(sent.freed_files(), ["a.jpg"]);
    assert_eq!(sent.outbox().unwrap().len(), 2, "the id stays");
    sent.write_outbox(&[OutboxChange::Forget { id: "m-2" }])
        .unwrap();
    assert_eq!(sent.freed_files(), ["b.jpg"]);
    assert_eq!(whose(&sent), of_ada(&["c"]));
}

#[test]
fn a_smaller_photo_takes_the_place_of_the_old_one_in_one_write() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    attach(&sent, &["a"]);
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a"])])
        .unwrap();
    let smaller = SentFile {
        stored_as: "a-2.jpg".into(),
        size: 90_000,
        sha256: "d4".repeat(32),
        long_side: Some(1280),
        ..photo("a")
    };
    let replaced = FileChange::Replaced {
        file: &smaller,
        upload: b"small",
    };
    sent.write_files(&[replaced]).unwrap();
    let kept = KeptFile {
        owner: FileOwner::Message("m-1".into()),
        file: smaller.clone(),
        upload: Some(b"small".into()),
    };
    assert_eq!(sent.files(), Ok(vec![kept]));
    assert_eq!(sent.freed_files(), ["a.jpg"]);
    // The same once more frees nothing.
    sent.write_files(&[replaced]).unwrap();
    assert_eq!(sent.freed_files(), [""; 0]);
}

/// Nothing of a write that has failed is there, and no file may be deleted for it.
#[test]
fn a_write_that_fails_frees_nothing() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    attach(&sent, &["a"]);
    sent.write_outbox(&[begin("m-1", Some(&ada), &["a"])])
        .unwrap();
    let changes = [
        OutboxChange::Forget { id: "m-1" },
        begin("m-2", Some(&ada), &["gone"]),
    ];
    assert!(sent.write_outbox(&changes).is_err());
    assert_eq!(sent.freed_files(), [""; 0]);
    assert_eq!(whose(&sent), of("m-1", &["a"]));
}

#[test]
fn files_of_a_draft_go_with_its_computer_unless_the_fonso_has_moved() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    attach(&sent, &["a"]);
    let (bo, studio) = (field("bo"), "studio".into());
    sent.add_file(&bo, &studio, &photo("b"), 1_000).unwrap();
    sent.write_outbox(&[begin("m-1", None, &[])]).unwrap();
    let mut settings = sort(vec![StoreAction::Forget(studio)]).0;
    settings.stays(Words::Draft(field("ada")), "laptop".into());
    sent.write_settings(&settings).unwrap();
    assert_eq!(whose(&sent), of_ada(&["a"]));
    assert_eq!(sent.freed_files(), ["b.jpg"]);
}

fn put(path: &Path, at: i64) {
    fs::write(path, "bytes").unwrap();
    let at: SystemTime = UNIX_EPOCH + Duration::from_millis(at.unsigned_abs());
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(at).unwrap();
}

#[test]
fn files_without_a_line_go_when_they_are_older_than_an_hour() {
    const NOW: i64 = 1_800_000_000_000;
    const HOUR: i64 = 60 * 60 * 1_000;
    let folder = Folder::new();
    let sent = folder.open().sent;
    let outgoing = folder.file("outgoing");
    assert_eq!(sent.files_of_nobody(&outgoing, NOW), Ok(vec![]));
    fs::create_dir(&outgoing).unwrap();
    fs::create_dir(outgoing.join("a folder")).unwrap();
    attach(&sent, &["draft", "message"]);
    let ada = field("ada");
    sent.write_outbox(&[begin("m-1", Some(&ada), &["message"])])
        .unwrap();
    for (name, at) in [
        ("draft.jpg", NOW - 9 * HOUR),
        ("message.jpg", NOW - 9 * HOUR),
        // It was just copied, and its line comes in a moment.
        ("new.jpg", NOW - HOUR),
        ("nobody.jpg", NOW - HOUR - 1),
        // Somebody has set the clock back.
        ("ahead.jpg", NOW + 9 * HOUR),
    ] {
        put(&outgoing.join(name), at);
    }
    let mut found = sent.files_of_nobody(&outgoing, NOW).unwrap();
    found.sort();
    let expected = ["ahead.jpg", "nobody.jpg"].map(|name| outgoing.join(name));
    assert_eq!(found, expected);
}

fn of_question(question: &str, field: QuestionField, photos: &[&str]) -> Vec<(FileOwner, String)> {
    let owner = FileOwner::Question(question.into(), field);
    (photos.iter())
        .map(|photo| (owner.clone(), (*photo).into()))
        .collect()
}

/// The words of a half-written answer and its photos are one thing: they are written together, and they go together.
#[test]
fn the_photos_of_an_answer_are_exactly_those_that_were_kept_with_it() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let (question, studio) = ("ask-1".into(), "studio".into());
    let keep = |answer: &[&str], back: &[&str]| {
        let photos = |ids: &[&str]| ids.iter().map(|id| photo(id)).collect::<Vec<_>>();
        let (answer, back) = (photos(answer), photos(back));
        let photos = AnswerPhotos {
            answer: &answer,
            back: &back,
        };
        (sent.save_answer(&question, &studio, b"half", 1, photos, &[])).unwrap();
    };
    let is = |answer: &[&str], back: &[&str]| {
        let mut all = of_question("ask-1", QuestionField::Answer, answer);
        all.extend(of_question("ask-1", QuestionField::Back, back));
        assert_eq!(whose(&sent), all);
    };
    keep(&["b", "a"], &["c"]);
    is(&["b", "a"], &["c"]);
    assert_eq!(sent.freed_files(), Vec::<String>::new());

    // What is known of an upload stays when another photo goes.
    let upload = FileChange::Upload {
        file: "a",
        upload: b"far",
    };
    sent.write_files(&[upload]).unwrap();
    keep(&["a", "d"], &["c"]);
    is(&["a", "d"], &["c"]);
    assert_eq!(sent.freed_files(), ["b.jpg"]);
    let upload = |sent: &Sent| sent.files().unwrap()[0].upload.clone();
    assert_eq!(upload(&sent), Some(b"far".to_vec()));

    sent.delete_answer(&question).unwrap();
    assert_eq!(whose(&sent), []);
    let mut freed = sent.freed_files();
    freed.sort();
    assert_eq!(freed, ["a.jpg", "c.jpg", "d.jpg"]);
    // Something that is still told of its upload finds nothing.
    let late = FileChange::Upload {
        file: "a",
        upload: b"further",
    };
    sent.write_files(&[late]).unwrap();
    assert_eq!(whose(&sent), []);
}

#[test]
fn the_photos_of_an_answer_go_with_its_computer() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    for (question, computer) in [
        ("ask-1", "studio"),
        ("ask-2", "laptop"),
        ("ask-3", "studio"),
    ] {
        let photos = [photo(question)];
        let photos = AnswerPhotos {
            answer: &photos,
            back: &[],
        };
        (sent.save_answer(&question.into(), &computer.into(), b"half", 1, photos, &[])).unwrap();
    }
    // The third question has moved to the laptop since.
    let mut settings = sort(vec![StoreAction::Forget("studio".into())]).0;
    settings.stays(Words::Answer("ask-3".into()), "laptop".into());
    sent.write_settings(&settings).unwrap();
    let mut left = of_question("ask-2", QuestionField::Answer, &["ask-2"]);
    left.extend(of_question("ask-3", QuestionField::Answer, &["ask-3"]));
    assert_eq!(whose(&sent), left);
    assert_eq!(sent.freed_files(), ["ask-1.jpg"]);
}
