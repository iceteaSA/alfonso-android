//! "Do not disturb" and "Sleep".

use phone_setup::{
    End, Event, Place, Quiet, QuietKind, QuietRow, Refusal, Tap, Trouble, Until, Zone, ZoneChange,
};
use serde_json::{Value, json};

use crate::support::*;

const HOUR: i64 = 60 * MINUTE;

fn rows(phone: &Phone) -> [QuietRow; 2] {
    phone.tab().quiet
}

fn with(layers: &Value) -> Phone {
    Phone::at(Place::Setup, &json!({ "dnd_layers": layers }))
}

fn states(layers: &Value) -> [Option<Quiet>; 2] {
    rows(&with(layers)).map(|row| row.state)
}

#[test]
fn what_the_rows_say_and_who_can_end_it() {
    let sleep = |claims: Value| json!([{"layer": "move_hold", "held_by": claims}]);
    let person = json!({"claim": "person", "until_ms": 5});
    let restart = json!({"claim": "restart", "until_ms": 6});
    for (layers, quiet, asleep) in [
        (json!([]), None, None),
        (
            json!([{"layer": "user_agent"}]),
            Some(Quiet::ByPerson { until: None }),
            None,
        ),
        (
            json!([{"layer": "agent_self", "until_ms": 7}]),
            Some(Quiet::ByItself { until: 7 }),
            None,
        ),
        (
            json!([{"layer": "user_fleet", "until_ms": 8}]),
            Some(Quiet::ForAll { until: Some(8) }),
            None,
        ),
        // Of several, the one that the person can end here comes first.
        (
            json!([{"layer": "user_fleet"}, {"layer": "agent_self", "until_ms": 7}, {"layer": "user_agent", "until_ms": 9}]),
            Some(Quiet::ByPerson { until: Some(9) }),
            None,
        ),
        (
            sleep(json!([person])),
            None,
            Some(Quiet::ByPerson { until: Some(5) }),
        ),
        (
            sleep(json!([restart, person])),
            None,
            Some(Quiet::ByPerson { until: Some(5) }),
        ),
        (sleep(json!([restart])), None, Some(Quiet::UntilRestart)),
        // A move has a card of its own, and a claim or a layer that this version doesn't know shows nothing.
        (
            sleep(json!([{"claim": "move"}, {"claim": "a new word"}])),
            None,
            None,
        ),
        (json!([{"layer": "a new word"}]), None, None),
    ] {
        assert_eq!(states(&layers), [quiet, asleep], "{layers}");
        for row in rows(&with(&layers)) {
            let can_end = matches!(
                row.state,
                Some(Quiet::ByPerson { .. } | Quiet::UntilRestart)
            );
            assert_eq!(row.can_end, can_end, "{layers}");
        }
    }
}

#[test]
fn the_times_go_out_as_moments() {
    let mut phone = with(&json!([]));
    let choices = [Until::OneHour, Until::IEndIt];
    assert_eq!(
        rows(&phone)[1].choices,
        choices,
        "nobody has said what time it is here"
    );
    phone.event(Event::Quieten(QuietKind::Sleep, Until::Morning));
    phone.taps_nothing();

    // In Berlin, when the clocks go back at three in the coming night.
    let ten = 1_792_872_000_000;
    let back = ZoneChange {
        at: ten + 5 * HOUR,
        offset: HOUR,
    };
    phone.event(Event::Zone(Zone {
        offset: 2 * HOUR,
        changes: vec![back],
    }));
    let mut asks = |kind, until| {
        phone.now = ten - REAL;
        phone.event(Event::Quieten(kind, until));
        let (id, tap) = phone.tapped();
        phone.ends(id, End::NotSent);
        let Tap::Quieten {
            until, kind: its, ..
        } = tap
        else {
            panic!("{tap:?}");
        };
        assert_eq!(its, kind);
        until
    };
    assert_eq!(
        asks(QuietKind::Sleep, Until::Morning),
        Some(ten + 11 * HOUR)
    );
    assert_eq!(
        asks(QuietKind::DoNotDisturb, Until::OneHour),
        Some(ten + HOUR)
    );
    assert_eq!(asks(QuietKind::DoNotDisturb, Until::IEndIt), None);
}

#[test]
fn what_the_computer_has_taken_stands_there_until_the_list_says_something() {
    let mut phone = with(&json!([]));
    phone.event(Event::Quieten(QuietKind::Sleep, Until::IEndIt));
    let (id, _) = phone.tapped();
    assert!(rows(&phone)[1].is_sending);
    assert_eq!(rows(&phone)[1].state, None);
    // The other row isn't held up, and this one takes one tap at a time.
    phone.event(Event::Quieten(QuietKind::Sleep, Until::OneHour));
    phone.taps_nothing();
    phone.ends(id, done());
    assert_eq!(rows(&phone)[1].state, Some(Quiet::ByPerson { until: None }));
    // A row that is different in something else says nothing about it.
    phone.list(vec![fonso(FAY, &json!({"activity": "busy"}))]);
    assert_eq!(rows(&phone)[1].state, Some(Quiet::ByPerson { until: None }));
    let claims = json!([{"claim": "person", "until_ms": 4}]);
    let held = json!({"dnd_layers": [{"layer": "move_hold", "held_by": claims}]});
    phone.list(vec![fonso(FAY, &held)]);
    assert_eq!(
        rows(&phone)[1].state,
        Some(Quiet::ByPerson { until: Some(4) })
    );

    // Somebody else can end it again before the list was sent. Then the list never changes, so after ten seconds the row
    // shows what the list says all the same.
    let mut phone = with(&json!([]));
    phone.event(Event::Quieten(QuietKind::DoNotDisturb, Until::IEndIt));
    let (id, _) = phone.tapped();
    phone.ends(id, done());
    phone.wait(10 * SECOND - 1);
    assert_eq!(rows(&phone)[0].state, Some(Quiet::ByPerson { until: None }));
    phone.wait(1);
    assert_eq!(rows(&phone)[0].state, None);
}

#[test]
fn ending_ones_own_leaves_what_others_have_set() {
    let layers = json!([{"layer": "user_agent"}, {"layer": "user_fleet", "until_ms": 8}]);
    let mut phone = with(&layers);
    phone.event(Event::EndQuiet(QuietKind::DoNotDisturb));
    let (id, tap) = phone.tapped();
    let kind = QuietKind::DoNotDisturb;
    assert_eq!(
        tap,
        Tap::EndQuiet {
            fonso: FAY.into(),
            kind
        }
    );
    phone.ends(id, done());
    assert_eq!(
        rows(&phone)[0].state,
        Some(Quiet::ForAll { until: Some(8) })
    );
    // That one isn't ended here.
    phone.event(Event::EndQuiet(QuietKind::DoNotDisturb));
    phone.taps_nothing();
    phone.event(Event::EndQuiet(QuietKind::Sleep));
    phone.taps_nothing();
}

#[test]
fn what_did_not_work_is_said_and_the_row_stays_as_it_is() {
    let code = |code: &str| {
        Trouble::Refused(Refusal::Code {
            code: code.into(),
            reasons: None,
        })
    };
    for (end, news) in [
        (refused("until_not_in_future"), code("until_not_in_future")),
        (
            End::Refused(Refusal::FonsoMoves),
            Trouble::Refused(Refusal::FonsoMoves),
        ),
        (End::NotSent, Trouble::NotSent),
        (End::NotKnown, Trouble::NotKnown),
    ] {
        let mut phone = with(&json!([]));
        phone.event(Event::Quieten(QuietKind::Sleep, Until::OneHour));
        let (id, _) = phone.tapped();
        phone.ends(id, end);
        let [_, row] = rows(&phone);
        assert_eq!((row.state, row.news), (None, Some(news)));
        phone.event(Event::Quieten(QuietKind::Sleep, Until::OneHour));
        phone.tapped();
        assert_eq!(rows(&phone)[1].news, None);
    }
}
