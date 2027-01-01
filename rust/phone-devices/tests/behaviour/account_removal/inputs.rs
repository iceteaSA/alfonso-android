use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterIdentity, RosterPlatform};
use remove_computer::{Card, Entry, Keyed, Lock, Preview, Refusal, Roster};
use sentences::{Language, text};

pub(super) const SHEET: Sheet = Sheet {
    account: AccountLifetime(1),
    id: SheetId(4),
};
pub(super) const KEY: ApprovalKey = ApprovalKey {
    account: SHEET.account,
    registration: RegistrationRevision(5),
    status: KeyStatus::Usable,
};
const RECORD: DeviceRecordRead = DeviceRecordRead {
    account: SHEET.account,
    id: DeviceRecordReadId(9),
};

pub(super) fn account() -> Account {
    Account {
        lifetime: SHEET.account,
        id: Private("fixture-account".to_owned()),
    }
}

pub(super) fn row(platform: &str, serves: bool) -> RosterDevice {
    let identity = RosterIdentity::new(&"a0".repeat(32), &"de".repeat(32), "enrollment").unwrap();
    RosterDevice::new(
        identity,
        "Orchard",
        RosterPlatform::from_registry(platform),
        "5",
        serves,
    )
    .unwrap()
}

pub(super) fn facts(row: &RosterDevice, pairing: LocalPairing) -> LocalFacts {
    LocalFacts {
        account: account(),
        target: ReviewedTarget::from(row),
        revision: LossRevision(8),
        pairing,
    }
}

pub(super) fn paired(loss: LossRead) -> LocalPairing {
    LocalPairing::Paired {
        generation: PairingGeneration(3),
        fonsos: Private(vec!["Juniper".to_owned()]),
        loss,
    }
}

fn registry(rows: Vec<RosterDevice>) -> Event {
    registry_at(1, rows)
}

pub(super) fn registry_at(revision: u64, rows: Vec<RosterDevice>) -> Event {
    Event::Registry(RegistryReading {
        account: account(),
        revision,
        rows: Private(rows),
    })
}

pub(super) fn eligible_inputs(row: &RosterDevice) -> [Event; 6] {
    [
        Event::AccountChanged(Some(account())),
        Event::Foreground(true),
        Event::ApprovalKey(KEY),
        registry(vec![row.clone()]),
        Event::DeviceRecordStarted(RECORD),
        Event::DeviceRecordAnswered(
            RECORD,
            DeviceRecordOffer::from_features(Some("other, removals-other")),
        ),
    ]
}

pub(super) fn send(adapter: &mut AccountRemoval, event: Event) -> Vec<Effect> {
    adapter.apply(Input {
        now: ElapsedMillis(90),
        event,
    })
}

pub(super) fn eligible(row: &RosterDevice) -> AccountRemoval {
    let mut adapter = AccountRemoval::new();
    for event in eligible_inputs(row) {
        assert!(send(&mut adapter, event).is_empty());
    }
    adapter
}

pub(super) fn open(sheet: Sheet, row: &RosterDevice, local: LocalFacts) -> Event {
    Event::Open(OpenSheet {
        sheet,
        target: Private(row.identity.clone()),
        local,
        language: Language::English,
        from: CameFrom::ThePerson,
    })
}

pub(super) fn expect_prepare(
    adapter: &mut AccountRemoval,
    sheet: Sheet,
    row: &RosterDevice,
    local: LocalFacts,
) -> Correlation {
    let effects = send(adapter, open(sheet, row, local));
    let [
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            registration,
            target,
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one Prepare, got {effects:?}");
    };
    assert_eq!(correlation.sheet, sheet);
    assert_eq!(*registration, KEY.registration);
    assert_eq!(*target, ReviewedTarget::from(row));
    *correlation
}

pub(super) fn preview(row: &RosterDevice, prepared: u64) -> CheckedPreview {
    CheckedPreview {
        target: CheckedTarget {
            owner: account().id,
            x25519_pubkey_hex: Private(row.identity.x25519_pubkey_hex().to_owned()),
            ed25519_pubkey_hex: Private(row.identity.ed25519_pubkey_hex().to_owned()),
            platform: Private(row.platform.clone()),
        },
        value: Private(Preview {
            prepared,
            whole: false,
            entries: vec![Entry {
                id: row.identity.x25519_pubkey_hex().to_owned(),
                roster: Roster::Devices,
            }],
            last_approver: false,
        }),
    }
}

pub(super) fn prepared(correlation: Correlation, preview: CheckedPreview) -> Event {
    Event::Prepared(PrepareEnd {
        correlation,
        result: PrepareResult::Preview(preview),
    })
}

fn press_to_make_removal_key(
    adapter: &mut AccountRemoval,
    refused: Option<RegistrationRevision>,
) -> Correlation {
    let page = adapter.page().unwrap();
    assert_eq!(page.primary, EffectiveAction::Remove);
    let effects = send(adapter, Event::Tap(Tap::Press(page.actions, Press::Remove)));
    let [
        Effect::MakeKey {
            correlation,
            refused_registration,
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(*refused_registration, refused);
    *correlation
}

#[test]
fn removal_key_setup_offers_a_button_without_preparing_when_the_key_is_missing() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    send(
        &mut adapter,
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::Missing,
            ..KEY
        }),
    );
    assert!(adapter.offers() == [&row]);
    assert!(
        send(
            &mut adapter,
            open(SHEET, &row, facts(&row, LocalPairing::None))
        )
        .is_empty()
    );

    for ending in [
        Keyed::Stopped,
        Keyed::Unreached,
        Keyed::NoLock(Lock::ScreenLock),
        Keyed::Refused(Refusal::NoKey),
    ] {
        let call = press_to_make_removal_key(&mut adapter, None);
        assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Disabled);
        assert!(send(&mut adapter, Event::KeyMade(call, ending)).is_empty());
        let page = adapter.page().unwrap();
        assert_eq!(page.primary, EffectiveAction::Remove);
        assert_eq!(
            page.rendered.page.lines.is_empty(),
            ending == Keyed::Stopped
        );
    }
}

#[test]
fn removal_key_setup_can_follow_a_service_refusal_even_when_the_phone_had_a_key() {
    let row = row("linux", true);
    for status in [KeyStatus::NotLooked, KeyStatus::Usable] {
        let mut adapter = eligible(&row);
        send(
            &mut adapter,
            Event::ApprovalKey(ApprovalKey { status, ..KEY }),
        );
        let asked = expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
        assert!(
            send(
                &mut adapter,
                Event::Prepared(PrepareEnd {
                    correlation: asked,
                    result: PrepareResult::Refused(Refusal::NoKey),
                })
            )
            .is_empty()
        );
        let call = press_to_make_removal_key(&mut adapter, Some(KEY.registration));
        let revision = RegistrationRevision(6);
        send(
            &mut adapter,
            Event::ApprovalKey(ApprovalKey {
                registration: revision,
                ..KEY
            }),
        );
        let effects = send(&mut adapter, Event::KeyMade(call, Keyed::Made));
        assert!(
            matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Prepare { registration, .. })] if *registration == revision)
        );
    }
}

#[test]
fn removal_key_setup_cannot_continue_a_closed_or_replaced_visit() {
    let row = row("linux", true);
    for leave in [
        Event::Tap(Tap::Dismiss(SHEET)),
        Event::Foreground(false),
        Event::AccountChanged(None),
    ] {
        let mut adapter = eligible(&row);
        send(
            &mut adapter,
            Event::ApprovalKey(ApprovalKey {
                status: KeyStatus::Missing,
                ..KEY
            }),
        );
        send(
            &mut adapter,
            open(SHEET, &row, facts(&row, LocalPairing::None)),
        );
        let call = press_to_make_removal_key(&mut adapter, None);
        assert!(
            matches!(send(&mut adapter, leave).as_slice(), [Effect::CancelMakeKey(abandoned)] if *abandoned == call)
        );
        assert!(send(&mut adapter, Event::KeyMade(call, Keyed::Made)).is_empty());
        assert!(adapter.page().is_none());
    }
}

fn assert_no_open(
    adapter: &mut AccountRemoval,
    sheet: Sheet,
    row: &RosterDevice,
    local: LocalFacts,
) {
    assert!(send(adapter, open(sheet, row, local)).is_empty());
    assert!(adapter.page().is_none());
}

pub(super) fn fresh_sheet(id: u64) -> Sheet {
    Sheet {
        id: SheetId(id),
        ..SHEET
    }
}

fn ready(
    adapter: &mut AccountRemoval,
    row: &RosterDevice,
    local: LocalFacts,
    handle: u64,
) -> (Correlation, Page) {
    let correlation = expect_prepare(adapter, SHEET, row, local);
    assert!(send(adapter, prepared(correlation, preview(row, handle))).is_empty());
    let page = adapter.page().unwrap();
    assert_eq!(page.primary, EffectiveAction::Remove);
    (correlation, page)
}

fn assert_preparation_discard(effects: &[Effect], correlation: Correlation, number: u64) {
    assert!(
        matches!(effects, [Effect::Driver(DriverRequest::Discard(d))]
        if d.origin == correlation && d.slot == HandleSlot::Preparation && d.handle.number() == number),
        "expected one preparation discard, got {effects:?}"
    );
}

#[test]
fn a_rename_during_preparation_or_a_loss_read_makes_its_late_answer_inert() {
    let original = row("linux", true);
    let mut renamed = original.clone();
    renamed.name = "Chestnut".into();
    for checking in [false, true] {
        let mut adapter = eligible(&original);
        let local = facts(&original, paired(LossRead::NothingToLose));
        let correlation = expect_prepare(&mut adapter, SHEET, &original, local.clone());
        let late = if checking {
            assert!(send(&mut adapter, prepared(correlation, preview(&original, 41))).is_empty());
            let actions = adapter.page().unwrap().actions;
            let effects = send(&mut adapter, Event::Tap(Tap::Press(actions, Press::Remove)));
            let [Effect::CheckLoss(check)] = effects.as_slice() else {
                panic!("expected a loss check")
            };
            Event::LossChecked(check.read, LocalReadResult::Facts(local))
        } else {
            prepared(correlation, preview(&original, 41))
        };
        let mut effects = send(&mut adapter, registry_at(2, vec![renamed.clone()]));
        assert!(adapter.page().is_none());
        effects.extend(send(&mut adapter, late));
        assert_preparation_discard(&effects, correlation, 41);
        assert!(adapter.page().is_none());
    }
}

#[test]
fn a_duplicate_roster_blocks_consent_until_a_strictly_newer_valid_reading() {
    let device = row("linux", true);
    let mut adapter = eligible(&device);
    let (_, review) = ready(
        &mut adapter,
        &device,
        facts(&device, LocalPairing::None),
        39,
    );
    assert!(
        send(
            &mut adapter,
            registry_at(3, vec![device.clone(), device.clone()])
        )
        .is_empty()
    );
    for revision in [2, 3] {
        assert!(send(&mut adapter, registry_at(revision, vec![device.clone()])).is_empty());
        assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Disabled);
    }
    assert!(send(&mut adapter, registry_at(4, vec![device])).is_empty());
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
    assert!(
        send(
            &mut adapter,
            Event::Tap(Tap::Press(review.actions, Press::Remove))
        )
        .is_empty()
    );
}

#[test]
fn a_rename_ends_the_question_and_requires_a_reading_after_the_rename() {
    let original = row("linux", true);
    let mut renamed = original.clone();
    renamed.name = "Chestnut".to_owned();
    let mut adapter = eligible(&original);
    assert!(send(&mut adapter, registry_at(7, vec![original.clone()])).is_empty());
    let (correlation, review) = ready(
        &mut adapter,
        &original,
        facts(&original, LocalPairing::None),
        31,
    );
    assert_question(&review, false, false);

    let effects = send(&mut adapter, registry_at(8, vec![renamed.clone()]));
    assert_preparation_discard(&effects, correlation, 31);
    assert!(adapter.page().is_none());
    assert!(
        send(
            &mut adapter,
            Event::Tap(Tap::Press(review.actions, Press::Remove))
        )
        .is_empty()
    );
    let late = prepared(correlation, preview(&original, 32));
    assert_preparation_discard(&send(&mut adapter, late), correlation, 32);
    assert!(send(&mut adapter, prepared(correlation, preview(&original, 32))).is_empty());

    assert_no_open(
        &mut adapter,
        fresh_sheet(5),
        &renamed,
        facts(&renamed, LocalPairing::None),
    );
    for (revision, row) in [(7, &original), (8, &renamed)] {
        assert!(send(&mut adapter, registry_at(revision, vec![row.clone()])).is_empty());
        assert_no_open(
            &mut adapter,
            fresh_sheet(revision),
            row,
            facts(row, LocalPairing::None),
        );
    }
    assert!(send(&mut adapter, registry_at(9, vec![renamed.clone()])).is_empty());
    expect_prepare(
        &mut adapter,
        fresh_sheet(9),
        &renamed,
        facts(&renamed, LocalPairing::None),
    );
    let title = text(&adapter.page().unwrap().rendered.page.title);
    assert!(title.contains("Chestnut"));
    assert!(!title.contains("Orchard"));
}

#[test]
fn a_missing_row_or_any_changed_signed_target_fact_revokes_preparation() {
    let original = row("linux", true);
    let identity = &original.identity;
    let with_identity = |x: &str, ed: &str, enrollment: &str| {
        let mut row = original.clone();
        row.identity = RosterIdentity::new(x, ed, enrollment).unwrap();
        row
    };
    let mut other_platform = original.clone();
    other_platform.platform = RosterPlatform::from_registry("windows");
    let mut other_exact_name = original.clone();
    other_exact_name.name = "Orchard ".to_owned();
    for (label, rows) in [
        ("missing", vec![]),
        (
            "enrollment",
            vec![with_identity(
                identity.x25519_pubkey_hex(),
                identity.ed25519_pubkey_hex(),
                "replacement",
            )],
        ),
        (
            "X25519",
            vec![with_identity(
                &"a1".repeat(32),
                identity.ed25519_pubkey_hex(),
                identity.enrollment_id(),
            )],
        ),
        (
            "Ed25519",
            vec![with_identity(
                identity.x25519_pubkey_hex(),
                &"df".repeat(32),
                identity.enrollment_id(),
            )],
        ),
        ("platform", vec![other_platform]),
        ("exact name", vec![other_exact_name]),
    ] {
        let mut adapter = eligible(&original);
        let local = facts(&original, LocalPairing::None);
        let (correlation, page) = ready(&mut adapter, &original, local, 40);
        let effects = send(&mut adapter, registry_at(2, rows));
        assert!(
            adapter.page().is_none(),
            "still reviewing after {label} changed"
        );
        assert_preparation_discard(&effects, correlation, 40);
        assert!(
            send(
                &mut adapter,
                Event::Tap(Tap::Press(page.actions, Press::Remove))
            )
            .is_empty()
        );
    }
}

#[test]
fn the_same_enrollment_with_only_contact_or_serves_changes_keeps_the_review() {
    let original = row("linux", true);
    let mut contacted = RosterDevice::new(
        original.identity.clone(),
        &original.name,
        original.platform.clone(),
        "200",
        original.serves,
    )
    .unwrap();
    let mut adapter = eligible(&original);
    let local = facts(&original, LocalPairing::None);
    let (_, review) = ready(&mut adapter, &original, local.clone(), 42);
    assert!(send(&mut adapter, registry_at(2, vec![contacted.clone()])).is_empty());
    assert_eq!(adapter.page(), Some(review.clone()));
    contacted.serves = false;
    assert!(send(&mut adapter, registry_at(3, vec![contacted])).is_empty());
    assert_eq!(adapter.page(), Some(review.clone()));

    let effects = send(
        &mut adapter,
        Event::Tap(Tap::Press(review.actions, Press::Remove)),
    );
    assert!(matches!(effects.as_slice(), [Effect::CheckLoss(check)] if check.reviewed == local));
}

#[test]
fn a_pairing_generation_change_at_the_same_loss_revision_ends_the_question() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let mut local = facts(&row, paired(LossRead::NothingToLose));
    let prepare = expect_prepare(&mut adapter, SHEET, &row, local.clone());
    assert!(send(&mut adapter, prepared(prepare, preview(&row, 61))).is_empty());
    let LocalPairing::Paired { generation, .. } = &mut local.pairing else {
        panic!("expected a paired computer");
    };
    *generation = PairingGeneration(4);
    let effects = send(&mut adapter, Event::LocalFactsChanged(SHEET, local));
    assert_preparation_discard(&effects, prepare, 61);
    assert!(adapter.page().is_none());
}

#[test]
fn a_pairing_change_closes_the_visit_without_reusing_its_current_registry() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let local = facts(&row, paired(LossRead::WouldLoseWork));
    let (correlation, _) = ready(&mut adapter, &row, local.clone(), 50);
    assert!(send(&mut adapter, registry_at(6, vec![row.clone()])).is_empty());

    let unreadable = LocalFacts {
        revision: LossRevision(10),
        pairing: LocalPairing::Unreadable,
        ..local.clone()
    };
    assert!(send(&mut adapter, Event::LocalFactsChanged(SHEET, unreadable)).is_empty());
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Disabled);
    let new_pairing = LocalFacts {
        revision: LossRevision(11),
        pairing: LocalPairing::Paired {
            generation: PairingGeneration(4),
            fonsos: Private(vec!["Juniper".to_owned()]),
            loss: LossRead::WouldLoseWork,
        },
        ..local
    };
    let effects = send(
        &mut adapter,
        Event::LocalFactsChanged(SHEET, new_pairing.clone()),
    );
    assert_preparation_discard(&effects, correlation, 50);
    assert!(adapter.page().is_none());
    assert!(send(&mut adapter, registry_at(6, vec![row.clone()])).is_empty());
    assert_no_open(&mut adapter, fresh_sheet(5), &row, new_pairing.clone());
    assert!(send(&mut adapter, registry_at(7, vec![row.clone()])).is_empty());
    expect_prepare(&mut adapter, fresh_sheet(6), &row, new_pairing);
}

#[test]
fn reconnect_needs_a_higher_revision_and_old_actions_never_revive() {
    let row = row("linux", true);
    let mut conflicting = row.clone();
    conflicting.name = "Chestnut".to_owned();
    let mut adapter = eligible(&row);
    assert!(send(&mut adapter, registry_at(7, vec![row.clone()])).is_empty());
    let (_, review) = ready(&mut adapter, &row, facts(&row, LocalPairing::None), 60);
    assert!(send(&mut adapter, Event::Reconnect(SHEET.account)).is_empty());
    let blocked = adapter.page().unwrap();
    assert_eq!(blocked.primary, EffectiveAction::Disabled);
    assert_ne!(blocked.actions, review.actions);
    for same_revision in [row.clone(), conflicting] {
        assert!(send(&mut adapter, registry_at(7, vec![same_revision])).is_empty());
        assert_eq!(adapter.page(), Some(blocked.clone()));
        assert!(
            send(
                &mut adapter,
                Event::Tap(Tap::Press(review.actions, Press::Remove))
            )
            .is_empty()
        );
    }
    assert!(send(&mut adapter, registry_at(8, vec![row])).is_empty());
    let restored = adapter.page().unwrap();
    assert_eq!(restored.primary, EffectiveAction::Remove);
    assert_eq!(restored.rendered, review.rendered);
    assert_ne!(restored.actions, blocked.actions);
    for stale in [review.actions, blocked.actions] {
        assert!(send(&mut adapter, Event::Tap(Tap::Press(stale, Press::Remove))).is_empty());
    }
    let effects = send(
        &mut adapter,
        Event::Tap(Tap::Press(restored.actions, Press::Remove)),
    );
    assert!(matches!(effects.as_slice(), [Effect::CheckLoss(_)]));
}

#[test]
fn every_eligibility_input_is_required_before_any_prepare() {
    let row = row("linux", true);
    for (omission, label) in [
        "account",
        "foreground",
        "key",
        "registry",
        "read start",
        "offer answer",
    ]
    .into_iter()
    .enumerate()
    {
        let mut adapter = AccountRemoval::new();
        for (index, event) in eligible_inputs(&row).into_iter().enumerate() {
            if index != omission {
                assert!(send(&mut adapter, event).is_empty());
            }
        }
        let effects = send(
            &mut adapter,
            open(SHEET, &row, facts(&row, LocalPairing::None)),
        );
        assert!(effects.is_empty(), "opened without {label}: {effects:?}");
        assert!(adapter.page().is_none(), "opened without {label}");
    }
}

#[test]
fn demo_wrong_sheet_lifetime_unusable_key_or_non_exact_advertisement_cannot_open() {
    let row = row("linux", true);
    for event in [
        Event::Demo(true),
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::TemporarilyUnavailable,
            ..KEY
        }),
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::ReplacedOrGone,
            ..KEY
        }),
        Event::AccountChanged(None),
    ] {
        let mut adapter = eligible(&row);
        assert!(send(&mut adapter, event).is_empty());
        assert_no_open(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
    }
    let mut adapter = eligible(&row);
    assert_no_open(
        &mut adapter,
        Sheet {
            account: AccountLifetime(80),
            ..SHEET
        },
        &row,
        facts(&row, LocalPairing::None),
    );

    for header in [None, Some("removals-other-v2"), Some("REMOVALS-OTHER")] {
        let mut adapter = AccountRemoval::new();
        for event in eligible_inputs(&row).into_iter().take(5) {
            assert!(send(&mut adapter, event).is_empty());
        }
        assert!(
            send(
                &mut adapter,
                Event::DeviceRecordAnswered(RECORD, DeviceRecordOffer::from_features(header))
            )
            .is_empty()
        );
        assert_no_open(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
    }
}

#[test]
fn an_unverified_or_invalid_roster_and_non_desktops_cannot_open() {
    let desktop = row("linux", true);
    for rows in [vec![], vec![desktop.clone(), desktop.clone()]] {
        let mut adapter = AccountRemoval::new();
        for event in eligible_inputs(&desktop)
            .into_iter()
            .filter(|event| !matches!(event, Event::Registry(_)))
        {
            assert!(send(&mut adapter, event).is_empty());
        }
        assert!(send(&mut adapter, registry(rows)).is_empty());
        assert_no_open(
            &mut adapter,
            SHEET,
            &desktop,
            facts(&desktop, LocalPairing::None),
        );
    }
    for target in [
        row("android", false),
        row("ios", false),
        row("unknown", true),
    ] {
        let mut adapter = eligible(&target);
        assert_no_open(
            &mut adapter,
            SHEET,
            &target,
            facts(&target, LocalPairing::None),
        );
    }
}

#[test]
fn only_the_exact_account_and_signed_target_can_contribute_local_facts() {
    let row = row("linux", false);
    let local = facts(&row, paired(LossRead::WouldLoseWork));
    let mut former = row.clone();
    former.identity = RosterIdentity::new(
        row.identity.x25519_pubkey_hex(),
        row.identity.ed25519_pubkey_hex(),
        "former-enrollment",
    )
    .unwrap();
    for local in [
        facts(&former, paired(LossRead::WouldLoseWork)),
        LocalFacts {
            account: Account {
                id: Private("some-other-account".to_owned()),
                ..account()
            },
            ..local.clone()
        },
        LocalFacts {
            account: Account {
                lifetime: AccountLifetime(2),
                ..account()
            },
            ..local.clone()
        },
        LocalFacts {
            target: ReviewedTarget {
                signed_name: Private("Previous label".to_owned()),
                ..local.target.clone()
            },
            ..local.clone()
        },
        LocalFacts {
            target: ReviewedTarget {
                platform: Private(RosterPlatform::from_registry("windows")),
                ..local.target.clone()
            },
            ..local
        },
    ] {
        let mut adapter = eligible(&row);
        assert_no_open(&mut adapter, SHEET, &row, local);
    }
}

fn assert_question(page: &Page, loss: bool, named_fonso: bool) {
    let question = &page.rendered.page;
    assert!(text(&question.title).contains("Orchard"));
    let [Card::List { .. }, Card::List { points, .. }, rest @ ..] = question.cards.as_slice()
    else {
        panic!("expected the shared question cards");
    };
    assert!(points.iter().any(|point| text(point)
        == "If it used your cloud backup, it may still be able to read your backups."));
    assert_eq!(
        points.iter().any(|point| text(point).contains("Juniper")),
        named_fonso
    );
    assert_eq!(rest.iter().any(|card| matches!(card, Card::Lost(_))), loss);
    assert!(page.rendered.others.is_empty());
}

#[test]
fn an_eligible_open_asks_once_and_an_unpaired_entry_gets_the_full_backup_warning() {
    for serves in [false, true] {
        let row = row("linux", serves);
        let local = facts(&row, LocalPairing::None);
        let mut adapter = eligible(&row);
        let correlation = expect_prepare(&mut adapter, SHEET, &row, local.clone());
        let loading = adapter.page().unwrap();
        assert_eq!(loading.actions.sheet, SHEET);
        assert_eq!(loading.primary, EffectiveAction::Disabled);
        assert_eq!(loading.dismissal, Dismissal::Allowed);
        assert!(
            send(
                &mut adapter,
                Event::Tap(Tap::Press(loading.actions, Press::Remove))
            )
            .is_empty()
        );
        assert!(send(&mut adapter, open(SHEET, &row, local)).is_empty());
        assert_eq!(adapter.page(), Some(loading.clone()));
        assert_question(&loading, false, false);

        assert!(send(&mut adapter, prepared(correlation, preview(&row, 30))).is_empty());
        let ready = adapter.page().unwrap();
        assert_ne!(ready.actions.revision, loading.actions.revision);
        assert_eq!(ready.primary, EffectiveAction::Remove);
        assert_eq!(ready.loss_facts, LossFactsStatus::Readable);
        assert_question(&ready, false, false);
    }
}

#[test]
fn an_unreadable_open_stays_visible_and_a_fresh_read_enables_only_a_new_press() {
    for unreadable in [LocalPairing::Unreadable, paired(LossRead::Unreadable)] {
        let known_fonsos = matches!(unreadable, LocalPairing::Paired { .. });
        let row = row("macos", true);
        let mut adapter = eligible(&row);
        let local = facts(&row, unreadable);
        let correlation = expect_prepare(&mut adapter, SHEET, &row, local.clone());
        let loading = adapter.page().unwrap();
        assert_eq!(loading.loss_facts, LossFactsStatus::Unreadable);
        assert_question(&loading, true, known_fonsos);
        assert!(send(&mut adapter, prepared(correlation, preview(&row, 32))).is_empty());

        let blocked = adapter.page().unwrap();
        assert!(blocked.rendered.page.button.as_ref().unwrap().works);
        assert_eq!(blocked.primary, EffectiveAction::Disabled);
        assert_eq!(blocked.loss_facts, LossFactsStatus::Unreadable);
        assert_question(&blocked, true, known_fonsos);
        assert!(
            send(
                &mut adapter,
                Event::Tap(Tap::Press(blocked.actions, Press::Remove))
            )
            .is_empty()
        );

        let readable = LocalFacts {
            pairing: paired(LossRead::WouldLoseWork),
            revision: LossRevision(0), // Revisions are opaque, not ordered counters.
            ..local
        };
        assert!(
            send(
                &mut adapter,
                Event::LocalFactsChanged(SHEET, readable.clone())
            )
            .is_empty()
        );
        let ready = adapter.page().unwrap();
        assert_ne!(ready.actions.revision, blocked.actions.revision);
        assert_eq!(ready.primary, EffectiveAction::Remove);
        assert_eq!(ready.loss_facts, LossFactsStatus::Readable);
        assert_question(&ready, true, true);

        let renewed = LocalFacts {
            revision: LossRevision(37),
            ..readable
        };
        assert!(
            send(
                &mut adapter,
                Event::LocalFactsChanged(SHEET, renewed.clone())
            )
            .is_empty()
        );
        let fresh = adapter.page().unwrap();
        assert_eq!(fresh.rendered, ready.rendered);
        assert_ne!(fresh.actions.revision, ready.actions.revision);
        for actions in [
            blocked.actions,
            ready.actions,
            DisplayedActions {
                sheet: Sheet {
                    id: SheetId(91),
                    ..SHEET
                },
                ..fresh.actions
            },
            DisplayedActions {
                sheet: Sheet {
                    account: AccountLifetime(20),
                    ..SHEET
                },
                ..fresh.actions
            },
        ] {
            assert!(send(&mut adapter, Event::Tap(Tap::Press(actions, Press::Remove))).is_empty());
            assert_eq!(adapter.page(), Some(fresh.clone()));
        }
        let effects = send(
            &mut adapter,
            Event::Tap(Tap::Press(fresh.actions, Press::Remove)),
        );
        let [Effect::CheckLoss(check)] = effects.as_slice() else {
            panic!("fresh Remove only requests a loss check: {effects:?}");
        };
        assert_eq!(check.read.sheet, SHEET);
        assert_eq!(check.reviewed, renewed);
        let checking = adapter.page().unwrap();
        assert_eq!(checking.primary, EffectiveAction::Disabled);
        assert_eq!(checking.dismissal, Dismissal::Allowed);
        assert_ne!(checking.actions.revision, fresh.actions.revision);
        assert!(
            send(
                &mut adapter,
                Event::Tap(Tap::Press(checking.actions, Press::Remove))
            )
            .is_empty()
        );
    }
}

#[test]
fn wrong_preview_targets_and_zero_handles_make_a_refusal_not_a_remove_button() {
    let row = row("linux", true);
    let valid = preview(&row, 43).target;
    for checked in [
        CheckedTarget {
            owner: Private("not-the-owner".to_owned()),
            ..valid.clone()
        },
        CheckedTarget {
            x25519_pubkey_hex: Private("00".repeat(32)),
            ..valid.clone()
        },
        CheckedTarget {
            ed25519_pubkey_hex: Private("00".repeat(32)),
            ..valid.clone()
        },
        CheckedTarget {
            platform: Private(RosterPlatform::from_registry("windows")),
            ..valid.clone()
        },
        valid.clone(),
    ] {
        let mut adapter = eligible(&row);
        let correlation =
            expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
        let handle = if checked == valid { 0 } else { 43 };
        let effects = send(
            &mut adapter,
            prepared(
                correlation,
                CheckedPreview {
                    target: checked,
                    ..preview(&row, handle)
                },
            ),
        );
        if handle == 0 {
            assert!(effects.is_empty());
        } else {
            assert!(
                matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Discard(d))]
                if d.origin == correlation && d.slot == HandleSlot::Preparation && d.handle.number() == handle)
            );
        }
        let page = adapter.page().unwrap();
        assert_eq!(page.primary, EffectiveAction::None);
        assert!(text(&page.rendered.page.title).contains("wasn’t removed"));
        assert!(
            send(
                &mut adapter,
                Event::Tap(Tap::Press(page.actions, Press::Remove))
            )
            .is_empty()
        );
    }
}

#[test]
fn callbacks_with_the_wrong_correlation_only_discard_new_handles() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let correlation = expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
    let other_sheet = Sheet {
        id: SheetId(90),
        ..SHEET
    };
    let other_account = Sheet {
        account: AccountLifetime(90),
        ..SHEET
    };
    let loading = adapter.page().unwrap();
    for (number, wrong) in [
        Correlation {
            operation: OperationId(80),
            ..correlation
        },
        Correlation {
            sheet: other_sheet,
            ..correlation
        },
        Correlation {
            sheet: other_account,
            ..correlation
        },
    ]
    .into_iter()
    .enumerate()
    {
        let handle = 100 + number as u64;
        let effects = send(&mut adapter, prepared(wrong, preview(&row, handle)));
        assert!(
            matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Discard(d))]
            if d.origin == wrong && d.slot == HandleSlot::Preparation && d.handle.number() == handle)
        );
        assert!(send(&mut adapter, prepared(wrong, preview(&row, handle))).is_empty());
        assert_eq!(adapter.page(), Some(loading.clone()));
    }

    let retry = DriverHandle::new(72);
    let effects = send(
        &mut adapter,
        Event::Decided(DecisionEnd {
            correlation,
            registration: KEY.registration,
            result: DecisionResult::Unknown,
            retry: Some(retry),
        }),
    );
    assert!(
        matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Discard(d))]
        if d.origin == correlation && d.slot == HandleSlot::Retry && d.handle == retry)
    );
    assert_eq!(adapter.page(), Some(loading));
    assert!(
        send(
            &mut adapter,
            prepared(correlation, preview(&row, retry.number()))
        )
        .is_empty()
    );
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::None);
}

#[test]
fn withdrawal_outlives_the_sheet_and_an_in_flight_read_cannot_restore_it() {
    let row = row("windows", true);
    let mut adapter = eligible(&row);
    let local = facts(&row, LocalPairing::None);
    let correlation = expect_prepare(&mut adapter, SHEET, &row, local.clone());
    let older = DeviceRecordRead {
        id: DeviceRecordReadId(12),
        ..RECORD
    };
    let in_flight = DeviceRecordRead {
        id: DeviceRecordReadId(2),
        ..RECORD
    };
    for read in [older, in_flight] {
        assert!(send(&mut adapter, Event::DeviceRecordStarted(read)).is_empty());
    }
    let effects = send(
        &mut adapter,
        Event::Prepared(PrepareEnd {
            correlation,
            result: PrepareResult::ServiceWithdrawn,
        }),
    );
    assert!(matches!(effects.as_slice(), [Effect::ServiceWithdrawn(sheet)] if *sheet == SHEET));
    assert!(adapter.page().is_none());
    for read in [older, in_flight] {
        assert!(
            send(
                &mut adapter,
                Event::DeviceRecordAnswered(read, DeviceRecordOffer::Advertised)
            )
            .is_empty()
        );
    }
    let denied = Sheet {
        id: SheetId(91),
        ..SHEET
    };
    assert_no_open(&mut adapter, denied, &row, local.clone());

    // Ordering is the order in which the caller started the reads, not the values of their ids.
    let late = DeviceRecordRead {
        id: DeviceRecordReadId(22),
        ..RECORD
    };
    let restore = DeviceRecordRead {
        id: DeviceRecordReadId(1),
        ..RECORD
    };
    for read in [late, restore] {
        assert!(send(&mut adapter, Event::DeviceRecordStarted(read)).is_empty());
    }
    assert!(
        send(
            &mut adapter,
            Event::DeviceRecordAnswered(restore, DeviceRecordOffer::Advertised)
        )
        .is_empty()
    );
    assert!(
        send(
            &mut adapter,
            Event::DeviceRecordAnswered(restore, DeviceRecordOffer::Withdrawn)
        )
        .is_empty()
    );
    assert!(
        send(
            &mut adapter,
            Event::DeviceRecordAnswered(late, DeviceRecordOffer::Withdrawn)
        )
        .is_empty()
    );
    assert!(adapter.page().is_none());
    assert_no_open(&mut adapter, denied, &row, local.clone());
    expect_prepare(
        &mut adapter,
        Sheet {
            id: SheetId(92),
            ..SHEET
        },
        &row,
        local,
    );
}

#[test]
fn a_failed_device_record_read_does_not_hide_an_earlier_withdrawal() {
    let row = row("windows", true);
    let mut adapter = eligible(&row);
    let local = facts(&row, LocalPairing::None);
    expect_prepare(&mut adapter, SHEET, &row, local.clone());
    let earlier = failed_device_record(&mut adapter);
    let effects = send(
        &mut adapter,
        Event::DeviceRecordAnswered(earlier, DeviceRecordOffer::Withdrawn),
    );
    assert!(matches!(effects.as_slice(), [Effect::ServiceWithdrawn(sheet)] if *sheet == SHEET));
    assert!(adapter.page().is_none());
    assert_no_open(&mut adapter, fresh_sheet(5), &row, local);
}

pub(super) fn failed_device_record(adapter: &mut AccountRemoval) -> DeviceRecordRead {
    let earlier = DeviceRecordRead {
        id: DeviceRecordReadId(12),
        ..RECORD
    };
    let failed = DeviceRecordRead {
        id: DeviceRecordReadId(2),
        ..RECORD
    };
    for read in [earlier, failed] {
        assert!(send(adapter, Event::DeviceRecordStarted(read)).is_empty());
    }
    for offer in [DeviceRecordOffer::Unavailable, DeviceRecordOffer::Withdrawn] {
        assert!(send(adapter, Event::DeviceRecordAnswered(failed, offer)).is_empty());
    }
    earlier
}

#[test]
fn a_missing_device_record_offer_ends_loading_unreachable_and_ready_sheets_once() {
    let row = row("windows", true);
    let missing_header = DeviceRecordOffer::from_features(None);
    for (result, before) in [
        (None, EffectiveAction::Disabled),
        (Some(PrepareResult::Unreachable), EffectiveAction::TryAgain),
        (
            Some(PrepareResult::Preview(preview(&row, 88))),
            EffectiveAction::Remove,
        ),
    ] {
        let mut adapter = eligible(&row);
        let local = facts(&row, LocalPairing::None);
        let correlation = expect_prepare(&mut adapter, SHEET, &row, local.clone());
        if let Some(result) = result {
            assert!(
                send(
                    &mut adapter,
                    Event::Prepared(PrepareEnd {
                        correlation,
                        result
                    })
                )
                .is_empty()
            );
        }
        let page = adapter.page().unwrap();
        assert_eq!(page.primary, before);
        let read = DeviceRecordRead {
            id: DeviceRecordReadId(10),
            ..RECORD
        };
        assert!(send(&mut adapter, Event::DeviceRecordStarted(read)).is_empty());
        let effects = send(
            &mut adapter,
            Event::DeviceRecordAnswered(read, missing_header),
        );
        let Some((Effect::ServiceWithdrawn(sheet), discarded)) = effects.split_last() else {
            panic!("expected a withdrawal notice, got {effects:?}");
        };
        assert_eq!(*sheet, SHEET);
        if before == EffectiveAction::Remove {
            assert_preparation_discard(discarded, correlation, 88);
        } else {
            assert!(discarded.is_empty());
        }
        assert!(adapter.page().is_none());
        assert!(
            send(
                &mut adapter,
                Event::Tap(Tap::Press(page.actions, Press::TryAgain))
            )
            .is_empty()
        );
        assert!(
            send(
                &mut adapter,
                Event::DeviceRecordAnswered(read, missing_header)
            )
            .is_empty()
        );
        assert!(send(&mut adapter, Event::DeviceRecordStarted(read)).is_empty());
        assert!(
            send(
                &mut adapter,
                Event::DeviceRecordAnswered(read, DeviceRecordOffer::Advertised)
            )
            .is_empty()
        );
        assert_no_open(&mut adapter, fresh_sheet(5), &row, local);
    }
}

#[test]
fn target_not_found_and_an_ordinary_refusal_do_not_withdraw_the_offer() {
    let row = row("windows", true);
    let local = facts(&row, LocalPairing::None);
    for reason in [Refusal::Gone, Refusal::Other] {
        let mut adapter = eligible(&row);
        let correlation = expect_prepare(&mut adapter, SHEET, &row, local.clone());
        assert!(
            send(
                &mut adapter,
                Event::Prepared(PrepareEnd {
                    correlation,
                    result: PrepareResult::Refused(reason),
                })
            )
            .is_empty()
        );
        assert_eq!(adapter.page().unwrap().primary, EffectiveAction::None);
        assert!(send(&mut adapter, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
        expect_prepare(&mut adapter, fresh_sheet(5), &row, local.clone());
    }
}

#[test]
fn the_floor_and_device_record_ids_are_scoped_to_the_current_account_lifetime() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    assert!(send(&mut adapter, registry_at(100, vec![row.clone()])).is_empty());
    let previous_read = DeviceRecordRead {
        id: DeviceRecordReadId(2),
        ..RECORD
    };
    assert!(send(&mut adapter, Event::DeviceRecordStarted(previous_read)).is_empty());

    let new_account = Account {
        lifetime: AccountLifetime(2),
        ..account()
    };
    let sheet = Sheet {
        account: new_account.lifetime,
        ..SHEET
    };
    let local = LocalFacts {
        account: new_account.clone(),
        ..facts(&row, LocalPairing::None)
    };
    let current_read = DeviceRecordRead {
        account: new_account.lifetime,
        ..RECORD
    };
    for event in [
        Event::AccountChanged(Some(new_account.clone())),
        Event::ApprovalKey(ApprovalKey {
            account: new_account.lifetime,
            ..KEY
        }),
        Event::Registry(RegistryReading {
            account: new_account,
            revision: 1,
            rows: Private(vec![row.clone()]),
        }),
        Event::DeviceRecordStarted(current_read),
        Event::DeviceRecordAnswered(RECORD, DeviceRecordOffer::Advertised),
    ] {
        assert!(send(&mut adapter, event).is_empty());
    }
    assert_no_open(&mut adapter, sheet, &row, local.clone());
    assert!(
        send(
            &mut adapter,
            Event::DeviceRecordAnswered(current_read, DeviceRecordOffer::Advertised)
        )
        .is_empty()
    );
    let sheet = Sheet {
        id: SheetId(5),
        ..sheet
    };
    expect_prepare(&mut adapter, sheet, &row, local);
    let loading = adapter.page().unwrap();
    assert!(
        send(
            &mut adapter,
            Event::DeviceRecordAnswered(previous_read, DeviceRecordOffer::Withdrawn)
        )
        .is_empty()
    );
    assert_eq!(adapter.page(), Some(loading));
}

#[test]
fn offers_name_the_desktops_only_while_a_question_could_open() {
    let computer = row("linux", true);
    let mut phone = row("android", false);
    phone.identity =
        RosterIdentity::new(&"b1".repeat(32), &"b2".repeat(32), "another enrollment").unwrap();
    let mut app = row("macos", false);
    app.identity =
        RosterIdentity::new(&"c1".repeat(32), &"c2".repeat(32), "a third enrollment").unwrap();
    let rows = vec![computer.clone(), phone, app.clone()];
    let mut adapter = AccountRemoval::new();
    for event in eligible_inputs(&computer) {
        assert!(adapter.offers().is_empty(), "something is still missing");
        send(&mut adapter, event);
    }
    send(&mut adapter, registry_at(2, rows.clone()));
    assert!(adapter.offers() == [&computer, &app]);
    // An open question doesn't take them away.
    let local = facts(&computer, LocalPairing::None);
    expect_prepare(&mut adapter, SHEET, &computer, local);
    assert!(adapter.offers() == [&computer, &app]);
    for event in [
        Event::Foreground(false),
        Event::Demo(true),
        Event::Reconnect(SHEET.account),
        Event::ApprovalKey(ApprovalKey {
            status: KeyStatus::TemporarilyUnavailable,
            ..KEY
        }),
    ] {
        let mut adapter = eligible(&computer);
        assert!(!adapter.offers().is_empty());
        send(&mut adapter, event);
        assert!(adapter.offers().is_empty());
    }
}
