//! When the file goes.

use chat_outbox::{Now, Standing};
use phone_voice::{Action, Event, Field, Found, Gone, Record, RecordingId, Voice, Why};
use serde_json::json;

use crate::bench::{Bench, HOUR, SECOND, chat, id, studio};

const DAY: i64 = 24 * HOUR;

#[test]
fn after_a_day_it_goes_whatever_has_become_of_it() {
    // Offered, failed, waiting for its job, and with its words in the field.
    for state in 0..4 {
        let mut bench = Bench::ready();
        bench.begins("r1");
        bench.speaks("r1", SECOND);
        if state == 0 {
            bench.does(Event::CutOff(id("r1")));
        } else {
            bench.does(Event::LetGo(id("r1")));
            bench.comes_to_the_job();
        }
        match state {
            1 => {
                bench.refuses("media.submit", "invalid_params", json!({}));
            }
            2 => {
                bench.answers("media.submit", json!({ "job_id": "j1" }));
                bench.waits(SECOND);
                bench.loses("media.status");
            }
            3 => {
                bench.answers("media.submit", json!({ "job_id": "j1" }));
                bench.is_done("Hello");
            }
            _ => {}
        }
        bench.waits(DAY - bench.now - 1);
        assert_eq!(bench.files.len(), 1, "state {state}");
        bench.waits(1);
        assert_eq!(bench.deleted, [(id("r1"), Gone::TooOld)], "state {state}");
        assert_eq!(bench.strip(), None);
        assert_eq!(bench.is_out("media.cancel"), state == 2);
    }
}

#[test]
fn a_day_is_over_also_when_the_app_was_not_running() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", SECOND);
    bench.does(Event::CutOff(id("r1")));
    bench.ends_and_starts(DAY);
    assert_eq!(bench.deleted, [(id("r1"), Gone::TooOld)]);
    assert!(bench.recordings.is_empty());
}

#[test]
fn a_clock_set_ahead_does_not_erase_a_fresh_recording() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", SECOND);
    bench.does(Event::CutOff(id("r1")));
    bench.has_stopped();
    bench.clock_change = 2 * DAY;
    bench.ends_and_starts(SECOND);
    assert!(
        bench.strip().is_some(),
        "Use it disappears after setting the clock ahead"
    );
    assert!(
        bench.files.contains_key(&id("r1")),
        "the fresh recording is deleted"
    );
}

#[test]
fn a_file_that_nobody_knows_goes_and_so_does_a_line_that_nobody_can_read() {
    let now = Now { steady: 0, real: 0 };
    let found = Found {
        recordings: vec![(id("broken"), Record::new(b"?".to_vec()))],
        files: vec![(id("broken"), 9), (id("lost"), 99_999)],
        ..Found::default()
    };
    let mut voice = Voice::start(found, now);
    assert_eq!(voice.wake_at(), Some(0));
    let mut actions = voice.handle(Event::Tick, now);
    let write = actions.iter().find_map(|action| match action {
        Action::Write(write) => Some(write.number),
        _ => None,
    });
    actions.extend(voice.handle(Event::Stored(write.expect("a write")), now));
    let is_deleted = |name| {
        let (id, why) = (id(name), Gone::Unknown);
        actions.contains(&Action::Delete { id, why })
    };
    assert!(is_deleted("broken") && is_deleted("lost"));
}

#[test]
fn it_goes_only_after_the_line_says_that_nobody_needs_it_or_when_that_cannot_be_said() {
    for is_stored in [true, false] {
        let now = Now { steady: 0, real: 0 };
        let later = Now {
            steady: 900,
            real: 900,
        };
        let mut voice = Voice::start(Found::default(), now);
        let begin = Event::Begin {
            id: id("r1"),
            field: chat(),
            fonso: crate::bench::mila(),
            computer: studio(),
        };
        let first = written(&voice.handle(begin, now)).expect("the first line");
        voice.handle(Event::Stored(first), now);
        let actions = voice.handle(Event::Discard(id("r1")), later);
        assert!(!deletes(&actions), "{actions:?}");
        let number = written(&actions).expect("a write");
        let event = if is_stored {
            Event::Stored(number)
        } else {
            Event::NotStored(number)
        };
        assert!(deletes(&voice.handle(event, later)));
    }

    fn written(actions: &[Action]) -> Option<phone_voice::WriteId> {
        actions.iter().find_map(|action| match action {
            Action::Write(write) => Some(write.number),
            _ => None,
        })
    }
    fn deletes(actions: &[Action]) -> bool {
        let is = |action: &Action| matches!(action, Action::Delete { .. });
        actions.iter().any(is)
    }
}

#[test]
fn the_field_takes_its_recordings_along() {
    let mut bench = Bench::ready();
    let question = Field::new("question:9");
    bench.begins_in("r1", question.clone());
    bench.speaks("r1", SECOND);
    bench.does(Event::LetGo(id("r1")));
    bench.comes_to_run();
    bench.does(Event::FieldGone(question.clone()));
    assert_eq!(bench.deleted, [(id("r1"), Gone::FieldGone)]);
    assert_eq!(bench.voice.strip(&question), None);
    assert!(bench.is_out("media.cancel"));
}

#[test]
fn a_file_that_is_gone_can_only_be_discarded() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", SECOND);
    bench.files.clear();
    bench.does(Event::LetGo(id("r1")));
    bench.has_failed(Why::FileGone);
    let offers = bench.failure().offers();
    assert!(!offers.try_again && offers.card.is_none());
}

#[test]
fn a_clock_that_was_put_back_throws_nothing_away() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", SECOND);
    bench.does(Event::CutOff(id("r1")));
    bench.ends_and_starts(-HOUR);
    assert!(bench.deleted.is_empty());
    bench.has_stopped();
    bench.waits(DAY);
    assert_eq!(bench.deleted, [(id("r1"), Gone::TooOld)]);
}

#[test]
fn a_microphone_that_does_not_begin_leaves_nothing() {
    let mut bench = Bench::new();
    bench.does(Event::Computer(studio(), Standing::Away));
    bench.begins("r1");
    bench.does(Event::NoMicrophone(id("r1")));
    assert_eq!(bench.deleted, [(id("r1"), Gone::NothingRecorded)]);
    assert_eq!(bench.strip(), None);
    bench.does(Event::LetGo(RecordingId::new("r1")));
    assert!(bench.recordings.is_empty());
}
