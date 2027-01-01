//! The recorded runs, as whole pages in a text that a person can read through.

use std::{fmt::Write, fs, path::Path};

use phone_causes::{Language, Piece, View};
use phone_run::{
    Card, Detail, Event, Opens, Order, Over, Rect, Refusal, Run, Shown, Stands, WorkTime,
};
use sha2::{Digest, Sha256};

use crate::support::*;

#[test]
fn recorded_graph_explains_failed_steps_only() {
    let mut sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/work-graph-v1/campaign-slices-masons.json"
    ))
    .unwrap();
    let id = sample["request"]["params"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let nodes = sample["reply"]["result"]["nodes"].as_array_mut().unwrap();
    let running = nodes
        .iter_mut()
        .find(|node| node["state"] == "running")
        .unwrap();
    running["failure"] = json!("This is not a failure.");
    running["causes"] = json!([{"code":"no_model_available", "group":"other"}]);
    let running = running["id"].as_str().unwrap().to_owned();
    let phone = |reply: &Value| {
        let mut phone = Phone {
            run: Run::new(id.as_str()),
            now: 0,
        };
        phone.does(Event::SessionUp);
        let orders = phone.does(Event::InFront(true));
        let [Order::Watch { number, .. }] = orders.as_slice() else {
            panic!("expected a watch");
        };
        let orders = phone.does(Event::WatchEnded {
            number: *number,
            end: phone_run::WatchEnd::NotAllowed,
            code: None,
        });
        phone.is_answered(ask_of(&orders), reply);
        phone
    };
    let view = View {
        module: "prefrontal",
        computer: "studio",
        computer_id: Some("computer-1"),
        clock_ahead: None,
        app_version: "1.2.3",
        language: Language::English,
        names: &(),
        fonso: None,
        may_unlock: false,
        may_install: false,
        changes: false,
        same_again: false,
    };
    let shown = phone(&sample["reply"])
        .shown()
        .with_cause_words(&view, None);
    let card = shown
        .picture
        .cards
        .iter()
        .find(|card| card.id.as_ref() == running)
        .unwrap();
    assert_eq!(card.failure, None);
    assert_eq!(card.cause, None);
    assert!(shown.picture.cards.iter().any(|card| {
        card.failure.as_ref().is_some_and(|failure| {
            failure.as_str()
                == "Its model run ended with an error. provider code server_error; HTTP 500"
        })
    }));

    let mut reply = sample["reply"].clone();
    let index = reply["result"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .position(|node| node["id"] == "execution:x_wg_s2a")
        .unwrap();
    let failure = reply["result"]["nodes"][index]["failure"].clone();
    // The recording has one cause. Give its failed step a second reason to check that only the first is spoken.
    let mut causes = json!([
        {"code":"no_model_available", "group":"other"},
        {"module":"striatum", "code":"project_provider_rule_unusable", "group":"settings"}
    ]);
    reply["result"]["nodes"][index]["causes"] = causes.clone();
    let raw = phone(&reply).shown();
    let shown = raw.with_cause_words(&view, None);
    let card = shown.picture.card("execution:x_wg_s2a").unwrap() as usize;
    let says = |shown: &Shown| shown.picture.cards[card].cause.as_ref().unwrap().clone();
    assert_eq!(
        says(&shown).pieces,
        vec![Piece::Words("No model was available for this task.".into())]
    );
    let german = raw.with_cause_words(
        &View {
            language: Language::German,
            ..view
        },
        Some(&shown),
    );
    assert_eq!(says(&german).language, Language::German);
    assert_eq!(
        shown.picture.cards[card].place,
        german.picture.cards[card].place
    );

    causes[0]["code"] = json!("not_in_the_words");
    for causes in [Some(causes), Some(json!(false)), None] {
        let step = &mut reply["result"]["nodes"][index];
        if let Some(causes) = causes {
            step["causes"] = causes;
        } else {
            step.as_object_mut().unwrap().remove("causes");
        }
        let shown = phone(&reply).shown().with_cause_words(&view, None);
        let step = &shown.picture.cards[card];
        assert!(step.cause.is_none());
        assert_eq!(
            step.failure.as_ref().map(|it| it.as_str()),
            failure.as_str()
        );
    }
}

/// `pages.txt` has the page of each recorded answer. After a change that is meant, `PHONE_RUN_PAGES=write` writes the file anew,
/// and the difference is read like any other code.
#[test]
fn every_recorded_run_shows_its_page() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sums = fs::read_to_string(here.join("fixtures/SHA256SUMS")).expect("the checksums");
    let listed: Vec<(&str, &str)> = sums
        .lines()
        .map(|line| (&line[..64], &line[66..]))
        .collect();
    let mut names: Vec<String> = Vec::new();
    for folder in ["app-read-watch-v1", "work-graph-v1"] {
        for file in fs::read_dir(here.join("fixtures").join(folder)).expect("a folder") {
            let name = file.expect("a file").file_name();
            names.push(format!("{folder}/{}", name.to_str().expect("a name")));
        }
    }
    names.sort();
    assert_eq!(
        listed.iter().map(|(_, name)| *name).collect::<Vec<_>>(),
        names
    );

    let mut pages = String::new();
    for (sum, name) in listed {
        let bytes = fs::read(here.join("fixtures").join(name)).expect("a file");
        let its: String = Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(its, sum, "{name} is another file than the computers have");
        let sample: Value = serde_json::from_slice(&bytes).expect("JSON");
        writeln!(pages, "== {name}\n{}", page(&sample)).expect("a text");
    }
    let path = here.join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_RUN_PAGES").is_ok_and(|what| what == "write") {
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

fn page(sample: &Value) -> String {
    let id = sample["request"]["params"]["id"].as_str().expect("an id");
    let mut phone = Phone {
        run: Run::new(id),
        now: 0,
    };
    phone.does(Event::SessionUp);
    let orders = phone.does(Event::InFront(true));
    let [
        Order::Watch {
            number: watch,
            params,
            ..
        },
    ] = &orders[..]
    else {
        panic!("{orders:?}");
    };
    // The question is exactly the recorded one.
    let params: Value = serde_json::from_str(params).expect("JSON");
    assert_eq!(params, sample["request"]["params"]);
    if sample["hint"].is_object() {
        return hints(phone, *watch, sample);
    }
    if sample["snapshot"].is_object() {
        return snapshots(phone, *watch, sample);
    }
    // A computer without the watch.
    let ended = Event::WatchEnded {
        number: *watch,
        end: phone_run::WatchEnd::NotAllowed,
        code: None,
    };
    let orders = phone.does(ended);
    let [
        Order::Ask {
            number: call,
            params,
            ..
        },
    ] = &orders[..]
    else {
        panic!("{orders:?}");
    };
    let params: Value = serde_json::from_str(params).expect("JSON");
    assert_eq!(params, sample["request"]["params"]);
    let reply = &sample["reply"];
    if let Some(code) = reply["code"].as_str() {
        let refused = Event::Refused {
            number: *call,
            why: Refusal::NotNow,
            code: code.to_owned(),
        };
        assert_eq!(phone.does(refused), []);
        assert_eq!(phone.waits(600 * SECOND), [], "it asks again");
        return format!("{:?}\n", phone.stands());
    }
    phone.is_answered(*call, reply);
    assert_eq!(phone.stands(), Stands::Good);
    shown(&phone.shown())
}

fn snapshots(mut phone: Phone, watch: phone_run::Number, sample: &Value) -> String {
    let mut text = String::new();
    for (notice, read) in [("snapshot", "read"), ("changed", "changedRead")] {
        assert_eq!(sample[notice]["body"], sample[read]);
        assert_eq!(
            sample[notice]["digest"],
            digest(&sample[read]),
            "the digest has another meaning"
        );
        assert_eq!(phone.is_told(watch, &sample[notice]), []);
        assert_eq!(phone.stands(), Stands::Good);
        write!(text, "-- {notice}\n{}", shown(&phone.shown())).expect("a text");
    }
    text
}

fn hints(mut phone: Phone, watch: phone_run::Number, sample: &Value) -> String {
    let call = ask_of(&phone.is_told(watch, &sample["hint"]));
    // The answer is of the recorded length, and the next one waits for as long as that length costs.
    let bytes = sample["readBytes"].as_u64().expect("a length");
    let answer = large("v1", usize::try_from(bytes).expect("a length"));
    phone.is_answered(call, &answer);
    let from = phone.now;
    let mut orders = phone.is_told(watch, &sample["changedHint"]);
    let mut at = from;
    if orders.is_empty() {
        let later = phone.waits(60 * SECOND);
        at = later[0].0;
        orders = vec![later[0].1.clone()];
    }
    ask_of(&orders);
    format!("read at once, and again after {} ms\n", at - from)
}

fn ask_of(orders: &[Order]) -> phone_run::Number {
    let [Order::Ask { number, .. }] = orders else {
        panic!("{orders:?}");
    };
    *number
}

fn shown(shown: &Shown) -> String {
    let picture = &shown.picture;
    let mut text = String::new();
    let whole = &shown.whole;
    let cut = match (whole.is_cut, whole.of_all) {
        (false, _) => String::new(),
        (true, Some(all)) => format!(", cut, of {all}"),
        (true, None) => ", cut".into(),
    };
    writeln!(
        text,
        "{:?} \"{}\": {:?}{}, {} of {} done, {} paused{cut}",
        shown.kind,
        shown.title.as_str(),
        whole.state,
        time(whole.time),
        whole.done,
        whole.steps,
        whole.paused
    )
    .expect("a text");
    let opens = match picture.opens {
        Opens::Card { card } => format!("at \"{}\"", picture.cards[card as usize].name.as_str()),
        Opens::Top { middle } => format!("at the top, around {middle}"),
    };
    writeln!(
        text,
        "{} x {}, opens {opens}",
        picture.width, picture.height
    )
    .expect("a text");
    // A thousand equal cards say no more than the first ones.
    let few = 40;
    for (at, card) in picture.cards.iter().enumerate().take(few) {
        writeln!(text, "{at}: {}", line(card)).expect("a text");
    }
    if picture.cards.len() > few {
        writeln!(text, "and {} more", picture.cards.len() - few).expect("a text");
    }
    for ground in &picture.grounds {
        writeln!(
            text,
            "ground \"{}\" {}",
            ground.name.as_str(),
            rect(&ground.place)
        )
        .expect("a text");
    }
    let dashed = picture.lines.iter().filter(|line| line.is_dashed).count();
    writeln!(text, "{} lines, {dashed} dashed", picture.lines.len()).expect("a text");
    text
}

fn line(card: &Card) -> String {
    let mut text = format!(
        "{} \"{}\" {:?} {:?}{}",
        rect(&card.place),
        card.name.as_str(),
        card.kind,
        card.state,
        time(card.time)
    );
    if let Some(model) = &card.model {
        write!(text, ", {}", model.short()).expect("a text");
    }
    if let Some(effort) = &card.effort {
        write!(text, " · {effort}").expect("a text");
    }
    match &card.detail {
        Some(Detail::Replaced(why)) => write!(text, ", replaced: {why:?}").expect("a text"),
        Some(Detail::Words(words)) => write!(text, ", \"{}\"", words.as_str()).expect("a text"),
        None => {}
    }
    if let Some(reason) = &card.paused_reason {
        write!(text, ", because \"{}\"", reason.as_str()).expect("a text");
    }
    if !card.after.is_empty() {
        write!(text, ", after {:?}", card.after).expect("a text");
    }
    if let Some(ground) = card.ground {
        write!(text, ", on ground {ground}").expect("a text");
    }
    if card.opens.is_some() {
        text.push_str(", opens its chat");
    }
    text
}

fn time(time: WorkTime) -> String {
    match time {
        WorkTime::Since {
            since,
            paused_for: 0,
        } => format!(" since {since}"),
        WorkTime::Since { since, paused_for } => format!(" since {since} less {paused_for} ms"),
        WorkTime::InState(since) => format!(" for the time since {since}"),
        WorkTime::Took { time, .. } => format!(" after {time} ms"),
        WorkTime::Unknown => String::new(),
    }
}

fn rect(place: &Rect) -> String {
    format!(
        "[{} {} {} {}]",
        place.left, place.top, place.width, place.height
    )
}

#[test]
fn the_recorded_refusals_end_the_reading() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/work-graph-v1");
    for (name, over) in [
        ("refused-unknown-id", Over::NoRecord),
        ("refused-non-operator", Over::NotThisPhone),
    ] {
        let sample = fs::read(here.join(format!("{name}.json"))).expect("a file");
        let sample: Value = serde_json::from_slice(&sample).expect("JSON");
        assert_eq!(page(&sample), format!("{:?}\n", Stands::Over(over)));
    }
}
