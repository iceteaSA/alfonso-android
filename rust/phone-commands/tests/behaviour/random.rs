//! Everything at once: random worlds, with the promises of [`World`] looked at after every step.

use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::world::World;

/// `PHONE_COMMANDS_CASES` asks for another number of worlds, and `PHONE_COMMANDS_CASE` for a single one.
#[test]
fn whatever_happens_the_promises_hold() {
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    let only = number("PHONE_COMMANDS_CASE");
    let count = number("PHONE_COMMANDS_CASES").unwrap_or(4_000);
    let seen = Mutex::new(BTreeSet::new());
    let run = |case: u64| {
        struct Repeat(u64);
        impl Drop for Repeat {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    eprintln!(
                        "repeat this case: PHONE_COMMANDS_CASE={} cargo test -p phone-commands whatever",
                        self.0
                    );
                }
            }
        }
        let _repeat = Repeat(case);
        let mut world = World::new(case);
        for _ in 0..120 {
            world.step();
        }
        world.comes_to_rest();
        seen.lock()
            .expect("no other thread panicked")
            .append(&mut world.seen);
    };
    if let Some(only) = only {
        return run(only);
    }
    std::thread::scope(|scope| {
        for first in 0..4 {
            let run = &run;
            scope.spawn(move || (first..count).step_by(4).for_each(run));
        }
    });
    // A world in which something never happens proves nothing about it.
    let seen = seen.into_inner().expect("no thread panicked");
    for what in [
        "NeedsValues",
        "Reads",
        "Failed",
        "IsThere",
        "ReadsFirst",
        "Checks",
        "Runs",
        "WaitsForApproval",
        "LooksWhatHappened",
        "notice Stale",
        "notice NotReady",
        "notice NotReached",
        "Hold",
        "NotChecked",
        "HasChanged",
        "Applied",
        "Scheduled",
        "Started",
        "StopIncomplete",
        "ReplyNotEnded",
        "not_applied",
        "Open",
        "of_the_future",
        "approval_declined",
        "approval_expired",
        "approval_unavailable",
        "open run",
    ] {
        assert!(seen.contains(what), "{what} never happens, only {seen:?}");
    }
}
