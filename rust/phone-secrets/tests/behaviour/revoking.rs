//! "Revoke": once, only what stood on the screen, and "removed" only on the word of a computer.

use crate::support::*;

fn question(all: &Secrets) -> RevokeQuestion {
    match all.sheet() {
        Some(Sheet::Revoke(question)) => question,
        other => panic!("no question: {other:?}"),
    }
}

/// The tap, the yes, and the call that goes out.
fn revokes(all: &mut Secrets) -> Call {
    let sheet = all
        .press_revoke(&only_row(all).key, NOW)
        .expect("it's offered");
    all.confirm(sheet);
    assert_eq!(only_row(all).state, RowState::Revoking);
    only_call(&all.orders(), "secret.revoke_grant")
}

fn revoked() -> Vec<u8> {
    answer(json!({"outcome": "revoked"}))
}

#[test]
fn a_permission_of_this_vault_goes_with_the_next_list() {
    let body = github(&[grant('a', "live")], &[]);
    let mut all = opened(1, &body);
    all.press_revoke(&only_row(&all).key, NOW).unwrap();
    assert!(question(&all).is_here);
    assert_eq!(question(&all).computer, Some(at(0)));
    // A list that was asked for before the answer knows nothing of it.
    all.open(NOW);
    let early = only_call(&all.orders(), "secret.list");
    let call = revokes(&mut all);
    assert_eq!(params(&call), json!({"grant_id": "a".repeat(32)}));
    ends(&mut all, &call, &revoked());
    assert_eq!(only_row(&all).state, RowState::Removing);
    assert!(!only_row(&all).can_revoke);
    ends(&mut all, &early, &body);
    assert_eq!(only_row(&all).state, RowState::Removing);
    has_list(&mut all, &github(&[], &[]));
    assert!(rows(&all, NOW).is_empty());
}

#[test]
fn if_it_is_still_there_afterwards_it_is_allowed() {
    let body = github(&[grant('a', "live")], &[]);
    let mut all = opened(1, &body);
    let call = revokes(&mut all);
    ends(&mut all, &call, &revoked());
    has_list(&mut all, &body);
    assert_eq!(only_row(&all).state, RowState::Active);
    assert!(only_row(&all).can_revoke);
}

/// An older vault goes on calling it live. The phone remembers what it has done, also over a new start.
#[test]
fn one_on_another_computer_is_remembered_until_that_has_heard_of_it() {
    let body = |state: &str| github(&[], &[(1, vec![grant('b', state)])]);
    let mut all = opened(2, &body("live"));
    all.press_revoke(&only_row(&all).key, NOW).unwrap();
    assert_eq!(
        (question(&all).computer, question(&all).is_here),
        (Some(at(1)), false)
    );
    let call = revokes(&mut all);
    assert_eq!(call.computer, key(0));
    ends(&mut all, &call, &revoked());
    let orders = all.orders();
    let memory = orders.iter().find_map(|order| match order {
        Order::Remember(bytes) => Some(bytes.clone()),
        _ => None,
    });
    let memory = memory.expect("it's written down");
    assert!(!String::from_utf8_lossy(&memory).contains("github"));
    ends(&mut all, &only_call(&orders, "secret.list"), &body("live"));
    assert_eq!(only_row(&all).state, RowState::Removing);

    let mut all = Secrets::new();
    all.set_computers(vec![computer(0), computer(1)], NOW);
    all.restore(Some(&memory));
    all.session(&key(0), true, NOW);
    all.open(NOW);
    let _ = calls(&all.orders(), "secret.home")
        .iter()
        .map(|call| ends(&mut all, call, &shared_home()))
        .count();
    has_list(&mut all, &body("unconfirmed"));
    assert_eq!(only_row(&all).state, RowState::Removing);
    assert_eq!(all.page(NOW).changes_at, Some(NOW + 10 * MINUTE));
    let row = &rows(&all, NOW + 10 * MINUTE)[0];
    assert_eq!(
        (&row.state, row.can_revoke),
        (&RowState::RemovalNotConfirmed, true)
    );

    // A second one is the same as the first to the vault, and even its failure doesn't undo the first.
    let sheet = all.press_revoke(&row.key, NOW + 10 * MINUTE).unwrap();
    all.confirm(sheet);
    let call = only_call(&all.orders(), "secret.revoke_grant");
    all.ended(call.id, End::NotSent, clocks(NOW + 10 * MINUTE));
    assert_eq!(only_row(&all).state, RowState::Removing);

    looks_again(&mut all, &body("removed"));
    assert_eq!(only_row(&all).state, RowState::Removed);
    assert!(!only_row(&all).can_revoke);
    looks_again(&mut all, &body("live"));
    assert_eq!(only_row(&all).state, RowState::Active, "it was given again");
}

#[test]
fn a_newer_vault_says_it_itself_and_then_only_that_counts() {
    let removing = with(grant('b', "live"), json!({"removing": true}));
    let mut all = opened(2, &github(&[], &[(1, vec![grant('b', "live")])]));
    let call = revokes(&mut all);
    ends(&mut all, &call, &revoked());
    has_list(&mut all, &github(&[], &[(1, vec![removing])]));
    assert_eq!(only_row(&all).state, RowState::Removing);
    let row = &rows(&all, NOW + DAY)[0];
    assert_eq!((&row.state, row.can_revoke), (&RowState::Removing, false));
    // The computer has given up on the removal. Nothing that the phone remembers speaks against it.
    looks_again(&mut all, &github(&[], &[(1, vec![grant('b', "live")])]));
    assert_eq!(only_row(&all).state, RowState::Active);
}

#[test]
fn another_version_of_it_is_another_permission() {
    let new = with(grant('b', "live"), json!({"record_digest": "e".repeat(64)}));
    let mut all = opened(2, &github(&[], &[(1, vec![grant('b', "live")])]));
    let call = revokes(&mut all);
    ends(&mut all, &call, &revoked());
    has_list(&mut all, &github(&[], &[(1, vec![new.clone()])]));
    assert_eq!(only_row(&all).state, RowState::Active);

    // With both there, one tap ends both, and the question says so.
    looks_again(
        &mut all,
        &github(&[], &[(1, vec![grant('b', "held"), new])]),
    );
    let row = rows(&all, NOW)[0].key.clone();
    let sheet = all.press_revoke(&row, NOW).unwrap();
    assert_eq!(question(&all).versions, 2);
    all.confirm(sheet);
    assert!(
        rows(&all, NOW)
            .iter()
            .all(|row| row.state == RowState::Revoking)
    );
}

#[test]
fn a_question_about_something_that_has_changed_is_another_question() {
    let mut all = opened(1, &github(&[grant('a', "live")], &[]));
    let sheet = all.press_revoke(&only_row(&all).key, NOW).unwrap();
    // It was used meanwhile, and that changes nothing.
    let used = with(grant('a', "live"), json!({"last_use_ms": NOW}));
    looks_again(&mut all, &github(&[used], &[]));
    assert_eq!(question(&all).id, sheet);
    let longer = with(
        grant('a', "live"),
        json!({"holder": {"kind": "agent", "agent_id": "ada", "workers": true}}),
    );
    looks_again(&mut all, &github(&[longer], &[]));
    assert_ne!(question(&all).id, sheet);
    all.confirm(sheet);
    assert_eq!(all.orders(), []);
    looks_again(&mut all, &github(&[], &[]));
    assert_eq!(all.sheet(), None);
}

#[test]
fn what_came_of_it_is_never_more_than_is_known() {
    let body = github(&[grant('a', "live")], &[]);
    let after = |end: End<'_>| {
        let mut all = opened(1, &body);
        let call = revokes(&mut all);
        all.ended(call.id, end, clocks(NOW));
        all
    };
    let mut all = after(End::NotKnown);
    assert_eq!(only_row(&all).state, RowState::NotKnown);
    assert!(only_row(&all).can_revoke);
    assert_eq!(
        calls(&all.orders(), "secret.revoke_grant"),
        [],
        "it goes out once"
    );
    let all = after(End::NotSent);
    assert_eq!(only_row(&all).state, RowState::NotRevoked(Why::NotReached));
    let mut all = after(End::NotStored);
    assert_eq!(only_row(&all).state, RowState::NotRevoked(Why::NotWritten));
    let is_a_call = |order: &Order| matches!(order, Order::Ask(_) | Order::Change(_));
    assert!(
        !all.orders().iter().any(is_a_call),
        "no computer has heard of it, so none is asked"
    );
    let all = after(End::Answer(&refusal("store_error")));
    assert_eq!(only_row(&all).state, RowState::NotRevoked(Why::NotNow));
    let all = after(End::Answer(&answer(json!({"outcome": "of tomorrow"}))));
    assert_eq!(only_row(&all).state, RowState::NotKnown);
    let all = after(End::Answer(&answer(json!({"outcome": "not_found"}))));
    assert_eq!(ended(&all), [Ended::RevokedBefore]);
}
