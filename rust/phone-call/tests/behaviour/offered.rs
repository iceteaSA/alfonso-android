//! Whether the phone stands beside a Fonso's name.

use std::collections::BTreeSet;

use phone_call::{Event, Facts, NEEDED, NotOffered, Place};

use crate::support::{CALL, MAC, Phone};

const ALL_WELL: Facts = Facts {
    computer: MAC,
    place: Place::Here,
    has_operations: true,
    has_microphone: true,
    is_recording: false,
};

#[test]
fn a_call_is_offered_only_when_everything_is_there() {
    let mut phone = Phone::new();
    assert_eq!(phone.calls.offered(&ALL_WELL), Ok(()));
    let without = |change: fn(&mut Facts)| {
        let mut facts = ALL_WELL;
        change(&mut facts);
        facts
    };
    for (facts, why) in [
        (
            without(|it| it.has_microphone = false),
            NotOffered::NoMicrophone,
        ),
        (
            without(|it| it.has_operations = false),
            NotOffered::ComputerCannot,
        ),
        (without(|it| it.place = Place::Moving), NotOffered::Moving),
        (
            without(|it| it.place = Place::Elsewhere),
            NotOffered::NotHere,
        ),
        (without(|it| it.is_recording = true), NotOffered::Recording),
    ] {
        assert_eq!(phone.calls.offered(&facts), Err(why));
    }
    phone.does(Event::SessionDown(MAC));
    assert_eq!(
        phone.calls.offered(&ALL_WELL),
        Err(NotOffered::NotConnected)
    );
}

#[test]
fn during_a_call_none_is_offered() {
    let mut phone = Phone::runs();
    assert_eq!(
        phone.calls.offered(&ALL_WELL),
        Err(NotOffered::InACall(CALL))
    );
    phone.does(Event::HangUp(CALL));
    assert_eq!(
        phone.calls.offered(&ALL_WELL),
        Ok(()),
        "its page may still say that it's over"
    );
}

#[test]
fn everything_that_is_asked_was_looked_for_before() {
    let mut used = BTreeSet::from([("colliculus", "realtime.watch")]);
    for mut phone in [
        Phone::routes(),
        Phone::prepares(),
        Phone::asks(),
        Phone::runs(),
    ] {
        phone.does(Event::HangUp(CALL));
        let asked = phone.out.values();
        used.extend(asked.map(|request| (request.service, request.operation)));
    }
    for phone in [Phone::routes(), Phone::prepares(), Phone::asks()] {
        used.extend(phone.out.values().map(|it| (it.service, it.operation)));
    }
    assert_eq!(used, NEEDED.into_iter().collect());
}
