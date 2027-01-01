use super::*;

use sentences::text;

fn view() -> View<'static> {
    View {
        module: "insula",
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
    }
}

#[test]
fn only_the_second_known_cause_can_be_a_reason() {
    let detail = |second: &str| {
        json!({"causes": [
            {"code": "kind_needed", "group": "other"},
            {"code": second, "group": "other"},
            {"code": "account_gone", "group": "other"}
        ]})
    };
    let detail_known = detail("vault_locked");
    let reasons = Reasons::in_value(&detail_known).unwrap();
    assert_eq!(
        Some(reasons.clone()),
        Reasons::of(&serde_json::to_vec(&detail_known).unwrap())
    );
    let known = reasons.show(&view(), None).unwrap();
    assert_eq!(
        text(&known.says),
        "This account has several kinds of saved resets."
    );
    assert_eq!(
        text(&known.reason.unwrap()),
        "The Credential Vault is locked, so limits are missing or old."
    );
    let unknown = Reasons::in_value(&detail("future_reason"))
        .unwrap()
        .show(&view(), None)
        .unwrap();
    assert!(unknown.reason.is_none());
}

#[test]
fn future_codes_keep_details_and_unknown_groups_still_have_words() {
    let show = |group| {
        Reasons::in_value(&json!({"causes": [{"code": "future_reason", "group": group}]}))
            .unwrap()
            .show(&view(), Some("sample text"))
            .unwrap()
    };
    let limit = show("limit");
    let other = show("new_group");
    assert_eq!(limit.code.as_deref(), Some("future_reason"));
    assert_ne!(text(&limit.says), text(&other.says));
    assert_eq!(
        other.details.as_deref(),
        Some(
            "insula: future_reason (new_group)\nMessage: sample text\nComputer: studio\nApp version: 1.2.3"
        )
    );
}

#[test]
fn a_forwarded_cause_uses_its_own_words_and_the_answering_computers_current_name() {
    let reasons = Reasons::in_value(&json!({"causes": [{
        "module": "insula", "code": "local_login_ended", "group": "sign_in",
        "values": {"provider": {"id": "claude"}, "program": {"id": "claude-code"}}
    }]}))
    .unwrap();
    let mut at = View {
        module: "occipital",
        ..view()
    };
    let help = |at: &View<'_>| text(&reasons.show(at, None).unwrap().help.unwrap());
    let before = help(&at);
    at.computer = "meadow";
    let after = help(&at);
    assert!(before.contains("on studio"), "{before}");
    assert!(after.contains("on meadow"), "{after}");
    assert!(!before.contains("this computer"));
    assert_eq!(reasons.show(&at, None).unwrap().code, None);
}

#[test]
fn unreadable_causes_dont_become_reasons() {
    for bad in [
        "{}",
        "{",
        "null",
        r#"{"causes": []}"#,
        r#"{"causes": 3}"#,
        r#"{"causes": [{"code":"kind_needed","group":"other"},false]}"#,
    ] {
        assert_eq!(Reasons::of(bad.as_bytes()), None, "{bad}");
    }
}

#[test]
fn agent_coordination_explains_why_a_task_could_not_start() {
    let at = View {
        module: "prefrontal",
        ..view()
    };
    for (code, expected) in [
        (
            "spending_not_checked",
            "CortexKit can’t check your spending limits right now, so nothing was started.",
        ),
        (
            "task_program_too_old",
            "The program that runs this task can’t do what the task needs.",
        ),
    ] {
        let reasons =
            Reasons::in_value(&json!({"causes": [{"code": code, "group": "other"}]})).unwrap();
        let trouble = reasons.show(&at, None).unwrap();
        assert_eq!(trouble.code, None, "{code} is a known cause");
        assert_eq!(text(&trouble.says), expected);
    }
}

#[test]
fn failed_work_uses_the_reasons_advice_without_changing_other_pages() {
    let at = View {
        module: "prefrontal",
        ..view()
    };
    let first = json!({"code": "no_model_available", "group": "other"});
    let second = json!({
        "module": "colliculus", "code": "provider_credit_used_up", "group": "provider",
        "values": {"provider": {"id": "openai"}}
    });
    let only = Reasons::in_list(&json!([first.clone()]))
        .unwrap()
        .show_known(&at)
        .unwrap();
    let both = Reasons::in_list(&json!([first.clone(), second.clone()])).unwrap();
    let ordinary = both.show(&at, None).unwrap();
    assert_eq!(ordinary.help, only.help);
    assert_eq!(ordinary.step, only.step);
    assert!(ordinary.details.is_none());

    let failure = both
        .show_failed_work(&at, Some("Original explanation."))
        .unwrap();
    let remedy = Reasons::in_list(&json!([second]))
        .unwrap()
        .show_known(&at)
        .unwrap();
    assert_eq!(text(&failure.says), "No model was available for this task.");
    assert_eq!(failure.reason, Some(remedy.says));
    assert_ne!(failure.help, ordinary.help);
    assert_eq!(failure.help, remedy.help);
    assert!(matches!(&failure.step, Some(Leads::Provider { company, .. }) if company == "OpenAI"));
    assert_eq!(failure.step, remedy.step);
    assert!(failure.code.is_none());
    let copied = failure.details.unwrap();
    for wanted in [
        "prefrontal: no_model_available (other)",
        "colliculus: provider_credit_used_up (provider)",
        "openai",
        "Original explanation.",
        "Computer: studio",
        "App version: 1.2.3",
    ] {
        assert!(copied.contains(wanted), "{copied}");
    }

    let unknown = json!({"code": "future_reason", "group": "other"});
    let first_unknown = Reasons::in_list(&json!([unknown.clone(), first.clone()])).unwrap();
    assert!(first_unknown.show_failed_work(&at, None).is_none());
    let second_unknown = Reasons::in_list(&json!([first, unknown])).unwrap();
    let failure = second_unknown.show_failed_work(&at, None).unwrap();
    assert_eq!(failure.help, only.help);
    assert_eq!(failure.step, only.step);
    assert!(failure.reason.is_none());
    assert!(failure.details.unwrap().contains("future_reason"));
}

#[test]
fn every_shared_step_has_a_phone_destination_or_none() {
    use Step::*;
    let cases = [
        (
            SignInAgain,
            Some(Leads::SignIns {
                provider: Some("claude".into()),
            }),
        ),
        (
            OpenSignIns,
            Some(Leads::SignIns {
                provider: Some("claude".into()),
            }),
        ),
        (UnlockVault, Some(Leads::UnlockVault)),
        (
            ReplaceKey,
            Some(Leads::SignIns {
                provider: Some("claude".into()),
            }),
        ),
        (
            RemoveOneKey,
            Some(Leads::SignIns {
                provider: Some("claude".into()),
            }),
        ),
        (OpenSettings, None),
        (OpenPermissions, Some(Leads::Permissions)),
        (OpenApprovals, None),
        (SignInToCortexkit, None),
        (OpenUpdates, None),
        (UpdateApp, None),
        (RestartModule, None),
        (
            InstallProgram,
            Some(Leads::InstallProgram {
                program: "claude-code".into(),
            }),
        ),
        (
            ChooseModel,
            Some(Leads::ChooseModel {
                fonso: "ada".into(),
            }),
        ),
        (DownloadModel, None),
        (RaiseLimit, None),
        (OpenProvider, None),
        (OpenFonsos, None),
        (OpenAutomations, Some(Leads::Automations)),
        (RepairRoom, None),
        (OpenComputers, Some(Leads::Computers)),
    ];
    let input = |values| {
        Reasons::in_value(&json!({"causes": [{
            "code": "sample", "group": "other", "values": values
        }]}))
        .unwrap()
    };
    let reasons = input(
        json!({"provider": {"id": "claude"}, "program": {"id": "claude-code"}, "fonso": {"id": "ada"}, "url": "https://example.test/"}),
    );
    let cause = reasons.0.first();
    let allowed = View {
        may_install: true,
        may_unlock: true,
        ..view()
    };
    assert_eq!(Step::ALL.len(), cases.len());
    for step in Step::ALL {
        let (_, expected) = cases.iter().find(|(row, _)| row == step).unwrap();
        assert_eq!(&allowed.leads(*step, cause), expected, "{step:?}");
    }
    assert_eq!(view().leads(UnlockVault, cause), None);
    assert_eq!(view().leads(InstallProgram, cause), None);
    let no_values = input(json!({}));
    let cause = no_values.0.first();
    assert_eq!(view().leads(ChooseModel, cause), None);
    assert_eq!(
        View {
            fonso: Some("ash"),
            ..view()
        }
        .leads(ChooseModel, cause),
        Some(Leads::ChooseModel {
            fonso: "ash".into()
        })
    );
}

#[test]
fn a_provider_opens_only_at_the_address_of_the_shared_rules() {
    let step = |provider: &str| {
        let reasons = Reasons::in_value(&json!({"causes": [{
            "module": "colliculus", "code": "provider_credit_used_up", "group": "provider",
            "values": {"provider": {"id": provider}, "url": "https://example.test/pay", "page": "https://example.test/pay"}
        }]}))
        .unwrap();
        reasons.show(&view(), None).unwrap().step
    };
    let Some(Leads::Provider { company, page }) = step("openai") else {
        panic!("OpenAI has a page")
    };
    assert_eq!(company, "OpenAI");
    assert!(
        page.starts_with("https://") && page.contains("openai.com"),
        "{page}"
    );
    assert_eq!(step("a-provider-that-nobody-knows"), None);
    assert_eq!(step("anthropic"), None);
    let Some(Leads::Provider { company, page }) = step("codex") else {
        panic!("Codex has a page")
    };
    assert_eq!(company, "OpenAI");
    assert_eq!(page, "https://chatgpt.com/codex/settings/usage");
}

#[test]
fn each_id_of_a_provider_leads_to_the_name_of_its_company() {
    for (id, name) in [
        ("openai", "OpenAI"),
        ("openai-platform", "OpenAI"),
        ("codex", "OpenAI"),
        ("google", "Google"),
        ("anthropic-platform", "Anthropic"),
        ("elevenlabs", "ElevenLabs"),
        ("quiet-harbour", "Quiet-harbour"),
        ("quiet-harbour-platform", "Quiet-harbour-platform"),
        ("élan", "Élan"),
        ("", ""),
    ] {
        assert_eq!(crate::company(id), name, "{id}");
    }
}
