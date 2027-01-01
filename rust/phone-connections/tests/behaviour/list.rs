//! The list of all connections: which rows there are, what they're called, and what isn't known.

use crate::support::*;

#[test]
fn ended_github_accounts_are_not_an_empty_list_or_live_connections() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/connections-app-v1.27/overview-github-app-ended.json"
    ))
    .unwrap();
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &sample);
    let page = bench.all.list(phone_causes::Language::English);
    assert!(!page.nothing);
    assert!(page.rows.is_empty());
    for language in phone_causes::Language::ALL {
        let current = bench.all.list(language);
        let note = |account, reason| Note::GithubEnded {
            computer: None,
            explanation: phone_causes::github_ended(language, account, reason).unwrap(),
        };
        assert_eq!(
            current.notes,
            [
                note("example-org", Some("admin_left")),
                note("sample-team", None)
            ]
        );
    }
}

#[test]
fn an_unrecognized_reason_never_suggests_reconnecting() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    let mut body = overview("new", &[row("mail")]);
    body["github_app"] = json!({"ended": [
        {"account":"first","reason":"moved"}, {"account":"second","reason":"app_removed"},
        {"account":"third","reason":"disconnected"}, {"account":"  "},
        {"account":"fourth","reason":"new_reason"}
    ]});
    bench.hears("connections.overview", &body);
    let list = bench.all.list(phone_causes::Language::English);
    assert_eq!(list.rows.len(), 1);
    let reasons: Vec<_> = list
        .notes
        .iter()
        .map(|note| match note {
            Note::GithubEnded { explanation, .. } => explanation.clone(),
            _ => panic!("the list could be read"),
        })
        .collect();
    assert_eq!(
        reasons,
        [
            ("first", Some("moved")),
            ("second", Some("app_removed")),
            ("third", Some("disconnected")),
            ("fourth", None)
        ]
        .map(|(account, reason)| phone_causes::github_ended(
            phone_causes::Language::English,
            account,
            reason
        )
        .unwrap())
    );
}

#[test]
fn linked_services_take_the_overviews_own_credential_and_state() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/connections-app-v1.25/phone-overview.json"
    ))
    .unwrap();
    let mut body = sample["reply"]["body"].clone();
    let exa = body["connections"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["connection_id"] == "exa")
        .unwrap();
    // Make Exa a personal connection so its owner alone doesn't rule it out of the join.
    exa["owner"] = json!("direct");
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    let mut rows = Vec::new();
    assert_eq!(
        bench
            .all
            .linked_services(&key(0), Some("apikey:brave:work"), &mut rows),
        LinkedStatus::Reading
    );
    bench.hears("connections.overview", &body);
    assert_eq!(
        bench
            .all
            .linked_services(&key(0), Some("apikey:brave:work"), &mut rows),
        LinkedStatus::Complete
    );
    assert_eq!(rows.len(), 1);
    let link = &rows[0];
    assert_eq!(link.key.id.as_ref(), "brave");
    assert_eq!(link.name.as_str(), "brave_rest");
    assert_eq!(link.account.as_ref().map(TheirWords::as_str), Some("work"));
    assert_eq!(link.state, State::Active);

    let mut rows = Vec::new();
    // The overview's `search` entries name this credential, but its connection row does not.
    assert!(
        bench
            .all
            .list(phone_causes::Language::English)
            .rows
            .iter()
            .any(|row| row.key.id.as_ref() == "exa")
    );
    bench
        .all
        .linked_services(&key(0), Some("apikey:exa"), &mut rows);
    assert!(rows.is_empty());

    bench.does(Event::Pull);
    body["connections"][0]["credential"] = json!({});
    bench.hears("connections.overview", &body);
    assert_eq!(
        bench
            .all
            .linked_services(&key(0), Some("apikey:brave:work"), &mut rows),
        LinkedStatus::Unavailable,
    );
    assert!(rows.is_empty());
}

fn listed(rows: &[Value]) -> ListPage {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", rows));
    bench.all.list(phone_causes::Language::English)
}

fn names(page: &ListPage) -> Vec<String> {
    page.rows.iter().map(|row| name(&row.title)).collect()
}

#[test]
fn rows_of_one_plugin_have_its_name_and_say_what_each_is_for() {
    let github = |id: &str, purpose: &str| {
        let row = with(
            row(id),
            json!({"app_key": "github", "name": "GitHub", "purpose": purpose}),
        );
        without(row, "account")
    };
    let page = listed(&[
        github("a", "Issues"),
        github("b", "Pull requests"),
        github("c", "Releases"),
    ]);
    assert_eq!(
        names(&page),
        [
            "GitHub · Issues",
            "GitHub · Pull requests",
            "GitHub · Releases"
        ]
    );
}

/// Three rows with the word "GitHub" in front, of which each is another plugin, would look like one plugin three times.
#[test]
fn rows_of_several_plugins_with_one_name_say_what_they_are_for_instead() {
    let github = |id: &str, plugin: &str, purpose: Value| {
        let more = json!({"name": "GitHub", "plugin": plugin, "purpose": purpose});
        without(with(row(id), more), "account")
    };
    let page = listed(&[
        github("a", "@one/github", json!("Issues")),
        github("b", "@two/github", json!("Releases")),
        // Without a purpose there's only the name.
        github("c", "@two/github", Value::Null),
        with(row("d"), json!({"purpose": "Mail"})),
    ]);
    assert_eq!(
        names(&page),
        ["Issues", "Releases", "GitHub", "Gmail · Mail · work"]
    );
}

#[test]
fn an_account_that_is_only_the_id_of_a_server_is_left_out() {
    let row = with(row("a"), json!({"account": "mcp.example.test-0123abcd"}));
    assert_eq!(names(&listed(&[row])), ["Gmail"]);
}

#[test]
fn two_rows_that_read_the_same_have_the_addresses_of_their_servers() {
    let docs = |id: &str, url: &str| with(server_row(id, 0), json!({"url": url}));
    let page = listed(&[
        docs("a", "https://x.test/team-a"),
        docs("b", "https://x.test/team-b"),
        row("c"),
    ]);
    assert_eq!(
        names(&page),
        [
            "Docs · https://x.test/team-a",
            "Docs · https://x.test/team-b",
            "Gmail · work"
        ]
    );
}

#[test]
fn only_the_connections_of_the_person_are_in_the_list() {
    let page = listed(&[
        row("a"),
        with(row("b"), json!({"owner": "reserved:prefrontal"})),
        with(row("c"), json!({"state": "revoked"})),
        // Written down in the settings of the computer, and never set up.
        json!({"origin": "adapter", "state": "not_added", "kind": "local", "server": "notes"}),
        with(row("d"), json!({"state": "not_added"})),
    ]);
    assert_eq!(page.rows.len(), 1);
    assert_eq!(page.notes, []);
}

#[test]
fn each_state_has_its_word_and_an_unknown_one_is_said() {
    let states = [
        ("active", State::Active),
        ("disabled", State::SwitchedOff),
        ("auth_required", State::NeedsSignIn),
        ("degraded", State::NotWorking),
        ("pending", State::BeingSetUp),
        ("a new word", State::Unknown),
    ];
    for (word, state) in states {
        let page = listed(&[with(row("a"), json!({"state": word}))]);
        assert_eq!(page.rows[0].state, state, "{word}");
    }
}

#[test]
fn tools_that_wait_and_access_that_is_missing_are_said_in_the_list() {
    let needs = json!({"scopes": ["Calendar"], "card_id": "el_1", "asked_at_ms": 7});
    let page = listed(&[
        server_row("a", 2),
        with(
            row("b"),
            json!({"ask_for_access": true, "needs_access": needs}),
        ),
    ]);
    let facts: Vec<_> = (page.rows.iter())
        .map(|row| (row.waiting_tools, row.needs_access))
        .collect();
    assert_eq!(facts, [(2, false), (0, true)]);
    assert_eq!(
        page.rows[0].site.as_deref(),
        Some("https://docs.example.test/mcp")
    );
}

/// Two connections with one id on two computers are two rows, and each names its computer.
#[test]
fn nothing_is_joined_across_computers() {
    let mut bench = Bench::new(2);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("connections.overview", &overview("d2", &[row("a")]));
    let rows = bench.all.list(phone_causes::Language::English).rows;
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].key, rows[1].key);
    let on: Vec<_> = (rows.iter())
        .map(|row| row.computer.as_ref().map(|its| its.name.to_string()))
        .collect();
    assert_eq!(on, [Some("studio".into()), Some("mbp".into())]);
}

#[test]
fn computers_with_one_name_have_a_mark() {
    let mut all = Connections::new();
    let named = |key: &str| Computer {
        key: key.into(),
        name: "mac".into(),
    };
    let _ = all.handle(Event::Computers(vec![
        named("aaaa1"),
        named("aaaa2"),
        named("bbbb1"),
    ]));
    let _ = all.handle(Event::Open {
        key: ConnectionKey {
            computer: "aaaa2".into(),
            id: "a".into(),
        },
        seen: None,
    });
    let computer = all.connection().unwrap().computer.unwrap();
    assert_eq!(computer.mark.as_deref(), Some("aaaa2"));
}

#[test]
fn a_computer_that_is_silent_or_can_not_be_read_has_a_line_and_no_rows() {
    let mut bench = Bench::new(3);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[]));
    bench.is_silent("connections.overview");
    bench.hears("connections.overview", &json!([]));
    let page = bench.all.list(phone_causes::Language::English);
    assert!(matches!(
        &page.notes[..],
        [Note::NotAnswering { computer: one }, Note::CantRead { computer: other }]
            if *one.name == *"mbp" && *other.name == *"attic"
    ));
    assert!(!page.nothing, "two of three haven't said anything");
    assert!(
        bench
            .orders
            .iter()
            .any(|order| matches!(order, Order::Record { .. }))
    );

    // "Try again".
    bench.orders.clear();
    bench.does(Event::Pull);
    for _ in 0..3 {
        bench.hears("connections.overview", &overview("d1", &[]));
    }
    let page = bench.all.list(phone_causes::Language::English);
    assert!(page.nothing && page.notes.is_empty());
}

#[test]
fn what_was_read_goes_when_its_computer_falls_silent() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.does(Event::Pull);
    assert_eq!(
        bench.all.list(phone_causes::Language::English).rows.len(),
        1,
        "it stays while it's being read"
    );
    bench.is_silent("connections.overview");
    assert_eq!(bench.all.list(phone_causes::Language::English).rows, []);
}

#[test]
fn a_row_that_can_not_be_read_costs_itself_and_is_said() {
    let page = listed(&[
        row("a"),
        without(row("b"), "name"),
        row("c"),
        row("c"),
        json!(5),
    ]);
    assert_eq!(
        page.rows.len(),
        1,
        "of two with one id nobody could say which one is meant"
    );
    assert!(matches!(page.notes[..], [Note::CantRead { .. }]));
    assert!(!page.nothing);
}

#[test]
fn an_older_answer_never_replaces_a_newer_one() {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    let old = bench.take("connections.overview");
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d2", &[]));
    bench.answers(&old, &overview("d1", &[row("a")]));
    assert_eq!(bench.all.list(phone_causes::Language::English).rows, []);
}
