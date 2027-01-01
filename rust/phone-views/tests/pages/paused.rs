use alfonso_chat::clock::Zone;
use phone_views::{
    Content, FonsoId, HistoryNews, HomeRow, Input, Mood, Part, PauseWords, Reach, Standing, ViewId,
};

use crate::support::*;

const ACCOUNT: &str = "Paused: the account’s usage limit was reached.";

fn words(row: HomeRow) -> PauseWords {
    let Standing::Paused { words } = row.standing else {
        panic!("expected a paused turn, got {:?}", row.standing);
    };
    assert_eq!(row.mood, Mood::Neutral);
    words
}

fn turn(reason: &str, next: Option<i64>) -> Value {
    value!({"reason": reason, "since_ms": START, "next_ms": next})
}

#[test]
fn paused_recorded_fleet_reply() {
    let mut phone = studio(&["agent-a"]);
    let sample = include_str!("../../fixtures/fleet-paused/response.paused.json");
    phone.reads(
        "studio",
        Part::Fleet,
        &serde_json::from_str(sample).unwrap(),
    );
    let said = words(phone.fonso("agent-a"));
    assert_eq!((&*said.line, &*said.sentence), ("Paused", ACCOUNT));
}

#[test]
fn paused_watch_begins_keeps_and_ends_the_pause() {
    let mut phone = studio(&["ada", "bo"]);
    phone.notice("studio", Part::Fleet, &resync(&[busy("ada"), busy("bo")]));
    assert_eq!(phone.fonso("ada").standing, Standing::Working);
    let order = phone
        .dock()
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let badge = phone.fonso("ada").badge;
    let set = |paused| value!({"agentId": "ada", "paused": paused});

    phone.notice(
        "studio",
        Part::Fleet,
        &patch(&[set(turn("spend_limit", None))]),
    );
    let said = words(phone.fonso("ada"));
    assert_eq!(
        (&*said.line, &*said.sentence),
        ("Paused", "Paused: a spending limit was reached.")
    );
    assert_eq!(phone.fonso("ada").badge, badge);
    assert_eq!(phone.dock(), order);
    assert_eq!(
        phone
            .home
            .rows
            .iter()
            .filter(|row| row.mood == Mood::Working)
            .count(),
        1
    );

    phone.notice(
        "studio",
        Part::Fleet,
        &patch(&[value!({"agentId": "ada", "unreadNoticeCount": 3})]),
    );
    assert_eq!(words(phone.fonso("ada")), said);
    phone.notice(
        "studio",
        Part::Fleet,
        &patch(&[set(turn("new_reason", Some(START + HOUR)))]),
    );
    let said = words(phone.fonso("ada"));
    assert_eq!((&*said.line, &*said.sentence), ("Paused", "Paused"));
    phone.notice("studio", Part::Fleet, &patch(&[set(Value::Null)]));
    let row = phone.fonso("ada");
    assert_eq!((row.standing, row.mood), (Standing::Working, Mood::Working));
}

#[test]
fn paused_words_wake_at_midnight_and_at_the_next_try() {
    let mut phone = studio(&["ada"]);
    let minute = 60 * SECOND;
    // Choose a midnight in the test phone's own zone rather than assuming it runs in UTC.
    let midnight = (0..2 * DAY / minute)
        .map(|at| START + at * minute)
        .find(|at| Zone::Local.at(*at).unwrap().time().to_string() == "00:00:00")
        .unwrap();
    phone.now.real = midnight - minute;
    let next = midnight + 23 * HOUR + 15 * minute;
    phone.reads(
        "studio",
        Part::Fleet,
        &fleet(&[with(
            busy("ada"),
            value!({"paused": turn("account_limit", Some(next))}),
        )]),
    );
    let time = Zone::Local
        .at(next)
        .unwrap()
        .time()
        .format("%H:%M")
        .to_string();
    let before = words(phone.fonso("ada"));
    assert_ne!(&*before.line, format!("Paused, next try {time}"));
    assert!(before.line.ends_with(&time));
    let id = "ada".into();
    assert_eq!(phone.views.pause_words(&id), Some(&before));

    // Saving the latest fleet rows to disk can wake the phone before either change in the words.
    for (at, expected) in [
        (midnight, format!("Paused, next try {time}")),
        (next, "Paused".into()),
    ] {
        while phone.now.real < at {
            let wake = phone.output.wake_at.unwrap();
            assert!(wake <= phone.now.steady + at - phone.now.real);
            phone.sleeps();
        }
        assert_eq!(phone.now.real, at);
        let said = words(phone.fonso("ada"));
        assert_eq!(&*said.line, expected);
        assert_eq!(phone.views.pause_words(&id), Some(&said));
    }
    assert_eq!(&*words(phone.fonso("ada")).sentence, ACCOUNT);
}

#[test]
fn paused_turn_stands_beside_questions_and_approvals_and_yields_to_a_silent_computer() {
    let mut phone = studio(&["ada"]);
    phone.reads(
        "studio",
        Part::Fleet,
        &fleet(&[with(
            busy("ada"),
            value!({"paused": turn("account_limit", None)}),
        )]),
    );
    words(phone.fonso("ada"));
    for (part, open, empty) in [
        (Part::Questions, value!([ask("map", "ada", 1)]), value!([])),
        (Part::Approvals, cards(&[card("allow", "ada")]), cards(&[])),
    ] {
        phone.reads("studio", part, &open);
        let row = phone.fonso("ada");
        assert_eq!((row.mood, row.badge.waiting), (Mood::Waiting, 1));
        assert!(matches!(row.standing, Standing::Paused { .. }));
        phone.reads("studio", part, &empty);
        words(phone.fonso("ada"));
    }
    phone.reach("studio", Reach::silent(Some(START)));
    assert!(matches!(
        phone.fonso("ada").standing,
        Standing::NotAnswering { .. }
    ));
}

#[test]
fn paused_turn_in_details_only_fills_in_for_a_missing_fleet_row() {
    let mut phone = studio(&["ada"]);
    let id = FonsoId::from("ada");
    let computer = "studio".into();
    let details = ViewId::Details(id.clone());
    let page = ViewId::Fonso(id.clone());
    phone.notice("studio", Part::Fleet, &resync(&[]));
    phone.handle(Input::Shown(Some(id.clone())));
    phone.handle(Input::ShownDetails(Some(id.clone())));
    let asked = phone
        .views
        .newest_history(&computer, &id, phone.now)
        .unwrap();
    assert_eq!(asked.operation, "agent.details");
    let answer = value!({
        "work": [], "closedAsks": [], "timeline": {"events": []}, "paused": [],
        "turn_paused": turn("spend_limit", None),
    });
    phone.handle(Input::History {
        computer,
        asked: asked.asked,
        news: HistoryNews::Answer(answer.to_string().into_bytes()),
    });
    let Content::Details(batch) = phone.views.take(details.clone()).unwrap().content else {
        panic!("expected a page of details");
    };
    assert_eq!(
        &*words(batch.facts.row.unwrap()).sentence,
        "Paused: a spending limit was reached."
    );
    let Content::Fonso(batch) = phone.views.take(page.clone()).unwrap().content else {
        panic!("expected a page of a Fonso");
    };
    assert_eq!(&*words(batch.facts.row.unwrap()).line, "Paused");
    phone.notice("studio", Part::Fleet, &patch(&[busy("ada")]));
    let Content::Details(batch) = phone.views.take(details).unwrap().content else {
        panic!("expected a page of details after the fleet update");
    };
    assert_eq!(batch.facts.row.unwrap().standing, Standing::Working);

    phone.handle(Input::ShownDetails(None));
    phone.pairs(&["studio", "workshop"]);
    phone.reach("workshop", Reach::Answering);
    phone.reads("workshop", Part::Names, &names(1, &[name("ada")]));
    phone.reads("workshop", Part::Places, &places(&[here("ada", 2)]));
    phone.notice("workshop", Part::Fleet, &resync(&[]));
    let Content::Fonso(batch) = phone.views.take(page).unwrap().content else {
        panic!("expected a page of a Fonso after the move");
    };
    let row = batch.facts.row.unwrap();
    assert_eq!(row.on, Some("workshop".into()));
    assert!(matches!(row.standing, Standing::NotRunning { .. }));
}
