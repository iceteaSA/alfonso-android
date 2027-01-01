//! Which vault the page lives from.

use crate::support::*;

const EVERYWHERE: &str = r#"{"home": true, "home_member_id": null, "mode": "fleet"}"#;

/// What each computer says, or that it says nothing. `keeps` and `points` are for the older ones.
fn keeps() -> String {
    json!({"home": true, "home_member_id": null}).to_string()
}

fn points(to: &str) -> String {
    json!({"home": false, "home_member_id": to}).to_string()
}

fn asked(says: &[Option<String>]) -> (Secrets, Kept) {
    let mut all = paired(says.len());
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        let index = (0..3).find(|index| key(*index) == call.computer).unwrap();
        match &says[index] {
            Some(says) => ends(&mut all, &call, says.as_bytes()),
            None => drop(all.ended(call.id, End::NotSent, clocks(NOW))),
        }
    }
    let kept = all.page(NOW).kept;
    (all, kept)
}

fn keeper(index: usize, everywhere: bool) -> Kept {
    Kept::At {
        computer: at(index),
        everywhere,
    }
}

fn lines(says: &[Says]) -> Kept {
    let line = |(index, says): (usize, &Says)| Line {
        computer: at(index),
        says: says.clone(),
    };
    Kept::NoAgreement(says.iter().enumerate().map(line).collect())
}

#[test]
fn older_vaults_have_one_home_between_them() {
    let kept = |says: &[Option<String>]| asked(says).1;
    let (home, to_first) = (Some(keeps()), Some(points(&vault(0))));
    assert_eq!(kept(&[home.clone(), to_first.clone()]), keeper(0, false));
    // One that is off doesn't hide a home that has answered.
    assert_eq!(kept(&[home.clone(), None]), keeper(0, false));
    assert_eq!(
        kept(&[home.clone(), home.clone()]),
        lines(&[Says::Itself, Says::Itself])
    );
    let elsewhere = Some(points(&vault(2)));
    assert_eq!(
        kept(&[home.clone(), elsewhere.clone()]),
        lines(&[Says::Itself, Says::Unpaired])
    );
    assert_eq!(kept(&[None, to_first.clone()]), Kept::NotFound);
    // Everybody has answered, and nobody keeps them.
    assert_eq!(
        kept(&[to_first.clone(), to_first]),
        lines(&[Says::Other(at(0)), Says::Other(at(0))])
    );
}

#[test]
fn vaults_that_share_never_contradict_each_other() {
    let shared = Some(EVERYWHERE.to_owned());
    let kept = |says: &[Option<String>]| asked(says).1;
    assert_eq!(kept(&[shared.clone(), shared.clone()]), keeper(0, true));
    assert_eq!(kept(&[None, shared.clone()]), keeper(1, true));
    // An older one names one of those that share: that's as good as any.
    let to_first = Some(points(&vault(0)));
    assert_eq!(kept(&[shared.clone(), to_first.clone()]), keeper(0, true));
    // It names one that hasn't answered. It may well be one of them.
    assert_eq!(
        kept(&[None, shared.clone(), to_first.clone()]),
        keeper(1, true)
    );
    // That one answers, and it isn't.
    assert_eq!(
        kept(&[Some(keeps()), shared.clone(), to_first]),
        lines(&[Says::Itself, Says::Everywhere, Says::Other(at(0))])
    );
    let nobody = Some(points("fed-computer:0123456789abcdef0123456789abcdef"));
    assert_eq!(
        kept(&[shared, nobody]),
        lines(&[Says::Everywhere, Says::Unpaired])
    );
}

#[test]
fn a_way_to_keep_secrets_of_tomorrow_is_never_taken_for_one_of_today() {
    let tomorrow = json!({"home": true, "home_member_id": null, "mode": "cloud"}).to_string();
    let (all, kept) = asked(&[Some(EVERYWHERE.to_owned())]);
    assert_eq!(kept, keeper(0, true));
    drop(all);
    let mut all = paired(1);
    all.open(NOW);
    let call = only_call(&all.orders(), "secret.home");
    assert!(
        all.ended(call.id, End::Answer(tomorrow.as_bytes()), clocks(NOW))
            .is_some()
    );
    assert_eq!(all.page(NOW).kept, Kept::NotFound);

    let mut all = opened(1, &github(&[], &[]));
    all.open(NOW);
    let call = only_call(&all.orders(), "secret.list");
    for body in [
        json!({"mode": "cloud", "secrets": []}),
        json!({"mode": null, "secrets": []}),
    ] {
        let _ = all.ended(call.id, End::Answer(&answer(body)), clocks(NOW));
        assert_eq!(all.page(NOW).trouble, Some(ListTrouble::Unreadable));
        // The last list stays.
        assert_eq!(shown(&all).cards.len(), 1);
    }
}

#[test]
fn nobody_keeps_secrets() {
    let mut all = Secrets::new();
    all.set_computers(
        vec![Computer {
            keeps_secrets: Some(false),
            ..computer(0)
        }],
        NOW,
    );
    all.open(NOW);
    assert_eq!(all.orders(), []);
    let page = all.page(NOW);
    assert_eq!((page.kept, page.can_add), (Kept::Nowhere, false));
}

/// The page takes another vault when its own doesn't answer any more, and every sheet from the list of the old one ends.
#[test]
fn the_page_goes_over_and_its_sheets_end() {
    let own = [grant('a', "live")];
    let mut all = opened(2, &github(&own, &[]));
    let row = only_row(&all).key;
    all.press_revoke(&row, NOW).unwrap();
    let Some(Sheet::Revoke(question)) = all.sheet() else {
        panic!("a question");
    };
    all.open(NOW);
    let orders = all.orders();
    let list = the_list_of_the_page(&all, &orders);
    assert_eq!(list.computer, key(0));
    all.ended(list.id, End::NotKnown, clocks(NOW));
    assert_eq!(all.page(NOW).kept, keeper(1, true));
    assert_eq!(all.page(NOW).list, None);
    assert_eq!(all.sheet(), None);
    all.confirm(question.id);
    let orders = all.orders();
    assert_eq!(calls(&orders, "secret.revoke_grant"), []);
    let list = only_call(&orders, "secret.list");
    assert_eq!(list.computer, key(1));
    ends(&mut all, &list, &github(&own, &[]));
    // It stays with the new one, also when the first one is there again.
    looks_again(&mut all, &github(&own, &[]));
    assert_eq!(all.page(NOW).kept, keeper(1, true));

    // The next start of the app begins with it, too, and waits for its answer.
    let mut memory = None;
    let mut all = opened(2, &github(&own, &[]));
    all.open(NOW);
    let orders = all.orders();
    let list = the_list_of_the_page(&all, &orders);
    all.ended(list.id, End::NotKnown, clocks(NOW));
    for order in all.orders() {
        if let Order::Remember(bytes) = order {
            memory = Some(bytes);
        }
    }
    let mut all = Secrets::new();
    all.set_computers(vec![computer(0), computer(1)], NOW);
    all.restore(memory.as_deref());
    all.session(&key(0), true, NOW);
    all.session(&key(1), true, NOW);
    all.open(NOW);
    let homes = calls(&all.orders(), "secret.home");
    ends(&mut all, &homes[0], &shared_home());
    assert_eq!(all.page(NOW).kept, Kept::NotFound);
    ends(&mut all, &homes[1], &shared_home());
    assert_eq!(all.page(NOW).kept, keeper(1, true));
}

/// With one vault alone, its list stays on the page when it stops answering.
#[test]
fn a_list_stays_when_nobody_answers() {
    let mut all = opened(1, &github(&[], &[]));
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        all.ended(call.id, End::NotKnown, clocks(NOW));
    }
    let page = all.page(NOW);
    assert_eq!(page.kept, keeper(0, true));
    assert_eq!(page.list.unwrap().cards.len(), 1);
    assert_eq!(page.silent, [at(0)]);
}

/// The page has to name it as one that couldn't be asked, or nobody would know why there's no list. In the next session it's asked again.
#[test]
fn a_computer_that_cannot_tell_is_named_and_asked_again() {
    let mut all = paired(1);
    all.open(NOW);
    let call = only_call(&all.orders(), "secret.home");
    all.ended(call.id, End::Refused("busy"), clocks(NOW));
    let page = all.page(NOW);
    assert_eq!((page.kept, page.silent), (Kept::NotFound, vec![at(0)]));
    all.session(&key(0), false, NOW);
    all.session(&key(0), true, NOW);
    let call = only_call(&all.orders(), "secret.home");
    ends(&mut all, &call, &shared_home());
    let page = all.page(NOW);
    assert_eq!((page.kept, page.silent), (keeper(0, true), vec![]));
}

/// The keys are told once more, and then the call goes again, once.
#[test]
fn a_vault_that_does_not_know_the_phone_is_told_its_keys_once() {
    let mut all = paired(1);
    all.open(NOW);
    let call = only_call(&all.orders(), "secret.home");
    ends(&mut all, &call, &shared_home());
    let list = only_call(&all.orders(), "secret.list");
    ends(&mut all, &list, &refusal("phone_not_registered"));
    assert_eq!(all.orders(), [Order::Register(key(0))]);
    assert!(all.page(NOW).is_reading);
    all.registered(&key(0), Ok(()), clocks(NOW));
    let again = only_call(&all.orders(), "secret.list");
    ends(&mut all, &again, &refusal("phone_not_registered"));
    assert_eq!(all.orders(), []);
    assert_eq!(
        all.page(NOW).trouble,
        Some(ListTrouble::Refused(Why::NotRegistered))
    );
}

/// A vault with other keys of this phone still shows its list, and nothing on the page offers a change.
#[test]
fn a_page_that_can_only_be_read_offers_nothing() {
    let mut all = opened(1, &github(&[grant('a', "live")], &[]));
    all.registered(&key(0), Err(Some("phone_key_conflict")), clocks(NOW));
    let page = all.page(NOW);
    assert_eq!(page.no_changes, Some(NoChanges::OtherKeys));
    assert!(!page.can_add);
    assert!(!only_row(&all).can_revoke);
    let card = card(&all, "github");
    assert_eq!(
        card.delete,
        Delete::NotNow(ChangeBlocked::NoChanges(NoChanges::OtherKeys))
    );
    assert_eq!(
        card.keeping.works,
        Err(ChangeBlocked::NoChanges(NoChanges::OtherKeys))
    );
    assert_eq!(all.press_delete(&card.key), None);
    assert_eq!(all.press_revoke(&only_row(&all).key, NOW), None);
    assert_eq!(all.open_form(), None);
}
