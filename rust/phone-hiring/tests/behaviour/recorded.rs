//! Every recorded case has a line here. One that comes with new samples and has none fails the test.

use std::collections::BTreeMap;

use phone_causes::fakes::without_causes;
use phone_hiring::{
    CannotHire, Ended, Exists, Field, Heard, HireFacts, HireNow, HirePage, Names, PersonaShown,
    Proposal, Proposed, Stage, Standing, read_personas,
};
use serde_json::Value;

use crate::support::{
    APP, PERSONA, Phone, asker, bytes, change_first, names, opening, params, sample, samples,
    without_a_head,
};

/// What an answer to a hire comes to, in one line: how it's read, the key when nothing was known before, the key after a lost
/// answer, and what the page says about the Fonso.
fn in_short(reply: &Value) -> String {
    let heard = Heard::read(&bytes(reply));
    let code = |heard: &Heard| {
        let why = heard.why().expect("a reason");
        let taken = if why.name_taken { " (name taken)" } else { "" };
        why.code.clone().unwrap_or_default() + taken
    };
    let word = match &heard {
        Heard::Started { .. } => "started".to_owned(),
        Heard::Failed { step, .. } => format!("failed at {step:?}: {}", code(&heard)),
        Heard::Refused { .. } => format!("refused: {}", code(&heard)),
        Heard::Abandoned { .. } => format!("abandoned: {}", code(&heard)),
        other => format!("{other:?}"),
    };
    let key = |before: Standing| match before.after(&heard) {
        Standing::Free => "free",
        Standing::MayHaveHired => "may have hired",
        Standing::Exists(_) => "exists",
        Standing::Settled => "settled",
    };
    let now = HireNow {
        standing: Standing::Free.after(&heard),
        stage: Stage::Rests(heard.clone()),
    };
    let page = HirePage::of(&HireFacts::default(), &now, &Names::default());
    // Nothing is ever said about a Fonso that the computer hasn't named.
    assert_eq!(
        page.exists.is_some() || page.offers.open.is_some(),
        heard.fonso().is_some()
    );
    let there = match page.exists {
        None => "",
        Some(Exists::WithoutAChat) => ", there without a chat",
        Some(Exists::WithItsChat) => ", there with its chat",
        Some(Exists::Somehow) => ", there",
    };
    let next = match (
        page.offers.try_again,
        page.offers.back,
        page.offers.open.is_some(),
    ) {
        (true, false, false) => "try again",
        (false, true, false) => "back",
        (false, false, true) => "open",
        (false, false, false) => "close",
        other => panic!("{other:?}"),
    };
    format!(
        "{word} | {}, {} | {next}{there}",
        key(Standing::Free),
        key(Standing::MayHaveHired)
    )
}

const STARTED: &str = "started | settled, settled | open";

/// A refusal that the computer keeps.
fn kept(code: &str) -> String {
    format!("refused: {code} | settled, settled | back")
}

/// One that it doesn't.
fn of_the_call(code: &str) -> String {
    // The computer keeps a refusal of the key, and none of the others. So under those the same key can still hire.
    let new = match code.starts_with("request_key") {
        true => "settled",
        false => "free",
    };
    format!("refused: {code} | {new}, may have hired | back")
}

fn stopped_at_the_start(code: &str) -> String {
    format!("failed at Some(Start): {code} | exists, exists | try again, there without a chat")
}

#[test]
fn every_recorded_answer_to_a_hire_has_its_line() {
    let mut lines: BTreeMap<&str, String> = BTreeMap::new();
    for name in [
        "catalog-app-already",
        "catalog-app-review",
        "catalog-workspace-head-install-pending",
        "catalog-workspace-head-install-started",
        "catalog-workspace-head-installed",
        "hire-avatar-classic",
        "hire-avatar-sprouts",
        "hire-avatar-wild",
        "hire-catalog-change-first-paired-desktop",
        "hire-change-first-paired-desktop",
        "hire-exact-replay",
        "hire-paired-desktop",
        "hire-project-head",
        "hire-rootless-project-head",
        "hire-rootless-project-hiree",
        "hire-supervised-resumed",
        "hire-workspace-head",
        "hire-workspace-head-under-supervisor",
        "private-earlier-digest",
        "private-name-latest",
    ] {
        lines.insert(name, STARTED.into());
    }
    for (name, code) in [
        ("hire-avatar-wrong-length", "invalid_params"),
        ("hire-caller-not-admitted", "caller_not_admitted"),
        (
            "hire-change-first-paired-computer-refused",
            "caller_not_admitted",
        ),
        ("hire-invalid-params", "invalid_params"),
        ("hire-request-key-conflict", "request_key_conflict"),
        ("hire-request-key-reserved", "request_key_reserved"),
        ("hire-store-error", "store_error"),
    ] {
        lines.insert(name, of_the_call(code));
    }
    for (name, code) in [
        ("compose-message-tool", "persona_message_tool_option"),
        ("compose-name-ambiguous", "hire_local_persona_ambiguous"),
        ("hire-folder-missing", "folder_missing"),
        ("hire-folder-not-approved", "folder_not_approved"),
        ("hire-harness-not-supported", "harness_not_supported"),
        ("hire-identity-key-conflict", "identity_key_conflict"),
        ("hire-identity-refused", "identity_refused (name taken)"),
        ("hire-model-not-offered", "model_not_offered"),
        ("hire-nonlocal-start-folder", "folder_not_on_this_computer"),
        ("hire-persona-not-head-persona", "persona_not_head_persona"),
        ("hire-placement-taken", "placement_taken"),
        ("hire-placement-taken-by-unfinished-hire", "placement_taken"),
        ("hire-project-has-no-head", "project_has_no_head"),
        (
            "hire-project-without-local-folders",
            "folder_not_on_this_computer",
        ),
        ("hire-project-unknown", "project_unknown"),
        ("hire-proposal-not-open", "proposal_not_open"),
        ("hire-purpose-required", "purpose_required"),
        ("hire-purpose-too-long", "purpose_too_long"),
        ("hire-workspace-head-cross-workspace", "invalid_supervisor"),
        (
            "hire-workspace-head-hierarchy-unavailable",
            "workspace_head_hierarchy_unavailable",
        ),
        (
            "hire-workspace-head-invalid-supervisor",
            "invalid_supervisor",
        ),
        ("hire-workspace-head-missing-supervisor-op", "unknown_op"),
        ("hire-workspace-head-supervisor-cycle", "supervisor_cycle"),
        (
            "hire-workspace-root-not-approved",
            "workspace_root_not_approved",
        ),
        (
            "hire-workspace-root-remote",
            "workspace_root_not_on_this_computer",
        ),
        ("hire-workspace-root-unset", "workspace_root_unset"),
        ("private-dependency", "persona_dependency_missing"),
        ("private-digest-wrong-name", "private_persona_missing"),
        ("private-name-ambiguous", "hire_local_persona_ambiguous"),
        ("private-name-changed", "hire_persona_changed"),
        ("private-name-missing", "private_persona_missing"),
    ] {
        lines.insert(name, kept(code));
    }
    for (name, code) in [
        (
            "hire-rootless-workspace-unavailable",
            "rootless_workspace_unavailable",
        ),
        ("hire-runner-unsupported", "runner_unsupported"),
        ("hire-start-failed", "start_failed"),
        ("hire-start-persona-capability-unserved", "start_failed"),
        ("recheck-folder-missing", "folder_missing"),
        ("recheck-folder-not-approved", "folder_not_approved"),
        ("recheck-model-not-offered", "model_not_offered"),
        ("recheck-placement-root-changed", "placement_root_changed"),
        (
            "recheck-workspace-remote",
            "workspace_root_not_on_this_computer",
        ),
        (
            "recheck-workspace-unapproved",
            "workspace_root_not_approved",
        ),
        ("recheck-workspace-unset", "workspace_root_unset"),
    ] {
        lines.insert(name, stopped_at_the_start(code));
    }
    for (name, line) in [
        (
            "hire-abandoned",
            "abandoned: hire_abandoned | settled, settled | close, there",
        ),
        (
            "hire-first-note-failed",
            "failed at Some(Tell): note_failed | exists, exists | try again, there with its chat",
        ),
        // The computer sends the note again by itself. Until then it's the same failure, and `detail` says who doesn't answer.
        (
            "hire-first-note-waits-for-module",
            "failed at Some(Tell): note_failed | exists, exists | try again, there with its chat",
        ),
        (
            "hire-supervisor-notice-failed",
            "failed at Some(Tell): notice_failed | exists, exists | try again, there with its chat",
        ),
        (
            "hire-identity-pending",
            "failed at Some(Make): identity_pending | may have hired, may have hired | try again",
        ),
        (
            "hire-persona-failed",
            "failed at Some(Persona): hire_catalog_activation_pending | exists, exists | try again, there without a chat",
        ),
    ] {
        lines.insert(name, line.into());
    }

    let mut cases = samples(APP);
    cases.extend(samples(PERSONA));
    let alone = Value::Object(samples("hire-persona-v1/private-dependency.json"));
    cases.insert("private-dependency".into(), alone);
    for (name, case) in &cases {
        if case["request"]["method"] == "agent.hire" {
            let line = lines.remove(name.as_str());
            assert_eq!(Some(in_short(&case["reply"])), line, "{name}");
        }
    }
    assert!(lines.is_empty(), "not recorded: {lines:?}");
}

/// What the page of a recorded question says about its proposal, in one line.
fn page_in_short(record: &Value) -> String {
    let proposal = Proposal::read(record).expect("a proposal");
    // The phone's lists have those that would be retired. Without a name of its own for them it offers no yes.
    let mut names = names();
    for (id, name) in [
        ("agent_00000004", "hiree"),
        ("agent_00000006", "start-failed"),
    ] {
        names.fonsos.insert(id.into(), asker(id, name));
    }
    let page = proposal.page(&names);
    let what = match &page.proposed {
        Proposed::Hire(hire) => {
            let persona = match hire.persona.as_ref().expect("a persona") {
                PersonaShown::Known { persona, .. } => {
                    persona.name.as_ref().unwrap_or(&persona.id).to_string()
                }
                PersonaShown::Written(written) => {
                    format!("{} in {} file", written.title, written.files.len())
                }
            };
            let changes = hire.changes.iter();
            let changes: String = changes
                .map(|it| format!(", {}: {}", it.title, it.on))
                .collect();
            let can = match hire.can_hire {
                Ok(()) => "",
                Err(CannotHire::HasChoices) => ", has choices",
                Err(CannotHire::NotAllShown) => ", not all shown",
                Err(CannotHire::NotOffered) => ", not offered",
                Err(CannotHire::StillReading) => ", still reading",
            };
            format!(
                "hire {} as {persona} under {}{changes}{can}",
                hire.name,
                hire.reports_to
                    .as_ref()
                    .and_then(|it| it.name.as_deref())
                    .unwrap_or("nobody"),
            )
        }
        Proposed::Retire(retire) => format!("retire {} ({})", retire.name, retire.can_retire),
    };
    let ended = match page.ended {
        None => String::new(),
        Some(Ended::Hired { fonso }) => format!(" => hired {}", fonso.expect("one").as_str()),
        Some(Ended::Declined { reply }) => {
            format!(
                " => declined: {}",
                reply.as_ref().map_or("-", |reply| reply.as_str())
            )
        }
        Some(other) => format!(" => {other:?}"),
    };
    what + &ended
}

#[test]
fn every_recorded_proposal_has_its_page() {
    const HIRE: &str = "hire proposed-alfonso as SWE head under Juniper";
    let app = |name: &str| sample(APP, name)["reply"]["result"].clone();
    let list = app("ask-list-open-proposals");
    let watched = sample(APP, "ask-watch-hire-proposal")["reply"]["changed"][0]["row"].clone();
    let persona = |name: &str| sample(PERSONA, name)["reply"]["result"].clone();
    for (record, page) in [
        (&list[0], HIRE.to_owned()),
        (&watched, HIRE.to_owned()),
        (&app("ask-hire-workspace-head"), "hire proposed-alfonso as SWE head under Tally".to_owned()),
        (&list[1], "retire hiree (true)".to_owned()),
        (&app("ask-answered-hire-started"), format!("{HIRE} => hired agent_00000017")),
        (
            &app("ask-answered-hire-partial"),
            "hire partial-alfonso as SWE head under Juniper => Stopped { code: \"runner_unsupported\", \
             there: Some((\"agent_00000018\", WithoutAChat)) }"
                .to_owned(),
        ),
        (&app("ask-answered-retire"), "retire hiree (true) => Retired".to_owned()),
        (&app("ask-answered-retire-merged"), "retire start-failed (true) => WasMerged".to_owned()),
        (
            &app("ask-change-first-resolved-paired-desktop"),
            "hire paired-desktop-change-fi as SWE head under Juniper => hired agent_00000021".to_owned(),
        ),
        (
            &app("ask-decline-with-reply")["request"],
            format!("{HIRE} => declined: Not yet: wait until the workspace head has settled in."),
        ),
        (&app("ask-decline-without-reply")["request"], format!("{HIRE} => declined: -")),
        (
            &persona("catalog-card-with-picks")[0],
            "hire catalog-hire as @cortexkit/hire-persona under Juniper, has choices".to_owned(),
        ),
        (
            &persona("catalog-approve-with-picks")["request"],
            "hire catalog-hire as @cortexkit/hire-persona under Juniper, has choices => UnderWay".to_owned(),
        ),
        (
            &persona("phone-pending-compose")[0],
            "hire persona-hire as Issue Triage in 1 file under Juniper, code.read/v1: false".to_owned(),
        ),
        (
            &persona("desktop-pending-compose")[0],
            "hire persona-hire as Issue Triage in 1 file under Juniper, code.read/v1: false".to_owned(),
        ),
    ] {
        assert_eq!(page_in_short(record), page);
    }
}

/// The changes on the page of a recorded proposal: the title or the id, and the switch.
fn changes_on_the_page(case: &Value) -> Vec<(String, bool)> {
    let proposal = Proposal::read(&case["reply"]["result"]).expect("a proposal");
    let page = proposal.page(&names());
    let Proposed::Hire(hire) = &page.proposed else {
        panic!("a hire is proposed");
    };
    (hire.changes.iter())
        .map(|change| (change.title.to_string(), change.on))
        .collect()
}

/// A computer gives the titles only to an app that names them in its request. A change without one shows its technical name.
#[test]
fn the_changes_of_a_proposal_have_their_titles() {
    let titled = [
        ("Code reading", false),
        ("Fixture flow", false),
        ("Workspace review notes", false),
        ("unknown-plugin:missing-tool/v1", true),
    ];
    let untitled = [
        ("code.read/v1", false),
        ("phone-template", false),
        ("fixture-notes", false),
        ("unknown-plugin:missing-tool/v1", true),
    ];
    let page = |rows: &[(&str, bool)]| -> Vec<(String, bool)> {
        rows.iter()
            .map(|(title, on)| ((*title).to_owned(), *on))
            .collect()
    };
    for set in [APP, PERSONA] {
        for state in ["pending", "answered"] {
            let named = sample(set, &format!("configuration-titles-{state}-phone"));
            assert_eq!(changes_on_the_page(&named), page(&titled));
            let question = named["request"]["params"]["requestID"].as_str().unwrap();
            // The samples are older than this member, with which a computer also gives questions that went to another Fonso.
            let mut ours = phone_wire::ask_get(question);
            let with_recipient = ours
                .as_object_mut()
                .expect("params")
                .remove("with_recipient");
            assert_eq!(with_recipient, Some(true.into()));
            assert_eq!(named["request"]["params"], ours);

            let bare = sample(set, &format!("configuration-untitled-{state}-phone"));
            assert_eq!(changes_on_the_page(&bare), page(&untitled));
        }
        let old = sample(set, "configuration-titles-legacy-ask");
        assert_eq!(changes_on_the_page(&old), page(&untitled[..1]));
    }
}

#[test]
fn the_recorded_delivery_is_visible_and_sent_back_unchanged() {
    use phone_hiring::Delivery;
    let record = sample(APP, "catalog-card-with-changes")["reply"]["result"].clone();
    let proposal = Proposal::read(&record).expect("a proposal");
    let Proposed::Hire(hire) = proposal.page(&names()).proposed else {
        panic!("a hire")
    };
    assert_eq!(hire.hidden, 0);
    assert_eq!(hire.changes.len(), 4);
    let change = &hire.changes[1];
    assert_eq!(
        (&*change.title, change.on, change.delivery),
        ("Review skill", true, Some(Delivery::Pinned))
    );
    assert_ne!(hire.can_hire, Err(CannotHire::NotAllShown));

    let mut phone = Phone::ready(change_first(&record));
    assert_eq!(phone.hiring.page().changes, hire.changes);
    let request = params(&phone.presses().expect("it goes"));
    assert_eq!(
        request["configuration"][1],
        serde_json::json!({"delivery": "pinned", "id": "@cortexkit/review-skill", "kind": "skill"})
    );
}

/// The first Fonso of a project is hired by the project's id alone, as a computer has it on record.
#[test]
fn the_first_fonso_of_a_project_is_hired_as_recorded() {
    let recorded = sample(APP, "hire-rootless-project-head");
    let mut phone = Phone::ready(opening(without_a_head()));
    phone.types(Field::Name, "Kestrel");
    let sent = params(&phone.presses().expect("it goes without a purpose"));
    let theirs = &recorded["request"]["params"];
    assert_eq!(sent["placement"], theirs["placement"]);
    assert_eq!(
        sent["placement"],
        serde_json::json!({ "project_id": "project-cove" })
    );
    assert_eq!(sent["purpose"], serde_json::Value::Null);
    // Everything else has the same members as the recorded one, and the picture, which that computer has drawn itself.
    let members = |its: &serde_json::Value| -> std::collections::BTreeSet<String> {
        its.as_object().expect("members").keys().cloned().collect()
    };
    let mut expected = members(theirs);
    expected.insert("avatar".into());
    assert_eq!(members(&sent), expected);
    let heard = Heard::read(&bytes(&recorded["reply"]));
    assert_eq!(heard.fonso().expect("a Fonso").as_str(), "agent_00000003");
}

/// The cases that no part of this crate reads, each with whose they are.
#[test]
fn nothing_recorded_is_forgotten() {
    let elsewhere = [
        // The question around a proposal, and its answer: `phone-question` and `phone-changes`.
        "ask-approve-with-reply-refused",
        "ask-ordinary-no-proposal",
        "catalog-approve-pick-invalid",
        "catalog-approve-picks-required",
        "read-persona-markdown",
        // The same as for the phone.
        "configuration-titles-answered-desktop",
        "configuration-titles-pending-desktop",
        "configuration-untitled-answered-desktop",
        "configuration-untitled-pending-desktop",
        // What a persona is made of: `phone-makeup`.
        "configuration-new-persona-paired-desktop",
        "configuration-preview-catalog-persona-paired-desktop",
        "configuration-preview-paired-desktop",
        // The details of a Fonso: `phone-details`.
        "details-purpose-cleared",
        "details-supervised-alfonso",
        "details-workspace-head",
        "clear-purpose",
        "set-purpose",
        // The tool with which a Fonso proposes. No app calls it.
        "catalog-proposal",
        "catalog-publisher-refused",
        "catalog-workspace-head-proposal",
        "compose-proposal",
        "configuration-titles-proposal",
        "refused-compose",
    ];
    let here = [
        "ask-answered-hire-partial",
        "ask-answered-hire-started",
        "ask-answered-retire",
        "ask-answered-retire-merged",
        "ask-change-first-resolved-paired-desktop",
        "ask-decline-with-reply",
        "ask-decline-without-reply",
        "ask-hire-workspace-head",
        "ask-list-open-proposals",
        "ask-watch-hire-proposal",
        "catalog-approve-with-picks",
        "catalog-card-with-changes",
        "catalog-card-with-picks",
        "configuration-titles-answered-phone",
        "configuration-titles-legacy-ask",
        "configuration-titles-pending-phone",
        "configuration-new-persona-on-base-paired-desktop",
        "configuration-untitled-answered-phone",
        "configuration-untitled-pending-phone",
        "desktop-pending-compose",
        "phone-pending-compose",
        "fleet-hired-agents",
        "persona-choices-before-hire",
        "persona-choices-paired-desktop",
    ];
    assert_eq!(samples(APP).len(), 99);
    for (name, case) in samples(APP).iter().chain(&samples(PERSONA)) {
        let is_known = case["request"]["method"] == "agent.hire"
            || elsewhere.contains(&name.as_str())
            || here.contains(&name.as_str());
        assert!(is_known, "{name} has no line");
    }
}

#[test]
fn the_recorded_personas_can_be_chosen() {
    for name in [
        "persona-choices-before-hire",
        "persona-choices-paired-desktop",
    ] {
        let personas = read_personas(&bytes(&sample(APP, name)["reply"])).expect("a list");
        let [persona] = &personas[..] else {
            panic!("{personas:?}");
        };
        assert_eq!(persona.id, "@cortexkit/persona-swe-head");
        assert!(persona.can_be_chosen && persona.is_default);
        assert_eq!(
            persona.from, None,
            "nobody has to be told that it's from CortexKit"
        );
    }
}

#[test]
fn every_recorded_list_of_personas_is_read_whole() {
    for name in [
        "catalog",
        "catalog-titles",
        "default",
        "local",
        "private-versions",
        "unready",
        "without-agent",
    ] {
        let file = format!("agent-persona-v1/choices-{name}.json");
        let answer = &samples(&file)["reply"];
        let there = answer["result"]["choices"].as_array().expect("a list");
        let personas = read_personas(&bytes(answer)).expect("a list");
        assert_eq!(personas.len(), there.len(), "{name}");
    }
}

/// "Change first…" sends what the desktop has sent for the same proposal, but for the key and the picture.
#[test]
fn changing_a_proposal_first_makes_the_recorded_request() {
    let mut record = sample(APP, "ask-list-open-proposals")["reply"]["result"][0].clone();
    let recorded = sample(APP, "hire-change-first-paired-desktop")["request"]["params"].clone();
    record["requestID"] = recorded["proposal"].clone();
    for member in ["name", "tag"] {
        record["hireDecision"][member] = recorded[member].clone();
    }
    let mut phone = Phone::ready(change_first(&record));
    let mut sent = params(&phone.presses().expect("it goes"));
    let members = sent.as_object_mut().expect("an object");
    assert_eq!(members.remove("request_key"), Some("key-1".into()));
    let avatar = members.remove("avatar").expect("a picture");
    assert_eq!(
        avatar["genome"].as_str().expect("a genome").len(),
        2 * 16_384
    );
    let mut recorded = recorded;
    recorded
        .as_object_mut()
        .expect("an object")
        .remove("request_key");
    assert_eq!(sent, recorded);
}

/// A computer that says its causes is read like one that doesn't. They only stand beside the code.
#[test]
fn the_causes_change_nothing_about_an_answer_to_a_hire() {
    let mut with_causes = 0;
    for (name, case) in samples(APP) {
        if case["request"]["method"] != "agent.hire" {
            continue;
        }
        let reply = &case["reply"];
        let before = without_causes(reply);
        assert_eq!(in_short(reply), in_short(&before), "{name}");
        let heard = Heard::read(&bytes(reply));
        let reasons = heard.why().and_then(|why| why.reasons.as_ref());
        assert_eq!(reasons.is_some(), before != *reply, "{name}");
        with_causes += usize::from(before != *reply);
        // Only for a code without a sentence of its own does the page get them.
        let is_unknown = heard.why().is_some_and(|why| why.unknown().is_some());
        assert_eq!(is_unknown, name == "hire-purpose-too-long", "{name}");
    }
    assert!(with_causes > 25, "{with_causes}");
}
