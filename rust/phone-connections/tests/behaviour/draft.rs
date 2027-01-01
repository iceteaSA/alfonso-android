//! "Add a rule": what can be chosen, and what goes out.

use crate::support::*;

fn list() -> Value {
    policies(
        &[
            policy("read", None, "ask_first", &[]),
            policy("send", None, "ask_first", &["email"]),
            policy("open", None, "ask_first", &["web.host", "email"]),
            with(
                policy("mail", None, "ask_first", &["email"]),
                json!({"email_send": true}),
            ),
            policy("call", None, "ask_first", &["phone"]),
            with(
                policy("gone", None, "ask_first", &[]),
                json!({"available": false}),
            ),
            others(None),
        ],
        &[],
    )
}

fn started(list: &Value) -> Bench {
    let mut bench = Bench::opened(&row("a"), list);
    bench.does(Event::StartRule);
    bench
}

fn edits(bench: &mut Bench, edits: impl IntoIterator<Item = Edit>) {
    for edit in edits {
        bench.does(Event::Draft(edit));
    }
}

fn action(draft: &DraftPage) -> Option<&str> {
    draft.action.as_ref().map(|action| &*action.id)
}

/// A rule that sends mail has to name the sending account, and one whose targets nobody knows would reach further than it says.
#[test]
fn only_actions_that_a_rule_can_be_made_for_are_offered() {
    let bench = started(&list());
    let draft = bench.draft();
    let offered: Vec<&str> = draft.action_choices.iter().map(|its| &*its.id).collect();
    assert_eq!(offered, ["read", "send", "open", "*"]);
    // One with addresses comes first, and nobody is chosen.
    assert_eq!(
        (action(&draft), draft.kind),
        (Some("send"), Some(TargetKind::Address))
    );
    assert_eq!((draft.who, draft.missing), (None, Some(Missing::Who)));
    assert!(!draft.can_add && draft.rule.is_none() && draft.asks_the_person);
    let every = &draft.action_choices[3].action;
    assert_eq!(*every, RuleAction::Every { except_mail: true });
    let who = |on: usize| Who::Fonso {
        id: ["ada", "bo"][on].into(),
        name: Some(["Ada", "Bo"][on].into()),
    };
    // Bo lives on another computer, and a rule here would never touch him.
    assert_eq!(draft.who_choices, [Who::AnyFonso, who(0)]);

    let mut bench = started(&list());
    edits(
        &mut bench,
        [
            Edit::Fonso { id: "bo".into() },
            Edit::Action { id: "mail".into() },
        ],
    );
    assert_eq!(
        (bench.draft().who, action(&bench.draft())),
        (None, Some("send"))
    );
}

#[test]
fn the_draft_says_what_goes_out() {
    let mut bench = started(&list());
    edits(
        &mut bench,
        [
            Edit::Fonso { id: "ada".into() },
            Edit::Text("  Bob@X.test ".into()),
            Edit::Effect(RuleEffect::Deny),
        ],
    );
    let draft = bench.draft();
    let rule = draft.rule.clone().expect("a whole rule");
    assert!(matches!(&rule.reach, Reach::Address { address: to } if to.as_str() == "Bob@X.test"));
    assert_eq!(words(rule.to.as_ref()), Some("send to"));
    assert!(draft.can_add && !draft.asks_the_person);
    bench.adds();
    let call = bench.goes_out(&row("a"));
    let sent = json!({
        "connection_id": "a", "action": "send", "holder": {"kind": "agent", "agent_id": "ada"},
        "target": {"kind": "email", "scope": "exact", "value": "Bob@X.test"}, "effect": "deny",
    });
    assert_eq!(params(&call.params), sent);
    assert!(!call.may_ask_the_person);
    // On its way it doesn't change any more.
    edits(&mut bench, [Edit::Text("other@x.test".into())]);
    assert_eq!(&*bench.draft().text, "  Bob@X.test ");
    bench.ends(&call, &json!({"outcome": "added", "rule_id": "r1"}));
    assert!(bench.all.draft().is_some());
    bench.hears(
        "policies.list",
        &policies(&[], &[with(rule_of_ada(), json!({"id": "r1"}))]),
    );
    assert!(bench.all.draft().is_none(), "it closes when it's done");
    assert_eq!(bench.state(), Some(ChangeState::Saved));
    assert_eq!(bench.policies().rules.len(), 1);
}

fn rule_of_ada() -> Value {
    with(
        rule("r7", "deny", "bob@x.test"),
        json!({"holder": {"kind": "agent", "agent_id": "ada"}}),
    )
}

/// The computer writes addresses in small letters, and its own rules can say almost the same.
#[test]
fn after_a_doubt_only_the_same_rule_proves_it() {
    let other = |more: Value| with(rule_of_ada(), more);
    for (rules, state) in [
        (vec![rule_of_ada()], ChangeState::Saved),
        (vec![], ChangeState::NotKnown),
        (
            vec![other(json!({"effect": "allow"}))],
            ChangeState::NotKnown,
        ),
        (
            vec![other(json!({"holder": {"kind": "any_local"}}))],
            ChangeState::NotKnown,
        ),
        (
            vec![without(rule_of_ada(), "target")],
            ChangeState::NotKnown,
        ),
        (
            vec![rule("r2", "deny", "bobby@x.test")],
            ChangeState::NotKnown,
        ),
    ] {
        let mut bench = started(&list());
        let edit = [
            Edit::Fonso { id: "ada".into() },
            Edit::Text("Bob@x.test".into()),
            Edit::Effect(RuleEffect::Deny),
        ];
        edits(&mut bench, edit);
        bench.adds();
        let call = bench.goes_out(&row("a"));
        bench.does(Event::Ended(call.id, End::NotKnown));
        let after = with(list(), json!({ "rules": rules }));
        bench.hears("policies.list", &after);
        assert_eq!(bench.state(), Some(state.clone()), "{rules:?}");
        // With a doubt the draft stays, and the person decides.
        assert_eq!(bench.all.draft().is_none(), state == ChangeState::Saved);
    }
}

#[test]
fn a_whole_domain_and_an_empty_field() {
    let mut bench = started(&list());
    edits(&mut bench, [Edit::AnyFonso, Edit::WholeDomain(true)]);
    let draft = bench.draft();
    assert!(
        !draft.whole_domain && !draft.can_be_whole_domain,
        "nothing is typed"
    );
    assert_eq!(draft.rule.expect("each use").reach, Reach::Everything);
    edits(
        &mut bench,
        [Edit::Text("x.test".into()), Edit::WholeDomain(true)],
    );
    let rule = bench.draft().rule.expect("a rule");
    assert!(matches!(rule.reach, Reach::AnyoneAt { .. }));
    bench.adds();
    let call = bench.goes_out(&row("a"));
    assert_eq!(params(&call.params)["target"]["scope"], "domain");
    let mut bench = started(&list());
    edits(
        &mut bench,
        [
            Edit::AnyFonso,
            Edit::Text("x.test".into()),
            Edit::WholeDomain(true),
        ],
    );
    edits(&mut bench, [Edit::Text(" ".into())]);
    assert!(!bench.draft().whole_domain);
    bench.adds();
    let call = bench.goes_out(&row("a"));
    let sent = json!({"connection_id": "a", "action": "send", "holder": {"kind": "any_local"}, "effect": "allow"});
    assert_eq!(params(&call.params), sent);
}

/// An address that was typed for one action never silently becomes a part of a rule for another one.
#[test]
fn what_was_typed_has_to_be_cleared_before_another_action_is_chosen() {
    let mut bench = started(&list());
    edits(
        &mut bench,
        [
            Edit::AnyFonso,
            Edit::Text("bob@x.test".into()),
            Edit::Action { id: "read".into() },
        ],
    );
    let draft = bench.draft();
    assert_eq!(
        (action(&draft), draft.clear_first),
        (Some("send"), Some(TargetKind::Address))
    );
    edits(
        &mut bench,
        [
            Edit::Text(String::new()),
            Edit::Action { id: "open".into() },
        ],
    );
    let draft = bench.draft();
    assert_eq!((action(&draft), draft.clear_first), (Some("open"), None));
    assert_eq!(draft.kind, Some(TargetKind::Site));
    assert_eq!(draft.kind_choices, [TargetKind::Site, TargetKind::Address]);
    edits(
        &mut bench,
        [Edit::Text("x.test".into()), Edit::Kind(TargetKind::Address)],
    );
    assert_eq!(bench.draft().clear_first, Some(TargetKind::Site));
    edits(
        &mut bench,
        [Edit::Text(String::new()), Edit::Kind(TargetKind::Address)],
    );
    assert_eq!(bench.draft().kind, Some(TargetKind::Address));
    edits(&mut bench, [Edit::Action { id: "*".into() }]);
    let draft = bench.draft();
    assert_eq!(
        (draft.kind, draft.rule.map(|rule| rule.action)),
        (None, Some(RuleAction::Every { except_mail: true }))
    );
}

/// The settings are read anew while the draft is open.
#[test]
fn a_draft_whose_action_has_changed_has_to_be_chosen_again() {
    let new_list = |rows: &[Value], missing: Option<Missing>| {
        let mut bench = started(&list());
        edits(
            &mut bench,
            [Edit::AnyFonso, Edit::Text("bob@x.test".into())],
        );
        let stamp = bench.draft().stamp;
        bench.does(Event::Pull);
        bench.hears("connections.overview", &overview("d1", &[row("a")]));
        bench.hears("policies.list", &policies(rows, &[]));
        let draft = bench.draft();
        assert_eq!((&*draft.text, draft.missing), ("bob@x.test", missing));
        bench.orders.clear();
        bench.does(Event::AddRule(stamp));
        assert_eq!(bench.asked().is_empty(), missing.is_some());
    };
    new_list(&[policy("send", None, "ask_first", &["email"])], None);
    // It's gone, is switched off, sends mail as a whole, or has no addresses any more.
    new_list(
        &[policy("read", None, "ask_first", &[])],
        Some(Missing::Action),
    );
    let off = json!({"available": false});
    let send = policy("send", None, "ask_first", &["email"]);
    new_list(&[with(send.clone(), off)], Some(Missing::Action));
    new_list(
        &[with(send, json!({"email_send": true}))],
        Some(Missing::Action),
    );
    new_list(
        &[policy("send", None, "ask_first", &[])],
        Some(Missing::Action),
    );
    new_list(
        &[policy("send", None, "ask_first", &["web.host"])],
        Some(Missing::TargetKind),
    );
}

#[test]
fn a_fonso_that_has_left_the_computer_is_not_chosen_any_more() {
    let mut bench = started(&list());
    edits(&mut bench, [Edit::Fonso { id: "ada".into() }]);
    assert!(bench.draft().can_add);
    bench.does(Event::Fonsos(vec![fonso("ada", "Ada", 1)]));
    let draft = bench.draft();
    assert_eq!((draft.who, draft.missing), (None, Some(Missing::Who)));
}

#[test]
fn a_tap_on_a_rule_that_reads_differently_by_now_adds_nothing() {
    let mut bench = started(&list());
    edits(&mut bench, [Edit::AnyFonso]);
    let stamp = bench.draft().stamp;
    edits(&mut bench, [Edit::Text("bob@x.test".into())]);
    bench.does(Event::AddRule(stamp));
    assert_eq!(bench.asked(), [""; 0]);
}

#[test]
fn a_refusal_stands_by_the_draft_until_the_rule_changes() {
    let refused = |code: &str| {
        let mut bench = started(&list());
        edits(
            &mut bench,
            [Edit::AnyFonso, Edit::Text("bob@x.test".into())],
        );
        bench.adds();
        let call = bench.goes_out(&row("a"));
        bench.is_refused(&call, code);
        bench
    };
    let mut bench = refused("invalid_target_value");
    let state = ChangeState::Refused(Refused::BadTarget);
    assert_eq!(bench.draft().state, Some(state.clone()));
    assert!(bench.draft().can_add);
    // Blanks around it don't change the rule.
    edits(&mut bench, [Edit::Text("bob@x.test ".into())]);
    assert_eq!(bench.draft().state, Some(state));
    edits(&mut bench, [Edit::Text("bob@y.test".into())]);
    assert_eq!(bench.draft().state, None);

    // No address heals a missing account, but another action does.
    let mut bench = refused("email_rule_required");
    let state = Some(ChangeState::Refused(Refused::NeedsMailRule));
    edits(&mut bench, [Edit::Text("bob@y.test".into())]);
    assert_eq!((bench.draft().state, bench.draft().can_add), (state, false));
    edits(
        &mut bench,
        [
            Edit::Text(String::new()),
            Edit::Action { id: "read".into() },
        ],
    );
    assert_eq!((bench.draft().state, bench.draft().can_add), (None, true));
}

/// The computer says it before it asks who is there, so nothing has changed and no doubt remains.
#[test]
fn a_rule_that_could_never_count_is_refused_with_the_words_of_the_computer() {
    let mut bench = started(&with(
        list(),
        json!({"rules": [rule("no", "deny", "bob@x.test")]}),
    ));
    edits(
        &mut bench,
        [Edit::AnyFonso, Edit::Text("bob@x.test".into())],
    );
    bench.adds();
    let call = bench.goes_out(&row("a"));
    let sentence = "A \"Don't allow\" for bob@x.test is in force. Remove it first.";
    bench.does(Event::Ended(
        call.id,
        End::Refused {
            code: "stopped_by_deny",
            detail: Some(br#"{"rule_id":"no"}"#),
            message: Some(sentence),
        },
    ));
    let Some(ChangeState::Refused(Refused::StoppedByRule { message, rule })) = bench.draft().state
    else {
        panic!("{:?}", bench.draft().state);
    };
    assert_eq!(words(message.as_ref()), Some(sentence));
    let rules = bench.policies().rules;
    assert!(
        rules.iter().any(|row| Some(&row.id) == rule.as_ref()),
        "the way to it"
    );
    assert!(bench.page().can_change);
}

#[test]
fn connection_causes_explain_a_refused_rule_without_changing_the_draft() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/reasons-v1.1/rules-add-stopped.json"
    ))
    .unwrap();
    let refusal = &sample["reply"]["body"];
    let settle = |detail: &Value| {
        let mut bench = started(&list());
        edits(
            &mut bench,
            [Edit::AnyFonso, Edit::Text("bob@x.test".into())],
        );
        bench.adds();
        let call = bench.goes_out(&row("a"));
        bench.does(Event::Ended(
            call.id,
            End::Refused {
                code: refusal["code"].as_str().unwrap(),
                detail: Some(detail.to_string().as_bytes()),
                message: refusal["message"].as_str(),
            },
        ));
        bench
    };
    let old = settle(&json!({"rule_id": refusal["detail"]["rule_id"]}));
    let with = settle(&refusal["detail"]);
    assert_eq!(old.draft(), with.draft());
    let view = crate::recorded::cause_view("en");
    assert!(old.all.change_explanation(&view, true).is_none());
    let cause = with
        .all
        .change_explanation(&view, true)
        .expect("the known rule refusal");
    let details = cause.details.expect("the service's original message");
    assert!(details.contains("forbidden_here"));
    assert!(details.contains(refusal["message"].as_str().unwrap()));
}

#[test]
fn a_rule_that_was_there_already_is_said_and_not_added_again() {
    let mut bench = started(&list());
    edits(
        &mut bench,
        [Edit::AnyFonso, Edit::Text("bob@x.test".into())],
    );
    bench.adds();
    let call = bench.goes_out(&row("a"));
    bench.ends(&call, &json!({"outcome": "unchanged", "rule_id": "r1"}));
    bench.hears(
        "policies.list",
        &with(
            list(),
            json!({"rules": [rule("r1", "allow", "bob@x.test")]}),
        ),
    );
    let draft = bench.draft();
    assert_eq!(
        (draft.state, draft.can_add),
        (Some(ChangeState::WasThere), false)
    );
    edits(&mut bench, [Edit::Effect(RuleEffect::Deny)]);
    assert!(bench.draft().can_add);
}

/// Closing the sheet doesn't stop what was sent.
#[test]
fn a_rule_goes_on_when_its_draft_is_closed() {
    let mut bench = started(&list());
    edits(&mut bench, [Edit::AnyFonso]);
    bench.adds();
    bench.does(Event::EndRule);
    let call = bench.goes_out(&row("a"));
    bench.does(Event::Ended(call.id, End::NotKnown));
    assert_eq!(bench.state(), Some(ChangeState::Checking));
    assert!(bench.all.draft().is_none());
}

#[test]
fn a_silent_computer_leaves_what_was_typed() {
    let mut bench = started(&list());
    edits(
        &mut bench,
        [Edit::AnyFonso, Edit::Text("bob@x.test".into())],
    );
    bench.does(Event::Pull);
    bench.is_silent("connections.overview");
    let draft = bench.draft();
    assert_eq!((&*draft.text, draft.can_add), ("bob@x.test", false));
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("policies.list", &list());
    assert!(bench.draft().can_add);
}
