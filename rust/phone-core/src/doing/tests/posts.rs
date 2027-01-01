//! Posts, owed things, and leaving the front with something under way.

use chat_outbox::{
    MessageId, PostState, RoomShows, State as Stands, WaitingPost, WaitingPosts, Why,
};
use phone_changes::{AgreeToPost, AllRead, HowRead, Owed, Stop, Tap};
use phone_rooms::MarkRead;
use phone_views::NoticesRead;

use super::*;
use crate::driver::NotRun;
use crate::kotlin::Refused;
use crate::pages::{OnMessage, Post};
use crate::replies::text_of;

const ROOM: &str = "rm-1";

fn refused(code: &str) -> ChangeEnd {
    ChangeEnd::Ran(Answer::Refused {
        code: code.into(),
        detail: None,
        message: None,
    })
}

fn posts(bench: &mut Bench, id: CommandId) {
    let post = Post {
        edition: 0,
        room: ROOM.into(),
        text: "Hello all".into(),
        urgent: false,
        answers: None,
    };
    bench.does(|doing, now| doing.posts(id, &STUDIO.into(), post, now));
}

fn does_with(bench: &mut Bench, id: CommandId, post: CommandId, what: OnMessage) {
    let post = MessageId::new(text_of(post));
    bench.does(|doing, now| doing.on_message(id, post, what, now));
}

fn receipt(id: CommandId, state: &str) -> ChangeEnd {
    ran(
        &json!({"roomId": ROOM, "eventId": format!("ev-{id}"), "state": state, "reason": "rate_limited"}),
    )
}

fn messages(bench: &Bench) -> Vec<Stands> {
    let posts = bench.doing.posts_in(STUDIO, ROOM);
    posts.into_iter().map(|post| post.state).collect()
}

#[test]
fn a_post_is_stored_with_the_end_of_its_draft_before_it_leaves() {
    let mut bench = Bench::new();
    bench.stores = false;
    posts(&mut bench, 1);
    assert_eq!(bench.said(), ["outbox: begin with the draft"]);
    bench.storage_says(&Ok(()));
    let said = bench.said();
    assert_eq!(said[0], "reply 1: Done");
    // Then its record says that it may have left, and only then it does.
    while bench.changes.is_empty() {
        assert_eq!(bench.jobs.len(), 1, "{said:?}");
        bench.storage_says(&Ok(()));
    }
    assert_eq!(bench.changes[0].1, "rooms.post");
    assert_eq!(bench.changes[0].2["sendId"], text_of(1));
    bench.stores = true;
    bench.change_ends(receipt(1, "committed"));
    bench.waits(60 * SECOND);
    assert!(bench.changes.is_empty(), "once is enough");
}

#[test]
fn a_post_that_cannot_be_stored_never_was() {
    let mut bench = Bench::new();
    bench.stores = false;
    posts(&mut bench, 1);
    bench.storage_says(&Err(phone_store::Error::Full));
    let end = End::Refused(Refused::StorageFull);
    assert_eq!(bench.replies, [(1, end)]);
    bench.stores = true;
    bench.waits(60 * SECOND);
    assert!(bench.changes.is_empty());
    assert!(messages(&bench).is_empty());
}

#[test]
fn a_post_waits_for_its_computer_and_goes_with_the_next_session() {
    let mut bench = Bench::new();
    bench.hear(Fact::SessionDown(1));
    posts(&mut bench, 1);
    bench.waits(60 * SECOND);
    assert!(bench.changes.is_empty());
    assert_eq!(messages(&bench).len(), 1);
    bench.hear(Fact::SessionUp(1));
    assert_eq!(bench.changes.len(), 1);
    // The session breaks before it has left, and it goes once more in the next one.
    bench.hear(Fact::SessionDown(1));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NoConnection));
    bench.hear(Fact::SessionUp(1));
    bench.waits(60 * SECOND);
    assert_eq!(bench.changes.len(), 1);
}

#[test]
fn a_phone_refused_stops_a_room_reply_and_can_send_it_again_without_changing_its_id() {
    let mut bench = Bench::new();
    bench.hear(Fact::SessionDown(1));
    let post = Post {
        edition: 0,
        room: ROOM.into(),
        text: "Hello all".into(),
        urgent: false,
        answers: Some(12),
    };
    bench.does(|doing, now| doing.posts(1, &STUDIO.into(), post, now));
    bench.hear(Fact::RefusesPhone(1));
    assert!(matches!(
        messages(&bench).as_slice(),
        [Stands::Stopped {
            why: Why::NotPaired,
            ..
        }]
    ));
    assert!(bench.changes.is_empty());
    bench.hear(Fact::SessionUp(1));
    assert!(bench.changes.is_empty());
    does_with(&mut bench, 2, 1, OnMessage::SendAgain);
    assert_eq!(bench.changes.len(), 1);
    assert_eq!(bench.changes[0].2["sendId"], text_of(1));
}

/// What was at the library when the session ended surely didn't leave. The outbox hears that, and nothing is lost.
#[test]
fn a_post_in_the_queue_hears_that_the_session_has_ended() {
    let mut bench = Bench::new();
    posts(&mut bench, 1);
    posts(&mut bench, 2);
    assert_eq!(bench.changes.len(), 1, "one after the other");
    bench.hear(Fact::SessionDown(1));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NoConnection));
    bench.waits(SECOND);
    bench.hear(Fact::SessionUp(1));
    bench.waits(60 * SECOND);
    assert_eq!(bench.changes.len(), 1);
    bench.change_ends(receipt(1, "committed"));
    bench.waits(SECOND);
    assert_eq!(bench.changes.len(), 1);
    assert_eq!(bench.changes[0].2["sendId"], text_of(2));
}

/// The person doesn't wait behind a message with it.
#[test]
fn a_stop_goes_out_as_the_next_change() {
    let mut bench = Bench::new();
    posts(&mut bench, 1);
    posts(&mut bench, 2);
    posts(&mut bench, 3);
    let stop = Tap::Stop(Stop {
        harness: "opencode".into(),
        session: "ses-1".into(),
        run: "run-1".into(),
    });
    bench.does(|doing, now| doing.tap(4, &STUDIO.into(), (stop, None), false, now));
    let post = bench.changes.remove(0);
    if bench.changes.is_empty() {
        bench.changes.push(post);
        bench.change_ends(receipt(1, "committed"));
    }
    assert_eq!(bench.changes[0].1, "session.stop");
}

#[test]
fn edit_gives_the_words_back_and_the_room_hears_that_its_no_is_settled() {
    for what in [OnMessage::Edit, OnMessage::Delete] {
        let mut bench = Bench::new();
        posts(&mut bench, 1);
        bench.change_ends(receipt(1, "rejected"));
        assert!(matches!(messages(&bench)[..], [Stands::Stopped { .. }]));
        bench.said();
        does_with(&mut bench, 2, 1, what);
        let said = bench.said();
        let hands_back = said.contains(&"outbox: hand back".into());
        assert_eq!(hands_back, what == OnMessage::Edit, "{said:?}");
        assert_eq!(bench.replies.last(), Some(&(2, End::Done)));
        assert!(messages(&bench).is_empty());
        bench.waits(60 * SECOND);
        let (_, operation, params) = bench.changes.last().expect("the room hears it");
        assert_eq!(operation, "rooms.dismiss_rejected");
        assert_eq!(params["sendId"], text_of(1));
        assert!(bench.app().done.is_empty(), "no page shows that");
    }
}

/// Nobody reads a room's page yet. This is the way in for whoever builds it.
#[test]
fn a_post_that_its_room_shows_is_no_longer_needed_here() {
    let mut bench = Bench::new();
    posts(&mut bench, 1);
    bench.change_ends(receipt(1, "committed"));
    assert_eq!(messages(&bench).len(), 1, "until the room shows it");
    let shows = RoomShows {
        room: chat_outbox::Room {
            computer: chat_outbox::ComputerId::new(STUDIO),
            room: ROOM.into(),
        },
        events: vec!["ev-1".into()],
        posts: Vec::new(),
        oldest: None,
        waiting: Some(WaitingPosts {
            is_whole: true,
            entries: vec![WaitingPost {
                id: MessageId::new("other"),
                event: None,
                state: PostState::Other,
            }],
        }),
    };
    bench.does(|doing, now| doing.room_shows(shows, now));
    assert!(messages(&bench).is_empty());
}

#[test]
fn an_owed_thing_is_done_at_once_and_stays_so_when_the_computer_has_it() {
    let mut bench = Bench::new();
    bench.hear(Fact::SessionDown(1));
    let read = Owed::NoticeRead { notice: 7 };
    let shown = vec![(ComputerKey::from(STUDIO), read.clone())];
    bench.does(|doing, now| doing.owes_for(1, &STUDIO.into(), read, now));
    assert_eq!(bench.replies, [(1, End::Done)]);
    assert_eq!(bench.app().done, shown);
    // Its line goes with the next write, a second later at the latest.
    bench.said();
    bench.waits(SECOND);
    assert_eq!(bench.said(), ["tidy"]);

    bench.hear(Fact::SessionUp(1));
    bench.waits(30 * SECOND);
    assert_eq!(bench.changes[0].1, "notice.read");
    bench.change_ends(ran(&json!({ "id": 7 })));
    assert_eq!(bench.app().done, shown, "no list says it yet");
}

/// The numbers of the lists come from the computers, so they hear what was read here and what has become of it.
#[test]
fn the_numbers_hear_when_all_notices_were_read_and_when_the_computer_has_done_it() {
    let on_its_way = |through, how| {
        let unread = vec![2, 1];
        Owed::NoticesRead(AllRead {
            through,
            unread,
            how,
        })
    };
    let all = |through| on_its_way(through, HowRead::AtOnce);
    let told = |how| Input::NoticesRead(STUDIO.into(), how);
    let mut bench = Bench::new();
    bench.hear(Fact::SessionDown(1));
    bench.does(|doing, now| doing.owe(&STUDIO.into(), all(9), now));
    assert_eq!(bench.shown, [told(NoticesRead::Here)]);
    bench.does(|doing, now| doing.owe(&STUDIO.into(), all(9), now));
    assert_eq!(bench.shown.len(), 1, "nothing is new");
    bench.hear(Fact::SessionUp(1));
    bench.waits(30 * SECOND);
    // An older computer reads one after the other, and that takes nothing back.
    bench.change_ends(refused("notice.not_found"));
    let one_by_one = on_its_way(9, HowRead::OneByOne);
    bench.does(|doing, now| doing.owe(&STUDIO.into(), one_by_one, now));
    bench.waits(30 * SECOND);
    bench.change_ends(ran(&json!({ "id": 2 })));
    assert_eq!(bench.shown.len(), 1);
    bench.waits(30 * SECOND);
    bench.change_ends(ran(&json!({ "id": 1 })));
    assert_eq!(bench.shown[1..], [told(NoticesRead::Heard)]);

    bench.does(|doing, now| doing.owe(&STUDIO.into(), all(12), now));
    assert_eq!(bench.shown[2..], [told(NoticesRead::Here)]);
    bench.waits(30 * SECOND);
    bench.change_ends(refused("not_allowed"));
    assert_eq!(bench.shown[3..], [told(NoticesRead::NotAtAll)]);
    let (owed, refusals) = bench.doing.owed_for_features();
    assert_eq!((owed.len(), refusals.len()), (0, 1));
}

/// The list of rooms has numbers of its own for that, so the page of the app doesn't say it a second time.
#[test]
fn how_far_a_room_was_read_goes_out_and_the_list_hears_the_answer() {
    let read = |through| {
        let room = ROOM.into();
        Fact::Read(STUDIO.into(), MarkRead { room, through })
    };
    let answer = json!({ "roomId": ROOM, "readSeq": 9 });
    let mut bench = Bench::new();
    bench.hear(Fact::SessionDown(1));
    bench.hear(read(7));
    bench.hear(read(9));
    assert!(bench.app().done.is_empty());
    bench.hear(Fact::SessionUp(1));
    bench.waits(30 * SECOND);
    let calls: Vec<_> = bench
        .changes
        .iter()
        .map(|change| change.1.clone())
        .collect();
    assert_eq!(calls, ["rooms.mark_read"], "the later one takes its place");
    bench.change_ends(ran(&answer));
    let told = json!({ "result": answer }).to_string();
    let told = Input::ReadIsTold(told.into_bytes());
    assert_eq!(bench.shown, [told]);

    let mut bench = Bench::new();
    bench.hear(read(7));
    bench.waits(30 * SECOND);
    bench.change_ends(refused("unknown_room"));
    assert_eq!(bench.shown, [Input::ReadIsRefused(ROOM.into())]);
}

#[test]
fn a_computer_that_is_not_paired_gets_nothing() {
    let mut bench = Bench::new();
    let read = Owed::NoticeRead { notice: 1 };
    let nobody = ComputerKey::from("nobody");
    bench.does(|doing, now| doing.owes_for(1, &nobody, read.clone(), now));
    let post = Post {
        edition: 0,
        room: ROOM.into(),
        text: "Hello".into(),
        urgent: false,
        answers: None,
    };
    bench.does(|doing, now| doing.posts(2, &nobody, post, now));
    let not_paired = End::Refused(Refused::NotPaired);
    assert_eq!(bench.replies, [(1, not_paired.clone()), (2, not_paired)]);

    // One that is unpaired is owed nothing, and its posts stop where they are.
    bench.hear(Fact::SessionDown(1));
    posts(&mut bench, 3);
    bench.does(|doing, now| doing.owes_for(4, &STUDIO.into(), read, now));
    bench.hear(Fact::Paired(Vec::new()));
    assert!(bench.app().done.is_empty());
    assert!(matches!(messages(&bench)[..], [Stands::Stopped { .. }]));
}

#[test]
fn the_computers_of_what_is_under_way_stay_connected_for_half_a_minute() {
    let mut bench = Bench::new();
    posts(&mut bench, 1);
    bench.does(|doing, now| assert_eq!(doing.back(now), [1]));
    // Until then the core does it itself, but Android can end the app before.
    let its_end = bench.now.real + 30 * SECOND;
    let told = bench.app().waits.expect("told at once");
    assert_eq!(told.computers, [(STUDIO.into(), its_end)]);
    bench.waits(10 * SECOND);
    assert_eq!(bench.app().waits, Some(told));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NotReady));
    bench.said();
    for _ in 0..40 {
        bench.waits(SECOND);
        if !bench.changes.is_empty() {
            bench.change_ends(ChangeEnd::DidNotRun(NotRun::NotReady));
        }
        bench.does(Doing::look_what_is_left);
    }
    assert!(bench.said().contains(&"stay with []".into()));
    let waits = bench.app().waits.expect("a job of Android's is needed");
    assert_eq!(waits.computers[0].0, STUDIO.into());
    bench.does(Doing::front);
    assert_eq!(bench.app().waits, None);

    // As soon as nothing is left, nothing is kept.
    let mut bench = Bench::new();
    posts(&mut bench, 1);
    bench.does(|doing, now| assert_eq!(doing.back(now), [1]));
    bench.change_ends(receipt(1, "committed"));
    bench.said();
    bench.does(Doing::look_what_is_left);
    assert_eq!(bench.said(), ["stay with []"]);
    assert_eq!(bench.app().waits, None);
}

/// The post itself says it, so the person sees that their tap was taken. When it has been done, the room shows it.
#[test]
fn an_agreement_is_under_way_until_it_has_come_to_nothing() {
    let agrees = |is_under_way| Input::Agrees {
        room: ROOM.into(),
        seq: 7,
        is_under_way,
    };
    for (end, shown) in [
        (receipt(1, "committed"), vec![agrees(true)]),
        (refused("terminal"), vec![agrees(true), agrees(false)]),
    ] {
        let mut bench = Bench::new();
        let tap = Tap::AgreeToPost(AgreeToPost {
            room: ROOM.into(),
            post: 7,
        });
        bench.does(|doing, now| doing.tap(1, &STUDIO.into(), (tap, None), false, now));
        assert_eq!(bench.shown, [agrees(true)]);
        assert_eq!(bench.changes[0].1, "rooms.signal");
        bench.change_ends(end);
        assert_eq!(bench.shown, shown);
        assert_eq!(bench.replies.len(), 1);
    }
}
