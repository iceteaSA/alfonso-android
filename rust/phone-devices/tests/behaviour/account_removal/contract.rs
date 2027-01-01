use phone_devices::account_removal::{
    Account, AccountLifetime, AccountRemoval, ActionRevision, CheckedConfirmation, CheckedPreview,
    CheckedTarget, ConfirmGate, Correlation, DecisionEnd, DecisionResult, DeviceRecordOffer,
    DeviceRecordRead, DeviceRecordReadId, Dismissal, DisplayedActions, DriverHandle, DriverRequest,
    Effect, EffectiveAction, ElapsedMillis, Event, GateAnswer, GateRequest, HandleDiscard,
    HandleSlot, Input, LossFactsStatus, OperationId, Page, PrepareEnd, PrepareResult, Press,
    RegistrationRevision, RegistryReading, Sheet, SheetId, Tap,
};
use phone_devices::{
    AccountRoster, Private, RemovalVisit, RosterDevice, RosterIdentity, RosterPlatform,
};
use remove_computer::{Decision, Entry, Operation, Preview, Refusal, Removal, Roster, Say};
use sentences::Language;

const SHEET: Sheet = Sheet {
    account: AccountLifetime(4),
    id: SheetId(7),
};
const CONFIRM: Correlation = Correlation {
    sheet: SHEET,
    operation: OperationId(13),
};
const ACTIONS: DisplayedActions = DisplayedActions {
    sheet: SHEET,
    revision: ActionRevision(21),
};
const REGISTRATION: RegistrationRevision = RegistrationRevision(8);
const PREPARATION_HANDLE: u64 = 74_283_900_631;
const RETRY_HANDLE: u64 = 82_663_522_445;
const OWNER: &str = "fixture-account";

fn row() -> RosterDevice {
    RosterDevice::new(
        RosterIdentity::new(&"a0".repeat(32), &"de".repeat(32), "test-enrollment").unwrap(),
        "Orchard",
        RosterPlatform::from_registry("linux"),
        "500",
        true,
    )
    .unwrap()
}

fn reading(rows: Vec<RosterDevice>) -> RegistryReading {
    RegistryReading {
        account: Account {
            lifetime: SHEET.account,
            id: Private(OWNER.to_owned()),
        },
        revision: 3,
        rows: Private(rows),
    }
}

fn checked_target(row: &RosterDevice) -> CheckedTarget {
    CheckedTarget {
        owner: Private(OWNER.to_owned()),
        x25519_pubkey_hex: Private(row.identity.x25519_pubkey_hex().to_owned()),
        ed25519_pubkey_hex: Private(row.identity.ed25519_pubkey_hex().to_owned()),
        platform: Private(row.platform.clone()),
    }
}

fn entry(row: &RosterDevice) -> Entry {
    Entry {
        roster: Roster::Devices,
        id: row.identity.x25519_pubkey_hex().to_owned(),
    }
}

#[test]
fn the_verified_read_uses_the_shared_roster_validation() {
    let target = row();
    let roster = AccountRoster::try_from(reading(vec![target.clone()])).unwrap();
    assert!(RemovalVisit::new(&roster, &target.identity).is_some());
    assert!(AccountRoster::try_from(reading(vec![target.clone(), target])).is_err());
}

#[test]
fn operation_correlation_is_not_just_an_operation_number() {
    let same_operation_in_other_sheet = Correlation {
        sheet: Sheet {
            id: SheetId(9),
            ..SHEET
        },
        ..CONFIRM
    };
    let same_operation_in_other_account = Correlation {
        sheet: Sheet {
            account: AccountLifetime(2),
            ..SHEET
        },
        ..CONFIRM
    };
    assert_ne!(same_operation_in_other_sheet, CONFIRM);
    assert_ne!(same_operation_in_other_account, CONFIRM);

    let request = GateRequest {
        correlation: CONFIRM,
        gate: ConfirmGate::BeforeSignature,
    };
    let answer = DriverRequest::Gate {
        request,
        answer: GateAnswer::Deny,
    };
    assert!(
        matches!(answer, DriverRequest::Gate { request, answer: GateAnswer::Deny }
        if request.correlation == CONFIRM && request.gate == ConfirmGate::BeforeSignature)
    );

    let press = Tap::Press(ACTIONS, Press::Remove);
    let dismiss = Tap::Dismiss(SHEET);
    assert_ne!(
        press,
        Tap::Press(
            DisplayedActions {
                revision: ActionRevision(22),
                ..ACTIONS
            },
            Press::Remove
        )
    );
    assert_ne!(dismiss, Tap::Dismiss(same_operation_in_other_account.sheet));
}

#[test]
fn device_record_offer_is_exact_and_withdrawal_is_not_target_not_found() {
    let read = DeviceRecordRead {
        account: SHEET.account,
        id: DeviceRecordReadId(11),
    };
    let started = Input {
        now: ElapsedMillis(80),
        event: Event::DeviceRecordStarted(read),
    };
    let advertised = DeviceRecordOffer::from_features(Some("other, removals-other , another"));
    let answered = Input {
        now: ElapsedMillis(90),
        event: Event::DeviceRecordAnswered(read, advertised),
    };
    assert!(matches!(started.event, Event::DeviceRecordStarted(id) if id == read));
    assert!(
        matches!(answered.event, Event::DeviceRecordAnswered(id, DeviceRecordOffer::Advertised) if id == read)
    );
    for header in [
        None,
        Some(""),
        Some("removals-other-v2"),
        Some("Removals-Other"),
    ] {
        assert_eq!(
            DeviceRecordOffer::from_features(header),
            DeviceRecordOffer::Withdrawn
        );
    }
    assert_ne!(DeviceRecordOffer::Unavailable, DeviceRecordOffer::Withdrawn);
    assert_ne!(
        format!("{:?}", PrepareResult::Refused(Refusal::Gone)),
        format!("{:?}", PrepareResult::ServiceWithdrawn)
    );
}

#[test]
fn checked_confirmation_carries_only_a_confirmation_and_keeps_entry_order() {
    let row = row();
    let target = checked_target(&row);
    assert!(CheckedConfirmation::new(target.clone(), Decision::Unknown(None)).is_none());
    let entries = vec![
        entry(&row),
        Entry {
            roster: Roster::Keys,
            id: "second-entry".to_owned(),
        },
    ];
    let checked = CheckedConfirmation::new(
        target.clone(),
        Decision::Confirmed {
            whole: true,
            entries: entries.clone(),
            finished: false,
        },
    )
    .unwrap();
    assert_eq!(checked.target, target);
    assert!(
        matches!(checked.into_value(), Decision::Confirmed { whole: true, entries: listed, finished: false } if listed == entries)
    );
}

fn checked_preview(row: &RosterDevice) -> CheckedPreview {
    CheckedPreview {
        target: checked_target(row),
        value: Private(Preview {
            prepared: PREPARATION_HANDLE,
            whole: false,
            entries: vec![entry(row)],
            last_approver: false,
        }),
    }
}

fn assert_no_driver_handles(text: &str) {
    assert!(
        !text.contains(&PREPARATION_HANDLE.to_string()),
        "preparation handle in {text}"
    );
    assert!(
        !text.contains(&RETRY_HANDLE.to_string()),
        "retry handle in {text}"
    );
}

#[test]
fn driver_handle_numbers_are_redacted_at_every_diagnostic_boundary() {
    let prepared = DriverHandle::new(PREPARATION_HANDLE);
    let retry = DriverHandle::new(RETRY_HANDLE);
    assert_eq!(prepared.number(), PREPARATION_HANDLE);
    assert_eq!(retry.number(), RETRY_HANDLE);
    let actions = [
        Effect::Driver(DriverRequest::Confirm {
            correlation: CONFIRM,
            registration: REGISTRATION,
            prepared,
        }),
        Effect::Driver(DriverRequest::Retry {
            correlation: CONFIRM,
            registration: REGISTRATION,
            retry,
        }),
        Effect::Driver(DriverRequest::Discard(HandleDiscard {
            origin: CONFIRM,
            slot: HandleSlot::Preparation,
            handle: prepared,
        })),
        Effect::Driver(DriverRequest::Discard(HandleDiscard {
            origin: CONFIRM,
            slot: HandleSlot::Retry,
            handle: retry,
        })),
    ];
    let inputs = [
        Event::Prepared(PrepareEnd {
            correlation: CONFIRM,
            result: PrepareResult::Preview(checked_preview(&row())),
        }),
        Event::Decided(DecisionEnd {
            correlation: CONFIRM,
            registration: REGISTRATION,
            result: DecisionResult::Unknown,
            retry: Some(retry),
        }),
    ];
    assert_no_driver_handles(&format!("{actions:#?} {inputs:#?} {prepared:?} {retry:?}"));
    assert_no_driver_handles(&format!("{:?}", AccountRemoval::new()));
}

#[test]
fn page_uses_only_rendered_facts_even_when_managed_state_holds_driver_handles() {
    let target = row();
    let roster = AccountRoster::try_from(reading(vec![target.clone()])).unwrap();
    let mut visit = RemovalVisit::new(&roster, &target.identity).unwrap();
    let mut managed = Removal::new(target.identity.x25519_pubkey_hex(), 0)
        .unwrap()
        .managed::<u64, u64>()
        .unwrap();
    let say = Say {
        language: Language::English,
        name: "",
        why: remove_computer::Why::Gone,
        fonsos: &[],
        loses: false,
        keys: None,
    };
    let Some(Operation::Prepare(step)) = managed.next_step(0) else {
        panic!("a fresh question prepares")
    };
    managed.prepared(step, Ok(checked_preview(&target).value.0), 0);

    let render = |visit: &mut RemovalVisit, removal: &Removal, primary| Page {
        actions: ACTIONS,
        rendered: visit.page(removal, &say, Some(&roster)),
        primary,
        dismissal: Dismissal::Allowed,
        loss_facts: LossFactsStatus::Readable,
        open_checklist: false,
    };
    let question = render(&mut visit, managed.state(), EffectiveAction::Remove);
    assert!(matches!(
        question.rendered.page.button.as_ref().map(|b| b.press),
        Some(remove_computer::Press::Remove)
    ));
    assert_no_driver_handles(&format!("{question:#?}"));

    assert!(managed.press(managed.page(&say).1, 0));
    let Some(Operation::Confirm(step, PREPARATION_HANDLE)) = managed.next_step(0) else {
        panic!("the managed question held the preparation handle")
    };
    managed.decided(step, Decision::Unknown(Some(RETRY_HANDLE)), 0);
    let unknown = render(&mut visit, managed.state(), EffectiveAction::TryAgain);
    assert!(matches!(
        unknown.rendered.page.button.as_ref().map(|b| b.press),
        Some(remove_computer::Press::TryAgain)
    ));
    assert_no_driver_handles(&format!("{unknown:#?}"));
    assert!(managed.press(managed.page(&say).1, 0));
    assert!(matches!(
        managed.next_step(0),
        Some(Operation::Retry(_, RETRY_HANDLE))
    ));
}
