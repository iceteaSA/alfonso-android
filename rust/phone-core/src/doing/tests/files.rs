//! Files on their way to a computer, before their message goes.

use chat_files::File;
use chat_outbox::{FileId, FileTrouble, MessageId, State as Stands, WaitsFor, Why};
use phone_changes::{Order as Sequence, Stop, Tap};
use phone_store::Field;
use phone_views::ChatOf;

use super::*;
use crate::doing::SeenChat;
use crate::driver::{Carries, NotRun, UnknownCause};
use crate::kotlin::Refused;
use crate::pages::{InField, OnMessage, ToFonso, Unarrived};
use crate::replies::text_of;

const KIB: u64 = 1024;

fn photo(id: &str, size: u64) -> File {
    File {
        id: FileId::new(id),
        stored_as: format!("{id}.jpg"),
        name: format!("{id} by the sea.jpg"),
        mime: "image/jpeg".into(),
        size,
        sha256: "c3".repeat(32),
        long_side: Some(4_000),
    }
}

fn chat() -> SeenChat {
    SeenChat {
        fonso: "ada".into(),
        chat: ChatOf::At {
            computer: STUDIO.into(),
            harness: "opencode".into(),
            session: "ses-1".into(),
        },
        place_was_read: true,
        on: Some(STUDIO.into()),
        sleep: crate::doing::Sleep::Unknown,
    }
}

fn sends(bench: &mut Bench, id: CommandId, files: &[File]) {
    for file in files {
        bench.does(|doing, _| doing.file_was_attached(file.clone()));
    }
    let to = ToFonso {
        edition: 0,
        fonso: "ada".into(),
        text: format!("Look {id}"),
        files: files.iter().map(|file| file.id.clone()).collect(),
    };
    bench.seen.chats = vec![chat()];
    bench.does(|doing, now| doing.writes_to_a_fonso(id, to, chat(), false, now));
}

fn message(bench: &Bench) -> Unarrived {
    let mut messages = bench.doing.messages_of(&"ada".into());
    assert_eq!(messages.len(), 1);
    messages.remove(0)
}

fn begins(bench: &mut Bench, upload: &str, more: &Value) {
    assert_eq!(bench.changes[0].1, "upload.begin");
    let mut body = json!({"upload_id": upload, "destination": "prompt"});
    let more = more.as_object().expect("an object").clone();
    body.as_object_mut().expect("an object").extend(more);
    bench.change_ends(ran(&body));
}

/// The piece that is out arrives, and the computer says so after this time.
fn arrives(bench: &mut Bench, after: Millis) {
    let (number, operation, params) = bench.changes[0].clone();
    assert_eq!(operation, "upload.chunk");
    let piece = bench.pieces.pop().expect("it has bytes");
    assert_eq!(params["offset"], piece.offset);
    bench.does(|doing, now| doing.change_leaves(number, now));
    bench.waits(after);
    bench.change_ends(ran(&json!({ "committed": piece.offset + piece.length })));
}

fn is_finished(bench: &mut Bench, upload: &str) {
    assert_eq!(bench.changes[0].1, "upload.finish");
    bench.change_ends(ran(&json!({"attachment_id": upload, "size": 1})));
}

#[test]
fn a_photo_goes_piece_by_piece_and_its_message_behind_it() {
    let mut bench = Bench::new();
    sends(&mut bench, 1, &[photo("a", 200 * KIB)]);
    assert_eq!(
        bench.said(),
        [
            "outbox: begin with the draft",
            "reply 1: Done",
            "change upload.begin",
            "look session.details",
        ]
    );
    let (_, _, params) = &bench.changes[0];
    let begin = json!({
        "session": "ses-1", "harness": "opencode", "name": "a by the sea.jpg", "mime": "image/jpeg",
        "size": 200 * KIB, "sha256": "c3".repeat(32), "prompt": true,
    });
    assert_eq!(*params, begin);
    begins(&mut bench, "up1", &json!({}));
    // Its id is on the storage before anything goes there.
    assert_eq!(bench.said(), ["files", "change upload.chunk"]);
    let piece = FilePiece {
        path: "/outgoing/a.jpg".into(),
        offset: 0,
        length: 128 * KIB,
        form: chat_files::PieceForm::Raw,
    };
    assert_eq!(bench.pieces, [piece]);
    arrives(&mut bench, 500);
    // Nothing is written for a piece: the computer knows how far it is.
    assert_eq!(bench.said(), ["change upload.chunk"]);
    assert_eq!(bench.pieces[0].length, 72 * KIB);
    arrives(&mut bench, 500);
    is_finished(&mut bench, "up1");
    assert_eq!(
        bench.said(),
        [
            "change upload.finish",
            "files",
            "outbox: keep",
            "change session.enqueue_user_message",
        ]
    );
    let (_, _, params) = &bench.changes[0];
    let part = json!({
        "type": "file", "attachment_id": "up1", "filename": "a by the sea.jpg", "mime": "image/jpeg",
    });
    assert_eq!(params["parts"], json!([part]));
    assert_eq!(params["clientMessageId"], text_of(1));
}

/// The person taps "stop" while a photo is on its way, and posts in a room. Neither waits for a piece.
#[test]
fn a_piece_holds_up_nothing_but_the_next_one() {
    let mut bench = Bench::new();
    sends(&mut bench, 1, &[photo("a", 900 * KIB)]);
    begins(&mut bench, "up1", &json!({}));
    let stop = Tap::Stop(Stop {
        harness: "opencode".into(),
        session: "ses-2".into(),
        run: "run-1".into(),
    });
    let post = crate::pages::Post {
        edition: 0,
        room: "rm-1".into(),
        text: "Hello".into(),
        urgent: false,
        answers: None,
    };
    bench.does(|doing, now| doing.posts(2, &STUDIO.into(), post, now));
    bench.does(|doing, now| doing.tap(3, &STUDIO.into(), (stop, None), false, now));
    let out = |bench: &Bench| -> Vec<_> { bench.changes.iter().map(|its| its.1.clone()).collect() };
    let all = ["upload.chunk", "rooms.post", "session.stop"];
    assert_eq!(out(&bench), all);
    // All of them are at the library now, and its order lets each go by itself.
    let orders = [Sequence::UPLOADS, Sequence::room("rm-1"), Sequence::Now];
    assert!(bench.orders.ends_with(&orders), "{:?}", bench.orders);
    bench.change_ends(ran(&json!({"state": "stopped"})));
    bench.change_ends(ran(&json!({"eventId": "ev-1", "state": "committed"})));
    assert_eq!(out(&bench), ["upload.chunk"]);
    arrives(&mut bench, 100);
    assert_eq!(out(&bench), ["upload.chunk"]);
}

#[test]
fn a_break_in_the_middle_costs_one_piece_and_the_message_goes_once() {
    let mut bench = Bench::new();
    sends(&mut bench, 1, &[photo("a", 200 * KIB)]);
    begins(&mut bench, "up1", &json!({}));
    bench.pieces.clear();
    bench.hear(Fact::SessionDown(1));
    bench.change_ends(ChangeEnd::Unknown(UnknownCause::ConnectionEnded));
    bench.waits(60 * SECOND);
    assert!(bench.changes.is_empty());
    bench.hear(Fact::SessionUp(1));
    // It did arrive.
    assert_eq!(bench.changes[0].1, "upload.status");
    bench.change_ends(ran(&json!({ "committed": 128 * KIB })));
    assert_eq!(bench.pieces[0].offset, 128 * KIB);
    // It could have been too much for this network, so the next ones are smaller.
    assert_eq!(bench.pieces[0].length, 64 * KIB);
    arrives(&mut bench, 100);
    arrives(&mut bench, 100);
    is_finished(&mut bench, "up1");
    assert_eq!(bench.changes[0].1, "session.enqueue_user_message");
}

#[test]
fn a_file_that_is_gone_stops_its_message_and_comes_back_with_the_words() {
    let mut bench = Bench::new();
    let files = [photo("a", 200 * KIB), photo("b", 100)];
    sends(&mut bench, 1, &files);
    begins(&mut bench, "up1", &json!({}));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NotReadable));
    let stopped = message(&bench).message.state;
    let why = Why::File(FileTrouble::NotOnThisDevice);
    assert!(
        matches!(&stopped, Stands::Stopped { why: its, .. } if *its == why),
        "{stopped:?}"
    );
    bench.back_in_the_field = files.iter().map(crate::doing::files::line_of).collect();
    let id = MessageId::new(text_of(1));
    bench.does(|doing, now| doing.on_message(2, id, OnMessage::Edit, now));
    assert_eq!(bench.replies.last(), Some(&(2, End::Done)));
    // One of them alone can be sent afterwards.
    let again = ToFonso {
        edition: 0,
        fonso: "ada".into(),
        text: "Look".into(),
        files: vec![FileId::new("b")],
    };
    while !bench.changes.is_empty() {
        bench.change_ends(ran(&json!({})));
    }
    bench.does(|doing, now| doing.writes_to_a_fonso(3, again, chat(), false, now));
    assert_eq!(message(&bench).files, [photo("b", 100)]);
}

// A smaller photo

/// A message whose photo is too large for its model, with the question to Android.
fn too_large() -> Bench {
    let mut bench = Bench::new();
    sends(&mut bench, 1, &[photo("a", 200 * KIB)]);
    bench.said();
    begins(&mut bench, "up1", &json!({"max_image_dimension": 2_000}));
    assert_eq!(bench.said(), ["files", "make a smaller"]);
    let (file, asked) = bench.shrinks[0].clone();
    assert_eq!(
        (file, asked.file),
        (FileId::new("a"), photo("a", 200 * KIB))
    );
    assert_eq!((asked.max_bytes, asked.max_side), (None, Some(2_000)));
    bench
}

fn smaller() -> File {
    File {
        stored_as: "a-2.jpg".into(),
        long_side: Some(2_000),
        ..photo("a", 50 * KIB)
    }
}

fn is_smaller(bench: &mut Bench, made: Option<File>) {
    bench.does(|doing, now| doing.is_smaller(FileId::new("a"), made, now));
}

fn size_in(params: &Value) -> Option<u64> {
    params["size"].as_u64()
}

#[test]
fn a_smaller_photo_takes_the_place_of_the_one_that_was_too_large() {
    let mut bench = too_large();
    is_smaller(&mut bench, Some(smaller()));
    assert_eq!(bench.said()[0], "files");
    let sizes: Vec<_> = bench
        .changes
        .iter()
        .filter_map(|it| size_in(&it.2))
        .collect();
    assert_eq!(sizes, [50 * KIB]);
    assert_eq!(message(&bench).files, [smaller()]);
    // The same answer once more changes nothing.
    is_smaller(&mut bench, Some(smaller()));
    assert_eq!(bench.said(), [""; 0]);
}

#[test]
fn without_a_smaller_photo_it_goes_as_it_is() {
    // Android can't make one, or it has made something that nobody can use.
    let same_name = File {
        stored_as: "a.jpg".into(),
        ..smaller()
    };
    let leads_out = File {
        stored_as: "../sent.db".into(),
        ..smaller()
    };
    for made in [None, Some(same_name), Some(leads_out)] {
        let mut bench = too_large();
        is_smaller(&mut bench, made);
        assert_eq!(bench.changes[0].1, "upload.chunk");
        assert_eq!(message(&bench).files, [photo("a", 200 * KIB)]);
    }
    // It never answers, and then it does after all.
    let mut bench = too_large();
    bench.waits(6 * 60 * SECOND);
    assert_eq!(bench.changes[0].1, "upload.chunk");
    bench.said();
    is_smaller(&mut bench, Some(smaller()));
    assert_eq!(bench.said(), [""; 0]);
}

#[test]
fn nobody_makes_a_photo_smaller_for_a_message_that_is_deleted() {
    let mut bench = too_large();
    bench.waits(10 * SECOND);
    let id = MessageId::new(text_of(1));
    bench.does(|doing, now| doing.on_message(2, id, OnMessage::Delete, now));
    let said = bench.said();
    assert!(said.contains(&"a needn't be smaller".into()), "{said:?}");
    assert!(bench.doing.messages_of(&"ada".into()).is_empty());
}

// What a chat takes

#[test]
fn a_chat_says_what_it_takes_and_is_asked_once_in_a_session() {
    let mut bench = Bench::new();
    let files: Vec<File> = (0..3).map(|it| photo(&format!("f{it}"), 100)).collect();
    sends(&mut bench, 1, &files);
    let limits = json!({"attachments": {"maxImages": 2, "imageLongEdgePx": 1_568}});
    bench.look_ends(Some(&limits));
    // The chat takes fewer photos than the message has. Nothing goes, and the files stay together.
    let stopped = message(&bench).message.state;
    let why = Why::File(FileTrouble::TooMany);
    assert!(
        matches!(&stopped, Stands::Stopped { why: its, .. } if *its == why),
        "{stopped:?}"
    );
    bench.said();

    // From now on the tap says it.
    let four = ToFonso {
        edition: 0,
        fonso: "ada".into(),
        text: "Look".into(),
        files: files.iter().map(|file| file.id.clone()).collect(),
    };
    bench.does(|doing, now| doing.writes_to_a_fonso(2, four, chat(), false, now));
    let refused = End::Refused(Refused::Files(FileTrouble::TooMany));
    assert_eq!(bench.replies.last(), Some(&(2, refused)));
    let lines: Vec<_> = files.iter().map(crate::doing::files::line_of).collect();
    let field = Field::Fonso("ada".into());
    let InField { takes, trouble, .. } = bench.doing.in_field(&field, None, lines.clone());
    assert_eq!(takes.and_then(|takes| takes.photo_side), Some(1_568));
    assert_eq!(trouble, Some(FileTrouble::TooMany));
    let room = Field::Room("rm-1".into());
    assert_eq!(bench.doing.in_field(&room, None, Vec::new()).takes, None);

    // In a new session the Fonso may have another model.
    bench.hear(Fact::SessionDown(1));
    bench.hear(Fact::SessionUp(1));
    let again = bench.doing.in_field(&field, None, lines);
    assert_eq!(again.trouble, None);
}

#[test]
fn a_file_that_nobody_knows_sends_nothing() {
    let mut bench = Bench::new();
    let to = ToFonso {
        edition: 0,
        fonso: "ada".into(),
        text: "Look".into(),
        files: vec![FileId::new("never seen")],
    };
    bench.does(|doing, now| doing.writes_to_a_fonso(1, to, chat(), false, now));
    let refused = End::Refused(Refused::Files(FileTrouble::NotOnThisDevice));
    assert_eq!(bench.replies, [(1, refused)]);
    assert!(bench.doing.messages_of(&"ada".into()).is_empty());
}

// How far they are

/// 400 pieces on a quick network would be 400 pages.
#[test]
fn the_page_hears_of_the_way_only_as_often_as_a_person_can_see() {
    let mut bench = Bench::new();
    bench.hear(Fact::Carries(1, Carries::FilesForChats(16 * KIB)));
    sends(&mut bench, 1, &[photo("a", 6_400 * KIB)]);
    begins(&mut bench, "up1", &json!({}));
    // For six seconds it looks like any message on its way.
    bench.doing.take_news_of_messages();
    let mut pieces = 0;
    let mut news = 0;
    let mut last = None;
    while bench.changes[0].1 == "upload.chunk" {
        pieces += 1;
        arrives(&mut bench, 40);
        if bench.doing.take_news_of_messages().is_empty() {
            continue;
        }
        news += 1;
        let its = message(&bench);
        let waits_for_files = matches!(
            its.message.state,
            Stands::Waiting {
                what: WaitsFor::Files,
                ..
            }
        );
        assert!(waits_for_files, "{:?}", its.message.state);
        let progress = its.progress.expect("it's on its way");
        assert_eq!((progress.number, progress.of), (1, 1));
        assert!(last < Some(progress.percent), "it's always further");
        last = Some(progress.percent);
    }
    assert_eq!(pieces, 400);
    // Sixteen seconds, and the first six of them say nothing.
    assert!((15..=22).contains(&news), "{news} times");
}
