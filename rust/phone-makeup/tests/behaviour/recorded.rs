//! Every recorded answer, as whole pages in a text that a person can read through.

use std::{fmt::Write, fs, path::Path};

use crate::support::*;

/// `pages.txt` has what the page makes of each recorded answer. After a change that is meant, `PHONE_MAKEUP_PAGES=write` writes the
/// file anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let mut pages = String::new();
    let mut count = 0;
    for (name, operation, reply) in answers() {
        let mut phone = Phone::closed(Answers::default());
        phone.event(Event::Opens(tab_of(operation)));
        if operation == "ability_access.choices" {
            // The choices belong to an ability that is on.
            phone.answers.abilities = json!({"abilities": [ability("one", true)]});
            let list = phone.takes_read("ability_access.list");
            let body = phone.answers.abilities.clone();
            phone.answer(&list, &body);
            phone.event(Event::OpensAbility {
                id: "one".into(),
                is_open: true,
            });
        }
        let read = phone.takes_read(operation);
        let answer = reply.to_string();
        let came = match (reply["code"].as_str(), reply.get("result")) {
            (Some(code), None) => Came::Refused { code, detail: None },
            _ => Came::Answer(answer.as_bytes()),
        };
        phone.event(Event::Heard(read.id, came));
        count += 1;
        writeln!(pages, "== {name}").unwrap();
        if let Some(frame) = phone
            .frame
            .as_ref()
            .and_then(|frame| frame.refused.as_ref())
        {
            writeln!(pages, "refused: {frame}").unwrap();
        }
        let tabs: &[Tab] = match operation {
            "agent.configuration" => &[Tab::Tools, Tab::Flows, Tab::Skills],
            operation => &[tab_of(operation)],
        };
        for tab in tabs {
            let lines = phone.rows(*tab);
            // One of the lists is far longer than what it shows.
            let most = if lines.len() > 60 { 8 } else { lines.len() };
            for line in lines.iter().take(most) {
                write_row(&mut pages, &line.row);
            }
            if most < lines.len() {
                writeln!(pages, "  … {} rows", lines.len()).unwrap();
            }
        }
        pages.push('\n');
    }
    assert!(count > 60, "{count}");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_MAKEUP_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "another page:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

fn tab_of(operation: &str) -> Tab {
    match operation {
        "worker.roles" => Tab::Workers,
        "plugin_access.list" => Tab::Plugins,
        "ability_access.list" | "ability_access.choices" => Tab::Abilities,
        "project.get_pack" => Tab::Memory,
        _ => Tab::Tools,
    }
}

/// The name of each recorded answer to a question of the page, the operation, and the answer.
fn answers() -> Vec<(String, &'static str, Value)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let list = fs::read_to_string(root.join("SHA256SUMS")).expect("the list of the samples");
    let mut found = Vec::new();
    for file in list
        .lines()
        .map(|line| &line[66..])
        .filter(|file| file.ends_with(".json"))
    {
        let bytes = fs::read(root.join(file)).expect("a sample");
        let value: Value = serde_json::from_slice(&bytes).expect("JSON");
        let name = file.trim_end_matches(".json");
        if let Some(stem) = name.strip_suffix(".reply") {
            let operation = match stem.rsplit('/').next().unwrap_or_default() {
                it if it.starts_with("choices") => "ability_access.choices",
                it if it.starts_with("list") || it == "calendar-use" => "ability_access.list",
                "operator_authority_required" => "ability_access.list",
                it if it.starts_with("ability_store") || it == "ability_nothing_to_pick" => {
                    "ability_access.choices"
                }
                _ => continue,
            };
            if !stem.ends_with("calendar-use") {
                found.push((name.to_owned(), operation, value));
            }
        } else if file.starts_with("worker-roles-v1/") {
            found.push((
                name.to_owned(),
                "worker.roles",
                json!({"result": value["result"]}),
            ));
        } else if file == "shared-permissions-writing-v1/access-list.json" {
            found.push((
                name.to_owned(),
                "plugin_access.list",
                value["reply"].clone(),
            ));
        } else if file.starts_with("plugin-access-v1/list") {
            walk_lists(name, &value, &mut found);
        } else {
            walk(name, &value, &mut found);
        }
    }
    found
}

fn walk_lists(name: &str, value: &Value, found: &mut Vec<(String, &'static str, Value)>) {
    if value["result"]["plugins"].is_array() || value["error"]["code"].is_string() {
        found.push((name.to_owned(), "plugin_access.list", value.clone()));
    } else if let Some(members) = value.as_object() {
        for (key, value) in members {
            walk_lists(&format!("{name}#{key}"), value, found);
        }
    }
}

fn walk(name: &str, value: &Value, found: &mut Vec<(String, &'static str, Value)>) {
    let method = value["request"]["method"]
        .as_str()
        .or(value["method"].as_str());
    let method = method.or(value["op"].as_str());
    if let (Some(method), Some(reply)) = (method, value.get("reply")) {
        for operation in ["agent.configuration", "project.get_pack"] {
            if method == operation {
                found.push((name.to_owned(), operation, reply.clone()));
            }
        }
        return;
    }
    match value {
        Value::Object(members) => {
            for (key, value) in members {
                walk(&format!("{name}#{key}"), value, found);
            }
        }
        Value::Array(items) => {
            for (place, value) in items.iter().enumerate() {
                walk(&format!("{name}#{place}"), value, found);
            }
        }
        _ => {}
    }
}

fn mark(checked: Option<bool>, is_locked: bool, can_change: bool) -> &'static str {
    match (checked, is_locked, can_change) {
        (None, ..) => "[?]",
        (Some(true), true, _) => "[L]",
        (Some(false), true, _) => "[l]",
        (Some(true), _, true) => "[x]",
        (Some(false), _, true) => "[ ]",
        (Some(true), ..) => "(x)",
        (Some(false), ..) => "( )",
    }
}

fn write_row(to: &mut String, row: &Row) {
    let text = match row {
        Row::Group { count, on } => return writeln!(to, "# count {count:?}, on {on:?}").unwrap(),
        Row::Tool(row) => {
            let mark = mark(row.checked, row.is_locked, row.can_change);
            format!(
                "{mark} {} | {:?} {:?} {:?}",
                row.name, row.way, row.state, row.service
            )
        }
        Row::Flow(row) => {
            let mark = mark(Some(row.checked), row.is_locked, row.can_change);
            let need = &row.need;
            format!(
                "{mark} {} | {:?} {need:?} with {:?}",
                row.name, row.state, row.comes_with
            )
        }
        Row::Skill(row) => {
            let lock = if row.is_locked { "locked, " } else { "" };
            let (back, confirm) = (row.back_to, row.confirm);
            let why = (&row.reason_code, &row.reason, row.needs_a_reason);
            format!(
                "{} ({}) | {lock}{:?} of {:?}, back {back:?}, {confirm:?}, {:?}, {why:?}, {:?}",
                row.title, row.source.label, row.chosen, row.offered, row.need, row.shortcut
            )
        }
        Row::Plugin(row) => {
            let mark = mark(row.checked, false, row.can_change);
            let where_ = if row.is_shared {
                ", on all computers"
            } else {
                ""
            };
            format!("{mark} {} | {:?}{where_}", row.name, row.problem)
        }
        Row::Ability(row) => {
            let mark = mark(row.checked, false, row.can_change);
            let (unavailable, reads) = (&row.unavailable, &row.reads);
            format!(
                "{mark} {} | {unavailable:?}, reads {reads:?}, {:?}",
                row.title, row.note
            )
        }
        Row::Choice(row) => {
            let mark = mark(Some(row.is_picked), false, true);
            format!("  {mark} {} | {:?}", row.label, row.detail)
        }
        other => format!("{other:?}"),
    };
    writeln!(to, "  {text}").unwrap();
}

/// A notice of the watch is about one Fonso.
#[test]
fn service_connection_checks_record_the_new_wording() {
    let check = |file: &str| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        serde_json::from_slice::<Value>(&fs::read(root.join(file)).unwrap()).unwrap()
    };
    let details = "Connects to mcp.linear.app\nNeeds no sign-in\nIts tools are listed after you connect. Each one asks you first, unless the service says that it only reads.";
    let one = check("shared-permissions-writing-v1/check-one-plugin.json");
    assert_eq!(
        one["reply"]["result"]["card_section"],
        format!("Alpha\n{details}")
    );
    let two = check("shared-permissions-writing-v1/check-two-plugins.json");
    assert_eq!(
        two["reply"]["result"]["card_section"],
        format!("Alpha\n{details}\n\nBeta\n{details}")
    );
    let check = check("plugin-access-v1/check.json");
    assert_eq!(
        check["two_candidates"]["result"]["card_section"],
        format!("Linear\n{details}\n\nNotion\n{details}")
    );
}

#[test]
fn every_recorded_notice_leads_to_a_reading() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut count = 0;
    for file in [
        "agent-configuration-v1/samples.json",
        "agent-configuration-skills-v1/skill-changes.json",
        "agent-configuration-skills-v1/skill-saves.json",
    ] {
        let bytes = fs::read(root.join(file)).expect("a sample");
        let samples: Value = serde_json::from_slice(&bytes).expect("JSON");
        for (name, sample) in samples.as_object().expect("the samples by name") {
            let changed = &sample["reply"]["changed"];
            if sample["request"]["method"] != "agent.configuration_watch" || changed.is_null() {
                continue;
            }
            count += 1;
            let mut ours = fonso();
            ours.id = "agent_00000002".into();
            let mut phone = Phone::closed(Answers::default());
            phone.makeup = Makeup::new(ours, None);
            phone.event(Event::Opens(Tab::Tools));
            phone.answer_all();
            phone.event(Event::Notice(changed.to_string().as_bytes()));
            assert_eq!(
                phone.takes_read("agent.configuration").operation,
                "agent.configuration",
                "{name}"
            );
            let mut other = Phone::open(Tab::Tools);
            other.event(Event::Notice(changed.to_string().as_bytes()));
            assert_eq!(other.reads, [], "{name}: it's about another Fonso");
        }
    }
    assert_eq!(count, 9);
}

/// Made up, because no answer of this section is recorded: it has the members that the iPhone reads.
#[test]
fn the_memory_pack_in_use_is_that_of_the_chat_when_the_project_names_none() {
    let mut phone = Phone::closed(Answers::default());
    phone.event(Event::Opens(Tab::Memory));
    let read = phone.takes_read("project.get_pack");
    assert_eq!(read.params, r#"{"project_id":"project-1"}"#);
    phone.answer(&read, &json!({"state": "unset"}));
    let read = phone.takes_read("session_data.read");
    assert_eq!(
        read.params,
        r#"{"section":"meta","session":{"runner":"broca","harness":"opencode2","session":"ses_1"}}"#
    );
    for (project, expected) in [
        (
            json!({"state": "chosen", "name": "@cortexkit/memory-swe"}),
            Memory::BuiltIn,
        ),
        (
            json!({"state": "chosen", "name": "@example/memory", "version": "2"}),
            Memory::Pack {
                name: "@example/memory".into(),
                version: Some("2".into()),
            },
        ),
        (json!({"state": "unresolved"}), Memory::Unresolved),
        (json!({"state": "conflict"}), Memory::NotInUse),
    ] {
        let mut phone = Phone::closed(Answers::default());
        phone.event(Event::Opens(Tab::Memory));
        let read = phone.takes_read("project.get_pack");
        phone.answer(&read, &json!({"state": "unset"}));
        let read = phone.takes_read("session_data.read");
        phone.answer(
            &read,
            &json!({"state": "ready", "row": {"memory_packs": {"project": project}}}),
        );
        assert_eq!(phone.row(Tab::Memory, &Key::Memory), Row::Memory(expected));
    }
    let mut without = fonso();
    without.project = InProject::None;
    phone.makeup = Makeup::new(without, None);
    phone.event(Event::Opens(Tab::Memory));
    assert_eq!(
        phone.row(Tab::Memory, &Key::Memory),
        Row::Memory(Memory::NoProject)
    );
}
