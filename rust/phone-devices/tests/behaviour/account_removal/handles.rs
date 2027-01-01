use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterIdentity, RosterPlatform};
use remove_computer::{Card, Entry, Refusal, Roster};
use sentences::text;

use super::inputs::{
    KEY, SHEET, eligible, eligible_inputs, expect_prepare, facts, fresh_sheet, prepared, preview,
    row, send,
};

pub(super) struct RecordedPreview {
    pub(super) owner: &'static str,
    pub(super) name: &'static str,
    pub(super) platform: &'static str,
    pub(super) ed25519: &'static str,
    pub(super) whole: bool,
    pub(super) entries: &'static [(Roster, &'static str)],
}

// Only checked facts from the three synthetic challenge/receipt pairs, not wire replies.
pub(super) const RECORDED: [RecordedPreview; 3] = [
    RecordedPreview {
        owner: "01K00000000000000000000D02",
        name: "Study computer",
        platform: "macos",
        ed25519: "2152f8d19b791d24453242e15f2eab6cb7cffa7b6a5ed30097960e069881db12",
        whole: true,
        entries: &[
            (
                Roster::Devices,
                "cdefd8783a91b446640e2e1f95599db35e484a0071bd2182b3b60d0812c10c70",
            ),
            (Roster::Keys, "01R0JWVT40GX5CK03A45C6M9CW"),
            (
                Roster::Devices,
                "e5cde2019dc0b3e464d3d8e12952426e0acca21beabd1e499fb0265bd1e9614d",
            ),
        ],
    },
    RecordedPreview {
        owner: "01K00000000000000000000D03",
        name: "Standalone computer",
        platform: "linux",
        ed25519: "2df04125f0015afb47ce853aef8772094ff9498c14cb1b9e12973c2927da0fa6",
        whole: false,
        entries: &[
            (
                Roster::Devices,
                "cd48d0681ea73f09a00f83859bd10880df56822019cda3c883e0d1514e35b106",
            ),
            (
                Roster::Devices,
                "d7b5e81d336e578b13b8d706e82d061e3038c96bce66cdcf50d566b96ddbba10",
            ),
        ],
    },
    RecordedPreview {
        owner: "01K00000000000000000000D03",
        name: "Office computer",
        platform: "macos",
        ed25519: "2012cb90ca60e8e5d8daf66e2272d2233e0486d557e8c66141ed8920177d7eb7",
        whole: true,
        entries: &[
            (
                Roster::Devices,
                "261cd9cd2e935f9c2455876a80f02a4d6786b8ab877f07227737ca0b577bf161",
            ),
            (Roster::Keys, "01R0JWVT407239QMRW9WZ9GPZD"),
            (
                Roster::Devices,
                "132c442be010fbd57e72603328aa76e71fccc1503aae219327d14d9c9993f472",
            ),
            (
                Roster::Devices,
                "ff2ee45601ec1b67310c7790404585ae697331eee1c1f8cf2419731c1fff3e6b",
            ),
        ],
    },
];

#[test]
fn recorded_checked_previews_render_the_review_in_both_scopes() {
    for pair in RECORDED {
        let target = RosterDevice::new(
            RosterIdentity::new(pair.entries[0].1, pair.ed25519, "test-enrollment").unwrap(),
            pair.name,
            RosterPlatform::from_registry(pair.platform),
            "5",
            true,
        )
        .unwrap();
        let account = Account {
            lifetime: SHEET.account,
            id: Private(pair.owner.to_owned()),
        };
        let mut adapter = AccountRemoval::new();
        for event in eligible_inputs(&target) {
            let event = match event {
                Event::AccountChanged(_) => Event::AccountChanged(Some(account.clone())),
                Event::Registry(mut reading) => {
                    reading.account = account.clone();
                    Event::Registry(reading)
                }
                event => event,
            };
            assert!(send(&mut adapter, event).is_empty());
        }
        let correlation = expect_prepare(
            &mut adapter,
            SHEET,
            &target,
            LocalFacts {
                account: account.clone(),
                ..facts(&target, LocalPairing::None)
            },
        );
        let mut checked = preview(&target, 32);
        checked.target.owner = account.id;
        checked.value.0.whole = pair.whole;
        checked.value.0.entries = pair
            .entries
            .iter()
            .map(|&(roster, id)| Entry {
                roster,
                id: id.to_owned(),
            })
            .collect();
        let entries = pair.whole.then(|| checked.value.0.entries.clone());
        let effects = send(&mut adapter, prepared(correlation, checked));
        super::scope::assert_initial_scope(&effects, correlation, &target, entries.as_deref());
        let page = adapter.page().unwrap();
        assert_eq!(page.primary, EffectiveAction::Remove);
        assert_eq!(page.dismissal, Dismissal::Allowed);
        assert!(text(&page.rendered.page.title).contains(pair.name));
        assert!(page.rendered.page.cards.iter().any(|card| matches!(card,
            Card::List { points, .. } if points.iter().any(|point| text(point)
                == "If it used your cloud backup, it may still be able to read your backups."))));
        assert!(
            !page
                .rendered
                .page
                .cards
                .iter()
                .any(|card| matches!(card, Card::Lost(_)))
        );
    }
}

fn end(correlation: Correlation, result: PrepareResult) -> Event {
    Event::Prepared(PrepareEnd {
        correlation,
        result,
    })
}

fn assert_discard(effects: &[Effect], origin: Correlation, slot: HandleSlot, number: u64) {
    assert!(
        matches!(effects, [Effect::Driver(DriverRequest::Discard(notice))]
        if notice.origin == origin && notice.slot == slot && notice.handle.number() == number),
        "expected one discard, got {effects:?}"
    );
}

#[test]
fn leaving_any_preparation_state_discards_its_live_and_late_handles_once() {
    let row = row("linux", true);
    for primary in [
        EffectiveAction::Disabled,
        EffectiveAction::TryAgain,
        EffectiveAction::Remove,
    ] {
        for exit in [
            Event::Tap(Tap::Dismiss(SHEET)),
            Event::Foreground(false),
            Event::ApprovalKey(ApprovalKey {
                status: KeyStatus::TemporarilyUnavailable,
                ..KEY
            }),
            Event::ApprovalKey(ApprovalKey {
                status: KeyStatus::ReplacedOrGone,
                ..KEY
            }),
            Event::AccountChanged(None),
            Event::AccountChanged(Some(Account {
                lifetime: AccountLifetime(2),
                id: Private("another-account".to_owned()),
            })),
        ] {
            let mut adapter = eligible(&row);
            let correlation =
                expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
            let result = match primary {
                EffectiveAction::Disabled => None,
                EffectiveAction::TryAgain => Some(PrepareResult::Unreachable),
                EffectiveAction::Remove => Some(PrepareResult::Preview(preview(&row, 32))),
                EffectiveAction::None => unreachable!(),
            };
            if let Some(result) = result {
                assert!(send(&mut adapter, end(correlation, result)).is_empty());
            }
            let page = adapter.page().unwrap();
            assert_eq!(page.primary, primary);
            assert_eq!(page.dismissal, Dismissal::Allowed);
            if primary == EffectiveAction::Disabled {
                assert!(
                    send(
                        &mut adapter,
                        Event::Tap(Tap::Press(page.actions, Press::Remove))
                    )
                    .is_empty()
                );
                assert_eq!(adapter.page(), Some(page));
            }

            let effects = send(&mut adapter, exit);
            if primary == EffectiveAction::Remove {
                assert_discard(&effects, correlation, HandleSlot::Preparation, 32);
                assert!(send(&mut adapter, prepared(correlation, preview(&row, 32))).is_empty());
            } else {
                assert!(effects.is_empty());
            }
            assert_discard(
                &send(&mut adapter, prepared(correlation, preview(&row, 33))),
                correlation,
                HandleSlot::Preparation,
                33,
            );
            assert!(send(&mut adapter, prepared(correlation, preview(&row, 33))).is_empty());
            assert!(adapter.page().is_none());
        }
    }
}

#[test]
fn unreachable_preparation_retries_once_but_definite_refusal_keeps_its_reason() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let first = expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
    assert!(send(&mut adapter, end(first, PrepareResult::Unreachable)).is_empty());
    let unreachable = adapter.page().unwrap();
    assert_eq!(unreachable.primary, EffectiveAction::TryAgain);
    let retry = || Event::Tap(Tap::Press(unreachable.actions, Press::TryAgain));
    let effects = send(&mut adapter, retry());
    let [
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            registration,
            target,
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one new preparation, got {effects:?}");
    };
    let second = *correlation;
    assert_eq!(second.sheet, first.sheet);
    assert_ne!(second.operation, first.operation);
    assert_eq!(*registration, KEY.registration);
    assert_eq!(*target, ReviewedTarget::from(&row));
    assert!(send(&mut adapter, retry()).is_empty());
    assert_discard(
        &send(&mut adapter, prepared(first, preview(&row, 30))),
        first,
        HandleSlot::Preparation,
        30,
    );
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Disabled);
    assert!(
        send(
            &mut adapter,
            end(second, PrepareResult::Refused(Refusal::TooMany))
        )
        .is_empty()
    );
    let refused = adapter.page().unwrap();
    assert_eq!(refused.primary, EffectiveAction::None);
    assert_eq!(refused.dismissal, Dismissal::Allowed);
    assert_eq!(
        text(refused.rendered.page.text.as_ref().unwrap()),
        "There were too many tries. Try again later."
    );
    assert!(send(&mut adapter, retry()).is_empty());
}

#[test]
fn a_duplicate_cannot_discard_live_material_or_authorize_a_later_sheet() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let first = expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
    let number = 32;
    assert!(send(&mut adapter, prepared(first, preview(&row, number))).is_empty());
    let ready = adapter.page().unwrap();
    assert_eq!(ready.primary, EffectiveAction::Remove);

    let stale = Correlation {
        operation: OperationId(8),
        ..first
    };
    assert!(send(&mut adapter, prepared(stale, preview(&row, number))).is_empty());
    assert!(send(&mut adapter, prepared(first, preview(&row, number))).is_empty());
    assert!(
        send(
            &mut adapter,
            Event::Decided(DecisionEnd {
                correlation: stale,
                registration: KEY.registration,
                result: DecisionResult::Unknown,
                retry: Some(DriverHandle::new(number)),
            })
        )
        .is_empty()
    );
    assert_eq!(adapter.page(), Some(ready));
    assert_discard(
        &send(&mut adapter, Event::Tap(Tap::Dismiss(SHEET))),
        first,
        HandleSlot::Preparation,
        number,
    );

    let second = expect_prepare(
        &mut adapter,
        fresh_sheet(5),
        &row,
        facts(&row, LocalPairing::None),
    );
    assert_eq!(first.operation, second.operation);
    let loading = adapter.page().unwrap();
    assert!(send(&mut adapter, prepared(first, preview(&row, number))).is_empty());
    assert_eq!(adapter.page(), Some(loading));
    assert!(send(&mut adapter, prepared(second, preview(&row, number))).is_empty());
    let refused = adapter.page().unwrap();
    assert_eq!(refused.primary, EffectiveAction::None);
    assert!(text(&refused.rendered.page.title).contains("wasn’t removed"));
    assert!(
        send(
            &mut adapter,
            Event::Tap(Tap::Press(refused.actions, Press::Remove))
        )
        .is_empty()
    );
    assert!(send(&mut adapter, Event::Tap(Tap::Dismiss(second.sheet))).is_empty());
}

#[test]
fn a_preview_that_lists_another_entry_before_the_target_is_refused() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let correlation = expect_prepare(&mut adapter, SHEET, &row, facts(&row, LocalPairing::None));
    let mut checked = preview(&row, 32);
    checked.value.0.entries.insert(
        0,
        Entry {
            roster: Roster::Devices,
            id: "b1".repeat(32),
        },
    );
    assert_discard(
        &send(&mut adapter, prepared(correlation, checked)),
        correlation,
        HandleSlot::Preparation,
        32,
    );
    let refused = adapter.page().unwrap();
    assert_eq!(refused.primary, EffectiveAction::None);
    assert!(text(&refused.rendered.page.title).contains("wasn’t removed"));
    assert!(send(&mut adapter, prepared(correlation, preview(&row, 32))).is_empty());
    assert_eq!(adapter.page(), Some(refused));
}
