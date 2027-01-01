//! How pages from different moments become one list.

use std::slice::from_ref;

use phone_details::{Doing, First, How, Older, Tab, WorkKind};

use crate::support::*;

fn page(ids: &[(&str, i64)], cursor: Option<&str>) -> Value {
    let work: Vec<Value> = ids.iter().map(|(id, began)| done(id, *began)).collect();
    newest(&work, cursor, &[], &[])
}

/// A phone that has read two pages, and knows that there is a third.
fn two_pages() -> Phone {
    let mut phone = Phone::with(&page(&[("f", 6), ("e", 5)], Some("below e")));
    phone.reads_older(
        Tab::Work,
        &later(&[done("d", 4), done("c", 3)], Some("below c")),
    );
    assert_eq!(phone.others(), "f e d c");
    phone
}

#[test]
fn a_newest_page_that_reaches_down_to_what_is_here_goes_on_top_of_it() {
    let mut phone = two_pages();
    phone.reads(&page(&[("g", 7), ("f", 6)], Some("below f")));
    assert_eq!(phone.others(), "g f e d c");
    // And the way on is still that of the last row.
    assert_eq!(
        params(&phone.asks_older(Tab::Work))["workCursor"],
        "below c"
    );
}

#[test]
fn what_the_newest_page_doesnt_have_any_more_is_gone() {
    let mut phone = two_pages();
    phone.reads(&page(&[("f", 6), ("d", 4)], Some("below d")));
    assert_eq!(phone.others(), "f d c");
}

#[test]
fn a_hole_is_never_hidden() {
    let mut phone = two_pages();
    // More than a page has begun since then.
    phone.reads(&page(&[("i", 9), ("h", 8)], Some("below h")));
    assert_eq!(phone.others(), "i h");
    assert_eq!(
        params(&phone.asks_older(Tab::Work))["workCursor"],
        "below h"
    );
}

/// The same row on both sides says nothing if it isn't at the same place: here as many have begun as fit on a page, and
/// an old one has begun again on top of them.
#[test]
fn a_row_that_has_moved_up_doesnt_join_two_pages() {
    let mut phone = two_pages();
    // `c` stood below it at its old place, and what came between is missing.
    phone.reads(&page(&[("h", 9), ("d", 8)], Some("below d, now")));
    assert_eq!(phone.others(), "h d");
    assert_eq!(phone.details.work().older, Older::More);
}

#[test]
fn a_row_that_has_moved_up_leaves_its_old_place() {
    let mut phone = two_pages();
    phone.reads(&page(&[("d", 7), ("f", 6)], Some("below f")));
    assert_eq!(phone.others(), "d f e c");
}

#[test]
fn a_newest_page_that_is_everything_leaves_nothing_else() {
    let mut phone = two_pages();
    phone.reads(&page(&[("f", 6)], None));
    assert_eq!(phone.others(), "f");
    assert_eq!(phone.details.work().older, Older::Nothing);
}

#[test]
fn a_newest_page_that_goes_further_down_brings_its_own_way_on() {
    let mut phone = Phone::with(&page(&[("f", 6), ("e", 5)], Some("below e")));
    phone.reads(&page(&[("e", 5), ("d", 4)], Some("below d")));
    assert_eq!(phone.others(), "e d");
    assert_eq!(
        params(&phone.asks_older(Tab::Work))["workCursor"],
        "below d"
    );
}

#[test]
fn a_newer_copy_replaces_the_older_one_at_its_place() {
    let mut phone = two_pages();
    let failed = with(done("d", 4), json!({"status": "failed"}));
    phone.reads_older(Tab::Work, &later(&[failed, done("b", 2)], None));
    assert_eq!(phone.others(), "f e d c b");
    assert_eq!(phone.doing("d"), Doing::Ended(How::Failed));
}

/// Its rows follow those of a list that isn't there any more.
#[test]
fn an_older_page_of_a_list_that_has_begun_anew_meanwhile_is_ignored() {
    let mut phone = two_pages();
    let older = phone.asks_older(Tab::Work);
    phone.reads(&page(&[("i", 9), ("h", 8)], Some("below h")));
    phone.is_answered(&older, &later(&[done("b", 2)], None));
    assert_eq!(phone.others(), "i h");
    assert_eq!(
        params(&phone.asks_older(Tab::Work))["workCursor"],
        "below h"
    );
}

/// The older page was asked for first and comes last, and in between one of its rows has begun again.
#[test]
fn of_two_copies_the_one_that_was_asked_for_later_counts() {
    let mut phone = two_pages();
    let older = phone.asks_older(Tab::Work);
    let again = with(done("b", 7), json!({"status": "failed"}));
    phone.reads(&newest(&[again, done("f", 6)], Some("below f"), &[], &[]));
    phone.is_answered(&older, &later(&[done("b", 2)], None));
    assert_eq!(phone.others(), "b f e d c");
    assert_eq!(phone.doing("b"), Doing::Ended(How::Failed));
}

/// Two requests are on their way, and the answers come in the wrong order.
#[test]
fn an_answer_that_comes_late_never_overwrites_a_newer_one() {
    let mut phone = Phone::with(&page(&[("a", 1)], None));
    let older = phone.asks_newest();
    // The caller has stopped waiting for it, so it asks again. Then both answers come after all.
    phone.details.gave_up(older.id);
    let newer = phone.asks_newest();
    assert!(phone.is_answered(&newer, &page(&[("b", 2), ("a", 1)], None)));
    let before = phone.details.work();
    assert!(!phone.is_answered(&older, &page(&[("a", 1)], None)));
    assert_eq!(phone.details.work(), before);

    // The same with an answer that is still wanted for its closed questions.
    let mut phone = Phone::with(&with(
        page(&[("a", 1)], None),
        json!({"asksCursor": "asks"}),
    ));
    let newest = phone.asks_newest();
    let asks = phone.asks_older(Tab::Asks);
    phone.is_answered(&asks, &page(&[("c", 3), ("a", 1)], None));
    phone.is_answered(
        &newest,
        &with(
            page(&[("b", 2), ("a", 1)], None),
            json!({"runningCounts": {"mason": 9}}),
        ),
    );
    assert_eq!(
        (phone.others(), phone.details.work().runs),
        ("c a".to_owned(), Some(0))
    );
}

#[test]
fn an_older_page_changes_no_number() {
    let mut phone = Phone::with(&newest(&[runs("b", 2)], Some("c"), &[runs("b", 2)], &[]));
    let before = phone.details.work();
    phone.reads_older(Tab::Work, &later(&[done("a", 1)], None));
    let after = phone.details.work();
    assert_eq!(
        (after.runs, after.running_count, after.paused_count),
        (Some(1), Some(1), Some(0))
    );
    assert_eq!((after.kinds, after.running), (before.kinds, before.running));
}

/// An answer about older questions has the newest page of the work, with the numbers of its own moment.
#[test]
fn an_older_page_of_another_list_brings_its_numbers_together_with_its_rows() {
    let mut phone = Phone::with(&with(
        page(&[("a", 1)], None),
        json!({"closedAsks": [ask("2", 2)], "asksCursor": "asks"}),
    ));
    let answer = with(
        newest(&[runs("b", 2), done("a", 1)], None, &[runs("b", 2)], &[]),
        json!({"closedAsks": [ask("1", 1)]}),
    );
    phone.reads_older(Tab::Asks, &answer);
    assert_eq!(phone.ids(), ["b", "", "a"]);
    assert_eq!(phone.details.work().runs, Some(1));
    let asks = phone.details.asks();
    assert_eq!((asks.closed.len(), asks.older), (2, Older::Nothing));
}

#[test]
fn a_reopened_question_leaves_the_closed_list_without_losing_its_next_page() {
    let recorded: Value = serde_json::from_str(include_str!(
        "../../../phone-question/fixtures/ask-open-again-v1.1/closed-list.json"
    ))
    .unwrap();
    let reopened = &recorded["reply"]["result"]["closedAsks"][0];
    let id = reopened["askId"].as_str().unwrap();
    let answer = with(
        page(&[], None),
        json!({"closedAsks": [reopened, &ask("q", 1)], "asksCursor": "asks"}),
    );
    let mut phone = Phone::with(&answer);
    assert_eq!(phone.details.asks().closed[0].id.as_str(), id);
    let open = [id.into()].into();
    let asks = phone.details.asks_excluding_open(&open);
    assert_eq!(asks.closed.len(), 1);
    assert_eq!(asks.closed[0].id.as_str(), "q");
    assert_eq!(asks.older, Older::More);
    let older = with(page(&[], None), json!({"closedAsks": [ask("older", 0)]}));
    phone.reads_older(Tab::Asks, &older);
    assert_eq!(phone.details.asks_excluding_open(&open).closed.len(), 2);
}

/// All that is on top is of one moment. What an older page says about the same work is kept for later.
#[test]
fn what_runs_stays_with_its_number_until_the_next_newest_page() {
    let old = runs("old", 1);
    let mut phone = Phone::with(&newest(&[done("new", 9)], Some("c"), from_ref(&old), &[]));
    phone.reads_older(Tab::Work, &later(&[done("old", 1)], None));
    assert_eq!(phone.ids(), ["old", "", "new"]);
    assert_eq!(
        (phone.doing("old"), phone.details.work().runs),
        (Doing::Running, Some(1))
    );
    phone.reads(&newest(&[done("new", 9)], Some("c"), &[], &[]));
    assert_eq!(phone.ids(), ["", "", "new old"]);
    assert_eq!(phone.doing("old"), Doing::Ended(How::Done));
}

#[test]
fn work_that_has_left_the_top_without_a_word_is_asked_for_once() {
    let old = runs("old", 1);
    let mut phone = Phone::with(&newest(&[done("new", 9)], Some("c"), from_ref(&old), &[]));
    phone.reads_older(Tab::Work, &later(&[old], None));
    assert_eq!(phone.details.next_check(), None);
    let ended = newest(&[done("new", 9)], Some("c"), &[], &[]);
    phone.reads(&ended);
    assert_eq!(phone.doing("old"), Doing::Unknown);

    let check = phone.details.next_check().expect("a request");
    assert_eq!(
        (check.operation, params(&check)),
        ("work.row", json!({"id": "old"}))
    );
    assert_eq!(phone.details.next_check(), None);
    // The answer was lost, so the next one that comes leads to the same question.
    phone.details.gave_up(check.id);
    phone.reads(&ended);
    let check = phone.details.next_check().expect("a request");
    assert_eq!(params(&check), json!({"id": "old"}));
    // The computer doesn't know such a question, and won't later either.
    phone.details.is_over(check.id);
    phone.reads(&ended);
    assert_eq!(phone.details.next_check(), None);

    // It has run again since then, so there is something to ask again.
    phone.reads(&newest(
        &[done("new", 9)],
        Some("c"),
        &[runs("old", 1)],
        &[],
    ));
    phone.reads(&ended);
    let check = phone.details.next_check().expect("a request");
    phone.is_answered(&check, &with(done("old", 1), json!({"status": "failed"})));
    assert_eq!(phone.doing("old"), Doing::Ended(How::Failed));
    phone.reads(&ended);
    assert_eq!(phone.doing("old"), Doing::Ended(How::Failed));
    assert_eq!(phone.details.next_check(), None);
}

/// A campaign says in which step it is, and that sounds as if it went on.
#[test]
fn the_word_of_a_step_isnt_shown_when_the_step_is_over() {
    let campaign = with(
        runs("c", 1),
        json!({"kind": "spec_campaign", "status": "dispatch", "runState": null}),
    );
    let mut phone = Phone::with(&newest(
        &[done("new", 9)],
        Some("c"),
        from_ref(&campaign),
        &[],
    ));
    phone.reads_older(Tab::Work, &later(&[campaign], None));
    phone.reads(&newest(&[done("new", 9)], Some("c"), &[], &[]));
    assert_eq!(phone.doing("c"), Doing::Unknown);
}

#[test]
fn a_list_that_was_cut_off_says_nothing_about_the_rest() {
    let (a, b) = (runs("a", 2), runs("b", 1));
    let cut = json!({"runningTruncated": true, "runningCounts": {"mason": 70}});
    let phone = Phone::with(&with(newest(&[a.clone(), b], None, &[a], &[]), cut));
    let page = phone.details.work();
    assert_eq!(
        (page.running.len(), page.running_count, page.runs),
        (1, Some(70), Some(70))
    );
    // The row comes from the same answer, so it's as new as the list.
    assert_eq!(phone.doing("b"), Doing::Running);
}

/// A computer from before the lists of what runs and is paused.
#[test]
fn without_the_lists_the_rows_of_the_same_answer_say_it() {
    let paused = with(runs("p", 2), json!({"status": "paused", "runState": null}));
    let none = json!({"running": null, "paused": null, "runningCounts": null, "pausedCounts": null, "workCounts": null});
    let mut phone = Phone::with(&with(
        newest(&[runs("r", 3), paused, done("d", 1)], Some("c"), &[], &[]),
        none,
    ));
    assert_eq!(phone.ids(), ["r", "p", "d"]);
    // Older pages can have more, so nobody knows how many.
    let page = phone.details.work();
    assert_eq!(
        (page.runs, page.running_count, page.paused_count),
        (None, None, None)
    );
    phone.reads_older(Tab::Work, &later(&[runs("old", 0)], None));
    assert_eq!(phone.doing("old"), Doing::Unknown);
}

#[test]
fn another_kind_begins_with_what_is_here_and_then_anew() {
    let consult = with(done("k", 4), json!({"kind": "consult"}));
    let sidekick = with(runs("s", 6), json!({"kind": "sidekick"}));
    let both = [runs("m", 5), sidekick];
    let mut phone = Phone::with(&newest(
        &[runs("m", 5), consult.clone(), done("d", 3)],
        Some("all"),
        &both,
        &[],
    ));
    let kinds: Vec<_> = (phone.details.work().kinds.into_iter())
        .map(|one| (one.kind, one.active))
        .collect();
    assert_eq!(
        kinds,
        [(WorkKind::Mason, Some(1)), (WorkKind::Consult, Some(0))]
    );

    let request = phone
        .details
        .choose(Some(WorkKind::Mason), &phone.habits)
        .expect("a request");
    assert_eq!(params(&request)["kinds"], json!(["mason"]));
    assert_eq!(params(&request).get("workCursor"), None);
    assert_eq!(phone.ids(), ["m", "", "d"]);
    let page = phone.details.work();
    assert_eq!((page.first, page.older), (First::Reading, Older::Reading));
    assert_eq!((page.runs, page.running_count), (Some(2), Some(1)));
    assert!(phone.details.older(Tab::Work, &phone.habits).is_none());

    let answer = with(
        newest(
            &[runs("m", 5), done("e", 2)],
            Some("masons"),
            &[runs("m", 5)],
            &[],
        ),
        json!({"runningCounts": {"mason": 1, "sidekick": 1}}),
    );
    phone.is_answered(&request, &answer);
    // What was below the first page isn't there any more, because its way on belongs to all kinds.
    assert_eq!(phone.ids(), ["m", "", "e"]);
    let page = phone.details.work();
    assert_eq!(
        (page.first, page.runs, page.running_count),
        (First::Read, Some(2), Some(1))
    );
    assert_eq!(params(&phone.asks_older(Tab::Work))["workCursor"], "masons");
    // It's chosen already.
    assert_eq!(
        phone.details.choose(Some(WorkKind::Mason), &phone.habits),
        None
    );
}

#[test]
fn an_answer_about_another_kind_than_the_chosen_one_shows_no_work() {
    let mut phone = Phone::new();
    let all = phone.asks_newest();
    let masons = phone
        .details
        .choose(Some(WorkKind::Mason), &phone.habits)
        .expect("a request");
    let answer = with(
        page(&[("a", 1)], None),
        json!({"closedAsks": [ask("q", 5)]}),
    );
    phone.is_answered(&all, &answer);
    assert_eq!(
        (phone.others(), phone.details.work().first),
        (String::new(), First::Reading)
    );
    // Its questions have nothing to do with the kind.
    assert_eq!(phone.details.asks().closed.len(), 1);
    phone.is_answered(&masons, &page(&[("b", 2)], None));
    assert_eq!(phone.others(), "b");
}

/// Its work, questions and events have other places there, and an old answer could still be on its way.
#[test]
fn a_fonso_that_has_moved_begins_anew() {
    let events = |events: &[Value], cursor: Option<&str>| {
        with(
            page(&[("f", 6)], Some("c")),
            json!({"timeline": {"events": events, "nextCursor": cursor}}),
        )
    };
    let mut phone = Phone::with(&events(&[said("e2", 2)], Some("old")));
    let late = phone.asks_older(Tab::Timeline);
    phone.details.moved();
    let page = phone.details.timeline();
    assert_eq!(
        (page.first, page.events.len(), page.older),
        (First::NotRead, 1, Older::Unknown)
    );
    assert!(!phone.is_answered(&late, &events(&[said("e1", 1)], None)));
    // The new computer counts its events from the beginning, too.
    phone.reads(&events(&[said("e2", 7), said("e1", 5)], Some("new")));
    let ids: Vec<_> = phone
        .details
        .timeline()
        .events
        .iter()
        .map(|event| event.at)
        .collect();
    assert_eq!(ids, [7, 5]);
}

#[test]
fn the_three_lists_go_on_by_themselves() {
    let lists = |asks: &[Value], a: Option<&str>, events: &[Value], t: Option<&str>| {
        with(
            page(&[("w", 1)], None),
            json!({"closedAsks": asks, "asksCursor": a,
            "timeline": {"events": events, "nextCursor": t}}),
        )
    };
    let (q3, q2, q1) = (ask("3", 3), ask("2", 3), ask("1", 1));
    let (e3, e2, e1) = (said("3", 3), said("2", 3), said("1", 1));
    let first = lists(from_ref(&q3), Some("a"), from_ref(&e3), Some("t"));
    let mut phone = Phone::with(&first);
    phone.reads_older(Tab::Asks, &lists(&[q2, q1], None, from_ref(&e3), Some("t")));
    phone.reads_older(Tab::Timeline, &lists(&[q3], Some("a"), &[e2, e1], None));
    let ids = |phone: &Phone| {
        let asks: String = phone
            .details
            .asks()
            .closed
            .iter()
            .map(|ask| ask.id.as_str().to_owned())
            .collect();
        let events: String = phone
            .details
            .timeline()
            .events
            .iter()
            .map(|event| &*event.id)
            .collect();
        (asks, events)
    };
    assert_eq!(ids(&phone), ("321".to_owned(), "321".to_owned()));
    phone.reads(&first);
    assert_eq!(ids(&phone), ("321".to_owned(), "321".to_owned()));
    assert_eq!(
        (phone.details.asks().older, phone.details.timeline().older),
        (Older::Nothing, Older::Nothing)
    );
}
