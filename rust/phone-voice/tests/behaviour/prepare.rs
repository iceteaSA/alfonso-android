use chat_outbox::Standing;
use phone_voice::{Action, Event, Strip, Why};
use serde_json::json;

use crate::bench::{Bench, SECOND, chat, id, laptop, studio};

#[test]
fn one_query_at_the_start_on_the_fonsos_computer() {
    let mut bench = Bench::ready();
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.begins("r1");
    assert_eq!(
        bench.queries,
        [Action::Query {
            computer: studio(),
            service: "colliculus",
            operation: "media.prepare",
            params: r#"{"kind":"transcribe"}"#.to_owned(),
        }]
    );
    assert!(matches!(bench.strip(), Some(Strip::Recording { .. })));
    bench.begins("r1");
    bench.begins("r2");
    assert_eq!(bench.queries.len(), 1, "refused starts do not warm up");
    bench.does(Event::Discard(id("r1")));
    assert_eq!(bench.queries.len(), 1, "cancelling does not warm up");
    bench.begins("r3");
    assert_eq!(
        bench.queries.len(),
        2,
        "the next recording gets its own query"
    );
}

#[test]
fn no_query_without_a_session() {
    let mut bench = Bench::new();
    bench.begins("r1");
    assert!(matches!(bench.strip(), Some(Strip::Recording { .. })));
    assert!(bench.queries.is_empty());
    bench.does(Event::Computer(studio(), Standing::Here));
    assert!(
        bench.queries.is_empty(),
        "a new session doesn't warm up a recording already started"
    );
}

#[test]
fn no_query_for_a_kept_recording_or_a_try_after_failure() {
    for keep_working in [false, true] {
        let mut bench = Bench::ready();
        let stop = if keep_working {
            Event::LetGo(id("r1"))
        } else {
            Event::CutOff(id("r1"))
        };
        bench.begins("r1");
        bench.files.insert(id("r1"), 44);
        bench.speaks("r1", SECOND);
        bench.does(stop);
        assert_eq!(
            bench.queries.len(),
            1,
            "ending the recording does not warm up"
        );
        bench.ends_and_starts(SECOND);
        bench.does(Event::Computer(studio(), Standing::Here));
        if !keep_working {
            bench.does(Event::Use(id("r1")));
        }
        bench.comes_to_run();
        assert_eq!(
            bench.queries.len(),
            1,
            "restoring or using a kept recording does not warm up"
        );

        bench.waits(SECOND);
        bench.answers("media.status", json!({ "status": "done" }));
        bench.answers("media.result", json!({ "text": "", "no_speech": true }));
        bench.has_failed(Why::NothingSaid);
        bench.does(Event::Use(id("r1")));
        assert!(bench.is_out("route.select"));
        assert_eq!(bench.queries.len(), 1, "retrying does not warm up");
        bench.answers("route.select", crate::bench::engine("d2", false));
        bench.answers(
            "media.upload_status",
            json!({ "state": "committed", "received": 32_044 }),
        );
        bench.answers("media.submit", json!({ "job_id": "j2" }));
        bench.is_done("open the window");
        assert_eq!(
            bench.words,
            [(chat(), id("r1"), "open the window".to_owned())]
        );
        assert_eq!(
            bench.queries.len(),
            1,
            "no answer was needed for the words to arrive"
        );
    }
}
