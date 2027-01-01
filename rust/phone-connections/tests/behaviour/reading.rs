//! When something is read and watched: only for the page in front.

use crate::support::*;

fn watches(bench: &Bench) -> Vec<(ComputerKey, String)> {
    let watch = |order: &Order| match order {
        Order::Watch {
            computer,
            operation,
            params,
            ..
        } => {
            assert_eq!(*operation, "connections.watch");
            Some((computer.clone(), params.clone()))
        }
        _ => None,
    };
    bench.orders.iter().filter_map(watch).collect()
}

fn watch_id(bench: &Bench) -> WatchId {
    let id = |order: &Order| match order {
        Order::Watch { id, .. } => Some(*id),
        _ => None,
    };
    (bench.orders.iter().rev()).find_map(id).expect("a watch")
}

#[test]
fn nothing_is_read_before_a_page_is_in_front_and_nothing_after_it() {
    let mut bench = Bench::new(2);
    bench.does(Event::NewSession(key(0)));
    bench.does(Event::Pull);
    assert_eq!(bench.asked(), [""; 0]);
    bench.does(Event::Front(Some(Front::List)));
    assert_eq!(bench.asked(), ["connections.overview"; 2]);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let watch = watch_id(&bench);
    bench.does(Event::Front(None));
    assert!(bench.orders.contains(&Order::Unwatch(watch)));
    bench.orders.retain(|order| matches!(order, Order::Ask(_)));
    // An answer that comes late is taken, and opens no watch.
    bench.hears("connections.overview", &overview("d2", &[row("a")]));
    bench.does(Event::Notice(watch, b"{\"digest\":\"d3\"}"));
    bench.does(Event::NewSession(key(0)));
    assert_eq!(bench.orders, []);
    assert_eq!(
        bench.all.list(phone_causes::Language::English).rows.len(),
        2
    );
}

/// The settings are only read once it's sure whose they are.
#[test]
fn a_page_reads_the_list_first_and_only_its_own_computer() {
    let mut bench = Bench::new(2);
    bench.opens(1, "a");
    let ask = bench.take("connections.overview");
    assert_eq!((&ask.computer, &*ask.params), (&key(1), "{}"));
    assert_eq!(bench.asked(), [""; 0]);
    bench.answers(&ask, &overview("d1", &[row("a")]));
    let ask = bench.take("policies.list");
    assert_eq!(
        (ask.service, &*ask.params),
        ("plexus", r#"{"connection_id":"a"}"#)
    );
    let ask = bench.take("audit.list");
    assert_eq!(ask.params, r#"{"connection_id":"a","limit":5}"#);
    assert_eq!(watches(&bench), [(key(1), r#"{"digest":"d1"}"#.into())]);
}

#[test]
fn what_an_earlier_visit_has_asked_for_says_nothing_about_this_one() {
    let mut bench = Bench::new(1);
    bench.opens(0, "a");
    bench.hears(
        "connections.overview",
        &overview("d1", &[row("a"), row("b")]),
    );
    let old = bench.take("policies.list");
    bench.opens(0, "b");
    bench.hears(
        "connections.overview",
        &overview("d1", &[row("a"), row("b")]),
    );
    bench.answers(&old, &plain_policies());
    assert_eq!(bench.page().policies, Part::Reading);
}

#[test]
fn an_older_answer_about_the_settings_never_replaces_a_newer_one() {
    let mut bench = Bench::new(1);
    bench.opens(0, "a");
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let old = bench.take("policies.list");
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let blocked = policies(&[policy("send", Some("block"), "block", &[])], &[]);
    bench.hears("policies.list", &blocked);
    bench.answers(&old, &plain_policies());
    assert_eq!(bench.setting("send").now, SettingNow::Is(Effect::Block));
}

#[test]
fn a_notice_reads_the_list_and_the_page_only_when_its_row_is_another_one() {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    let watch = watch_id(&bench);
    // The list that is there already.
    bench.does(Event::Notice(watch, b"{\"digest\":\"d1\"}"));
    assert_eq!(bench.asked(), [""; 0]);
    // Something of another connection.
    bench.does(Event::Notice(watch, b"{\"digest\":\"d2\"}"));
    bench.hears(
        "connections.overview",
        &overview("d2", &[row("a"), row("b")]),
    );
    assert_eq!(bench.asked(), [""; 0]);
    // Something of this one.
    bench.does(Event::Notice(watch, b"{\"digest\":\"d3\"}"));
    let changed = with(row("a"), json!({"state": "degraded"}));
    bench.hears("connections.overview", &overview("d3", &[changed]));
    assert_eq!(bench.asked(), ["policies.list", "audit.list"]);
    assert_eq!(watches(&bench).len(), 1, "the same one goes on");
}

/// The answer under way can be from before the change, so one more reading follows, and not one for each notice.
#[test]
fn notices_during_a_reading_cause_one_more() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let watch = watch_id(&bench);
    for digest in ["d2", "d3", "d4"] {
        let body = json!({ "digest": digest }).to_string();
        bench.does(Event::Notice(watch, body.as_bytes()));
    }
    assert_eq!(bench.asked(), ["connections.overview"]);
    bench.hears("connections.overview", &overview("d2", &[row("a")]));
    assert_eq!(bench.asked(), ["connections.overview"]);
    bench.hears("connections.overview", &overview("d4", &[]));
    assert_eq!(bench.asked(), [""; 0]);
}

#[test]
fn a_computer_without_a_watch_is_only_read() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let watch = watch_id(&bench);
    bench.does(Event::WatchEnded(watch, WatchEnd::Refused));
    bench.orders.clear();
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d2", &[row("a")]));
    assert_eq!(bench.orders, []);
    // After an update it may have one.
    bench.does(Event::NewSession(key(0)));
    bench.hears("connections.overview", &overview("d2", &[row("a")]));
    assert_eq!(watches(&bench).len(), 1);
}

#[test]
fn a_watch_that_ends_by_itself_is_opened_anew_once() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[]));
    bench.does(Event::WatchEnded(watch_id(&bench), WatchEnd::Lost));
    // It begins with a list that is read now.
    bench.hears("connections.overview", &overview("d2", &[]));
    assert_eq!(watches(&bench).len(), 2);
    bench.does(Event::WatchEnded(watch_id(&bench), WatchEnd::Lost));
    assert_eq!(
        bench.asked(),
        [""; 0],
        "a service that ends each one isn't asked for ever"
    );
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d2", &[]));
    assert_eq!(watches(&bench).len(), 3);
}

/// From the list to a page, only the computer of that page is still watched.
#[test]
fn a_page_watches_its_own_computer_only() {
    let mut bench = Bench::new(2);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    assert_eq!(watches(&bench).len(), 2);
    bench.orders.clear();
    bench.opens(1, "a");
    let closed = |order: &&Order| matches!(order, Order::Unwatch(_));
    assert_eq!(bench.orders.iter().filter(closed).count(), 1);
    assert_eq!(watches(&bench).len(), 0);
}

#[test]
fn a_list_without_a_digest_is_not_watched() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &json!({"connections": []}));
    assert_eq!(bench.orders, []);
}
