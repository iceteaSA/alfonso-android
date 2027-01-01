//! One connection: its settings and rules, the sandbox, and when the page is over.

use crate::support::*;

#[test]
fn where_a_setting_comes_from() {
    let from = |rows: &[Value]| {
        let bench = Bench::opened(&row("a"), &policies(rows, &[]));
        let row = bench.setting("send");
        (row.now, row.from)
    };
    let send = |setting, in_force| policy("send", setting, in_force, &["email"]);
    let is = SettingNow::Is;
    assert_eq!(
        from(&[send(None, "ask_first")]),
        (is(Effect::AskFirst), Some(SettingFrom::Default))
    );
    assert_eq!(
        from(&[send(None, "block"), others(Some("block"))]),
        (is(Effect::Block), Some(SettingFrom::OtherActions))
    );
    // It isn't the same as the others, whatever that means.
    assert_eq!(
        from(&[send(None, "ask_first"), others(Some("allow"))]),
        (is(Effect::AskFirst), None)
    );
    assert_eq!(
        from(&[send(Some("allow"), "allow")]),
        (is(Effect::Allow), None)
    );
    assert_eq!(
        from(&[send(None, "allow"), others(Some("a new word"))]),
        (is(Effect::Allow), Some(SettingFrom::Unknown))
    );
    // The row that can't be read may be that of the others.
    assert_eq!(
        from(&[send(None, "allow"), json!({"title": "?"})]),
        (is(Effect::Allow), Some(SettingFrom::Unknown))
    );
}

#[test]
fn other_actions_stand_last_and_only_when_the_computer_lists_them() {
    let read = policy("read", None, "ask_first", &[]);
    let bench = Bench::opened(&row("a"), &policies(&[others(None), read.clone()], &[]));
    let settings = bench.policies().settings;
    assert_eq!(settings.len(), 2);
    assert_eq!(settings[1].name, SettingName::OtherActions);
    assert_eq!(settings[1].now, SettingNow::Default);
    let bench = Bench::opened(&row("a"), &policies(&[read], &[]));
    assert_eq!(bench.policies().settings.len(), 1);
}

/// The list must never look complete when it isn't.
#[test]
fn an_action_that_can_not_be_read_stands_there_as_unknown() {
    let send = policy("send", None, "ask_first", &["email"]);
    let bench = Bench::opened(
        &row("a"),
        &policies(
            &[
                with(
                    policy("read", None, "ask_first", &[]),
                    json!({"available": "yes"}),
                ),
                send,
                json!(7),
                policy("twice", Some("allow"), "allow", &[]),
                policy("twice", Some("block"), "block", &[]),
                policy("new", Some("sometimes"), "ask_first", &[]),
            ],
            &[],
        ),
    );
    let list = bench.policies();
    let short: Vec<_> = (list.settings.iter())
        .map(|row| {
            let name = match &row.name {
                SettingName::Action { title } => title.as_str(),
                SettingName::OtherActions => "*",
                SettingName::Unnamed => "?",
            };
            (name, row.now == SettingNow::Unknown, row.choices.len())
        })
        .collect();
    assert_eq!(
        short,
        [
            ("The action read", true, 0),
            ("The action send", false, 3),
            ("?", true, 0),
            ("The action twice", true, 0),
            ("The action new", true, 3),
        ]
    );
    assert!(
        !list.no_rules,
        "something is missing, so nobody can say that there are none"
    );
    assert!(list.mail_is_apart, "one of them may send mail");
}

#[test]
fn an_action_that_sends_mail_is_never_allowed_as_a_whole() {
    let send = with(
        policy("send", None, "allow", &["email"]),
        json!({"email_send": true}),
    );
    let list = [
        send,
        others(Some("allow")),
        policy("read", None, "allow", &[]),
    ];
    let mut bench = Bench::opened(&row("a"), &policies(&list, &[]));
    let send = bench.setting("send");
    assert!(send.has_mail_rules);
    assert_eq!(
        (send.now, send.from),
        (SettingNow::Is(Effect::AskFirst), None)
    );
    let offered: Vec<Effect> = send.choices.iter().map(|choice| choice.effect).collect();
    assert_eq!(offered, [Effect::AskFirst, Effect::Block]);
    bench.sets("send", Effect::Allow);
    assert!(!bench.asked().contains(&"connections.overview"));
}

#[test]
fn an_action_that_is_switched_off_can_only_be_narrowed() {
    let saved = with(
        policy("send", Some("allow"), "allow", &["email"]),
        json!({"available": false}),
    );
    let by_a_rule = with(
        policy("read", None, "ask_first", &[]),
        json!({"available": false}),
    );
    let bench = Bench::opened(&row("a"), &policies(&[saved, by_a_rule], &[]));
    let send = bench.setting("send");
    let saved = Some(Effect::Allow);
    assert_eq!(send.now, SettingNow::Unavailable { saved });
    let offered: Vec<Effect> = send.choices.iter().map(|choice| choice.effect).collect();
    assert_eq!(offered, [Effect::AskFirst, Effect::Block]);
    assert_eq!(bench.setting("read").choices, []);
    assert!(!bench.policies().can_add_rule);
}

#[test]
fn rules_say_for_whom_what_and_how_far() {
    let holder = |rule: Value, holder: Value| with(rule, json!({ "holder": holder }));
    let target = |rule: Value, kind: &str, scope: &str| {
        with(
            rule,
            json!({"target": {"kind": kind, "scope": scope, "value": "x.test"}}),
        )
    };
    let rules = [
        holder(
            rule("r1", "allow", "a@x.test"),
            json!({"kind": "agent", "agent_id": "ada"}),
        ),
        holder(
            rule("r2", "deny", "b@x.test"),
            json!({"kind": "agent", "agent_id": "nobody"}),
        ),
        target(rule("r3", "allow", ""), "email", "domain"),
        target(rule("r4", "allow", ""), "web.host", "exact"),
        target(rule("r5", "allow", ""), "web.host", "domain"),
        with(
            without(rule("r6", "allow", ""), "target"),
            json!({"action": "*", "title": "All actions", "card_ref": "card-1"}),
        ),
        // Neither "allowed" nor "not allowed" would be right for these.
        target(rule("r7", "allow", ""), "phone", "exact"),
        holder(rule("r8", "deny", "c@x.test"), json!({"kind": "somebody"})),
        rule("r9", "sometimes", "d@x.test"),
        // These can't be shown at all.
        rule("r10", "allow", "one@x.test"),
        rule("r10", "deny", "other@x.test"),
        json!({"id": "r11"}),
    ];
    let mut list = policies(&[policy("send", None, "ask_first", &["email"])], &rules);
    list["rules_omitted"] = 3.into();
    let bench = Bench::opened(&row("a"), &list);
    let list = bench.policies();
    let mut said = list.rules.iter();
    let mut next = || said.next().expect("a rule").clone();
    let ada = next();
    let name = Some("Ada".into());
    assert_eq!(
        ada.who,
        Who::Fonso {
            id: "ada".into(),
            name
        }
    );
    assert_eq!(ada.effect, Some(RuleEffect::Allow));
    assert!(matches!(&ada.reach, Reach::Address { address: to } if to.as_str() == "a@x.test"));
    assert!(matches!(next().who, Who::Fonso { name: None, .. }));
    assert!(matches!(next().reach, Reach::AnyoneAt { .. }));
    assert!(matches!(next().reach, Reach::Site { .. }));
    assert!(matches!(next().reach, Reach::SiteAndBelow { .. }));
    let every = next();
    assert_eq!(every.action, RuleAction::Every { except_mail: false });
    assert_eq!((every.reach, every.from_a_card), (Reach::Everything, true));
    let unknown = next();
    assert_eq!((unknown.reach, unknown.effect), (Reach::Unknown, None));
    assert_eq!((next().effect, next().effect), (None, None));
    assert!(said.next().is_none());
    assert_eq!(
        (list.unreadable_rules, list.omitted_rules, list.no_rules),
        (3, 3, false)
    );
}

/// A "no" always wins, so the "yes" beside it never counts, and a page that only said "Allowed" would show too much freedom.
#[test]
fn a_rule_that_never_counts_names_the_one_that_stops_it() {
    let stopped =
        |id: &str, by: Value| with(rule(id, "allow", "bob@x.test"), json!({ "stopped_by": by }));
    let rules = [
        rule("no", "deny", "bob@x.test"),
        stopped("a", json!("no")),
        stopped("b", json!("somewhere else")),
        stopped("c", json!(5)),
        stopped("d", json!("d")),
        rule("e", "allow", "ada@x.test"),
        // Two that name each other would never end.
        stopped("f", json!("g")),
        stopped("g", json!("f")),
    ];
    let bench = Bench::opened(&row("a"), &policies(&[], &rules));
    let by: Vec<Option<Option<String>>> = (bench.policies().rules.iter())
        .map(|row| {
            let by = row.stopped_by.as_ref()?;
            Some(by.rule.as_ref().map(|rule| rule.id.to_string()))
        })
        .collect();
    let named = |id: &str| Some(Some(id.to_owned()));
    let another = Some(None);
    assert_eq!(
        by,
        [
            None,
            named("no"),
            another.clone(),
            another.clone(),
            another,
            None,
            named("g"),
            named("f")
        ]
    );
    let no = bench.policies().rules[1]
        .stopped_by
        .clone()
        .unwrap()
        .rule
        .unwrap();
    assert_eq!(no.effect, Some(RuleEffect::Deny));
}

/// The id can stay while everything behind it is another thing.
#[test]
fn the_page_is_over_when_its_server_or_its_sign_in_has_changed() {
    for more in [
        json!({"credential": "oauth:gmail:other"}),
        json!({"credential": null}),
        json!({"account": "private"}),
        json!({"url": "https://other.test/mcp"}),
        json!({"app_key": "other"}),
        json!({"server_digest": "f0"}),
        json!({"owner": "module:x"}),
        json!({"state": "revoked"}),
    ] {
        let mut bench = Bench::opened(&row("a"), &plain_policies());
        bench.does(Event::StartRule);
        bench.does(Event::Pull);
        bench.hears(
            "connections.overview",
            &overview("d2", &[with(row("a"), more.clone())]),
        );
        let page = bench.page();
        assert_eq!(page.standing, Standing::Gone, "{more}");
        assert_eq!((page.facts, page.can_change), (None, false));
        assert_eq!(page.policies, Part::Reading);
        assert!(bench.all.draft().is_none());
        // It stays over, also when the first sign-in comes back.
        bench.does(Event::Pull);
        assert_eq!(bench.asked(), [""; 0]);
    }
}

/// A new name or another state is the same connection.
#[test]
fn the_page_stays_when_only_its_facts_have_changed() {
    for more in [
        json!({"name": "Mail"}),
        json!({"state": "degraded"}),
        json!({"tools": {"held": 1, "usable": 2}}),
    ] {
        let mut bench = Bench::opened(&row("a"), &plain_policies());
        bench.does(Event::Pull);
        bench.hears(
            "connections.overview",
            &overview("d2", &[with(row("a"), more)]),
        );
        assert_eq!(bench.page().standing, Standing::Here);
    }
}

#[test]
fn a_row_that_leads_to_another_sign_in_by_now_opens_nothing() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let tapped = bench.all.list(phone_causes::Language::English).rows[0].clone();
    bench.does(Event::Open {
        key: tapped.key,
        seen: Some(tapped.seen),
    });
    bench.does(Event::Front(Some(Front::Connection)));
    // The name stands there at once.
    assert_eq!(
        name(&bench.page().facts.expect("the row").title),
        "Gmail · work"
    );
    let other = with(row("a"), json!({"credential": "oauth:gmail:other"}));
    bench.hears("connections.overview", &overview("d2", &[other]));
    assert_eq!(bench.page().standing, Standing::Gone);
    assert_eq!(bench.asked(), [""; 0], "nothing of the other one is read");
}

/// The list can be another one by the time that the tap arrives, also when nobody has it any more.
#[test]
fn a_tapped_row_is_compared_also_without_its_list() {
    let mut first = Bench::new(1);
    first.does(Event::Front(Some(Front::List)));
    first.hears("connections.overview", &overview("d1", &[row("a")]));
    let tapped = first.all.list(phone_causes::Language::English).rows[0].clone();
    let other = with(row("a"), json!({"account": "home"}));
    for (listed, standing) in [(row("a"), Standing::Here), (other, Standing::Gone)] {
        // As after a new start of the app.
        let mut bench = Bench::new(1);
        let seen = Some(tapped.seen);
        let key = tapped.key.clone();
        bench.does(Event::Open { key, seen });
        bench.does(Event::Front(Some(Front::Connection)));
        assert_eq!(bench.page().facts, None, "nobody can say its name yet");
        bench.hears("connections.overview", &overview("d2", &[listed]));
        assert_eq!(bench.page().standing, standing);
    }
}

/// Whatever makes a connection another one is in the mark of its row, and nothing else is.
#[test]
fn the_mark_of_a_row_is_about_its_server_and_its_sign_in() {
    let seen = |row: Value| {
        let mut bench = Bench::new(1);
        bench.does(Event::Front(Some(Front::List)));
        bench.hears("connections.overview", &overview("d1", &[row]));
        bench.all.list(phone_causes::Language::English).rows[0].seen
    };
    let plain = seen(row("a"));
    for same in [
        json!({"state": "disabled"}),
        json!({"name": "Mail"}),
        json!({"tools": {"held": 1, "usable": 1}}),
    ] {
        assert_eq!(seen(with(row("a"), same)), plain);
    }
    let mut others = vec![
        plain,
        seen(without(row("a"), "credential")),
        seen(without(row("a"), "account")),
    ];
    others.extend(
        [
            json!({"app_key": "gmai", "plugin": "l"}),
            json!({"app_key": "gma", "plugin": "il"}),
            json!({"credential": null}),
            json!({"credential": "oauth:gmail:home"}),
            json!({"account": "home"}),
            json!({"url": "https://a.test"}),
            json!({"origin": "https://a.test"}),
            json!({"kind": "https://a.test"}),
            json!({"server": "https://a.test"}),
            json!({"command": "x"}),
            json!({"args": ["x"]}),
            json!({"server_digest": "x"}),
        ]
        .map(|more| seen(with(row("a"), more))),
    );
    for (at, one) in others.iter().enumerate() {
        assert!(
            !others[..at].contains(one),
            "the case {at} looks like another"
        );
    }
}

#[test]
fn a_connection_that_is_missing_beside_an_unreadable_row_is_not_gone() {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Pull);
    bench.hears(
        "connections.overview",
        &overview("d2", &[json!({"connection_id": "a"})]),
    );
    assert_eq!(bench.page().standing, Standing::CantRead);
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d2", &[row("a")]));
    assert_eq!(bench.page().standing, Standing::Here);
}

/// What the Fonsos may do can be different by now, and what was done can't.
#[test]
fn a_silent_computer_takes_the_settings_and_leaves_the_uses() {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("policies.list", &plain_policies());
    bench.hears("audit.list", &uses([3, 2, 1], None));
    bench.does(Event::Pull);
    bench.is_silent("connections.overview");
    let page = bench.page();
    assert_eq!(page.standing, Standing::NotAnswering);
    assert_eq!(page.policies, Part::Reading);
    assert_eq!(page.uses.len(), 3);
    assert!(!page.can_change);
    // It comes back.
    bench.does(Event::NewSession(key(0)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    assert_eq!(bench.asked(), ["policies.list", "audit.list"]);
}

#[test]
fn an_unpaired_computer_ends_the_page() {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Computers(vec![computer(1)]));
    let page = bench.page();
    assert_eq!((page.standing, page.computer), (Standing::Unpaired, None));
}

#[test]
fn settings_that_can_not_be_read_are_not_shown_from_before() {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    assert!(
        bench.page().policies.content().is_some(),
        "they stay while they're read"
    );
    let ask = bench.take("policies.list");
    bench.does(Event::Heard(ask.id, Came::Refused("store_failure")));
    assert_eq!(bench.page().policies, Part::CantRead);
    assert_eq!(bench.page().standing, Standing::Here);
}

#[test]
fn a_connection_that_the_computer_does_not_know_any_more_is_gone() {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let ask = bench.take("policies.list");
    bench.does(Event::Heard(ask.id, Came::Refused("unknown_connection")));
    assert_eq!(bench.page().standing, Standing::Gone);
    assert_eq!(bench.all.list(phone_causes::Language::English).rows, []);
}

/// A credential that can't be read could be anybody's, so nothing is changed there.
#[test]
fn nothing_is_changed_while_the_sign_in_is_not_clear() {
    let unclear = with(row("a"), json!({"credential": 5}));
    let mut bench = Bench::opened(&unclear, &plain_policies());
    assert_eq!(bench.page().standing, Standing::Here);
    assert!(!bench.page().can_change);
    bench.sets("send", Effect::Block);
    assert_eq!(bench.asked(), [""; 0]);
}

/// An older computer names the credential of a service for searching only beside the list.
#[test]
fn the_sign_in_of_a_service_for_searching_counts_too() {
    let link = |credential: &str| json!({"connection_id": "a", "connected": true, "credential": credential, "provider": "x"});
    let list = |links: &[Value]| {
        with(
            overview("d1", &[without(row("a"), "credential")]),
            json!({ "search": links }),
        )
    };
    let opened = |links: &[Value]| {
        let mut bench = Bench::new(1);
        bench.opens(0, "a");
        bench.hears("connections.overview", &list(links));
        bench
    };
    assert!(opened(&[link("one")]).page().can_change);
    assert!(!opened(&[link("one"), link("two")]).page().can_change);
    assert!(!opened(&[json!({"connection_id": "a"})]).page().can_change);
    let mut bench = opened(&[link("one")]);
    bench.does(Event::Pull);
    bench.hears("connections.overview", &list(&[link("two")]));
    assert_eq!(bench.page().standing, Standing::Gone);
}

#[test]
fn permissions_that_the_sign_in_lacks_are_named_only_when_both_lists_agree() {
    let lacks = |more: Value| {
        let row = with(row("a"), more);
        let facts = Bench::opened(&row, &plain_policies()).page().facts.unwrap();
        assert_eq!((facts.state, facts.needs_access), (State::Active, None));
        facts.lacks_access.map(|lacks| {
            let names: Vec<String> = lacks
                .names
                .iter()
                .map(|name| name.as_str().into())
                .collect();
            (names, lacks.and_more)
        })
    };
    let nameless = Some((vec![], true));
    let send = json!({"scope": "mail.send", "label": "Send email"});
    let read = json!({"scope": "mail.read"});
    assert_eq!(lacks(json!({})), None);
    assert_eq!(
        lacks(json!({"missing_scopes": ["mail.send"], "missing_access": [send]})),
        Some((vec!["Send email".into()], false))
    );
    // Not each one has words for it.
    assert_eq!(
        lacks(
            json!({"missing_scopes": ["mail.read", "mail.send"], "missing_access": [read, send]})
        ),
        Some((vec!["Send email".into()], true))
    );
    for more in [
        json!({"missing_scopes": ["mail.send"]}),
        json!({"missing_access": [send]}),
        json!({"missing_scopes": ["mail.read", "mail.send"], "missing_access": [send]}),
        json!({"missing_scopes": ["mail.read"], "missing_access": [send]}),
        json!({"missing_scopes": 5, "missing_access": null}),
    ] {
        assert_eq!(lacks(more), nameless);
    }
}

fn local(more: Value) -> Value {
    let local = json!({"kind": "local", "server": "notes", "command": "npx", "args": [], "server_digest": "0"});
    with(with(server_row("a", 0), local), more)
}

/// The rows of `connectors.list` here are made up after the description of the program that answers it.
fn servers(rows: &[Value], choices: Value) -> Value {
    json!({"version": "v1", "watch": true, "rows": rows, "access_choices": choices})
}

fn server(access: Value, status: Value) -> Value {
    json!({
        "id": "mcp:notes", "kind": "mcp_server", "transport": "local", "category": "other", "name": "notes",
        "status": status, "access": access,
    })
}

fn sandbox_of(answer: &Value) -> Option<Part<Sandbox>> {
    let mut bench = Bench::opened(&local(json!({})), &plain_policies());
    let ask = bench.take("connectors.list");
    assert_eq!((ask.service, &*ask.params), ("mcp-stdio-adapter", "{}"));
    assert_eq!(bench.page().sandbox, Some(Part::Reading));
    bench.answers(&ask, answer);
    bench.page().sandbox
}

#[test]
fn a_server_on_the_computer_shows_what_its_sandbox_may_reach() {
    let choices = json!([{"access": "full", "available": true}]);
    let access = json!({"effective": "folders_offline", "folders": ["/home/a/notes"], "working_folder": "/home/a/notes"});
    let its = server(
        access,
        json!({"state": "refused", "reason": "launcher_missing"}),
    );
    let other = with(its.clone(), json!({"id": "mcp:notes-2"}));
    let Some(Part::Is(sandbox)) = sandbox_of(&servers(&[other, its.clone()], choices)) else {
        panic!("a sandbox");
    };
    assert_eq!(sandbox.access, Access::Folders { internet: false });
    assert_eq!(sandbox.folders[0].as_str(), "/home/a/notes");
    assert_eq!(
        words(sandbox.working_folder.as_ref()),
        Some("/home/a/notes")
    );
    assert_eq!(
        sandbox.server,
        ServerState::Refused(NotStarted::LauncherMissing)
    );

    // On Windows nothing can be limited, and before the computer knows it, nobody says so.
    let full = server(
        json!({"effective": "full", "folders": []}),
        json!({"state": "ready"}),
    );
    let windows =
        json!([{"access": "folders_offline", "available": false, "reason": "windows_runs_as_you"}]);
    for (choices, by_the_system) in [
        (windows, Some(true)),
        (json!([]), Some(false)),
        (Value::Null, None),
    ] {
        let Some(Part::Is(sandbox)) = sandbox_of(&servers(std::slice::from_ref(&full), choices))
        else {
            panic!("a sandbox");
        };
        assert_eq!(sandbox.access, Access::Full { by_the_system });
        assert_eq!(sandbox.server, ServerState::Ready);
    }
}

/// Fewer folders than there are, or a word that nobody knows, would make it look tighter than it is.
#[test]
fn a_sandbox_is_shown_whole_or_not_at_all() {
    let ready = json!({"state": "ready"});
    for access in [
        json!({"effective": "folders_offline", "folders": ["/a", 5]}),
        json!({"effective": "a new word", "folders": []}),
        json!({"effective": "folders_offline"}),
        Value::Null,
    ] {
        let answer = servers(&[server(access, ready.clone())], json!([]));
        assert_eq!(sandbox_of(&answer), Some(Part::CantRead));
    }
    let nameless = servers(&[json!({"status": {}})], json!([]));
    assert_eq!(sandbox_of(&nameless), Some(Part::CantRead));
    assert_eq!(
        sandbox_of(&servers(&[], json!([]))),
        None,
        "it has none to tell of"
    );
}

#[test]
fn a_computer_that_does_not_tell_it_has_no_section_for_the_sandbox() {
    let mut bench = Bench::opened(&local(json!({})), &plain_policies());
    let ask = bench.take("connectors.list");
    bench.does(Event::Heard(ask.id, Came::Refused("not admitted")));
    assert_eq!(bench.page().sandbox, None);
    // And another connection never asks.
    let bench = Bench::opened(&server_row("a", 0), &plain_policies());
    assert_eq!((bench.asked().len(), bench.page().sandbox), (0, None));
}
