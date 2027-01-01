//! The sheet of one automation: when its details are read, and what is in them.

use crate::support::*;

const DETAILS: &str = "flow.details";

fn details(row: Value) -> Value {
    let more = json!({
        "manifest": {"explanation": "It looks at the tide.\nThen it writes.", "changes": " ", "version": 1},
        "installs": [
            {"version": 2, "requested_by": "juniper", "requested_at_ms": 7, "state": "declined", "reason": "keys_ended"},
            {"version": 1, "requested_by": "operator", "requested_at_ms": 5, "state": "approved", "decided_at_ms": 6,
                "approval": {"kind": "card"}},
            {"state": "approved"},
        ],
        "runs": [
            {"run_id": "r2", "trigger": "pull_request_review", "admitted_at_ms": 9, "ended_at_ms": null, "outcome": "pending",
                "error": null},
            {"run_id": "r1", "trigger": "schedule", "admitted_at_ms": 5, "ended_at_ms": 6, "outcome": "failed",
                "error_kind": "script", "error": "It broke\nin two"},
            7,
        ],
    });
    with(row, more)
}

fn opened(row: Value) -> Phone {
    let mut phone = Phone::new(1);
    phone.asks.clear();
    phone.is_told(0, &snapshot("d1", &[row]));
    assert!(phone.all.open(&key(0, "a")));
    phone.goes_on();
    phone
}

fn full(phone: &Phone) -> std::sync::Arc<Full> {
    match phone.sheet().details {
        Details::Here(full) => full,
        other => panic!("no details: {other:?}"),
    }
}

#[test]
fn the_details_come_after_the_card() {
    let mut phone = opened(flow("a"));
    let sheet = phone.sheet();
    assert_eq!(
        (name_of(&sheet.card.name).as_str(), sheet.details),
        ("Title of a", Details::Reading)
    );
    let ask = phone.takes(0, DETAILS, "");
    assert_eq!(ask.params, r#"{"flow_id":"a","runs":20}"#);
    phone.hears(ask, Came::Answer(&bytes(&details(flow("a")))));
    let full = full(&phone);
    assert_eq!(
        full.explanation.as_ref().unwrap().as_str(),
        "It looks at the tide.\nThen it writes."
    );
    assert_eq!((full.changes.clone(), full.unreadable), (None, 2));
    assert!(
        full.manifest
            .as_ref()
            .unwrap()
            .as_str()
            .contains("\n  \"version\": 1\n")
    );
    let [first, second] = &full.runs[..] else {
        panic!("two runs");
    };
    assert_eq!(first.outcome, Some(Outcome::Pending));
    assert!(matches!(&first.began, Began::Event(name) if name.as_str() == "pull_request_review"));
    assert_eq!(
        (&second.began, second.ended_at),
        (&Began::Schedule, Some(6))
    );
    assert_eq!(second.error.as_ref().unwrap().as_str(), "It broke in two");
    assert_eq!(
        full.installs[0].state,
        InstallState::NotInstalled(Decline::KeysRefused)
    );
    assert_eq!(full.installs[1].asked_by, Some(Maker::You));
    let CameFrom::Installed { by, approved_at } = phone.sheet().came_from else {
        panic!("installed");
    };
    assert_eq!((by.as_str(), approved_at), ("juniper", Some(6)));
}

/// An update that asks for nothing more is approved with the card of an earlier version. The person hasn't seen it, so the
/// sheet doesn't say that they have approved it then.
#[test]
fn an_approval_that_nobody_gave_has_no_moment() {
    let mut phone = opened(flow("a"));
    let approval = json!({"kind": "flow_install", "via": "no_growth", "from_version": 3});
    let install =
        json!([{"version": 1, "state": "approved", "decided_at_ms": 6, "approval": approval}]);
    let row = with(flow("a"), json!({"installs": install, "runs": []}));
    phone.answers(0, DETAILS, "", &row);
    assert_eq!(
        full(&phone).installs[0].approval,
        Some(Approval::EarlierCard { from: Some(3) })
    );
    assert!(matches!(
        phone.sheet().came_from,
        CameFrom::Installed {
            approved_at: None,
            ..
        }
    ));
}

#[test]
fn details_are_read_again_when_the_row_says_something_new() {
    let mut phone = opened(flow("a"));
    phone.answers(0, DETAILS, "", &details(flow("a")));
    phone.waits(MINUTE);
    assert!(phone.asks.is_empty());
    phone.is_told(
        0,
        &changes("d1", "d2", &[with(flow("a"), json!({"title": "New"}))], &[]),
    );
    assert!(phone.asks.is_empty(), "the card has that already");
    let ran = |at: i64| {
        with(
            flow("a"),
            json!({"last_run": {"at_ms": at, "outcome": "succeeded"}}),
        )
    };
    phone.is_told(0, &changes("d2", "d3", &[ran(1)], &[]));
    phone.is_told(0, &changes("d3", "d4", &[ran(2)], &[]));
    phone.answers(0, DETAILS, "", &details(ran(1)));
    assert!(phone.asks.is_empty());
    phone.waits(3 * SECOND);
    phone.answers(0, DETAILS, "", &details(ran(2)));
    phone.waits(MINUTE);
    assert!(phone.asks.is_empty());
}

#[test]
fn what_cannot_be_read_is_tried_again_when_the_person_wants_it() {
    let mut phone = opened(flow("a"));
    let ask = phone.takes(0, DETAILS, "");
    phone.hears(ask, Came::NoAnswer);
    phone.waits(MINUTE);
    assert_eq!(phone.sheet().details, Details::NotRead);
    assert!(phone.asks.is_empty());
    phone.all.try_again();
    assert_eq!(phone.sheet().details, Details::Reading);
    phone.goes_on();
    phone.answers(0, DETAILS, "", &details(flow("a")));
    // Later trouble doesn't take it away.
    phone.is_told(0, &changes("d1", "d2", &[paused("a")], &[]));
    phone.waits(3 * SECOND);
    let ask = phone.takes(0, DETAILS, "");
    assert!(
        phone
            .hears(ask, Came::Answer(b"{\"flow_id\": \"b\"}"))
            .is_some()
    );
    full(&phone);
}

/// It's removed while somebody reads about it. Its history stays, and the sheet doesn't close under the hand.
#[test]
fn one_that_goes_while_its_sheet_is_open() {
    let mut phone = opened(flow("a"));
    phone.answers(0, DETAILS, "", &details(flow("a")));
    phone.is_told(0, &changes("d1", "d2", &[], &["a"]));
    let sheet = phone.sheet();
    assert_eq!(
        (sheet.card.standing.clone(), sheet.card.offer),
        (Standing::Removed, Offer::default())
    );
    phone.waits(3 * SECOND);
    let ask = phone.takes(0, DETAILS, "");
    phone.hears(ask, Came::Refused("not_found", None));
    assert_eq!(phone.sheet().details, Details::Gone);
    // And one that nobody can read any more isn't removed.
    let mut phone = opened(flow("a"));
    phone.is_told(0, &changes("d1", "d2", &[json!({"flow_id": "a"})], &[]));
    assert_eq!(phone.sheet().card.standing, Standing::Other { word: None });
}

#[test]
fn what_is_only_asked_for_has_no_details() {
    let key_needed = json!({
        "provider": "openai", "name": "openai-second", "expires_at_ms": 9, "connect_ref": "x", "vault": "v"});
    let asked = json!({
        "projected": true, "state": "pending_approval", "waiting_on": "keys", "connect_needed": [key_needed, 7]});
    let phone = opened(with(flow("a"), asked));
    assert!(phone.asks.is_empty());
    let sheet = phone.sheet();
    assert_eq!(sheet.details, Details::NotYet);
    let [key] = &sheet.keys[..] else {
        panic!("{:?}", sheet.keys);
    };
    assert_eq!(
        (&*key.provider, key.connection.as_str(), key.until),
        ("openai", "openai-second", Some(9))
    );
}

#[test]
fn the_sheet_waits_for_its_computer() {
    let mut phone = opened(flow("a"));
    phone.is_away(0, Reach::Connecting);
    assert_eq!(phone.sheet().details, Details::Reading);
    // Nothing is on its way from a computer that doesn't answer.
    phone.is_away(0, Reach::Silent);
    assert_eq!(phone.sheet().details, Details::NotRead);
    phone.is_there(0, 2, everything());
    phone.goes_on();
    phone.answers(0, DETAILS, "", &details(flow("a")));
    full(&phone);
    assert!(!phone.all.open(&key(0, "unknown")));
    assert_eq!(phone.all.sheet(Language::English), None);
}

/// Somebody removes it right after a resume, and the list without it comes before the answer to the resume. The answer is older.
#[test]
fn one_that_was_removed_isnt_called_running_because_of_an_earlier_answer() {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[paused("tides")]));
    assert!(phone.all.open(&key(0, "tides")));
    phone.goes_on();
    let call = phone.taps(0, "tides", Action::Resume).expect("it's paused");
    phone.is_told(0, &snapshot("d2", &[]));
    assert_eq!(phone.sheet().card.standing, Standing::Removed);
    let done = json!({"flow_id": "tides", "state": "enabled", "changed": true});
    phone.ends(&call, End::Answer(&bytes(&done)));
    assert_eq!(phone.sheet().card.standing, Standing::Removed);
    assert_eq!(phone.sheet().card.tapped, None);
}
