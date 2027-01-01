//! Where a Fonso stands, line by line.

use std::sync::Arc;

use phone_views::{ApprovalKey, ComputerName, HeldBack, HomeRow, Part, Program, Reach, Standing};

use crate::support::*;

/// What the two computers say about the Fonso ada, who is on the studio unless a line says something else.
struct Line {
    what: &'static str,
    reach: Reach,
    /// Of the studio and of the workshop.
    places: [Value; 2],
    /// Of the studio.
    run: Option<Value>,
    is: Standing,
}

fn ada(line: &Line) -> HomeRow {
    let mut phone = Phone::with(&["studio", "workshop"]);
    phone.reach("studio", line.reach);
    for (computer, place) in ["studio", "workshop"].into_iter().zip(&line.places) {
        phone
            .reads(computer, Part::Names, &names(1, &[name("ada")]))
            .reads(computer, Part::Places, &places(std::slice::from_ref(place)));
    }
    if let Some(run) = &line.run {
        phone.reads("studio", Part::Fleet, &fleet(std::slice::from_ref(run)));
    }
    phone.reads("workshop", Part::Fleet, &fleet(&[]));
    phone.fonso("ada")
}

fn switching(state: &str) -> Value {
    value!({"switch": {"switchId": "s", "state": state, "to": {"harness": "claude-code"}}})
}

fn moving(place: Value, more: Value) -> Value {
    let moving = value!({
        "cut_id": "c", "side": "source", "step": "published", "peer": "box-workshop",
        "peer_name": "WORKSHOP.local",
    });
    with(place, value!({ "moving": with(moving, more) }))
}

fn named(computer: &str) -> Option<Arc<ComputerName>> {
    Some(Arc::new(ComputerName {
        name: format!("{computer}'s name").into(),
        mark: None,
    }))
}

fn released(reason: &str, confirmed: bool) -> Value {
    value!({
        "agentId": "ada", "activity": "unknown", "residence": null,
        "releasedHere": {"atMs": 5_000, "endConfirmed": confirmed, "reason": reason},
    })
}

fn with_card(mut row: Value, card: &str) -> Value {
    row["status"]["card_id"] = value!(card);
    row
}

fn why(why: HeldBack) -> Standing {
    Standing::Held {
        why,
        says: Some("It says why.".into()),
        card: None,
    }
}

fn board(state: &str) -> Value {
    with(
        runs("ada"),
        value!({"board": {"statusState": state, "lanes": []}}),
    )
}

/// The lines stand in the order of the rule. What a line gives wins over all lines below it, so each one from the first
/// to the last move carries everything that would give the ones after it.
#[test]
fn the_first_line_that_applies_counts() {
    let silent = Reach::silent(Some(START - HOUR));
    let connecting = Reach::Connecting {
        last_answer: Some(START - HOUR),
    };
    let answers = Reach::Answering;
    let moves = || moving(here("ada", 2), value!({}));
    let elsewhere = |epoch| {
        with(
            place("ada", "held_elsewhere", epoch),
            value!({"holder_box": "box-strange", "holder_name": "Lab"}),
        )
    };
    let away = || on("ada", 2, "studio");
    let line = |what, reach, places, run, is| Line {
        what,
        reach,
        places,
        run,
        is,
    };
    let switched = |state| Some(with(busy("ada"), switching(state)));
    let to_workshop = |waiting| Standing::MovingTo {
        computer: named("workshop"),
        waiting,
    };
    let lines = [
        line(
            "refused",
            Reach::Refused {
                last_answer: Some(START - HOUR),
            },
            [moves(), away()],
            switched("running"),
            Standing::Refused {
                last_answer: Some(START - HOUR),
            },
        ),
        line(
            "silent",
            silent,
            [moves(), away()],
            switched("running"),
            Standing::NotAnswering {
                last_answer: Some(START - HOUR),
            },
        ),
        line(
            "connecting",
            connecting,
            [moves(), away()],
            switched("running"),
            Standing::Connecting {
                last_answer: Some(START - HOUR),
            },
        ),
        line(
            "updating",
            Reach::Updating,
            [moves(), away()],
            switched("running"),
            Standing::Updating,
        ),
        line(
            "switching",
            answers,
            [moves(), away()],
            switched("running"),
            Standing::SwitchingTo {
                program: Program::ClaudeCode,
            },
        ),
        line(
            "stuck",
            answers,
            [moves(), away()],
            switched("stuck"),
            Standing::SwitchStuck {
                program: Program::ClaudeCode,
            },
        ),
        line(
            "a switch that is over",
            answers,
            [moves(), away()],
            switched("done"),
            to_workshop(false),
        ),
        line(
            "a move that waits",
            answers,
            [
                moving(here("ada", 2), value!({"status": "waiting_for_target"})),
                away(),
            ],
            Some(busy("ada")),
            to_workshop(true),
        ),
        line(
            "a move of a Fonso that is elsewhere",
            answers,
            [
                moving(elsewhere(2), value!({"side": "receiver"})),
                elsewhere(1),
            ],
            Some(busy("ada")),
            Standing::MovingTo {
                computer: named("studio"),
                waiting: false,
            },
        ),
        line(
            "elsewhere",
            answers,
            [elsewhere(3), elsewhere(3)],
            Some(busy("ada")),
            Standing::Elsewhere {
                name: Some("Lab".into()),
                not_paired: true,
            },
        ),
        line(
            "two say that they have it",
            answers,
            [here("ada", 2), here("ada", 2)],
            Some(busy("ada")),
            Standing::Unknown,
        ),
        line(
            "a computer that hasn't said what runs there",
            answers,
            [here("ada", 2), away()],
            None,
            Standing::NotReadYet,
        ),
        line(
            "a row that can't be read",
            answers,
            [here("ada", 2), away()],
            Some(value!({"agentId": "ada", "activity": 7})),
            Standing::Unreadable,
        ),
        line(
            "moved away",
            answers,
            [here("ada", 2), away()],
            Some(released("moved", false)),
            Standing::MovedAway { at: 5_000 },
        ),
        line(
            "held elsewhere by the record of its computer",
            answers,
            [here("ada", 2), away()],
            Some(released("held_elsewhere", true)),
            Standing::MovedAway { at: 5_000 },
        ),
        line(
            "ended, and the computer saw it",
            answers,
            [here("ada", 2), away()],
            Some(released("deleted", true)),
            Standing::NotRunning {
                ended_at: Some(5_000),
            },
        ),
        line(
            "ended, and nobody saw when",
            answers,
            [here("ada", 2), away()],
            Some(released("registration_lost", false)),
            Standing::NotRunning { ended_at: None },
        ),
        line(
            "waits for a permission, whatever it's said to do",
            answers,
            [here("ada", 2), away()],
            Some(with(
                busy("ada"),
                with_card(held("waiting", "waiting_for_permission"), "el_1"),
            )),
            Standing::Held {
                why: HeldBack::NeedsPermission,
                says: Some("It says why.".into()),
                card: Some(ApprovalKey {
                    computer: "studio".into(),
                    id: "el_1".into(),
                }),
            },
        ),
        line(
            "refused what it needs",
            answers,
            [here("ada", 2), away()],
            Some(with(busy("ada"), held("waiting", "not_allowed"))),
            why(HeldBack::NeedsPermission),
        ),
        line(
            "a spending check waits without an approval, even with an older failure",
            answers,
            [here("ada", 2), away()],
            Some(with(
                with(
                    busy("ada"),
                    with_card(held("waiting", "spend_check"), "el_1"),
                ),
                value!({
                    "last_turn_failed": {"at_ms": 4_000, "in_a_row": 1}
                }),
            )),
            why(HeldBack::SpendCheck),
        ),
        line(
            "waits, and nobody here knows for what",
            answers,
            [here("ada", 2), away()],
            Some(with(busy("ada"), held("later", "something_new"))),
            why(HeldBack::Starting),
        ),
        line(
            "couldn't start",
            answers,
            [here("ada", 2), away()],
            Some(with(busy("ada"), held("failed", "start_failed"))),
            why(HeldBack::CouldntStart),
        ),
        line(
            "busy, whatever the board says",
            answers,
            [here("ada", 2), away()],
            Some(with(board("blocked"), value!({"activity": "busy"}))),
            Standing::Working,
        ),
        line(
            "idle, whatever the board says",
            answers,
            [here("ada", 2), away()],
            Some(with(
                board("working"),
                value!({"activity": "idle", "activityAtMs": 9}),
            )),
            Standing::Idle { since: Some(9) },
        ),
        line(
            "working by the word of the board",
            answers,
            [here("ada", 2), away()],
            Some(board("Working")),
            Standing::Working,
        ),
        line(
            "blocked by the word of the board",
            answers,
            [here("ada", 2), away()],
            Some(board("blocked")),
            Standing::Blocked,
        ),
        line(
            "another word on the board",
            answers,
            [here("ada", 2), away()],
            Some(board("musing")),
            Standing::Idle { since: None },
        ),
    ];
    for line in lines {
        assert_eq!(ada(&line).standing, line.is, "{}", line.what);
    }
}

/// An archived Fonso isn't in the dock, so its standing can't be seen on the page.
#[test]
fn an_archived_fonso_has_no_row() {
    let mut phone = studio(&["ada", "bo"]);
    let archived = [place("ada", "archived", 2), here("bo", 1)];
    phone.reads("studio", Part::Places, &places(&archived));
    assert_eq!(phone.dock(), ["bo"]);
}

/// The computer has a list of what runs there, and this Fonso isn't in it.
#[test]
fn a_fonso_that_its_computer_doesnt_list_doesnt_run() {
    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Fleet, &fleet(&[]));
    assert_eq!(
        phone.fonso("ada").standing,
        Standing::NotRunning { ended_at: None }
    );
}

#[test]
fn admission_is_only_the_current_holders_even_when_the_old_computer_answers_last() {
    let replaced = with(
        runs("ada"),
        value!({"status": {
            "state": "failed", "code": "computer_replaced", "retrying": false, "text": "Replaced.",
            "causes": [{"code": "fonso_admission_wait", "group":"other", "values":{"reason":"computer_replaced"}}]
        }}),
    );
    let missing = with(
        released("deleted", true),
        value!({"status": {
            "state": "failed", "code": "restored_chat_missing", "retrying": false, "text": "No chat.",
            "causes": [{"code": "fonso_admission_wait", "group":"other", "values":{"reason":"restored_chat_missing"}}]
        }}),
    );
    for order in [["studio", "workshop"], ["workshop", "studio"]] {
        let mut phone = Phone::with(&order);
        for computer in order {
            let (place, row) = if computer == "studio" {
                (here("ada", 3), &missing)
            } else {
                (here("ada", 2), &replaced)
            };
            phone
                .reach(computer, Reach::Answering)
                .reads(computer, Part::Names, &names(1, &[name("ada")]))
                .reads(computer, Part::Places, &places(&[place]))
                .reads(computer, Part::Fleet, &fleet(std::slice::from_ref(row)));
        }
        let ada = phone.fonso("ada");
        assert_eq!(ada.standing, Standing::Admission { temporary: false });
        let (key, reason, temporary) = phone.views.admission(&ada.fonso).unwrap();
        assert_eq!((key.as_str(), reason), ("studio", "restored_chat_missing"));
        assert!(!temporary);
        phone.reads("studio", Part::Fleet, &fleet(&[busy("ada")]));
        assert_eq!(phone.fonso("ada").standing, Standing::Working);
        assert!(phone.views.admission(&ada.fonso).is_none());
    }
}
