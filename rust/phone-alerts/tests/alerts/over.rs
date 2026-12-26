//! Notifications about something that a computer's list doesn't have any more.

use phone_alerts::{Gone, List, Message, RoomRead, SeenNotices, Waiting, Why};
use phone_merge::{ApprovalId, ApprovalKey, QuestionId};
use serde_json::json;

use crate::support::*;

/// A list that has nothing in it, asked for so long after the alerts of the test.
fn questions(after: i64) -> (Option<i64>, Waiting<'static>) {
    let nothing = Waiting::Questions {
        ids: &[],
        may_have_moved: false,
    };
    (Some(THEN.steady + after), nothing)
}

/// The tags that this list of a computer takes away.
fn over(phone: &Phone, of: &str, (right_at, waiting): (Option<i64>, Waiting<'_>)) -> Vec<String> {
    let list = List {
        computer: &computer(of),
        right_at,
        waiting,
    };
    let tags: Vec<&String> = phone.screen.keys().collect();
    let gone = phone.alerts.is_over(&list, &tags).unwrap();
    for Gone { tag, ticket } in &gone {
        assert_eq!(
            phone.screen[tag].ticket,
            Some(*ticket),
            "the one on the screen"
        );
    }
    gone.into_iter().map(|gone| gone.tag).collect()
}

const NONE: [&str; 0] = [];

fn approval(card: &str, round: u64) -> serde_json::Value {
    let text =
        json!({"kind": "elicitation", "elicitationId": card, "eventAtMs": 5, "machineId": MACHINE});
    match round {
        0 => text,
        round => with(&text, json!({ "round": round })),
    }
}

fn with_a_question() -> Phone {
    let mut phone = Phone::new();
    phone.hear("delivery", "q", &question("q", 5, "Which?"));
    phone
}

#[test]
fn a_question_goes_only_by_a_list_that_was_right_after_it_had_arrived() {
    let phone = with_a_question();
    assert_eq!(over(&phone, STUDIO, questions(1)), ["q"]);
    // It says the same each time until the notification is gone.
    assert_eq!(over(&phone, STUDIO, questions(HOUR)), ["q"]);
    for before in [-HOUR, -1, 0] {
        assert_eq!(over(&phone, STUDIO, questions(before)), NONE, "{before}");
    }
    // The list has failed, isn't whole, or was never there.
    let (_, nothing) = questions(1);
    assert_eq!(over(&phone, STUDIO, (None, nothing)), NONE);
    assert_eq!(over(&phone, LAPTOP, questions(1)), NONE, "another computer");
    let approvals = (Some(THEN.steady + 1), Waiting::Approvals(&[]));
    assert_eq!(over(&phone, STUDIO, approvals), NONE, "another list");
}

#[test]
fn a_question_that_waits_or_may_have_moved_stays() {
    let phone = with_a_question();
    let list = |ids: &[&str], may_have_moved| {
        let ids: Vec<QuestionId> = ids.iter().map(|id| (*id).into()).collect();
        let waiting = Waiting::Questions {
            ids: &ids,
            may_have_moved,
        };
        over(&phone, STUDIO, (Some(THEN.steady + 1), waiting))
    };
    assert_eq!(list(&["other", "q"], false), NONE);
    // Its Fonso has moved to a computer that hasn't been read since.
    assert_eq!(list(&["other"], true), NONE);
    assert_eq!(list(&["other"], false), ["q"]);
}

/// The time of day can be set at any moment. The order of the alert and the list stays what it was.
#[test]
fn the_time_of_day_has_no_say() {
    for jump in [-1_000 * HOUR, 1_000 * HOUR] {
        let mut phone = Phone::new();
        phone.now += jump;
        phone.steady += 10;
        phone.hear("delivery", "q", &question("q", 5, "Which?"));
        assert_eq!(over(&phone, STUDIO, questions(10)), NONE);
        assert_eq!(over(&phone, STUDIO, questions(11)), ["q"]);
    }
}

/// A clarification takes the place of the question, and the question may have been opened again with it.
#[test]
fn what_counts_is_the_last_alert_about_a_thing() {
    let mut phone = with_a_question();
    phone.steady += HOUR;
    phone.hear("delivery", "q", &question("q", 6, "Which one?"));
    assert_eq!(over(&phone, STUDIO, questions(HOUR)), NONE);
    assert_eq!(over(&phone, STUDIO, questions(HOUR + 1)), ["q"]);
}

#[test]
fn an_approval_is_the_same_only_with_its_computer_its_card_and_its_round() {
    let mut phone = Phone::new();
    phone.hear("delivery", "el_1", &approval("el_1", 0));
    phone.hear("delivery", "el_2", &approval("el_2", 3));
    let list = |of: &str, cards: &[(&str, Option<u64>)]| {
        let cards: Vec<(ApprovalId, Option<u64>)> = cards
            .iter()
            .map(|(card, round)| ((*card).into(), *round))
            .collect();
        over(
            &phone,
            of,
            (Some(THEN.steady + 1), Waiting::Approvals(&cards)),
        )
    };
    assert_eq!(list(STUDIO, &[("el_1", Some(0)), ("el_2", Some(3))]), NONE);
    assert_eq!(
        list(STUDIO, &[("el_1", Some(1)), ("el_2", Some(3))]),
        ["el_1"]
    );
    assert_eq!(
        list(STUDIO, &[("el_1", Some(0)), ("el_2", Some(2))]),
        ["el_2"]
    );
    // A card that this version can't read is there all the same.
    assert_eq!(list(STUDIO, &[("el_1", None), ("el_2", None)]), NONE);
    assert_eq!(list(STUDIO, &[]), ["el_1", "el_2"]);
    assert_eq!(list(LAPTOP, &[]), NONE);
    assert_eq!(over(&phone, STUDIO, questions(1)), NONE);
}

#[test]
fn what_no_list_has_is_never_over() {
    let mut phone = Phone::new();
    phone.hear("delivery", "real", &question("real", 5, "Which?"));
    // Not opened: the id outside isn't the one inside.
    phone.hear("delivery", "fixed", &question("other", 5, "Which?"));
    let unknown = with(&question("new", 5, "?"), json!({"kind": "something_new"}));
    phone.hear("delivery", "new", &unknown);
    for sample in samples() {
        let kind = sample.text["kind"].as_str().unwrap();
        if [
            "review_reply",
            "room_mention",
            "notice",
            "notice_summary",
            "agent_message",
        ]
        .contains(&kind)
        {
            phone.hear(&sample.outer, &sample.id, &sample.text);
        }
    }
    assert!(phone.screen.len() > 6);
    assert_eq!(over(&phone, STUDIO, questions(1)), ["real"]);
    let approvals = (Some(THEN.steady + 1), Waiting::Approvals(&[]));
    assert_eq!(over(&phone, STUDIO, approvals), NONE);
}

/// With one key for two computers and no name in the text, nobody can say which of them has asked.
#[test]
fn an_alert_of_one_of_two_computers_stays() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, None, &[FIRST]);
    let text = with(&question("q", 5, "Which?"), json!({"machineId": null}));
    assert_eq!(shown(phone.hear("delivery", "q", &text)).text, "Which?");
    for one in [STUDIO, LAPTOP] {
        assert_eq!(over(&phone, one, questions(1)), NONE);
    }
}

/// A person has taken it away or has tapped on it, or its record went with a damaged file.
#[test]
fn only_what_is_on_the_screen_and_known_is_named() {
    let mut phone = with_a_question();
    let show = phone.screen.remove("q").unwrap();
    assert_eq!(over(&phone, STUDIO, questions(1)), NONE);
    phone.alerts.tap(&show.ticket.unwrap().to_hex()).unwrap();
    phone.screen.insert("q".into(), show);
    assert_eq!(over(&phone, STUDIO, questions(1)), NONE);
}

/// Every post has a notification of its own. What was read is over, from whichever computer it came.
#[test]
fn a_room_that_was_read_takes_the_alerts_of_its_posts_away_up_to_there() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, None, &[SECOND]);
    let post = |room: &str, post: u64| {
        json!({"kind": "room_mention", "roomId": room, "postSeq": post, "eventAtMs": 5, "machineId": MACHINE,
               "excerpt": "Look."})
    };
    for (room, seq) in [("rm_1", 4), ("rm_1", 5), ("rm_1", 6), ("rm_2", 4)] {
        phone.hear("room_mention", &format!("{room}:{seq}"), &post(room, seq));
    }
    phone.hear("delivery", "q", &question("q", 5, "Which?"));
    let tag_of = |room: &str, seq: u64| {
        let is_it = |tag: &&String| tag.ends_with(&format!("{room}:{seq}"));
        phone.screen.keys().find(is_it).expect("it's shown").clone()
    };
    let read = |rooms: &[(&str, u64)]| -> Vec<String> {
        let rooms = rooms.iter().map(|(room, through)| RoomRead {
            room: (*room).into(),
            through: *through,
        });
        let rooms: Vec<RoomRead> = rooms.collect();
        let gone = phone.alerts.of_read_rooms(&rooms).unwrap();
        for Gone { tag, ticket } in &gone {
            assert_eq!(phone.screen[tag].ticket, Some(*ticket));
        }
        gone.into_iter().map(|gone| gone.tag).collect()
    };
    assert_eq!(read(&[]), NONE);
    assert_eq!(read(&[("rm_1", 3), ("rm_3", 9)]), NONE);
    assert_eq!(read(&[("rm_1", 5)]), [tag_of("rm_1", 4), tag_of("rm_1", 5)]);
    // It says the same each time until the notification is gone.
    assert_eq!(read(&[("rm_1", 5)]).len(), 2);
    assert_eq!(
        read(&[("rm_1", 4), ("rm_2", 4)]),
        [tag_of("rm_1", 4), tag_of("rm_2", 4)]
    );
}

#[test]
fn a_late_mention_does_not_ring_after_a_restart_if_its_post_was_read() {
    let mut phone = Phone::new();
    for through in [5, 4] {
        let read = [RoomRead {
            room: "rm_1".into(),
            through,
        }];
        assert!(phone.alerts.of_read_rooms(&read).unwrap().is_empty());
    }
    phone.restart();
    for seq in [5, 6] {
        let post = json!({"kind": "room_mention", "roomId": "rm_1", "postSeq": seq,
                          "eventAtMs": 5, "machineId": MACHINE, "excerpt": "Look."});
        phone.hear("room_mention", &format!("rm_1:{seq}"), &post);
    }
    assert!(
        !phone.screen.contains_key("rm_1:5"),
        "a mention for a post read before restart rang again"
    );
    assert!(
        phone.screen.contains_key("rm_1:6"),
        "the unread mention must still ring"
    );
}

// The notices of a computer

const DAY: i64 = 24 * HOUR;
/// When the alerts of these tests were sent, by the clock of their computer.
const SENT: i64 = 30 * DAY;

fn notice(id: i64) -> serde_json::Value {
    json!({"kind": "notice", "noticeId": id, "title": "Done", "eventAtMs": SENT})
}

/// The alerts of the notices 1 to 3 of studio, of notice 1 of laptop, and one of each that sums up several.
fn with_notices() -> Phone {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[SECOND]);
    for id in 1..=3 {
        phone.hear("notice", &format!("notice-{id}"), &notice(id));
    }
    let of_laptop = |phone: &mut Phone, id: &str, text: &serde_json::Value| {
        // Only the computer's own part of the id tells the two apart on the screen.
        let id = format!("{id}.{}", OF_LAPTOP);
        let text = with(
            text,
            json!({"notificationId": id, "machineId": OTHER_MACHINE}),
        );
        let action = phone.get(&signed(SECOND, text["kind"].as_str().unwrap(), &id, &text));
        assert_eq!(shown(action).not_opened, None);
    };
    of_laptop(&mut phone, "notice-1", &notice(1));
    let sum = json!({"kind": "notice_summary", "noticeIds": [8, 9], "count": 2, "eventAtMs": SENT});
    phone.hear("notice_summary", "notice-summary", &sum);
    of_laptop(&mut phone, "notice-summary", &sum);
    phone.hear("delivery", "q", &question("q", 5, "Which?"));
    assert_eq!(phone.screen.len(), 7);
    phone
}

/// The end of each id of [`OTHER_MACHINE`]: the first eight bytes of the SHA-256 of its name.
const OF_LAPTOP: &str = "90451b107c8addc2";

/// The list of studio, asked for right after the alerts. It has nothing, and no older page follows.
fn list() -> SeenNotices {
    SeenNotices {
        computer: computer(STUDIO),
        asked: THEN.steady + 1,
        settled: Vec::new(),
        waiting: Vec::new(),
        back_to: Some(i64::MIN),
    }
}

fn seen(phone: &Phone, list: &SeenNotices) -> Vec<String> {
    let gone = phone.alerts.of_seen_notices(list).unwrap();
    for Gone { tag, ticket } in &gone {
        assert_eq!(phone.screen[tag].ticket, Some(*ticket));
    }
    let mut tags: Vec<String> = gone.into_iter().map(|gone| gone.tag).collect();
    tags.sort();
    tags
}

#[test]
fn a_notice_that_waits_nowhere_any_more_goes_with_its_alert() {
    let phone = with_notices();
    let all = ["notice-1", "notice-2", "notice-3", "notice-summary"];
    assert_eq!(seen(&phone, &list()), all);
    let some = SeenNotices {
        settled: vec![1],
        waiting: vec![2],
        ..list()
    };
    assert_eq!(
        seen(&phone, &some),
        ["notice-1", "notice-3", "notice-summary"]
    );
    // Nobody knows what is missing in this one.
    let broken = SeenNotices {
        back_to: None,
        ..some
    };
    assert_eq!(seen(&phone, &broken), ["notice-1", "notice-summary"]);
    // The same numbers on another computer are other notices.
    let of_laptop = SeenNotices {
        computer: computer(LAPTOP),
        ..list()
    };
    let its = [
        format!("notice-1.{OF_LAPTOP}"),
        format!("notice-summary.{OF_LAPTOP}"),
    ];
    assert_eq!(seen(&phone, &of_laptop), its);
}

#[test]
fn a_list_of_notices_says_nothing_about_an_alert_that_came_after_it() {
    let phone = with_notices();
    for before in [-HOUR, 0] {
        let old = SeenNotices {
            asked: THEN.steady + before,
            settled: vec![1, 2],
            ..list()
        };
        assert_eq!(seen(&phone, &old), NONE, "{before}");
    }
}

/// The alert says when it was sent and not when the notice has changed, and a computer without a connection sends it late. So a notice that
/// isn't on the first page can wait on the second one.
#[test]
fn a_notice_is_missing_only_on_a_page_that_reaches_a_day_further_back_than_its_alert() {
    let phone = with_notices();
    let page = |back_to| SeenNotices {
        waiting: vec![3],
        back_to: Some(back_to),
        ..list()
    };
    let summary = ["notice-summary"];
    assert_eq!(seen(&phone, &page(SENT - HOUR)), summary);
    assert_eq!(seen(&phone, &page(SENT - DAY + 1)), summary);
    let both = ["notice-1", "notice-2", "notice-summary"];
    assert_eq!(seen(&phone, &page(SENT - DAY)), both);
}

// The approval that the person has on the screen

fn in_front(of: &str, card: &str) -> ApprovalKey {
    ApprovalKey {
        computer: computer(of),
        id: card.into(),
    }
}

#[test]
fn an_approval_in_front_gets_no_alert_in_any_round() {
    let mut phone = Phone::new();
    let beside = |phone: &mut Phone, open: &ApprovalKey, message: &Message| {
        let key = known_key();
        let answer = (phone.alerts).alert_beside(message, Some(&key), &NONE, Some(open), THEN);
        phone.act(&answer.action);
        phone.alerts.done(answer.receipt).unwrap();
        answer.action
    };
    let open = in_front(STUDIO, "el_2");
    for round in [0, 1] {
        let text = with(&approval("el_2", round), json!({"eventAtMs": 5 + round}));
        let message = message("delivery", "el_2", &text);
        assert_eq!(nothing(beside(&mut phone, &open, &message)), Why::InFront);
        // Google brings it a second time when the page is closed. It was seen.
        assert_eq!(nothing(phone.get(&message)), Why::NotNewer);
    }
    // Another card, the same number on another computer, and something that isn't an approval.
    for (open, text) in [
        (in_front(STUDIO, "el_1"), approval("el_3", 0)),
        (in_front(LAPTOP, "el_4"), approval("el_4", 0)),
        (in_front(STUDIO, "q"), question("q", 5, "Which?")),
    ] {
        let id = ["elicitationId", "askId"]
            .iter()
            .find_map(|name| text[*name].as_str());
        let message = message("delivery", id.unwrap(), &text);
        shown(beside(&mut phone, &open, &message));
    }
    assert_eq!(phone.screen.len(), 3);
}

#[test]
fn the_alerts_about_an_approval_are_found_when_its_page_is_open() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[SECOND]);
    phone.hear("delivery", "el_1", &approval("el_1", 0));
    phone.hear("delivery", "el_2", &approval("el_2", 1));
    phone.hear("delivery", "q", &question("q", 5, "Which?"));
    let found = |of: &str, card: &str| {
        let gone = phone.alerts.of_the_approval(&in_front(of, card)).unwrap();
        for gone in &gone {
            assert_eq!(phone.screen[&gone.tag].ticket, Some(gone.ticket));
        }
        gone.into_iter().map(|gone| gone.tag).collect::<Vec<_>>()
    };
    assert_eq!(found(STUDIO, "el_1"), ["el_1"]);
    assert_eq!(found(STUDIO, "el_2"), ["el_2"]);
    assert_eq!(found(LAPTOP, "el_1"), NONE);
    assert_eq!(found(STUDIO, "q"), NONE);
}
