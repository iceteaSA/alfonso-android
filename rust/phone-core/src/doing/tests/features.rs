//! Taps of features: what the storage has to write, and when.

use phone_store::Error;

use super::*;
use crate::doing::FeatureTap;
use crate::driver::UnknownCause;

/// The page has to know that it's the phone's fault. "studio couldn't be reached" would send the person to the computer.
#[test]
fn a_tap_that_the_storage_cant_write_says_so_and_never_leaves() {
    for (error, is_full) in [(Error::Full, true), (Error::System("".into()), false)] {
        let mut bench = Bench::new();
        bench.stores = false;
        let call = phone_changes::Call {
            service: "prefrontal",
            operation: "rooms.adjourn",
            params: "{}".into(),
        };
        let tap = phone_changes::Tap::OfAFeature(phone_changes::OfAFeature {
            call,
            order: phone_changes::Order::Now,
            check: None,
            once: false,
        });
        let tap = FeatureTap {
            number: 7,
            computer: 1,
            fonso: None,
            tap,
            until: None,
        };
        bench.does(|doing, now| doing.taps_for_a_feature(tap, true, now));
        assert_eq!(bench.said(), ["line feature.tap"]);
        bench.storage_says(&Err(error));
        let end = format!("tap 7 of a feature: NotStored(full: {is_full})");
        assert!(bench.said().contains(&end));
        assert!(bench.changes.is_empty());
    }
}

/// Most things that are noted wait for the next write, for up to a second. This one can't: the lines of the computer that goes are deleted
/// with it, and an app that ended before the other ones were written would let the person use the same reset at another computer.
#[test]
fn the_guard_of_a_saved_reset_is_written_as_soon_as_its_computer_goes() {
    let mut bench = Bench::new();
    // The attic hasn't been there since the start.
    let both = vec![(1, STUDIO.into()), (2, "attic".into())];
    bench.hear(Fact::Paired(both));
    let reset = phone_changes::SavedReset {
        provider: "claude".into(),
        account: "an account".into(),
        person: None,
        kind: None,
    };
    let tap = FeatureTap {
        number: 7,
        computer: 1,
        fonso: None,
        tap: phone_changes::Tap::UseSavedReset(phone_changes::UseSavedReset::new(reset, None)),
        until: None,
    };
    bench.does(|doing, now| doing.taps_for_a_feature(tap, true, now));
    bench.change_ends(ChangeEnd::Unknown(UnknownCause::DeadlinePassed));
    bench.waits(5_000);
    bench.said();
    bench.hear(Fact::Paired(vec![(2, "attic".into())]));
    let said = bench.said();
    let guard = said.iter().rposition(|line| line.starts_with("owe "));
    let written = said.iter().rposition(|line| line == "tidy");
    assert!(guard.is_some() && guard < written, "{said:?}");
}
