//! The page of an approval, and the check of the person.

use phone_approval::{By, Checked, Line, State};

use super::*;
use crate::driver::{NotRun, UnknownCause};

fn card(needs_check: bool) -> Value {
    json!({
        "elicitationId": "el-1", "kind": "consent", "state": "pending", "title": "Allow it",
        "prompt": "May I?", "createdAtMs": 1_799_999_000_000_i64, "requirePresence": needs_check,
        "requesterLabel": "reserved:example", "requesterName": "Garden Helper",
        "subject": {"agentId": "ada", "headAgentId": "ada"},
        "options": [
            {"id": "allow", "label": "Allow once", "effect": "grant"},
            {"id": "deny", "label": "Not now", "effect": "decline"},
        ],
    })
}

fn ended(choice: &str, device: &str) -> Value {
    let mut card = card(false);
    card["state"] = "answered".into();
    card["answeredChoiceId"] = choice.into();
    card["answeredAtMs"] = 1_800_000_000_000_i64.into();
    card["answeredDevice"] = device.into();
    card
}

fn allowed() -> ChangeEnd {
    ran(&json!({"ok": true, "alreadyAnswered": false, "elicitation": ended("allow", "own")}))
}

/// The page of the card, open and ready to be tapped.
fn on_a_card(needs_check: bool) -> (Bench, PageNumber) {
    let mut bench = Bench::new();
    bench.lists_cards(&[card(needs_check)]);
    let number = bench.opens_card("el-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&card(needs_check)));
    }
    bench.waits(SECOND);
    bench.said();
    (bench, number)
}

fn checks(bench: &mut Bench, checked: Checked) {
    bench.does(|doing, now| doing.checked(checked, now.steady, now));
}

fn is_ours(bench: &Bench) -> bool {
    matches!(bench.card_page().state, State::Settled(settled) if settled.by == By::ThisPhone)
}

#[test]
fn a_folder_choice_on_the_approval_page_does_not_answer() {
    let mut card = json!({
        "elicitationId": "el-1", "kind": "tool_permission", "state": "pending",
        "createdAtMs": 1_799_999_000_000_i64, "title": "Fonso permission",
        "prompt": "Juniper wants to change list.txt", "operation": "write", "tool": "write",
        "home": "/home/example", "suggestedIs": "project",
        "paths": ["/home/example/garden/plans/list.txt"], "pattern": "/home/example/garden/**",
        "default": "deny",
        "options": [
            {"id": "allow_once", "label": "Allow once", "effect": "grant"},
            {"id": "allow_scope_1", "label": "Plans", "effect": "grant", "folder": "/home/example/garden/plans"},
            {"id": "allow_scope", "label": "Garden", "effect": "grant", "folder": "/home/example/garden"},
            {"id": "deny", "label": "Don't allow", "effect": "decline"},
        ],
    });
    let mut bench = Bench::new();
    bench.lists_cards(std::slice::from_ref(&card));
    let number = bench.opens_card("el-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&card));
    }
    bench.waits(SECOND);
    let before = bench.card_page();
    let choose = |bench: &mut Bench, version| {
        let input = PageInput::Approval(OnApproval::ChooseFolder {
            version,
            option: "allow_scope_1".into(),
        });
        bench.does(|doing, now| doing.on_page(number, input, now));
    };
    let chosen = |bench: &Bench, folder: &str| {
        let page = bench.card_page();
        assert_eq!(
            page.folder_choice
                .as_ref()
                .map(|one| one.chosen.folder.as_str()),
            Some(folder),
            "state: {:?}, options: {:?}",
            page.state,
            page.options.iter().map(|one| &one.id).collect::<Vec<_>>(),
        );
    };
    chosen(&bench, "/home/example/garden");
    choose(&mut bench, before.version);
    chosen(&bench, "/home/example/garden/plans");
    assert!(bench.changes.is_empty());

    card["prompt"] = "May I review it?".into();
    bench.does(|doing, now| doing.card_came(&STUDIO.into(), json(&card), now));
    bench.waits(SECOND);
    chosen(&bench, "/home/example/garden/plans");
    card["options"][1]["folder"] = "/home/example/garden/reports".into();
    bench.does(|doing, now| doing.card_came(&STUDIO.into(), json(&card), now));
    bench.waits(SECOND);
    chosen(&bench, "/home/example/garden");
    assert_ne!(bench.card_page().version, before.version);
    choose(&mut bench, before.version);
    chosen(&bench, "/home/example/garden");
    assert!(bench.changes.is_empty());

    let version = bench.card_page().version;
    choose(&mut bench, version);
    bench.taps_option(number, "allow_scope_1");
    let (_, _, answer) = bench.changes.last().expect("only confirmation answers");
    assert_eq!(answer["choiceId"], "allow_scope_1");
    assert!(answer.get("folder").is_none());
}

#[test]
fn approval_phone_speech_changes_only_the_wording() {
    use crate::kotlin::{ApprovalCheck, Content, PhoneSpeech, View};

    let (mut bench, _) = on_a_card(true);
    let shown = |bench: &mut Bench| {
        let Content::Approval { page, words, .. } =
            bench.doing.take_page(View::Approval, 1).unwrap().content
        else {
            panic!("the approval page");
        };
        (page, words)
    };
    let (before, neutral) = shown(&mut bench);
    assert!(before.options.iter().any(|offer| offer.needs_check));
    assert_eq!(
        bench.doing.with_approval_words(|app| app.language),
        sentences::Language::English
    );
    assert!(
        bench
            .doing
            .with_approval_words(|app| matches!(app.check, approval_words::CheckBy::ThenVerify))
    );
    let fingerprint = PhoneSpeech {
        check: Some(ApprovalCheck::Fingerprint),
    };
    bench.doing.changes_phone_speech(fingerprint);
    assert!(bench.doing.has_news(&View::Approval));
    let (after, named) = shown(&mut bench);
    assert_eq!(before, after);
    // Once the phone's check is known, its sign stands on the button, and the line that asks for the check goes. Nothing else changes.
    assert!(neutral.options.iter().any(|option| option.hint.is_some()));
    let mut without = neutral.clone();
    for option in &mut without.options {
        option.hint = None;
    }
    assert_eq!(without, named);
    assert!(
        bench
            .doing
            .with_approval_words(|app| matches!(app.check, approval_words::CheckBy::Icon))
    );
    bench.doing.changes_phone_speech(fingerprint);
    assert!(!bench.doing.has_news(&View::Approval));
    assert_eq!(named, shown(&mut bench).1);
}

#[test]
fn an_open_approval_reads_its_words_again_after_a_language_change() {
    use crate::kotlin::{Content, View};

    let (mut bench, _) = on_a_card(true);
    let shown = |bench: &mut Bench| {
        let Content::Approval { page, words, .. } =
            bench.doing.take_page(View::Approval, 1).unwrap().content
        else {
            panic!("the approval page");
        };
        (page, words)
    };
    let (before, english) = shown(&mut bench);
    let language = phone_feature::causes::app_language("de");
    assert_eq!(language, sentences::Language::German);
    bench.doing.changes_app_language(language);
    assert!(bench.doing.has_news(&View::Approval));
    let (after, german) = shown(&mut bench);
    assert_eq!(before, after);
    assert_ne!(english, german);
    bench
        .doing
        .changes_app_language(phone_feature::causes::app_language("unknown"));
    assert_eq!(shown(&mut bench).1, english);
}

#[test]
fn recorded_approval_card_words_change_as_a_whole_not_the_page() {
    use crate::kotlin::{Content, View};
    use sentences::Language::{English, German};

    let opened = |card: &Value| {
        let mut bench = Bench::new();
        bench.lists_cards(std::slice::from_ref(card));
        bench.opens_card(card["elicitationId"].as_str().unwrap());
        while !bench.looks.is_empty() {
            bench.look_ends(Some(card));
        }
        bench
    };
    let shown = |bench: &mut Bench, language| {
        bench.doing.changes_app_language(language);
        let Content::Approval { page, words, .. } =
            bench.doing.take_page(View::Approval, 1).unwrap().content
        else {
            panic!("the approval page");
        };
        (page, words)
    };
    let note = |words: &approval_words::Shown| {
        let card = words.card.as_ref().unwrap();
        let card_words::Text::Ours(paragraphs) = card.get("command_note").unwrap() else {
            panic!("the card's command note")
        };
        (
            card.language,
            paragraphs
                .iter()
                .flat_map(|paragraph| &paragraph.lines)
                .map(sentences::text)
                .collect::<Vec<_>>()
                .join("\n"),
        )
    };
    let recording: Value = serde_json::from_str(include_str!(
        "../../../fixtures/approval-card-words/sandbox-escape-v1.6/partly-read.json"
    ))
    .unwrap();
    let mut card = recording["desktop-get"]["reply"]["result"].clone();
    let mut bench = opened(&card);
    let (page, english) = shown(&mut bench, English);
    assert!(
        english.card.is_none(),
        "English uses the filed words directly"
    );
    assert!(
        page.what
            .as_ref()
            .unwrap()
            .command
            .as_ref()
            .unwrap()
            .note
            .as_ref()
            .unwrap()
            .text
            .contains("couldn't read every part of this command")
    );
    let (still, german) = shown(&mut bench, German);
    assert_eq!(
        page, still,
        "display words don't change choices, versions, or permission to answer"
    );
    assert_eq!(note(&german).0, German);
    assert!(
        note(&german)
            .1
            .contains("konnte nicht jeden Teil dieses Befehls lesen")
    );

    card["words"]["title"]["code"] = json!("an_unknown_phrase");
    let (_, fallback) = shown(&mut opened(&card), German);
    assert!(
        fallback.card.is_none(),
        "even the independently readable note stays as filed"
    );

    let mut plugin: Value = serde_json::from_str(include_str!(
        "../../../fixtures/approval-card-words/plugin-cards/short.json"
    ))
    .unwrap();
    plugin["elicitationId"] = json!("plugin");
    plugin["state"] = json!("pending");
    plugin["createdAtMs"] = card["createdAtMs"].clone();
    plugin["requesterLabel"] = json!("reserved:plexus");
    let mut bench = opened(&plugin);
    for language in [English, German] {
        let (page, displayed) = shown(&mut bench, language);
        assert!(displayed.card.is_none());
        assert_eq!(
            page.what.as_ref().unwrap().title.as_ref().unwrap().text,
            "Post a message on Mock Chat"
        );
    }
}

#[test]
fn a_spending_card_reads_only_its_missing_names_once() {
    use crate::kotlin::{Content, View};
    use phone_feature::{Facts, world::computer};

    let subject = "apikey:openrouter:fixture";
    let facts = Facts {
        computers: [
            phone_feature::Computer {
                key: STUDIO.into(),
                ..computer(1, "studio", Some(1))
            },
            computer(2, "meadow", Some(2)),
        ]
        .into(),
        ..Facts::default()
    };
    for (scope, method) in [
        (
            json!({"limit":"project", "project_id":"garden"}),
            "enumerate",
        ),
        (
            json!({"limit":"sign_in", "credential_id":subject}),
            "connectors.list",
        ),
    ] {
        let mut bench = Bench::new();
        let mut spend = card(false);
        spend["requesterLabel"] = json!("reserved:astrocyte");
        spend["target"] = json!({"kind":"spend"});
        spend["scope"] = scope;
        bench.lists_cards(&[spend.clone()]);
        bench.opens_card("el-1");
        while !bench.looks.is_empty() {
            bench.look_ends(Some(&spend));
        }
        let bits = |bench: &mut Bench| {
            let Content::Approval { words, .. } =
                bench.doing.take_page(View::Approval, 1).unwrap().content
            else {
                panic!("a card")
            };
            words
                .spends_for
                .iter()
                .map(|one| sentences::text(&one.title))
                .collect::<Vec<_>>()
        };
        for reply in [false, true] {
            if reply {
                bench.opens_card("el-1");
                while !bench.looks.is_empty() {
                    bench.look_ends(Some(&spend));
                }
                bench.does(|doing, _| assert!(!doing.asks_for_spending_names(&facts)));
                spend["elicitationId"] = json!("el-2");
                bench.lists_cards(&[spend.clone()]);
                bench.opens_card("el-2");
            }
            while !bench.looks.is_empty() {
                bench.look_ends(Some(&spend));
            }
            bench.does(|doing, _| assert!(doing.asks_for_spending_names(&facts)));
            assert_eq!(
                bench
                    .looks
                    .iter()
                    .map(|(_, what)| what.as_str())
                    .collect::<Vec<_>>(),
                [method]
            );
            bench.does(|doing, _| assert!(!doing.asks_for_spending_names(&facts)));
            let body = if method == "enumerate" {
                json!({"workspaces": [], "projects": [{"projectId":"garden", "name":"Courtyard"}]})
            } else {
                json!({"rows":[{"id":subject, "incarnation":"fixture", "kind":"api_key", "name":"OpenRouter", "label":"Garden key", "status":{"state":"ok"}}]})
            };
            bench.look_ends(reply.then_some(&body));
            bench.does(|doing, _| assert!(!doing.asks_for_spending_names(&facts)));
            if reply {
                let expected = if method == "enumerate" {
                    "Courtyard"
                } else {
                    "Garden key"
                };
                assert!(bits(&mut bench).iter().any(|line| line.contains(expected)));
            } else if method == "connectors.list" {
                assert!(bits(&mut bench).iter().any(|line| line == "OpenRouter"));
            }
        }
    }
}

#[test]
fn a_spending_approval_shows_a_project_name_from_the_current_list() {
    let mut bench = Bench::new();
    open_project_card(&mut bench, "el-1");
    assert!(reads_project_names(&mut bench));
    bench.look_ends(Some(&project_list("Courtyard")));
    assert_eq!(project_titles(&mut bench), ["Courtyard"]);

    bench
        .seen
        .approval_places
        .projects
        .insert("pj-atlas".into(), "Orchard".into());
    bench.sees();
    assert!(bench.doing.has_news(&crate::kotlin::View::Approval));
    assert_eq!(project_titles(&mut bench), ["Orchard"]);
}

#[test]
fn a_spending_approval_keeps_the_newer_answer_about_project_names() {
    let mut bench = Bench::new();
    open_project_card(&mut bench, "el-1");
    assert!(reads_project_names(&mut bench));
    let late = bench.looks.pop().expect("the first list is on its way");
    assert_eq!(late.1, "enumerate");

    open_project_card(&mut bench, "el-2");
    assert!(reads_project_names(&mut bench));
    bench.look_ends(Some(&project_list("Orchard")));
    assert_eq!(project_titles(&mut bench), ["Orchard"]);

    bench.looks.push(late);
    bench.look_ends(Some(&project_list("Atlas")));
    assert_eq!(project_titles(&mut bench), ["Orchard"]);
}

#[test]
fn a_spending_approval_reads_a_missing_project_name_again_on_a_new_card() {
    let mut bench = Bench::new();
    open_project_card(&mut bench, "el-1");
    assert!(reads_project_names(&mut bench));
    bench.look_ends(Some(&project_list("Atlas")));
    assert_eq!(project_titles(&mut bench), ["Atlas"]);
    assert!(!reads_project_names(&mut bench));

    open_project_card(&mut bench, "el-2");
    assert_eq!(project_titles(&mut bench), ["Atlas"]);
    if reads_project_names(&mut bench) {
        bench.look_ends(Some(&project_list("Orchard")));
    }
    assert_eq!(project_titles(&mut bench), ["Orchard"]);
    assert!(!reads_project_names(&mut bench));
}

fn open_project_card(bench: &mut Bench, id: &str) {
    let mut spend = card(false);
    spend["elicitationId"] = json!(id);
    spend["requesterLabel"] = json!("reserved:astrocyte");
    spend["target"] = json!({"kind": "spend"});
    spend["scope"] = json!({"limit": "project", "project_id": "pj-atlas"});
    bench.lists_cards(std::slice::from_ref(&spend));
    bench.opens_card(id);
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&spend));
    }
}

fn reads_project_names(bench: &mut Bench) -> bool {
    use phone_feature::{Computer, Facts, world::computer};

    let facts = Facts {
        computers: [Computer {
            key: STUDIO.into(),
            ..computer(1, "studio", Some(1))
        }]
        .into(),
        ..Facts::default()
    };
    let mut asks = false;
    bench.does(|doing, _| asks = doing.asks_for_spending_names(&facts));
    asks
}

fn project_list(name: &str) -> Value {
    let mut sample: Value = serde_json::from_str(include_str!(
        "../../../../phone-all/fixtures/projects-place-v1/list.json"
    ))
    .expect("a recorded project list");
    let list = &mut sample[0]["reply"]["result"];
    list["projects"][0]["name"] = json!(name);
    list.take()
}

fn project_titles(bench: &mut Bench) -> Vec<String> {
    use crate::kotlin::{Content, View};

    let Content::Approval { words, .. } = bench.doing.take_page(View::Approval, 1).unwrap().content
    else {
        panic!("a spending approval")
    };
    words
        .spends_for
        .iter()
        .map(|one| sentences::text(&one.title))
        .collect()
}

#[test]
fn device_management_requires_proof_for_the_current_computer_and_session() {
    use phone_approval::AppProof;

    let mut bench = Bench::new();
    let key = bench.doing.key_of(1).unwrap();
    assert!(!bench.doing.session_proven(&key));
    bench.hear(Fact::AppProof(2, AppProof::Proven));
    assert!(!bench.doing.session_proven(&key));
    bench.hear(Fact::AppProof(1, AppProof::Proven));
    assert!(bench.doing.session_proven(&key));
    bench.hear(Fact::SessionDown(1));
    bench.hear(Fact::SessionUp(1));
    assert!(!bench.doing.session_proven(&key));
    bench.hear(Fact::AppProof(1, AppProof::Proven));
    bench.hear(Fact::AppProof(1, AppProof::NotProven));
    assert!(!bench.doing.session_proven(&key));
}

#[test]
fn app_proof_changes_the_open_sandbox_card() {
    use phone_approval::{AppProof, OnlyDecline};

    let mut bench = Bench::new();
    let mut sandbox = card(false);
    sandbox["kind"] = json!("sandbox_escape");
    sandbox["expiresAtMs"] = json!(1_800_000_100_000_i64);
    sandbox["sandboxEscape"] = json!({
        "command": "make report", "cwd": "/tmp/work", "shell": "/bin/sh",
        "escapes_level": "standard", "background": false, "reason": "To render the report"
    });
    bench.hear(Fact::AppProof(1, AppProof::NotProven));
    bench.lists_cards(&[sandbox.clone()]);
    bench.opens_card("el-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&sandbox));
    }
    assert_eq!(
        bench.card_page().only_decline,
        Some(OnlyDecline::AppNotProven)
    );
    bench.hear(Fact::AppProof(2, AppProof::Proven));
    assert_eq!(
        bench.card_page().only_decline,
        Some(OnlyDecline::AppNotProven)
    );
    bench.hear(Fact::AppProof(1, AppProof::Proven));
    assert_ne!(
        bench.card_page().only_decline,
        Some(OnlyDecline::AppNotProven)
    );
    bench.hear(Fact::AppProof(1, AppProof::NotProven));
    assert_eq!(
        bench.card_page().only_decline,
        Some(OnlyDecline::AppNotProven)
    );
    bench.hear(Fact::SessionDown(1));
    assert_ne!(
        bench.card_page().only_decline,
        Some(OnlyDecline::AppNotProven)
    );
}

#[test]
fn a_yes_leaves_after_its_line_and_ends_on_the_page() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    assert_eq!(bench.said(), ["line consent.answer"]);
    bench.storage_says(&Ok(()));
    assert_eq!(bench.said(), ["change consent.answer"]);
    let (_, _, params) = &bench.changes[0];
    assert_eq!(params["choiceId"], "allow");
    let features = json!(
        [
            phone_approval::CLIENT_FEATURES.as_slice(),
            &["folder-choice"]
        ]
        .concat()
    );
    assert_eq!(params["clientFeatures"], features);
    bench.stores = true;
    bench.change_ends(allowed());
    assert!(is_ours(&bench));
    assert!(bench.said().contains(&"settled el-1@0".into()));
}

#[test]
fn a_waiting_ordinary_yes_leaves_only_for_the_same_live_card() {
    let unchanged = card(false);
    let mut changed = unchanged.clone();
    changed["prompt"] = "May I use it for another purpose?".into();
    changed["options"][0]["label"] = "Allow it every time".into();
    let mut refiled = unchanged.clone();
    refiled["round"] = 1.into();
    let mut withdrawn = unchanged.clone();
    withdrawn["state"] = "withdrawn".into();
    for (case, news, closes, leaves) in [
        ("changed", Some(changed), false, false),
        ("refiled", Some(refiled), false, false),
        ("withdrawn", Some(withdrawn), false, false),
        (
            "answered elsewhere",
            Some(ended("deny", "other")),
            false,
            false,
        ),
        ("the same card", Some(unchanged), false, true),
        ("closed page", None, true, true),
    ] {
        let (mut bench, number) = on_a_card(false);
        bench.stores = false;
        bench.taps_option(number, "allow");
        assert_eq!(bench.said(), ["line consent.answer"]);
        bench.hear(Fact::SessionDown(1));
        bench.stores = true;
        bench.storage_says(&Ok(()));
        assert!(bench.changes.is_empty(), "the computer isn't connected");
        if let Some(news) = news {
            bench.hear(Fact::Came(STUDIO.into(), json(&news)));
        }
        if closes {
            bench.does(Doing::closes);
        }
        bench.hear(Fact::SessionUp(1));
        assert_eq!(bench.changes.len(), usize::from(leaves), "{case}");
        if leaves {
            assert_eq!(bench.changes[0].2["choiceId"], "allow");
            bench.change_ends(allowed());
        }
    }
}

#[test]
fn without_its_line_no_answer_leaves() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    bench.storage_says(&Err(phone_store::Error::Full));
    assert!(bench.changes.is_empty());
    assert_eq!(bench.card_page().line, Some(Line::NotSent));
}

#[test]
fn a_phone_refused_marks_the_unsent_approval_until_the_computer_accepts_it() {
    use crate::kotlin::{Content, View};

    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    bench.hear(Fact::RefusesPhone(1));
    assert!(bench.changes.is_empty());
    assert_eq!(bench.card_page().line, Some(Line::NotSent));
    let flag = |bench: &mut Bench| {
        let Content::Approval {
            computer_refuses_phone,
            ..
        } = bench.doing.take_page(View::Approval, 1).unwrap().content
        else {
            panic!("the approval page");
        };
        computer_refuses_phone
    };
    assert!(flag(&mut bench));
    bench.hear(Fact::SessionUp(1));
    assert!(!flag(&mut bench));
    assert!(bench.changes.is_empty());
}

/// After nobody knows, the card itself is read. The answer never goes a second time.
#[test]
fn a_yes_whose_end_nobody_knows_is_looked_for_and_not_repeated() {
    let (mut bench, number) = on_a_card(false);
    bench.taps_option(number, "allow");
    bench.said();
    bench.change_ends(ChangeEnd::Unknown(UnknownCause::ConnectionEnded));
    assert_eq!(bench.card_page().state, State::Unsure);
    assert!(bench.said().contains(&"look consent.get".into()));
    bench.look_ends(Some(&ended("allow", "own")));
    assert!(is_ours(&bench));
    bench.waits(300 * SECOND);
    assert!(bench.changes.is_empty());
}

#[test]
fn a_sealed_field_repeats_in_memory_and_ends_every_waiting_line() {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use hpke::{
        Deserializable, Kem, OpModeR, aead::ChaCha20Poly1305, kdf::HkdfSha256,
        kem::X25519HkdfSha256, single_shot_open,
    };
    use phone_feature::Typed;
    use std::{collections::BTreeSet, sync::Mutex};

    let word = "never-a-draft-7skk7";
    let logged = Arc::new(Mutex::new(Vec::new()));
    let sink = logged.clone();
    let mut bench = Bench::with_record(
        Found::default(),
        Arc::new(move |note| {
            sink.lock().unwrap().push(format!("{note:?}"));
        }),
    );
    bench.hear(Fact::SessionUp(1));
    bench.does(|doing, now| doing.unlocked(Vec::new(), Vec::new(), Vec::new(), now));
    let mut card = card(false);
    card["newFixtureMember"] = "The log should contain the member name, never a secret".into();
    card["inputs"] = json!([{
        "id": "password", "kind": "sealed_text", "label": "Password", "max_bytes": 64,
        "hpke": {
            "suite": "X25519-HKDF-SHA256/HKDF-SHA256/ChaCha20-Poly1305",
            "public_key": "0_vt24sUrJtHzJMRhKkuA7CAd628uXGRAeAQWvTGSlw"
        }
    }]);
    bench.lists_cards(&[card.clone()]);
    let number = bench.opens_card("el-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&card));
    }
    bench.waits(SECOND);
    bench.stores = false;
    let page = bench.card_page();
    bench.does(|doing, now| {
        doing.on_page(
            number,
            PageInput::Approval(OnApproval::FieldChanged {
                version: page.what.as_ref().unwrap().field.as_ref().unwrap().version,
                bytes: word.len(),
            }),
            now,
        )
    });
    let tap = phone_approval::Tap {
        version: page.version,
        choices: page.choices,
        option: "allow".into(),
    };
    let typed = Typed::new(word.as_bytes().to_vec());
    let input = PageInput::Approval(OnApproval::Send(tap, typed.clone()));
    assert!(!format!("{input:?}").contains(word));
    bench.does(|doing, now| doing.on_page(number, input, now));
    assert!(typed.take().is_empty());

    let mut waiting = BTreeSet::new();
    let mut kept = Vec::new();
    let mut drain = |bench: &mut Bench| {
        for job in &bench.jobs {
            match job {
                Job::StartCommand {
                    id,
                    kind: "consent.answer",
                    computer,
                    at,
                    run,
                } => {
                    assert!(run.is_none());
                    assert!(waiting.insert(*id));
                    kept.push(format!("{id} consent.answer {computer:?} {at}"));
                }
                Job::EndCommand(id, reply, _) => {
                    assert!(waiting.remove(id));
                    kept.push(String::from_utf8_lossy(reply).into_owned());
                }
                Job::Tidy => {}
                _ => panic!("the approval issued an unexpected storage order"),
            }
        }
        bench.storage_says(&Ok(()));
    };
    assert!(bench.changes.is_empty());
    drain(&mut bench);
    let first = bench.changes[0].2.clone();
    bench.change_ends(ChangeEnd::Unknown(UnknownCause::ConnectionEnded));
    drain(&mut bench);
    assert_eq!(bench.changes[0].2, first);
    bench.change_ends(allowed());
    drain(&mut bench);
    assert!(waiting.is_empty());
    assert!(matches!(bench.card_page().state, State::Settled(_)));
    assert!(bench.card_page().what.unwrap().field.is_none());
    let ciphertext = first["inputs"][0]["ciphertext"].as_str().unwrap();
    let enc = first["inputs"][0]["enc"].as_str().unwrap();
    type Suite = X25519HkdfSha256;
    let hex = "005f1745058397e767449339f0e3910c1f945e96456260f688182a904313412c";
    let key_bytes: [u8; 32] =
        std::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap());
    let key = <Suite as Kem>::PrivateKey::from_bytes(&key_bytes).unwrap();
    let decoded_enc =
        <Suite as Kem>::EncappedKey::from_bytes(&URL_SAFE_NO_PAD.decode(enc).unwrap()).unwrap();
    let decoded_ciphertext = URL_SAFE_NO_PAD.decode(ciphertext).unwrap();
    let opened = single_shot_open::<ChaCha20Poly1305, HkdfSha256, Suite>(
        &OpModeR::Base,
        &key,
        &decoded_enc,
        br#"{"card":"el-1","field":"password","round":0,"v":"ck-sealed-text/v1"}"#,
        &decoded_ciphertext,
        b"",
    )
    .unwrap();
    assert_eq!(opened, word.as_bytes());
    let pages = bench.shown.iter().map(|page| format!("{page:?}"));
    let logged = logged.lock().unwrap();
    assert!(logged.iter().any(|text| text.contains("newFixtureMember")));
    for text in kept.into_iter().chain(pages).chain(logged.iter().cloned()) {
        assert!(!text.contains(word) && !text.contains(ciphertext) && !text.contains(enc));
    }
}

#[test]
fn only_a_verified_check_lets_a_yes_out() {
    for checked in [Checked::Cancelled, Checked::Verified] {
        let (mut bench, number) = on_a_card(true);
        bench.taps_option(number, "allow");
        assert_eq!(bench.said(), ["check the person"]);
        assert!(bench.doing.is_checking());
        checks(&mut bench, checked);
        assert!(!bench.doing.is_checking());
        assert_eq!(
            bench.changes.len(),
            usize::from(checked == Checked::Verified)
        );
        // A second answer of Android changes nothing.
        checks(&mut bench, Checked::Verified);
        assert_eq!(
            bench.changes.len(),
            usize::from(checked == Checked::Verified)
        );
    }
    // A no needs none.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "deny");
    assert!(bench.said().contains(&"change consent.answer".into()));
}

#[test]
fn a_page_that_is_closed_takes_its_check_back() {
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.said();
    bench.does(Doing::closes);
    assert_eq!(bench.said(), ["take the check back"]);
    checks(&mut bench, Checked::Verified);
    assert!(bench.changes.is_empty());
}

#[test]
fn a_biometric_requirement_is_explained_on_the_card() {
    use phone_approval::NoCheck;

    for why in [NoCheck::NoFinger, NoCheck::NoSensor] {
        let (mut bench, number) = on_a_card(true);
        bench.taps_option(number, "allow");
        checks(&mut bench, Checked::NotPossible(why));
        assert_eq!(bench.card_page().line, Some(Line::NoCheck(why)));
        assert!(bench.changes.is_empty());
    }
}

/// Ten seconds after the check nothing begins any more, and a phone that was locked in between ends it at once. Both also
/// while the answer waits for a session.
#[test]
fn a_yes_behind_a_check_leaves_soon_or_never() {
    // No session comes.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.hear(Fact::SessionDown(1));
    checks(&mut bench, Checked::Verified);
    bench.waits(11 * SECOND);
    assert_eq!(bench.card_page().line, Some(Line::NotSent));
    bench.hear(Fact::SessionUp(1));
    bench.waits(60 * SECOND);
    assert!(bench.changes.is_empty(), "it's too late");

    // It comes in time.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.hear(Fact::SessionDown(1));
    checks(&mut bench, Checked::Verified);
    bench.waits(5 * SECOND);
    bench.hear(Fact::SessionUp(1));
    assert_eq!(bench.changes.len(), 1);
    // This session breaks before anything has left, and the next one is there within the ten seconds.
    bench.hear(Fact::SessionDown(1));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NoConnection));
    bench.waits(2 * SECOND);
    bench.hear(Fact::SessionUp(1));
    assert_eq!(bench.changes.len(), 1, "without a second check");

    // The phone was locked while it waited.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.hear(Fact::SessionDown(1));
    checks(&mut bench, Checked::Verified);
    bench.does(Doing::was_locked);
    assert_eq!(bench.card_page().line, Some(Line::NotSent));
    bench.hear(Fact::SessionUp(1));
    bench.waits(5 * SECOND);
    assert!(bench.changes.is_empty(), "the phone was locked");

    // It was locked after the answer had left. Then its end counts, and only another try is stopped.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    checks(&mut bench, Checked::Verified);
    bench.does(Doing::was_locked);
    bench.change_ends(allowed());
    assert!(is_ours(&bench));
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    checks(&mut bench, Checked::Verified);
    bench.does(Doing::was_locked);
    bench.hear(Fact::SessionDown(1));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NoConnection));
    bench.hear(Fact::SessionUp(1));
    bench.waits(5 * SECOND);
    assert!(bench.changes.is_empty(), "the phone was locked");
}

#[test]
fn a_no_and_a_yes_without_a_check_do_not_care_about_the_lock() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    bench.does(Doing::was_locked);
    bench.storage_says(&Ok(()));
    assert_eq!(bench.changes.len(), 1);
}

#[test]
fn that_a_card_has_ended_waits_for_the_end_of_our_own_answer() {
    let (mut bench, number) = on_a_card(false);
    bench.taps_option(number, "allow");
    let came = Fact::Came(STUDIO.into(), json(&ended("allow", "own")));
    bench.hear(came);
    assert!(matches!(bench.card_page().state, State::Sending { .. }));
    bench.change_ends(allowed());
    assert!(is_ours(&bench));

    // Of a card that nobody answers from here it counts at once, also when it's told a second time with more in it.
    let (mut bench, _) = on_a_card(false);
    bench.hear(Fact::Came(STUDIO.into(), json(&ended("allow", "other"))));
    let State::Settled(settled) = bench.card_page().state else {
        panic!("it has ended");
    };
    assert_eq!(settled.by, By::AnotherDevice);
    assert_eq!(settled.outcome, None);
    let mut done = ended("allow", "other");
    done["execution"] = "succeeded".into();
    bench.hear(Fact::Came(STUDIO.into(), json(&done)));
    let State::Settled(settled) = bench.card_page().state else {
        panic!("it has ended");
    };
    assert!(settled.outcome.is_some(), "only the notice says it");
}

/// The card isn't in the list and couldn't be read. A new session, a return to the front and the person each try again.
#[test]
fn a_card_that_could_not_be_read_is_read_again() {
    type Again = fn(&mut Bench, PageNumber);
    let ways: [Again; 3] = [
        |bench, _| {
            bench.hear(Fact::SessionDown(1));
            bench.hear(Fact::SessionUp(1));
        },
        |bench, _| {
            bench.does(Doing::front);
        },
        |bench, number| {
            let again = PageInput::Approval(OnApproval::LookAgain);
            bench.does(|doing, now| doing.on_page(number, again, now));
        },
    ];
    for again in ways {
        let mut bench = Bench::new();
        let number = bench.opens_card("el-1");
        while !bench.looks.is_empty() {
            bench.look_ends(None);
        }
        bench.said();
        again(&mut bench, number);
        assert_eq!(bench.said(), ["look consent.get"]);
        bench.look_ends(Some(&card(false)));
        assert!(matches!(bench.card_page().state, State::Open { .. }));
    }
}

/// An answer without an end from before the start is told as something that may have run, unless its card has the word.
#[test]
fn the_card_has_the_last_word_about_an_answer_from_before_the_start() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    let Some(Job::StartCommand { id, kind, .. }) = bench.jobs.pop() else {
        panic!("a line");
    };
    for (device, stays) in [("own", 0), ("other", 1)] {
        let line = phone_store::Unfinished {
            id: crate::replies::text_of(id),
            kind: kind.into(),
            computer: Some(STUDIO.into()),
            started_at: 1_800_000_000_000,
        };
        let mut bench = Bench::with(Found {
            lines: vec![line],
            ..Found::default()
        });
        bench.hear(Fact::SessionUp(1));
        assert_eq!(bench.app().untold.len(), 1);
        bench.opens_card("el-1");
        assert_eq!(bench.app().untold.len(), 0, "the card is just being read");
        bench.look_ends(Some(&ended("allow", device)));
        assert_eq!(bench.app().untold.len(), stays, "{device}");
    }
}

/// What the ticks allow is asked for like the card itself, and its answer comes to the page.
#[test]
fn what_the_ticks_allow_is_a_reading_of_the_page() {
    let mut picking = card(false);
    picking["picksDigest"] = "digest".into();
    picking["cardPicks"] = json!({"sections": [{
        "key": "mail", "kind": "agents", "label": "Who may use it?", "min": 0, "max": 2, "signsGrants": true,
        "options": [{"id": "ada", "label": "Ada"}, {"id": "ben", "label": "Ben"}],
    }]});
    let mut bench = Bench::new();
    bench.lists_cards(std::slice::from_ref(&picking));
    let number = bench.opens_card("el-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&picking));
    }
    bench.waits(SECOND);
    bench.said();
    let pick = OnApproval::Pick {
        version: bench.card_page().version,
        section: "mail".to_owned(),
        thing: "ada".to_owned(),
        on: true,
    };
    bench.does(|doing, now| doing.on_page(number, PageInput::Approval(pick), now));
    let is_ready = |bench: &Bench| {
        let mut options = bench.card_page().options.into_iter();
        options.any(|option| option.allows && option.is_ready)
    };
    assert!(!is_ready(&bench));
    bench.waits(SECOND);
    assert_eq!(bench.said(), ["look consent.picked_grants"]);
    // The computer says that something about the card has changed, and the card is the same. That can only be about the ticks.
    bench.hear(Fact::Came(STUDIO.into(), json(&picking)));
    assert_eq!(bench.said(), ["look consent.picked_grants"]);
    // Nothing stands behind this one, so it's the plain yes.
    bench.look_ends(Some(&json!({"grants": [], "picksDigest": "digest"})));
    assert!(is_ready(&bench));
    // The answer to the first question comes too late, so it doesn't matter what became of it.
    bench.look_ends(None);
    assert!(is_ready(&bench));
}
