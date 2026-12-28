//! Taps that come as commands.

use phone_changes::{ClearDnd, RunCommand, Tap, Whom};
use phone_store::Known;

use super::*;
use crate::driver::NotRun;
use crate::kotlin::Refused;

fn quiet() -> Tap {
    Tap::ClearDnd(ClearDnd { whom: Whom::All })
}

/// It may run once only, so it's never repeated.
fn runs() -> Tap {
    Tap::RunCommand(RunCommand {
        module: "magic".into(),
        command: "flush".into(),
        subject: json(&json!({})),
        args: json(&json!({})),
        preview: "v1".into(),
    })
}

fn gives(bench: &mut Bench, tap: Tap, again: bool) {
    bench.does(|doing, now| doing.tap(1, &STUDIO.into(), (tap, None), again, now));
}

#[test]
fn a_tap_leaves_after_its_line_and_has_one_reply_that_is_kept() {
    let mut bench = Bench::new();
    bench.stores = false;
    gives(&mut bench, runs(), false);
    assert_eq!(bench.said(), ["line commands.run"]);
    bench.storage_says(&Ok(()));
    assert_eq!(bench.said(), ["change commands.run"]);
    let (number, ..) = bench.changes[0];
    let applied = ran(&json!({ "outcome": "applied" }));
    bench.change_ends(applied.clone());
    let said = bench.said();
    assert_eq!(said[0], "end of the line", "{said:?}");
    assert_eq!(bench.replies.len(), 1);
    // A driver tells the end of a change only once. A second end would do nothing.
    bench.does(|doing, now| doing.change_ended(number, applied, now));
    assert_eq!(bench.replies.len(), 1);
}

#[test]
fn a_line_that_cannot_be_stored_ends_the_tap() {
    let mut bench = Bench::new();
    bench.stores = false;
    gives(&mut bench, runs(), false);
    bench.storage_says(&Err(phone_store::Error::Full));
    assert_eq!(bench.replies, [(1, End::Refused(Refused::StorageFull))]);
    assert!(bench.changes.is_empty());
}

#[test]
fn a_command_that_is_given_again_is_what_its_line_says() {
    let nobody_knows = End::MaybeArrived {
        looked: false,
        word: None,
    };
    let kept = crate::replies::write(&End::Refused(Refused::Code("no".into())));
    for (known, end) in [
        (
            Ok(Some(Known::Ended(kept))),
            End::Refused(Refused::Code("no".into())),
        ),
        (Ok(Some(Known::Started)), nobody_knows.clone()),
        (Err(phone_store::Error::Damaged), nobody_knows.clone()),
        (Ok(None), End::NotSent),
    ] {
        // Whether its computer is still paired changes nothing of what has happened.
        for is_paired in [true, false] {
            let mut bench = Bench::new();
            bench.stores = false;
            if !is_paired {
                bench.hear(Fact::Paired(Vec::new()));
                assert_eq!(bench.said(), ["tidy"]);
            }
            gives(&mut bench, runs(), true);
            assert_eq!(bench.said(), ["look up the line"]);
            bench.jobs.clear();
            let known = known.clone();
            bench.does(|doing, now| doing.looked_up(1, known, now));
            let is_new = end == End::NotSent && !is_paired;
            let end = if is_new {
                End::Refused(Refused::NotPaired)
            } else {
                end.clone()
            };
            assert_eq!(bench.replies, [(1, end)]);
            assert!(bench.changes.is_empty());
        }
    }
}

/// It isn't kept for the hours that a restore takes, and its end says why. A service that isn't there has another end.
#[test]
fn a_tap_ends_while_its_computer_is_being_brought_back() {
    for (why, end) in [
        (NotRun::Restoring, End::Restoring),
        (NotRun::NotReady, End::NotSent),
        (NotRun::Updating, End::NotSent),
    ] {
        let mut bench = Bench::new();
        gives(&mut bench, quiet(), false);
        for _ in 0..200 {
            if bench.changes.is_empty() {
                bench.waits(SECOND);
            } else {
                bench.change_ends(ChangeEnd::DidNotRun(why));
            }
        }
        assert_eq!(bench.replies, [(1, end)], "{why:?}");
        assert!(bench.changes.is_empty());
    }
}

/// For a tap these are a no of the computer, and trying longer wouldn't help.
#[test]
fn not_offered_and_too_large_are_a_refusal() {
    for (why, code) in [
        (NotRun::NotOffered, "unknown_method"),
        (NotRun::TooLarge, "too_large"),
    ] {
        let mut bench = Bench::new();
        gives(&mut bench, quiet(), false);
        bench.change_ends(ChangeEnd::DidNotRun(why));
        let refused = End::Refused(Refused::Code(code.into()));
        assert_eq!(bench.replies, [(1, refused)]);
    }
}

/// A computer that is paired anew has a new number, and nothing old reaches it.
#[test]
fn a_computer_that_is_paired_anew_gets_nothing_old() {
    let mut bench = Bench::new();
    bench.hear(Fact::SessionDown(1));
    gives(&mut bench, quiet(), false);
    bench.hear(Fact::Paired(Vec::new()));
    assert_eq!(bench.replies.len(), 1);
    bench.hear(Fact::Paired(vec![(2, STUDIO.into())]));
    bench.hear(Fact::SessionUp(2));
    bench.waits(300 * SECOND);
    assert!(bench.changes.is_empty());
}

#[test]
fn what_may_have_run_before_the_start_stands_there_until_it_was_read() {
    let line = phone_store::Unfinished {
        id: crate::replies::text_of(9),
        kind: "consent.answer".into(),
        computer: Some(STUDIO.into()),
        started_at: 1_800_000_000_000,
    };
    let mut bench = Bench::with(Found {
        lines: vec![line],
        ..Found::default()
    });
    let untold = bench.app().untold;
    assert_eq!(untold.len(), 1);
    assert_eq!(
        (untold[0].id, untold[0].computer.as_ref()),
        (9, Some(&STUDIO.into()))
    );
    bench.does(|doing, now| doing.told(9, now));
    assert!(bench.app().untold.is_empty());
    assert!(bench.said().contains(&"end of the line".into()));
    assert!(bench.changes.is_empty(), "it's told and not repeated");
}

#[test]
fn a_run_from_before_the_start_is_told_by_its_chat_alone() {
    let line = |id| phone_store::Unfinished {
        id: crate::replies::text_of(id),
        kind: "commands.run".into(),
        computer: Some(STUDIO.into()),
        started_at: 1_800_000_000_000,
    };
    let kept = phone_store::KeptRun {
        id: crate::replies::text_of(9),
        computer: STUDIO.into(),
        record: "{}".into(),
    };
    let mut bench = Bench::with(Found {
        lines: vec![line(9), line(10)],
        runs: vec![kept],
        ..Found::default()
    });
    assert!(bench.app().untold.is_empty());
    // Nobody will ever say anything about the second one, so its line doesn't come back at each start.
    let ends = |bench: &mut Bench| {
        let said = bench.said();
        said.iter()
            .filter(|said| *said == "end of the line")
            .count()
    };
    assert_eq!(ends(&mut bench), 1);
    bench.does(|doing, now| doing.told(9, now));
    assert_eq!(ends(&mut bench), 1);
    assert!(bench.changes.is_empty(), "it's never sent again");
}
