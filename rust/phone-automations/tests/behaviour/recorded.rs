//! The recorded answers, as whole pages in a text that a person can read through.

use std::{fmt::Write, fs, path::Path};

use crate::support::*;

const CAUSES: &str = "flows-causes-v1-pretag4";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(folder: &str, file: &str) -> Value {
    let path = root().join("fixtures").join(folder).join(file);
    serde_json::from_slice(&fs::read(&path).expect("a sample")).expect("JSON")
}

#[test]
fn template_duration_recording_keeps_all_three_pages() {
    let response = read("flows-phone-v1.15-pretag", "templates.json");
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d1", &[]));
    phone.answers(0, "flow.templates", "{}", &response);
    let (lines, facts) = phone.page(View::Templates {
        search: String::new(),
    });
    assert_eq!(lines.len(), 3, "{:?}", told(&lines));
    assert!(facts.notes.is_empty(), "{:?}", facts.notes);

    let asks_for = |name| {
        let Head::Template(Some(page)) = phone.page(View::Template(text(name))).1.head else {
            panic!("missing template: {name}");
        };
        page.asks_for.clone()
    };
    assert!(asks_for("phone-persona").is_empty());
    let ordinary = asks_for("phone-template");
    assert_eq!(ordinary.len(), 3);
    assert_eq!(
        ordinary[0].kind,
        ParamKind::Choice([TheirWords(text("Quick")), TheirWords(text("Detailed"))].into())
    );
    assert_eq!(
        ordinary[1].kind,
        ParamKind::Number {
            min: Some(1),
            max: Some(5)
        }
    );
    assert_eq!(
        ordinary[2].kind,
        ParamKind::Moment {
            within: Some(86_400)
        }
    );

    let synthetic = asks_for("synthetic-self");
    assert_eq!(synthetic.len(), 1);
    assert_eq!(synthetic[0].title.as_str(), "Check every");
    assert!(synthetic[0].required);
    assert_eq!(
        synthetic[0].kind,
        ParamKind::Duration {
            min: DurationBound {
                count: 5,
                unit: DurationUnit::Minutes
            },
            max: DurationBound {
                count: 1,
                unit: DurationUnit::Days
            },
        }
    );
}

#[test]
fn overview_names_the_installer_without_opening_the_flow() {
    let mut phone = Phone::new(1);
    let owner = "agent_0123456789abcdef";
    let recording = read("flows-phone-v1", "overview-catalog-update-open.json");
    let frame = json!({"frame": "snapshot", "digest": "d", "body": recording});
    phone.is_told(0, &bytes(&frame));
    let card = |phone: &Phone| {
        (phone.cards().into_iter())
            .find(|card| card.installed_by.is_some())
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
    let global = phone.card(0, "flow-phone-global");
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
        "flows-phone-v1-kind-summary-pretag",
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
    assert!(count >= 136, "{count}");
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
fn an_answer_with_causes_keeps_the_same_page_facts() {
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
        for (name, sample) in read(CAUSES, file).as_object().expect("answers") {
            same(name, sample, &without_causes(sample));
        }
    }
    let details = read(CAUSES, "phone-card.json");
    same("details-card", &details, &without_causes(&details));
    let before = read(CAUSES, "phone-extra-legacy.json");
    for (name, sample) in read(CAUSES, "phone-extra.json")
        .as_object()
        .expect("answers")
    {
        same(name, sample, &before[name]);
    }
    assert!(seen > 25, "{seen}");

    // The change builds on the first frame of the older recording, and leads to the snapshot beside it.
    let watch = read(CAUSES, "watch.json");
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

fn cause_view(language: &str) -> phone_causes::View<'static> {
    phone_causes::View {
        module: "basal",
        computer: "studio",
        computer_id: Some("computer-1"),
        clock_ahead: None,
        app_version: "1",
        language: phone_causes::app_language(language),
        names: &(),
        fonso: None,
        may_unlock: false,
        may_install: false,
        changes: false,
        same_again: false,
    }
}

fn read_removed(recording: &Value) -> (Phone, AutomationKey) {
    let mut phone = Phone::new(1);
    let overview = &recording["overview"];
    let body = json!({"flows": [], "removed_count": overview["removed_count"]});
    phone.is_told(
        0,
        &bytes(&json!({"frame": "snapshot", "digest": "d", "body": body})),
    );
    phone.looks(View::Removed);
    phone.answers(0, "flow.overview", "only_removed", overview);
    let (lines, _) = phone.page(View::Removed);
    let card = card_of(&lines[1]);
    assert_eq!(card.standing, Standing::Removed);
    assert_eq!(card.offer, Offer::default());
    (phone, card.key.clone())
}

fn read_removed_details(phone: &mut Phone, key: &AutomationKey, details: &Value) -> Sheet {
    assert!(phone.all.open(key));
    phone.goes_on();
    phone.answers(0, "flow.details", &key.id, details);
    let sheet = phone.sheet();
    assert!(matches!(sheet.details, Details::Here(_)));
    assert_eq!(sheet.card.standing, Standing::Removed);
    assert_eq!(sheet.card.offer, Offer::default());
    sheet
}

#[test]
fn removed_explanations_for_undo_use_the_shared_words() {
    for (file, code) in [
        ("phone-undo-reminder.json", "reminder_skipped_by_undo"),
        ("phone-undo-automation.json", "automation_skipped_by_undo"),
    ] {
        let recording = read(CAUSES, file);
        let (mut phone, key) = read_removed(&recording);
        let sheet = read_removed_details(&mut phone, &key, &recording["details"]);
        let reasons = phone_causes::Reasons::for_code("basal", code).expect(code);
        for language in phone_causes::Language::ALL {
            let view = cause_view(language.tag());
            let expected = reasons.known_sentence(&view).expect(code);
            let mut rows = phone.all.removed_explanations(&key.computer, &view);
            let (on, row) = rows.next().expect("the removed row explains why it ended");
            assert_eq!(on, key);
            assert!(rows.next().is_none());
            let detail = phone.all.standing_explanation(&sheet, &view).unwrap();
            assert_eq!(row.says, expected);
            assert_eq!(row, detail);
            assert!(!row.can_try_again && row.step.is_none() && row.link.is_none());
            assert!(row.help.is_none() && row.command.is_none() && row.details.is_none());
        }
    }
}

#[test]
fn removed_explanations_fall_back_to_the_words_in_each_reply() {
    let recording = read(CAUSES, "phone-undo-reminder.json");
    for causes in [
        json!([{"group": "other", "code": "future_reason"}]),
        json!([{"group": "other"}]),
        json!([]),
        Value::Null,
    ] {
        let mut recording = recording.clone();
        let row = &mut recording["overview"]["flows"][0];
        row["causes"] = causes.clone();
        row["over_reason"] = json!("These are the words in the overview.");
        recording["details"]["causes"] = causes;
        let (mut phone, key) = read_removed(&recording);
        let sheet = read_removed_details(&mut phone, &key, &recording["details"]);
        let view = cause_view("de");
        let (_, row) = phone
            .all
            .removed_explanations(&key.computer, &view)
            .next()
            .unwrap();
        let detail = phone.all.standing_explanation(&sheet, &view).unwrap();
        let words = |text: &str| [phone_causes::Piece::Words(text.into())];
        assert_eq!(
            row.says.pieces,
            words("These are the words in the overview.")
        );
        assert_eq!(
            detail.says.pieces,
            words(recording["details"]["over_reason"].as_str().unwrap())
        );
    }
}

#[test]
fn removed_explanations_are_absent_for_an_ordinary_removal() {
    let mut recording = read(CAUSES, "phone-undo-reminder.json");
    let without_reason = |reply: &mut Value| {
        let reply = reply.as_object_mut().unwrap();
        reply.remove("causes");
        reply.remove("over_reason");
    };
    without_reason(&mut recording["details"]);
    without_reason(&mut recording["overview"]["flows"][0]);
    let (mut phone, key) = read_removed(&recording);
    let sheet = read_removed_details(&mut phone, &key, &recording["details"]);
    let view = cause_view("en");
    assert!(
        phone
            .all
            .removed_explanations(&key.computer, &view)
            .next()
            .is_none()
    );
    assert!(phone.all.standing_explanation(&sheet, &view).is_none());
}

#[test]
fn a_replaced_computer_explains_only_the_automations_it_paused() {
    let fixture = read(CAUSES, "phone-replacement.json");
    let replacement = phone_causes::Reasons::for_code("basal", "computer_replaced").unwrap();
    let rows = fixture["flows"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    let screen = |body: &Value, id: &str| {
        let mut phone = Phone::new(1);
        let frame = json!({"frame":"snapshot", "digest":"d", "body":body});
        phone.is_told(0, &bytes(&frame));
        assert!(phone.all.open(&key(0, id)), "{id}");
        let sheet = phone.sheet();
        (phone, sheet)
    };
    for id in [
        "normal",
        "ownerless",
        "fresh-arrival",
        "person-paused",
        "pending-move",
    ] {
        let (phone, sheet) = screen(&fixture, id);
        let (_, before) = screen(&without_causes(&fixture), id);
        assert_eq!(sheet, before, "{id}: actions and facts");
        for language in phone_causes::Language::ALL {
            let view = cause_view(language.tag());
            let shown = phone.all.standing_explanation(&sheet, &view);
            if matches!(id, "person-paused" | "fresh-arrival") {
                assert!(shown.is_none(), "{id}");
                continue;
            }
            let shown = shown.expect(id);
            assert_eq!(shown.says.language, language);
            let expected = replacement.known_sentence(&view).unwrap();
            assert_eq!(shown.says == expected, id != "pending-move", "{id}");
        }
    }
}

#[test]
fn automation_causes_explain_off_states_without_changing_actions() {
    let fixture = read(CAUSES, "phone-extra.json");
    let rows = &fixture["overview-states"]["flows"];
    for (id, has_old_prose) in [("card-ended", true), ("dispatch-rate", false)] {
        let row = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["flow_id"] == id)
            .unwrap();
        let screen = |row: &Value| {
            let mut phone = Phone::new(1);
            phone.is_told(0, &snapshot("d", std::slice::from_ref(row)));
            assert!(phone.all.open(&key(0, id)));
            let sheet = phone.sheet();
            (phone, sheet)
        };
        let (with, sheet) = screen(row);
        let (old, before) = screen(&without_causes(row));
        assert_eq!(before, sheet);
        let en = with
            .all
            .standing_explanation(&sheet, &cause_view("en"))
            .expect(id);
        let de = with
            .all
            .standing_explanation(&sheet, &cause_view("de"))
            .expect(id);
        assert_ne!(en.says, de.says);
        assert!(
            old.all
                .standing_explanation(&before, &cause_view("en"))
                .is_none()
        );
        assert_eq!(en.details.is_some(), has_old_prose);
        if let Some(details) = en.details {
            assert!(details.contains(row["disabled"]["reason"].as_str().unwrap()));
        }
    }
}

#[test]
fn automation_causes_of_the_last_run_and_each_failed_run_keep_the_runs_error() {
    let fixture = read(CAUSES, "phone-extra.json");
    let mut details = fixture["details-failed"].clone();
    details["runs"][0]["error"] = json!("could not find the rehearsal document");
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("d", &[details.clone()]));
    assert!(phone.all.open(&key(0, "failed")));
    phone.goes_on();
    phone.answers(0, "flow.details", "", &details);
    let sheet = phone.sheet();
    let view = cause_view("en");
    let summary = phone
        .all
        .standing_explanation(&sheet, &view)
        .expect("last_run's cause");
    let (id, trouble) = phone
        .all
        .run_explanations(&view)
        .next()
        .expect("runs[0]'s cause");
    assert_eq!(summary.says, trouble.says);
    assert_eq!(&*id, "run-failed");
    assert!(trouble.details.is_none());
    let Details::Here(full) = sheet.details else {
        panic!("the recorded details");
    };
    assert_eq!(
        full.runs[0].error.as_ref().unwrap().as_str(),
        "could not find the rehearsal document"
    );
}

#[test]
fn resume_after_a_confirmed_card_follows_the_latest_status() {
    let set = "restore-resume-v1-pretag";
    let card = read(set, "card-confirmed.json");
    for next in [
        "waiting-for-key",
        "declined",
        "key-not-granted",
        "expired",
        "cancelled",
    ] {
        let mut phone = Phone::new(1);
        let sent = call(&mut phone, "saved-report", Action::Resume);
        let detail = bytes(&card["enable"]["error"]["detail"]);
        phone.ends(&sent, End::Refused("waiting_for_card", Some(&detail)));
        phone.is_told(0, &snapshot("pending", &[card["overview"].clone()]));
        assert!(phone.all.refused_changes().any(|(_, _, id)| id.is_some()));
        assert!(
            phone
                .all
                .standing_explanation(&phone.sheet(), &cause_view("en"))
                .is_none()
        );
        let row = read(set, &format!("{next}.json"));
        phone.is_told(0, &snapshot("later", &[row["overview"].clone()]));
        assert!(
            phone.all.refused_changes().next().is_none(),
            "{next} should replace the old card link"
        );
        assert_eq!(
            phone
                .all
                .standing_explanation(&phone.sheet(), &cause_view("en"))
                .is_some(),
            next != "cancelled"
        );
    }
}

#[test]
fn a_recorded_row_that_waits_for_the_review_has_no_resume() {
    let set = "restore-rows-v1-pretag";
    let (list, details) = (read(set, "overview.json"), read(set, "details.json"));
    let id = "restore-review-sample";
    let mut phone = Phone::new(1);
    phone.is_told(0, &snapshot("one", &[list["flows"][0].clone()]));
    let expected = &list["flows"][0]["restore"];
    let holds = |phone: &Phone| {
        let row = phone.all.restore_row(&key(0, id)).expect("it waits");
        assert!(row.restore_pending && !row.would_resume);
        assert_eq!(row.run.as_deref(), expected["run"].as_str());
        assert_eq!(row.review_id.as_deref(), expected["review_id"].as_str());
        assert!(!phone.card(0, id).offer.resume);
    };
    holds(&phone);
    assert!(phone.taps(0, id, Action::Resume).is_none());
    assert!(phone.all.open(&key(0, id)));
    phone.goes_on();
    phone.answers(0, "flow.details", "", &details);
    holds(&phone);
    assert!(matches!(phone.sheet().details, Details::Here(_)));
}

#[test]
fn a_resume_reply_cannot_reopen_a_card_after_the_watch_moved_on() {
    let set = "restore-resume-v1-pretag";
    let card = read(set, "card-confirmed.json");
    for next in ["waiting-for-key", "cancelled", "expired"] {
        let mut phone = Phone::new(1);
        let sent = call(&mut phone, "saved-report", Action::Resume);
        phone.is_told(0, &snapshot("pending", &[card["overview"].clone()]));
        let row = read(set, &format!("{next}.json"));
        phone.is_told(0, &snapshot("later", &[row["overview"].clone()]));
        if next == "expired" {
            phone.is_told(0, &snapshot("another-card", &[card["overview"].clone()]));
        }
        let detail = bytes(&card["enable"]["error"]["detail"]);
        phone.ends(&sent, End::Refused("waiting_for_card", Some(&detail)));
        assert!(phone.all.refused_changes().next().is_none(), "{next}");
    }
}

#[test]
fn resume_recorded_rows_show_the_reason() {
    let set = "restore-resume-v1-pretag";
    for name in [
        "card-confirmed",
        "declined",
        "expired",
        "key-not-granted",
        "waiting-for-key",
    ] {
        let sample = read(set, &format!("{name}.json"));
        let mut phone = Phone::new(1);
        phone.is_told(0, &snapshot("d", &[sample["overview"].clone()]));
        assert!(phone.all.open(&key(0, "saved-report")));
        let view = cause_view("en");
        let reasons = phone_causes::Reasons::in_list(&sample["overview"]["causes"]).unwrap();
        assert_eq!(
            phone
                .all
                .standing_explanation(&phone.sheet(), &view)
                .unwrap_or_else(|| panic!("{name}"))
                .says,
            reasons.show_explanation(&view, None).unwrap().says
        );
    }
}

#[test]
fn restored_resume_recordings_keep_the_approval_link_with_its_confirmed_reply() {
    let set = "restore-resume-v1-pretag";
    let mut replies = 0;
    let mut rows = 0;
    for name in [
        "cancelled",
        "card-confirmed",
        "declined",
        "delivery-unconfirmed",
        "expired",
        "key-not-granted",
        "no-request",
        "ordinary-resume",
        "provider-refused",
        "temporarily-unsent",
        "waiting-for-key",
    ] {
        let sample = read(set, &format!("{name}.json"));
        let id = "saved-report";
        if let Some(row) = sample.get("overview") {
            let mut phone = Phone::new(1);
            phone.is_told(0, &snapshot("overview", std::slice::from_ref(row)));
            assert!(phone.all.open(&key(0, id)), "{name}");
            phone.goes_on();
            phone.answers(0, "flow.details", "", &sample["details"]);
            let sheet = phone.sheet();
            assert!(matches!(sheet.details, Details::Here(_)), "{name}");
            assert_eq!(
                phone.card(0, id).offer.resume,
                !matches!(name, "card-confirmed" | "waiting-for-key"),
                "{name}"
            );
            assert!(
                matches!(sheet.card.standing, Standing::Paused { .. }),
                "{name}"
            );
            if row.get("causes").is_none() {
                assert!(
                    phone
                        .all
                        .standing_explanation(&sheet, &cause_view("en"))
                        .is_none(),
                    "{name}"
                );
            }
            rows += 1;
        }
        for result in ["enable", "enable_repeat"]
            .iter()
            .filter_map(|member| sample.get(*member))
        {
            let mut phone = Phone::new(1);
            let sent = call(&mut phone, id, Action::Resume);
            replies += 1;
            if let Some(ok) = result.get("reply") {
                assert_eq!(name, "ordinary-resume");
                phone.ends(&sent, End::Answer(&bytes(ok)));
                continue;
            }
            let error = &result["error"];
            let detail = error.get("detail").map(bytes);
            phone.ends(
                &sent,
                End::Refused(error["code"].as_str().unwrap(), detail.as_deref()),
            );
            let refusal = phone.all.refused_changes().next();
            let link = refusal.and_then(|(_, _, link)| link).map(|id| id.as_str());
            assert_eq!(
                link,
                (name == "card-confirmed").then_some("example-card"),
                "{name}"
            );
            if let Some((_, reasons, _)) = refusal {
                let mut view = cause_view("en");
                view.changes = true;
                let explanation = reasons.show_explanation(&view, None).unwrap();
                assert_eq!(
                    explanation.doubt.is_some(),
                    name == "delivery-unconfirmed",
                    "{name}"
                );
            } else {
                assert!(
                    matches!(name, "provider-refused" | "temporarily-unsent"),
                    "{name}"
                );
                assert!(phone.card(0, id).tapped.is_some());
            }
        }
    }
    assert_eq!((rows, replies), (10, 7));
}

#[test]
fn a_filed_resume_explains_the_wait_without_a_sending_warning() {
    for (code, filed, unknown) in [
        ("waiting_for_card", true, false),
        ("waiting_for_card", false, true),
        ("waiting_for_key", false, false),
    ] {
        let mut detail = serde_json::json!({"causes":[{"code":code,"group":"wait"}]});
        if filed {
            detail["card_filed"] = Value::Bool(true);
            detail["elicitation_id"] = Value::String("el_1".into());
        }
        if unknown {
            detail["causes"][0]["started"] = Value::String("unknown".into());
        }
        let mut phone = Phone::new(1);
        let sent = call(&mut phone, "a", Action::Resume);
        let standing = phone.card(0, "a").standing.clone();
        assert_eq!(sent.operation, "flow.enable");
        phone.ends(&sent, End::Refused(code, Some(&bytes(&detail))));
        let card = phone.card(0, "a");
        assert_eq!(card.standing, standing);
        let (target, reasons, approval) = phone.all.refused_changes().next().unwrap();
        assert_eq!(approval.map(|id| id.as_str()), filed.then_some("el_1"));
        assert_eq!(target, &card.key);
        let mut view = cause_view("en");
        view.changes = true;
        let explanation = reasons.show_explanation(&view, None).unwrap();
        assert_eq!(explanation.doubt.is_some(), unknown);
        assert!(!explanation.can_try_again);
        assert!(explanation.help.is_some());
    }
}

#[test]
fn resume_links_only_to_a_confirmed_approval_on_the_same_automation() {
    let filed = br#"{"card_filed":true,"elicitation_id":"el_123","card_id":"another"}"#;
    for (action, code, detail) in [
        (Action::Pause, "waiting_for_card", &filed[..]),
        (Action::Resume, "waiting_for_key", filed),
        (
            Action::Resume,
            "waiting_for_card",
            br#"{"card_filed":false,"elicitation_id":"el_123"}"#,
        ),
        (
            Action::Resume,
            "waiting_for_card",
            br#"{"elicitation_id":"el_123"}"#,
        ),
        (
            Action::Resume,
            "waiting_for_card",
            br#"{"card_filed":true,"card_id":"el_123"}"#,
        ),
        (
            Action::Resume,
            "waiting_for_card",
            br#"{"card_filed":true,"elicitation_id":" "}"#,
        ),
        (
            Action::Resume,
            "waiting_for_card",
            br#"{"card_filed":true,"elicitation_id":"el_123","elicitation_id":"el_124"}"#,
        ),
    ] {
        let mut phone = Phone::new(1);
        let sent = call(&mut phone, "a", action);
        phone.ends(&sent, End::Refused(code, Some(detail)));
        assert!(
            phone
                .all
                .refused_changes()
                .all(|(_, _, approval)| approval.is_none())
        );
    }
    let mut phone = Phone::new(1);
    let sent = call(&mut phone, "a", Action::Resume);
    phone.ends(&sent, End::Refused("waiting_for_card", Some(filed)));
    let (target, _, approval) = phone.all.refused_changes().next().unwrap();
    assert_eq!(target, &key(0, "a"));
    assert_eq!(approval.unwrap().as_str(), "el_123");
    phone.is_told(0, &snapshot("d2", &[flow("a")]));
    assert!(phone.all.refused_changes().next().is_none());
}

#[test]
fn automation_causes_explain_a_generic_refusal_without_changing_the_action() {
    let fixture = read(CAUSES, "phone-extra.json");
    let refusal = &fixture["read-failure"]["error"];
    let code = refusal["code"].as_str().unwrap();
    let detail = bytes(&refusal["detail"]);
    let view = cause_view("en");

    let details = |detail| {
        let mut phone = Phone::new(1);
        phone.is_told(0, &snapshot("d", &[flow("a")]));
        assert!(phone.all.open(&key(0, "a")));
        phone.goes_on();
        let ask = phone.takes(0, "flow.details", "");
        phone.hears(ask, Came::Refused(code, detail));
        let sheet = phone.sheet();
        let why = phone.all.details_explanation(&sheet, &view);
        (sheet, why)
    };
    let (before, none) = details(None);
    let (after, why) = details(Some(&detail));
    assert_eq!(before, after);
    assert!(none.is_none());
    assert!(why.is_some());

    let change = |detail| {
        let mut phone = Phone::new(1);
        let call = call(&mut phone, "a", Action::Pause);
        phone.ends(&call, End::Refused(code, detail));
        let why = phone
            .all
            .refused_changes()
            .next()
            .and_then(|(_, reasons, _)| reasons.show_explanation(&view, None));
        (phone.card(0, "a"), why)
    };
    let (before, none) = change(None);
    let (after, why) = change(Some(&detail));
    assert_eq!(before, after);
    assert!(none.is_none());
    assert!(why.is_some());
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
            phone.hears(ask, Came::Refused("invalid_params", None));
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
        phone.hears(ask, Came::Refused(code, None));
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
    phone.ends(&call, End::Refused(code, None));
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
    for (line, told) in lines.iter().zip(told(&lines)) {
        writeln!(to, "{told}").unwrap();
        if let Shows::Kind(card) = &line.shows {
            for told in told_all(phone, &card.id) {
                writeln!(to, "    {told}").unwrap();
            }
        }
    }
    if let Head::All { links: Some(links) } = &facts.head {
        let removed = links.removed.is_some();
        writeln!(
            to,
            "paused {:?}, removed: {removed}",
            links.paused.as_ref().map(|one| one.count)
        )
        .unwrap();
    }
    for card in phone.cards() {
        write_card(to, &card);
    }
}

fn told_all(phone: &Phone, id: &str) -> Vec<String> {
    told(&phone.page(kind(id)).0)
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
    if let Some(LastRuns::Ran {
        label,
        result,
        last_failure,
        ..
    }) = sheet.runs.as_ref().map(|runs| &runs.says)
    {
        writeln!(
            to,
            "    {}: {}, last failure {last_failure:?}",
            said(label),
            said(result)
        )
        .unwrap();
    }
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
