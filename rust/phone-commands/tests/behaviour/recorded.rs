//! Every recorded answer, from the bytes to the page. What the phone makes of each stands in `recorded.txt`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use phone_commands::{Came, Chat, Doing, Event, How, PressId, RunEnd};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::said;
use crate::support::{Phone, SECOND, STUDIO, came, folder, params};

const RELAYED: &str = "phone-commands-v4";
const OF_THE_SERVICE: &str = "mc-user-commands-samples-v13";
const SECTION: &str = "mc-app-read-samples-v42";
const ABOUT_THE_CHAT: &str = "chat-commands-v1";

fn text(set: &str, name: &str) -> String {
    let path = folder().join("fixtures").join(set).join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn json_of(set: &str, name: &str) -> Value {
    params(&text(set, name))
}

/// The names of all answers of a folder, in their order.
fn answers(set: &str) -> Vec<String> {
    let files = fs::read_dir(folder().join("fixtures").join(set)).expect("the folder is there");
    let names = files.map(|file| file.expect("it can be listed").file_name());
    let names = names.map(|name| name.into_string().expect("plain names"));
    // What a Fonso's own tool says about a proposal never comes to a phone.
    let is_a_tools = |name: &str| name.starts_with("keeper-");
    let is_answer = |name: &String| {
        name.ends_with(".json") && !name.ends_with(".request.json") && !is_a_tools(name)
    };
    let names: BTreeSet<_> = names.filter(is_answer).collect();
    names.into_iter().collect()
}

#[test]
fn the_samples_are_the_ones_that_were_given_out() {
    for set in [RELAYED, OF_THE_SERVICE, SECTION, ABOUT_THE_CHAT] {
        let listed: BTreeSet<_> = text(set, "SHA256SUMS")
            .lines()
            .map(|line| {
                let (sum, name) = line.split_once("  ").expect("a sum and a name");
                let path = folder().join("fixtures").join(set).join(name);
                let found = Sha256::digest(fs::read(&path).expect("it's there"));
                let found: String = found.iter().map(|byte| format!("{byte:02x}")).collect();
                assert_eq!(found, sum, "{set}/{name}");
                name.to_owned()
            })
            .collect();
        for name in answers(set) {
            assert!(listed.contains(&name), "{set}/{name} has no checksum");
        }
    }
}

/// The answer as a computer gives it to the phone: a refusal is no answer.
fn came_of(answer: &Value) -> Came {
    match answer["code"].as_str() {
        Some(code) if answer.get("message").is_some() => Came::Refused {
            code: code.into(),
            detail: answer
                .get("detail")
                .map(|detail| detail.to_string().into_bytes()),
        },
        _ => came(answer),
    }
}

fn end_of(answer: &Value) -> RunEnd {
    match came_of(answer) {
        Came::Answer(body) => RunEnd::Answered(body),
        Came::Refused { code, detail } => RunEnd::Refused { code, detail },
        Came::Nothing => unreachable!("it was recorded"),
    }
}

/// A phone that is about to read this chat's list.
fn at(session: &Value) -> Phone {
    let text = |name: &str| session[name].as_str().expect("a name").to_owned();
    let mut phone = Phone::new();
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(Chat {
        computer: STUDIO.into(),
        harness: text("harness"),
        session: text("session"),
    }));
    phone.event(Event::Quiet);
    phone
}

/// The newest recorded list, and in it the command that this request is about.
fn list_with(request: &Value) -> (Value, Value) {
    let mut list = json_of(RELAYED, "14-list-opencode2.json");
    let entries = list["result"]["commands"].as_array_mut().expect("a list");
    let is_it = |entry: &&Value| {
        entry["module"] == request["module"] && entry["command"]["id"] == request["id"]
    };
    let entry = entries.iter().find(is_it).cloned().unwrap_or_else(|| {
        // The service that nobody has. The phone could only know it from an old list.
        let mut entry = entries[1].clone();
        entry["module"] = request["module"].clone();
        entry["command"]["id"] = request["id"].clone();
        entries.push(entry.clone());
        entry
    });
    (list, entry)
}

/// The recorded request without the values that are the defaults. The computers' own test program has sent them, and a phone doesn't.
fn without_defaults(request: &Value, entry: &Value) -> Value {
    let mut request = request.clone();
    let args = request["args"].as_object_mut().expect("the values");
    for arg in entry["command"]["args"].as_array().expect("the values") {
        let key = arg["key"].as_str().expect("a key");
        if args.get(key) == arg.get("default") {
            args.shift_remove(key);
        }
    }
    request
}

/// Brings the phone to the card of the command that this request is about, right after it was chosen.
fn at_card(request: &Value) -> (Phone, Value) {
    let session = &request["subject"]["session"];
    let mut phone = at(session);
    phone.answers(&json!({ "subject": session }));
    let (list, entry) = list_with(request);
    phone.answers(&list);
    phone.picks(&entry);
    (phone, entry)
}

/// What the phone makes of one answer of Chat Views.
fn relayed(name: &str) -> String {
    let answer = json_of(RELAYED, name);
    let step = name.trim_end_matches(".json");
    let recorded = json_of(RELAYED, &format!("{step}.request.json"));
    let request = recorded["params"].clone();
    match recorded["method"].as_str().expect("a name") {
        "session.details" => {
            let mut phone = at(&request);
            let ask = phone.asked();
            assert_eq!(
                (ask.operation, params(&ask.params)),
                ("session.details", request),
                "{name}"
            );
            phone.hears(ask.id, came_of(&answer));
            let next = crate::support::asks(&phone.said);
            match &next[..] {
                [] => "no commands\n".to_owned(),
                [ask] => {
                    let subject = params(&ask.params)["subject"].clone();
                    assert_eq!(
                        subject["session"], answer["result"]["subject"],
                        "exactly as it came"
                    );
                    format!("asks for the list of {}\n", subject["session"]["runner"])
                }
                more => panic!("{more:?}"),
            }
        }
        "commands.list" => {
            let session = &request["subject"]["session"];
            let mut phone = at(session);
            phone.answers(&json!({ "subject": session }));
            assert_eq!(params(&phone.asked().params), request, "{name}");
            let id = phone.asked().id;
            phone.hears(id, came_of(&answer));
            phone.types("/");
            said::page(&phone.page())
        }
        "commands.preview" => {
            let (mut phone, entry) = at_card(&request);
            let wanted = without_defaults(&request, &entry);
            assert_eq!(params(&phone.asked().params), wanted, "{name}");
            let id = phone.asked().id;
            phone.hears(id, came_of(&answer));
            said::page(&phone.page())
        }
        "commands.run" => {
            let (mut phone, entry) = at_card(&request);
            phone.answers(&json!({"version": request["preview_version"], "available": true}));
            phone.presses(5);
            let run = phone.run();
            let mut ours = json!({
                "module": run.command.service, "id": run.command.id,
                "subject": params(run.subject.get()), "args": params(run.args.get()),
                "preview_version": run.preview,
            });
            // It's made of the press, and only `phone-changes` knows how.
            ours["request_id"] = request["request_id"].clone();
            assert_eq!(ours, without_defaults(&request, &entry), "{name}");
            phone.ends(5, end_of(&answer));
            said::page(&phone.page())
        }
        method => panic!("{name} is about {method}, and nothing here reads that"),
    }
}

/// What the phone makes of something that Magic Context says to Chat Views about one of its commands.
fn of_the_service(name: &str) -> String {
    let answer = json_of(OF_THE_SERVICE, name);
    if name == "describe.json" {
        let entries: Vec<_> = (answer["commands"].as_array().expect("a list").iter())
            .map(|command| json!({"module": "magic-context", "command": command}))
            .collect();
        let mut phone = Phone::with(&entries);
        phone.types("/");
        return said::page(&phone.page());
    }
    let step = name.trim_end_matches(".json");
    let entry = command_of(step);
    let mut phone = Phone::with(std::slice::from_ref(&entry));
    phone.picks(&entry);
    fill(&mut phone, &entry);
    let is_run = answer.get("outcome").is_some();
    // The three refusals were recorded for a run and for a preview alike.
    if is_run {
        phone.answers(&json!({"version": "v1", "available": true}));
        phone.presses(5);
        if phone.card().doing == Some(Doing::Checks) {
            phone.event(Event::Checked(PressId(5), phone_commands::Checked::Yes));
        }
        phone.ends(5, end_of(&answer));
    } else {
        let id = phone.asked().id;
        phone.hears(id, came_of(&answer));
    }
    said::page(&phone.page())
}

/// The command that this sample is about, as if it were one for a chat: the phone doesn't offer the others.
fn command_of(step: &str) -> Value {
    let all = json_of(OF_THE_SERVICE, "describe.json");
    let all = all["commands"].as_array().expect("a list");
    // The ends of a removal were recorded once for all kinds of memories.
    let name = match step.strip_prefix("memory-delete-") {
        Some(end) => format!("project_memory_delete_{end}"),
        None => step.replace('-', "_"),
    };
    let its = all
        .iter()
        .filter(|command| name.starts_with(command["id"].as_str().expect("an id")));
    // The longest one: `dreamer_run_now` and not a shorter one that begins the same.
    let its = its.max_by_key(|command| command["id"].as_str().map(str::len));
    let its = its.or_else(|| {
        // These are the same for every command.
        let of_all = [
            "not-in-subject",
            "unknown-subject",
            "status-unknown-command",
            "preview-stale",
        ];
        assert!(of_all.contains(&step), "{step} is about no command");
        let archive = |command: &&Value| command["id"] == "workspace_memory_archive";
        all.iter().find(archive)
    });
    let mut command = its.expect("it's described").clone();
    command["subject"] = "session".into();
    json!({"module": "magic-context", "command": command})
}

/// Puts something into every value that has no default.
fn fill(phone: &mut Phone, entry: &Value) {
    for arg in entry["command"]["args"].as_array().expect("the values") {
        if arg.get("default").is_some() {
            continue;
        }
        let key = arg["key"].as_str().expect("a key");
        match arg["kind"].as_str() {
            Some("choice") => {
                let chosen = arg["options"][0]["value"].as_str().expect("an option");
                let given = phone_commands::Given::Choice(chosen.into());
                phone.event(Event::Set {
                    key: key.into(),
                    given,
                });
            }
            _ => phone.sets(key, "1"),
        }
    }
    if crate::support::asks(&phone.said).is_empty() {
        phone.wait(SECOND);
    }
}

fn of_the_section(name: &str) -> String {
    let sample = json_of(SECTION, name);
    let request = &sample["request"]["params"];
    if sample["request"]["method"] == "context.watch" {
        // Only a hint to read again, with the same three names.
        let mut phone = at(&request["sessions"][0]);
        phone.answers(&json!({"subject": request["sessions"][0]}));
        let (list, _) = list_with(&json!({"module": "aft", "id": "status"}));
        phone.answers(&list);
        let wish = phone
            .commands
            .wants_summary()
            .expect("it's a chat of Magic Context");
        assert_eq!(params(wish.names.get()), sample["response"]["sessions"][0]);
        return "a hint for the same names\n".to_owned();
    }
    assert_eq!(request["section"], "summarizer");
    let mut phone = at(&request["session"]);
    phone.answers(&json!({"subject": request["session"]}));
    let (list, entry) = list_with(&json!({"module": "magic-context", "id": "wrapup"}));
    phone.answers(&list);
    let wish = phone
        .commands
        .wants_summary()
        .expect("it's a chat of Magic Context");
    assert_eq!(params(wish.names.get()), request["session"], "{name}");
    let chat = wish.chat.clone();
    let body = sample["response"].to_string().into_bytes();
    phone.event(Event::Summary {
        chat,
        asked: 0,
        body,
    });
    let behind = phone
        .commands
        .summary()
        .map(|summary| said::summary(&summary));
    let mut lines = said::page(&phone.page());
    let _ = writeln!(
        lines,
        "behind the chat: {}",
        behind.as_deref().unwrap_or("nothing")
    );
    phone.picks(&entry);
    let card = phone.card();
    let _ = writeln!(lines, "a new one joins it: {}", card.joins_summary);
    assert_eq!(phone.page().summary, None, "the card says it");
    lines
}

/// All exchanges about "Stop everything" and "Do not disturb", but for those that no phone ever hears of: a caller that isn't Chat Views
/// is refused before anything else.
fn about_the_chat() -> Vec<(String, Value)> {
    let all = json_of(ABOUT_THE_CHAT, "exchanges.json");
    let all = all.as_object().expect("exchanges by their names").iter();
    let of_chat_views = all.filter(|(_, exchange)| exchange["route"].get("caller").is_none());
    of_chat_views
        .map(|(name, exchange)| (name.clone(), exchange.clone()))
        .collect()
}

/// What the phone makes of an answer of Agent Coordination that Chat Views passes on.
fn of_the_chat(name: &str, exchange: &Value, entries: &[Value]) -> String {
    let (reply, params_of_it) = (&exchange["reply"], &exchange["request"]["params"]);
    let method = exchange["request"]["method"].as_str().expect("a name");
    if method == "commands.describe" {
        let mut phone = Phone::with(entries);
        phone.types("/");
        return said::page(&phone.page());
    }
    // Chat Views adds who the caller is, and takes away whose command it is.
    let mut request = params_of_it.clone();
    let its = request.as_object_mut().expect("the parameters");
    its.shift_remove("caller");
    its.insert("module".to_owned(), "prefrontal".into());
    let mut entry = (entries.iter())
        .find(|entry| entry["command"]["id"] == request["id"])
        .cloned();
    let entry = entry.get_or_insert_with(|| {
        // The phone could only know it from an old list.
        let mut entry = entries[0].clone();
        entry["command"]["id"] = request["id"].clone();
        entry
    });
    let session = &request["subject"]["session"];
    let mut phone = at(session);
    phone.answers(&json!({ "subject": session }));
    phone.answers(&json!({ "commands": [entry.clone()] }));
    phone.picks(entry);
    let wanted = without_defaults(&request, entry);
    let until = &wanted["args"]["until"];
    if !until.is_null() {
        // A phone can only give one of the options. The recorded switch in place of one stands for any value that isn't taken.
        let chosen = until.as_str().unwrap_or("one_hour").to_owned();
        phone.event(Event::Set {
            key: "until".into(),
            given: phone_commands::Given::Choice(chosen),
        });
        phone.wait(SECOND);
    }
    let ask = phone.asked();
    let is_a_phones = until.is_null() || until.is_string();
    if method == "commands.preview" {
        assert!(!is_a_phones || params(&ask.params) == wanted, "{name}");
        phone.hears(ask.id, came_of(reply));
        return said::page(&phone.page());
    }
    assert_eq!(method, "commands.run", "{name}");
    let preview = json!({"version": request["preview_version"], "available": true});
    phone.hears(ask.id, came(&preview));
    phone.presses(5);
    let run = phone.run();
    let ours = json!({
        "module": run.command.service, "id": run.command.id,
        "subject": params(run.subject.get()), "args": params(run.args.get()),
        "preview_version": run.preview, "request_id": request["request_id"],
    });
    assert_eq!(ours, wanted, "{name}");
    phone.ends(5, end_of(reply));
    said::page(&phone.page())
}

/// To make the file anew, run this test with `PHONE_COMMANDS_WRITES=1`, and read the difference.
#[test]
fn what_the_phone_makes_of_every_recorded_answer() {
    let mut all = String::new();
    let mut add = |set: &str, name: &str, said: String| {
        let _ = writeln!(all, "== {set}/{name}\n{said}");
    };
    for name in answers(RELAYED) {
        add(RELAYED, &name, relayed(&name));
    }
    for name in answers(OF_THE_SERVICE) {
        add(OF_THE_SERVICE, &name, of_the_service(&name));
    }
    for name in answers(SECTION) {
        add(SECTION, &name, of_the_section(&name));
    }
    let exchanges = about_the_chat();
    let entries: Vec<_> = (exchanges[0].1["reply"]["commands"].as_array())
        .expect("the first one describes the commands")
        .iter()
        .map(|command| json!({"module": "prefrontal", "command": command}))
        .collect();
    for (name, exchange) in &exchanges {
        add(ABOUT_THE_CHAT, name, of_the_chat(name, exchange, &entries));
    }
    let path = folder().join("tests/behaviour/recorded.txt");
    if std::env::var_os("PHONE_COMMANDS_WRITES").is_some() {
        fs::write(&path, &all).expect("it can be written");
    }
    let kept = fs::read_to_string(Path::new(&path)).unwrap_or_default();
    let mut kept = kept.split("== ");
    for ours in all.split("== ") {
        assert_eq!(
            ours,
            kept.next().unwrap_or("nothing"),
            "see the first line for the sample"
        );
    }
    assert_eq!(kept.next(), None, "a sample is gone");
}

/// The same answer as before comes to the same run, byte for byte. So a repeat can't change what stands there.
#[test]
fn a_repeat_brings_the_same_end() {
    let (first, repeat) = ("11-run-flush-scheduled.json", "12-run-flush-repeat.json");
    assert_eq!(text(RELAYED, first), text(RELAYED, repeat));
    let requests =
        [first, repeat].map(|name| json_of(RELAYED, &name.replace(".json", ".request.json")));
    assert_eq!(requests[0], requests[1]);
}

#[test]
fn a_scheduled_run_is_not_told_as_done() {
    let answer = json_of(RELAYED, "11-run-flush-scheduled.json");
    let entry = crate::support::entry("flush", "Flush", &["reversible"], json!([]));
    let mut phone = Phone::with_card(&entry, &crate::support::beds("v1", 3));
    phone.presses(5);
    phone.ends(5, end_of(&answer));
    assert_eq!(phone.page().end.expect("it has ended").how, How::Scheduled);
}
