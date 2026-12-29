//! From the tap on "Revoke" to what became of it.

use std::sync::Arc;

use crate::support::*;

const LIST: &str = "v1";

/// Answers each reading with "nothing has changed".
fn answer_all(all: &mut Permissions, asks: &[Ask]) {
    for ask in asks {
        assert!(
            ask.params.contains(r#""since_version":"v1""#),
            "{}",
            ask.params
        );
        let _ = all.heard(ask.id, Came::Answer(&unchanged(LIST)), NOW);
    }
}

fn press(all: &mut Permissions) -> Question {
    let asks = all.press(&only(all).key);
    assert!(!asks.is_empty());
    assert_eq!(all.asking(), Some(&Asking::Reading));
    answer_all(all, &asks);
    question(all)
}

/// The only row of one computer is revoked, and the call is on its way.
fn sent(all: &mut Permissions) -> Call {
    let asked = press(all);
    let mut calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls.len(), 1);
    assert_eq!(
        states(&only(all)),
        [PlaceState::Revoking {
            asks_the_person: false
        }]
    );
    assert_eq!(only(all).offer, Offer::Nothing);
    calls.remove(0)
}

fn outcome(outcome: Value) -> Vec<u8> {
    outcome.to_string().into_bytes()
}

fn everywhere(all: &mut Permissions, asked: &Question) -> Vec<Call> {
    assert_eq!(asked.choices[0], Choice::Everywhere);
    all.confirm(asked.id, &Choice::Everywhere)
}

fn on_two() -> Permissions {
    on(2, &["applied", "applied"])
}

/// The first computers are paired, and each of them says that it's allowed on so many.
fn on(paired_ones: usize, states: &[&str]) -> Permissions {
    let mut all = paired(paired_ones);
    for computer in 0..paired_ones {
        let list = vault(LIST, &[shared("a", states)]);
        hears(&mut all, computer, &list, NOW);
    }
    all
}

fn names(computers: &[Arc<ComputerName>]) -> Vec<&str> {
    computers.iter().map(|one| &*one.name).collect()
}

#[test]
fn the_question_says_what_ends() {
    let mut all = one_with(&[row("a")]);
    let asked = press(&mut all);
    assert_eq!(asked.subject.as_str(), "key a");
    assert_eq!(asked.sentence.unwrap().as_str(), "use a for the weather");
    assert_eq!(
        (asked.holder, asked.holder_name.as_deref()),
        (HolderKey::Fonso("ada".into()), Some("Ada"))
    );
    assert!(asked.asks_again);
    assert!(matches!(&asked.choices[..], [Choice::Only(studio)] if *studio.name == *"studio"));
    all.dismiss();
    assert_eq!(all.asking(), None);
    assert_eq!(states(&only(&all)), [PlaceState::Allowed]);
    assert!(
        all.confirm(asked.id, &asked.choices[0]).is_empty(),
        "nothing is asked any more"
    );
}

#[test]
fn only_a_fonso_asks_again() {
    for (holder, asks_again) in [
        (
            json!({"kind": "agent", "agent_id": "ada", "workers": true}),
            true,
        ),
        (json!({"kind": "worker", "agent_id": "ada"}), true),
        (json!({"kind": "module", "module_id": "broca"}), false),
        (json!({"kind": "enrolled", "name": "opencode"}), false),
        (json!({"kind": "flow", "flow_id": "f"}), false),
        (json!({"kind": "project", "project_root": "/a"}), false),
        (json!({"kind": "tomorrow"}), false),
    ] {
        let mut all = one_with(&[held_by("a", holder.clone())]);
        assert_eq!(press(&mut all).asks_again, asks_again, "{holder}");
    }
}

#[test]
fn the_parameters_are_those_of_the_contract() {
    let mut all = one_with(&[row("a \"quoted\"")]);
    assert_eq!(
        sent(&mut all).params,
        r#"{"module":"vault","id":"a \"quoted\""}"#
    );

    let mut all = one_with(&[shared("a", &["applied"])]);
    let grant = "1".repeat(32);
    let expected = format!(
        r#"{{"targets":[{{"module":"vault","id":"a","row_key":"agent:ada|a|*","grant_id":"{grant}"}}],"scope":"this_computer"}}"#
    );
    assert_eq!(sent(&mut all).params, expected);

    let mut all = on_two();
    let asked = press(&mut all);
    let calls = everywhere(&mut all, &asked);
    assert_eq!(
        calls
            .iter()
            .map(|call| call.computer.clone())
            .collect::<Vec<_>>(),
        [key(0), key(1)]
    );
    assert!(
        calls.iter().all(|call| call.params == expected),
        "each one ends it only at itself"
    );
}

#[test]
fn what_was_read_a_moment_ago_decides_whether_there_is_a_question() {
    let mut all = one_with(&[row("a"), row("b")]);
    let key = all_rows(&all)[0].key.clone();
    let asks = all.press(&key);
    let _ = all.heard(asks[0].id, Came::Answer(&vault("v2", &[row("b")])), NOW);
    assert_eq!(all.asking(), Some(&Asking::Over));

    let mut all = one_with(&[row("a")]);
    let asks = all.press(&key);
    let off = json!({"module": "vault", "status": "unreachable"});
    let _ = all.heard(asks[0].id, Came::Answer(&answer("v2", &[off])), NOW);
    let Some(Asking::CantRead { computer, module }) = all.asking() else {
        panic!("{:?}", all.asking());
    };
    assert_eq!(
        (&*computer.name, &*module.name),
        ("studio", "Credential Vault")
    );

    // Somebody else has revoked it already. The row says it, and there's nothing to ask.
    let mut all = one_with(&[row("a")]);
    let asks = all.press(&key);
    let pending = with(row("a"), json!({"revoke_pending": {"requested_at_ms": 7}}));
    let _ = all.heard(asks[0].id, Came::Answer(&vault("v2", &[pending])), NOW);
    assert_eq!(all.asking(), None);
    assert_eq!(
        states(&only(&all)),
        [PlaceState::Pending {
            since: Some(7),
            message: None
        }]
    );
    assert!(all.press(&key).is_empty());
    assert!(all.press(&"no such row".into()).is_empty());
}

/// A list that was asked for before the tap doesn't count.
#[test]
fn an_older_reading_does_not_open_the_question() {
    let mut all = one_with(&[row("a")]);
    let old = all.ask(&key(0)).unwrap();
    let asks = all.press(&only(&all).key);
    let _ = all.heard(old.id, Came::Answer(&unchanged(LIST)), NOW);
    assert_eq!(all.asking(), Some(&Asking::Reading));
    answer_all(&mut all, &asks);
    question(&all);
}

#[test]
fn a_question_whose_words_change_is_another_one() {
    let mut all = one_with(&[row("a"), row("b")]);
    let key = all_rows(&all)[0].key.clone();
    let asks = all.press(&key);
    answer_all(&mut all, &asks);
    let first = question(&all);
    // What isn't about this row changes nothing, not even the number of the holder's permissions.
    hears(&mut all, 0, &vault("v2", &[row("a")]), NOW);
    assert_eq!(question(&all), first);
    let broader = with(row("a"), json!({"scope_label": "use it for everything"}));
    hears(&mut all, 0, &vault("v3", &[broader]), NOW);
    let second = question(&all);
    assert_eq!(
        second.sentence.as_ref().unwrap().as_str(),
        "use it for everything"
    );
    assert!(
        all.confirm(first.id, &first.choices[0]).is_empty(),
        "that isn't what stands there now"
    );
    assert_eq!(all.confirm(second.id, &second.choices[0]).len(), 1);
    assert!(
        all.confirm(second.id, &second.choices[0]).is_empty(),
        "one yes sends it once"
    );
}

#[test]
fn a_new_grant_under_the_same_words_is_another_question() {
    let mut all = one_with(&[shared("a", &["applied"])]);
    let first = press(&mut all);
    let newer = with(
        shared("a", &["applied"]),
        json!({"fleet": fleet('2', "agent:ada|a|*", &["applied"])}),
    );
    hears(&mut all, 0, &vault("v2", &[newer]), NOW);
    let second = question(&all);
    assert_ne!(first.id, second.id);
    let calls = all.confirm(second.id, &second.choices[0]);
    assert!(calls[0].params.contains(&"2".repeat(32)));
}

#[test]
fn each_outcome_has_its_state() {
    let refused = |code: &str| json!({"outcome": "refused", "code": code});
    let not_revoked = PlaceState::NotRevoked;
    for (body, state) in [
        (
            json!({"outcome": "revoked"}),
            PlaceState::Revoked { stopping: false },
        ),
        (
            json!({"outcome": "already_gone", "message": "ignored"}),
            PlaceState::Revoked { stopping: false },
        ),
        (
            json!({"outcome": "stopping"}),
            PlaceState::Revoked { stopping: true },
        ),
        (
            json!({"outcome": "pending"}),
            PlaceState::Pending {
                since: None,
                message: None,
            },
        ),
        (
            json!({"outcome": "module_unreachable"}),
            PlaceState::NotKnown,
        ),
        (
            json!({"outcome": "a word of tomorrow"}),
            PlaceState::NotKnown,
        ),
        (json!({}), PlaceState::NotKnown),
        (json!([]), PlaceState::NotKnown),
        (json!({"results": []}), PlaceState::NotKnown),
        (
            json!({"results": [{"module": "vault", "id": "another", "outcome": "revoked"}]}),
            PlaceState::NotKnown,
        ),
        (
            json!({"results": [{"module": "vault", "id": "a", "outcome": "revoked"}]}),
            PlaceState::Revoked { stopping: false },
        ),
        (
            refused("operator_confirmation_declined"),
            not_revoked(NotRevoked::NotVerified),
        ),
        (refused("row_changed"), not_revoked(NotRevoked::RowChanged)),
        (
            refused("permissions_unavailable"),
            not_revoked(NotRevoked::Unavailable),
        ),
        (
            refused("not_a_provider"),
            not_revoked(NotRevoked::Refused {
                code: Some("not_a_provider".into()),
            }),
        ),
        (
            refused("Ada's secret"),
            not_revoked(NotRevoked::Refused { code: None }),
        ),
    ] {
        let mut all = one_with(&[row("a")]);
        let call = sent(&mut all);
        let ended = all.ended(call.id, End::Answer(&outcome(body.clone())));
        let row = only(&all);
        assert_eq!(states(&row), std::slice::from_ref(&state), "{body}");
        assert_eq!(
            row.revoked,
            matches!(state, PlaceState::Revoked { .. }),
            "{body}"
        );
        // Every outcome is followed by a reading, and that one names no version.
        let ask = ended.ask.expect("the list decides");
        assert!(!ask.params.contains("since_version"), "{body}");
        let can_try_again = matches!(state, PlaceState::NotKnown | PlaceState::NotRevoked(_));
        assert_eq!(row.offer == Offer::Revoke, can_try_again, "{body}");
    }
}

#[test]
fn an_end_without_an_answer_has_its_state_too() {
    for (end, state, reads) in [
        (
            End::Refused("permissions_unavailable"),
            PlaceState::NotRevoked(NotRevoked::Unavailable),
            true,
        ),
        (End::NotSent, PlaceState::NotReached, false),
        (End::NotKnown, PlaceState::NotKnown, true),
    ] {
        let mut all = one_with(&[row("a")]);
        let call = sent(&mut all);
        assert_eq!(all.ended(call.id, end).ask.is_some(), reads);
        assert_eq!(states(&only(&all)), std::slice::from_ref(&state));
        assert_eq!(
            all.ended(call.id, End::Answer(b"{\"outcome\":\"pending\"}"))
                .ask
                .is_some(),
            state == PlaceState::NotKnown
        );
    }
}

/// After the end, the list with the row in it can still be the one from before.
#[test]
fn only_a_list_that_was_asked_for_later_ends_what_was_said() {
    let list = vault("v2", &[row("a")]);
    for said in ["revoked", "stopping", "pending", "module_unreachable"] {
        let mut all = one_with(&[row("a")]);
        let call = sent(&mut all);
        let before = all.ask(&key(0)).unwrap();
        let ask = all
            .ended(call.id, End::Answer(&outcome(json!({"outcome": said}))))
            .ask
            .unwrap();
        let state = states(&only(&all));
        let _ = all.heard(before.id, Came::Answer(&list), NOW);
        assert_eq!(states(&only(&all)), state, "{said}");
        // Until the right one has come, no version is named.
        let another = all.ask(&key(0)).unwrap();
        assert!(!another.params.contains("since_version"));
        let _ = all.heard(ask.id, Came::Answer(&list), NOW);
        // The row is still there, so it's allowed: it was given again, or the revoke has done nothing.
        let row = only(&all);
        assert_eq!(
            (states(&row), row.offer),
            (vec![PlaceState::Allowed], Offer::Revoke),
            "{said}"
        );
        assert!(
            all.ask(&key(0))
                .unwrap()
                .params
                .contains(r#""since_version":"v2""#)
        );
    }
}

#[test]
fn a_list_without_the_row_ends_it_whenever_it_was_asked_for() {
    for said in ["revoked", "pending", "module_unreachable"] {
        let mut all = one_with(&[row("a")]);
        let call = sent(&mut all);
        let before = all.ask(&key(0)).unwrap();
        let _ = all.ended(call.id, End::Answer(&outcome(json!({"outcome": said}))));
        let _ = all.heard(before.id, Came::Answer(&vault("v2", &[])), NOW);
        assert!(all_rows(&all).is_empty(), "{said}");
    }
}

#[test]
fn a_list_that_proves_nothing_leaves_what_was_said() {
    let part = json!({"module": "vault", "status": "ok", "grants": [], "incomplete": true});
    let mut all = one_with(&[row("a")]);
    let call = sent(&mut all);
    let ask = all
        .ended(
            call.id,
            End::Answer(&outcome(json!({"outcome": "revoked"}))),
        )
        .ask
        .unwrap();
    let _ = all.heard(
        ask.id,
        Came::Answer(&answer("v2", std::slice::from_ref(&part))),
        NOW,
    );
    let row_now = only(&all);
    assert!(row_now.revoked, "the computer's word counts");

    let mut all = one_with(&[row("a")]);
    let call = sent(&mut all);
    let ask = all.ended(call.id, End::NotKnown).ask.unwrap();
    let _ = all.heard(ask.id, Came::Answer(&answer("v2", &[part])), NOW);
    let row_now = only(&all);
    assert_eq!(states(&row_now), [PlaceState::NotKnown]);
    assert!(!row_now.revoked);
}

#[test]
fn a_kept_revoke_stays_with_its_sentence_until_the_list_has_no_mark_any_more() {
    let mut all = one_with(&[row("a")]);
    let call = sent(&mut all);
    let body = outcome(
        json!({"outcome": "pending", "message": "Mail that is on its way still goes out."}),
    );
    let ask = all.ended(call.id, End::Answer(&body)).ask.unwrap();
    let marked = with(row("a"), json!({"revoke_pending": {"requested_at_ms": 5}}));
    let _ = all.heard(
        ask.id,
        Came::Answer(&vault("v2", std::slice::from_ref(&marked))),
        NOW,
    );
    let [
        PlaceState::Pending {
            since: Some(5),
            message: Some(message),
        },
    ] = &states(&only(&all))[..]
    else {
        panic!("{:?}", only(&all));
    };
    assert_eq!(message.as_str(), "Mail that is on its way still goes out.");
    // While the module is off, the memory of Approvals takes the row away.
    let off = |rows: &[Value]| json!({"module": "vault", "status": "unreachable", "last_read": {"read_at_ms": 1, "grants": rows}});
    hears(&mut all, 0, &answer("v3", &[off(&[marked])]), NOW);
    assert!(!only(&all).revoked);
    hears(&mut all, 0, &answer("v4", &[off(&[])]), NOW);
    assert!(all_rows(&all).is_empty());
}

#[test]
fn a_better_end_can_follow_a_doubt() {
    let mut all = one_with(&[row("a")]);
    let call = sent(&mut all);
    let _ = all.ended(call.id, End::NotKnown);
    let _ = all.ended(
        call.id,
        End::Answer(&outcome(json!({"outcome": "revoked"}))),
    );
    assert_eq!(
        states(&only(&all)),
        [PlaceState::Revoked { stopping: false }]
    );
    // But never a worse one.
    assert_eq!(all.ended(call.id, End::NotKnown), Ended::default());
    assert_eq!(
        states(&only(&all)),
        [PlaceState::Revoked { stopping: false }]
    );
}

/// "It's still allowed" would be too much: the first revoke may have got through.
#[test]
fn a_doubt_is_not_ended_by_silence() {
    let mut all = one_with(&[row("a")]);
    let call = sent(&mut all);
    let _ = all.ended(call.id, End::NotKnown);
    let asks = all.press(&only(&all).key);
    let _ = all.heard(asks[0].id, Came::NoAnswer, NOW);
    assert_eq!(all.asking(), None);
    assert_eq!(states(&only(&all)), [PlaceState::NotKnown]);
}

#[test]
fn a_computer_that_does_not_answer_is_said_on_the_row() {
    let mut all = one_with(&[row("a")]);
    is_silent(&mut all, 0);
    let key_of_row = only(&all).key;
    let asks = all.press(&key_of_row);
    assert_eq!(
        all.asking(),
        Some(&Asking::Reading),
        "the only one is waited for"
    );
    let _ = all.heard(asks[0].id, Came::NoAnswer, NOW);
    assert_eq!(all.asking(), None);
    assert_eq!(states(&only(&all)), [PlaceState::NotReached]);
    // A list of that computer ends the sentence.
    hears(&mut all, 0, &unchanged(LIST), NOW);
    assert_eq!(states(&only(&all)), [PlaceState::Allowed]);

    let asks = all.press(&key_of_row);
    let _ = all.heard(
        asks[0].id,
        Came::Refused("permissions_operator_required"),
        NOW,
    );
    assert!(matches!(
        states(&only(&all))[..],
        [PlaceState::NotRevoked(NotRevoked::Refused {
            code: Some(_)
        })]
    ));
}

#[test]
fn on_all_computers_or_only_on_one() {
    let mut all = on_two();
    let asked = press(&mut all);
    let names: Vec<Option<&str>> = asked
        .choices
        .iter()
        .map(|choice| match choice {
            Choice::Only(computer) => Some(&*computer.name),
            _ => None,
        })
        .collect();
    assert_eq!(names, [None, Some("studio"), Some("mbp")]);
    let calls = all.confirm(asked.id, &asked.choices[2]);
    assert_eq!((calls.len(), &calls[0].computer), (1, &key(1)));
    let _ = all.ended(
        calls[0].id,
        End::Answer(&outcome(json!({"outcome": "revoked"}))),
    );
    let row = only(&all);
    assert_eq!(
        states(&row),
        [PlaceState::Allowed, PlaceState::Revoked { stopping: false }]
    );
    assert_eq!((row.revoked, row.offer), (false, Offer::Revoke));
}

/// The answer that was recorded for a removal without a record, as Approvals sends it since 0.76.0.
fn not_accounted_for(code: &str) -> Vec<u8> {
    let sample = include_str!(
        "../../fixtures/permissions-fleet-v1/served-list-kept-malformed-confirmation-paired-phone.json"
    );
    let mut sample: Value = serde_json::from_str(sample).expect("JSON");
    let mut list = sample["reply"].take();
    list["version"] = LIST.into();
    list["modules"][0]["grants"][0]["revoke"]["failed"] = json!({"code": code});
    list.to_string().into_bytes()
}

/// Nobody knows whether the others have heard of it, so the person can have it said once more.
#[test]
fn a_removal_that_nobody_can_account_for_can_be_asked_for_again() {
    let failed = |row: &Row| matches!(states(row)[..], [PlaceState::Kept(Kept::Failed { .. })]);
    for code in [
        "signer_removed",
        "no_removal_record_yet",
        "",
        "no_removal_record",
    ] {
        let mut all = paired(1);
        let list = not_accounted_for(code);
        hears(&mut all, 0, &list, NOW);
        let row = only(&all);
        assert!(failed(&row) && !row.revoked, "{code}");
        assert!(
            !format!("{row:?}").contains("removal_record"),
            "never shown"
        );
        if code != "no_removal_record" {
            assert_eq!(row.offer, Offer::Nothing, "{code}");
            assert!(all.press(&row.key).is_empty());
            continue;
        }
        assert_eq!(row.offer, Offer::Revoke);
        let asked = press(&mut all);
        assert_eq!(
            asked.choices,
            [Choice::Everywhere],
            "here it's removed already"
        );
        let calls = everywhere(&mut all, &asked);
        // With the other scope Approvals doesn't know the row any more, and nothing would go out.
        assert_eq!(
            calls[0].params,
            format!(
                r#"{{"targets":[{{"module":"plexus","id":"provider-row","row_key":"computer|connection:example|*","grant_id":"{}2"}}],"scope":"all_computers"}}"#,
                "0".repeat(31)
            )
        );
        let before = all.ask(&key(0)).unwrap();
        let reply =
            json!({"results": [{"module": "plexus", "id": "provider-row", "outcome": "pending"}]});
        let ask = (all.ended(calls[0].id, End::Answer(&outcome(reply))))
            .ask
            .unwrap();
        assert_eq!(only(&all).offer, Offer::Nothing);
        // A list from before says the same as ever, and knows nothing of it.
        let _ = all.heard(before.id, Came::Answer(&list), NOW);
        assert_eq!(only(&all).offer, Offer::Nothing);
        let _ = all.heard(ask.id, Came::Answer(&list), NOW);
        assert_eq!(
            only(&all).offer,
            Offer::Revoke,
            "it has come to nothing again"
        );
        assert!(failed(&only(&all)));
    }
}

/// On the other computer it still counts, and it can be ended there alone.
#[test]
fn asking_again_goes_along_with_ending_it_where_it_still_counts() {
    let kept = json!({"revoke": {
        "scope": "all_computers", "computers": [], "failed": {"code": "no_removal_record"},
    }});
    let live = shared("a", &["removed", "applied"]);
    let lists = [with(live.clone(), kept), live];
    let of = |index: usize| vault(LIST, std::slice::from_ref(&lists[index]));
    let scopes = |on: usize| {
        let mut all = paired(2);
        (0..2).for_each(|index| _ = hears(&mut all, index, &of(index), NOW));
        let asked = press(&mut all);
        let names = asked.choices.iter().map(|choice| match choice {
            Choice::Only(name) => &*name.name,
            Choice::Everywhere => "all",
            Choice::These { .. } => "these",
        });
        assert_eq!(names.collect::<Vec<_>>(), ["all", "mbp"]);
        let calls = all.confirm(asked.id, &asked.choices[on]);
        let scope = |call: &Call| {
            let params: Value = serde_json::from_str(&call.params).expect("JSON");
            (
                call.computer.clone(),
                params["scope"].as_str().unwrap().to_owned(),
            )
        };
        calls.iter().map(scope).collect::<Vec<_>>()
    };
    let (repeat, end) = ("all_computers".to_owned(), "this_computer".to_owned());
    assert_eq!(scopes(0), [(key(0), repeat), (key(1), end.clone())]);
    assert_eq!(scopes(1), [(key(1), end)]);
}

#[test]
fn it_is_revoked_only_when_all_have_said_so() {
    let mut all = on_two();
    let asked = press(&mut all);
    let calls = everywhere(&mut all, &asked);
    let revoked = outcome(json!({"outcome": "revoked"}));
    let _ = all.ended(calls[0].id, End::Answer(&revoked));
    let row = only(&all);
    assert_eq!(
        states(&row),
        [
            PlaceState::Revoked { stopping: false },
            PlaceState::Revoking {
                asks_the_person: false
            }
        ]
    );
    assert!(!row.revoked);
    let _ = all.ended(calls[1].id, End::Answer(&revoked));
    assert!(only(&all).revoked);
}

#[test]
fn a_computer_that_was_silent_before_is_not_waited_for() {
    let mut all = on_two();
    is_silent(&mut all, 1);
    let asks = all.press(&only(&all).key);
    assert_eq!(asks.len(), 2, "it's asked all the same");
    answer_all(&mut all, &asks[..1]);
    let asked = question(&all);
    assert_eq!(
        asked
            .silent
            .iter()
            .map(|one| &*one.name)
            .collect::<Vec<_>>(),
        ["mbp"]
    );
    assert!(
        matches!(&asked.choices[..], [Choice::Only(studio)] if *studio.name == *"studio"),
        "with one that answers there's nothing to choose, and it isn't all of them"
    );
    let calls = all.confirm(asked.id, &asked.choices[0]);
    assert_eq!(calls.len(), 1);
    let _ = all.ended(
        calls[0].id,
        End::Answer(&outcome(json!({"outcome": "revoked"}))),
    );
    let row = only(&all);
    assert_eq!(
        states(&row),
        [PlaceState::Revoked { stopping: false }, PlaceState::Allowed]
    );
    assert!(!row.revoked, "it's still allowed there");
}

#[test]
fn it_is_never_called_all_while_one_keeps_it() {
    // One of three doesn't answer.
    let mut all = on(3, &["applied", "applied", "applied"]);
    is_silent(&mut all, 2);
    let asks = all.press(&only(&all).key);
    answer_all(&mut all, &asks[..2]);
    let asked = question(&all);
    let [
        Choice::These { computers },
        Choice::Only(_),
        Choice::Only(_),
    ] = &asked.choices[..]
    else {
        panic!("{:?}", asked.choices);
    };
    assert_eq!(names(computers), ["studio", "mbp"]);
    assert_eq!(asked.on_several(), Some(&asked.choices[0]));
    assert!(all.confirm(asked.id, &Choice::Everywhere).is_empty());
    assert_eq!(all.confirm(asked.id, &asked.choices[0]).len(), 2);
    assert_eq!(states(&only(&all))[2], PlaceState::NotReached);

    // The third one isn't paired with this phone.
    let mut all = on(2, &["applied", "applied", "applied"]);
    let asked = press(&mut all);
    assert_eq!((asked.silent.len(), asked.elsewhere.len()), (0, 1));
    assert!(matches!(asked.choices[0], Choice::These { .. }));
    assert_eq!(all.confirm(asked.id, &asked.choices[0]).len(), 2);
}

#[test]
fn a_silent_computer_that_comes_back_changes_the_question() {
    let mut all = on_two();
    is_silent(&mut all, 1);
    let asks = all.press(&only(&all).key);
    answer_all(&mut all, &asks[..1]);
    let first = question(&all);
    answer_all(&mut all, &asks[1..]);
    let second = question(&all);
    assert!(second.silent.is_empty() && second.id != first.id);
    assert_eq!(everywhere(&mut all, &second).len(), 2);
}

#[test]
fn a_computer_that_falls_silent_is_waited_for() {
    let mut all = on_two();
    let asks = all.press(&only(&all).key);
    answer_all(&mut all, &asks[..1]);
    assert_eq!(all.asking(), Some(&Asking::Reading));
    let _ = all.heard(asks[1].id, Came::NoAnswer, NOW);
    assert_eq!(question(&all).silent.len(), 1);
}

#[test]
fn over_on_one_and_silent_on_the_other_is_not_over() {
    let mut all = on_two();
    is_silent(&mut all, 1);
    let asks = all.press(&only(&all).key);
    let _ = all.heard(asks[0].id, Came::Answer(&vault("v2", &[])), NOW);
    assert_eq!(all.asking(), None, "the row says the rest");
    let row = only(&all);
    assert_eq!(*row.places[0].computer.name, *"mbp");
    assert_eq!(states(&row), [PlaceState::NotReached]);
}

#[test]
fn a_computer_that_is_out_of_reach_is_in_the_question_and_keeps_the_row_from_being_revoked() {
    let mut all = one_with(&[shared("a", &["applied", "applied"])]);
    let asked = press(&mut all);
    assert_eq!(asked.choices.len(), 1);
    assert_eq!(asked.elsewhere[0].computer.name.as_deref(), Some("mbp"));
    let calls = all.confirm(asked.id, &asked.choices[0]);
    let _ = all.ended(
        calls[0].id,
        End::Answer(&outcome(json!({"outcome": "revoked"}))),
    );
    let row = only(&all);
    assert_eq!(states(&row), [PlaceState::Revoked { stopping: false }]);
    assert!(!row.revoked);
}

#[test]
fn what_a_module_says_after_a_revoke_outlives_the_row() {
    let mut all = one_with(&[row("a"), row("b")]);
    let key = all_rows(&all)[0].key.clone();
    let asks = all.press(&key);
    answer_all(&mut all, &asks);
    let asked = question(&all);
    let calls = all.confirm(asked.id, &asked.choices[0]);
    let body =
        outcome(json!({"outcome": "revoked", "message": "Nobody can change the calendar now."}));
    let ask = all.ended(calls[0].id, End::Answer(&body)).ask.unwrap();
    let _ = all.heard(ask.id, Came::Answer(&vault("v2", &[row("b")])), NOW);
    let said = all.page().said;
    assert_eq!(
        (said[0].subject.as_str(), said[0].message.as_str()),
        ("key a", "Nobody can change the calendar now.")
    );
    assert_eq!(all.holder(&HolderKey::Fonso("ada".into()), NOW).said, said);
    all.put_away(said[0].id);
    assert!(all.page().said.is_empty());
}

#[test]
fn a_sentence_that_breaks_the_rules_is_left_out() {
    let long = "x".repeat(201);
    for message in ["", " a", "two\nlines", "\u{202e}back", "a\u{2028}b", &long] {
        let mut all = one_with(&[row("a")]);
        let call = sent(&mut all);
        let _ = all.ended(
            call.id,
            End::Answer(&outcome(json!({"outcome": "revoked", "message": message}))),
        );
        assert!(all.page().said.is_empty(), "{message:?}");
        assert!(only(&all).revoked);
    }
}

#[test]
fn a_refusal_stays_until_the_next_try_or_until_the_page_closes() {
    let list = vault("v2", &[row("a")]);
    let refused = |all: &mut Permissions| {
        let call = sent(all);
        let ask = all
            .ended(
                call.id,
                End::Answer(b"{\"outcome\":\"refused\",\"code\":\"row_changed\"}"),
            )
            .ask
            .unwrap();
        let _ = all.heard(ask.id, Came::Answer(&list), NOW);
        assert_eq!(
            states(&only(all)),
            [PlaceState::NotRevoked(NotRevoked::RowChanged)]
        );
    };
    let mut all = one_with(&[row("a")]);
    refused(&mut all);
    let _ = all.press(&only(&all).key);
    assert_eq!(states(&only(&all)), [PlaceState::Allowed]);
    let mut all = one_with(&[row("a")]);
    refused(&mut all);
    all.close();
    assert_eq!(states(&only(&all)), [PlaceState::Allowed]);
}

#[test]
fn closing_the_page_ends_the_question_and_not_what_was_sent() {
    let mut all = one_with(&[row("a")]);
    press(&mut all);
    all.close();
    assert_eq!(all.asking(), None);
    let call = sent(&mut all);
    all.close();
    assert_eq!(
        states(&only(&all)),
        [PlaceState::Revoking {
            asks_the_person: false
        }]
    );
    let _ = all.ended(call.id, End::NotKnown);
    all.close();
    assert_eq!(states(&only(&all)), [PlaceState::NotKnown]);
}

#[test]
fn an_unpaired_computer_leaves_the_question() {
    let mut all = on_two();
    let asks = all.press(&only(&all).key);
    answer_all(&mut all, &asks[..1]);
    all.set_computers(vec![computer(0)]);
    let asked = question(&all);
    assert_eq!(asked.choices.len(), 1);
    let calls = all.confirm(asked.id, &asked.choices[0]);
    all.set_computers(Vec::new());
    assert_eq!(all.ended(calls[0].id, End::NotKnown), Ended::default());
}
