//! The recorded answers, as whole pages in a text that a person can read through.

use std::{fmt::Write, fs, path::Path};

use crate::support::*;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(folder: &str, file: &str) -> Value {
    let path = root().join("fixtures").join(folder).join(file);
    serde_json::from_slice(&fs::read(&path).expect("a sample")).expect("JSON")
}

#[test]
fn overview_names_the_installer_without_opening_the_flow() {
    let mut phone = Phone::new(1);
    let owner = "agent_0123456789abcdef";
    let recording = read("flows-phone-v1", "overview-catalog-update-open.json");
    let frame = json!({"frame": "snapshot", "digest": "d", "body": recording});
    phone.is_told(0, &bytes(&frame));
    let card = |phone: &Phone| {
        phone
            .page(home())
            .0
            .into_iter()
            .find_map(|line| match line.shows {
                Shows::Automation(card, _) => Some(card),
                _ => None,
            })
            .expect("standalone flow")
    };
    assert_eq!(
        card(&phone).installed_by.as_ref().map(|id| id.as_str()),
        Some(owner)
    );
    assert_eq!(card(&phone).installer_name, None);

    phone
        .all
        .set_fonsos(vec![fonso(owner, "Harbour", 0, InWorkspace::None)]);
    assert_eq!(card(&phone).installer_name.as_deref(), Some("Harbour"));
    assert!(!phone.asks.iter().any(|ask| ask.operation == "flow.details"));

    let recording = read("flows-phone-v1", "overview.json");
    let frame = json!({"frame": "snapshot", "digest": "another", "body": recording});
    phone.is_told(0, &bytes(&frame));
    let (lines, _) = phone.page(home());
    let global = lines
        .iter()
        .find_map(|line| match &line.shows {
            Shows::Automation(card, _) if card.key.id.as_ref() == "flow-phone-global" => Some(card),
            _ => None,
        })
        .expect("global flow");
    assert_eq!(
        (&global.installed_by, &global.installer_name),
        (&None, &None)
    );
}

/// `pages.txt` has what the pages make of each sample. After a change that is meant,
/// `PHONE_AUTOMATIONS_PAGES=write` writes the file anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let mut pages = String::new();
    let mut count = 0;
    for folder in [
        "flows-phone-v1",
        "flows-phone-v1.13",
        "flows-phone-v1-key-wait-pretag",
        "flows-phone-v1-connect-needed-pretag",
        "flows-phone-v1-moved",
        "flows-phone-v1-instance-titles-pretag",
        WATCH,
        "made-up",
    ] {
        let sums = root().join("fixtures").join(folder).join("SHA256SUMS");
        let sums = fs::read_to_string(sums).expect("the list of the samples");
        // The answer to `flow.display` is for other services. A phone never asks for it.
        let is_ours = |file: &&str| !file.starts_with("display");
        for file in sums.lines().map(|line| &line[66..]).filter(is_ours) {
            count += 1;
            writeln!(pages, "== {folder}/{file}").unwrap();
            let sample = read(folder, file);
            let page = if folder == WATCH && file != "overview-only-removed.json" {
                from_the_watch(file, &sample)
            } else {
                shown(file, &sample)
            };
            pages.push_str(&page);
            pages.push('\n');
        }
    }
    assert!(count >= 133, "{count}");
    let path = root().join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_AUTOMATIONS_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
        print!("{pages}");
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

/// The same without what says why, as an older service answers.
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

/// Newer services say why, beside everything else. That takes nothing away from what a page shows today.
#[test]
fn an_answer_with_causes_shows_the_same_page() {
    const SET: &str = "flows-causes-v1-pretag";
    let mut seen = 0;
    let mut same = |name: &str, with: &Value, before: &Value| {
        assert!(with.to_string().contains("\"causes\""), "{name}");
        assert!(!before.to_string().contains("\"causes\""), "{name}");
        assert_eq!(shown(name, with), shown(name, before), "{name}");
        seen += 1;
    };
    for file in [
        "phone.json",
        "phone-moved.json",
        "catalog-keys.json",
        "catalog-connect.json",
    ] {
        for (name, sample) in read(SET, file).as_object().expect("answers") {
            same(name, sample, &without_causes(sample));
        }
    }
    let details = read(SET, "phone-card.json");
    same("details-card", &details, &without_causes(&details));
    let before = read(SET, "phone-extra-legacy.json");
    for (name, sample) in read(SET, "phone-extra.json").as_object().expect("answers") {
        same(name, sample, &before[name]);
    }
    assert!(seen > 25, "{seen}");

    // The change builds on the first frame of the older recording, and leads to the snapshot beside it.
    let watch = read(SET, "watch.json");
    let first = read(WATCH, "snapshot.json");
    assert_eq!(watch["changes"]["base"], first["digest"]);
    let after = |frames: &[&Value], end: &Value| {
        let mut phone = Phone::new(1);
        for frame in frames {
            phone.is_told(0, &bytes(frame));
        }
        let mut to = String::new();
        write_page(&mut to, &phone);
        let code = end["code"].as_str().expect("a code");
        phone.watch_ends(0, WatchEnd::Refused(code));
        writeln!(to, "{:?}", phone.notes()).unwrap();
        to
    };
    let changed = after(&[&first, &watch["changes"]], &watch["error"]);
    let older = without_causes(&watch);
    assert_eq!(
        changed,
        after(&[&first, &older["changes"]], &older["error"])
    );
    assert_eq!(changed, after(&[&watch["snapshot"]], &watch["error"]));
    assert_ne!(changed, after(&[&first], &watch["error"]));
}

/// The frames of one watch with changes, and refusals to open one.
const WATCH: &str = "flows-overview-watch-v2";

fn from_the_watch(file: &str, sample: &Value) -> String {
    let mut to = String::new();
    let mut phone = Phone::new(1);
    if let Some(refusal) = sample.get("error") {
        phone.watch_ends(
            0,
            WatchEnd::Refused(refusal["code"].as_str().expect("a code")),
        );
        let next = match &phone.watches[..] {
            [(_, _, params)] => format!("it's opened with {params}"),
            _ => {
                let _ = phone.takes(0, "flow.overview", "{}");
                "the list is read".to_owned()
            }
        };
        writeln!(to, "{next}, {:?}", phone.notes()).unwrap();
        return to;
    }
    // Each one builds on those before it.
    let frames = ["snapshot.json", "changes.json", "fallback-snapshot.json"];
    let last = frames.iter().position(|one| *one == file);
    for frame in &frames[..=last.expect("a frame of the watch")] {
        phone.is_told(0, &bytes(&read(WATCH, frame)));
    }
    write_page(&mut to, &phone);
    writeln!(to, "{:?}", phone.page(home()).1.head).unwrap();
    to
}

/// Some samples have the request around them.
fn answer(sample: &Value) -> &Value {
    sample.get("response").unwrap_or(sample)
}

fn shown(file: &str, sample: &Value) -> String {
    let mut to = String::new();
    if let Some(refusal) = sample.get("error") {
        refused(&mut to, file, refusal["code"].as_str().expect("a code"));
        return to;
    }
    let changes = [
        ("pause", Action::Pause),
        ("resume", Action::Resume),
        ("uninstall", Action::Uninstall),
    ];
    if let Some((_, action)) = changes.into_iter().find(|(name, _)| file.starts_with(name)) {
        changed(&mut to, action, sample);
        return to;
    }
    let mut phone = Phone::new(1);
    if file.contains("watch") {
        watched(&mut to, &mut phone, sample);
        return to;
    }
    let body = answer(sample);
    let rows = body.get("result").unwrap_or(body);
    if file.starts_with("templates") {
        phone.is_told(0, &snapshot("d", &[]));
        phone.answers(0, "flow.templates", "{}", body);
        let view = View::Templates {
            search: String::new(),
        };
        for line in phone.page(view).0 {
            let Shows::Template(card, _) = &line.shows else {
                panic!("a template");
            };
            write_template(&mut to, card);
            let Head::Template(Some(page)) = phone.page(View::Template(card.key.clone())).1.head
            else {
                panic!("its page");
            };
            for one in page.asks_for.iter() {
                writeln!(to, "    asks for {}: {:?}", one.title.as_str(), one.kind).unwrap();
            }
        }
        return to;
    }
    if file.starts_with("details") {
        let id = rows["flow_id"].as_str().expect("an id");
        phone.is_told(0, &snapshot("d", std::slice::from_ref(rows)));
        assert!(phone.all.open(&key(0, id)));
        phone.goes_on();
        phone.answers(0, "flow.details", "", body);
        write_sheet(&mut to, &phone.sheet());
        return to;
    }
    let ids = rows["flows"].as_array().expect("rows").iter();
    let ids: Vec<&str> = ids
        .map(|row| row["flow_id"].as_str().expect("an id"))
        .collect();
    let frame = json!({"frame": "snapshot", "digest": "d", "body": rows});
    phone.is_told(0, &bytes(&frame));
    write_page(&mut to, &phone);
    for id in ids {
        if phone.all.open(&key(0, id)) {
            write_sheet(&mut to, &phone.sheet());
        }
    }
    if rows["removed_count"] != 0 {
        phone.looks(View::Removed);
        if !file.contains("only-removed") {
            let ask = phone.takes(0, "flow.overview", "only_removed");
            phone.hears(ask, Came::Refused("invalid_params"));
        }
        phone.answers(0, "flow.overview", "_removed", body);
        writeln!(to, "removed: {:?}", told(&phone.page(View::Removed).0)).unwrap();
    }
    to
}

fn watched(to: &mut String, phone: &mut Phone, sample: &Value) {
    let params = sample["request"]["params"].as_object().expect("parameters");
    if !params.contains_key("changes") {
        phone.watch_ends(0, WatchEnd::Refused("invalid_params"));
    }
    let frames: Vec<Value> = match sample.get("frames") {
        Some(frames) => frames.as_array().expect("frames").clone(),
        None => vec![sample["snapshot"].clone(), sample["changed"].clone()],
    };
    for frame in frames {
        phone.is_told(0, &bytes(&frame));
        writeln!(to, "after {}:", frame["frame"]).unwrap();
        if frame["frame"] == "hint" {
            phone.answers(0, "flow.overview", "{}", &sample["read"]);
        }
        write_page(to, phone);
    }
    assert_eq!(sample["end"], json!({"body": [], "type": "StreamEnd"}));
    phone.watch_ends(0, WatchEnd::Ended);
    phone.watch(0);
    let last = &sample[if sample.get("changedRead").is_some() {
        "changedRead"
    } else {
        "read"
    }];
    let mut other = Phone::new(1);
    let body = json!({"frame": "snapshot", "digest": "d", "body": last});
    other.is_told(0, &bytes(&body));
    assert_eq!(
        phone.cards(),
        other.cards(),
        "the frames lead to what a reading says"
    );
}

/// Does it with one that isn't so yet, and says yes to the question if there is one.
fn call(phone: &mut Phone, id: &str, action: Action) -> Call {
    let row = if action == Action::Resume {
        paused(id)
    } else {
        flow(id)
    };
    phone.is_told(0, &snapshot("d", &[row]));
    assert!(phone.all.open(&key(0, id)));
    let call = phone.taps(0, id, action).or_else(|| {
        let asked = phone.sheet().asking.expect("a question");
        phone.all.confirm(asked.id)
    });
    call.expect("a call")
}

fn refused(to: &mut String, file: &str, code: &str) {
    let mut phone = Phone::new(1);
    if file.contains("overview") {
        phone.watch_ends(0, WatchEnd::Refused(code));
        writeln!(to, "{:?}", phone.notes()).unwrap();
        return;
    }
    if file.contains("details") {
        phone.is_told(0, &snapshot("d", &[flow("a")]));
        assert!(phone.all.open(&key(0, "a")));
        phone.goes_on();
        let ask = phone.takes(0, "flow.details", "");
        phone.hears(ask, Came::Refused(code));
        writeln!(to, "{:?}", phone.sheet().details).unwrap();
        return;
    }
    let action = if file.contains("enable") || file.contains("resume") {
        Action::Resume
    } else if file.contains("pause") {
        Action::Pause
    } else {
        Action::Uninstall
    };
    let call = call(&mut phone, "a", action);
    phone.ends(&call, End::Refused(code));
    writeln!(to, "{:?}", phone.card(0, "a").tapped).unwrap();
}

fn changed(to: &mut String, action: Action, sample: &Value) {
    let id = sample["flow_id"].as_str().expect("an id");
    let mut phone = Phone::new(1);
    let call = call(&mut phone, id, action);
    phone.ends(&call, End::Answer(&bytes(sample)));
    let card = phone.card(0, id);
    writeln!(to, "{:?}, {:?}", card.standing, card.tapped).unwrap();
}

fn write_page(to: &mut String, phone: &Phone) {
    let (lines, facts) = phone.page(home());
    for note in facts.notes.iter() {
        writeln!(to, "NOTE {note:?}").unwrap();
    }
    for line in &lines {
        match &line.shows {
            Shows::Group(group) => {
                write!(to, "[{}] {} copies", group.title.as_str(), group.copies).unwrap();
                write!(to, " for {} Fonsos, {} failed", group.fonsos, group.failed).unwrap();
                if let GroupKey::Persona { id, .. } = &group.key {
                    let title = group.persona.as_ref().map(TheirWords::as_str);
                    write!(to, ", persona {id} {title:?}").unwrap();
                }
                write_does(to, group.icon.as_deref(), group.does.as_ref());
                for line in phone.page(View::Group(group.key.clone())).0 {
                    write_card(to, card_of(&line));
                }
            }
            _ => write_card(to, card_of(line)),
        }
    }
}

fn write_does(to: &mut String, icon: Option<&str>, does: Option<&TheirWords>) {
    let icon = icon.unwrap_or("-");
    writeln!(to, " | {icon} | {}", does.map_or("-", TheirWords::as_str)).unwrap();
}

fn write_card(to: &mut String, card: &Card) {
    write!(to, "  * {} ({})", name_of(&card.name), card.key.id).unwrap();
    write_does(to, card.icon.as_deref(), card.does.as_ref());
    writeln!(
        to,
        "    {:?}, reaches {:?}, version {:?}",
        card.standing, card.reaches, card.version
    )
    .unwrap();
    if let Some(run) = &card.last_run {
        writeln!(to, "    last run {:?} at {}", run.outcome, run.at).unwrap();
    }
    if let Some(update) = &card.update {
        writeln!(to, "    update: {update:?}").unwrap();
    }
    if let Some(hold) = &card.hold {
        writeln!(to, "    hold: {hold:?}").unwrap();
    }
    for words in card.words.iter() {
        writeln!(to, "    words: {}", words.as_str()).unwrap();
    }
    writeln!(to, "    {:?}", card.offer).unwrap();
}

fn write_sheet(to: &mut String, sheet: &Sheet) {
    writeln!(to, "SHEET").unwrap();
    write_card(to, &sheet.card);
    writeln!(to, "    came from {:?}", sheet.came_from).unwrap();
    let line = sheet.fires.line.as_ref().map(TheirWords::as_str);
    writeln!(to, "    runs {:?}, {line:?}", sheet.fires.on).unwrap();
    if sheet.ends_with_first_match || sheet.ends_at.is_some() {
        let first = sheet.ends_with_first_match;
        writeln!(
            to,
            "    ends at {:?}, with the first match: {first}",
            sheet.ends_at
        )
        .unwrap();
    }
    if let Some(by) = &sheet.kept_by {
        writeln!(to, "    kept by {by:?}").unwrap();
    }
    for key in sheet.keys.iter() {
        writeln!(to, "    needs {key:?}").unwrap();
    }
    let Details::Here(full) = &sheet.details else {
        writeln!(to, "    details: {:?}", sheet.details).unwrap();
        return;
    };
    assert_eq!(full.unreadable, 0);
    let words = |words: &Option<TheirWords>| words.as_ref().map(|one| one.as_str().to_owned());
    writeln!(to, "    changes: {:?}", words(&full.changes)).unwrap();
    writeln!(to, "    explanation: {:?}", words(&full.explanation)).unwrap();
    for run in full.runs.iter() {
        writeln!(to, "    {run:?}").unwrap();
    }
    for install in full.installs.iter() {
        writeln!(to, "    {install:?}").unwrap();
    }
    let manifest = full
        .manifest
        .as_ref()
        .map_or(0, |text| text.as_str().lines().count());
    writeln!(to, "    manifest: {manifest} lines").unwrap();
}

fn write_template(to: &mut String, card: &TemplateCard) {
    write!(to, "  * {} ({})", card.title.as_str(), card.key).unwrap();
    write_does(to, card.icon.as_deref(), card.does.as_ref());
    writeln!(
        to,
        "    version {:?}, {} made, by {:?}",
        card.version, card.made, card.makers
    )
    .unwrap();
}
