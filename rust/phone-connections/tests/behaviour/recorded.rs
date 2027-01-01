//! The recorded answers, as whole pages in a text that a person can read through, and the recorded requests, made by the taps
//! that lead to them.

use std::{fmt::Write, fs, path::Path};

use crate::support::*;
use phone_causes::{View, app_language};

fn sample(file: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let sample = fs::read(root.join(file)).expect("a sample");
    serde_json::from_slice(&sample).expect("JSON")
}

/// `pages.txt` has the page for each answer that was recorded, and for each recorded change what it makes of the page. After a
/// change that is meant, `PHONE_CONNECTIONS_PAGES=write` writes the file anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let mut pages = String::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list =
        fs::read_to_string(root.join("fixtures/SHA256SUMS")).expect("the list of the samples");
    let files = list.lines().map(|line| &line[66..]);
    // Those are about a rule for all computers, which needs the core for its signature. The tests of phone-all go through each of them.
    let files: Vec<&str> = files
        .filter(|file| !file.starts_with("rules-prepare-v1/"))
        .collect();
    assert_eq!(files.len(), 50);
    let mut seen: Vec<String> = Vec::new();
    for file in files {
        let mut parts = Vec::new();
        walk(&sample(file), "", &mut parts);
        writeln!(pages, "== {file}").unwrap();
        for (path, shown) in parts {
            let same = seen.contains(&shown);
            let shown = if same { "as above".into() } else { shown };
            writeln!(pages, "{}\n{shown}", format!("-- {path}").trim_end()).unwrap();
            seen.push(shown);
        }
        pages.push('\n');
    }
    let path = root.join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_CONNECTIONS_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

fn without_causes(of: &Value) -> Value {
    match of {
        Value::Object(members) => (members.iter())
            .filter(|(name, _)| *name != "causes")
            .map(|(name, value)| (name.clone(), without_causes(value)))
            .collect(),
        Value::Array(all) => all.iter().map(without_causes).collect(),
        other => other.clone(),
    }
}

/// A cause doesn't change the underlying page or the facts on which its taps are based.
#[test]
fn an_answer_with_causes_keeps_the_same_page_facts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list =
        fs::read_to_string(root.join("fixtures/SHA256SUMS")).expect("the list of the samples");
    let mut seen = 0;
    let files = list.lines().map(|line| &line[66..]);
    for file in files.filter(|file| !file.starts_with("rules-prepare-v1/")) {
        let with = sample(file);
        let before = without_causes(&with);
        if with == before {
            continue;
        }
        let mut parts = [Vec::new(), Vec::new()];
        walk(&with, "", &mut parts[0]);
        walk(&before, "", &mut parts[1]);
        assert_eq!(parts[0], parts[1], "{file}");
        seen += parts[0].len();
    }
    assert!(seen > 10, "{seen}");
}

pub(super) fn cause_view(language: &str) -> View<'static> {
    View {
        module: "plexus",
        computer: "studio",
        computer_id: Some("computer-1"),
        clock_ahead: None,
        app_version: "1",
        language: app_language(language),
        names: &(),
        fonso: None,
        may_unlock: false,
        may_install: false,
        changes: false,
        same_again: false,
    }
}

#[test]
fn connection_causes_replace_only_the_problem_text_and_keep_the_buttons() {
    let proxy = sample("connections-app-v1.25/overview-problems.json");
    let certificate = sample("reasons-v1.1/overview-certificate.json");
    for (answer, id, code) in [
        (&proxy, "plugin-ck__linear", "proxy_unreachable"),
        (&certificate, "plugin-ck__mcp", "certificate_untrusted"),
    ] {
        let open = |answer: &Value| {
            let mut bench = Bench::new(1);
            bench.does(Event::Front(Some(Front::List)));
            bench.hears("connections.overview", answer);
            let row = bench
                .all
                .list(phone_causes::Language::English)
                .rows
                .iter()
                .find(|row| row.key.id.as_ref() == id)
                .unwrap()
                .clone();
            bench.does(Event::Open {
                key: row.key,
                seen: Some(row.seen),
            });
            bench.does(Event::Front(Some(Front::Connection)));
            bench
        };
        let with = open(answer);
        let before = open(&without_causes(answer));
        let en = with
            .all
            .problem_explanation(&cause_view("en"))
            .expect("the known cause from the cached row");
        let de = with
            .all
            .problem_explanation(&cause_view("de"))
            .expect("the same facts in German");
        assert_ne!(en.says, de.says);
        let original = with.page().facts.unwrap().problem.unwrap();
        let details = en.details.expect("the original problem is copyable");
        assert!(details.contains(code));
        assert!(details.contains(original.as_str()));
        assert!(before.all.problem_explanation(&cause_view("en")).is_none());
        assert_eq!(with.page(), before.page());
    }
}

/// Finds each answer in a sample. The samples have several shapes.
fn walk(value: &Value, path: &str, parts: &mut Vec<(String, String)>) {
    let Value::Object(members) = value else {
        if let Value::Array(all) = value {
            for (index, one) in all.iter().enumerate() {
                walk(one, &format!("{path}/{index}"), parts);
            }
        }
        return;
    };
    let method = members
        .get("request")
        .and_then(|request| request["method"].as_str());
    let has = |name: &str| members.contains_key(name);
    if let Some(shown) = method.and_then(|_| changed(value)) {
        parts.push((path.to_owned(), shown));
    } else if has("connections") && has("digest") {
        parts.push((path.to_owned(), list(value)));
    } else if has("connection_id") && has("app_key") {
        parts.push((
            path.to_owned(),
            list(&overview("d1", std::slice::from_ref(value))),
        ));
    } else if has("listing") {
        parts.push((path.to_owned(), tools_of(value)));
    } else if has("policies") {
        parts.push((path.to_owned(), policies_of(value)));
    } else if has("entries") {
        parts.push((path.to_owned(), history_of(value)));
    } else {
        for (name, member) in members {
            walk(member, &format!("{path}/{name}"), parts);
        }
    }
}

fn list(answer: &Value) -> String {
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", answer);
    let page = bench.all.list(phone_causes::Language::English);
    let mut to = String::new();
    for note in &page.notes {
        writeln!(to, "  NOTE {note:?}").unwrap();
    }
    for row in &page.rows {
        write!(
            to,
            "  {}: {} | {:?}",
            row.key.id,
            name(&row.title),
            row.state
        )
        .unwrap();
        if let Some(error) = &row.start_error {
            write!(to, ", {error:?}").unwrap();
        }
        if row.waiting_tools > 0 {
            write!(to, ", {} new tools wait", row.waiting_tools).unwrap();
        }
        if let Some(site) = &row.site {
            write!(to, ", added {site}").unwrap();
        }
        // The page of the row has a few more.
        bench.opens(0, &row.key.id);
        bench.hears("connections.overview", answer);
        let facts = bench.page().facts.expect("it's there");
        if let Some(tools) = facts.tools {
            write!(to, ", {} tools to use", tools.usable).unwrap();
        }
        if let Some(asks) = facts.ask_for_access {
            write!(to, ", may ask for access: {asks}").unwrap();
        }
        assert_eq!(row.needs_access, facts.needs_access.is_some());
        if let Some(needs) = &facts.needs_access {
            let what: Vec<&str> = needs.what.iter().map(|one| one.as_str()).collect();
            write!(to, ", a Fonso needs: {}", what.join(", ")).unwrap();
            if let Some(card) = &needs.card {
                write!(to, " (card {card})").unwrap();
            }
        }
        if let Some(lacks) = facts.lacks_access {
            let names: Vec<&str> = lacks.names.iter().map(TheirWords::as_str).collect();
            write!(to, ", LACKS {names:?}").unwrap();
        }
        if let Some(count) = facts.enabled_for {
            write!(to, ", for {count} Fonsos").unwrap();
        }
        if let Some(problem) = facts.problem {
            write!(to, ", {:?}", problem.as_str()).unwrap();
        }
        if !bench.page().can_change {
            to.push_str(", NOT TO BE CHANGED");
        }
        bench.orders.clear();
        to.push('\n');
    }
    if page.nothing {
        to.push_str("  no connections\n");
    }
    to.trim_end().to_owned()
}

fn tools_of(answer: &Value) -> String {
    let mut bench = Bench::with_tools(&[]);
    bench.does(Event::Front(Some(Front::Connection)));
    bench.orders.clear();
    bench.does(Event::Front(Some(Front::Tools)));
    bench.orders.clear();
    bench.does(Event::Pull);
    bench.hears(
        "connections.overview",
        &overview("d1", &[server_row("docs", 1)]),
    );
    bench.hears("connections.tools", answer);
    let tools = bench.tools();
    let mut to = format!("  {:?}, approve {}\n", tools.listing, tools.approve.goes);
    for row in tools.waiting.iter().chain(&tools.others) {
        write!(to, "  {} | {:?}", row.title.as_str(), row.label).unwrap();
        write!(to, " | {:?}", row.standing).unwrap();
        if let Some(switch) = row.switch {
            write!(to, " | switches {switch:?}").unwrap();
        }
        if let Some(why) = row.not_offered {
            write!(to, " | NOT OFFERED {why:?}").unwrap();
        }
        if let Some(words) = &row.description {
            write!(to, " | \"{}\"", words.as_str()).unwrap();
        }
        to.push('\n');
    }
    to.trim_end().to_owned()
}

fn policies_of(answer: &Value) -> String {
    let bench = Bench::opened(&row("shared"), answer);
    let list = bench.policies();
    let mut to = String::new();
    for row in &list.settings {
        let title = match &row.name {
            SettingName::Action { title } => title.as_str(),
            SettingName::OtherActions => "Other actions",
            SettingName::Unnamed => "?",
        };
        let choices: Vec<_> = row.choices.iter().map(|choice| choice.effect).collect();
        write!(to, "  {title} | {:?}", row.now).unwrap();
        if let Some(from) = row.from {
            write!(to, " from {from:?}").unwrap();
        }
        writeln!(to, " | {choices:?}").unwrap();
    }
    for row in &list.rules {
        let off = if row.unavailable { ", unavailable" } else { "" };
        let stop = row.stopped_by.as_ref().map(|stop| match &stop.rule {
            Some(rule) => format!(", STOPPED BY {}", rule.id),
            None => ", STOPPED BY ANOTHER".into(),
        });
        let stop = stop.unwrap_or_default();
        writeln!(
            to,
            "  RULE {}: {:?} | {:?} | {:?} | {:?}{off}{stop}",
            row.id, row.who, row.action, row.reach, row.effect
        )
        .unwrap();
    }
    if list.no_rules {
        to.push_str("  no rules\n");
    }
    to.trim_end().to_owned()
}

fn history_of(answer: &Value) -> String {
    let mut bench = Bench::opened(&row("shared"), &plain_policies());
    bench.does(Event::Front(Some(Front::History)));
    bench.hears("connections.overview", &overview("d1", &[row("shared")]));
    bench.hears("audit.list", answer);
    let mut to = String::new();
    for item in bench.all.history().expect("a history").items {
        match item {
            HistoryItem::Use(one) => {
                let page = bench.all.one_use(one.id).expect("it's there");
                writeln!(to, "  {page:?}").unwrap();
            }
            HistoryItem::More { .. } => to.push_str("  more\n"),
        }
    }
    to.trim_end().to_owned()
}

/// Makes the page on which such a request begins, taps, and looks whether it's the recorded one. Then the recorded answer comes.
/// `None` for a request of another kind.
fn changed(exchange: &Value) -> Option<String> {
    let request = &exchange["request"];
    let params_of = &request["params"];
    let connection = params_of["connection_id"].as_str().unwrap_or("shared");
    let word = |name: &str| params_of[name].as_str().unwrap_or_default().to_owned();
    // The phone changes no labels, and no target can have a kind or a scope that it doesn't know.
    let mut is_ours = params_of.get("label").is_none();
    let (mut bench, its) = match request["method"].as_str()? {
        "policies.set" => {
            let action = word("action");
            // An action that is switched off can only be narrowed. The sample shows what happens to somebody who tries.
            let its = row(connection);
            let effect = word("effect");
            // Nobody taps what is set already. So "Ask first" was tapped where the action was blocked.
            let before = if effect == "ask_first" {
                "block"
            } else {
                "ask_first"
            };
            let list = policies(&[policy(&action, Some(before), before, &[])], &[]);
            let mut bench = Bench::opened(&its, &list);
            let effect = match &*effect {
                "allow" => Effect::Allow,
                "block" => Effect::Block,
                _ => Effect::AskFirst,
            };
            bench.sets(&action, effect);
            (bench, its)
        }
        "rules.add" => {
            let its = row(connection);
            let target = params_of.get("target");
            let kind = target.map_or("", |target| target["kind"].as_str().unwrap_or_default());
            let is_known = matches!(kind, "email" | "web.host" | "");
            let kind = if is_known { kind } else { "email" };
            let kinds: Vec<&str> = [kind].into_iter().filter(|kind| !kind.is_empty()).collect();
            let action = word("action");
            let list = policies(&[policy(&action, None, "ask_first", &kinds)], &[]);
            let mut bench = Bench::opened(&its, &list);
            bench.does(Event::Fonsos(vec![fonso("agent-a", "Alf", 0)]));
            bench.does(Event::StartRule);
            let effect = match &*word("effect") {
                "allow" => RuleEffect::Allow,
                _ => RuleEffect::Deny,
            };
            let holder = params_of["holder"]["agent_id"].as_str();
            let mut edits = vec![
                Edit::Action {
                    id: action.as_str().into(),
                },
                Edit::Effect(effect),
                holder.map_or(Edit::AnyFonso, |id| Edit::Fonso { id: id.into() }),
            ];
            if let Some(target) = target {
                let scope = target["scope"].as_str().unwrap_or_default();
                is_ours &= is_known && matches!(scope, "exact" | "domain");
                edits.push(Edit::Text(
                    target["value"].as_str().unwrap_or_default().into(),
                ));
                edits.push(Edit::WholeDomain(scope == "domain"));
            }
            for edit in edits {
                bench.does(Event::Draft(edit));
            }
            bench.adds();
            (bench, its)
        }
        method @ ("connections.tools.approve" | "connections.tools.set") => {
            let its = with(
                server_row("docs", 1),
                json!({ "connection_id": connection }),
            );
            let held = |tool: &Value| {
                with(
                    crate::support::tool("x", 1, "held"),
                    json!({"name": tool["name"], "revision": tool["revision"]}),
                )
            };
            let is_off = params_of["off"] == true;
            let rows: Vec<Value> = match params_of["tools"].as_array() {
                Some(all) => all.iter().map(held).collect(),
                None => {
                    let status = if is_off { "active" } else { "off" };
                    let revision = params_of.get("revision").cloned().unwrap_or("r1".into());
                    let more = json!({"name": params_of["tool"], "revision": revision});
                    vec![with(tool("x", 1, status), more)]
                }
            };
            let mut bench = Bench::new(1);
            bench.opens(0, connection);
            bench.orders.clear();
            bench.does(Event::Front(Some(Front::Tools)));
            bench.hears(
                "connections.overview",
                &overview("d1", std::slice::from_ref(&its)),
            );
            bench.hears("connections.tools", &tools(&rows));
            if method.ends_with("approve") {
                let stamp = bench.tools().approve.stamp;
                bench.does(Event::Approve(stamp));
            } else {
                let key = bench.tools().others[0].key.clone().expect("a revision");
                bench.does(Event::SwitchTool(key, !is_off));
            }
            (bench, its)
        }
        "connections.ask_for_access.set" => {
            let on = params_of["on"] == true;
            let more = json!({"connection_id": connection, "ask_for_access": !on});
            let its = with(row(connection), more);
            let mut bench = Bench::opened(&its, &policies(&[], &[]));
            bench.does(Event::AskForAccess(on));
            (bench, its)
        }
        _ => return None,
    };
    let call = bench.goes_out(&its);
    if is_ours {
        assert_eq!(
            params(&call.params),
            *params_of,
            "what is sent is what was recorded"
        );
    }
    assert_eq!(
        call.operation.name(),
        request["method"],
        "and with the same call"
    );
    // Where the recording has a check of the person, the phone knew that there would be one.
    if exchange.get("check").is_some() {
        assert!(call.may_ask_the_person);
    }
    let reply = &exchange["reply"];
    // Some samples have the bare answer, without the frame around it.
    let body = reply.get("body").unwrap_or(reply).to_string();
    if reply["type"] == "Error" {
        let detail = reply["body"].get("detail").map(Value::to_string);
        let code = reply["body"]["code"].as_str().expect("a code");
        let detail = detail.as_ref().map(String::as_bytes);
        bench.does(Event::Ended(
            call.id,
            End::Refused {
                code,
                detail,
                message: reply["body"]["message"].as_str(),
            },
        ));
    } else {
        bench.does(Event::Ended(call.id, End::Answer(body.as_bytes())));
    }
    Some(format!("  {:?} -> {:?}", call.operation, bench.state()))
}

/// The recorded watch of a phone: it begins with the digest of the list, and a notice reads the list anew.
#[test]
fn the_recorded_watch_of_a_phone() {
    let watch = sample("connections-app-v1.25/phone-watch.json");
    let list = sample("connections-app-v1.25/phone-overview.json");
    let mut bench = Bench::new(1);
    bench.does(Event::Front(Some(Front::List)));
    bench.hears("connections.overview", &list["reply"]["body"]);
    let [
        Order::Watch {
            id,
            operation,
            params: sent,
            ..
        },
    ] = &bench.orders[..]
    else {
        panic!("{:?}", bench.orders);
    };
    assert_eq!(*operation, watch["request"]["method"]);
    assert_eq!(params(sent), watch["request"]["params"]);
    let id = *id;
    let notice = watch["frames"][0]["body"].to_string();
    bench.does(Event::Notice(id, notice.as_bytes()));
    assert_eq!(bench.asked(), ["connections.overview"]);
}

/// The person adds the permissions on the computer, and the page hears of it. Both recordings have zeros in place of their
/// digests, so the list gets another one here: with the same, nothing would be new.
#[test]
fn the_recorded_notice_after_a_permission_was_added() {
    let list = sample("connections-missing-scopes-v1/overview.json");
    let after = sample("connections-missing-scopes-v1/watch-permission-added.json");
    let mut bench = Bench::new(1);
    bench.opens(0, "plugin-cortexkit__google_gmail");
    let before = with(list, json!({"digest": "sha256:1"}));
    bench.hears("connections.overview", &before);
    let facts = |bench: &Bench| bench.page().facts.expect("it's there");
    assert_eq!(facts(&bench).state, State::Active);
    assert_eq!(facts(&bench).lacks_access.expect("two").names.len(), 2);
    let watch = (bench.orders.iter()).find_map(|order| match order {
        Order::Watch { id, .. } => Some(*id),
        _ => None,
    });
    let notice = after["frame"]["body"].to_string();
    bench.does(Event::Notice(watch.expect("a watch"), notice.as_bytes()));
    bench.hears("connections.overview", &after["overview"]);
    assert_eq!(facts(&bench).lacks_access, None);
}

/// The requests for reading.
#[test]
fn the_recorded_questions_are_ours() {
    let mut count = 0;
    let mut look = |exchange: &Value| {
        let request = &exchange["request"];
        let (front, connection) = match request["method"].as_str() {
            Some("connections.tools") => (Front::Tools, &request["params"]["connection_id"]),
            Some("policies.list") => (Front::Connection, &request["params"]["connection_id"]),
            _ => return,
        };
        let connection = connection.as_str().expect("an id");
        let mut bench = Bench::new(1);
        bench.opens(0, connection);
        bench.orders.clear();
        bench.does(Event::Front(Some(front)));
        bench.hears("connections.overview", &overview("d1", &[row(connection)]));
        let ask = bench.take(request["method"].as_str().expect("a method"));
        assert_eq!(params(&ask.params), request["params"]);
        count += 1;
    };
    for file in ["tools", "phone-tools-held", "phone-tools-pinned"] {
        look(&sample(&format!("connections-app-v1.25/{file}.json")));
    }
    for (file, name) in [
        ("app-ops", "policies_list"),
        ("unavailable-actions", "policies_list"),
        ("wildcard-action-rule", "policies_list"),
        ("rule-id-join", "policies_list_before"),
    ] {
        look(&sample(&format!("person-action-rules-v1.12/{file}.json"))[name]);
    }
    assert_eq!(count, 7);
}

/// The id of a rule is the same in the list of the permissions, so removing it there removes it here.
#[test]
fn a_recorded_rule_is_removed_under_its_own_id() {
    let sample = sample("person-action-rules-v1.12/rule-id-join.json");
    let its = row("shared");
    let mut bench = Bench::opened(&its, &sample["policies_list_before"]["reply"]["body"]);
    let rules = bench.policies().rules;
    let removed = &sample["permissions_revoke"]["request"]["params"]["id"];
    let gone = rules
        .iter()
        .find(|rule| *rule.id == *removed.as_str().unwrap())
        .unwrap();
    let grants = &sample["permissions_list_before"]["reply"]["body"]["result"]["grants"];
    let all = grants.as_array().unwrap().iter();
    let offered: Vec<_> = all
        .map(|grant| {
            let asks_the_person = grant["effect"] == "deny";
            (
                grant["id"].as_str().unwrap().into(),
                Removal::Offered { asks_the_person },
            )
        })
        .collect();
    assert_eq!(offered.len(), rules.len());
    bench.does(Event::Removals(key(0), offered));
    bench.orders.clear();
    bench.does(Event::RemoveRule {
        rule: gone.id.clone(),
        stamp: gone.stamp,
    });
    assert!(
        matches!(&bench.orders[..], [Order::Remove { rule, .. }] if **rule == *removed.as_str().unwrap())
    );
    bench.does(Event::Removals(
        key(0),
        vec![(gone.id.clone(), Removal::Underway)],
    ));
    bench.does(Event::Removals(key(0), vec![]));
    bench.hears(
        "policies.list",
        &sample["policies_list_after"]["reply"]["body"],
    );
    let left: Vec<_> = bench
        .policies()
        .rules
        .iter()
        .map(|rule| rule.id.clone())
        .collect();
    assert_eq!(left.len(), rules.len() - 1);
    assert!(!left.contains(&gone.id));
}
