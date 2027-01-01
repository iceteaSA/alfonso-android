use phone_devices::account_removal::{
    AccountLifetime, ActionRevision, Dismissal, DisplayedActions, EffectiveAction, LossFactsStatus,
    Page, Sheet, SheetId,
};
use phone_devices::{
    AccountRoster, RemovalVisit, RosterDevice, RosterIdentity, RosterPlatform, System,
};
use remove_computer::{Came, Card, Do, KeyList, Removal, Reply, Say, Signed};
use sentences::{Language, text};
use serde_json::{Value, json};

const ACCOUNT: &str = "01K00000000000000000000D01";
const FOREIGN: &str = "01K00000000000000000000D02";
const NOW: i64 = 10;
const SEEN: &str = "1924779600000";

fn row(byte: u8, name: &str, platform: &str, serves: bool) -> RosterDevice {
    let id = format!("{byte:02x}").repeat(32);
    let signing = format!("{:02x}", byte + 64).repeat(32);
    let identity = RosterIdentity::new(&id, &signing, &format!("enrollment-{byte}")).unwrap();
    RosterDevice::new(
        identity,
        name,
        RosterPlatform::from_registry(platform),
        SEEN,
        serves,
    )
    .unwrap()
}

fn with_id(mut row: RosterDevice, id: &str) -> RosterDevice {
    row.identity = RosterIdentity::new(
        id,
        row.identity.ed25519_pubkey_hex(),
        row.identity.enrollment_id(),
    )
    .unwrap();
    row
}

fn reading(revision: u64, rows: &[RosterDevice]) -> AccountRoster {
    AccountRoster::new(ACCOUNT, revision, rows.to_vec()).unwrap()
}

fn say(language: Language) -> Say<'static> {
    Say {
        name: "Not the account name",
        why: remove_computer::Why::Gone,
        language,
        fonsos: &[],
        loses: false,
        keys: None,
    }
}

fn id(row: &RosterDevice) -> &str {
    row.identity.x25519_pubkey_hex()
}

fn challenge(row: &RosterDevice, account: &str) -> Value {
    json!({
        "removal_id": "removal-1",
        "account": account,
        "action": "authorize",
        "kind": "revoke",
        "target_roster": "rendezvous",
        "target_device_id": id(row),
        "target_approval_generation": "1",
        "target_approval_fingerprint": "fixture-fingerprint",
        "x25519_pubkey_hex": id(row),
        "ed25519_pubkey_hex": row.identity.ed25519_pubkey_hex(),
    })
}

fn confirm(
    removal: &mut Removal,
    row: &RosterDevice,
    account: &str,
    scope: &str,
    other_ids: &[&str],
) {
    let mut challenge = challenge(row, account);
    let mut entries = vec![json!({"roster": "rendezvous", "device_id": id(row)})];
    let mut header = format!("rendezvous:{}", id(row));
    for id in other_ids {
        header.push_str(&format!(", rendezvous:{id}"));
        entries.push(json!({"roster": "rendezvous", "device_id": id}));
    }
    if scope == "account" {
        header.push_str(", machine:fixture-key");
        entries.push(json!({"roster": "machine", "device_id": "fixture-key"}));
    }
    let Some(Do::Ask { number, .. }) = removal.next_step() else {
        panic!("expected a new question")
    };
    removal.came(
        number,
        Came::Reply(Reply {
            status: 200,
            body: challenge.to_string().as_bytes(),
            scope: Some(scope),
            entries: Some(&header),
            ..Reply::default()
        }),
        NOW,
    );
    assert!(removal.press(NOW));
    let Some(Do::Sign { number, .. }) = removal.next_step() else {
        panic!("expected the shared signature step")
    };
    removal.signed(number, Signed::Body("fixture proof".to_owned()), NOW);
    let Some(Do::Send { number, .. }) = removal.next_step() else {
        panic!("expected the shared send step")
    };
    challenge["state"] = json!("removed");
    let body = json!({ "removal": challenge, "scope": scope, "entries": entries });
    removal.came(
        number,
        Came::Reply(Reply {
            status: 200,
            body: body.to_string().as_bytes(),
            ..Reply::default()
        }),
        NOW,
    );
    assert!(removal.removed().is_some());
}

fn removed(row: &RosterDevice, scope: &str, other_ids: &[&str]) -> Removal {
    let mut removal = Removal::new(id(row), NOW).unwrap();
    confirm(&mut removal, row, ACCOUNT, scope, other_ids);
    removal
}

#[test]
fn all_non_serving_desktops_are_shown_even_if_the_removed_name_matches() {
    let laptop = row(1, "Laptop", "macos", true);
    let same = row(2, "Laptop", "windows", false);
    let different = row(3, "Workroom", "linux", false);
    let phone = row(4, "Pocket", "android", false);
    let serving = row(5, "Server", "linux", true);
    let unknown = row(6, "Other", "future-platform", false);
    let initial = reading(1, &[laptop.clone(), same.clone(), different.clone()]);
    let current = reading(2, &[same, different, phone, serving, unknown]);
    let mut visit = RemovalVisit::new(&initial, &laptop.identity).unwrap();
    let result = removed(&laptop, "account", &[]);
    let english = say(Language::English);
    let view = visit.page(&result, &english, Some(&current));
    assert_eq!(
        text(&view.page.title),
        "Laptop is removed from your account"
    );
    let [Card::Others { title, .. }, Card::Keys { .. }] = view.page.cards.as_slice() else {
        panic!("expected the two shared result cards")
    };
    assert_eq!(text(title), "Other connections");
    let [a, b] = view.others.as_slice() else {
        panic!("expected both remaining desktops")
    };
    assert_eq!(
        (
            a.name.as_deref(),
            a.platform,
            a.last_seen_ms,
            a.key_mark.as_deref()
        ),
        (
            Some("Laptop"),
            System::Windows,
            1_924_779_600_000,
            Some("02020202")
        )
    );
    assert_eq!(
        (
            b.name.as_deref(),
            b.platform,
            b.last_seen_ms,
            b.key_mark.as_deref()
        ),
        (Some("Workroom"), System::Linux, 1_924_779_600_000, None)
    );
    assert_ne!(a.handle, b.handle);
    assert_eq!(view, visit.page(&result, &english, Some(&current)));
}

#[test]
fn colliding_short_marks_show_full_keys_and_nameless_rows_are_marked() {
    let origin = row(1, "Laptop", "macos", true);
    let a = with_id(
        row(2, "Laptop", "macos", false),
        &format!("1234abcd{}", "02".repeat(28)),
    );
    let b = with_id(
        row(3, "Laptop", "macos", false),
        &format!("1234abcd{}", "03".repeat(28)),
    );
    let unnamed = row(4, " \u{202e} ", "macos", false);
    let roster = reading(1, &[origin.clone(), a.clone(), b.clone(), unnamed]);
    let mut visit = RemovalVisit::new(&roster, &origin.identity).unwrap();
    let result = removed(&origin, "account", &[]);
    let view = visit.page(&result, &say(Language::English), Some(&roster));
    assert_eq!(view.others.len(), 3);
    assert_eq!(view.others[0].key_mark.as_deref(), Some(id(&a)));
    assert_eq!(view.others[1].key_mark.as_deref(), Some(id(&b)));
    assert_eq!(view.others[2].name, None);
    assert_eq!(view.others[2].key_mark.as_deref(), Some("04040404"));

    let (chosen, mut next) = visit
        .press(view.others[1].handle, &result, Some(&roster), NOW)
        .unwrap();
    assert!(chosen.identity == b.identity);
    assert!(visit.target().identity == b.identity);
    assert_eq!(visit.target_name(), format!("Laptop · {}", id(&b)));
    let question = visit.page(&next, &say(Language::English), Some(&roster));
    assert!(text(&question.page.title).contains(id(&b)));
    assert!(!next.press(NOW));
    assert_eq!(
        next.next_step(),
        Some(Do::Ask {
            number: 1,
            body: json!({"target_device_id": id(&b)}).to_string()
        })
    );
    assert!(
        visit
            .press(view.others[0].handle, &result, Some(&roster), NOW)
            .is_none()
    );
}

#[test]
fn a_checked_client_can_open_the_next_question_without_a_second_transport() {
    use remove_computer::{Decision, Entry, Managed, Operation, Preview, Roster};
    let original = row(1, "Studio", "linux", true);
    let other = row(2, "Studio", "linux", false);
    let roster = reading(1, &[original.clone(), other.clone()]);
    let mut visit = RemovalVisit::new(&roster, &original.identity).unwrap();
    let mut client: Managed<u64, u64> =
        Removal::new(id(&original), NOW).unwrap().managed().unwrap();
    let Some(Operation::Prepare(n)) = client.next_step(NOW) else {
        panic!()
    };
    let entries = vec![Entry {
        roster: Roster::Devices,
        id: id(&original).into(),
    }];
    client.prepared(
        n,
        Ok(Preview {
            prepared: 77,
            whole: false,
            last_approver: false,
            entries: entries.clone(),
        }),
        NOW,
    );
    let words = say(Language::English);
    assert!(client.press(client.page(&words).1, NOW));
    let Some(Operation::Confirm(n, 77)) = client.next_step(NOW) else {
        panic!()
    };
    client.decided(n, Decision::Unknown(Some(78)), NOW);
    assert!(
        visit
            .page(client.state(), &words, Some(&roster))
            .others
            .is_empty()
    );
    assert!(client.press(client.page(&words).1, NOW));
    let Some(Operation::Retry(n, 78)) = client.next_step(NOW) else {
        panic!()
    };
    client.decided(
        n,
        Decision::Confirmed {
            whole: false,
            finished: true,
            entries,
        },
        NOW,
    );
    let result = visit.page(client.state(), &words, Some(&roster));
    let handle = result.others[0].handle;
    let (selected, question) = visit
        .press(handle, client.state(), Some(&roster), NOW)
        .unwrap();
    assert!(selected.identity == other.identity);
    let mut next = question.managed::<u64, u64>().unwrap();
    let page = visit.page(next.state(), &words, Some(&roster));
    assert!(text(&page.page.title).contains("02020202"));
    assert!(!page.page.button.unwrap().works);
    assert!(matches!(next.next_step(NOW), Some(Operation::Prepare(_))));
}

#[test]
fn a_press_rechecks_both_keys_the_enrollment_and_exact_displayed_facts() {
    let origin = row(1, "Laptop", "macos", true);
    let other = row(2, "Desk", "linux", false);
    let original = reading(1, &[origin.clone(), other.clone()]);
    let result = removed(&origin, "account", &[]);
    let english = say(Language::English);
    let mut rename = other.clone();
    rename.name = " Desk ".to_owned();
    let changed_id = with_id(other.clone(), &"08".repeat(32));
    let mut changed_key = other.clone();
    changed_key.identity =
        RosterIdentity::new(id(&other), &"e1".repeat(32), other.identity.enrollment_id()).unwrap();
    let mut changed_enrollment = other.clone();
    changed_enrollment.identity = RosterIdentity::new(
        id(&other),
        other.identity.ed25519_pubkey_hex(),
        "new enrollment",
    )
    .unwrap();
    let changed_time = RosterDevice::new(
        other.identity.clone(),
        &other.name,
        other.platform.clone(),
        "1924779600001",
        false,
    )
    .unwrap();
    let mut changed_platform = other.clone();
    changed_platform.platform = RosterPlatform::from_registry("windows");
    let mut now_serves = other.clone();
    now_serves.serves = true;
    for changed in [
        rename,
        changed_id,
        changed_key,
        changed_enrollment,
        changed_time,
        changed_platform,
        now_serves,
    ] {
        let mut visit = RemovalVisit::new(&original, &origin.identity).unwrap();
        let handle = visit.page(&result, &english, Some(&original)).others[0].handle;
        let contradictory = reading(1, &[origin.clone(), changed]);
        assert!(
            visit
                .press(handle, &result, Some(&contradictory), NOW)
                .is_none()
        );
        assert!(
            visit
                .page(&result, &english, Some(&original))
                .others
                .is_empty()
        );
    }
}

#[test]
fn stale_reconnected_foreign_and_previous_visit_actions_cannot_reopen_a_question() {
    let origin = row(1, "Laptop", "macos", true);
    let rows = [origin.clone(), row(2, "Desk", "linux", false)];
    let original = reading(1, &rows);
    let newer = reading(2, &rows);
    let foreign = AccountRoster::new(FOREIGN, 2, rows.to_vec()).unwrap();
    let result = removed(&origin, "account", &[]);
    let english = say(Language::English);
    let mut visit = RemovalVisit::new(&original, &origin.identity).unwrap();
    let old = visit.page(&result, &english, Some(&original)).others[0].handle;
    assert!(visit.press(old, &result, Some(&newer), NOW).is_none());
    assert!(
        visit
            .page(&result, &english, Some(&original))
            .others
            .is_empty()
    );
    let fresh = visit.page(&result, &english, Some(&newer)).others[0].handle;
    assert_ne!(old, fresh);
    assert!(visit.press(old, &result, Some(&newer), NOW).is_none());
    assert!(visit.press(fresh, &result, Some(&foreign), NOW).is_none());
    assert!(visit.press(fresh, &result, Some(&newer), NOW).is_none());
    assert!(
        visit
            .page(&result, &english, Some(&foreign))
            .others
            .is_empty()
    );
    let after_foreign = visit.page(&result, &english, Some(&newer)).others[0].handle;
    visit.invalidate_roster();
    assert!(
        visit
            .page(&result, &english, Some(&newer))
            .others
            .is_empty()
    );
    let newest = reading(3, &rows);
    let after_reconnect = visit.page(&result, &english, Some(&newest)).others[0].handle;
    assert_ne!(after_foreign, after_reconnect);
    let mut next_visit = RemovalVisit::new(&newest, &origin.identity).unwrap();
    let reopened = next_visit.page(&result, &english, Some(&newest)).others[0].handle;
    assert_ne!(after_reconnect, reopened);
    assert!(
        next_visit
            .press(after_reconnect, &result, Some(&newest), NOW)
            .is_none()
    );
    assert!(
        next_visit
            .press(reopened, &result, Some(&newest), NOW)
            .is_some()
    );
}

#[test]
fn after_a_followup_even_a_stale_list_cannot_restore_any_confirmed_device() {
    let origin = row(1, "Laptop", "macos", false);
    let next = row(2, "Desk", "linux", false);
    let also_removed = row(3, "Annex", "windows", false);
    let rows = [origin.clone(), next.clone(), also_removed.clone()];
    let stale_contents = reading(1, &rows);
    let result = removed(&origin, "account", &[id(&also_removed)]);
    let english = say(Language::English);
    let mut visit = RemovalVisit::new(&stale_contents, &origin.identity).unwrap();
    let first = visit.page(&result, &english, Some(&stale_contents));
    let [desk] = first.others.as_slice() else {
        panic!("the first receipt removes two devices")
    };
    assert_eq!(desk.name.as_deref(), Some("Desk"));
    let (target, mut removal) = visit
        .press(desk.handle, &result, Some(&stale_contents), NOW)
        .unwrap();
    assert!(target.identity == next.identity);
    confirm(&mut removal, &target, ACCOUNT, "entry", &[]);
    let no_reading = visit.page(&removal, &english, None);
    assert!(no_reading.others.is_empty());
    visit.invalidate_roster();
    let replayed_rows = reading(2, &rows);
    let second = visit.page(&removal, &english, Some(&replayed_rows));
    assert!(second.others.is_empty());
    assert!(matches!(second.page.cards.as_slice(), [Card::Keys { .. }]));
    assert_eq!(text(&second.page.title), "Desk’s connection was removed");
}

#[test]
fn malformed_facts_and_duplicate_registry_identities_are_rejected() {
    let good = row(1, "Laptop", "macos", true);
    let other = row(2, "Desk", "linux", false);
    let signing = good.identity.ed25519_pubkey_hex();
    let enrollment = good.identity.enrollment_id();
    assert!(RosterIdentity::new("01010101", signing, enrollment).is_none());
    assert!(RosterIdentity::new(id(&good), &"AB".repeat(32), enrollment).is_none());
    assert!(RosterIdentity::new(id(&good), signing, "").is_none());
    assert!(AccountRoster::new("", 1, vec![good.clone()]).is_none());
    assert!(AccountRoster::new("has space", 1, vec![good.clone()]).is_none());
    assert!(AccountRoster::new(ACCOUNT, 1, vec![good.clone(), good.clone()]).is_none());
    let reused_id = with_id(other.clone(), id(&good));
    let mut reused_signing = other.clone();
    reused_signing.identity =
        RosterIdentity::new(id(&other), signing, other.identity.enrollment_id()).unwrap();
    let mut reused_enrollment = other.clone();
    reused_enrollment.identity =
        RosterIdentity::new(id(&other), other.identity.ed25519_pubkey_hex(), enrollment).unwrap();
    for duplicate in [reused_id, reused_signing, reused_enrollment] {
        assert!(AccountRoster::new(ACCOUNT, 1, vec![good.clone(), duplicate]).is_none());
    }
    for malformed in [
        "",
        "-1",
        "+1",
        "01",
        "00",
        "1.5",
        "1 ",
        "9223372036854775808",
    ] {
        assert!(
            RosterDevice::new(
                other.identity.clone(),
                "Desk",
                other.platform.clone(),
                malformed,
                false
            )
            .is_none()
        );
    }
    for (canonical, ms) in [("0", 0), ("9223372036854775807", i64::MAX)] {
        assert_eq!(
            RosterDevice::new(
                other.identity.clone(),
                "Desk",
                other.platform.clone(),
                canonical,
                false
            )
            .unwrap()
            .last_seen_ms(),
            ms
        );
    }
}

#[test]
fn a_challenge_without_scope_or_entries_never_opens_other_connections() {
    let origin = row(1, "Laptop", "macos", true);
    let roster = reading(1, &[origin.clone(), row(2, "Desk", "linux", false)]);
    let english = say(Language::English);
    let entries = format!("rendezvous:{}", id(&origin));
    let body = challenge(&origin, ACCOUNT).to_string();
    for (scope, entries) in [(None, Some(entries.as_str())), (Some("entry"), None)] {
        let mut visit = RemovalVisit::new(&roster, &origin.identity).unwrap();
        let mut removal = Removal::new(id(&origin), NOW).unwrap();
        let Some(Do::Ask { number, .. }) = removal.next_step() else {
            panic!("expected a challenge request")
        };
        removal.came(
            number,
            Came::Reply(Reply {
                status: 200,
                body: body.as_bytes(),
                scope,
                entries,
                ..Reply::default()
            }),
            NOW,
        );
        assert!(!removal.press(NOW));
        assert!(removal.next_step().is_none());
        assert!(removal.removed().is_none());
        let page = visit.page(&removal, &english, Some(&roster));
        assert!(page.others.is_empty());
        assert!(
            !page
                .page
                .cards
                .iter()
                .any(|card| matches!(card, Card::Others { .. }))
        );
    }
}

#[test]
fn a_row_opens_the_full_question_with_the_shared_backup_warning_in_every_language() {
    // The full warning lines from the shared page examples, not words composed by Android.
    let backups = [
        (
            Language::English,
            "If it used your cloud backup, it may still be able to read your backups.",
        ),
        (
            Language::French,
            "S’il utilisait votre sauvegarde dans le cloud, il pourrait encore lire vos sauvegardes.",
        ),
        (
            Language::German,
            "Wenn er deine Cloud-Sicherung verwendet hat, kann er deine Sicherungen vielleicht weiterhin lesen.",
        ),
        (
            Language::SimplifiedChinese,
            "如果它使用过你的云备份，可能仍能读取你的备份。",
        ),
        (
            Language::Spanish,
            "Si usaba tu copia de seguridad en la nube, es posible que aún pueda leer tus copias de seguridad.",
        ),
        (
            Language::Turkish,
            "Bulut yedeklemenizi kullandıysa yedeklerinizi hâlâ okuyabilir.",
        ),
    ];
    let origin = row(1, "Laptop", "macos", true);
    let desktop = row(2, "Desk", "windows", false);
    let roster = reading(1, &[origin.clone(), desktop.clone()]);
    let result = removed(&origin, "account", &[]);
    for (language, warning) in backups {
        let mut visit = RemovalVisit::new(&roster, &origin.identity).unwrap();
        let words = say(language);
        let handle = visit.page(&result, &words, Some(&roster)).others[0].handle;
        let (target, mut next) = visit.press(handle, &result, Some(&roster), NOW).unwrap();
        assert!(target.identity == desktop.identity);
        let reviewed = Say {
            loses: true,
            ..words
        };
        let question = visit.page(&next, &reviewed, Some(&roster));
        assert!(text(&question.page.title).contains("Desk"));
        assert!(!question.page.button.unwrap().works);
        assert!(question.others.is_empty());
        assert_backup_and_loss(&question.page.cards, warning);

        let Some(Do::Ask { number, .. }) = next.next_step() else {
            panic!("a new question asks first")
        };
        let entries = format!("rendezvous:{}", id(&target));
        let body = challenge(&target, ACCOUNT).to_string();
        next.came(
            number,
            Came::Reply(Reply {
                status: 200,
                body: body.as_bytes(),
                scope: Some("entry"),
                entries: Some(&entries),
                ..Reply::default()
            }),
            NOW,
        );
        let question = visit.page(&next, &reviewed, Some(&roster));
        assert!(question.page.button.unwrap().works);
        assert_backup_and_loss(&question.page.cards, warning);
    }
}

fn assert_backup_and_loss(cards: &[Card], warning: &str) {
    let [Card::List { .. }, Card::List { points, .. }, Card::Lost(_)] = cards else {
        panic!("the full question includes the loss card")
    };
    assert!(
        points.iter().any(|point| text(point) == warning),
        "missing backup warning: {warning}"
    );
}

fn checklist_names(computer: &str) -> KeyList {
    KeyList::new(
        computer,
        &json!({"items": [
            {"name": "Private checklist marker", "domain": "credential", "kind": "account"}
        ]}),
    )
    .unwrap()
}

#[test]
fn checklist_visit_never_draws_keys_supplied_by_the_page_caller() {
    let target = row(1, "Desk", "linux", true);
    let roster = reading(1, std::slice::from_ref(&target));
    let keys = checklist_names(&target.name);
    let words = Say {
        keys: Some(&keys),
        ..say(Language::English)
    };
    for scope in ["entry", "account"] {
        let removal = removed(&target, scope, &[]);
        let mut visit = RemovalVisit::new(&roster, &target.identity).unwrap();
        let page = visit.page(&removal, &words, Some(&roster));
        let [Card::Keys { names, open, .. }] = page.page.cards.as_slice() else {
            panic!("expected a keys card for the {scope} receipt");
        };
        assert!(
            names.is_none(),
            "the {scope} receipt displayed caller-supplied names"
        );
        assert_eq!(text(open), "Open Sign-ins & keys");
    }
}

#[test]
fn checklist_visit_uses_the_shared_name_fallback_for_an_unnamed_target() {
    let target = row(1, " \u{202e} ", "linux", true);
    let roster = reading(1, std::slice::from_ref(&target));
    let mut visit = RemovalVisit::new(&roster, &target.identity).unwrap();
    let name = visit.target_name();
    assert_eq!(name, "");
    let removal = removed(&target, "account", &[]);
    let view = visit.page(&removal, &say(Language::English), Some(&roster));
    assert!(text(&view.page.title).starts_with("? is removed"));
    assert!(text(&checklist_names(&name).page(Language::English).text).starts_with("? had these."));
}

#[test]
fn checklist_page_debug_redacts_shared_names_even_when_present() {
    let target = row(1, "Desk", "linux", true);
    let removal = removed(&target, "account", &[]);
    let keys = checklist_names(&target.name);
    let shared = removal.page(&Say {
        keys: Some(&keys),
        ..say(Language::English)
    });
    let marker = "Private checklist marker";
    assert!(
        format!("{shared:?}").contains(marker),
        "the wrapped page must contain the marker"
    );
    let rendered = phone_devices::RemovalPage {
        page: shared,
        others: vec![],
    };
    assert!(!format!("{rendered:?}").contains(marker));
    let page = Page {
        actions: DisplayedActions {
            sheet: Sheet {
                account: AccountLifetime(1),
                id: SheetId(4),
            },
            revision: ActionRevision(1),
        },
        rendered,
        primary: EffectiveAction::None,
        dismissal: Dismissal::Allowed,
        loss_facts: LossFactsStatus::Readable,
        open_checklist: true,
    };
    assert!(!format!("{page:?}").contains(marker));
}
