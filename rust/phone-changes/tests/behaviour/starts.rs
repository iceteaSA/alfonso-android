//! What a new core does with what the last one has left.

use phone_changes::{Action, CommandId, End, Event, Found, FoundLine, Given, Kind, Tap, Untold};

use crate::support::{MAC, MAYBE, Phone, sends};
use crate::taps::each;

fn line(id: u64, kind: Kind) -> FoundLine {
    FoundLine {
        id: CommandId(id),
        kind: kind.word().into(),
        computer: Some(MAC),
    }
}

#[test]
fn only_a_command_that_nobody_can_ask_about_is_told() {
    let mut lines: Vec<_> = (100..)
        .zip(Kind::ALL)
        .map(|(id, kind)| line(id, *kind))
        .collect();
    lines.push(FoundLine {
        id: CommandId(99),
        kind: "chat.send".into(),
        computer: Some(MAC),
    });
    let found = Found {
        lines,
        owed: Vec::new(),
    };
    let (_, said) = Phone::found(found);
    let mut told = Vec::new();
    for action in said {
        match action {
            // The page reads the thing when it's opened.
            Action::EndLine(id, end) => {
                assert_eq!(end, MAYBE);
                assert_ne!(id, CommandId(99), "somebody else's");
            }
            Action::Untold(untold) => told.extend(untold.iter().map(|untold| untold.kind)),
            action => panic!("{action:?}"),
        }
    }
    assert_eq!(told, [Kind::Approve, Kind::RunCommand]);
}

#[test]
fn it_is_told_until_the_person_has_read_it() {
    let found = Found {
        lines: vec![line(1, Kind::RunCommand), line(2, Kind::RunCommand)],
        owed: Vec::new(),
    };
    let untold = |id| Untold {
        id: CommandId(id),
        kind: Kind::RunCommand,
        computer: Some(MAC),
    };
    let (mut phone, said) = Phone::found(found);
    // The lines stay, so the next start tells it again if the app ends before the person has read it.
    assert_eq!(said, [Action::Untold(vec![untold(1), untold(2)])]);
    phone.event(Event::Told(CommandId(1)));
    assert_eq!(
        phone.said,
        [
            Action::Untold(vec![untold(2)]),
            Action::EndLine(CommandId(1), MAYBE)
        ]
    );
    phone.event(Event::Told(CommandId(1)));
    assert_eq!(phone.said, []);
}

#[test]
fn a_command_that_may_have_gone_out_is_never_sent_again() {
    for (tap, _) in each() {
        let (mut phone, _) = Phone::found(Found {
            lines: vec![line(1, tap.kind())],
            owed: Vec::new(),
        });
        phone.event(Event::SessionUp(MAC));
        phone.give(tap.clone(), Given::AgainStarted);
        assert_eq!(phone.replied(), MAYBE, "{tap:?}");
        assert!(sends(&phone.said).is_empty());
        if matches!(tap.kind(), Kind::RunCommand | Kind::Approve) {
            // The reply has told it.
            assert!(phone.said.contains(&Action::Untold(Vec::new())));
        }
    }
}

#[test]
fn one_that_surely_has_not_gone_out_runs_unless_the_person_has_to_decide_again() {
    for (tap, _) in each() {
        let mut phone = Phone::connected();
        phone.give(tap.clone(), Given::AgainWithoutLine);
        let asks = matches!(
            tap.kind(),
            Kind::Answer
                | Kind::Dismiss
                | Kind::OpenAgain
                | Kind::ParkClosed
                | Kind::Approve
                | Kind::Stop
                | Kind::SetDnd
                | Kind::ClearDnd
                | Kind::RunCommand
                | Kind::Revoke
                | Kind::PublishPermission
                | Kind::UseSavedReset
                | Kind::ApplyPlan
                | Kind::StartMove
                | Kind::StopMove
                | Kind::EndRoom
                | Kind::OfAFeature
        );
        if asks {
            assert_eq!(phone.replied(), End::NotSent, "{tap:?}");
        } else {
            phone.sent();
        }
    }
}

#[test]
fn the_same_command_twice_is_one() {
    let (tap, _) = each().swap_remove(10);
    let mut phone = Phone::connected();
    let command = phone_changes::Command {
        id: CommandId(7),
        computer: MAC,
        given: Given::First,
        tap: Tap::clone(&tap),
        until: None,
    };
    phone.event(Event::Tap(command.clone()));
    phone.sent();
    phone.event(Event::Tap(command));
    assert_eq!(phone.said, []);
}
