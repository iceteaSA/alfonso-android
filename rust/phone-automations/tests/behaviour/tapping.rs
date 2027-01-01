//! From a tap on Pause, Resume or Uninstall to the word of the computer.

use crate::support::*;

const PAUSED: Standing = Standing::Paused { by: None };

fn phone_with(rows: &[Value]) -> Phone {
    let mut phone = Phone::new(1);
    phone.asks.clear();
    phone.is_told(0, &snapshot("d1", rows));
    phone
}

fn done(id: &str, state: &str, changed: bool) -> Vec<u8> {
    bytes(&json!({"flow_id": id, "state": state, "changed": changed}))
}

fn offered(phone: &Phone, id: &str) -> [bool; 3] {
    let offer = phone.card(0, id).offer;
    [offer.pause, offer.resume, offer.uninstall]
}

#[test]
fn the_calls_are_those_of_the_contract() {
    let mut phone = phone_with(&[flow("a \"b\""), paused("c")]);
    let call = phone.taps(0, "a \"b\"", Action::Pause).unwrap();
    assert_eq!(
        (call.operation, call.params.as_str()),
        ("flow.disable", r#"{"flow_id":"a \"b\""}"#)
    );
    assert_eq!(call.computer, computer(0));
    let call = phone.taps(0, "c", Action::Resume).unwrap();
    assert_eq!(
        (call.operation, call.params.as_str()),
        ("flow.enable", r#"{"flow_id":"c"}"#)
    );
}

/// The card says "Running" with "Pausing…" until the computer has answered, and only this automation waits.
#[test]
fn nothing_looks_paused_before_the_computer_has_said_it() {
    let mut phone = phone_with(&[flow("a"), flow("b")]);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    let card = phone.card(0, "a");
    assert_eq!(card.standing, Standing::Running);
    assert_eq!(card.tapped, Some(Tapped::UnderWay(Action::Pause)));
    assert_eq!(offered(&phone, "a"), [false; 3]);
    assert_eq!(
        phone.taps(0, "a", Action::Pause),
        None,
        "one tap sends it once"
    );
    assert_eq!(offered(&phone, "b"), [true, false, true]);
    let other = phone.taps(0, "b", Action::Pause).unwrap();

    phone.ends(&call, End::Answer(&done("a", "disabled", false)));
    let card = phone.card(0, "a");
    assert_eq!((card.standing.clone(), card.tapped.clone()), (PAUSED, None));
    assert_eq!(
        offered(&phone, "a"),
        [false; 3],
        "what can be done now, the computer hasn't said yet"
    );
    assert_eq!(phone.card(0, "b").standing, Standing::Running);
    phone.is_told(0, &changes("d1", "d2", &[paused("a")], &[]));
    assert_eq!(offered(&phone, "a"), [false, true, true]);
    phone.ends(&other, End::Answer(&done("b", "disabled", true)));
    assert_eq!(phone.card(0, "b").standing, PAUSED);
}

/// A frame that has left the computer before the answer, and arrives behind it.
#[test]
fn an_older_frame_does_not_take_the_answer_back() {
    let mut phone = phone_with(&[flow("a")]);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.ends(&call, End::Answer(&done("a", "disabled", true)));
    let ran = json!({"last_run": {"at_ms": NOW, "outcome": "succeeded"}});
    phone.is_told(
        0,
        &changes("d1", "d2", &[with(flow("a"), ran.clone())], &[]),
    );
    let card = phone.card(0, "a");
    assert_eq!(card.standing, PAUSED);
    assert!(card.last_run.is_some(), "everything else of it counts");
    let first = phone.watch(0);
    phone.is_told(0, &changes("d2", "d3", &[with(paused("a"), ran)], &[]));
    phone.waits(MINUTE);
    assert_eq!(
        phone.watch(0),
        first,
        "the watch has shown it, so nothing is read"
    );
}

/// The frames from before two other changes are still on their way when the answer comes. The first one happens to say the same.
#[test]
fn an_older_frame_that_says_the_same_does_not_end_the_answer() {
    let mut phone = phone_with(&[flow("a")]);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.ends(&call, End::Answer(&done("a", "disabled", true)));
    phone.is_told(0, &changes("d1", "d2", &[paused("a")], &[]));
    assert_eq!(offered(&phone, "a"), [false, true, true]);
    phone.is_told(0, &changes("d2", "d3", &[flow("a")], &[]));
    assert_eq!(phone.card(0, "a").standing, PAUSED);
    assert_eq!(offered(&phone, "a"), [false; 3], "the row is an older one");
    phone.is_told(0, &changes("d3", "d4", &[paused("a")], &[]));
    assert_eq!(offered(&phone, "a"), [false, true, true]);
    let first = phone.watch(0);
    phone.waits(10 * SECOND);
    assert_eq!(phone.watch(0), first);
    // And this one is no older frame any more.
    phone.is_told(0, &changes("d4", "d5", &[flow("a")], &[]));
    assert_eq!(phone.card(0, "a").standing, Standing::Running);
}

/// Somebody resumes it at the computer right after the pause. To the watch nothing has changed then, and it says nothing.
#[test]
fn a_pause_that_somebody_undoes_at_once_does_not_stay_on_the_page() {
    let mut phone = phone_with(&[flow("a")]);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.ends(&call, End::Answer(&done("a", "disabled", true)));
    let first = phone.watch(0);
    phone.waits(4 * SECOND);
    assert_eq!(phone.watch(0), first);
    phone.waits(SECOND);
    assert_ne!(phone.watch(0), first);
    assert_eq!(
        phone.card(0, "a").standing,
        PAUSED,
        "until the list is there"
    );
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    let card = phone.card(0, "a");
    assert_eq!(
        (card.standing.clone(), card.tapped.clone()),
        (Standing::Running, None)
    );
    phone.waits(5 * MINUTE);
    assert_eq!(phone.watches.len(), 1);
}

#[test]
fn after_a_lost_answer_the_list_decides() {
    for (row, tapped, standing) in [
        (paused("a"), None, PAUSED),
        (
            flow("a"),
            Some(Tapped::NotKnown(Action::Pause)),
            Standing::Running,
        ),
    ] {
        let mut phone = phone_with(&[flow("a")]);
        let call = phone.taps(0, "a", Action::Pause).unwrap();
        phone.ends(&call, End::NotKnown);
        assert_eq!(
            phone.card(0, "a").tapped,
            Some(Tapped::UnderWay(Action::Pause))
        );
        phone.waits(5 * SECOND);
        phone.is_told(0, &snapshot("d1", &[row]));
        let card = phone.card(0, "a");
        assert_eq!(
            (card.tapped.clone(), card.standing.clone()),
            (tapped, standing)
        );
        if card.tapped.is_some() {
            // It may still have been under way. Another try does no harm.
            let again = phone.taps(0, "a", Action::Pause).unwrap();
            assert_ne!(again.id, call.id);
            phone.ends(&again, End::Answer(&done("a", "disabled", false)));
            assert_eq!(phone.card(0, "a").standing, PAUSED);
        }
    }
}

#[test]
fn a_doubt_ends_as_soon_as_a_list_shows_it() {
    let mut phone = phone_with(&[flow("a")]);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.ends(&call, End::NotKnown);
    phone.is_away(0, Reach::Connecting);
    assert_eq!(
        phone.card(0, "a").tapped,
        Some(Tapped::NotKnown(Action::Pause))
    );
    // The late answer counts, too.
    let mut other = phone_with(&[flow("a")]);
    std::mem::swap(&mut phone, &mut other);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.ends(&call, End::NotKnown);
    phone.ends(&call, End::Answer(&done("a", "disabled", true)));
    assert_eq!(phone.card(0, "a").standing, PAUSED);

    other.is_there(0, 2, everything());
    other.goes_on();
    other.is_told(0, &snapshot("d5", &[paused("a")]));
    assert_eq!(other.card(0, "a").tapped, None);
}

#[test]
fn without_a_watch_the_list_is_asked_for_right_after_the_end() {
    let no_watch = Offers {
        overview_watch: false,
        ..everything()
    };
    let mut phone = Phone::with_offers(&[no_watch]);
    phone.reads(0, &[flow("a")]);
    phone.waits(29 * SECOND);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.waits(SECOND);
    let before = phone.takes(0, "flow.overview", "{}");
    phone.ends(&call, End::Answer(&done("a", "disabled", true)));
    assert!(
        phone.asked(0, "flow.overview", "").is_empty(),
        "one at a time"
    );
    // This list was asked for before the end, so it says nothing about it.
    phone.hears(before, Came::Answer(&bytes(&list(&[flow("a")]))));
    assert_eq!(phone.card(0, "a").standing, PAUSED);
    phone.reads(0, &[flow("a")]);
    assert_eq!(phone.card(0, "a").standing, Standing::Running);
}

/// The computer doesn't answer the question about a lost answer either.
#[test]
fn a_doubt_does_not_wait_for_ever_and_nobody_is_asked_without_end() {
    let no_watch = Offers {
        overview_watch: false,
        ..everything()
    };
    let mut phone = Phone::with_offers(&[no_watch]);
    phone.reads(0, &[flow("a")]);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.ends(&call, End::NotKnown);
    let ask = phone.takes(0, "flow.overview", "{}");
    phone.hears(ask, Came::NoAnswer);
    assert_eq!(
        phone.card(0, "a").tapped,
        Some(Tapped::NotKnown(Action::Pause))
    );
    assert!(phone.asked(0, "flow.overview", "").is_empty());
    phone.waits(30 * SECOND);
    phone.reads(0, &[paused("a")]);
    assert_eq!(phone.card(0, "a").tapped, None);
}

#[test]
fn what_never_left_changed_nothing() {
    let mut phone = phone_with(&[flow("a")]);
    phone.is_away(0, Reach::Silent);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.ends(&call, End::NotSent);
    let card = phone.card(0, "a");
    assert_eq!(card.tapped, Some(Tapped::NotReached(Action::Pause)));
    assert_eq!(card.standing, Standing::Running);
    // Nothing waits for the computer to come back.
    phone.is_there(0, 2, everything());
    phone.goes_on();
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    assert_eq!(offered(&phone, "a"), [true, false, true]);
    phone.all.close(phone.now);
    assert_eq!(
        phone.card(0, "a").tapped,
        None,
        "whoever comes back needn't read it again"
    );
}

#[test]
fn each_refusal_has_its_code() {
    for (code, why) in [
        ("managed_by_core", Refusal::ManagedByCore),
        ("persona_off", Refusal::PersonaOff),
        ("agent_retired", Refusal::FonsoRetired),
        ("flow_removed", Refusal::Removed),
        ("not_found", Refusal::NotFound),
        ("not_permitted", Refusal::NotPermitted),
        ("operator_carrier_required", Refusal::NotConfirmed),
        (
            "store_busy",
            Refusal::Other {
                code: Some(text("store_busy")),
            },
        ),
        ("Juniper said no", Refusal::Other { code: None }),
    ] {
        let mut phone = phone_with(&[flow("a")]);
        let call = phone.taps(0, "a", Action::Pause).unwrap();
        phone.ends(&call, End::Refused(code, None));
        let card = phone.card(0, "a");
        assert_eq!(
            card.tapped,
            Some(Tapped::Refused(Action::Pause, why)),
            "{code}"
        );
        assert_eq!(card.standing, Standing::Running);
        if code == "not_found" {
            // The list has it and shouldn't.
            let first = phone.watch(0);
            phone.waits(5 * SECOND);
            assert_ne!(phone.watch(0), first);
            phone.is_told(0, &snapshot("d2", &[]));
            assert!(phone.cards().is_empty());
        }
    }
}

#[test]
fn an_answer_that_does_not_say_it_is_a_lost_one() {
    for answer in [
        json!({"flow_id": "b", "state": "disabled", "changed": true}),
        json!({"flow_id": "a", "state": "enabled", "changed": true}),
        json!({"flow_id": "a"}),
        json!([]),
    ] {
        let mut phone = phone_with(&[flow("a")]);
        let call = phone.taps(0, "a", Action::Pause).unwrap();
        assert!(
            phone
                .all
                .ended(call.id, End::Answer(&bytes(&answer)), phone.now)
                .is_some()
        );
        assert_eq!(
            phone.card(0, "a").tapped,
            Some(Tapped::UnderWay(Action::Pause))
        );
        assert_eq!(phone.card(0, "a").standing, Standing::Running);
    }
}

#[test]
fn uninstalling_asks_first() {
    let every = with(flow("a"), json!({"audience": {"kind": "global"}}));
    let mut phone = phone_with(&[every, flow("b")]);
    assert!(phone.all.open(&key(0, "a")));
    assert_eq!(phone.taps(0, "a", Action::Uninstall), None);
    let asked = phone.sheet().asking.expect("a question");
    assert_eq!(name_of(&asked.name), "Title of a");
    assert_eq!(
        (&*asked.computer.name, asked.for_every_fonso),
        ("studio", true)
    );
    phone.all.dismiss();
    assert_eq!(phone.sheet().asking, None);
    assert_eq!(phone.all.confirm(asked.id), None);

    let _ = phone.taps(0, "a", Action::Uninstall);
    let asked = phone.sheet().asking.unwrap();
    // What it's about has got another name meanwhile.
    phone.is_told(
        0,
        &changes(
            "d1",
            "d2",
            &[with(flow("a"), json!({"title": "Something else"}))],
            &[],
        ),
    );
    let newer = phone.sheet().asking.unwrap();
    assert_ne!(asked.id, newer.id);
    assert_eq!(phone.all.confirm(asked.id), None);
    let call = phone.all.confirm(newer.id).unwrap();
    assert_eq!(
        (call.operation, call.params.as_str()),
        ("flow.uninstall", r#"{"flow_id":"a"}"#)
    );
    assert_eq!(phone.all.confirm(newer.id), None, "one yes sends it once");
    assert_eq!(
        phone.card(0, "a").tapped,
        Some(Tapped::UnderWay(Action::Uninstall))
    );
    let gone = json!({"flow_id": "a", "removed": true, "changed": true});
    phone.ends(&call, End::Answer(&bytes(&gone)));
    assert_eq!(phone.card(0, "a").standing, Standing::Removed);
    phone.is_told(0, &changes("d2", "d3", &[], &["a"]));
    assert!(!phone.has(0, "a"));
    assert_eq!(phone.sheet().card.standing, Standing::Removed);
}

/// The question goes with the automation, and with the permission to end it.
#[test]
fn a_question_that_nobody_can_answer_any_more_is_gone() {
    for frame in [
        changes("d1", "d2", &[], &["a"]),
        changes(
            "d1",
            "d2",
            &[with(flow("a"), json!({"allowed_actions": []}))],
            &[],
        ),
    ] {
        let mut phone = phone_with(&[flow("a")]);
        assert!(phone.all.open(&key(0, "a")));
        let _ = phone.taps(0, "a", Action::Uninstall);
        let asked = phone.sheet().asking.unwrap();
        phone.is_told(0, &frame);
        assert_eq!(phone.sheet().asking, None);
        assert_eq!(phone.all.confirm(asked.id), None);
    }
}

#[test]
fn only_what_the_computer_allows_is_offered() {
    let allows = |actions: Value| with(flow("a"), json!({"allowed_actions": actions}));
    for (row, offers) in [
        (allows(json!([])), [false; 3]),
        (
            allows(json!(["resume", "explode", 7, "pause"])),
            [true, true, false],
        ),
        (allows(Value::Null), [false; 3]),
        (allows(json!("pause")), [false; 3]),
        // An older computer says nothing about it. There the iPhone's rule counts.
        (without(flow("a"), "allowed_actions"), [false, false, true]),
        (without(tidy("a", "juniper"), "allowed_actions"), [false; 3]),
    ] {
        assert_eq!(
            offered(&phone_with(std::slice::from_ref(&row)), "a"),
            offers,
            "{row}"
        );
    }
    let older = without(flow("a"), "allowed_actions");
    for (more, uninstall) in [
        (json!({"audience": {"kind": "global"}}), true),
        (json!({"audience": {"kind": "agent", "id": "zoe"}}), true),
        (json!({"audience": {"kind": "workspace", "id": "w"}}), false),
        (json!({"owner": null}), false),
        (
            json!({"projected": true, "state": "pending_approval"}),
            false,
        ),
        (
            json!({"managed_by": {"kind": "module", "module": "m"}}),
            false,
        ),
        (json!({"managed_by": {"kind": "tomorrow"}}), false),
        (json!({"persona": {"package": "p", "id": "alfonso"}}), false),
        // The own reminder of a Fonso, whose version has a persona.
        (
            json!({"persona": {"package": "p", "id": "alfonso"}, "template": "p"}),
            true,
        ),
    ] {
        let phone = phone_with(&[with(older.clone(), more.clone())]);
        assert_eq!(offered(&phone, "a"), [false, false, uninstall], "{more}");
    }
    // And only what it has a call for.
    let no_pause = Offers {
        disable: false,
        ..everything()
    };
    let mut phone = Phone::with_offers(&[no_pause]);
    phone.is_told(0, &snapshot("d1", &[flow("a")]));
    assert_eq!(offered(&phone, "a"), [false, false, true]);
}

/// Two phones pause the same automation at the same moment. One of them is told that nothing has changed.
#[test]
fn two_devices_pause_the_same_one() {
    let mut phones = [phone_with(&[flow("a")]), phone_with(&[flow("a")])];
    let calls = phones
        .each_mut()
        .map(|phone| phone.taps(0, "a", Action::Pause).unwrap());
    for (index, phone) in phones.iter_mut().enumerate() {
        // The frame is faster than the answer for one of them.
        let frame = changes("d1", "d2", &[paused("a")], &[]);
        if index == 0 {
            phone.is_told(0, &frame);
            assert_eq!(
                phone.card(0, "a").tapped,
                Some(Tapped::UnderWay(Action::Pause))
            );
        }
        phone.ends(
            &calls[index],
            End::Answer(&done("a", "disabled", index == 0)),
        );
        if index == 1 {
            phone.is_told(0, &frame);
        }
        let card = phone.card(0, "a");
        assert_eq!((card.standing.clone(), card.tapped.clone()), (PAUSED, None));
        assert_eq!(offered(phone, "a"), [false, true, true]);
        phone.waits(MINUTE);
        assert_eq!(phone.watches.len(), 1);
    }
}

/// The person leaves while it's under way. It runs to its end, and whoever comes back sees how it stands.
#[test]
fn a_tap_goes_on_without_the_page() {
    let mut phone = phone_with(&[flow("a")]);
    let call = phone.taps(0, "a", Action::Pause).unwrap();
    phone.all.close(phone.now);
    phone.goes_on();
    phone.ends(&call, End::NotKnown);
    assert!(phone.watches.is_empty() && phone.asks.is_empty());
    phone.all.set_shown(true, phone.now);
    phone.goes_on();
    assert_eq!(
        phone.card(0, "a").tapped,
        Some(Tapped::UnderWay(Action::Pause))
    );
    phone.is_told(0, &snapshot("d1", &[paused("a")]));
    assert_eq!(
        (phone.card(0, "a").tapped.clone(), phone.watches.len()),
        (None, 1)
    );
}
