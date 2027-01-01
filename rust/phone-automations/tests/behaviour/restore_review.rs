use super::support::*;

fn held(id: &str, review_id: &str) -> Value {
    with(
        paused(id),
        json!({"restore": {"run": "spring-copy", "review_id": review_id, "would_resume": true}}),
    )
}

#[test]
fn overview_keeps_only_held_rows_for_the_review_on_one_computer() {
    let mut phone = Phone::with_offers(&[
        Offers {
            overview_watch: false,
            ..everything()
        },
        everything(),
    ]);
    phone.reads(
        0,
        &[
            held("zed", "first"),
            paused("ordinary"),
            held("same", "first"),
        ],
    );
    phone.is_told(1, &snapshot("other", &[paused("same")]));

    let held_key = key(0, "same");
    let restore = phone.all.restore_row(&held_key).unwrap();
    assert!(restore.restore_pending && restore.would_resume);
    assert_eq!(restore.run.as_deref(), Some("spring-copy"));
    assert_eq!(restore.review_id.as_deref(), Some("first"));
    assert_eq!(phone.all.restore_row(&key(0, "ordinary")), None);
    assert_eq!(phone.all.restore_row(&key(1, "same")), None);
    assert!(!phone.card(0, "same").offer.resume);
    assert!(phone.card(0, "same").offer.uninstall);
    assert!(phone.card(0, "ordinary").offer.resume);

    let card = phone.card(0, "same");
    assert!(phone.all.open(&key(1, "same")));
    phone.looks(search("no matching name", Filter::default()));
    let rows = phone.all.restore_rows(&computer(0));
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        (held_key, (*card).clone(), restore_row(&phone, 0, "same"))
    );
    assert_eq!(rows[1].0, key(0, "zed"));
    assert!(phone.all.restore_rows(&computer(1)).is_empty());
}

#[test]
fn what_waits_for_the_review_is_named_whatever_is_looked_at() {
    let mut phone = Phone::new(2);
    phone.is_told(0, &snapshot("one", &[held("a", "first"), paused("b")]));
    phone.is_told(1, &snapshot("other", &[paused("a")]));
    phone.looks(search("no matching name", Filter::default()));
    let held = phone.all.held_for_review();
    let [(key_of_it, row)] = &held[..] else {
        panic!("one: {held:?}")
    };
    assert_eq!(*key_of_it, key(0, "a"));
    assert_eq!(row.review_id.as_deref(), Some("first"));
}

fn restore_row(phone: &Phone, on: usize, id: &str) -> automation_review::Row {
    phone.all.restore_row(&key(on, id)).unwrap().clone()
}

#[test]
fn watch_holds_cancel_queued_resume_even_when_a_later_revision_lifts_the_hold() {
    let mut phone = Phone::new(2);
    phone.is_told(0, &snapshot("one", &[paused("same")]));
    phone.is_told(1, &snapshot("other", &[paused("same")]));
    let queued = phone.taps(0, "same", Action::Resume).unwrap();
    let other = phone.taps(1, "same", Action::Resume).unwrap();
    assert!(phone.all.may_dispatch(queued.id));

    phone.is_told(0, &changes("one", "two", &[held("same", "first")], &[]));
    assert!(!phone.all.may_dispatch(queued.id));
    assert!(phone.all.may_dispatch(other.id));
    phone.is_told(0, &changes("two", "three", &[held("same", "second")], &[]));
    assert_eq!(
        restore_row(&phone, 0, "same").review_id.as_deref(),
        Some("second")
    );
    assert!(!phone.all.restore_rows(&computer(0))[0].1.offer.resume);

    phone.is_told(0, &changes("three", "four", &[paused("same")], &[]));
    assert_eq!(phone.all.restore_row(&key(0, "same")), None);
    assert!(!phone.all.may_dispatch(queued.id));
    phone.ends(&queued, End::NotSent);
    let fresh = phone.taps(0, "same", Action::Resume).unwrap();
    assert!(phone.all.may_dispatch(fresh.id));
}

#[test]
fn a_held_snapshot_rejects_stale_resume_even_across_session_loss() {
    let mut phone = Phone::new(1);
    let old = phone.watch(0);
    phone.is_told(0, &snapshot("one", &[paused("lift")]));
    assert!(phone.card(0, "lift").offer.resume);
    let held = without(held("lift", "first"), "allowed_actions");
    phone.is_told(0, &snapshot("two", &[held]));
    assert!(!phone.card(0, "lift").offer.resume);
    assert!(phone.taps(0, "lift", Action::Resume).is_none());

    phone.is_away(0, Reach::Connecting);
    assert!(restore_row(&phone, 0, "lift").restore_pending);
    assert!(phone.taps(0, "lift", Action::Resume).is_none());
    assert_eq!(
        phone
            .all
            .told(old, &snapshot("late", &[paused("lift")]), phone.now),
        None
    );
    assert!(phone.all.restore_row(&key(0, "lift")).is_some());

    phone.is_there(0, 2, everything());
    phone.goes_on();
    phone.is_told(0, &snapshot("new-session", &[paused("lift")]));
    assert!(phone.all.restore_row(&key(0, "lift")).is_none());
    let call = phone.taps(0, "lift", Action::Resume).unwrap();
    assert!(phone.all.may_dispatch(call.id));
}

#[test]
fn removing_rows_cancels_queued_resume_but_not_queued_pause() {
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("one", &[paused("lift"), flow("scan")]));
    let resume = phone.taps(0, "lift", Action::Resume).unwrap();
    let pause = phone.taps(0, "scan", Action::Pause).unwrap();
    phone.is_told(0, &changes("one", "two", &[], &["lift", "scan"]));
    assert!(!phone.all.may_dispatch(resume.id));
    assert!(phone.all.may_dispatch(pause.id));
}

#[test]
fn refreshing_a_watched_overview_replaces_only_its_watch_and_ignores_old_frames() {
    let mut phone = Phone::new(2);
    let old = phone.watch(0);
    let other = phone.watch(1);
    phone.is_told(0, &snapshot("one", &[held("lift", "first")]));

    phone.all.refresh_overview(&computer(0));
    phone.goes_on();
    assert_ne!(phone.watch(0), old);
    assert_eq!(phone.watch(1), other);
    assert!(phone.all.restore_row(&key(0, "lift")).is_some());
    assert_eq!(
        phone
            .all
            .told(old, &snapshot("late", &[paused("lift")]), phone.now),
        None
    );
    assert!(phone.all.restore_row(&key(0, "lift")).is_some());
    phone.is_told(0, &snapshot("fresh", &[paused("lift")]));
    assert!(phone.all.restore_row(&key(0, "lift")).is_none());
}

#[test]
fn refreshing_a_polled_overview_ignores_the_previous_read() {
    let mut phone = Phone::with_offers(&[Offers {
        overview_watch: false,
        ..everything()
    }]);
    phone.reads(0, &[held("lift", "first")]);
    phone.waits(30 * SECOND);
    let old = phone.takes(0, "flow.overview", "{}");

    phone.all.refresh_overview(&computer(0));
    phone.goes_on();
    let fresh = phone.takes(0, "flow.overview", "{}");
    assert_ne!(old.id, fresh.id);
    assert_eq!(
        phone.hears(old, Came::Answer(&bytes(&list(&[paused("lift")])))),
        None
    );
    assert_eq!(
        restore_row(&phone, 0, "lift").review_id.as_deref(),
        Some("first")
    );
    assert_eq!(
        phone.hears(fresh, Came::Answer(&bytes(&list(&[paused("lift")])))),
        None
    );
    assert!(phone.all.restore_row(&key(0, "lift")).is_none());
}
